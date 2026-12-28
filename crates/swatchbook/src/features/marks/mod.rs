use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use crate::{Print, Reference};

/// The entries that a person has looked at and found fine, one a line in a text file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks(BTreeMap<Reference, BTreeSet<Print>>);

/// Whether nobody has marked an entry, it is as it was when marked, or it has changed since.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    New,
    Fine,
    Changed,
}

/// The number of the first line that is not a mark, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadMark(pub usize);

impl Marks {
    /// Marks an entry as fine, as it is now.
    pub fn mark(&mut self, entry: Reference, print: Print) {
        self.0.insert(entry, BTreeSet::from([print]));
    }

    pub fn unmark(&mut self, entry: &Reference) {
        self.0.remove(entry);
    }

    #[must_use]
    pub fn state(&self, entry: &Reference, print: Print) -> State {
        match self.0.get(entry) {
            None => State::New,
            Some(prints) if prints.contains(&print) => State::Fine,
            Some(_) => State::Changed,
        }
    }
}

fn mark(line: &str) -> Option<(Reference, Print)> {
    let (entry, print) = line.split_once(' ')?;
    Some((entry.parse().ok()?, print.trim_start().parse().ok()?))
}

impl FromStr for Marks {
    type Err = BadMark;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut marks = Self::default();
        for (number, line) in (1..).zip(text.lines()) {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (entry, print) = mark(line).ok_or(BadMark(number))?;
            marks.0.entry(entry).or_default().insert(print);
        }
        Ok(marks)
    }
}

impl fmt::Display for Marks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "# Looked at in Swatchbook and found fine.")?;
        for (entry, prints) in &self.0 {
            for print in prints {
                writeln!(f, "{entry} {print}")?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for BadMark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {} is not a reference and a print", self.0)
    }
}

impl std::error::Error for BadMark {}

#[cfg(test)]
mod tests;
