use std::time::Duration;

use swatchbook::Reference;
use swatchbook_wire::Frame;

use super::pace::Pace;
use super::picture::{Slot, turned};
use super::{Eye, FIRST};

#[test]
fn red_and_blue_change_places_and_nothing_else_does() {
    assert_eq!(
        turned(vec![1, 2, 3, 4, 5, 6, 7, 8]),
        [3, 2, 1, 4, 7, 6, 5, 8]
    );
}

#[test]
fn a_drag_turns_without_end_and_never_tips_over() {
    let mut eye = FIRST;
    for _ in 0..10_000 {
        eye = eye.dragged(37.0, 9.0);
    }
    assert!(eye.turn.abs() < 7.0 && eye.tilt <= 1.5);
    let back = FIRST.dragged(10.0, 0.0).dragged(-10.0, 0.0);
    assert!((back.turn - FIRST.turn).abs() < 0.001);
}

#[test]
fn a_zoom_stays_within_reason() {
    let far = |by| (0..100).fold(FIRST, |eye: Eye, _| eye.zoomed(by)).zoom;
    assert!((far(1.0) - 8.0).abs() < 0.01 && (far(-1.0) - 0.3).abs() < 0.01);
}

#[test]
fn a_window_that_comes_back_shows_a_fresh_picture_at_once() {
    let after = Duration::from_millis;
    let mut pace = Pace::default();
    pace.paint(None, after(900));
    for _ in 0..2 {
        pace.ask(after(900));
    }
    assert!(!pace.may_ask());
    for active in [true, false] {
        assert!(pace.pause(active, false, after(900)).is_some());
    }

    pace.paint(Some(1), after(60_000));
    assert!(pace.may_ask());
    pace.ask(after(60_000));
    for active in [true, false] {
        assert_eq!(pace.pause(active, false, after(60_000)), None);
        assert!(pace.pause(active, false, after(60_800)).is_some());
    }
}

#[test]
fn a_window_in_the_back_that_is_painted_stays_calm() {
    let (mut pace, mut number) = (Pace::default(), None);
    for half in 2..20 {
        let now = Duration::from_millis(500 * half);
        pace.paint(number, now);
        number = Some(pace.ask(now));
        assert_eq!(
            pace.pause(false, false, now),
            Some(Duration::from_millis(500))
        );
    }
}

#[test]
fn of_many_pictures_that_came_only_the_last_is_shown() {
    let slot = Slot::default();
    for number in 1..=10 {
        slot.put(Frame {
            at: Reference::near("item", "lamp"),
            number,
            size: [1, 1],
            pixels: vec![0; 4],
        });
    }
    assert_eq!(slot.take().map(|own| own.number), Some(10));
    assert!(slot.take().is_none());
}

#[test]
fn a_picture_answers_the_requests_before_it_too() {
    let now = Duration::from_millis(10);
    let mut pace = Pace::default();
    pace.ask(now);
    let newest = pace.ask(now);
    assert!(!pace.may_ask());
    pace.paint(Some(newest), now);
    pace.ask(now);
    assert!(pace.may_ask());
}
