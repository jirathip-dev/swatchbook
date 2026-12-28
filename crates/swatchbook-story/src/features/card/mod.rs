use swatchbook::{Book, Entry, Kind, Link};

use crate::WANTS;

/// The kind of a planned scene, as in `card/goat`. A chapter names it like any other scene.
pub const CARD: &str = "card";
/// The field of a card that names the scene which was built from it.
pub const BUILT: &str = "Built as";
/// The field of a choice on a card that says what it changes.
pub const CHANGES: &str = "Changes";

/// A scene that is planned and not yet in the game: who wants what, the choices, and what they change.
#[derive(Debug)]
pub struct Card(Entry);

impl Card {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self(Entry::new(name))
    }

    #[must_use]
    pub fn title(self, title: impl Into<String>) -> Self {
        Self(self.0.title(title))
    }

    /// What happens, in a sentence or two.
    #[must_use]
    pub fn text(self, text: impl Into<String>) -> Self {
        Self(self.0.text(text))
    }

    /// Where the game keeps it, as a path in its repo.
    #[must_use]
    pub fn file(self, file: impl Into<String>) -> Self {
        Self(self.0.file(file))
    }

    /// The name of the place where it happens.
    #[must_use]
    pub fn place(self, place: impl Into<String>) -> Self {
        Self(self.0.group(place))
    }

    /// What the player wants in it. Without this, it is what the player wants in the chapter.
    #[must_use]
    pub fn wants(self, wants: impl Into<String>) -> Self {
        Self(self.0.field(WANTS, wants.into()))
    }

    /// Somebody in the scene, and what they want. In plain words, since they may not be in the game yet.
    #[must_use]
    pub fn who(self, name: impl Into<String>, wants: impl Into<String>) -> Self {
        let wants = wants.into();
        let words = if wants.is_empty() {
            wants
        } else {
            format!("wants {wants}")
        };
        Self(self.0.field(name, words))
    }

    /// Something that a player can choose, and what it changes.
    #[must_use]
    pub fn choice(self, words: impl Into<String>, changes: impl Into<String>) -> Self {
        let name = format!("choice-{}", self.0.parts.len() + 1);
        let choice = Entry::new(name).text(words);
        Self(self.0.parts([choice.field(CHANGES, changes.into())]))
    }

    /// The scene in the game that was built from it. The story then shows that scene in its place.
    #[must_use]
    pub fn built(self, kind: &str, name: &str) -> Self {
        Self(self.0.field(BUILT, Link::to(kind, name)))
    }
}

/// Adds the planned scenes to a book. A person approves one by marking it as fine.
pub fn add_cards(book: &mut Book, cards: impl IntoIterator<Item = Card>) {
    let entries = cards.into_iter().map(|Card(entry)| entry);
    book.add(Kind::new(CARD, "Planned scenes"), entries);
}

#[cfg(test)]
mod tests;
