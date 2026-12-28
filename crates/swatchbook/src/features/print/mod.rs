use std::fmt;
use std::str::FromStr;

use crate::{Book, Entry, Gap, Gaps, Reference};

/// A fingerprint of an entry with its gaps. It is the same on every computer and in every version of Rust.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Print(u64);

/// A text that is not a [`Print`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadPrint;

const START: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;
const DIGITS: usize = 16;

impl Print {
    /// The FNV-1a hash of the parts, with the length after each one.
    #[must_use]
    pub fn new<T: AsRef<[u8]>>(parts: impl IntoIterator<Item = T>) -> Self {
        let mut hash = START;
        for part in parts {
            let part = part.as_ref();
            let length = u64::try_from(part.len()).unwrap_or(u64::MAX).to_le_bytes();
            for byte in part.iter().chain(&length) {
                hash = (hash ^ u64::from(*byte)).wrapping_mul(PRIME);
            }
        }
        Self(hash)
    }
}

impl Book {
    /// The print of an entry and its parts as the book shows them. Where the file lies makes no difference.
    #[must_use]
    pub fn print(&self, entry: &Reference, gaps: &Gaps) -> Option<Print> {
        let parts = self.parts(entry);
        let prints: Vec<_> = parts
            .map(|(at, part)| one(&at, part, gaps.of(&at)).0.to_le_bytes())
            .collect();
        (!prints.is_empty()).then(|| Print::new(prints))
    }
}

fn one(at: &Reference, part: &Entry, gaps: &[Gap]) -> Print {
    let made_of = part.made_of.map(|print| print.to_string());
    let mut told = vec![
        at.to_string(),
        part.title.clone(),
        part.text.clone(),
        part.drawn.to_string(),
        made_of.unwrap_or_default(),
    ];
    for field in &part.fields {
        told.extend([field.label.clone(), field.value.words()]);
    }
    told.push(String::new());
    for gap in gaps {
        told.extend([gap.title.clone(), gap.detail.clone()]);
    }
    Print::new(told)
}

impl fmt::Display for Print {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:0DIGITS$x}", self.0)
    }
}

impl FromStr for Print {
    type Err = BadPrint;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let plain = text.len() == DIGITS && text.bytes().all(|b| b.is_ascii_hexdigit());
        let number = plain.then(|| u64::from_str_radix(text, 16).ok()).flatten();
        number.map(Self).ok_or(BadPrint)
    }
}

impl fmt::Display for BadPrint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a print is {DIGITS} digits from 0 to f")
    }
}

impl std::error::Error for BadPrint {}

#[cfg(test)]
mod tests;
