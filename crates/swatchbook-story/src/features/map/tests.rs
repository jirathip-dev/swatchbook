use swatchbook::{Book, Entry, Kind, Link, Reference};

use crate::Map;

fn roads(map: &Map) -> Vec<String> {
    let told = |road: &crate::Road| {
        let through: Vec<_> = road.through.iter().map(ToString::to_string).collect();
        format!(
            "{} > {} {}",
            road.from.name(),
            road.to.name(),
            through.join("+")
        )
    };
    map.roads.iter().map(told).collect()
}

#[test]
fn talks_are_joined_straight_or_by_what_one_gives_and_another_needs() {
    let mut book = Book::default();
    let tell = Entry::new("tell").field("Then", Link::way_to("fact", "fog"));
    let talks = [
        Entry::new("keeper").parts([tell]),
        Entry::new("reef").field("At", Link::way_from("place", "reef")),
        Entry::new("shore").field("After", Link::needs("talk", "reef")),
        Entry::new("weather").field("When", Link::to("fact", "fog").note("not")),
    ];
    book.add(Kind::new("talk", "Talks"), talks);
    book.add(Kind::new("fact", "Facts"), [Entry::new("fog")]);
    let reef = Entry::new("reef")
        .field("Opens with", Link::needs("fact", "fog"))
        .field("Beside", Link::needs("place", "reef"));
    book.add(Kind::new("place", "Places"), [reef]);
    let map = Map::story(&book, ["talk"]);
    assert_eq!(roads(&map), ["keeper > reef fact/fog", "reef > shore "]);
    let shore = map.stop(&Reference::near("talk", "shore"));
    assert_eq!(shore.map(|stop| stop.column), Some(2));
}

#[test]
fn the_inside_of_a_talk_goes_from_line_to_reply_to_line() {
    let mut book = Book::default();
    let ask = Entry::new("ask").field("Leads to", Link::to("talk", "keeper/fog"));
    let again = Entry::new("again").field("Leads to", Link::to("talk", "keeper/hail"));
    let lines = [
        Entry::new("hail").parts([ask]),
        Entry::new("fog").parts([again]),
    ];
    book.add(
        Kind::new("talk", "Talks"),
        [Entry::new("keeper").parts(lines)],
    );
    let map = Map::inside(&book, &Reference::near("talk", "keeper"));
    let columns: Vec<_> = map
        .stops
        .iter()
        .map(|stop| (stop.at.name(), stop.column))
        .collect();
    let wanted = [
        ("keeper/hail", 0),
        ("keeper/hail/ask", 1),
        ("keeper/fog", 2),
        ("keeper/fog/again", 3),
    ];
    assert_eq!(columns, wanted);
    assert!(roads(&map).contains(&"keeper/fog/again > keeper/hail ".to_owned()));
}

#[test]
fn a_fight_stands_on_its_own_map_and_leads_to_each_choice() {
    let mut book = Book::default();
    let eels = Entry::new("eels").parts([Entry::new("win"), Entry::new("lose")]);
    book.add(Kind::new("fight", "Fights"), [eels]);
    let map = Map::inside(&book, &Reference::near("fight", "eels"));
    assert_eq!(roads(&map), ["eels > eels/lose ", "eels > eels/win "]);
}
