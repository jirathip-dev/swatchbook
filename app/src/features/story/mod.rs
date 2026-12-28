mod chart;
mod counts;
mod dial;
mod facts;
mod glance;
mod keys;
mod maps;
mod moving;
mod outcomes;
mod panel;
mod place;
mod roads;

use std::collections::BTreeSet;

use gpui::{
    AnyElement, Context, Div, Entity, FocusHandle, IntoElement, Render, Window, div, prelude::*,
    rems,
};
use swatchbook::Reference;
use swatchbook_wire::Ask;

use super::bits::chip;
use super::desk::{Desk, Sheet};
use super::search::fits;
use super::theme::Theme;
use super::things;
use super::typing::Typing;
use maps::{Maps, Scope};
use place::View;

pub(crate) const PAGE: Sheet = Sheet {
    place: 2,
    title: "Story",
    make: |desk, _, cx| {
        let desk = desk.clone();
        let story = cx.new(|cx| Story::new(desk, cx));
        let focus = story.read(cx).focus.clone();
        (story.into(), focus)
    },
    count: |desk| desk.edition.map().stops.len(),
    keys: "Arrows: move    Enter: step in    1 to 9: answer    Backspace: a step back    O: at a glance    P: count by place    /: search    C: copy",
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Look {
    open: bool,
    been: bool,
    here: bool,
    found: Option<bool>,
}

struct Story {
    desk: Entity<Desk>,
    typing: Entity<Typing>,
    facts: Entity<Typing>,
    number: Entity<Typing>,
    turned: Option<Reference>,
    maps: Maps,
    view: View,
    looked: Option<Reference>,
    hovered: Option<Reference>,
    counting: bool,
    edition: u64,
    focus: FocusHandle,
}

impl Story {
    fn new(desk: Entity<Desk>, cx: &mut Context<Self>) -> Self {
        let typing = cx.new(|cx| Typing::new("Search the map", cx));
        let facts = cx.new(|cx| Typing::new("Search facts", cx));
        let number = cx.new(|cx| Typing::new("A number", cx));
        cx.observe(&desk, |story, _, cx| story.follow(cx)).detach();
        cx.observe(&typing, |_, _, cx| cx.notify()).detach();
        cx.observe(&facts, |_, _, cx| cx.notify()).detach();
        cx.observe(&number, |_, _, cx| cx.notify()).detach();
        Self {
            desk,
            typing,
            facts,
            number,
            turned: None,
            maps: Maps::default(),
            view: View::default(),
            looked: None,
            hovered: None,
            counting: false,
            edition: 0,
            focus: cx.focus_handle(),
        }
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let desk = self.desk.read(cx);
        let scope = self.maps.scope();
        if self.edition != desk.count_of_editions {
            self.edition = desk.count_of_editions;
            self.maps.take(desk);
            let book = &desk.edition.book;
            self.looked = self.looked.take().filter(|at| book.get(at).is_some());
        }
        let here = desk
            .edition
            .walked
            .as_ref()
            .and_then(|walked| walked.at.clone());
        let talk = here.as_ref().and_then(|at| desk.edition.book.home(at));
        let talk = talk.filter(|talk| desk.edition.talks.iter().any(|kind| kind == talk.kind()));
        self.maps.enter(desk, talk);
        self.changed(&scope);
        if let Some(here) = here {
            self.view.uncover(self.maps.drawn(), &here);
        }
        cx.notify();
    }

    fn changed(&mut self, before: &Scope) {
        if self.maps.scope() != *before {
            self.view.place = None;
        }
    }

    fn ask(&self, ask: &Ask, cx: &mut Context<Self>) {
        self.desk.update(cx, |desk, cx| {
            if !desk.runs() {
                desk.said = Some("Start the game to walk through its story.".to_owned());
                cx.notify();
            }
            desk.tell(ask);
        });
    }

    fn go(&mut self, to: Option<&Reference>, cx: &mut Context<Self>) {
        let scope = self.maps.scope();
        self.maps.go(self.desk.read(cx), to);
        self.looked = None;
        self.counting = false;
        self.changed(&scope);
        cx.notify();
    }

    fn look(&mut self, at: &Reference, cx: &mut Context<Self>) {
        if let Some(group) = self.maps.beside(at) {
            return self.go(Some(&group), cx);
        }
        let inside = matches!(self.maps.scope(), Scope::Inside(_));
        if inside {
            return self.ask(&Ask::Choose(at.clone()), cx);
        }
        self.counting = false;
        let scope = self.maps.scope();
        self.maps.reveal(self.desk.read(cx), at);
        self.changed(&scope);
        self.looked = Some(at.clone());
        self.view.uncover(self.maps.drawn(), at);
        cx.notify();
    }

    fn step_in(&mut self, at: &Reference, cx: &mut Context<Self>) {
        self.looked = Some(at.clone());
        self.ask(&Ask::Choose(at.clone()), cx);
    }

    fn open(&self, at: &Reference, cx: &mut Context<Self>) {
        self.desk
            .update(cx, |desk, cx| desk.open(at, things::TITLE, cx));
    }

    fn here(&self, cx: &gpui::App) -> Option<Reference> {
        let walked = self.desk.read(cx).edition.walked.as_ref();
        walked
            .and_then(|walked| walked.at.clone())
            .or(self.looked.clone())
    }

    fn looks(&self, cx: &gpui::App) -> impl Fn(&Reference) -> Look + use<> {
        let desk = self.desk.read(cx);
        let walked = desk.edition.walked.clone().unwrap_or_default();
        let open = walked.choices.iter().filter(|choice| choice.open);
        let open: BTreeSet<_> = open.map(|choice| choice.to.clone()).collect();
        let been: BTreeSet<_> = walked.path.into_iter().collect();
        let words = self.typing.read(cx).text();
        let stops = self.maps.map.stops.iter().map(|stop| &stop.at);
        let told = stops.filter(|at| fits(desk.told(at), &words));
        let found: BTreeSet<_> = told.cloned().collect();
        let searching = !words.trim().is_empty();
        move |at| Look {
            open: open.contains(at),
            been: been.contains(at),
            here: walked.at.as_ref() == Some(at),
            found: searching.then(|| found.contains(at)),
        }
    }

    fn counts(&self, cx: &gpui::App) -> bool {
        let known = !self.desk.read(cx).places.all.is_empty();
        let inside = matches!(self.maps.scope(), Scope::Inside(_));
        known && !inside && (self.counting || self.maps.map.stops.is_empty())
    }

    fn count(&mut self, cx: &mut Context<Self>) {
        self.counting = !self.counting;
        cx.notify();
    }

    fn top(&self, cx: &Context<Self>) -> Div {
        let theme = Theme::of(cx);
        let scope = self.maps.scope();
        let mut top = div().flex_none().h(rems(2.1)).flex().items_center().gap_2();
        let inside = matches!(scope, Scope::Inside(_));
        let counts = self.counts(cx);
        if self.maps.long() && !inside {
            let glance = chip(
                "glance",
                "At a glance",
                scope == Scope::Glance && !counts,
                &theme,
            )
            .flex_none();
            top = top.child(glance.on_click(cx.listener(|story, _, _, cx| story.go(None, cx))));
        }
        let known = !self.desk.read(cx).places.all.is_empty();
        if !inside && known && !self.maps.map.stops.is_empty() {
            let count = chip("count", "Count by place", counts, &theme).flex_none();
            top = top.child(count.on_click(cx.listener(|story, _, _, cx| story.count(cx))));
        }
        let words = match &scope {
            _ if counts => "The thinnest place first. Click a number for its list.".to_owned(),
            Scope::Glance => String::new(),
            Scope::Group(name) => name.clone(),
            Scope::Whole => "The whole story".to_owned(),
            Scope::Inside(talk) => format!("Inside: {}", self.desk.read(cx).name(talk)),
        };
        top = top
            .child(div().min_w_0().truncate().child(words))
            .child(div().flex_1());
        let search = div().w(rems(15.0)).flex_none().child(self.typing.clone());
        top.when(!inside && !counts, |top| top.child(search))
    }

    fn map(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.counts(cx) {
            return counts::show(self, cx);
        }
        let look = self.looks(cx);
        match self.maps.drawn() {
            Some(drawn) => chart::show(self, drawn, &look, cx),
            None => glance::show(self, &look, cx),
        }
    }
}

impl Render for Story {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.view.unit = f32::from(window.rem_size()) / 16.0;
        let theme = Theme::of(cx);
        let story = !self.maps.map.stops.is_empty() || self.desk.read(cx).edition.walked.is_some();
        let side = div()
            .w(rems(22.0))
            .flex_none()
            .h_full()
            .border_l_1()
            .border_color(theme.line)
            .child(panel::show(self, cx));
        let map = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .child(self.top(cx))
            .child(div().flex_1().min_h_0().child(self.map(cx)));
        div()
            .size_full()
            .flex()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(map)
            .when(story, |page| page.child(side))
    }
}
