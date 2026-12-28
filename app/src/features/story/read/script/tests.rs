use std::collections::BTreeSet;

use swatchbook::{Book, Entry, Kind, Link};
use swatchbook_wire::Edition;

use super::{Piece, changes, script};
use crate::features::desk::Desk;
use crate::features::desk::tests::at;

fn book(more: usize) -> Book {
    let mut book = Book::default();
    let to = |name: &str, line: &str| {
        let line = format!("lamp/{line}");
        Entry::new(name).field("Leads to", Link::to("talk", &line))
    };
    let ask = to("ask", "task")
        .field("When", Link::needs("item", "key"))
        .field("Then", Link::way_to("item", "key").note("taken"))
        .field("Costs", 5);
    let mut lines = vec![
        Entry::new("hello").parts([ask, Entry::new("leave")]),
        Entry::new("task").parts([to("again", "hello")]),
    ];
    let line = |n: usize| Entry::new(format!("more-{n}")).parts([Entry::new("bye")]);
    lines.extend((0..more).map(line));
    book.add(
        Kind::new("talk", "Talks"),
        [Entry::new("lamp").parts(lines)],
    );
    let key = Entry::new("key").title("A brass key");
    book.add(Kind::new("item", "Items"), [key]);
    let choices = [Entry::new("win"), Entry::new("lose")];
    let eels = Entry::new("eels").parts(choices);
    book.add(Kind::new("fight", "Fights"), [eels]);
    book
}

fn told(book: &Book, kind: &str, name: &str, flipped: &[&str]) -> Vec<String> {
    let flipped: BTreeSet<_> = flipped.iter().map(|name| at("talk", name)).collect();
    let pieces = script(book, &at(kind, name), &flipped).into_iter();
    let told = pieces.map(|(depth, piece)| match piece {
        Piece::Line(at) => format!("{depth} {}", at.name()),
        Piece::Choice(at, open) => format!("{depth} > {} {open:?}", at.name()),
        Piece::Again(at) => format!("{depth} back to {}", at.name()),
    });
    told.collect()
}

#[test]
fn a_talk_reads_from_its_first_line_and_never_goes_round_for_ever() {
    let read = told(&book(0), "talk", "lamp", &[]);
    let expected = [
        "0 lamp/hello",
        "0 > lamp/hello/ask Some(true)",
        "1 lamp/task",
        "1 > lamp/task/again Some(true)",
        "2 back to lamp/hello",
        "0 > lamp/hello/leave None",
    ];
    assert_eq!(read, expected);
}

#[test]
fn a_long_talk_opens_where_a_person_clicks() {
    let book = book(3);
    let closed = told(&book, "talk", "lamp", &[]);
    assert!(closed.contains(&"0 > lamp/hello/ask Some(false)".to_owned()));
    assert!(!closed.contains(&"1 lamp/task".to_owned()));
    assert!(
        closed.contains(&"0 lamp/more-2".to_owned()),
        "nothing is lost"
    );
    let opened = told(&book, "talk", "lamp", &["lamp/hello/ask"]);
    assert!(opened.contains(&"1 lamp/task".to_owned()));
}

#[test]
fn a_fight_shows_its_choices() {
    let read = told(&book(0), "fight", "eels", &[]);
    assert_eq!(read, ["0 > eels/win None", "0 > eels/lose None"]);
}

#[test]
fn a_choice_says_what_it_changes_and_not_what_it_asks_for() {
    let mut desk = Desk::default();
    desk.take(Edition {
        book: book(0),
        ..Edition::default()
    });
    let ask = desk.edition.book.get(&at("talk", "lamp/hello/ask"));
    let changes = ask.map(|ask| changes(&desk, &at("talk", "lamp"), ask));
    let expected = ["Then: A brass key (taken)", "Costs: 5"];
    assert_eq!(
        changes.as_deref(),
        Some(&expected.map(ToOwned::to_owned)[..])
    );
}
