use swatchbook::{Book, Entry, Kind, Link, Reference};

use super::{Area, Chart, boxes, tiles};
use crate::Map;

fn at(name: &str) -> Reference {
    Reference::near("talk", name)
}

fn chart() -> Chart {
    let mut book = Book::default();
    let after =
        |name: &str, first: &str| Entry::new(name).field("After", Link::needs("talk", first));
    let talks = [
        Entry::new("hail"),
        after("row", "hail"),
        after("sing", "hail"),
        after("ring", "row"),
        Entry::new("alone"),
    ];
    book.add(Kind::new("talk", "Talks"), talks);
    Chart::new(&Map::story(&book, ["talk"]))
}

fn apart(all: &[Area]) -> bool {
    let meets = |a: &Area, b: &Area| {
        a.left < b.right() - 0.5
            && b.left < a.right() - 0.5
            && a.top < b.bottom() - 0.5
            && b.top < a.bottom() - 0.5
    };
    let mut pairs = all.iter().enumerate();
    pairs.all(|(n, a)| all.iter().skip(n + 1).all(|b| !meets(a, b)))
}

#[test]
fn stops_lie_apart_inside_the_chart_and_loose_ones_below() {
    let chart = chart();
    let all: Vec<_> = chart.stops.values().copied().collect();
    assert_eq!(all.len(), 5);
    assert!(apart(&all));
    let [wide, high] = chart.size;
    assert!(
        all.iter()
            .all(|area| area.right() <= wide && area.bottom() <= high)
    );
    let alone = chart.stops.get(&at("alone")).map(|area| area.top);
    assert_eq!(alone, chart.loose);
    let above = chart
        .stops
        .values()
        .filter(|area| Some(area.top) < chart.loose);
    assert_eq!(above.count(), 4);
}

#[test]
fn arrow_keys_reach_the_stop_beside() {
    let chart = chart();
    let step = |from: &str, way| chart.beside(Some(&at(from)), way).cloned();
    assert_eq!(step("row", [1.0, 0.0]), Some(at("ring")));
    assert_eq!(step("ring", [-1.0, 0.0]), Some(at("row")));
    assert_eq!(step("row", [0.0, 1.0]), Some(at("sing")));
    assert_eq!(step("ring", [1.0, 0.0]), None);
    assert!(chart.beside(None, [1.0, 0.0]).is_some());
    assert_eq!(Chart::default().beside(None, [1.0, 0.0]), None);
}

#[test]
fn any_number_of_boxes_fits_any_room() {
    for [wide, high] in [[1000.0, 700.0], [500.0, 330.0], [2000.0, 1500.0]] {
        for count in 1..16 {
            let all = boxes(count, [wide, high]);
            let inside = all
                .iter()
                .all(|own| own.right() <= wide && own.bottom() <= high);
            assert!(all.len() == count && inside && apart(&all), "{count}");
        }
    }
}

#[test]
fn tiles_shrink_until_all_of_them_fit() {
    for count in [1, 20, 80, 160] {
        let all = tiles(count, [200.0, 100.0], 30.0);
        assert!(
            all.iter()
                .all(|own| own.right() <= 200.0 && own.bottom() <= 100.0)
                && apart(&all),
            "{count}"
        );
        assert!(all.first().is_some_and(|own| own.holds(own.left, own.top)));
    }
}
