use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, rems};

use super::Story;
use crate::features::places::{Listed, Place};
use crate::features::theme::Theme;

fn cell() -> Div {
    div().w(rems(6.5)).flex_none().px_2().truncate()
}

fn first() -> Div {
    div().w(rems(14.0)).flex_none().px_2().truncate()
}

fn line() -> Div {
    div().flex().items_center().h(rems(1.9)).flex_none()
}

pub(super) fn show(story: &Story, cx: &mut Context<Story>) -> AnyElement {
    let (theme, own) = (Theme::of(cx), story.desk.clone());
    let desk = own.read(cx);
    let places = &desk.places;
    let title = |id: &String| {
        let kind = desk.edition.book.kinds().find(|kind| kind.id == *id);
        kind.map_or(id.clone(), |kind| kind.title.clone())
    };
    let titles: Vec<_> = places.kinds.iter().map(title).collect();
    let rows = places.all.iter().chain(&places.rest);
    let rows: Vec<_> = rows
        .map(|place| {
            let counts = places.kinds.iter().map(|kind| (kind, place.count(kind)));
            let counts: Vec<_> = counts.map(|(kind, n)| count(place, kind, n, cx)).collect();
            line()
                .border_t_1()
                .border_color(theme.line)
                .child(first().child(place.name.clone()))
                .children(counts)
                .child(
                    cell()
                        .text_color(theme.faint)
                        .child(place.total().to_string()),
                )
        })
        .collect();
    let head = line()
        .text_color(theme.faint)
        .child(first().child("Place"))
        .children(titles.into_iter().map(|title| cell().child(title)))
        .child(cell().child("In all"));
    let table = div().flex().flex_col().flex_none().p_2().child(head);
    div()
        .id("counts")
        .size_full()
        .overflow_scroll()
        .rounded_lg()
        .bg(theme.raised.opacity(0.45))
        .child(table.children(rows))
        .into_any_element()
}

fn count(place: &Place, kind: &str, count: usize, cx: &Context<Story>) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let listed = Listed {
        place: place.at.clone(),
        kind: kind.to_owned(),
    };
    let id = SharedString::from(format!("{} {kind}", place.at));
    let own = cell().id(id).child(count.to_string());
    if count == 0 {
        return own.text_color(theme.gap);
    }
    own.text_color(theme.link)
        .cursor_pointer()
        .hover(gpui::Styled::underline)
        .on_click(cx.listener(move |story, _, _, cx| {
            let listed = listed.clone();
            story.desk.update(cx, |desk, cx| desk.list(listed, cx));
        }))
}
