use swatchbook::{Book, Entry, Kind, Link, Links};
use swatchbook_story::{Card, Chapter, add_cards, add_chapters};
use swatchbook_wire::Edition;

use super::{Listed, Places};
use crate::features::desk::tests::at;

fn entries(names: &[&str], group: &str) -> Vec<Entry> {
    let entry = |name: &&str| Entry::new(*name).group(group);
    names.iter().map(entry).collect()
}

fn edition(talks: bool) -> Edition {
    let mut book = Book::default();
    let place = |name: &str, title: &str| {
        let roads = Link::to("place", "harbour");
        Entry::new(name).title(title).field("Roads", roads)
    };
    let places = [
        place("harbour", "The harbour"),
        place("reef", "The reef"),
        place("cave", "The cave"),
    ];
    book.add(Kind::new("place", "Places"), places);
    let person = |name: &str, link| Entry::new(name).field("Found at", link);
    let people = [
        person("maud", Link::way_from("place", "harbour")),
        person("osk", Link::to("place", "harbour")),
        person("pim", Link::to("place", "reef")),
        person("ines", Link::way_to("place", "reef")),
        person("tam", Link::to("place", "reef").note("not")),
        person("bo", Link::needs("place", "reef")),
    ];
    book.add(Kind::new("person", "People"), people);
    let quests = entries(&["fog"], "The harbour");
    book.add(Kind::new("quest", "Quests"), quests);
    if talks {
        let mut all = entries(&["steps", "ashore"], "The harbour");
        all.extend(entries(&["bell"], "The reef"));
        book.add(Kind::new("talk", "Talks"), all);
    }
    book.add(Kind::new("item", "Items"), [Entry::new("key")]);
    let kinds = |kind: &str, on: bool| on.then(|| kind.to_owned()).into_iter().collect();
    Edition {
        book,
        talks: kinds("talk", talks),
        more: kinds("quest", true),
        ..Edition::default()
    }
}

fn told(places: &Places) -> Vec<String> {
    let line = |place: &super::Place| {
        let counts = places.kinds.iter().map(|kind| place.count(kind));
        let counts: Vec<_> = counts.map(|count| count.to_string()).collect();
        format!("{}: {}", place.name, counts.join(" "))
    };
    places.all.iter().map(line).collect()
}

#[test]
fn the_thinnest_place_comes_first_even_with_nothing_in_it() {
    let places = Places::new(&edition(true));
    assert_eq!(places.kinds, ["talk", "quest", "person"]);
    let counts = ["The cave: 0 0 0", "The reef: 1 0 1", "The harbour: 2 1 2"];
    assert_eq!(told(&places), counts);
    let rest = places.rest.as_ref();
    let rest = rest.map(|rest| (rest.count("person"), rest.total()));
    assert_eq!(rest, Some((3, 3)), "whoever names no place is not lost");
}

#[test]
fn a_game_without_talks_shows_the_kinds_that_it_has() {
    let places = Places::new(&edition(false));
    assert_eq!(places.kinds, ["quest", "person"]);
    let counts = ["The cave: 0 0", "The reef: 0 1", "The harbour: 1 2"];
    assert_eq!(told(&places), counts);
}

#[test]
fn a_count_lists_exactly_what_it_counted() {
    let places = Places::new(&edition(true));
    let listed = Listed {
        place: at("group", "the-harbour"),
        kind: "person".to_owned(),
    };
    let own = |name| places.holds(&listed, &at("person", name));
    assert!(own("maud") && own("osk") && !own("pim"));
    assert!(!places.holds(&listed, &at("talk", "steps")));
}

#[test]
fn a_thing_stands_for_its_place_only_if_it_has_just_one() {
    let mut edition = edition(true);
    let both = [Link::to("place", "reef"), Link::to("place", "cave")];
    let both = Entry::new("crab").field("Found at", both.into_iter().collect::<Links>());
    let kind = Kind::new("animal", "Animals");
    edition.book.add(kind, [both]);
    let places = Places::new(&edition);
    let site = |kind, name| places.site_of(&at(kind, name)).cloned();
    assert_eq!(site("person", "pim"), Some(at("place", "reef")));
    assert_eq!(site("talk", "steps"), Some(at("place", "harbour")));
    assert_eq!(site("animal", "crab"), None);
    assert_eq!(site("item", "key"), None);
}

#[test]
fn chapters_that_are_no_places_make_no_kind_of_thing_a_place() {
    let mut book = Book::default();
    let mut talks = Vec::new();
    for chapter in ["The storm", "The lamp", "The morning"] {
        talks.push(Entry::new(chapter).group(chapter));
    }
    book.add(Kind::new("talk", "Talks"), talks);
    let lamp = Entry::new("lamp").title("The lamp");
    let wick = Entry::new("wick").field("Burns in", Link::to("item", "lamp"));
    book.add(Kind::new("item", "Items"), [lamp, wick]);
    let places = Places::new(&Edition {
        book,
        talks: vec!["talk".to_owned()],
        ..Edition::default()
    });
    assert_eq!(places.kinds, ["talk"]);
    assert_eq!(told(&places).len(), 3);
}

#[test]
fn a_game_that_names_no_place_has_nothing_to_count() {
    let mut book = Book::default();
    book.add(Kind::new("item", "Items"), [Entry::new("key")]);
    let places = Places::new(&Edition {
        book,
        ..Edition::default()
    });
    assert_eq!(places, Places::default());
}

#[test]
fn plans_and_chapters_make_no_place_look_fuller() {
    let mut edition = edition(true);
    let before = Places::new(&edition);
    let goat = Card::new("goat").place("The cave");
    add_cards(&mut edition.book, [goat]);
    let harbour = Chapter::new("one").scene("card", "goat");
    add_chapters(&mut edition.book, [harbour]);
    assert_eq!(Places::new(&edition), before);
}
