use crate::{Link, Print, Value};

/// One thing of a game. A name or a text that is empty counts as missing.
#[derive(Debug)]
#[non_exhaustive]
pub struct Entry {
    pub name: String,
    pub title: String,
    pub text: String,
    /// Where the game keeps it, as a path in its repo.
    pub file: String,
    /// The chapter or place it belongs to, for a person to read.
    pub group: String,
    pub drawn: bool,
    pub start: bool,
    pub fields: Vec<Field>,
    pub parts: Vec<Entry>,
    /// The gaps that the game found by itself: what is wrong in a word or two, and more about it.
    pub gaps: Vec<(String, String)>,
    pub made_of: Option<Print>,
}

/// One line about an entry.
#[derive(Debug)]
pub struct Field {
    pub label: String,
    pub value: Box<dyn Value>,
}

impl Entry {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            title: String::new(),
            text: String::new(),
            file: String::new(),
            group: String::new(),
            drawn: false,
            start: false,
            fields: Vec::new(),
            parts: Vec::new(),
            gaps: Vec::new(),
            made_of: None,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    #[must_use]
    pub fn file(mut self, file: impl Into<String>) -> Self {
        self.file = file.into();
        self
    }

    /// The chapter or place it belongs to. A long story is shown group by group.
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    /// Whether the game has something to draw for it.
    #[must_use]
    pub fn drawn(mut self, drawn: bool) -> Self {
        self.drawn = drawn;
        self
    }

    /// Whether a player has it, or can come to it, from the first moment.
    #[must_use]
    pub fn start(mut self, start: bool) -> Self {
        self.start = start;
        self
    }

    /// Adds a line about it, unless the value is empty.
    #[must_use]
    pub fn field(mut self, label: impl Into<String>, value: impl Value) -> Self {
        if !value.words().is_empty() {
            self.fields.push(Field {
                label: label.into(),
                value: Box::new(value),
            });
        }
        self
    }

    /// Adds things that only exist inside it, such as a quest's steps or a talk's lines.
    #[must_use]
    pub fn parts(mut self, parts: impl IntoIterator<Item = Self>) -> Self {
        self.parts.extend(parts);
        self
    }

    /// Adds a gap that the game found by itself.
    #[must_use]
    pub fn gap(mut self, title: impl Into<String>, detail: impl Into<String>) -> Self {
        self.gaps.push((title.into(), detail.into()));
        self
    }

    /// Bytes the book does not show, such as its model. When they change, the entry has changed.
    #[must_use]
    pub fn made_of(mut self, bytes: &[u8]) -> Self {
        self.made_of = Some(Print::new([bytes]));
        self
    }

    /// Every link in its own fields. Those of its parts are in [`Book::parts`](crate::Book::parts).
    pub fn links(&self) -> impl Iterator<Item = (&Field, &Link)> {
        let fields = self.fields.iter();
        fields.flat_map(|field| field.value.links().iter().map(move |link| (field, link)))
    }
}

#[cfg(test)]
mod tests;
