use std::io::{self, Read, Write};

use crate::{Bytes, Torn, Wire};

/// Something that goes over the connection under a name of its own.
pub trait Message: Wire {
    const NAME: &'static str;
}

/// A message that came in and is not yet read. A name that nobody knows can be passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heard {
    pub name: String,
    whole: Vec<u8>,
    start: usize,
}

const MOST: u64 = 300 * 1024 * 1024;
const LONG: usize = 8;
const FIRST: u64 = 32 * 1024 * 1024;

/// One message as bytes: how long it is, its name and itself.
pub fn pack<M: Message>(message: &M) -> io::Result<Vec<u8>> {
    let mut bytes = vec![0; LONG];
    M::NAME.to_owned().put(&mut bytes);
    message.put(&mut bytes);
    let long = u64::try_from(bytes.len() - LONG).unwrap_or(u64::MAX);
    if long > MOST {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    if let Some(first) = bytes.first_chunk_mut::<LONG>() {
        *first = long.to_le_bytes();
    }
    Ok(bytes)
}

pub fn tell<M: Message>(to: &mut impl Write, message: &M) -> io::Result<()> {
    to.write_all(&pack(message)?)
}

/// Waits for one message. A message that says it is too long is refused before any memory is taken.
pub fn hear(from: &mut impl Read) -> io::Result<Heard> {
    let mut long = [0; 8];
    from.read_exact(&mut long)?;
    let long = u64::from_le_bytes(long);
    if long > MOST {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let first = usize::try_from(long.min(FIRST)).unwrap_or(0);
    let mut body = Vec::with_capacity(first);
    from.take(long).read_to_end(&mut body)?;
    if u64::try_from(body.len()).unwrap_or(u64::MAX) < long {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let mut bytes = Bytes::new(&body);
    let name = String::take(&mut bytes)
        .map_err(|torn| io::Error::new(io::ErrorKind::InvalidData, torn))?;
    let start = body.len() - bytes.rest().len();
    Ok(Heard {
        name,
        whole: body,
        start,
    })
}

impl Heard {
    /// The message, if it is of this sort.
    #[must_use]
    pub fn read<M: Message>(&self) -> Option<Result<M, Torn>> {
        (self.name == M::NAME).then(|| {
            let mut bytes = Bytes::new(self.whole.get(self.start..).unwrap_or_default());
            let message = M::take(&mut bytes)?;
            bytes.end().map(|()| message)
        })
    }
}

#[cfg(test)]
mod tests;
