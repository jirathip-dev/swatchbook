use swatchbook::{Book, Entry, Kind, Marks, Print};
use swatchbook_story::{CARD, Card, Chapter, WANTS, add_cards, add_chapters};
use swatchbook_wire::Edition;

use super::Telling;
use crate::features::desk::Desk;
use crate::features::desk::tests::at;
use crate::features::story::maps::Maps;

fn desk(chapters: bool) -> Desk {
    let mut book = Book::default();
    let place = |name: &str, title: &str| Entry::new(name).title(title);
    let places = [place("light", "The lighthouse"), place("pier", "The pier")];
    book.add(Kind::new("place", "Places"), places);
    let talk = |name: &str, group: &str| Entry::new(name).group(group);
    let talks = [
        talk("eels", "The pier"),
        talk("ashore", "The pier"),
        talk("lamp", "The lighthouse"),
        talk("steps", "The pier").field(WANTS, "a bell"),
        talk("counter", "The pier"),
    ];
    book.add(Kind::new("talk", "Talks"), talks);
    if chapters {
        let dark = Chapter::new("dark").title("A dark lamp").wants("light");
        let dark = dark.scene("talk", "lamp").side("talk", "steps");
        let dark = dark.scene("talk", "gone").scene("talk", "counter");
        let end = Chapter::new("end").scene("talk", "ashore");
        add_chapters(&mut book, [dark, end]);
    }
    let mut desk = Desk::default();
    desk.take(Edition {
        book,
        talks: vec!["talk".to_owned()],
        ..Edition::default()
    });
    desk
}

fn telling(desk: &Desk) -> Telling {
    let mut maps = Maps::default();
    maps.take(desk);
    Telling::new(&desk.edition, &maps.groups)
}

fn names(telling: &Telling) -> Vec<&str> {
    telling.scenes.iter().map(|scene| scene.at.name()).collect()
}

#[test]
fn next_follows_the_main_story_from_one_chapter_to_the_next() {
    let telling = telling(&desk(true));
    assert!(telling.told);
    let scenes = ["lamp", "steps", "counter", "ashore", "eels"];
    assert_eq!(names(&telling), scenes, "a scene that is gone is left out");
    assert_eq!(telling.sides(0), [1]);
    let next: Vec<_> = (0..5).map(|place| telling.next(place)).collect();
    assert_eq!(next, [Some(2), Some(2), Some(3), None, None]);
    assert_eq!((telling.first(1), telling.sides(1)), (Some(3), Vec::new()));
}

#[test]
fn one_line_says_the_chapter_the_place_and_what_the_player_wants() {
    let desk = desk(true);
    let telling = telling(&desk);
    let line = |name| telling.whereabouts(&desk, &at("talk", name)).join(" | ");
    let lamp = "Chapter 1 of 2: A dark lamp | The lighthouse | You want: light";
    assert_eq!(line("lamp"), lamp);
    assert!(line("steps").ends_with("The pier | You want: a bell"));
    assert_eq!(line("ashore"), "Chapter 2 of 2: end | The pier");
    assert_eq!(line("eels"), "Not in a chapter | The pier");
    assert_eq!(line("nobody"), "");
}

#[test]
fn a_game_without_chapters_is_read_group_by_group_and_nothing_is_guessed() {
    let desk = desk(false);
    let telling = telling(&desk);
    assert!(!telling.told && telling.scenes.iter().all(|scene| scene.aside.is_none()));
    assert_eq!(names(&telling).len(), 5);
    let titles: Vec<_> = telling.chapters.iter().map(|own| &own.title).collect();
    assert_eq!(titles, ["The pier", "The lighthouse"]);
    let line = telling.whereabouts(&desk, &at("talk", "lamp"));
    assert_eq!(line, ["The lighthouse"]);
}

fn planned() -> Desk {
    let mut book = Book::default();
    let talks = ["lamp", "ashore", "steps"].map(Entry::new);
    book.add(Kind::new("talk", "Talks"), talks);
    let act = Chapter::new("act")
        .wants("sleep")
        .scene("talk", "lamp")
        .scene("card", "goat")
        .scene("card", "ashore")
        .side("card", "ring")
        .scene("card", "steps")
        .scene("talk", "steps");
    add_chapters(&mut book, [act]);
    let goat = Card::new("goat").place("The pier").wants("a goat");
    let cards = [
        goat,
        Card::new("ashore").built("talk", "ashore"),
        Card::new("ring").built("talk", "not-there-yet"),
        Card::new("steps").built("talk", "steps"),
        Card::new("lost"),
    ];
    add_cards(&mut book, cards);
    let mut desk = Desk::default();
    desk.take(Edition {
        book,
        talks: vec!["talk".to_owned()],
        ..Edition::default()
    });
    desk
}

#[test]
fn planned_scenes_stand_between_the_built_ones_until_they_are_built() {
    let desk = planned();
    let telling = telling(&desk);
    let scenes = telling.scenes.iter().map(|scene| scene.at.to_string());
    let scenes: Vec<_> = scenes.collect();
    let expected = [
        "talk/lamp",
        "card/goat",
        "talk/ashore",
        "card/ring",
        "talk/steps",
        "card/lost",
    ];
    assert_eq!(scenes, expected);
    assert_eq!(telling.tally(&desk, 0), "3 built, 2 ideas");
    assert_eq!(
        telling.ideas(&desk, 0),
        [at(CARD, "goat"), at(CARD, "ring")]
    );
    let line = telling.whereabouts(&desk, &at(CARD, "goat")).join(" | ");
    assert_eq!(line, "Chapter 1 of 1: act | The pier | You want: a goat");
}

#[test]
fn a_chapter_counts_what_is_built_approved_and_still_an_idea() {
    let mut desk = planned();
    let telling = telling(&desk);
    let mut marks = Marks::default();
    marks.mark(at(CARD, "ring"), Print::new(["as it was"]));
    let gaps = desk.edition.book.gaps();
    let print = desk.edition.book.print(&at(CARD, "goat"), &gaps);
    if let Some(print) = print {
        marks.mark(at(CARD, "goat"), print);
    }
    desk.mark(marks);
    assert_eq!(telling.tally(&desk, 0), "3 built, 1 approved, 1 idea");
    assert_eq!(
        telling.ideas(&desk, 0),
        [at(CARD, "ring")],
        "it has changed"
    );
}

#[test]
fn next_goes_past_a_scene_that_a_player_gets_only_sometimes() {
    let mut book = Book::default();
    let talks = ["lamp", "steps", "early", "counter"].map(Entry::new);
    book.add(Kind::new("talk", "Talks"), talks);
    let act = Chapter::new("act")
        .scene("talk", "lamp")
        .side("talk", "steps")
        .only_if("talk", "early", "you come too early")
        .scene("talk", "counter");
    add_chapters(&mut book, [act]);
    let mut desk = Desk::default();
    desk.take(Edition {
        book,
        talks: vec!["talk".to_owned()],
        ..Edition::default()
    });
    let telling = telling(&desk);
    let asides = telling.scenes.iter().map(|scene| scene.aside.as_deref());
    let early = Some("only if you come too early");
    assert_eq!(
        asides.collect::<Vec<_>>(),
        [None, Some("side"), early, None]
    );
    assert_eq!((telling.next(0), telling.sides(0)), (Some(3), vec![1, 2]));
    assert_eq!(
        telling.next(2),
        Some(3),
        "and from there back to the main story"
    );
}
