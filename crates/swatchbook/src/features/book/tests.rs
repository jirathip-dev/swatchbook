use crate::{Book, Entry, Kind, Reference};

fn names(book: &Book, kind: &str) -> Vec<String> {
    book.of(kind).map(|(at, _)| at.to_string()).collect()
}

#[test]
fn a_kind_keeps_the_games_order_and_can_be_added_to() {
    let mut book = Book::default();
    book.add(Kind::new("item", "Items"), ["wick", "lamp"].map(Entry::new));
    book.add(Kind::new("place", "Places"), [Entry::new("harbour")]);
    book.add(Kind::new("item", "More items"), [Entry::new("bell")]);
    let kinds: Vec<_> = book.kinds().map(|kind| kind.title.as_str()).collect();
    assert_eq!(kinds, ["Items", "Places"]);
    assert_eq!(
        names(&book, "item"),
        ["item/wick", "item/lamp", "item/bell"]
    );
    assert_eq!(names(&book, "quest"), [""; 0]);
}

#[test]
fn the_first_of_two_entries_with_one_name_stays_and_says_so() {
    let mut book = Book::default();
    let second = Entry::new("Oil Lamp").file("items/lamp_2.txt");
    book.add(Kind::new("item", "Items"), [Entry::new("oil-lamp"), second]);
    assert_eq!(names(&book, "item"), ["item/oil-lamp"]);
    let lamp = Reference::near("item", "oil-lamp");
    let gaps = book.gaps();
    let gaps: Vec<_> = gaps
        .of(&lamp)
        .iter()
        .map(|gap| gap.detail.as_str())
        .collect();
    assert_eq!(gaps, ["Left out: `Oil Lamp` items/lamp_2.txt"]);
    assert_eq!(
        book.get(&lamp).map(|entry| entry.title.as_str()),
        Some("oil-lamp")
    );
}
