use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use std::{env, fs, io, process};

use swatchbook::{Book, Entry, Kind, Marks, Print, Reference};
use swatchbook_link::{Asked, Home, Host, Joined, News, Refused};
use swatchbook_story::{Fact, Outcome, Walk, World};
use swatchbook_wire::{Ask, Edition, Mark, Said, View, Walked};

const LONG: Duration = Duration::from_secs(10);

fn home(name: &str) -> (std::path::PathBuf, Home) {
    let folder = env::temp_dir().join(format!("swatchbook-link-{name}-{}", process::id()));
    drop(fs::remove_dir_all(&folder));
    (folder.clone(), Home::at(folder))
}

fn edition(text: &str) -> Edition {
    let mut book = Book::default();
    let lamp = Entry::new("oil-lamp").text(text);
    book.add(Kind::new("item", "Items"), [lamp]);
    Edition {
        book,
        ..Edition::default()
    }
}

fn join(home: &Home) -> io::Result<(Result<Joined, Refused>, Receiver<News>)> {
    let (send, news) = channel();
    let game = home
        .games()?
        .into_iter()
        .next()
        .ok_or(io::ErrorKind::NotFound)?;
    let joined = game.join(move |one| drop(send.send(one)));
    Ok((joined, news))
}

fn text(news: &Receiver<News>) -> Option<(String, String)> {
    let News::Edition(edition) = news.recv_timeout(LONG).ok()? else {
        return None;
    };
    let lamp = edition.book.get(&Reference::near("item", "oil-lamp"))?;
    Some((edition.name, lamp.text.clone()))
}

#[test]
fn an_app_gets_the_book_the_walk_and_a_picture() -> io::Result<()> {
    let (folder, home) = home("all");
    let host = Host::open_in(&home, "A quiet night")?;
    host.show(&mut edition("It smells of the sea."));
    let (joined, news) = join(&home)?;
    let Ok(mut joined) = joined else {
        return Err(io::ErrorKind::ConnectionRefused.into());
    };
    let told = |text: &str| Some(("A quiet night".to_owned(), text.to_owned()));
    assert_eq!(text(&news), told("It smells of the sea."));
    host.show(&mut edition("It smells of fish."));
    assert_eq!(
        text(&news),
        told("It smells of fish."),
        "content that is read again"
    );

    joined.tell(&Ask::Back);
    assert_eq!(host.wait(LONG), Some(Asked::Walk(Ask::Back)));
    host.walked(&Walked::default());
    assert!(matches!(news.recv_timeout(LONG), Ok(News::Walked(_))));

    let view = View {
        at: Reference::near("item", "oil-lamp"),
        number: 3,
        size: [640, 400],
        turn: 0.0,
        tilt: 0.0,
        zoom: 1.0,
    };
    joined.tell(&view);
    assert_eq!(host.wait(LONG), Some(Asked::View(view.clone())));
    host.picture(&view, vec![9; 640 * 400 * 4]);
    let frame = news.recv_timeout(LONG);
    assert!(
        matches!(frame, Ok(News::Frame(frame)) if frame.number == 3 && frame.pixels.len() == 1_024_000)
    );
    fs::remove_dir_all(folder)
}

#[test]
fn a_mark_is_kept_in_the_games_file_beside_what_others_wrote() -> io::Result<()> {
    let (folder, home) = home("marks");
    let file = folder.join("book.marks");
    let host = Host::open_in(&home, "A game")?.marks(&file);
    host.show(&mut edition(""));
    let (joined, news) = join(&home)?;
    let mut joined = joined.map_err(|_| io::ErrorKind::ConnectionRefused)?;
    assert!(text(&news).is_some());
    let print = Print::new(["now"]);
    let [lamp, wick] = ["oil-lamp", "wick"].map(|name| Reference::near("item", name));
    fs::write(&file, format!("{wick} {print}\n"))?;
    joined.tell(&Mark {
        at: lamp.clone(),
        print: Some(print),
    });
    let mut wanted = Marks::default();
    wanted.mark(lamp, print);
    wanted.mark(wick, print);
    assert!(matches!(news.recv_timeout(LONG), Ok(News::Marks(marks)) if marks == wanted));
    assert_eq!(fs::read_to_string(&file)?, wanted.to_string());

    let torn = "<<<<<<< ours\n";
    fs::write(&file, torn)?;
    joined.tell(&Mark {
        at: Reference::near("item", "wick"),
        print: None,
    });
    assert!(matches!(news.recv_timeout(LONG), Ok(News::Said(Said(why))) if why.contains("line 1")));
    assert_eq!(fs::read_to_string(&file)?, torn, "nothing is lost");
    fs::remove_dir_all(folder)
}

#[test]
fn an_app_joins_again_after_the_game_has_ended_and_one_app_at_a_time() -> io::Result<()> {
    let (folder, home) = home("again");
    let host = Host::open_in(&home, "A game")?;
    host.show(&mut edition("one"));
    let (first, news) = join(&home)?;
    assert!(first.is_ok() && text(&news).is_some());
    assert_eq!(join(&home)?.0.err(), Some(Refused::Taken));
    drop(host);
    assert!(matches!(news.recv_timeout(LONG), Ok(News::Gone(_))));
    assert_eq!(home.games()?, []);

    let host = Host::open_in(&home, "A game")?;
    host.show(&mut edition("two"));
    let (second, news) = join(&home)?;
    assert!(second.is_ok());
    assert_eq!(text(&news).map(|(_, text)| text), Some("two".to_owned()));
    fs::remove_dir_all(folder)
}

