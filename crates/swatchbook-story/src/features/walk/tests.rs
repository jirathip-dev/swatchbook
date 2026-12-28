use std::collections::BTreeMap;

use swatchbook::{Book, Entry, Kind, Link, Reference};

use crate::{Dial, Fact, Outcome, Walk, World};

#[derive(Clone, Debug, Default)]
pub(crate) struct Door {
    knocks: i64,
}

fn at(name: &str) -> Reference {
    Reference::near("talk", name)
}

pub(crate) fn book() -> Book {
    let mut book = Book::default();
    let part = |name: &str, to| Entry::new(name).field("Leads to", Link::to("talk", to));
    let line = Entry::new("wait").parts([part("knock", "door/wait"), part("enter", "")]);
    let shut = Entry::new("window").parts([Entry::new("glass")]);
    book.add(
        Kind::new("talk", "Talks"),
        [Entry::new("door").parts([line]), shut],
    );
    book
}

impl World for Door {
    fn open(&self, at: &Reference) -> bool {
        let shut = BTreeMap::from([("window", false), ("door/wait/enter", self.knocks == 3)]);
        shut.get(at.name()).copied().unwrap_or(true)
    }

    fn choose(&mut self, to: &Reference) -> Option<Reference> {
        self.knocks = (self.knocks + i64::from(to.name().ends_with("knock"))).min(3);
        (!to.name().ends_with("enter")).then(|| at("door/wait"))
    }

    fn facts(&self) -> Vec<Fact> {
        vec![Fact {
            of: Reference::near("fact", "knocks"),
            value: self.knocks,
            most: 3,
        }]
    }

    fn set(&mut self, _: &Reference, value: i64) {
        self.knocks = value;
    }
}

fn open(walk: &Walk<Door>, book: &Book) -> Vec<(String, bool)> {
    let choices = walk.choices(book).into_iter();
    choices
        .map(|choice| (choice.to.name().to_owned(), choice.open))
        .collect()
}

#[test]
fn a_walk_shows_every_choice_and_which_the_game_keeps_shut() {
    let book = book();
    let mut walk = Walk::new(Door::default(), ["talk"]);
    let talks = [("door".to_owned(), true), ("window".to_owned(), false)];
    assert_eq!(open(&walk, &book), talks);
    assert!(!walk.choose(&at("window")) && !walk.began());
    assert!(walk.choose(&at("door")));
    let shut = ("door/wait/enter".to_owned(), false);
    assert!(open(&walk, &book).contains(&shut));
    walk.set(&Reference::near("fact", "knocks"), 3);
    assert!(!open(&walk, &book).contains(&shut));
    assert!(walk.choose(&at("door/wait/enter")));
    assert_eq!(walk.at(), None);
}

#[test]
fn each_step_back_undoes_one_thing() {
    let mut walk = Walk::new(Door::default(), ["talk"]);
    walk.choose(&at("door"));
    walk.choose(&at("door/wait/knock"));
    walk.set(&Reference::near("fact", "knocks"), 3);
    walk.leave();
    walk.leave();
    let knocks = |walk: &Walk<Door>| walk.facts().first().map(|fact| fact.value);
    let path: Vec<_> = walk.path().map(Reference::name).collect();
    assert_eq!(path, ["door", "door/wait/knock"]);
    assert_eq!((walk.at(), knocks(&walk)), (None, Some(3)));
    assert!(walk.back());
    assert_eq!(walk.at(), Some(&at("door/wait")));
    assert!(walk.back());
    assert_eq!(knocks(&walk), Some(1));
    assert!(walk.back() && walk.back() && !walk.back());
    assert_eq!((walk.at(), knocks(&walk)), (None, Some(0)));
}

#[derive(Clone, Debug, Default)]
struct Dice {
    trust: i64,
}

impl World for Dice {
    fn open(&self, at: &Reference) -> bool {
        at.name() != "door/wait/enter"
    }

    fn choose(&mut self, at: &Reference) -> Option<Reference> {
        self.choose_as(at, "win")
    }

    fn facts(&self) -> Vec<Fact> {
        vec![Fact {
            of: Reference::near("fact", "trust"),
            value: self.trust,
            most: 10,
        }]
    }

    fn set(&mut self, _: &Reference, value: i64) {
        self.trust = value;
    }

    fn least(&self, _: &Reference) -> i64 {
        -10
    }

