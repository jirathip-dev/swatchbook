use std::collections::{BTreeMap, BTreeSet};

use swatchbook::Reference;

use crate::Map;

/// A place on a chart or a screen, in points from the top left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub wide: f32,
    pub high: f32,
}

/// Where every stop of a map goes, in plain numbers for any window to draw.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chart {
    pub stops: BTreeMap<Reference, Area>,
    /// How far down those begin that no road leads to.
    pub loose: Option<f32>,
    pub size: [f32; 2],
}

/// How big a stop is.
pub const STOP: [f32; 2] = [164.0, 72.0];
const STEP: [f32; 2] = [196.0, 96.0];
const FEWEST: usize = 4;

fn number(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

fn area(across: f32, down: f32) -> Area {
    let ([wide, high], [right, below]) = (STOP, STEP);
    Area {
        left: across * right,
        top: down * below,
        wide,
        high,
    }
}

impl Area {
    #[must_use]
    pub fn holds(&self, x: f32, y: f32) -> bool {
        (self.left..self.right()).contains(&x) && (self.top..self.bottom()).contains(&y)
    }

    #[must_use]
    pub fn right(&self) -> f32 {
        self.left + self.wide
    }

    #[must_use]
    pub fn bottom(&self) -> f32 {
        self.top + self.high
    }
}

impl Chart {
    #[must_use]
    pub fn new(map: &Map) -> Self {
        let on_road: BTreeSet<_> = map
            .roads
            .iter()
            .flat_map(|road| [&road.from, &road.to])
            .collect();
        let (joined, loose): (Vec<_>, Vec<_>) = map
            .stops
            .iter()
            .partition(|stop| on_road.contains(&stop.at));
        let mut columns: BTreeMap<u16, Vec<_>> = BTreeMap::new();
        for stop in joined {
            columns.entry(stop.column).or_default().push(stop);
        }
        let tallest = columns.values().map(Vec::len).max().unwrap_or(0);
        let wide = columns.len().max(FEWEST);
        let mut stops = BTreeMap::new();
        for (across, mut column) in columns.into_values().enumerate() {
            column.sort_by_key(|stop| stop.row);
            let first = (number(tallest) - number(column.len())) / 2.0;
            for (down, stop) in column.into_iter().enumerate() {
                stops.insert(stop.at.clone(), area(number(across), first + number(down)));
            }
        }
        let below = if tallest == 0 {
            0.4
        } else {
            number(tallest) + 0.5
        };
        for (n, stop) in loose.iter().enumerate() {
            let place = area(number(n % wide), below + number(n / wide));
            stops.insert(stop.at.clone(), place);
        }
        let most = |side: fn(&Area) -> f32| stops.values().map(side).fold(0.0, f32::max);
        Self {
            size: [most(Area::right), most(Area::bottom)],
            loose: (!loose.is_empty()).then_some(below * STEP[1]),
            stops,
        }
    }

    /// The nearest stop to the right, left, below or above, as `[1, 0]`, `[-1, 0]`, `[0, 1]` and `[0, -1]`.
    #[must_use]
    pub fn beside(&self, from: Option<&Reference>, [right, down]: [f32; 2]) -> Option<&Reference> {
        let Some(start) = from.and_then(|from| self.stops.get(from)) else {
            let first = |(_, area): &(&Reference, &Area)| area.left + area.top;
            let mut stops: Vec<_> = self.stops.iter().collect();
            stops.sort_by(|a, b| first(a).total_cmp(&first(b)));
            return stops.first().map(|(at, _)| *at);
        };
        let far = |area: &Area| {
            let (x, y) = (area.left - start.left, area.top - start.top);
            let ahead = x * right + y * down;
            let aside = (x * down).abs() + (y * right).abs();
            (ahead > 1.0).then_some(ahead + 2.5 * aside)
        };
        let all = self
            .stops
            .iter()
            .filter_map(|(at, area)| Some((far(area)?, at)));
        let nearest = all.min_by(|(a, _), (b, _)| a.total_cmp(b));
        nearest.map(|(_, at)| at)
    }
}

/// So many boxes in reading order, as near to the shape of the room as they can be.
#[must_use]
pub fn boxes(count: usize, [wide, high]: [f32; 2]) -> Vec<Area> {
    let gap = (wide * 0.035).clamp(8.0, 34.0).round();
    let shape = |columns: usize| {
        let rows = count.div_ceil(columns).max(1);
        let side =
            |all: f32, count: usize| ((all - number(count + 1) * gap) / number(count)).max(1.0);
        [side(wide, columns), side(high, rows)]
    };
    let fits = |[wide, high]: [f32; 2]| wide.min(high * 2.1);
    let best = (1..=count.max(1)).max_by(|a, b| fits(shape(*a)).total_cmp(&fits(shape(*b))));
    let columns = best.unwrap_or(1);
    let [wide, high] = shape(columns);
    let place = |n: usize| Area {
        left: gap + number(n % columns) * (wide + gap),
        top: gap + number(n / columns) * (high + gap),
        wide,
        high,
    };
    (0..count).map(place).collect()
}

/// So many square tiles in rows, none bigger than `most`, and all of them inside the room.
#[must_use]
pub fn tiles(count: usize, [wide, high]: [f32; 2], most: f32) -> Vec<Area> {
    let mut side = most;
    let columns = |side: f32| {
        let mut columns = 1;
        while number(columns + 1) * side <= wide {
            columns += 1;
        }
        columns
    };
    while side > 4.0 && number(count.div_ceil(columns(side))) * side > high {
        side -= 1.0;
    }
    let columns = columns(side);
    let edge = side * 0.1;
    let tile = |n: usize| Area {
        left: number(n % columns) * side + edge,
        top: number(n / columns) * side + edge,
        wide: side - 2.0 * edge,
        high: side - 2.0 * edge,
    };
    (0..count).map(tile).collect()
}

#[cfg(test)]
mod tests;
