use gpui::{Context, Div, div, prelude::*};
use swatchbook::Reference;
use swatchbook_story::Road;

use super::Story;
use super::panel::stop;
use crate::features::bits::small;
use crate::features::theme::Theme;

pub(super) fn show(story: &Story, at: &Reference, cx: &mut Context<Story>) -> Option<Div> {
    let (theme, own) = (Theme::of(cx), story.desk.clone());
    let mut all = div().flex().flex_col().gap_2();
    let mut any = false;
    for (words, back) in [("Comes from", true), ("Leads to", false)] {
        let ends = |road: &Road| {
            if back {
                road.to.clone()
            } else {
                road.from.clone()
            }
        };
        let roads: Vec<_> = story
            .maps
            .map
            .roads
            .iter()
            .filter(|road| ends(road) == *at)
            .collect();
        if roads.is_empty() {
            continue;
        }
        any = true;
        all = all.child(div().text_color(theme.faint).child(words));
        for road in roads {
            let other = if back { &road.from } else { &road.to };
            all = all.child(stop(story, words, other, cx));
            let names: Vec<_> = road
                .through
                .iter()
                .map(|at| own.read(cx).name(at))
                .collect();
            if !names.is_empty() {
                all = all.child(small(format!("because of: {}", names.join(", ")), &theme));
            }
        }
    }
    any.then_some(all)
}
