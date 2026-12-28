use swatchbook_wire::{Edition, Torn};

use super::{book, edition};

#[test]
fn the_book_finds_what_was_left_unfinished_on_purpose() {
    let book = book();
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
    let book = book();
    let entries: usize = book.kinds().map(|kind| book.of(&kind.id).count()).sum();
    assert_eq!(entries, 32);
}

#[test]
fn the_saved_file_shows_the_same_game() -> Result<(), Torn> {
    let game = edition();
    let app = Edition::read(&game.file())?;
    assert_eq!(app.book.gaps(), game.book.gaps());
    assert_eq!(app.book.gaps().iter().count(), 9);
    assert_eq!(app.map(), game.map());
    assert_eq!(app.map().stops.len(), 10);
    assert_eq!(app.walked, game.walked);
    Ok(())
}
