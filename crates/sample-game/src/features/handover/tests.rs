use swatchbook_wire::{Edition, Torn};

use super::{book, built_in, edition};
use crate::features::content::Item;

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
    assert_eq!(entries, 32);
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
    let changed = |item: &Item| match item.id {
        "glass-eel" => "A glass eel\nIt sings before rain.".to_owned(),
        _ => built_in(item),
    };
    let (before, after) = (book(&built_in), book(&changed));
    let count = |book: &swatchbook::Book| book.gaps().iter().count();
    assert_eq!(count(&after) + 1, count(&before));
}
