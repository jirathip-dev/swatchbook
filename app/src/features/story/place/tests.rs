use swatchbook_story::{Area, Chart};

use super::{MOST, READABLE, fit};

fn chart(wide: f32, high: f32) -> Chart {
    Chart {
        size: [wide, high],
        ..Chart::default()
    }
}

#[test]
fn a_map_fits_its_room_but_never_gets_too_small_to_read() {
    let place = fit(&chart(1000.0, 400.0), [900.0, 700.0], 1.0);
    assert!(place.left + 1000.0 * place.zoom <= 900.0);
    let long = fit(&chart(9000.0, 400.0), [900.0, 700.0], 1.0);
    assert!((long.zoom - READABLE).abs() < 0.001 && long.left < 20.0);
    let small = fit(&chart(100.0, 50.0), [900.0, 700.0], 1.0);
    assert!((small.zoom - MOST).abs() < 0.001);
}

#[test]
fn a_zoom_keeps_the_point_under_the_mouse() {
    let place = fit(&chart(1000.0, 400.0), [900.0, 700.0], 1.0);
    let at = |place: super::Place| (300.0 - place.left) / place.zoom;
    let near = place.zoomed(0.4, [300.0, 200.0], 1.0);
    assert!(near.zoom > place.zoom && (at(near) - at(place)).abs() < 0.01);
}

#[test]
fn a_stop_outside_the_room_is_brought_in_and_one_inside_stays() {
    let place = fit(&chart(9000.0, 400.0), [900.0, 700.0], 1.0);
    let stop = |left| Area {
        left,
        top: 100.0,
        wide: 164.0,
        high: 72.0,
    };
    assert_eq!(place.uncovering(stop(200.0), [900.0, 700.0]), place);
    let moved = place.uncovering(stop(5000.0), [900.0, 700.0]);
    let own = moved.on(stop(5000.0));
    assert!(own.left > 0.0 && own.right() < 900.0);
}
