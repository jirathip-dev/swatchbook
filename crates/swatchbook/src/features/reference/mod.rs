use std::fmt;
use std::str::FromStr;

/// The short name of one entry: its kind and its name, such as `item/oil-lamp` or `spot/harbour/gate`.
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
        if !(plain(kind) && name.split('/').all(plain)) {
            return Err(BadReference::Letters);
        }
        Ok(Self {
            kind: kind.to_owned(),
            name: name.to_owned(),
        })
    }

    /// The nearest reference to any two texts: `Item` and `Oil Lamp` give `item/oil-lamp`.
    #[must_use]
    pub fn near(kind: &str, name: &str) -> Self {
        let parts: Vec<_> = name.split('/').filter(|part| !part.is_empty()).collect();
        let parts: Vec<_> = parts.into_iter().map(tidy).collect();
        Self {
            kind: tidy(kind),
            name: if parts.is_empty() {
                tidy("")
            } else {
                parts.join("/")
            },
        }
    }

    /// The reference of a part: `step` in `quest/fog` is `quest/fog/step`.
    #[must_use]
    pub fn part(&self, name: &str) -> Self {
        Self {
            kind: self.kind.clone(),
            name: format!("{}/{}", self.name, tidy(name)),
        }
    }

    /// The reference of what this is a part of, if its name has parts.
    #[must_use]
    pub fn whole(&self) -> Option<Self> {
        let (name, _) = self.name.rsplit_once('/')?;
        Some(Self {
            kind: self.kind.clone(),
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

fn fits(letter: char) -> bool {
    letter.is_ascii_lowercase() || letter.is_ascii_digit() || matches!(letter, '-' | '_')
}

fn plain(part: &str) -> bool {
    !part.is_empty() && part.chars().all(fits)
}

fn tidy(part: &str) -> String {
    if part.is_empty() {
        return "unnamed".to_owned();
    }
    let lower = part.chars().map(|letter| letter.to_ascii_lowercase());
    lower
        .map(|letter| if fits(letter) { letter } else { '-' })
        .collect()
}

impl FromStr for Reference {
    type Err = BadReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.split_once('/') {
            Some((kind, name)) => Self::new(kind, name),
            None => Err(BadReference::Shape),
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
            Self::Shape => "a reference is a kind and a name with a `/` between them",
            Self::Letters => "a kind and each part of a name hold only a to z, digits, `-` and `_`",
        })
    }
}

impl std::error::Error for BadReference {}

#[cfg(test)]
mod tests;
