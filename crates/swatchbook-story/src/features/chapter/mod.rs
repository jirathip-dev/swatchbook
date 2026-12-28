use swatchbook::{Book, Entry, Kind, Link, Links};

/// The kind of a chapter, as in `chapter/dark-lamp`.
pub const CHAPTER: &str = "chapter";
/// The field of a chapter that names its scenes, in the order of the story.
pub const SCENES: &str = "Scenes";
/// The note on a scene that is no part of the main story.
pub const SIDE: &str = "side";
/// How the note begins on a scene that a player only sometimes gets, as in `only if you come too early`.
pub const ONLY_IF: &str = "only if";
/// The field that says what the player wants, on a chapter or on a scene of its own.
pub const WANTS: &str = "Wants";

/// A chapter of the story, for a person to read: a sentence about it, and its scenes in order.
#[derive(Debug)]
pub struct Chapter {
    entry: Entry,
    wants: String,
    scenes: Vec<Link>,
}

impl Chapter {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            entry: Entry::new(name),
            wants: String::new(),
            scenes: Vec::new(),
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.entry = self.entry.title(title);
        self
    }

    /// What it is about, in one sentence.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.entry = self.entry.text(text);
        self
    }

    /// Where the game keeps it, as a path in its repo.
    #[must_use]
    pub fn file(mut self, file: impl Into<String>) -> Self {
        self.entry = self.entry.file(file);
        self
    }

    /// What the player wants in it. A scene can say its own, in a field that is called [`WANTS`].
    #[must_use]
    pub fn wants(mut self, wants: impl Into<String>) -> Self {
        self.wants = wants.into();
        self
    }

    /// The next scene of the main story: a talk, a fight, a quest, an ending or any other entry.
    #[must_use]
    pub fn scene(mut self, kind: &str, name: &str) -> Self {
        self.scenes.push(Link::to(kind, name));
        self
    }

    /// A side story, which opens after the scene before it.
    #[must_use]
    pub fn side(mut self, kind: &str, name: &str) -> Self {
        self.scenes.push(Link::to(kind, name).note(SIDE));
        self
    }

    /// A scene that a player gets only then, such as `you come too early`. The main story goes on without it.
    #[must_use]
    pub fn only_if(mut self, kind: &str, name: &str, then: &str) -> Self {
        let note = format!("{ONLY_IF} {then}");
        self.scenes.push(Link::to(kind, name).note(note.trim()));
        self
    }
}

/// Adds the chapters to a book, in the order of the story.
pub fn add_chapters(book: &mut Book, chapters: impl IntoIterator<Item = Chapter>) {
    let entry = |own: Chapter| {
        let scenes: Links = own.scenes.into_iter().collect();
        own.entry.field(WANTS, own.wants).field(SCENES, scenes)
    };
    let entries = chapters.into_iter().map(entry);
    book.add(Kind::new(CHAPTER, "Chapters"), entries);
}

#[cfg(test)]
mod tests;
