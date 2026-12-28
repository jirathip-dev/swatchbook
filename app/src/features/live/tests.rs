use super::picture::turned;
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
