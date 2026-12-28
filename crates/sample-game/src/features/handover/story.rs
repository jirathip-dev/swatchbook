use swatchbook::Reference;
use swatchbook_story::{Fact, World as Story};

use crate::features::content::{FACTS, ITEMS, Reply, TALKS, Talk};
use crate::features::world::World;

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
        let ending = self.ending.map(|ending| Reference::near("ending", ending));
        let line = self.talk.map(|(talk, line)| format!("{talk}/{line}"));
        ending.or_else(|| Some(Reference::near("talk", &line?)))
    }

    fn facts(&self) -> Vec<Fact> {
        let fact = |kind, name, on: bool| Fact {
            of: Reference::near(kind, name),
            value: on.into(),
            most: 1,
        };
        let facts = FACTS
            .iter()
            .map(|own| fact("fact", own.id, self.knows(own.id)));
        let has = |item| self.bag().any(|own| own == item);
        let items = ITEMS.iter().map(|own| fact("item", own.id, has(own.id)));
        facts.chain(items).collect()
    }

    fn set(&mut self, of: &Reference, value: i64) {
        if let Some(fact) = FACTS
            .iter()
            .find(|own| own.id == of.name() && of.kind() == "fact")
        {
            self.know(fact.id, value > 0);
        }
        if let Some(item) = ITEMS
            .iter()
            .find(|own| own.id == of.name() && of.kind() == "item")
        {
            self.carry(item.id, value > 0);
        }
    }
}

#[cfg(test)]
mod tests;
