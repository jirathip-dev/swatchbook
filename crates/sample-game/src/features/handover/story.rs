use swatchbook::Reference;
use swatchbook_story::{Fact, Outcome, World as Story};

use crate::features::content::{FACTS, ITEMS, Reply, Roll, TALKS, Talk};
use crate::features::world::{World, rolls};

fn talk(at: &Reference) -> Option<&'static Talk> {
    let (name, _) = at.name().split_once('/').unwrap_or((at.name(), ""));
    TALKS.iter().find(|talk| talk.id == name)
}

fn reply(at: &Reference) -> Option<&'static Reply> {
    let mut names = at.name().split('/').skip(1);
    let line = names.next()?;
    let line = talk(at)?.lines.iter().find(|own| own.id == line)?;
    let name = names.next()?;
    line.replies.iter().find(|own| own.id == name)
}

fn ends(at: &Reference) -> impl Iterator<Item = &'static Roll> {
    let mut names = at.name().split('/');
    let mut name = || names.next().unwrap_or_default();
    rolls([name(), name(), name()])
}

fn after(world: &World) -> Option<Reference> {
    let ending = world.ending.map(|ending| Reference::near("ending", ending));
    let line = world.talk.map(|(talk, line)| format!("{talk}/{line}"));
    ending.or_else(|| Some(Reference::near("talk", &line?)))
}

impl Story for World {
    fn open(&self, at: &Reference) -> bool {
        if self.ending.is_some() || at.kind() != "talk" {
            return false;
        }
        match (reply(at), talk(at)) {
            (Some(reply), _) => self.holds(reply.when),
            (None, Some(talk)) => self.reaches(talk.at) && self.holds(talk.when),
            (None, None) => false,
        }
    }

    fn choose(&mut self, at: &Reference) -> Option<Reference> {
        let talk = talk(at)?;
        if let Some(reply) = reply(at) {
            self.answer(reply);
        } else {
            self.place = talk.at;
            self.begin(talk);
        }
        after(self)
    }

    fn facts(&self) -> Vec<Fact> {
        let fact = |kind, name, value, most| Fact {
            of: Reference::near(kind, name),
            value,
            most,
        };
        let facts = FACTS
            .iter()
            .map(|own| fact("fact", own.id, self.value(own.id), own.most));
        let has = |item| i64::from(self.bag().any(|own| own == item));
        let items = ITEMS.iter().map(|own| fact("item", own.id, has(own.id), 1));
        facts.chain(items).collect()
    }

    fn set(&mut self, of: &Reference, value: i64) {
        if let Some(fact) = FACTS
            .iter()
            .find(|own| own.id == of.name() && of.kind() == "fact")
        {
            self.know(fact.id, value.clamp(fact.least, fact.most));
        }
        if let Some(item) = ITEMS
            .iter()
            .find(|own| own.id == of.name() && of.kind() == "item")
        {
            self.carry(item.id, value > 0);
        }
    }

    fn leave(&mut self) {
        self.talk = None;
    }

    fn least(&self, of: &Reference) -> i64 {
        let own =
            |fact: &&crate::features::content::Fact| fact.id == of.name() && of.kind() == "fact";
        FACTS.iter().find(own).map_or(0, |fact| fact.least)
    }

    fn outcomes(&self, at: &Reference) -> Vec<Outcome> {
        let outcome = |roll: &Roll| Outcome {
            id: roll.id.to_owned(),
            words: roll.words.to_owned(),
        };
        ends(at).map(outcome).collect()
    }

    fn choose_as(&mut self, at: &Reference, outcome: &str) -> Option<Reference> {
        self.fall(ends(at).find(|roll| roll.id == outcome)?);
        after(self)
    }
}

#[cfg(test)]
mod tests;
