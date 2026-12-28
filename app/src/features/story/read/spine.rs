use gpui::{Context, Div, FontWeight, Hsla, Stateful, div, prelude::*, px, rems};
use swatchbook::State;

use super::super::Story;
use super::telling::{Chapter, Scene};
use crate::features::bits::{button, small};
use crate::features::theme::Theme;

pub(super) fn show(story: &Story, cx: &mut Context<Story>) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let telling = &story.reading.telling;
    let here = story.reading.scene().map(|scene| scene.chapter);
    let mut rows = Vec::new();
    if !telling.told {
        let words = "This game has not said what its main story is. Here it is group by group.";
        rows.push(small(words, &theme).pb_2().into_any_element());
    }
    for (n, chapter) in telling.chapters.iter().enumerate() {
        rows.push(head(story, n, chapter, cx).into_any_element());
        if here != Some(n) {
            continue;
        }
        let scenes = telling.scenes.iter().enumerate();
        for (place, scene) in scenes.filter(|(_, scene)| scene.chapter == n) {
            rows.push(one(story, place, scene, cx).into_any_element());
        }
        rows.extend(approve(story, n, cx).map(IntoElement::into_any_element));
    }
    div()
        .id("spine")
        .track_scroll(&story.reading.scroll)
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .p_3()
        .children(rows)
}

fn head(story: &Story, n: usize, chapter: &Chapter, cx: &mut Context<Story>) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let first = story.reading.telling.first(n);
    let title = match chapter.number {
        Some(number) => format!("{number}  {}", chapter.title),
        None => chapter.title.clone(),
    };
    let count = story.reading.telling.tally(story.desk.read(cx), n);
    let line = div()
        .flex()
        .items_baseline()
        .gap_2()
        .child(
            div()
                .min_w_0()
                .font_weight(FontWeight::MEDIUM)
                .text_size(rems(1.1))
                .child(title),
        )
        .child(small(count, &theme).flex_none());
    let text = small(chapter.text.clone(), &theme).text_size(rems(0.9));
    div()
        .id(("chapter", n))
        .flex_none()
        .pt_2()
        .pb_1()
        .cursor_pointer()
        .hover(move |own| own.text_color(theme.link))
        .child(line)
        .when(!chapter.text.is_empty(), |own| own.child(text))
        .on_click(cx.listener(move |story, _, _, cx| {
            if let Some(first) = first {
                story.read(first, cx);
            }
        }))
}

fn approve(story: &Story, chapter: usize, cx: &mut Context<Story>) -> Option<Div> {
    let theme = Theme::of(cx);
    let ideas = story.reading.telling.ideas(story.desk.read(cx), chapter);
    let words = match ideas.len() {
        0 | 1 => return None,
        ideas => format!("Approve all {ideas} ideas"),
    };
    let act = button("approve all", words, &theme).border_color(theme.fine);
    let act = act.on_click(cx.listener(move |story, _, _, cx| story.approve_all(chapter, cx)));
    Some(div().flex_none().flex().py_2().pl(px(32.0)).child(act))
}

pub(super) fn state(
    story: &Story,
    scene: &Scene,
    cx: &Context<Story>,
) -> Option<(&'static str, Hsla)> {
    if !scene.planned() {
        return None;
    }
    let theme = Theme::of(cx);
    Some(match story.desk.read(cx).state(&scene.at) {
        State::New => ("idea", theme.gap),
        State::Fine => ("approved", theme.fine),
        State::Changed => ("changed since approved", theme.gap),
    })
}

fn one(story: &Story, place: usize, scene: &Scene, cx: &mut Context<Story>) -> Stateful<Div> {
    let theme = Theme::of(cx);
    let here = place == story.reading.place;
    let bar = div().absolute().top_0().bottom_0().left(px(9.0)).w(px(4.0));
    let bar = bar.bg(theme.link.opacity(0.55));
    let dot = |left: f32, size: f32| {
        div()
            .absolute()
            .top(rems(0.55))
            .left(px(left))
            .size(px(size))
            .rounded_full()
    };
    let row = div()
        .id(("scene", place))
        .relative()
        .flex_none()
        .cursor_pointer()
        .child(bar);
    let state = state(story, scene, cx);
    let row = if scene.aside.is_some() {
        let twig = div()
            .absolute()
            .top(rems(0.9))
            .left(px(13.0))
            .w(px(26.0))
            .h(px(2.0));
        let ring = dot(38.0, 12.0).border(px(3.0));
        let ring = ring.border_color(state.map_or(theme.faint, |(_, colour)| colour));
        row.pl(px(58.0))
            .child(twig.bg(theme.faint))
            .child(ring.bg(theme.ground))
    } else {
        let dot = dot(4.0, 14.0);
        row.pl(px(32.0)).child(match state {
            Some((_, colour)) => dot.border(px(3.0)).border_color(colour).bg(theme.ground),
            None => dot.bg(theme.link),
        })
    };
    let words = label(story, scene, here, cx);
    row.child(words)
        .on_click(cx.listener(move |story, _, _, cx| story.read(place, cx)))
}

fn label(story: &Story, scene: &Scene, here: bool, cx: &Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let name = story.desk.read(cx).name(&scene.at);
    let state = state(story, scene, cx);
    div()
        .px_2()
        .py(rems(0.25))
        .rounded_md()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x_2()
        .when(here, |own| own.bg(theme.chosen))
        .hover(move |own| own.bg(if here { theme.chosen } else { theme.raised }))
        .child(div().max_w_full().child(name))
        .children(
            scene
                .aside
                .clone()
                .map(|aside| small(aside, &theme).max_w_full()),
        )
        .children(state.map(|(words, colour)| {
            let words = small(words, &theme).flex_none();
            words.text_color(colour)
        }))
}
