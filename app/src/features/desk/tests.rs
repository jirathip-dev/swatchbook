use swatchbook::{Book, Entry, Kind, Marks, Reference, State, TEXT};
use swatchbook_wire::Edition;

use super::{Desk, Source};

pub(crate) fn at(kind: &str, name: &str) -> Reference {
    Reference::near(kind, name)
}

pub(crate) fn edition(name: &str, text: &str) -> Edition {
    let mut book = Book::default();
    let items = [
        Entry::new("oil-lamp").title("Oil lamp").text(text),
        Entry::new("wick").title("Wick").field("Weight", 7),
    ];
    book.add(Kind::new("item", "Items").expects([TEXT]), items);
    let reef = Entry::new("reef")
        .title("The reef")
        .text("Black rock in the sea.");
    book.add(Kind::new("place", "Places"), [reef]);
    Edition {
        name: name.to_owned(),
        book,
        ..Edition::default()
    }
}

pub(crate) fn desk() -> Desk {
    let mut desk = Desk::default();
    desk.take(edition("A game", "It smells of the sea."));
    desk
}

fn fine(desk: &mut Desk, at: &Reference) {
    let mut marks = Marks::default();
    if let Some(print) = desk.prints.get(at) {
        marks.mark(at.clone(), *print);
    }
    desk.mark(marks);
}

#[test]
fn a_mark_hides_a_gap_until_the_thing_changes() {
    let mut desk = desk();
    let (lamp, wick) = (at("item", "oil-lamp"), at("item", "wick"));
    assert_eq!((desk.open_gaps(&wick), desk.state(&wick)), (1, State::New));
    fine(&mut desk, &wick);
    assert_eq!((desk.open_gaps(&wick), desk.state(&wick)), (0, State::Fine));
    fine(&mut desk, &lamp);
    let marks = desk.edition.marks.clone();
    let changed = Edition {
        marks,
        ..edition("A game", "It smells of fish.")
    };
    desk.take(changed);
    assert_eq!(desk.state(&lamp), State::Changed);
}

#[test]
fn content_that_is_read_again_leaves_a_person_where_they_were() {
    let mut desk = desk();
    desk.at = Some(at("item", "wick"));
    desk.past = vec![at("place", "reef"), at("item", "gone")];
    desk.take(edition("A game", "Changed."));
    assert_eq!(desk.at, Some(at("item", "wick")));
    assert_eq!(desk.past, [at("place", "reef")]);
    desk.take(edition("Another game", ""));
    assert_eq!((desk.at, desk.past.len()), (None, 0));
}

#[test]
fn the_app_can_be_told_where_to_open() {
    let opened = |go: &str| {
        let mut desk = Desk {
            go: Some(go.to_owned()),
            source: Source::Running(1),
            ..Desk::default()
        };
        desk.take(edition("A game", ""));
        (
            desk.page,
            desk.at.map(|at| at.to_string()),
            desk.said.is_some(),
        )
    };
    assert_eq!(opened("gaps"), ("Gaps", None, false));
    assert_eq!(
        opened("item/wick"),
        ("Things", Some("item/wick".to_owned()), false)
    );
    assert_eq!(opened("item/anchor"), ("", None, true));
}

#[test]
fn a_place_that_the_last_book_lacks_is_kept_for_the_game_that_runs() {
    let mut desk = Desk {
        go: Some("item/wick".to_owned()),
        ..Desk::default()
    };
    desk.take(Edition::default());
    assert_eq!((desk.at.clone(), desk.said.clone()), (None, None));
    desk.source = Source::Running(1);
    desk.take(edition("A game", ""));
    assert_eq!(desk.at, Some(at("item", "wick")));
}

#[test]
fn a_thing_without_a_picture_shows_its_place_and_one_with_a_picture_itself() {
    let mut book = Book::default();
    let place = |name: &str, drawn| Entry::new(name).drawn(drawn);
    let places = [place("reef", true), place("cave", false)];
    book.add(Kind::new("place", "Places"), places);
    let talk = |name: &str, group: &str| Entry::new(name).group(group);
    let talks = [
        talk("bell", "reef"),
        talk("crab", "reef").drawn(true),
        talk("echo", "cave"),
        talk("eels", ""),
    ];
    book.add(Kind::new("talk", "Talks"), talks);
    let mut desk = Desk::default();
    desk.take(Edition {
        book,
        talks: vec!["talk".to_owned()],
        ..Edition::default()
    });
    for (name, shown) in [
        ("bell", Some(at("place", "reef"))),
        ("crab", Some(at("talk", "crab"))),
        ("echo", None),
        ("eels", None),
    ] {
        desk.at = Some(at("talk", name));
        assert_eq!(desk.shown(), shown, "{name}");
    }
}
