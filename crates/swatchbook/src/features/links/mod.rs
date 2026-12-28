use std::fmt;

use crate::{Reference, Value};

/// Whether a link is also how a player comes from one thing to the other, or what this waits for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    #[default]
    None,
    To,
    From,
    Needs,
}

/// One thing that an entry names.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Link {
    pub to: Reference,
    pub note: String,
    pub way: Way,
    named: bool,
}

/// A field's value that names other entries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Links(Vec<Link>);

/// A link seen from its other end: who names an entry, and in which field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    pub by: Reference,
    pub field: String,
    pub link: Link,
}

impl Link {
    /// It names the other: an item's maker, or what a recipe takes. A link to an empty name is no link.
    #[must_use]
    pub fn to(kind: &str, name: &str) -> Self {
        Self {
            to: Reference::near(kind, name),
            note: String::new(),
            way: Way::None,
            named: !name.is_empty(),
        }
    }

    /// Whoever has this comes to the other: a chest and what lies in it.
    #[must_use]
    pub fn way_to(kind: &str, name: &str) -> Self {
        Self {
            way: Way::To,
            ..Self::to(kind, name)
        }
    }

    /// Whoever has the other comes to this: an item and who drops it.
    #[must_use]
    pub fn way_from(kind: &str, name: &str) -> Self {
        Self {
            way: Way::From,
            ..Self::to(kind, name)
        }
    }

    /// This stays shut without the other: a talk and the fact it asks for.
    #[must_use]
    pub fn needs(kind: &str, name: &str) -> Self {
        Self {
            way: Way::Needs,
            ..Self::to(kind, name)
        }
    }

    /// A few words beside it, such as how many.
    #[must_use]
    pub fn note(self, note: impl fmt::Display) -> Self {
        Self {
            note: note.to_string(),
            ..self
        }
    }
}

impl FromIterator<Link> for Links {
    fn from_iter<T: IntoIterator<Item = Link>>(links: T) -> Self {
        Self(links.into_iter().filter(|link| link.named).collect())
    }
}

impl Value for Link {
    fn words(&self) -> String {
        let Self { to, note, .. } = self;
        if !self.named {
            return String::new();
        }
        let gap = if note.is_empty() { "" } else { " " };
        format!("{to}{gap}{note}")
    }

    fn links(&self) -> &[Link] {
        if self.named {
            std::slice::from_ref(self)
        } else {
            &[]
        }
    }
}

impl Value for Links {
    fn words(&self) -> String {
        let all: Vec<_> = self.0.iter().map(Value::words).collect();
        all.join(", ")
    }

    fn links(&self) -> &[Link] {
        &self.0
    }
}

#[cfg(test)]
mod tests;
