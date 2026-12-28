use super::{Face, Point};

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "a picture is far smaller than what f32 counts exactly"
)]
pub(super) fn number(count: u32) -> f32 {
    count as f32
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it goes to the nearest whole number that fits"
)]
pub(super) fn byte(part: f32) -> u8 {
    part as u8
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it goes to the nearest whole number that fits"
)]
fn whole(place: f32) -> usize {
    place.ceil() as usize
}

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "a picture is far smaller than what f32 counts exactly"
)]
fn middle(place: usize) -> f32 {
    place as f32 + 0.5
}

fn between([ax, ay, _]: Point, [bx, by, _]: Point, y: f32) -> Option<f32> {
    let crosses = (ay <= y) != (by <= y);
    crosses.then(|| ax + (y - ay) / (by - ay) * (bx - ax))
}

fn span([a, b, c]: [Point; 3], y: f32) -> Option<(f32, f32)> {
    let ends = [between(a, b, y), between(b, c, y), between(c, a, y)];
    let mut ends = ends.into_iter().flatten();
    let (one, two) = (ends.next()?, ends.next()?);
    Some((one.min(two), one.max(two)))
}

pub(super) fn fill(faces: &[Face], wide: usize, top: usize, pixels: &mut [u8]) {
    let mut depth = vec![0.0_f32; pixels.len() / 4];
    let high = depth.len() / wide;
    for Face { at, colour } in faces {
        let [[ax, ay, near], [bx, by, bn], [cx, cy, cn]] = *at;
        let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if area.abs() < f32::EPSILON {
            continue;
        }
        let along = ((bn - near) * (cy - ay) - (cn - near) * (by - ay)) / area;
        let down = ((cn - near) * (bx - ax) - (bn - near) * (cx - ax)) / area;
        let first = whole(ay.min(by).min(cy) - 0.5).max(top);
        let last = whole(ay.max(by).max(cy) - 0.5).min(top + high);
        let count = last.saturating_sub(first);
        let from = (first - top) * wide;
        let rows = pixels
            .chunks_exact_mut(wide * 4)
            .zip(depth.chunks_exact_mut(wide));
        for (y, (pixels, depth)) in (first..).zip(rows.skip(from / wide).take(count)) {
            let y = middle(y);
            let Some((left, right)) = span(*at, y) else {
                continue;
            };
            let (left, right) = (whole(left - 0.5), whole(right - 0.5).min(wide));
            let start = near + down * (y - ay);
            let row = pixels.as_chunks_mut::<4>().0.iter_mut().zip(depth);
            let row = row.enumerate().skip(left).take(right.saturating_sub(left));
            for (x, (pixel, depth)) in row {
                let near = start + along * (middle(x) - ax);
                if near > *depth {
                    *depth = near;
                    *pixel = *colour;
                }
            }
        }
    }
}
