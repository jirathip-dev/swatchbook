use std::fmt;

use swatchbook::Reference;

/// Something that can be written as bytes and read back.
pub trait Wire: Sized {
    fn put(&self, to: &mut Vec<u8>);

    fn take(from: &mut Bytes) -> Result<Self, Torn>;
}

/// Bytes that are still to be read. Whatever they hold, reading them gives a value or [`Torn`].
#[derive(Clone, Debug)]
pub struct Bytes<'a> {
    left: &'a [u8],
    depth: u8,
}

/// The bytes end too early, or are not what they should be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Torn;

const DEEPEST: u8 = 32;

impl<'a> Bytes<'a> {
    #[must_use]
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            left: bytes,
            depth: 0,
        }
    }

    pub(crate) fn some(&mut self, count: usize) -> Result<&'a [u8], Torn> {
        let (now, left) = self.left.split_at_checked(count).ok_or(Torn)?;
        self.left = left;
        Ok(now)
    }

    pub(crate) fn deeper<T>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<T, Torn>,
    ) -> Result<T, Torn> {
        if self.depth == DEEPEST {
            return Err(Torn);
        }
        self.depth += 1;
        let value = read(self);
        self.depth -= 1;
        value
    }

    pub(crate) fn rest(&self) -> &'a [u8] {
        self.left
    }

    pub(crate) fn end(&self) -> Result<(), Torn> {
        if self.left.is_empty() {
            Ok(())
        } else {
            Err(Torn)
        }
    }
}

impl fmt::Display for Torn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the bytes are torn or were written by something else")
    }
}

impl std::error::Error for Torn {}

impl Wire for u64 {
    fn put(&self, to: &mut Vec<u8>) {
        to.extend(self.to_le_bytes());
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let bytes = from.some(8)?.try_into().map_err(|_| Torn)?;
        Ok(Self::from_le_bytes(bytes))
    }
}

impl Wire for i64 {
    fn put(&self, to: &mut Vec<u8>) {
        self.cast_unsigned().put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        u64::take(from).map(u64::cast_signed)
    }
}

impl Wire for bool {
    fn put(&self, to: &mut Vec<u8>) {
        to.push(u8::from(*self));
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        match from.some(1)? {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(Torn),
        }
    }
}

fn length(count: usize, to: &mut Vec<u8>) {
    u64::try_from(count).unwrap_or(u64::MAX).put(to);
}

impl Wire for String {
    fn put(&self, to: &mut Vec<u8>) {
        length(self.len(), to);
        to.extend(self.as_bytes());
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let count = usize::try_from(u64::take(from)?).map_err(|_| Torn)?;
        let bytes = from.some(count)?.to_vec();
        Self::from_utf8(bytes).map_err(|_| Torn)
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn put(&self, to: &mut Vec<u8>) {
        length(self.len(), to);
        for one in self {
            one.put(to);
        }
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        let count = u64::take(from)?;
        let mut all = Self::new();
        for _ in 0..count {
            let before = from.left.len();
            all.push(T::take(from)?);
            if from.left.len() == before {
                return Err(Torn);
            }
        }
        Ok(all)
    }
}

impl<T: Wire> Wire for Option<T> {
    fn put(&self, to: &mut Vec<u8>) {
        self.is_some().put(to);
        if let Some(one) = self {
            one.put(to);
        }
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        bool::take(from)?.then(|| T::take(from)).transpose()
    }
}

impl Wire for Reference {
    fn put(&self, to: &mut Vec<u8>) {
        self.to_string().put(to);
    }

    fn take(from: &mut Bytes) -> Result<Self, Torn> {
        String::take(from)?.parse().map_err(|_| Torn)
    }
}

#[cfg(test)]
mod tests;
