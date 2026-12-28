use gpui::{Context, Div, FontWeight, IntoElement, SharedString, div, prelude::*, rems};
use swatchbook::{Entry, Reference, Way};
use swatchbook_story::Choice;
use swatchbook_wire::{Ask, Walked};

use super::{Story, facts, outcomes, roads};
use crate::features::bits::{button, reference, small};
use crate::features::desk::Desk;
use crate::features::theme::Theme;

pub(super) fn show(story: &Story, cx: &mut Context<Story>) -> impl IntoElement + use<> {
    let (theme, desk) = (Theme::of(cx), story.desk.read(cx));
    let walked = desk.edition.walked.clone().unwrap_or_default();
    let here = walked.at.clone();
    let mut acts = div().flex_none().flex().flex_wrap().gap_2();
    for (id, words, ask, on) in [
        ("back", "Back a step", Ask::Back, walked.began),
        ("over", "Start over", Ask::StartOver, walked.began),
        ("leave", "Leave", Ask::Leave, here.is_some()),
    ] {
        let act = button(id, words, &theme).opacity(if on { 1.0 } else { 0.45 });
        acts = acts.child(act.on_click(cx.listener(move |story, _, _, cx| {
            if on {
                story.ask(&ask, cx);
            }
        })));
    }
    let body = match &here {
        Some(at) => talk(story, at, &walked, cx),
        None => between(story, &walked, cx),
    };
    let runs = story.desk.read(cx).runs();
    let still = small(
        "The game is not running. This is where the walk was.",
        &theme,
    );
    div()
        .id("panel")
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_3()
        .p_3()
        .child(acts)
        .when(!runs, |panel| panel.child(still))
        .child(body)
        .child(div().flex_none().h_px().w_full().bg(theme.line))
        .child(facts::show(story, &walked.facts, cx))
}

fn list() -> Div {
    div().flex_none().flex().flex_col().gap_2()
}

fn talk(story: &Story, at: &Reference, walked: &Walked, cx: &mut Context<Story>) -> Div {
    let (theme, own) = (Theme::of(cx), story.desk.clone());
    let entry = |at: &Reference, desk: &Desk| {
        let entry = desk.edition.book.get(at);
        entry.map_or_default(|entry| (entry.title.clone(), entry.text.clone()))
    };
    let (title, text) = entry(at, own.read(cx));
    let speaker = div().font_weight(FontWeight::MEDIUM).child(title.clone());
    let mut all = list()
        .when(!title.is_empty(), |all| all.child(speaker))
        .child(
            div()
                .text_size(rems(1.15))
                .line_height(rems(1.6))
                .child(text),
        )
        .child(reference("copy line", &own, at, &theme));
    if walked.choices.is_empty() {
        let (words, to) = ("Show the entry", at.clone());
        let show = button("show", words, &theme)
            .on_click(cx.listener(move |story, _, _, cx| story.open(&to, cx)));
        return all
            .child(div().text_color(theme.faint).child("It ends here."))
            .child(div().flex().child(show));
    }
    for (number, choice) in (1..).zip(&walked.choices) {
        all = all.child(reply(story, number, choice, cx));
    }
    all
}

fn reply(story: &Story, number: usize, choice: &Choice, cx: &mut Context<Story>) -> Div {
    let (theme, own) = (Theme::of(cx), story.desk.clone());
    let desk = own.read(cx);
    let (to, open) = (choice.to.clone(), choice.open);
    let asks = desk
        .edition
        .book
        .get(&to)
        .and_then(|entry| asks(desk, entry, open));
    let words = div()
        .flex()
        .gap_2()
        .child(div().flex_none().child(number.to_string()));
    let words = words.child(div().min_w_0().child(desk.name(&to)));
    let act = div()
        .id(("reply", number))
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(if open { theme.fine } else { theme.line })
        .bg(theme.raised)
        .text_color(if open { theme.ink } else { theme.faint })
        .when(open, |act| {
            act.cursor_pointer().hover(move |act| act.bg(theme.chosen))
        })
        .child(words);
    let ask = Ask::Choose(to.clone());
    let act = act.on_click(cx.listener(move |story, _, _, cx| {
        if open {
            story.ask(&ask, cx);
        }
    }));
    let copy = reference(("copy reply", number), &own, &to, &theme);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(act)
        .children(outcomes::show(choice, cx))
        .children(asks.map(|words| small(words, &theme)))
        .child(copy)
}

