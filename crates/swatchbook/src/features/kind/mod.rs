use crate::{Check, LOST_LINK, Reference};

/// A sort of thing that a game has.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Kind {
    pub id: String,
    pub title: String,
    pub checks: Vec<Check>,
}

impl Kind {
    /// The first part of its entries' references, and what a person calls all of them.
    #[must_use]
    pub fn new(id: &str, title: impl Into<String>) -> Self {
        Self {
            id: Reference::near(id, "").kind().to_owned(),
            title: title.into(),
            checks: vec![LOST_LINK],
        }
    }

    /// What each of its entries should have. The book says which do not.
    #[must_use]
    pub fn expects(mut self, checks: impl IntoIterator<Item = Check>) -> Self {
        self.checks.extend(checks);
        self
    }
}
