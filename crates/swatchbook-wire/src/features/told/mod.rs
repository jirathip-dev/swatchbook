use std::any::Any;

use swatchbook::{Colour, Field, Link, Value, Way};

use crate::{Bytes, Torn, Wire};

/// A field's value as an app gets it: its words, and what it names. A game's own type arrives like this too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub words: String,
    pub links: Vec<Link>,
}

impl Value for Told {
    fn words(&self) -> String {
        self.words.clone()
    }

    fn links(&self) -> &[Link] {
        &self.links
    }
}

impl Wire for Link {
    fn put(&self, to: &mut Vec<u8>) {
        self.to.put(to);
        self.note.put(to);
        to.push(match self.way {
            Way::None => 0,
            Way::To => 1,
            Way::From => 2,
            Way::Needs => 3,
        });
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let at = swatchbook::Reference::take(from)?;
        let mut link = Self::to(at.kind(), at.name()).note(String::take(from)?);
        link.way = match from.some(1)? {
            [0] => Way::None,
            [1] => Way::To,
            [2] => Way::From,
            [3] => Way::Needs,
            _ => return Err(Torn),
        };
        Ok(link)
    }
}

impl Wire for Field {
    fn put(&self, to: &mut Vec<u8>) {
        self.label.put(to);
        let value: &dyn Any = self.value.as_ref();
        if let Some(Colour(colour)) = value.downcast_ref::<Colour>() {
            to.push(1);
            to.extend(colour);
            return;
        }
        to.push(0);
        self.value.words().put(to);
        self.value.links().to_vec().put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let label = String::take(from)?;
        let value: Box<dyn Value> = match from.some(1)? {
            [0] => Box::new(Told {
                words: String::take(from)?,
                links: Vec::take(from)?,
            }),
            [1] => Box::new(Colour(from.some(3)?.try_into().map_err(|_| Torn)?)),
            _ => return Err(Torn),
        };
        Ok(Self { label, value })
    }
}
