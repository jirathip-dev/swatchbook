use std::fmt;
use std::str::FromStr;

/// The short name of one entry: its kind and its name, such as `item/oil-lamp`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Reference {
    kind: String,
    name: String,
}

/// Why a text is not a [`Reference`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadReference {
    Shape,
    Letters,
}

impl Reference {
    pub fn new(kind: &str, name: &str) -> Result<Self, BadReference> {
        if !(plain(kind) && plain(name)) {
            return Err(BadReference::Letters);
        }
        Ok(Self {
            kind: kind.to_owned(),
            name: name.to_owned(),
        })
    }

    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

fn plain(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl FromStr for Reference {
    type Err = BadReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.split_once('/') {
            Some((kind, name)) if !name.contains('/') => Self::new(kind, name),
            _ => Err(BadReference::Shape),
        }
    }
}

impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.kind, self.name)
    }
}

impl fmt::Display for BadReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Shape => "a reference is a kind and a name with one `/` between them",
            Self::Letters => "a kind and a name hold only a to z, digits and dashes",
        })
    }
}

impl std::error::Error for BadReference {}

#[cfg(test)]
mod tests;
