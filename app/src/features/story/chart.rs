use gpui::{
    AnyElement, Bounds, Context, Div, Entity, Hsla, IntoElement, PathBuilder, Pixels, SharedString,
    Stateful, Window, canvas, div, point, prelude::*, px,
};
use swatchbook::Reference;
use swatchbook_story::{Area, BESIDE};

use super::maps::Drawn;
use super::moving::board;
use super::place::Place;
use super::{Look, Story};
use crate::features::theme::Theme;

fn arrow(from: Area, to: Area, zoom: f32, wide: f32) -> Option<gpui::Path> {
    let back = to.left < from.right();
    let spot = |x: f32, y: f32| point(px(x), px(y));
    let (start, end, out, into) = if back {
        let deep = 46.0 * zoom;
        let (x, y) = (from.left + from.wide / 2.0, to.left + to.wide / 2.0);
        (
            (x, from.bottom()),
            (y, to.bottom()),
            (0.0, deep),
            (0.0, deep),
        )
    } else {
        let (start, end) = (
            (from.right(), from.top + from.high / 2.0),
            (to.left, to.top + to.high / 2.0),
        );
        let far = (end.0 - start.0) / 2.0;
        (start, end, (far, 0.0), (-far, 0.0))
    };
    let mut path = PathBuilder::stroke(px(wide));
    path.move_to(spot(start.0, start.1));
    let ways = [
        spot(start.0 + out.0, start.1 + out.1),
        spot(end.0 + into.0, end.1 + into.1),
    ];
    let [one, two] = ways;
    path.cubic_bezier_to(spot(end.0, end.1), one, two);
    let tip = 5.0 * zoom;
    for side in [-tip, tip] {
        let (x, y) = if back {
            (side, 1.6 * tip)
        } else {
            (-1.6 * tip, side)
        };
        path.move_to(spot(end.0, end.1));
        path.line_to(spot(end.0 + x, end.1 + y));
    }
    path.build().ok()
}

fn shifted(area: Area, room: Bounds<Pixels>) -> Area {
    Area {
        left: area.left + f32::from(room.origin.x),
        top: area.top + f32::from(room.origin.y),
        ..area
    }
}

type Line = (Area, Area, bool);

fn roads(story: Entity<Story>, lines: Vec<Line>, place: Place, theme: Theme) -> impl IntoElement {
    let measure = move |bounds: Bounds<Pixels>, _: &mut Window, cx: &mut gpui::App| {
        story.update(cx, |story, cx| {
            if story.view.room != bounds {
                let first = !story.view.measured();
                story.view.room = bounds;
                if let Some(here) = story.here(cx).filter(|_| first) {
                    story.view.uncover(story.maps.drawn(), &here);
                }
                cx.notify();
            }
        });
    };
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut gpui::App| {
        for bright in [false, true] {
            for (from, to, _) in lines.iter().filter(|(.., own)| *own == bright) {
                let [from, to] = [*from, *to].map(|area| shifted(area, bounds));
                let (wide, colour) = if bright {
                    (2.0, theme.link)
                } else {
                    (1.2, theme.faint.opacity(0.45))
                };
                if let Some(path) = arrow(from, to, place.zoom, wide) {
                    window.paint_path(path, colour);
                }
            }
        }
    };
    canvas(measure, paint)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
}

struct Style {
    ground: Hsla,
    edge: Hsla,
    ink: Hsla,
    thick: f32,
}

fn style(at: &Reference, look: Look, chosen: bool, theme: &Theme) -> Style {
    let beside = at.kind() == BESIDE;
    let ground = match (look.here, beside) {
        (true, _) => theme.chosen,
        (_, true) => theme.ground,
        _ => theme.raised,
    };
    let (edge, thick) = match (chosen, look.found, look.open) {
        (true, ..) => (theme.ink, 2.5),
        (_, Some(true), _) => (theme.link, 2.5),
        (.., true) => (theme.fine, 1.5),
        _ => (theme.line, 1.0),
    };
    let lit = look.open || look.been || look.here || chosen || look.found == Some(true);
    let ink = match (look.found, beside, lit) {
        (Some(false), ..) => theme.line,
        (_, true, _) => theme.link,
        (.., true) => theme.ink,
        _ => theme.faint,
    };
    Style {
        ground,
        edge,
        ink,
        thick,
    }
}

fn stop(
    drawn: &Drawn,
    at: &Reference,
    own: Area,
    (look, chosen): (Look, bool),
    zoom: f32,
    cx: &mut Context<Story>,
) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let [name, more] = drawn.labels.get(at).cloned().unwrap_or_default();
    let style = style(at, look, chosen, &theme);
    let to = at.clone();
    let words = div()
        .flex_none()
        .w_full()
        .line_clamp(2)
        .text_ellipsis()
        .child(name);
    let more = div()
        .flex_none()
        .truncate()
        .text_size(px(12.5 * zoom))
        .line_height(px(16.0 * zoom))
        .text_color(theme.faint)
        .child(more);
    let dot = div()
        .absolute()
        .top_1()
        .right_1()
        .size(px(7.0 * zoom))
        .rounded_full()
        .bg(theme.fine);
    div()
        .id(SharedString::from(at.to_string()))
        .absolute()
        .left(px(own.left))
        .top(px(own.top))
        .w(px(own.wide))
        .h(px(own.high))
        .px(px(9.0 * zoom))
        .py(px(5.0 * zoom))
        .rounded(px(7.0 * zoom))
        .border(px(style.thick))
        .border_color(style.edge)
        .bg(style.ground)
        .text_color(style.ink)
        .text_size(px(15.5 * zoom))
        .line_height(px(19.0 * zoom))
        .overflow_hidden()
        .cursor_pointer()
        .flex()
        .flex_col()
        .child(words)
        .child(div().flex_1())
        .child(more)
        .when(look.been, |stop| stop.child(dot))
        .on_click(cx.listener(move |story, _, _, cx| story.look(&to, cx)))
}

pub(super) fn show(
    story: &Story,
    drawn: &Drawn,
    look: &impl Fn(&Reference) -> Look,
    cx: &mut Context<Story>,
) -> AnyElement {
    let theme = Theme::of(cx);
    let place = story.view.at(&drawn.chart);
    let chosen = story.here(cx);
    let marked = |at: &Reference| chosen.as_ref() == Some(at) || story.looked.as_ref() == Some(at);
    let lines = drawn.map.roads.iter().filter_map(|road| {
        let from = drawn.chart.stops.get(&road.from)?;
        let to = drawn.chart.stops.get(&road.to)?;
        let bright = marked(&road.from) || marked(&road.to);
        Some((place.on(*from), place.on(*to), bright))
    });
    let mut all = board(&theme, cx).child(roads(cx.entity(), lines.collect(), place, theme));
    let [wide, high] = story.view.size();
    for (at, area) in &drawn.chart.stops {
        let own = place.on(*area);
        if own.right() < 0.0 || own.bottom() < 0.0 || own.left > wide || own.top > high {
            continue;
        }
        all = all.child(stop(drawn, at, own, (look(at), marked(at)), place.zoom, cx));
    }
    if let Some(top) = drawn.chart.loose {
        let own = place.on(Area {
            top: top - 30.0,
            ..Area::default()
        });
        let words = div()
            .absolute()
            .left(px(own.left))
            .top(px(own.top))
            .text_color(theme.faint);
        all = all.child(
            words
                .text_size(px(15.0 * place.zoom))
                .child("No road leads here or away"),
        );
    }
    all.into_any_element()
}
