use swatchbook::{Book, Entry, Gap, Kind, Print, Reference};

use crate::{Bytes, Torn, Wire};

impl Wire for Print {
    fn put(&self, to: &mut Vec<u8>) {
        self.to_string().put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        String::take(from)?.parse().map_err(|_| Torn)
    }
}

fn put_entry(entry: &Entry, to: &mut Vec<u8>) {
    for words in [
        &entry.name,
        &entry.title,
        &entry.text,
        &entry.file,
        &entry.group,
    ] {
        words.put(to);
    }
    entry.drawn.put(to);
    entry.start.put(to);
    entry.made_of.put(to);
    list(&entry.fields, to, Wire::put);
    list(&entry.parts, to, put_entry);
}

fn list<T>(all: &[T], to: &mut Vec<u8>, put: impl Fn(&T, &mut Vec<u8>)) {
    u64::try_from(all.len()).unwrap_or(u64::MAX).put(to);
    for one in all {
        put(one, to);
    }
}

struct Part(Entry);

impl Wire for Part {
    fn put(&self, to: &mut Vec<u8>) {
        put_entry(&self.0, to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let mut entry = Entry::new(String::take(from)?);
        entry.title = String::take(from)?;
        entry.text = String::take(from)?;
        entry.file = String::take(from)?;
        entry.group = String::take(from)?;
        entry.drawn = bool::take(from)?;
        entry.start = bool::take(from)?;
        entry.made_of = Wire::take(from)?;
        entry.fields = Vec::take(from)?;
        let parts: Vec<Self> = from.deeper(Vec::take)?;
        entry.parts = parts.into_iter().map(|Self(part)| part).collect();
        Ok(Self(entry))
    }
}

struct Found(Reference, Gap);

impl Wire for Found {
    fn put(&self, to: &mut Vec<u8>) {
        self.0.put(to);
        self.1.title.put(to);
        self.1.detail.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let at = Reference::take(from)?;
        let (title, detail) = (String::take(from)?, String::take(from)?);
        Ok(Self(at, Gap { title, detail }))
    }
}

struct Shelf {
    id: String,
    title: String,
    entries: Vec<Part>,
}

impl Wire for Shelf {
    fn put(&self, to: &mut Vec<u8>) {
        self.id.put(to);
        self.title.put(to);
        self.entries.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        Ok(Self {
            id: String::take(from)?,
            title: String::take(from)?,
            entries: Vec::take(from)?,
        })
    }
}

impl Wire for Book {
    fn put(&self, to: &mut Vec<u8>) {
        let kinds: Vec<_> = self.kinds().collect();
        list(&kinds, to, |kind, to| {
            kind.id.put(to);
            kind.title.put(to);
            let entries: Vec<_> = self.of(&kind.id).map(|(_, entry)| entry).collect();
            list(&entries, to, |entry, to| put_entry(entry, to));
        });
        let gaps = self.gaps();
        let gaps: Vec<_> = gaps
            .iter()
            .map(|(at, gap)| Found(at.clone(), gap.clone()))
            .collect();
        gaps.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let mut book = Self::default();
        for Shelf { id, title, entries } in Vec::take(from)? {
            let mut kind = Kind::new(&id, title);
            kind.checks.clear();
            book.add(kind, entries.into_iter().map(|Part(entry)| entry));
        }
        for Found(at, gap) in Vec::take(from)? {
            book.report(at, &gap.title, &gap.detail);
        }
        Ok(book)
    }
}

#[cfg(test)]
mod tests;
