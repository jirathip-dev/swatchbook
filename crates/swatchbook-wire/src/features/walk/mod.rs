use swatchbook::{Book, Reference};
use swatchbook_story::{Choice, Fact, Walk, World};

use crate::{Bytes, Message, Torn, Wire};

/// What an app asks of a walk. The walk itself stays in the game, with the game's rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Tell,
    Choose(Reference),
    Set(Reference, i64),
    Leave,
    Back,
    StartOver,
}

/// Where a walk is, as an app gets it after each question.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Walked {
    pub at: Option<Reference>,
    pub choices: Vec<Choice>,
    pub facts: Vec<Fact>,
    pub path: Vec<Reference>,
    pub began: bool,
}

impl Ask {
    /// Does what is asked, by the game's rules, and tells where the walk is now. A shut choice changes nothing.
    pub fn answer<W: World + Clone>(&self, walk: &mut Walk<W>, book: &Book) -> Walked {
        match self {
            Self::Tell => {}
            Self::Choose(to) => drop(walk.choose(to)),
            Self::Set(of, value) => walk.set(of, *value),
            Self::Leave => walk.leave(),
            Self::Back => drop(walk.back()),
            Self::StartOver => walk.start_over(),
        }
        Walked {
            at: walk.at().cloned(),
            choices: walk.choices(book),
            facts: walk.facts(),
            path: walk.path().cloned().collect(),
            began: walk.began(),
        }
    }
}

impl Message for Ask {
    const NAME: &'static str = "ask";
}

impl Message for Walked {
    const NAME: &'static str = "walked";
}

impl Wire for Ask {
    fn put(&self, to: &mut Vec<u8>) {
        match self {
            Self::Tell => to.push(0),
            Self::Choose(at) => {
                to.push(1);
                at.put(to);
            }
            Self::Set(of, value) => {
                to.push(2);
                of.put(to);
                value.put(to);
            }
            Self::Leave => to.push(3),
            Self::Back => to.push(4),
            Self::StartOver => to.push(5),
        }
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        Ok(match from.some(1)? {
            [0] => Self::Tell,
            [1] => Self::Choose(Wire::take(from)?),
            [2] => Self::Set(Wire::take(from)?, Wire::take(from)?),
            [3] => Self::Leave,
            [4] => Self::Back,
            [5] => Self::StartOver,
            _ => return Err(Torn),
        })
    }
}

impl Wire for Choice {
    fn put(&self, to: &mut Vec<u8>) {
        self.to.put(to);
        self.open.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let (to, open) = (Wire::take(from)?, Wire::take(from)?);
        Ok(Self { to, open })
    }
}

impl Wire for Fact {
    fn put(&self, to: &mut Vec<u8>) {
        self.of.put(to);
        self.value.put(to);
        self.most.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let (of, value, most) = (Wire::take(from)?, Wire::take(from)?, Wire::take(from)?);
        Ok(Self { of, value, most })
    }
}

impl Wire for Walked {
    fn put(&self, to: &mut Vec<u8>) {
        self.at.put(to);
        self.choices.put(to);
        self.facts.put(to);
        self.path.put(to);
        self.began.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        Ok(Self {
            at: Wire::take(from)?,
            choices: Wire::take(from)?,
            facts: Wire::take(from)?,
            path: Wire::take(from)?,
            began: Wire::take(from)?,
        })
    }
}

#[cfg(test)]
mod tests;