#[test]
fn the_note_of_a_game_that_crashed_is_taken_away() -> io::Result<()> {
    let (folder, home) = home("crash");
    let host = Host::open_in(&home, "A game")?;
    let games = folder.join("games");
    let note = fs::read_dir(&games)?
        .next()
        .ok_or(io::ErrorKind::NotFound)??
        .path();
    let kept = fs::read(&note)?;
    assert!(home.games()?.iter().all(swatchbook_link::Found::runs));
    drop(host);
    fs::write(&note, &kept)?;
    assert!(!home.games()?.iter().any(swatchbook_link::Found::runs));
    assert_eq!(home.games()?, []);
    fs::write(&note, kept)?;
    assert_eq!(join(&home)?.0.err(), Some(Refused::Gone));
    assert_eq!(home.games()?, []);
    fs::remove_dir_all(folder)
}

fn looks_at(name: &str, number: u64) -> View {
    View {
        at: Reference::near("item", name),
        number,
        size: [1, 1],
        turn: 0.0,
        tilt: 0.0,
        zoom: 1.0,
    }
}

#[test]
fn a_game_that_stood_still_draws_each_thing_once_and_forgets_no_step() -> io::Result<()> {
    let (folder, home) = home("still");
    let host = Host::open_in(&home, "A quiet night")?;
    let (joined, news) = join(&home)?;
    let Ok(mut joined) = joined else {
        return Err(io::ErrorKind::ConnectionRefused.into());
    };
    for number in 1..=1000 {
        joined.tell(&looks_at("oil-lamp", number));
        match number {
            300 => joined.tell(&Ask::Back),
            500 => joined.tell(&looks_at("wick", 5000)),
            700 => joined.tell(&Ask::StartOver),
            _ => {}
        }
    }
    joined.tell(&Mark {
        at: Reference::near("item", "oil-lamp"),
        print: None,
    });
    assert!(news.recv_timeout(LONG).is_ok(), "the game heard it all");

    let asked: Vec<_> = std::iter::from_fn(|| host.asked()).collect();
    let expected = [
        Asked::View(looks_at("oil-lamp", 1000)),
        Asked::Walk(Ask::Back),
        Asked::View(looks_at("wick", 5000)),
        Asked::Walk(Ask::StartOver),
    ];
    assert_eq!(asked, expected);
    fs::remove_dir_all(folder)
}

#[derive(Clone)]
struct Dice(i64);

impl World for Dice {
    fn open(&self, _: &Reference) -> bool {
        true
    }

    fn choose(&mut self, _: &Reference) -> Option<Reference> {
        None
    }

    fn facts(&self) -> Vec<Fact> {
        vec![Fact {
            of: Reference::near("fact", "trust"),
            value: self.0,
            most: 50,
        }]
    }

    fn set(&mut self, _: &Reference, value: i64) {
        self.0 = value;
    }

    fn least(&self, _: &Reference) -> i64 {
        -50
    }

    fn outcomes(&self, _: &Reference) -> Vec<Outcome> {
        let (id, words) = ("lose".to_owned(), "You lose".to_owned());
        vec![Outcome { id, words }]
    }

    fn choose_as(&mut self, _: &Reference, _: &str) -> Option<Reference> {
        self.0 -= 5;
        None
    }
}

#[test]
fn a_number_and_a_picked_roll_reach_the_game_and_come_back() -> io::Result<()> {
    let (folder, home) = home("dice");
    let host = Host::open_in(&home, "A quiet night")?;
    let (joined, news) = join(&home)?;
    let mut joined = joined.map_err(|_| io::ErrorKind::ConnectionRefused)?;
    let (mut walk, book) = (Walk::new(Dice(0), ["talk"]), Book::default());
    let roll = Reference::near("talk", "keeper/hail/dice");
    let trust = Reference::near("fact", "trust");
    for (ask, wanted) in [
        (Ask::Set(trust, -30), -30),
        (Ask::ChooseAs(roll, "lose".to_owned()), -35),
    ] {
        joined.tell(&ask);
        assert_eq!(host.wait(LONG), Some(Asked::Walk(ask.clone())));
        host.walked(&ask.answer(&mut walk, &book));
        let Ok(News::Walked(walked)) = news.recv_timeout(LONG) else {
            return Err(io::ErrorKind::TimedOut.into());
        };
        let dials = walked.facts.iter().map(|dial| (dial.value, dial.least));
        assert_eq!(dials.collect::<Vec<_>>(), [(wanted, -50)]);
    }
    fs::remove_dir_all(folder)
}

#[test]
fn an_app_that_joins_later_sees_the_marks_as_they_are_now() -> io::Result<()> {
    let (folder, home) = home("later");
    let file = folder.join("book.marks");
    let host = Host::open_in(&home, "A game")?.marks(&file);
    host.show(&mut edition(""));
    let mut wanted = Marks::default();
    wanted.mark(Reference::near("item", "wick"), Print::new(["now"]));
    fs::write(&file, wanted.to_string())?;
    let (joined, news) = join(&home)?;
    assert!(joined.is_ok() && text(&news).is_some());
    assert!(matches!(news.recv_timeout(LONG), Ok(News::Marks(marks)) if marks == wanted));
    fs::remove_dir_all(folder)
}
