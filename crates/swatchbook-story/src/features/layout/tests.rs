use std::collections::{BTreeMap, BTreeSet};

use swatchbook::Reference;

use super::place;
use crate::{Road, Stop};

fn at(name: &str) -> Reference {
    Reference::near("talk", name)
}

fn placed(names: &[&str], roads: &[(&str, &str)]) -> BTreeMap<String, (u16, u16)> {
    let road = |(from, to): &(&str, &str)| Road {
        from: at(from),
        to: at(to),
        through: BTreeSet::new(),
    };
    let roads: Vec<_> = roads.iter().map(road).collect();
    let stops = place(names.iter().map(|name| at(name)).collect(), &roads);
    let spot = |Stop { at, column, row }: Stop| (at.name().to_owned(), (column, row));
    stops.into_iter().map(spot).collect()
}

fn column(placed: &BTreeMap<String, (u16, u16)>, name: &str) -> Option<u16> {
    placed.get(name).map(|(column, _)| *column)
}

#[test]
fn a_stop_comes_after_everything_that_leads_to_it() {
    let roads = [("a", "b"), ("b", "c"), ("a", "c"), ("c", "d")];
    let placed = placed(&["d", "c", "b", "a"], &roads);
    let columns = ["a", "b", "c", "d"].map(|name| column(&placed, name));
    assert_eq!(columns, [Some(0), Some(1), Some(2), Some(3)]);
}

#[test]
fn a_circle_still_has_a_beginning_and_an_end() {
    let round = placed(&["a", "b", "c"], &[("a", "b"), ("b", "c"), ("c", "a")]);
    let columns = ["a", "b", "c"].map(|name| column(&round, name));
    assert_eq!(columns, [Some(0), Some(1), Some(2)]);
}

#[test]
fn rows_are_put_so_that_roads_do_not_cross() {
    let placed = placed(&["a", "b", "x", "y"], &[("a", "y"), ("b", "x")]);
    let row = |name: &str| placed.get(name).map(|(_, row)| *row);
    assert_eq!(row("a") < row("b"), row("y") < row("x"));
}

#[test]
fn no_two_stops_share_a_spot() {
    let names = ["a", "b", "c", "d", "e"];
    let placed = placed(&names, &[("a", "b"), ("a", "c"), ("d", "c")]);
    let spots: BTreeSet<_> = placed.values().collect();
    assert_eq!(spots.len(), names.len());
}

#[test]
fn many_ways_that_split_and_join_are_gone_through_once() {
    const SPLITS: usize = 200;
    let mut names = vec!["a0".to_owned()];
    let mut roads = Vec::new();
    for n in 0..SPLITS {
        let [a, b, c, next] =
            [("a", n), ("b", n), ("c", n), ("a", n + 1)].map(|(name, n)| format!("{name}{n}"));
        names.extend([b.clone(), c.clone(), next.clone()]);
        roads.extend([
            (a.clone(), b.clone()),
            (b, c.clone()),
            (c, next.clone()),
            (a, next),
        ]);
    }
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let roads: Vec<_> = roads
        .iter()
        .map(|(from, to)| (from.as_str(), to.as_str()))
        .collect();
    let placed = placed(&names, &roads);
    assert_eq!(column(&placed, "a1"), Some(3));
    assert_eq!(
        column(&placed, &format!("a{SPLITS}")).map(usize::from),
        Some(3 * SPLITS)
    );
}
