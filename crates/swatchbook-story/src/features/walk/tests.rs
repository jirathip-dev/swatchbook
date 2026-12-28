use std::collections::BTreeMap;

use swatchbook::{Book, Entry, Kind, Link, Reference};

use crate::{Fact, Walk, World};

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
