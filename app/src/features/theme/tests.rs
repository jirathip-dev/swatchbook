use gpui::{Hsla, Rgba, px, size};

use super::{DARK, LIGHT, of, rem};

fn light(colour: Hsla) -> f32 {
    let Rgba { r, g, b, .. } = colour.into();
    let part = |part: f32| {
        if part <= 0.040_45 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(r) + 0.7152 * part(g) + 0.0722 * part(b)
}

fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn every_word_can_be_read_on_every_ground_in_light_and_dark() {
    for colours in [DARK, LIGHT] {
        let theme = of(colours);
        for ground in [theme.ground, theme.raised] {
            for ink in [theme.ink, theme.faint, theme.link, theme.gap, theme.fine] {
                let contrast = contrast(ink, ground);
                assert!(contrast >= 4.5, "{ink:?} on {ground:?}: {contrast}");
            }
        }
        assert!(contrast(theme.ink, theme.chosen) >= 4.5);
    }
}

#[test]
fn words_grow_with_the_window_within_reason() {
    let at = |wide, high| f32::from(rem(size(px(wide), px(high))));
    assert!((at(1280.0, 800.0) - 16.0).abs() < 0.1);
    assert!(at(2560.0, 1600.0) > 20.0 && at(9000.0, 9000.0) < 23.0);
    assert!(at(300.0, 300.0) >= 15.0);
}
