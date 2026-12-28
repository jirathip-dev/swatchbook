use gpui::{App, Global, Hsla, Pixels, Size, Window, WindowAppearance, px, rgb};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Theme {
    pub(crate) ground: Hsla,
    pub(crate) raised: Hsla,
    pub(crate) chosen: Hsla,
    pub(crate) line: Hsla,
    pub(crate) ink: Hsla,
    pub(crate) faint: Hsla,
    pub(crate) link: Hsla,
    pub(crate) gap: Hsla,
    pub(crate) fine: Hsla,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Wanted {
    #[default]
    System,
    Light,
    Dark,
}

struct Current(Theme);

impl Global for Current {}

fn of(colours: [u32; 9]) -> Theme {
    let [ground, raised, chosen, line, ink, faint, links, gaps, fine] =
        colours.map(|colour| Hsla::from(rgb(colour)));
    Theme {
        ground,
        raised,
        chosen,
        line,
        ink,
        faint,
        link: links,
        gap: gaps,
        fine,
    }
}

const DARK: [u32; 9] = [
    0x0016_1a1f,
    0x0020_262d,
    0x0034_4250,
    0x0034_3c45,
    0x00e2_e7eb,
    0x0096_a1ac,
    0x008c_bee2,
    0x00e8_b060,
    0x0086_bc92,
];
const LIGHT: [u32; 9] = [
    0x00fa_fbfc,
    0x00ee_f1f4,
    0x00d3_e1ee,
    0x00cd_d5dc,
    0x001b_2228,
    0x0055_616c,
    0x0014_5f99,
    0x0096_5600,
    0x0023_733a,
];

const USUAL: [f32; 2] = [1280.0, 800.0];

pub(crate) fn rem(size: Size<Pixels>) -> Pixels {
    let [wide, high] = USUAL;
    let unit = (f32::from(size.width) / wide).min(f32::from(size.height) / high);
    px((16.0 * unit.clamp(0.94, 1.35)).round())
}

impl Theme {
    pub(crate) fn of(cx: &App) -> Self {
        cx.try_global::<Current>()
            .map_or_else(|| of(DARK), |own| own.0)
    }
}

impl Wanted {
    pub(crate) fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::System => "Theme: system",
            Self::Light => "Theme: light",
            Self::Dark => "Theme: dark",
        }
    }

    pub(crate) fn apply(self, window: &Window, cx: &mut App) {
        let dark = match self {
            Self::Light => false,
            Self::Dark => true,
            Self::System => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        };
        cx.set_global(Current(of(if dark { DARK } else { LIGHT })));
    }
}

#[cfg(test)]
mod tests;
