use crate::{Book, Check, Entry, Kind, TEXT};

const PRICE: Check = Check {
    title: "No price",
    find: |book, kind| {
        let free = book.of(&kind.id).filter(|(_, entry)| {
            let mut labels = entry.fields.iter().map(|field| field.label.as_str());
            !labels.any(|label| label == "Price")
        });
        free.map(|(at, _)| (at.clone(), "Nobody can sell it".to_owned()))
            .collect()
    },
};

fn found(book: &Book) -> Vec<String> {
    let gaps = book.gaps();
    let all = gaps.iter();
    all.map(|(at, gap)| format!("{at}: {}: {}", gap.title, gap.detail))
        .collect()
}

#[test]
fn a_game_adds_a_check_of_its_own_and_a_gap_it_found_itself() {
    let mut book = Book::default();
    let items = [
        Entry::new("oil-lamp")
            .field("Price", 4)
            .gap("Too bright", "It outshines the moon"),
        Entry::new("wick"),
    ];
    book.add(Kind::new("item", "Items").expects([PRICE]), items);
    assert_eq!(
        found(&book),
        [
            "item/oil-lamp: Too bright: It outshines the moon",
            "item/wick: No price: Nobody can sell it",
        ]
    );
}

#[test]
fn a_kind_is_only_asked_for_what_it_expects() {
    let mut book = Book::default();
    book.add(Kind::new("mode", "Modes"), [Entry::new("calm")]);
    assert_eq!(found(&book), [""; 0]);
    book.add(
        Kind::new("item", "Items").expects([TEXT]),
        [Entry::new("wick")],
    );
    assert_eq!(found(&book).len(), 1);
}
