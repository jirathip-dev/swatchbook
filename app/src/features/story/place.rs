use gpui::{Bounds, Pixels, Point};
use swatchbook::Reference;
use swatchbook_story::{Area, Chart};

use super::maps::Drawn;

const LEAST: f32 = 0.4;
const READABLE: f32 = 0.67;
const MOST: f32 = 1.5;
const EDGE: f32 = 14.0;

#[derive(Default)]
pub(super) struct View {
    pub(super) room: Bounds<Pixels>,
    pub(super) unit: f32,
    pub(super) place: Option<Place>,
    pub(super) held: Option<Point<Pixels>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) zoom: f32,
}

pub(super) fn fit(chart: &Chart, [wide, high]: [f32; 2], unit: f32) -> Place {
    let [across, down] = chart.size.map(|side| (side + 2.0 * EDGE).max(1.0));
    let zoom = (wide / across).min(high / down);
    let zoom = zoom.clamp(READABLE * unit, MOST * unit);
    let free = |room: f32, own: f32| ((room - own * zoom) / 2.0).max(0.0) + EDGE * zoom;
    Place {
        left: free(wide, across),
        top: free(high, down),
        zoom,
    }
}

impl Place {
    pub(super) fn on(self, area: Area) -> Area {
        Area {
            left: self.left + area.left * self.zoom,
            top: self.top + area.top * self.zoom,
            wide: area.wide * self.zoom,
            high: area.high * self.zoom,
        }
    }

    pub(super) fn zoomed(self, by: f32, [x, y]: [f32; 2], unit: f32) -> Self {
        let zoom = (self.zoom * by.exp()).clamp(LEAST * unit, MOST * unit);
        let part = zoom / self.zoom;
        Self {
            left: x - (x - self.left) * part,
            top: y - (y - self.top) * part,
            zoom,
        }
    }

    pub(super) fn uncovering(self, area: Area, [wide, high]: [f32; 2]) -> Self {
        let own = self.on(area);
        let inside = own.left >= 8.0
            && own.top >= 8.0
            && own.right() <= wide - 8.0
            && own.bottom() <= high - 8.0;
        if inside {
            return self;
        }
        let shift = |start: f32, end: f32, room: f32| {
            let edge = room * 0.15;
            (edge - start).max(0.0) - (end - room + edge).max(0.0)
        };
        Self {
            left: self.left + shift(own.left, own.right(), wide),
            top: self.top + shift(own.top, own.bottom(), high),
            ..self
        }
    }
}

impl View {
    pub(super) fn size(&self) -> [f32; 2] {
        [self.room.size.width.into(), self.room.size.height.into()]
    }

    pub(super) fn measured(&self) -> bool {
        self.size().iter().all(|side| *side > 0.0)
    }

    pub(super) fn at(&self, chart: &Chart) -> Place {
        self.place
            .unwrap_or_else(|| fit(chart, self.size(), self.unit))
    }

    pub(super) fn uncover(&mut self, drawn: Option<&Drawn>, at: &Reference) {
        if let Some(chart) = drawn.filter(|_| self.measured()).map(|drawn| &drawn.chart)
            && let Some(area) = chart.stops.get(at)
        {
            self.place = Some(self.at(chart).uncovering(*area, self.size()));
        }
    }
}

#[cfg(test)]
mod tests;
