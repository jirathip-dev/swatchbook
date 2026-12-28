use gpui::{Context, Div, SharedString, div, prelude::*};
use swatchbook_story::Choice;
use swatchbook_wire::Ask;

use super::Story;
use crate::features::bits::{button, small};
use crate::features::theme::Theme;

pub(super) fn show(choice: &Choice, cx: &mut Context<Story>) -> Option<Div> {
    if !choice.open || choice.outcomes.is_empty() {
        return None;
    }
    let theme = Theme::of(cx);
    let picks: Vec<_> = choice
        .outcomes
        .iter()
        .map(|outcome| {
            let ask = Ask::ChooseAs(choice.to.clone(), outcome.id.clone());
            let id = SharedString::from(format!("{} {}", choice.to, outcome.id));
            let pick = button(id, outcome.words.clone(), &theme);
            pick.on_click(cx.listener(move |story, _, _, cx| story.ask(&ask, cx)))
        })
        .collect();
    let words = "The game rolls for this. Or pick how it ends:";
    let all = div().flex().flex_col().gap_1().child(small(words, &theme));
    Some(all.child(div().flex().flex_wrap().gap_1().children(picks)))
}
