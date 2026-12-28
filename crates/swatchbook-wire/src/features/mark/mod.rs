use swatchbook::{Marks, Print, Reference};

use crate::{Bytes, Message, Torn, Wire};

/// The app marks an entry as fine as it is now, or takes the mark away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub at: Reference,
    pub print: Option<Print>,
}

/// A few words from the game for the person at the app, such as why a mark could not be kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said(pub String);

impl Message for Mark {
    const NAME: &'static str = "mark";
}

impl Message for Marks {
    const NAME: &'static str = "marks";
}

impl Message for Said {
    const NAME: &'static str = "said";
}

impl Wire for Mark {
    fn put(&self, to: &mut Vec<u8>) {
        self.at.put(to);
        self.print.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let (at, print) = (Wire::take(from)?, Wire::take(from)?);
        Ok(Self { at, print })
    }
}

impl Wire for Marks {
    fn put(&self, to: &mut Vec<u8>) {
        self.to_string().put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        String::take(from)?.parse().map_err(|_| Torn)
    }
}

impl Wire for Said {
    fn put(&self, to: &mut Vec<u8>) {
        self.0.put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        String::take(from).map(Self)
    }
}
