use swatchbook::Reference;

use super::{Only, Row, Search, step};
use crate::features::desk::Desk;
use crate::features::desk::tests::{at, desk};

fn found(desk: &Desk, search: &Search) -> Vec<String> {
    let rows = search.rows(desk).into_iter();
    rows.map(|row| match row {
        Row::Kind(title, count) => format!("{title} {count}"),
        Row::Entry(at) => at.to_string(),
    })
    .collect()
}

#[test]
fn a_search_finds_words_anywhere_and_hides_empty_kinds() {
    let desk = desk();
    let search = |words: &str| Search {
        words: words.to_owned(),
        ..Search::default()
    };
    assert_eq!(found(&desk, &search("")).len(), 5);
    assert_eq!(
        found(&desk, &search("SEA rock")),
        ["Places 1", "place/reef"]
    );
    assert_eq!(found(&desk, &search("item/wick")), ["Items 1", "item/wick"]);
    assert_eq!(found(&desk, &search("7")), ["Items 1", "item/wick"]);
    assert_eq!(found(&desk, &search("whale")), [""; 0]);
}

#[test]
fn filters_go_by_kind_and_gap() {
    let desk = desk();
    let only = |only, kind: Option<&str>| Search {
        only,
        kind: kind.map(ToOwned::to_owned),
        ..Search::default()
    };
    assert_eq!(
        found(&desk, &only(Only::All, Some("place"))),
        ["Places 1", "place/reef"]
    );
    assert_eq!(
        found(&desk, &only(Only::Gaps, None)),
        ["Items 1", "item/wick"]
    );
    assert_eq!(found(&desk, &only(Only::Changed, None)), [""; 0]);
    assert_eq!(found(&desk, &only(Only::New, None)).len(), 5);
}

#[test]
fn a_step_jumps_over_the_names_of_kinds_and_stops_at_the_ends() {
    let rows = Search::default().rows(&desk());
    let [lamp, wick]: [Reference; 2] = ["oil-lamp", "wick"].map(|name| at("item", name));
    let reef = at("place", "reef");
    assert_eq!(step(&rows, None, 1).as_ref(), Some(&lamp));
    assert_eq!(step(&rows, Some(&wick), 1).as_ref(), Some(&reef));
    assert_eq!(step(&rows, Some(&reef), 12).as_ref(), Some(&reef));
    assert_eq!(step(&rows, Some(&lamp), -1).as_ref(), Some(&lamp));
    assert_eq!(step(&[], None, 1), None);
}
