use swatchbook::{Book, Reference};

use crate::{BUILT, CARD, Card, WANTS, add_cards};

fn goat(changes: &str) -> Card {
    Card::new("goat")
        .title("Who takes the goat?")
        .text("It will not go back on the ship.")
        .place("The harbour")
        .wants("somewhere quiet to keep a goat")
        .who("Maud", "quiet, and says so twice")
        .choice("Maud takes it", changes)
        .choice("Osk takes it", "")
}

fn book(cards: impl IntoIterator<Item = Card>) -> Book {
    let mut book = Book::default();
    add_cards(&mut book, cards);
    book
}

#[test]
fn a_card_is_an_entry_with_its_choices_as_parts_and_no_gaps() {
    let book = book([goat("The lighthouse has a goat.")]);
    let at = Reference::near(CARD, "goat");
    let parts: Vec<_> = book.parts(&at).map(|(at, _)| at.to_string()).collect();
    let choices = ["card/goat", "card/goat/choice-1", "card/goat/choice-2"];
    assert_eq!(parts, choices);
    let fields = book.get(&at).into_iter().flat_map(|own| &own.fields);
    let told: Vec<_> = fields
        .map(|field| (field.label.as_str(), field.value.words()))
        .collect();
    let goat = "somewhere quiet to keep a goat".to_owned();
    let quiet = "wants quiet, and says so twice".to_owned();
    assert_eq!(told, [(WANTS, goat), ("Maud", quiet)]);
    assert_eq!(book.gaps().iter().count(), 0);
}

#[test]
fn an_approval_ends_when_anything_on_the_card_changes() {
    let at = Reference::near(CARD, "goat");
    let print = |card| {
        let book = book([card]);
        book.print(&at, &book.gaps())
    };
    let before = print(goat("The lighthouse has a goat."));
    assert!(before.is_some());
    assert_eq!(before, print(goat("The lighthouse has a goat.")));
    assert_ne!(before, print(goat("Maud moves out.")));
    assert_ne!(before, print(goat("").wants("a rope")));
}

#[test]
fn a_card_that_was_built_as_something_that_is_not_there_is_a_gap() {
    let book = book([goat("").built("talk", "goat")]);
    let gaps = book.gaps();
    let found: Vec<_> = gaps.iter().map(|(_, gap)| gap.detail.clone()).collect();
    assert_eq!(found, [format!("{BUILT}: talk/goat")]);
}
