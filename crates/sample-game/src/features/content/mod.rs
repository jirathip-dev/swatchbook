#[cfg(feature = "dev")]
mod cards;
#[cfg(feature = "dev")]
mod chapters;
mod endings;
#[cfg(feature = "dev")]
mod facts;
mod items;
mod people;
mod places;
mod quests;
mod rolls;
mod talks;

use super::look::Part;
use super::world::{Then, When};

#[cfg(feature = "dev")]
pub(crate) use cards::CARDS;
#[cfg(feature = "dev")]
pub(crate) use chapters::{CHAPTERS, WANTED};
pub(crate) use endings::ENDINGS;
#[cfg(feature = "dev")]
pub(crate) use facts::FACTS;
pub(crate) use items::ITEMS;
pub(crate) use people::PEOPLE;
pub(crate) use places::PLACES;
pub(crate) use quests::QUESTS;
pub(crate) use rolls::ROLLS;
pub(crate) use talks::TALKS;

#[derive(Debug)]
pub(crate) struct Item {
    pub(crate) id: &'static str,
    pub(crate) words: &'static str,
    pub(crate) look: &'static [Part],
}

pub(crate) fn told(words: &str) -> (&str, &str) {
    let (name, about) = words.split_once('\n').unwrap_or((words, ""));
    (name.trim(), about.trim())
}

impl Item {
    pub(crate) fn name(&self) -> &'static str {
        told(self.words).0
    }

    pub(crate) fn about(&self) -> &'static str {
        told(self.words).1
    }
}

#[derive(Debug)]
pub(crate) struct Person {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
    pub(crate) sells: &'static [&'static str],
    pub(crate) look: &'static [Part],
}

#[derive(Debug)]
pub(crate) struct Place {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
    pub(crate) lies: &'static [&'static str],
    pub(crate) roads: &'static [(&'static str, &'static [When])],
    pub(crate) look: &'static [Part],
}

#[cfg(feature = "dev")]
#[derive(Debug)]
pub(crate) struct Chapter {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
    pub(crate) wants: &'static str,
    pub(crate) scenes: &'static [Scene],
}

#[cfg(feature = "dev")]
#[derive(Debug)]
pub(crate) struct Scene {
    pub(crate) kind: &'static str,
    pub(crate) name: &'static str,
    pub(crate) note: &'static str,
}

#[cfg(feature = "dev")]
#[derive(Debug)]
pub(crate) struct Fact {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) least: i64,
    pub(crate) most: i64,
}

#[derive(Debug)]
pub(crate) struct Talk {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) at: &'static str,
    pub(crate) with: &'static str,
    pub(crate) when: &'static [When],
    pub(crate) lines: &'static [Line],
}

#[derive(Debug)]
pub(crate) struct Line {
    pub(crate) id: &'static str,
    pub(crate) words: &'static str,
    pub(crate) replies: &'static [Reply],
}

#[derive(Debug)]
pub(crate) struct Reply {
    pub(crate) id: &'static str,
    pub(crate) words: &'static str,
    pub(crate) when: &'static [When],
    pub(crate) then: &'static [Then],
    pub(crate) to: &'static str,
}

#[derive(Debug)]
pub(crate) struct Roll {
    pub(crate) reply: [&'static str; 3],
    pub(crate) id: &'static str,
    pub(crate) words: &'static str,
    pub(crate) then: &'static [Then],
    pub(crate) to: &'static str,
}

#[derive(Debug)]
pub(crate) struct Quest {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
    pub(crate) from: &'static str,
    pub(crate) steps: &'static [Step],
}

#[derive(Debug)]
pub(crate) struct Step {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) done: &'static [When],
}

#[derive(Debug)]
pub(crate) struct Ending {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
}

#[cfg(test)]
mod tests;
