use swatchbook::{Entry, Reference};
use swatchbook_story::{BUILT, CARD};
use swatchbook_wire::{Edition, Torn};

use super::{book, built_in, edition};

#[test]
fn the_book_finds_what_was_left_unfinished_on_purpose() {
    let book = book(&built_in);
    let gaps = book.gaps();
    let found: Vec<_> = gaps
        .iter()
        .map(|(at, gap)| format!("{at}: {}", gap.title))
        .collect();
    assert_eq!(
        found,
        [
            "fact/osk-trusts: No way to it",
            "item/glass-eel: No text",
            "item/glass-eel: No way to it",
            "item/tin-whistle: Nothing to show",
            "person/osk: Link to nowhere",
            "talk/eel-song: No way to it",
        ]
    );
}

#[test]
fn the_whole_game_is_in_the_book() {
    let book = book(&built_in);
    let entries: usize = book.kinds().map(|kind| book.of(&kind.id).count()).sum();
    assert_eq!(entries, 40);
}

#[test]
fn the_saved_file_shows_the_same_game() -> Result<(), Torn> {
    let game = edition(&built_in);
    let app = Edition::read(&game.file())?;
    assert_eq!(app.book.gaps(), game.book.gaps());
    assert_eq!(app.book.gaps().iter().count(), 9);
    assert_eq!(app.map(), game.map());
    assert_eq!(app.map().stops.len(), 10);
    assert_eq!(app.walked, game.walked);
    Ok(())
}

#[test]
fn words_that_were_read_again_change_the_book_and_nothing_else() {
    let changed = |path: &str, own: &str| match path {
        "item/glass-eel" => "A glass eel\nIt sings before rain.".to_owned(),
        _ => built_in(path, own),
    };
    let (before, after) = (book(&built_in), book(&changed));
    let count = |book: &swatchbook::Book| book.gaps().iter().count();
    assert_eq!(count(&after) + 1, count(&before));
}

#[test]
fn a_card_is_read_from_its_file_and_can_be_built() {
    let book = book(&built_in);
    let at = |name: &str| Reference::near(CARD, name);
    let goat = book.get(&at("goat"));
    let told = goat.map(|goat| (goat.title.as_str(), goat.group.as_str(), goat.parts.len()));
    assert_eq!(told, Some(("Who takes the goat?", "The harbour", 2)));
    let links = |name| {
        let own = book.get(&at(name)).into_iter().flat_map(Entry::links);
        own.map(|(field, link)| (field.label.clone(), link.to.to_string()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        links("ashore"),
        [(BUILT.to_owned(), "talk/ashore".to_owned())]
    );
    assert_eq!(links("goat"), []);
}
