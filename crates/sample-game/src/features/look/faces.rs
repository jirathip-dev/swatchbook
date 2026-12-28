use std::f32::consts::{PI, TAU};

use super::Form;

type Point = [f32; 3];

const SIDES: u8 = 20;
const RINGS: u8 = 10;

fn ring(height: f32, radius: f32) -> impl Fn(u8) -> Point {
    move |side| {
        let (sin, cos) = (TAU * f32::from(side) / f32::from(SIDES)).sin_cos();
        [radius * cos, height, radius * sin]
    }
}

fn band(low: impl Fn(u8) -> Point, high: impl Fn(u8) -> Point) -> Vec<[Point; 3]> {
    let side = |side| {
        let [a, b, c, d] = [low(side), low(side + 1), high(side), high(side + 1)];
        [[a, b, c], [b, d, c]]
    };
    (0..SIDES).flat_map(side).collect()
}

fn block() -> Vec<[Point; 3]> {
    let mut all = Vec::new();
    for end in [-0.5, 0.5] {
        for face in [
            |u: f32, v: f32, w: f32| [u, v, w],
            |u, v, w| [w, u, v],
            |u, v, w| [v, w, u],
        ] {
            let [a, b, c, d] =
                [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].map(|(u, v)| face(u, v, end));
            all.extend([[a, b, c], [b, d, c]]);
        }
    }
    all
}

impl Form {
    pub(super) fn faces(self) -> Vec<[Point; 3]> {
        match self {
            Self::Block => block(),
            Self::Rod(top) => {
                let mut all = band(ring(-0.5, 0.5), ring(0.5, 0.5 * top));
                all.extend(band(ring(-0.5, 0.0), ring(-0.5, 0.5)));
                all.extend(band(ring(0.5, 0.5 * top), ring(0.5, 0.0)));
                all
            }
            Self::Ball => {
                let at = |level: u8| {
                    let (sin, cos) = (PI * f32::from(level) / f32::from(RINGS)).sin_cos();
                    ring(-0.5 * cos, 0.5 * sin)
                };
                (0..RINGS)
                    .flat_map(|level| band(at(level), at(level + 1)))
                    .collect()
            }
        }
    }
}
