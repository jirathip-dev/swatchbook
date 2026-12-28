use crate::{Book, Entry, Kind, PICTURE};

#[test]
fn an_entry_that_the_game_cannot_draw_is_a_gap() {
    let mut book = Book::default();
    let items = [Entry::new("oil-lamp").drawn(true), Entry::new("wick")];
    book.add(Kind::new("item", "Items").expects([PICTURE]), items);
    let gaps = book.gaps();
    let found: Vec<_> = gaps.iter().map(|(at, _)| at.name()).collect();
    assert_eq!(found, ["wick"]);
}
