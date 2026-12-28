use super::book;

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
