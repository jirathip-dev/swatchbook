use crate::{Book, Entry, Kind, TEXT};

#[test]
fn an_entry_with_blank_text_is_a_gap() {
    let mut book = Book::default();
    let items = [
        Entry::new("oil-lamp").text("It smells of the sea."),
        Entry::new("wick").text(" "),
        Entry::new("tin"),
    ];
    book.add(Kind::new("item", "Items").expects([TEXT]), items);
    let gaps = book.gaps();
    let found: Vec<_> = gaps.iter().map(|(at, _)| at.name()).collect();
    assert_eq!(found, ["tin", "wick"]);
}
