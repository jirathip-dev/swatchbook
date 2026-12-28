use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::{env, fs, process};

/// The folder where games leave a note that they run, and where the app keeps the last edition of each.
#[derive(Clone, Debug)]
pub struct Home(PathBuf);

/// A game that says it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub process: u32,
    pub(crate) port: u16,
    pub(crate) word: Word,
    file: PathBuf,
}

/// The secret in a game's note. Whoever can read the note may join.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Word(pub(crate) [u8; 32]);

const FIRST: &str = "swatchbook note 1";
const LONGEST: u64 = 4096;

impl std::fmt::Debug for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Word(..)")
    }
}

#[cfg(unix)]
fn own_folder(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
fn own_folder(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

fn own_file() -> fs::OpenOptions {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

#[cfg(unix)]
fn random() -> io::Result<[u8; 32]> {
    let mut word = [0; 32];
    fs::File::open("/dev/urandom")?.read_exact(&mut word)?;
    Ok(word)
}

#[cfg(not(unix))]
fn random() -> io::Result<[u8; 32]> {
    use std::hash::{BuildHasher as _, Hasher as _, RandomState};
    let mut word = [0; 32];
    for part in word.chunks_exact_mut(8) {
        part.copy_from_slice(&RandomState::new().build_hasher().finish().to_le_bytes());
    }
    Ok(word)
}

fn plain(name: &str) -> String {
    let fits = |letter: char| letter.is_alphanumeric() || letter == '-';
    let name = name.chars().take(60);
    name.map(|letter| if fits(letter) { letter } else { '-' })
        .collect()
}

pub(crate) fn replace(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut name = file.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}.new", process::id()));
    let new = file.with_file_name(name);
    fs::write(&new, bytes)?;
    fs::rename(&new, file)
}

impl Home {
    /// The one of the person who is logged in: `.swatchbook` in their home folder.
    pub fn user() -> io::Result<Self> {
        let home = env::home_dir().ok_or(io::ErrorKind::NotFound)?;
        Ok(Self(home.join(".swatchbook")))
    }

    #[must_use]
    pub fn at(folder: impl Into<PathBuf>) -> Self {
        Self(folder.into())
    }

    fn folder(&self, name: &str) -> io::Result<PathBuf> {
        own_folder(&self.0)?;
        let folder = self.0.join(name);
        own_folder(&folder)?;
        Ok(folder)
    }

    pub(crate) fn leave(&self, name: &str, port: u16) -> io::Result<Found> {
        let word = random()?;
        let name: String = name.chars().filter(|letter| !letter.is_control()).collect();
        let process = process::id();
        let file = self
            .folder("games")?
            .join(format!("{}-{process}-{port}", plain(&name)));
        let digits = word.iter().flat_map(|byte| [byte >> 4, byte & 15]);
        let hex: String = digits
            .filter_map(|digit| char::from_digit(digit.into(), 16))
            .collect();
        let note = format!("{FIRST}\n{name}\n{process}\n{port}\n{hex}\n");
        own_file().open(&file)?.write_all(note.as_bytes())?;
        Ok(Found {
            name,
            process,
            port,
            word: Word(word),
            file,
        })
    }

    /// Every game that left a note, in order of name. Whether it still runs shows when somebody joins it.
    pub fn games(&self) -> io::Result<Vec<Found>> {
        let mut games = Vec::new();
        for note in fs::read_dir(self.folder("games")?)? {
            games.extend(read(&note?.path()));
        }
        games.sort_by(|a, b| (&a.name, a.process, a.port).cmp(&(&b.name, b.process, b.port)));
        Ok(games)
    }

    /// Keeps an edition for when no game runs. There is one for each name.
    pub fn save(&self, name: &str, edition: &[u8]) -> io::Result<()> {
        let folder = self.folder("last")?;
        replace(&folder.join(format!("{}.swatchbook", plain(name))), edition)
    }

    /// The editions that were kept, the newest first.
    pub fn saved(&self) -> io::Result<Vec<Vec<u8>>> {
        let mut files = Vec::new();
        for file in fs::read_dir(self.folder("last")?)? {
            let file = file?;
            if file
                .path()
                .extension()
                .is_some_and(|end| end == "swatchbook")
            {
                files.push((file.metadata()?.modified()?, file.path()));
            }
        }
        files.sort();
        files.iter().rev().map(|(_, file)| fs::read(file)).collect()
    }
}

fn read(file: &Path) -> Option<Found> {
    let mut note = String::new();
    let open = fs::File::open(file).ok()?;
    open.take(LONGEST).read_to_string(&mut note).ok()?;
    let mut lines = note.lines();
    if lines.next()? != FIRST {
        return None;
    }
    let (name, process, port) = (lines.next()?, lines.next()?, lines.next()?);
    let hex = lines.next().filter(|hex| hex.len() == 64)?;
    let mut word = [0; 32];
    for (byte, two) in word.iter_mut().zip(hex.as_bytes().as_chunks::<2>().0) {
        *byte = u8::from_str_radix(std::str::from_utf8(two).ok()?, 16).ok()?;
    }
    Some(Found {
        name: name.to_owned(),
        process: process.parse().ok()?,
        port: port.parse().ok()?,
        word: Word(word),
        file: file.to_owned(),
    })
}

impl Found {
    pub(crate) fn forget(&self) {
        drop(fs::remove_file(&self.file));
    }
}

#[cfg(test)]
mod tests;
