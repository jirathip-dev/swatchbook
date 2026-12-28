use gpui::{
    AnyElement, Bounds, Context, Div, Hsla, IntoElement, Pixels, SharedString, Stateful, canvas,
    div, point, prelude::*, px, rems,
};
use swatchbook::Reference;
use swatchbook_story::{Area, Group, boxes, tiles};

use super::{Look, Story};
use crate::features::desk::Desk;
use crate::features::theme::Theme;

fn number(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

fn placed(id: String, area: Area) -> Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.wide))
        .h(px(area.high))
}

pub(super) fn show(
    story: &Story,
    look: &impl Fn(&Reference) -> Look,
    cx: &mut Context<Story>,
) -> AnyElement {
    let (theme, unit) = (Theme::of(cx), story.view.unit);
    let room = story.view.room.size;
    let room = [f32::from(room.width), f32::from(room.height) - 30.0 * unit];
    let groups = &story.maps.groups;
    let areas = boxes(groups.all.len(), room);
    let mut all = div()
        .id("glance")
        .size_full()
        .relative()
        .overflow_hidden()
        .rounded_lg();
    all = all
        .bg(theme.raised.opacity(0.45))
        .child(lines(story, &areas, theme, cx));
    for (group, area) in groups.all.iter().zip(&areas) {
        all = all.child(one(story, group, *area, look, cx));
    }
    let desk = story.desk.read(cx);
    let words = story.hovered.as_ref().map_or_else(
        || "Square: a talk. Round: anything else. Green edge: open now. Filled green: been there. Amber: has gaps.".to_owned(),
        |at| format!("{}   {at}", desk.name(at)),
    );
    let low = div().absolute().bottom_1().left_3().right_3().truncate();
    let ink = if story.hovered.is_some() {
        theme.ink
    } else {
        theme.faint
    };
    all.child(low.text_size(rems(0.85)).text_color(ink).child(words))
        .into_any_element()
}

fn lines(
    story: &Story,
    areas: &[Area],
    theme: Theme,
    cx: &mut Context<Story>,
) -> impl IntoElement + use<> {
    let groups = &story.maps.groups;
    let place = |at: &Reference| {
        let place = groups.all.iter().position(|group| group.at == *at)?;
        areas.get(place).copied()
    };
    let marked = story.maps.marked.clone();
    let mut roads = Vec::new();
    for ((from, to), count) in &groups.roads {
        if let (Some(start), Some(end)) = (place(from), place(to)) {
            let bright = marked.as_ref().is_some_and(|at| at == from || at == to);
            roads.push((start, end, 1.0 + number(*count).sqrt(), bright));
        }
    }
    let own = cx.entity();
    canvas(
        move |bounds: Bounds<Pixels>, _, cx| {
            own.update(cx, |story, cx| {
                if story.view.room != bounds {
                    story.view.room = bounds;
                    cx.notify();
                }
            });
        },
        move |bounds, (), window, _| {
            for (from, to, wide, bright) in &roads {
                let middle = |area: &Area| {
                    let (x, y) = (area.left + area.wide / 2.0, area.top + area.high / 2.0);
                    bounds.origin + point(px(x), px(y))
                };
                let mut path = gpui::PathBuilder::stroke(px(*wide));
                path.move_to(middle(from));
                path.line_to(middle(to));
                if let Ok(path) = path.build() {
                    window.paint_path(path, if *bright { theme.link } else { theme.line });
                }
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn one(
    story: &Story,
    group: &Group,
    area: Area,
    look: &impl Fn(&Reference) -> Look,
    cx: &mut Context<Story>,
) -> Stateful<Div> {
    let (theme, unit) = (Theme::of(cx), story.view.unit);
    let small = area.high < 112.0 * unit;
    let edge = if small { 7.0 } else { 12.0 } * unit;
    let looks: Vec<_> = group.stops.iter().map(|at| (at, look(at))).collect();
    let open = looks.iter().filter(|(_, look)| look.open).count();
    let count = match open {
        0 => format!("{} in all", group.stops.len()),
        open => format!("{} in all, {open} open", group.stops.len()),
    };
    let chosen = story.maps.marked.as_ref() == Some(&group.at);
    let to = group.at.clone();
    let title = div()
        .truncate()
        .text_size(rems(if small { 0.9 } else { 1.1 }))
        .child(group.name.clone());
    let count = div()
        .truncate()
        .text_size(rems(0.8))
        .text_color(theme.faint)
        .child(count);
    let head = if small { 24.0 } else { 52.0 } * unit;
    let room = [area.wide - 2.0 * edge, area.high - 2.0 * edge - head];
    let mut all = placed(group.at.to_string(), area)
        .p(px(edge))
        .rounded_lg()
        .border(px(if chosen { 2.5 } else { 1.0 }))
        .border_color(if chosen { theme.ink } else { theme.line })
        .bg(theme.raised)
        .cursor_pointer()
        .hover(move |own| own.border_color(theme.link))
        .on_click(cx.listener(move |story, _, _, cx| story.go(Some(&to), cx)))
        .child(title)
        .when(!small, |own| own.child(count));
    for (area, (at, look)) in tiles(looks.len(), room, 30.0 * unit).into_iter().zip(looks) {
        let area = Area {
            left: area.left + edge,
            top: area.top + edge + head,
            ..area
        };
        all = all.child(tile(story, at, look, area, cx));
    }
    all
}

fn tile(
    story: &Story,
    at: &Reference,
    look: Look,
    area: Area,
    cx: &mut Context<Story>,
) -> Stateful<Div> {
    let (theme, desk) = (Theme::of(cx), story.desk.read(cx));
    let ground = fill(desk, at, look, &theme);
    let talk = desk.edition.talks.iter().any(|kind| kind == at.kind());
    let round = if talk { 3.0 } else { area.wide / 2.0 };
    let open = look.open && look.found != Some(false);
    let (to, over) = (at.clone(), at.clone());
    placed(format!("tile {at}"), area)
        .rounded(px(round))
        .bg(ground)
        .border(px(if open { 2.0 } else { 0.0 }))
        .border_color(theme.fine)
        .hover(move |own| own.border(px(2.0)).border_color(theme.ink))
        .on_hover(cx.listener(move |story, over_it: &bool, _, cx| {
            story.hovered = over_it.then(|| over.clone());
            cx.notify();
        }))
        .on_click(cx.listener(move |story, _, _, cx| {
            cx.stop_propagation();
            story.look(&to, cx);
        }))
}

fn fill(desk: &Desk, at: &Reference, look: Look, theme: &Theme) -> Hsla {
    match (look.found, look.been || look.here, desk.open_gaps(at) > 0) {
        (Some(false), ..) => theme.ground,
        (Some(true), ..) => theme.link,
        (_, true, _) => theme.fine,
        (_, _, true) => theme.gap.opacity(0.75),
        _ => theme.faint.opacity(0.32),
    }
}