    fn outcomes(&self, _: &Reference) -> Vec<Outcome> {
        let outcome = |id: &str| Outcome {
            id: id.to_owned(),
            words: format!("You {id}"),
        };
        ["win", "lose"].map(outcome).to_vec()
    }

    fn choose_as(&mut self, _: &Reference, outcome: &str) -> Option<Reference> {
        self.trust = if outcome == "win" { 5 } else { -5 };
        Some(at("door/wait"))
    }
}

#[test]
fn a_person_picks_how_a_roll_ends_or_lets_the_game_roll() {
    let trust = |walk: &Walk<Dice>| walk.facts().first().map(|fact| fact.value);
    let mut walk = Walk::new(Dice::default(), ["talk"]);
    let (door, shut) = (at("door"), at("door/wait/enter"));
    let named: Vec<_> = walk
        .choices(&book())
        .into_iter()
        .flat_map(|choice| choice.outcomes)
        .map(|outcome| outcome.id)
        .collect();
    assert_eq!(named, ["win", "lose", "win", "lose"]);
    assert!(walk.choose_as(&door, "lose"));
    assert_eq!((trust(&walk), walk.path().count()), (Some(-5), 1));
    assert!(!walk.choose_as(&door, "draw") && !walk.choose_as(&shut, "win"));
    assert_eq!(trust(&walk), Some(-5), "a refusal changes nothing");
    assert!(walk.back() && !walk.back(), "a refusal is no step");
    assert!(walk.choose(&door));
    assert_eq!(trust(&walk), Some(5));
}

#[test]
fn a_game_that_names_no_least_and_no_outcomes_goes_on_as_before() {
    let mut walk = Walk::new(Door::default(), ["talk"]);
    let least = |least: Vec<Dial>| least.first().map(|dial| (dial.least, dial.most));
    assert_eq!(least(walk.dials()), Some((0, 3)));
    let choices = walk.choices(&book());
    assert!(choices.iter().all(|choice| choice.outcomes.is_empty()));
    assert!(!walk.choose_as(&at("door"), "win") && !walk.began());
    let below = Walk::new(Dice::default(), ["talk"]);
    assert_eq!(least(below.dials()), Some((-10, 10)));
}

#[derive(Clone, Debug, Default)]
struct Stage {
    talk: Option<String>,
    lit: i64,
}

impl World for Stage {
    fn open(&self, at: &Reference) -> bool {
        match (&self.talk, at.name().split_once('/')) {
            (Some(talk), Some((own, _))) => talk == own,
            (None, None) => true,
            _ => false,
        }
    }

    fn choose(&mut self, to: &Reference) -> Option<Reference> {
        let (talk, _) = to.name().split_once('/').unwrap_or((to.name(), ""));
        self.talk = Some(talk.to_owned());
        Some(at("door/wait"))
    }

    fn facts(&self) -> Vec<Fact> {
        let fact = |kind, name| Fact {
            of: Reference::near(kind, name),
            value: self.lit,
            most: 1,
        };
        [("item", "wick"), ("fact", "lit"), ("item", "oil")]
            .map(|(kind, name)| fact(kind, name))
            .to_vec()
    }

    fn set(&mut self, _: &Reference, lit: i64) {
        *self = Self { talk: None, lit };
    }

    fn leave(&mut self) {
        self.talk = None;
    }

    fn resume(&mut self, at: &Reference) {
        self.talk = at.name().split('/').next().map(ToOwned::to_owned);
    }
}

#[test]
fn a_game_that_holds_its_own_talk_is_told_to_leave_it_and_to_go_on() {
    let mut walk = Walk::new(Stage::default(), ["talk"]);
    let (door, knock) = (at("door"), at("door/wait/knock"));
    walk.set(&Reference::near("fact", "lit"), 0);
    assert!(walk.choose(&door) && !walk.choose(&at("window")));
    walk.set(&Reference::near("fact", "lit"), 1);
    assert_eq!(walk.at(), Some(&at("door/wait")));
    assert!(walk.choose(&knock), "a number changed inside the talk");
    walk.leave();
    assert!(!walk.choose(&knock) && walk.choose(&at("window")));
}

#[test]
fn numbers_come_one_kind_after_another() {
    let dials = Walk::new(Stage::default(), ["talk"]).dials();
    let names: Vec<_> = dials.iter().map(|dial| dial.of.to_string()).collect();
    assert_eq!(names, ["item/wick", "item/oil", "fact/lit"]);
}
