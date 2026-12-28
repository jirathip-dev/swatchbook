use swatchbook::{Book, Entry, Kind, Link, Reference};

use crate::{Groups, Map};

fn at(name: &str) -> Reference {
    Reference::near("talk", name)
}

fn book() -> Book {
    let mut book = Book::default();
    let talk = |name: &str, group: &str, after: &str| {
        let entry = Entry::new(name).group(group);
        entry.field("After", Link::needs("talk", after))
    };
    let talks = [
        talk("hail", "The harbour", ""),
        talk("row", "The harbour", "hail"),
        talk("ring", "The reef", "row"),
        talk("rest", "The reef", "ring"),
        talk("home", "The harbour", "rest"),
        talk("song", "", "hail"),
    ];
    book.add(Kind::new("talk", "Talks"), talks);
    book
}

#[test]
fn groups_keep_the_games_order_and_count_the_roads_between_them() {
    let book = book();
    let groups = Groups::new(&book, &Map::story(&book, ["talk"]));
    let all: Vec<_> = groups
        .all
        .iter()
        .map(|group| (group.name.as_str(), group.stops.len()))
        .collect();
    assert_eq!(all, [("The harbour", 3), ("The reef", 2), ("Talks", 1)]);
    let roads = groups.roads.iter();
    let roads: Vec<_> = roads
        .map(|((from, to), count)| (from.name(), to.name(), *count))
        .collect();
    let wanted = [
        ("the-harbour", "talks", 1),
        ("the-harbour", "the-reef", 1),
        ("the-reef", "the-harbour", 1),
    ];
    assert_eq!(roads, wanted);
}

#[test]
fn a_part_shows_its_own_stops_and_each_neighbour_once_on_either_side() {
    let book = book();
    let map = Map::story(&book, ["talk"]);
    let groups = Groups::new(&book, &map);
    let reef = groups.of(&at("ring"));
    let part = reef.map_or_default(|reef| groups.part(&map, reef));
    let stops: Vec<_> = part
        .stops
        .iter()
        .map(|stop| (stop.at.name(), stop.column))
        .collect();
    let wanted = [
        ("ring", 1),
        ("rest", 2),
        ("the-harbour/to", 3),
        ("the-harbour/from", 0),
    ];
    assert_eq!(stops, wanted);
    let beside = part.stops.last().and_then(|stop| groups.beside(&stop.at));
    assert_eq!(beside.map(|group| group.name.as_str()), Some("The harbour"));
    assert_eq!(groups.beside(&at("ring")), None);
}
