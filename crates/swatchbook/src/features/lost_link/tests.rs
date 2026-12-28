use crate::{Book, Entry, Kind, Link};

#[test]
fn a_link_to_an_entry_that_is_not_there_is_a_gap() {
    let mut book = Book::default();
    let lamp = Entry::new("oil-lamp")
        .field("Needs", Link::to("item", "wick"))
        .field("Maker", Link::to("person", "tinker"));
    book.add(Kind::new("item", "Items"), [lamp, Entry::new("wick")]);
    let gaps = book.gaps();
    let found: Vec<_> = gaps
        .iter()
        .map(|(at, gap)| (at.name(), gap.detail.as_str()))
        .collect();
    assert_eq!(found, [("oil-lamp", "Maker: person/tinker")]);
}
