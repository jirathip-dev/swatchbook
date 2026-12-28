use std::fmt;
use std::io::{self, Read, Write};

use crate::features::home::Word;

/// Both sides have to speak the same one. It goes up with every change of a message.
pub const VERSION: u32 = 2;

const NAME: &[u8; 11] = b"swatchbook\n";
const WELCOME: u8 = 0;
const VERSIONS: u8 = 1;
const STRANGER: u8 = 2;
const TAKEN: u8 = 3;

/// Why a game could not be joined. `Gone` left a note but no longer runs, and `Version` gives the game's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    Gone,
    Version(u32),
    Taken,
    Odd(String),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gone => f.write_str("The game no longer runs."),
            Self::Version(game) if *game > VERSION => write!(
                f,
                "The game speaks version {game} and this app version {VERSION}. Update the app."
            ),
            Self::Version(game) => write!(
                f,
                "The game speaks version {game} and this app version {VERSION}. Update Swatchbook in the game."
            ),
            Self::Taken => f.write_str("Another Swatchbook window has joined this game."),
            Self::Odd(why) => write!(f, "The game did not answer: {why}."),
        }
    }
}

impl std::error::Error for Refused {}

fn start(from: &mut impl Read) -> io::Result<u32> {
    let mut name = [0; NAME.len()];
    from.read_exact(&mut name)?;
    if name != *NAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a Swatchbook",
        ));
    }
    let mut version = [0; 4];
    from.read_exact(&mut version)?;
    Ok(u32::from_le_bytes(version))
}

fn same(one: &[u8; 32], other: &[u8; 32]) -> bool {
    one.iter().zip(other).fold(0, |all, (a, b)| all | (a ^ b)) == 0
}

pub(crate) fn knock(line: &mut (impl Read + Write), word: &Word) -> Result<(), Refused> {
    knock_as(line, word, VERSION)
}

fn knock_as(line: &mut (impl Read + Write), word: &Word, version: u32) -> Result<(), Refused> {
    let odd = |fault: io::Error| Refused::Odd(fault.to_string());
    let mut hello = NAME.to_vec();
    hello.extend(version.to_le_bytes());
    hello.extend(word.0);
    line.write_all(&hello).map_err(odd)?;
    let game = start(line).map_err(odd)?;
    let mut answer = [STRANGER];
    line.read_exact(&mut answer).map_err(odd)?;
    match answer {
        [WELCOME] => Ok(()),
        [VERSIONS] => Err(Refused::Version(game)),
        [TAKEN] => Err(Refused::Taken),
        _ => Err(Refused::Odd(
            "it does not know the word in its note".to_owned(),
        )),
    }
}

pub(crate) fn answer(line: &mut (impl Read + Write), word: &Word, taken: bool) -> io::Result<bool> {
    let version = start(line)?;
    let mut said = [0; 32];
    line.read_exact(&mut said)?;
    let answer = match (same(&said, &word.0), version == VERSION, taken) {
        (false, ..) => STRANGER,
        (_, false, _) => VERSIONS,
        (.., true) => TAKEN,
        _ => WELCOME,
    };
    let mut hello = NAME.to_vec();
    hello.extend(VERSION.to_le_bytes());
    hello.push(answer);
    line.write_all(&hello)?;
    Ok(answer == WELCOME)
}

#[cfg(test)]
mod tests;
