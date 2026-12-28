use super::{Eye, draw};
use crate::features::look::{Part, ball, block};

const PLAIN: Eye = Eye {
    turn: 0.0,
    tilt: 0.0,
    zoom: 1.0,
};
const PARTS: &[Part] = &[
    ball([0.0, 0.0, 3.0], [1.0, 1.0, 1.0], 0x00ff_0000),
    block([0.0, 0.0, -3.0], [4.0, 4.0, 0.5], 0x0000_00ff),
];

fn count(pixels: &[u8], fits: impl Fn([u8; 4]) -> bool) -> usize {
    pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| fits(**pixel))
        .count()
}

fn at(pixels: &[u8], x: usize, y: usize) -> Option<[u8; 4]> {
    pixels.as_chunks::<4>().0.get(y * 200 + x).copied()
}

#[test]
fn what_is_closer_hides_what_is_behind_it() {
    let red = |pixel: Option<[u8; 4]>| pixel.is_some_and(|[r, _, b, a]| r > b && a == 255);
    let front = draw(PARTS, PLAIN, [200, 100]);
    assert!(red(at(&front, 100, 50)));
    let turned = Eye {
        turn: std::f32::consts::PI,
        ..PLAIN
    };
    assert!(!red(at(&draw(PARTS, turned, [200, 100]), 100, 50)));
}

#[test]
fn all_of_a_model_is_seen_from_every_side_and_the_rest_is_clear() {
    for step in 0u8..8 {
        let eye = Eye {
            turn: f32::from(step),
            tilt: 0.4,
            ..PLAIN
        };
        let pixels = draw(PARTS, eye, [200, 100]);
        let edge = (0..200).flat_map(|x| [at(&pixels, x, 0), at(&pixels, x, 99)]);
        assert!(
            edge.into_iter().all(|pixel| pixel == Some([0; 4])),
            "{step}"
        );
        assert!(count(&pixels, |[.., a]| a == 255) > 500, "{step}");
    }
}

#[test]
fn a_zoom_makes_it_bigger_and_nothing_is_drawn_outside() {
    let seen = |zoom| {
        count(
            &draw(PARTS, Eye { zoom, ..PLAIN }, [200, 100]),
            |[.., a]| a > 0,
        )
    };
    assert!(seen(0.5) < seen(1.0) && seen(1.0) < seen(3.0));
    assert_eq!(seen(1000.0), 20_000);
    assert_eq!(draw(&[], PLAIN, [3, 2]), [0; 24]);
}
