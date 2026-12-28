use swatchbook::{Book, Entry, Kind, Link, Reference};
use swatchbook_wire::Edition;

use super::super::place::View;
use super::{Maps, Scope};
use crate::features::desk::Desk;
use crate::features::desk::tests::at;

fn desk(count: usize) -> Desk {
    let mut book = Book::default();
    let talk = |n: usize| {
        let group = if n < count / 2 {
            "The harbour"
        } else {
            "The reef"
        };
        let before = n.checked_sub(1).map_or(String::new(), |n| format!("t{n}"));
        let line = Entry::new("hail").title("Old Tam").text("Who goes there?");
        let entry = Entry::new(format!("t{n}"))
            .title(format!("Talk {n}"))
            .group(group);
        entry
            .field("After", Link::needs("talk", &before))
            .parts([line])
    };
    book.add(Kind::new("talk", "Talks"), (0..count).map(talk));
    let mut desk = Desk::default();
    desk.take(Edition {
        book,
        talks: vec!["talk".to_owned()],
        ..Edition::default()
    });
    desk
}

fn maps(desk: &Desk) -> Maps {
    let mut maps = Maps::default();
    maps.take(desk);
    maps
}

fn drawn(maps: &Maps) -> usize {
    maps.drawn().map_or(0, |drawn| drawn.chart.stops.len())
}

#[test]
fn a_short_story_shows_whole_and_a_long_one_at_a_glance() {
    let short = maps(&desk(6));
    assert_eq!((short.scope(), drawn(&short)), (Scope::Whole, 6));
    let long = maps(&desk(40));
    assert_eq!((long.scope(), drawn(&long)), (Scope::Glance, 0));
}

#[test]
fn a_group_opens_alone_with_its_neighbour_beside_it() {
    let desk = desk(40);
    let mut maps = maps(&desk);
    maps.step(1);
    maps.step(1);
    let reef = maps.marked.clone();
    maps.go(&desk, reef.as_ref());
    assert_eq!(maps.scope(), Scope::Group("The reef".to_owned()));
    assert_eq!(drawn(&maps), 21);
    let harbour = Reference::near("group", "the-harbour/from");
    let label = maps.drawn().and_then(|drawn| drawn.labels.get(&harbour));
    assert_eq!(
        label,
        Some(&["The harbour".to_owned(), "From there".to_owned()])
    );
    assert_eq!(
        maps.beside(&harbour),
        Some(Reference::near("group", "the-harbour"))
    );
    maps.reveal(&desk, &at("talk", "t3"));
    assert_eq!(maps.scope(), Scope::Group("The harbour".to_owned()));
    maps.go(&desk, None);
    assert_eq!(maps.scope(), Scope::Glance);
}

#[test]
fn inside_a_talk_a_line_shows_its_words_and_new_content_keeps_the_place() {
    let desk = desk(40);
    let mut maps = maps(&desk);
    maps.enter(&desk, Some(at("talk", "t3")));
    let line = at("talk", "t3/hail");
    let label = |maps: &Maps| maps.drawn()?.labels.get(&line).cloned();
    assert_eq!(
        label(&maps),
        Some(["Who goes there?".to_owned(), "hail".to_owned()])
    );
    maps.take(&desk);
    assert_eq!(maps.scope(), Scope::Inside(at("talk", "t3")));
    maps.take(&Desk::default());
    assert_eq!(maps.scope(), Scope::Whole);
}

#[test]
fn a_map_that_has_no_room_yet_is_not_placed() {
    let maps = maps(&desk(6));
    let mut view = View::default();
    view.uncover(maps.drawn(), &at("talk", "t1"));
    assert_eq!(view.place, None);
    let room = gpui::size(gpui::px(900.0), gpui::px(700.0));
    (view.room.size, view.unit) = (room, 1.0);
    view.uncover(maps.drawn(), &at("talk", "t1"));
    assert!(view.place.is_some_and(|place| place.zoom > 0.5));
}