pub(super) fn asks(desk: &Desk, entry: &Entry, open: bool) -> Option<String> {
    let links = entry.links().map(|(_, link)| link);
    let own = links.filter(|link| link.way == Way::Needs || link.note.starts_with("not"));
    let names: Vec<_> = own
        .map(|link| {
            let words = [link.note.as_str(), &desk.name(&link.to)].join(" ");
            words.trim().to_owned()
        })
        .collect();
    let first = if open { "Asks for" } else { "Shut. Asks for" };
    (!names.is_empty()).then(|| format!("{first}: {}", names.join(", ")))
}

fn between(story: &Story, walked: &Walked, cx: &mut Context<Story>) -> Div {
    let theme = Theme::of(cx);
    let group = story
        .maps
        .open()
        .map(|group| (group.name.clone(), group.stops.clone()));
    let here = |at: &Reference| group.as_ref().is_none_or(|(_, stops)| stops.contains(at));
    let mut all = list();
    if let Some(at) = &story.looked {
        all = all.child(looked(story, at, walked, cx));
    }
    let title = group.as_ref().map_or("Open now".to_owned(), |(name, _)| {
        format!("Open now: {name}")
    });
    all = all.child(div().text_color(theme.faint).child(title));
    for choice in walked
        .choices
        .iter()
        .filter(|choice| choice.open && here(&choice.to))
    {
        all = all.child(stop(story, "open", &choice.to, cx));
    }
    all
}

pub(super) fn stop(
    story: &Story,
    id: &str,
    at: &Reference,
    cx: &mut Context<Story>,
) -> impl IntoElement + use<> {
    let (theme, to) = (Theme::of(cx), at.clone());
    div()
        .id(SharedString::from(format!("{id} {at}")))
        .truncate()
        .text_color(theme.link)
        .cursor_pointer()
        .hover(gpui::Styled::underline)
        .child(story.desk.read(cx).name(at))
        .on_click(cx.listener(move |story, _, _, cx| story.look(&to, cx)))
}

fn looked(story: &Story, at: &Reference, walked: &Walked, cx: &mut Context<Story>) -> Div {
    let (theme, own) = (Theme::of(cx), story.desk.clone());
    let desk = own.read(cx);
    let choice = walked.choices.iter().find(|choice| choice.to == *at);
    let open = choice.is_some_and(|choice| choice.open);
    let asks = desk
        .edition
        .book
        .get(at)
        .and_then(|entry| asks(desk, entry, open));
    let title = div()
        .text_size(rems(1.15))
        .font_weight(FontWeight::MEDIUM)
        .child(desk.name(at));
    let (to, entry) = (at.clone(), at.clone());
    let step = button("step", "Step in", &theme).opacity(if open { 1.0 } else { 0.45 });
    let step = step.on_click(cx.listener(move |story, _, _, cx| {
        if open {
            story.step_in(&to, cx);
        }
    }));
    let show = button("entry", "Show the entry", &theme);
    let show = show.on_click(cx.listener(move |story, _, _, cx| story.open(&entry, cx)));
    let own_scene = at.clone();
    let read = button("read it", "Read it", &theme);
    let read = read.on_click(cx.listener(move |story, _, _, cx| story.read_at(&own_scene, cx)));
    let all = list()
        .pb_2()
        .border_b_1()
        .border_color(theme.line)
        .child(title)
        .child(reference("copy stop", &own, at, &theme))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(step)
                .child(read)
                .child(show),
        )
        .children(choice.and_then(|choice| outcomes::show(choice, cx)))
        .children(asks.map(|words| small(words, &theme)));
    all.children(roads::show(story, at, cx))
}
