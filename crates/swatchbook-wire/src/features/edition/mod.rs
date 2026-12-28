use swatchbook::{Book, Marks};
use swatchbook_story::Map;

use crate::{Bytes, Message, Torn, Walked, Wire};

/// All that an app needs to show a game: its book, which kinds make up the story, and where the walk is.
#[derive(Debug, Default)]
pub struct Edition {
    /// The game's name, for a person to read.
    pub name: String,
    pub book: Book,
    /// The kinds that a person can step into.
    pub talks: Vec<String>,
    /// The other kinds on the map.
    pub more: Vec<String>,
    /// Nothing, for a game without a story.
    pub walked: Option<Walked>,
    pub marks: Marks,
}

const HEADER: &[u8] = b"swatchbook 2\n";

impl Edition {
    /// The map of the story. It is worked out here, from the same links as in the game.
    #[must_use]
    pub fn map(&self) -> Map {
        let kinds = self.talks.iter().chain(&self.more);
        Map::story(&self.book, kinds.map(String::as_str))
    }

    /// The bytes of a file, to show the book when no game is running.
    #[must_use]
    pub fn file(&self) -> Vec<u8> {
        let mut bytes = HEADER.to_vec();
        self.put(&mut bytes);
        bytes
    }

    /// Reads such a file. One from another version is [`Torn`]: the next game that runs writes a new one.
    pub fn read(file: &[u8]) -> Result<Self, Torn> {
        let mut bytes = Bytes::new(file.strip_prefix(HEADER).ok_or(Torn)?);
        let edition = Self::take(&mut bytes)?;
        bytes.end().map(|()| edition)
    }
}

impl Message for Edition {
    const NAME: &'static str = "edition";
}

impl Wire for Edition {
    fn put(&self, to: &mut Vec<u8>) {
        self.name.put(to);
        self.book.put(to);
        self.talks.put(to);
        self.more.put(to);
        self.walked.put(to);
        self.marks.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        Ok(Self {
            name: Wire::take(from)?,
            book: Wire::take(from)?,
            talks: Wire::take(from)?,
            more: Wire::take(from)?,
            walked: Wire::take(from)?,
            marks: Wire::take(from)?,
        })
    }
}

#[cfg(test)]
mod tests;
