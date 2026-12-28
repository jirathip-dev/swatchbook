use swatchbook::{Book, Entry, Kind, Reference};
use swatchbook_story::{Fact, Outcome, Walk, World};

use crate::{Ask, Bytes, Torn, Walked, Wire};

#[derive(Clone)]
struct Night(i64);

impl World for Night {
    fn open(&self, at: &Reference) -> bool {
        at.name() != "captain" || self.0 > 0
    }

    fn choose(&mut self, at: &Reference) -> Option<Reference> {
        self.0 += i64::from(at.name() == "keeper/hail/light");
        (at.name() == "keeper").then(|| Reference::near("talk", "keeper/hail"))
    }

    fn facts(&self) -> Vec<Fact> {
        let of = Reference::near("fact", "lit");
        vec![Fact {
            of,
            value: self.0,
            most: 1,
        }]
    }

    fn set(&mut self, _: &Reference, value: i64) {
        self.0 = value;
    }

    fn least(&self, _: &Reference) -> i64 {
        -7
    }

    fn outcomes(&self, at: &Reference) -> Vec<Outcome> {
        let (id, words) = ("out".to_owned(), "It goes out".to_owned());
        let rolls = at.name().ends_with("light");
        rolls.then_some(Outcome { id, words }).into_iter().collect()
    }

    fn choose_as(&mut self, _: &Reference, _: &str) -> Option<Reference> {
        self.0 = -7;
        None
    }
}

fn ask(ask: &Ask, walk: &mut Walk<Night>, book: &Book) -> Result<Walked, Torn> {
    let mut bytes = Vec::new();
    ask.put(&mut bytes);
    let answer = Ask::take(&mut Bytes::new(&bytes))?.answer(walk, book);
    bytes.clear();
    answer.put(&mut bytes);
    let told = Walked::take(&mut Bytes::new(&bytes))?;
    assert_eq!(told, answer);
    Ok(told)
}

#[test]
fn an_app_walks_by_the_games_rules_through_bytes_alone() -> Result<(), Torn> {
    let mut book = Book::default();
    let hail = Entry::new("hail").parts([Entry::new("light")]);
    let keeper = Entry::new("keeper").parts([hail]);
    book.add(Kind::new("talk", "Talks"), [keeper, Entry::new("captain")]);
    let mut walk = Walk::new(Night(0), ["talk"]);
    let at = |name: &str| Reference::near("talk", name);
    let first = ask(&Ask::Tell, &mut walk, &book)?;
    let open: Vec<_> = first.choices.iter().map(|choice| choice.open).collect();
    assert_eq!((open, first.began), (vec![true, false], false));
    assert_eq!(ask(&Ask::Choose(at("captain")), &mut walk, &book)?, first);
    let line = ask(&Ask::Choose(at("keeper")), &mut walk, &book)?;
    assert_eq!(line.at, Some(at("keeper/hail")));
    let lit = ask(&Ask::Choose(at("keeper/hail/light")), &mut walk, &book)?;
    assert_eq!(lit.facts.first().map(|fact| fact.value), Some(1));
    assert_eq!(lit.path, [at("keeper"), at("keeper/hail/light")]);
    assert_eq!(ask(&Ask::Back, &mut walk, &book)?, line);
    assert_eq!(ask(&Ask::Leave, &mut walk, &book)?.at, None);
    assert_eq!(ask(&Ask::StartOver, &mut walk, &book)?, first);
    let set = ask(
        &Ask::Set(Reference::near("fact", "lit"), 1),
        &mut walk,
        &book,
    )?;
    assert!(set.choices.iter().all(|choice| choice.open));
    Ok(())
}

#[test]
fn a_number_below_0_and_a_chosen_roll_go_through_bytes_too() -> Result<(), Torn> {
    let mut book = Book::default();
    let hail = Entry::new("hail").parts([Entry::new("light")]);
    book.add(
        Kind::new("talk", "Talks"),
        [Entry::new("keeper").parts([hail])],
    );
    let mut walk = Walk::new(Night(0), ["talk"]);
    let at = |name: &str| Reference::near("talk", name);
    let line = ask(&Ask::Choose(at("keeper")), &mut walk, &book)?;
    let outcomes = line.choices.iter().flat_map(|choice| &choice.outcomes);
    assert_eq!(
        outcomes.map(|own| own.words.as_str()).collect::<Vec<_>>(),
        ["It goes out"]
    );
    let out = Ask::ChooseAs(at("keeper/hail/light"), "out".to_owned());
    let out = ask(&out, &mut walk, &book)?;
    let dial = out.facts.first().map(|dial| (dial.value, dial.least));
    assert_eq!((out.at, dial), (None, Some((-7, -7))));
    Ok(())
}
