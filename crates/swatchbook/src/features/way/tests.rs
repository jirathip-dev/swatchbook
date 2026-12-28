use crate::{Book, Entry, Kind, Link, WAY};

fn lost(book: &Book) -> Vec<String> {
    let gaps = book.gaps();
    let ways = gaps.iter().filter(|(_, gap)| gap.title == WAY.title);
    ways.map(|(at, _)| at.to_string()).collect()
}

fn items() -> Kind {
    Kind::new("item", "Items").expects([WAY])
}

#[test]
fn a_thing_is_reached_from_the_start_or_through_what_leads_to_it() {
    let mut book = Book::default();
    let entries = [
        Entry::new("map")
            .start(true)
            .field("Shows", Link::way_to("item", "key")),
        Entry::new("key"),
        Entry::new("pearl").field("Lies in", Link::way_from("place", "reef")),
        Entry::new("bell").field("Hangs in", Link::to("place", "reef")),
        Entry::new("door").field("Opens with", Link::needs("item", "key")),
    ];
    book.add(items(), entries);
    book.add(Kind::new("place", "Places"), [Entry::new("reef")]);
    assert_eq!(lost(&book), ["item/bell", "item/door"]);
}

#[test]
fn two_things_that_only_lead_to_each_other_are_both_lost() {
    let mut book = Book::default();
    let entries = [
        Entry::new("egg").field("Hatches", Link::way_to("item", "hen")),
        Entry::new("hen").field("Lays", Link::way_to("item", "egg")),
        Entry::new("feather").field("Falls from", Link::way_from("item", "goose")),
    ];
    book.add(items(), entries);
    assert_eq!(lost(&book), ["item/egg", "item/feather", "item/hen"]);
}
