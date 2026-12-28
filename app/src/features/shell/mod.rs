mod start;

use std::time::Duration;

use gpui::{
    AnyView, Context, Div, Entity, FocusHandle, IntoElement, KeyDownEvent, Render, Stateful,
    Window, div, prelude::*, px, rems,
};
use swatchbook_link::Home;

use super::bits::{button, chip, small};
use super::desk::{Desk, Sheet, Source};
use super::theme::{Theme, Wanted, rem};
use super::{PAGES, joining, things};

use start::Asked;
pub(crate) use start::start;

const TOAST: Duration = Duration::from_secs(4);

struct Leaf {
    sheet: &'static Sheet,
    view: AnyView,
    focus: FocusHandle,
}

struct Shell {
    desk: Entity<Desk>,
    leaves: Vec<Leaf>,
    wanted: Wanted,
    page: &'static str,
    said: Option<String>,
}

impl Shell {
    fn new(asked: Asked, window: &mut Window, cx: &mut Context<Self>) -> Self {
        asked.theme.apply(window, cx);
        cx.observe_window_appearance(window, |shell, window, cx| {
            shell.wanted.apply(window, cx);
            cx.refresh_windows();
        })
        .detach();
        let home = asked
            .home
            .map_or_else(Home::user, |folder| Ok(Home::at(folder)));
        let desk = cx.new(|cx| {
            let mut desk = Desk::default();
            desk.page = things::TITLE;
            desk.go = asked.go;
            match home {
                Ok(home) => joining::begin(home, desk.slot.clone(), cx),
                Err(fault) => desk.trouble = Some(format!("There is no home folder: {fault}")),
            }
            desk
        });
        cx.observe_in(&desk, window, |shell, _, window, cx| {
            shell.follow(window, cx);
        })
        .detach();
        let mut sheets: Vec<_> = PAGES.iter().collect();
        sheets.sort_by_key(|sheet| sheet.place);
        let leaves: Vec<_> = sheets
            .into_iter()
            .map(|sheet| {
                let (view, focus) = (sheet.make)(&desk, window, cx);
                Leaf { sheet, view, focus }
            })
            .collect();
        if let Some(leaf) = leaves.first() {
            leaf.focus.focus(window, cx);
        }
        Self {
            desk,
            leaves,
            wanted: asked.theme,
            page: things::TITLE,
            said: None,
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let desk = self.desk.clone();
        let (page, said) = (desk.read(cx).page, desk.read(cx).said.clone());
        if self.page != page {
            self.page = page;
            if let Some(leaf) = self.leaves.iter().find(|leaf| leaf.sheet.title == page) {
                leaf.focus.focus(window, cx);
            }
        }
        if let Some(said) = said.filter(|said| Some(said) != self.said.as_ref()) {
            self.said = Some(said.clone());
            cx.spawn(async move |shell, cx| {
                cx.background_executor().timer(TOAST).await;
                drop(shell.update(cx, |shell, cx| {
                    if shell.said.as_ref() == Some(&said) {
                        shell.said = None;
                        shell.desk.update(cx, |desk, _| desk.said = None);
                        cx.notify();
                    }
                }));
            })
            .detach();
        }
        cx.notify();
    }

    fn turn(&self, page: &'static str, cx: &mut Context<Self>) {
        self.desk.update(cx, |desk, cx| {
            desk.page = page;
            cx.notify();
        });
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let command = key.modifiers.platform || key.modifiers.control;
        let now = self
            .leaves
            .iter()
            .position(|leaf| leaf.sheet.title == self.page);
        let to = match key.key.as_str() {
            "tab" if key.modifiers.control => now.map(|now| (now + 1) % self.leaves.len()),
            digit if command => digit.parse::<usize>().ok().and_then(|n| n.checked_sub(1)),
            _ => None,
        };
        if let Some(leaf) = to.and_then(|to| self.leaves.get(to)) {
            self.turn(leaf.sheet.title, cx);
            cx.stop_propagation();
        }
    }

    fn top(&self, theme: &Theme, cx: &Context<Self>) -> Div {
        let desk = self.desk.read(cx);
        let mut top = div().flex().items_center().gap_2().p_2();
        for (n, leaf) in self.leaves.iter().enumerate() {
            let title = leaf.sheet.title;
            let words = format!("{title}  {}", (leaf.sheet.count)(desk));
            let one = chip(("page", n), words, title == self.page, theme);
            top = top.child(
                one.flex_none()
                    .on_click(cx.listener(move |shell, _, _, cx| shell.turn(title, cx))),
            );
        }
        let look = button("theme", self.wanted.name(), theme).flex_none();
        let look = look.on_click(cx.listener(|shell, _, window, cx| {
            shell.wanted = shell.wanted.next();
            shell.wanted.apply(window, cx);
            cx.refresh_windows();
        }));
        top.border_b_1()
            .border_color(theme.line)
            .child(div().flex_1())
            .children(self.others(theme, cx))
            .child(status(desk, theme))
            .child(look)
    }

    fn others(&self, theme: &Theme, cx: &Context<Self>) -> Vec<Stateful<Div>> {
        let desk = self.desk.read(cx);
        let other = |process| desk.source != Source::Running(process);
        let games = desk.games.iter().enumerate();
        let games = games.filter(|(_, game)| desk.runs() && other(game.process));
        let one = |(n, game): (usize, &swatchbook_link::Found)| {
            let game = game.clone();
            let words = format!("Go to {}", game.name);
            button(("game", n), words, theme)
                .max_w(rems(16.0))
                .on_click(cx.listener(move |shell, _, _, cx| {
                    shell
                        .desk
                        .update(cx, |desk, _| desk.wanted = Some(game.clone()));
                }))
        };
        games.map(one).collect()
    }
}

fn status(desk: &Desk, theme: &Theme) -> Div {
    let name = desk.edition.name.clone();
    let (words, colour) = match desk.source {
        Source::Nothing if desk.trouble.is_some() => ("Not joined".to_owned(), theme.gap),
        Source::Nothing => ("No game is running".to_owned(), theme.faint),
        Source::Saved => (format!("Not running: {name}"), theme.gap),
        Source::Running(_) => (format!("Running: {name}"), theme.fine),
    };
    let dot = div().size(px(9.0)).flex_none().rounded_full().bg(colour);
    let words = div().truncate().text_color(theme.ink).child(words);
    div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_2()
        .px_2()
        .child(dot)
        .child(words)
}

fn empty(trouble: bool, theme: &Theme) -> Div {
    let (title, words) = if trouble {
        ("A game can't be joined", "The line above says why.")
    } else {
        let words = "Start a game that opens itself to Swatchbook. It shows here by itself.";
        ("No game is running", words)
    };
    let title = div().text_size(rems(1.5)).child(title);
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .child(title)
        .child(div().text_color(theme.faint).child(words))
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(rem(window.viewport_size()));
        let theme = Theme::of(cx);
        let desk = self.desk.read(cx);
        let leaf = self
            .leaves
            .iter()
            .find(|leaf| leaf.sheet.title == self.page);
        let nothing = desk.source == Source::Nothing;
        let trouble = desk.trouble.clone();
        let stuck = trouble.is_some();
        let words = self.said.clone();
        let keys = leaf.map_or("", |leaf| leaf.sheet.keys);
        let low = match words {
            Some(said) => div().text_color(theme.ink).child(said),
            None => small(keys, &theme),
        };
        let bar = |words: String| {
            div()
                .px_3()
                .py_1()
                .bg(theme.raised)
                .text_color(theme.gap)
                .child(words)
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.ground)
            .text_color(theme.ink)
            .text_size(rems(1.0))
            .line_height(rems(1.45))
            .on_key_down(cx.listener(Self::key))
            .child(self.top(&theme, cx))
            .children(trouble.map(bar))
            .when(nothing, |shell| shell.child(empty(stuck, &theme)))
            .when(!nothing, |shell| {
                let page = leaf.map(|leaf| leaf.view.clone());
                shell.child(div().flex_1().min_h_0().children(page))
            })
            .child(
                div()
                    .px_3()
                    .py_1()
                    .border_t_1()
                    .border_color(theme.line)
                    .truncate()
                    .child(low),
            )
    }
}
