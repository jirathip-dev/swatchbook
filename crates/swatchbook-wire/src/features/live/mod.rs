use swatchbook::Reference;

use crate::{Bytes, Message, Torn, Wire};

/// The app asks for one picture of an entry, seen like this. Angles are in radians, and a zoom of 1 shows all of it.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub at: Reference,
    pub number: u64,
    pub size: [u32; 2],
    /// The thing turns about its own height. As this grows, its front goes to the right.
    pub turn: f32,
    /// Then it tips. As this grows, its front goes down, and more of its top shows.
    pub tilt: f32,
    /// At 2 it is twice as large as at 1.
    pub zoom: f32,
}

/// One picture, row by row from the top, with red, green, blue and alpha for each point.
#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    pub at: Reference,
    /// The number of the view that it answers.
    pub number: u64,
    pub size: [u32; 2],
    pub pixels: Vec<u8>,
}

/// No picture is wider or higher than this.
pub const WIDEST: u32 = 8192;

impl std::fmt::Debug for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            at, number, size, ..
        } = self;
        write!(f, "Frame {{ {at}, number {number}, {size:?} }}")
    }
}

impl View {
    /// The picture that answers this view. Gives nothing if the pixels don't fill it.
    #[must_use]
    pub fn frame(&self, pixels: Vec<u8>) -> Option<Frame> {
        Some(Frame {
            at: self.at.clone(),
            number: self.number,
            size: self.size,
            pixels: (bytes_of(self.size)? == pixels.len()).then_some(pixels)?,
        })
    }
}

fn bytes_of([wide, high]: [u32; 2]) -> Option<usize> {
    let fits = (1..=WIDEST).contains(&wide) && (1..=WIDEST).contains(&high);
    if !fits {
        return None;
    }
    usize::try_from(u64::from(wide) * u64::from(high) * 4).ok()
}

fn put_size([wide, high]: [u32; 2], to: &mut Vec<u8>) {
    u64::from(wide).put(to);
    u64::from(high).put(to);
}

fn take_size(from: &mut Bytes) -> Result<([u32; 2], usize), Torn> {
    let mut one = || u32::try_from(u64::take(from)?).map_err(|_| Torn);
    let size = [one()?, one()?];
    Ok((size, bytes_of(size).ok_or(Torn)?))
}

fn number(from: &mut Bytes) -> Result<f32, Torn> {
    let bytes = from.some(4)?.try_into().map_err(|_| Torn)?;
    let number = f32::from_le_bytes(bytes);
    number.is_finite().then_some(number).ok_or(Torn)
}

impl Message for View {
    const NAME: &'static str = "view";
}

impl Message for Frame {
    const NAME: &'static str = "frame";
}

impl Wire for View {
    fn put(&self, to: &mut Vec<u8>) {
        self.at.put(to);
        self.number.put(to);
        put_size(self.size, to);
        for number in [self.turn, self.tilt, self.zoom] {
            to.extend(number.to_le_bytes());
        }
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        Ok(Self {
            at: Wire::take(from)?,
            number: Wire::take(from)?,
            size: take_size(from)?.0,
            turn: number(from)?,
            tilt: number(from)?,
            zoom: number(from)?,
        })
    }
}

impl Wire for Frame {
    fn put(&self, to: &mut Vec<u8>) {
        self.at.put(to);
        self.number.put(to);
        put_size(self.size, to);
        to.reserve(self.pixels.len());
        to.extend_from_slice(&self.pixels);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let (at, number) = (Wire::take(from)?, Wire::take(from)?);
        let (size, long) = take_size(from)?;
        let pixels = from.some(long)?.to_vec();
        Ok(Self {
            at,
            number,
            size,
            pixels,
        })
    }
}

#[cfg(test)]
mod tests;
