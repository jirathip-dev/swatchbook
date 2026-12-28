use crate::{Book, Entry, Kind, Link, Reference, WAY};

fn told(book: &Book) -> Vec<String> {
    let gaps = book.gaps();
    let all = gaps.iter();
    all.map(|(at, gap)| format!("{at}: {}: {}", gap.title, gap.detail))
        .collect()
}

fn book() -> Book {
    let mut book = Book::default();
    let ask = Entry::new("Ask")
        .title("Ask about the fog")
        .field("Gives", Link::way_to("item", "bell"));
    let hail = Entry::new("hail").text("Who goes there?").parts([ask]);
    let talk = Entry::new("keeper")
        .parts([hail])
        .field("Then", Link::to("talk", "keeper/hail/ask"));
    book.add(Kind::new("talk", "Talks"), [talk]);
    book.add(
        Kind::new("item", "Items").expects([WAY]),
        [Entry::new("bell")],
    );
    book
}

#[test]
fn a_part_has_a_reference_that_finds_it_and_the_entry_that_holds_it() {
    let book = book();
    let ask = Reference::near("talk", "keeper/hail/ask");
    assert_eq!(
        book.get(&ask).map(|part| part.title.as_str()),
        Some("Ask about the fog")
    );
    assert_eq!(book.home(&ask), Some(Reference::near("talk", "keeper")));
    let lost = Reference::near("talk", "keeper/ask");
    assert!(book.get(&lost).is_none());
    assert_eq!(book.home(&Reference::near("talk", "nobody/ask")), None);
}

#[test]
fn a_link_in_a_part_says_which_part_and_is_a_way_from_the_whole() {
    let book = book();
    assert_eq!(told(&book), [""; 0]);
    let users = book.users(&Reference::near("item", "bell"));
    let by: Vec<_> = users.iter().map(|user| user.by.to_string()).collect();
    assert_eq!(by, ["talk/keeper/hail/ask"]);
}

#[test]
fn gaps_in_parts_are_found_where_they_are() {
    let mut book = Book::default();
    let step = |name: &str| Entry::new(name).field("Needs", Link::to("item", "bell"));
    let steps = [
        step("wait"),
        Entry::new("wait"),
        Entry::new("sail").gap("Too long", "Nine days"),
    ];
    book.add(
        Kind::new("quest", "Quests"),
        [Entry::new("fog").parts(steps)],
    );
    book.report(Reference::near("quest", "fog/sail"), "Unreachable", "");
    book.report(Reference::near("quest", "tide"), "Unreachable", "");
    assert_eq!(
        told(&book),
        [
            "quest/fog: Name used twice: quest/fog/wait",
            "quest/fog/sail: Too long: Nine days",
            "quest/fog/sail: Unreachable: ",
            "quest/fog/wait: Link to nowhere: Needs: item/bell",
        ]
    );
}
