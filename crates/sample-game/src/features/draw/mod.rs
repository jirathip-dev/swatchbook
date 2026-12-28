#![cfg(feature = "dev")]

mod fill;

use std::thread;

use super::look::Part;
use fill::fill;

type Point = [f32; 3];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Eye {
    pub(crate) turn: f32,
    pub(crate) tilt: f32,
    pub(crate) zoom: f32,
}

struct Face {
    at: [Point; 3],
    colour: [u8; 4],
}

const AWAY: f32 = 5.0;
const NEAR: f32 = 0.2;
const CLOSE: f32 = 2.1;
const SUN: Point = [-0.45, 0.75, 0.48];
const THREADS: usize = 4;

fn dot(a: Point, b: Point) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn less([ax, ay, az]: Point, [bx, by, bz]: Point) -> Point {
    [ax - bx, ay - by, az - bz]
}

fn side([a, b, c]: [Point; 3]) -> Point {
    let ([ux, uy, uz], [vx, vy, vz]) = (less(b, a), less(c, a));
    let across = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    let long = dot(across, across).sqrt().max(f32::MIN_POSITIVE);
    across.map(|part| part / long)
}

fn turned([x, y, z]: Point, eye: Eye) -> Point {
    let (sin, cos) = eye.turn.sin_cos();
    let (x, z) = (x * cos + z * sin, z * cos - x * sin);
    let (sin, cos) = eye.tilt.sin_cos();
    [x, y * cos - z * sin, z * cos + y * sin]
}

fn heart(parts: &[Part]) -> (Point, f32) {
    let points = || parts.iter().flat_map(Part::faces).flatten();
    let least = points().fold([f32::MAX; 3], |[x, y, z], [px, py, pz]| {
        [x.min(px), y.min(py), z.min(pz)]
    });
    let most = points().fold([f32::MIN; 3], |[x, y, z], [px, py, pz]| {
        [x.max(px), y.max(py), z.max(pz)]
    });
    let ([ax, ay, az], [bx, by, bz]) = (least, most);
    let middle = [
        f32::midpoint(ax, bx),
        f32::midpoint(ay, by),
        f32::midpoint(az, bz),
    ];
    let reach = points().map(|point| dot(less(point, middle), less(point, middle)));
    (middle, reach.fold(f32::MIN_POSITIVE, f32::max).sqrt())
}

fn faces(parts: &[Part], eye: Eye, [wide, high]: [f32; 2]) -> Vec<Face> {
    let (middle, reach) = heart(parts);
    let zoom = wide.min(high) * CLOSE * eye.zoom;
    let mut all = Vec::new();
    for part in parts {
        let own = turned(less(part.heart(), middle), eye);
        for face in part.faces() {
            let face = face.map(|point| turned(less(point, middle), eye).map(|part| part / reach));
            let [first, ..] = face;
            let across = side(face);
            let out = dot(across, less(first, own.map(|part| part / reach))).signum();
            let light = 0.5 + 0.5 * (dot(across, SUN) * out).max(0.0);
            let seen = |[x, y, z]: Point| {
                let near = 1.0 / (AWAY - z).max(NEAR);
                [
                    wide / 2.0 + x * near * zoom,
                    high / 2.0 - y * near * zoom,
                    near,
                ]
            };
            let [red, green, blue] = part
                .colour()
                .map(|part| fill::byte(f32::from(part) * light));
            all.push(Face {
                at: face.map(seen),
                colour: [red, green, blue, u8::MAX],
            });
        }
    }
    all
}

pub(crate) fn draw(parts: &[Part], eye: Eye, size: [u32; 2]) -> Vec<u8> {
    let [wide, high] = size.map(|side| usize::try_from(side).unwrap_or(0));
    let mut pixels = vec![0; wide * high * 4];
    if parts.is_empty() || pixels.is_empty() {
        return pixels;
    }
    let faces = &faces(parts, eye, size.map(fill::number));
    let rows = high.div_ceil(THREADS);
    thread::scope(|scope| {
        for (n, band) in pixels.chunks_mut(rows * wide * 4).enumerate() {
            scope.spawn(move || fill(faces, wide, n * rows, band));
        }
    });
    pixels
}

#[cfg(test)]
mod tests;
