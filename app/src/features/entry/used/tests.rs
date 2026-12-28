use swatchbook::{Book, Entry, Kind, Link};

use super::by_kind;
use crate::features::desk::tests::at;

#[test]
fn each_thing_that_uses_it_stands_once_under_its_kind() {
    let mut book = Book::default();
    let key = Entry::new("key").field("Fits", Link::to("item", "key"));
    let ring = Entry::new("ring").field("Holds", Link::to("item", "key"));
    book.add(Kind::new("item", "Items"), [key, ring]);
    let take = Entry::new("take").field("Then", Link::to("item", "key").note("taken"));
    let ask = Entry::new("ask").field("When", Link::needs("item", "key"));
    let again = Entry::new("again").field("When", Link::needs("item", "key"));
    let osk = Entry::new("osk").parts([ask, take, again]);
    book.add(Kind::new("talk", "Talks"), [osk]);
    book.add(Kind::new("quest", "Quests"), [Entry::new("fog")]);

    let one = |title: &str, home, how: &[&str]| {
        let how = how.iter().map(ToString::to_string).collect();
        (title.to_owned(), vec![(home, how)])
    };
    let used = by_kind(&book, &at("item", "key"));
    let items = one("Items", at("item", "ring"), &["Holds"]);
    let talks = one("Talks", at("talk", "osk"), &["When", "Then taken"]);
    assert_eq!(used, [items, talks]);
    assert_eq!(by_kind(&book, &at("quest", "fog")), []);
}
