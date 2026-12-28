use gpui::{App, Div, Entity, SharedString, div, prelude::*};
use swatchbook::{Book, Reference};

use crate::features::bits::name;
use crate::features::desk::Desk;
use crate::features::theme::Theme;
use crate::features::things::TITLE;

type Uses = Vec<(Reference, Vec<String>)>;

fn uses(book: &Book, at: &Reference) -> Uses {
    let mut uses = Uses::new();
    for (part, _) in book.parts(at) {
        for user in book.users(&part) {
            let home = book.home(&user.by).unwrap_or_else(|| user.by.clone());
            if home == *at {
                continue;
            }
            let how = [user.field.as_str(), &user.link.note].join(" ");
            let how = how.trim().to_owned();
            match uses.iter_mut().find(|(own, _)| *own == home) {
                Some((_, all)) if all.contains(&how) => {}
                Some((_, all)) => all.push(how),
                None => uses.push((home, vec![how])),
            }
        }
    }
    uses
}

fn by_kind(book: &Book, at: &Reference) -> Vec<(String, Uses)> {
    let uses = uses(book, at);
    let kinds = book.kinds().map(|kind| {
        let own = uses.iter().filter(|(home, _)| home.kind() == kind.id);
        (kind.title.clone(), own.cloned().collect())
    });
    kinds
        .filter(|(_, own): &(_, Uses)| !own.is_empty())
        .collect()
}

pub(super) fn show(own: &Entity<Desk>, at: &Reference, cx: &App) -> Option<Div> {
    let theme = Theme::of(cx);
    let kinds = by_kind(&own.read(cx).edition.book, at);
    if kinds.is_empty() {
        return None;
    }
    let mut all = div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_lg()
        .bg(theme.raised)
        .child("Used in");
    for (title, uses) in kinds {
        all = all.child(div().pt_1().text_color(theme.faint).child(title));
        for (home, ways) in uses {
            let id = SharedString::from(format!("user {home}"));
            let how = div().max_w_full().text_color(theme.faint);
            let line = div().flex().flex_wrap().gap_x_2().pl_3();
            let line = line.child(name(id, own, &home, TITLE, cx));
            all = all.child(line.child(how.child(ways.join(", "))));
        }
    }
    Some(all)
}

#[cfg(test)]
mod tests;
