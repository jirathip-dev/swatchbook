use swatchbook::{Book, Entry, Kind, Reference};

use crate::{CHAPTER, Chapter, ONLY_IF, SCENES, SIDE, WANTS, add_chapters};

fn book() -> Book {
    let mut book = Book::default();
    let talks = ["lamp", "steps"].map(Entry::new);
    book.add(Kind::new("talk", "Talks"), talks);
    let dark = Chapter::new("dark-lamp")
        .title("A dark lamp")
        .text("The lamp has no oil.")
        .wants("light before dark")
        .scene("talk", "lamp")
        .side("talk", "steps")
        .only_if("talk", "steps", "you come too early")
        .scene("talk", "nowhere");
    add_chapters(&mut book, [dark, Chapter::new("ashore")]);
    book
}

#[test]
fn a_chapter_is_an_entry_with_its_scenes_in_order() {
    let book = book();
    let names: Vec<_> = book.of(CHAPTER).map(|(at, _)| at.to_string()).collect();
    assert_eq!(names, ["chapter/dark-lamp", "chapter/ashore"]);
    let dark = book.get(&Reference::near(CHAPTER, "dark-lamp"));
    let fields = dark.map_or(&[][..], |entry| &entry.fields);
    let labels: Vec<_> = fields.iter().map(|field| field.label.as_str()).collect();
    assert_eq!(labels, [WANTS, SCENES]);
    let links = fields.iter().flat_map(|field| field.value.links());
    let links: Vec<_> = links
        .map(|link| (link.to.to_string(), link.note.as_str()))
        .collect();
    let early = format!("{ONLY_IF} you come too early");
    let scene = |name: &str, note| (format!("talk/{name}"), note);
    let expected = [
        scene("lamp", ""),
        scene("steps", SIDE),
        scene("steps", early.as_str()),
        scene("nowhere", ""),
    ];
    assert_eq!(links, expected);
}

#[test]
fn a_scene_that_is_not_there_is_a_gap_of_the_chapter() {
    let gaps = book().gaps();
    let found: Vec<_> = gaps
        .iter()
        .map(|(at, gap)| format!("{at}: {}", gap.detail))
        .collect();
    assert_eq!(found, ["chapter/dark-lamp: Scenes: talk/nowhere"]);
}
