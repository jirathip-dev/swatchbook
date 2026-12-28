use std::sync::Arc;
use std::time::Duration;

use async_channel::Sender;
use gpui::{AsyncApp, Context, WeakEntity};
use swatchbook_link::{Found, Home, Joined, News, Refused};
use swatchbook_wire::{Ask, Edition, Said};

use super::desk::{Desk, Source};
use super::live::Slot;

const PAUSE: Duration = Duration::from_millis(700);

pub(crate) fn begin(home: Home, slot: Arc<Slot>, cx: &mut Context<Desk>) {
    let (send, news) = async_channel::unbounded();
    let keep = home.clone();
    cx.spawn(async move |desk, cx| {
        show_last(&home, &desk, cx).await;
        while look(&home, &slot, &send, &desk, cx).await.is_some() {
            cx.background_executor().timer(PAUSE).await;
        }
    })
    .detach();
    cx.spawn(async move |desk, cx| {
        while let Ok((process, one)) = news.recv().await {
            let kept = keep.clone();
            let update = desk.update(cx, |desk, cx| hear(desk, &kept, process, one, cx));
            if update.is_err() {
                return;
            }
        }
    })
    .detach();
}

async fn show_last(home: &Home, desk: &WeakEntity<Desk>, cx: &mut AsyncApp) {
    let home = home.clone();
    let read = async move {
        let files = home.saved().unwrap_or_default();
        files.iter().find_map(|file| Edition::read(file).ok())
    };
    let last = cx.background_executor().spawn(read).await;
    if let Some(edition) = last {
        let shown = desk.update(cx, |desk, cx| {
            if desk.source == Source::Nothing {
                desk.take(edition);
                desk.source = Source::Saved;
                cx.notify();
            }
        });
        drop(shown);
    }
}

pub(crate) fn choose<'a>(
    games: &'a [Found],
    wanted: Option<&Found>,
    last: &str,
) -> Option<&'a Found> {
    let same = |own: &&Found| wanted.is_some_and(|wanted| wanted == *own);
    let named = |own: &&Found| own.name == wanted.map_or(last, |wanted| wanted.name.as_str());
    let same = games.iter().find(same);
    same.or_else(|| games.iter().find(named)).or(games.first())
}

type Send = Sender<(u32, News)>;

async fn look(
    home: &Home,
    slot: &Arc<Slot>,
    send: &Send,
    desk: &WeakEntity<Desk>,
    cx: &mut AsyncApp,
) -> Option<()> {
    let own = home.clone();
    let known = desk.update(cx, |desk, _| match desk.source {
        Source::Running(process) => Some(process),
        _ => None,
    });
    let known = known.ok()?;
    let find = async move {
        let mut games = own.games().unwrap_or_default();
        games.retain(|game| Some(game.process) == known || game.runs());
        games
    };
    let games = cx.background_executor().spawn(find).await;
    let next = desk.update(cx, |desk, cx| {
        if games.is_empty() && desk.trouble.take().is_some() {
            cx.notify();
        }
        if desk.games != games {
            desk.games.clone_from(&games);
            cx.notify();
        }
        let stays = desk.runs() && desk.wanted.is_none();
        let next = choose(&games, desk.wanted.as_ref(), &desk.edition.name);
        next.filter(|_| !stays).cloned()
    });
    let Some(next) = next.ok()? else {
        return Some(());
    };
    drop(desk.update(cx, |desk, _| desk.joined = None));
    let (slot, send, found) = (slot.clone(), send.clone(), next.clone());
    let join = async move {
        let process = found.process;
        found.join(move |one| match one {
            News::Frame(frame) => slot.put(frame),
            one => drop(send.try_send((process, one))),
        })
    };
    let joined = cx.background_executor().spawn(join).await;
    desk.update(cx, |desk, cx| meet(desk, &next, joined, cx))
        .ok()
}

fn meet(desk: &mut Desk, game: &Found, joined: Result<Joined, Refused>, cx: &mut Context<Desk>) {
    desk.wanted = None;
    match joined {
        Ok(joined) => {
            desk.joined = Some(joined);
            desk.tell(&Ask::Tell);
            desk.source = Source::Running(game.process);
            desk.trouble = None;
        }
        Err(Refused::Gone) => {}
        Err(why) => desk.trouble = Some(format!("{}: {why}", game.name)),
    }
    cx.notify();
}

fn hear(desk: &mut Desk, home: &Home, process: u32, news: News, cx: &mut Context<Desk>) {
    if desk.source != Source::Running(process) {
        return;
    }
    match news {
        News::Edition(edition) => {
            desk.take(*edition);
            keep(desk, home, cx);
        }
        News::Walked(walked) => desk.walked(walked),
        News::Marks(marks) => {
            desk.mark(marks);
            keep(desk, home, cx);
        }
        News::Said(Said(words)) => desk.said = Some(words),
        News::Frame(_) => {}
        News::Gone(_) => {
            desk.joined = None;
            desk.source = Source::Saved;
        }
    }
    cx.notify();
}

fn keep(desk: &Desk, home: &Home, cx: &Context<Desk>) {
    let (home, name, file) = (home.clone(), desk.edition.name.clone(), desk.edition.file());
    let write = async move { drop(home.save(&name, &file)) };
    cx.background_executor().spawn(write).detach();
}
