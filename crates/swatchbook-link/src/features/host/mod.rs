mod marks;
mod waiting;

use std::io;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use swatchbook::Marks;
use swatchbook_wire::{Ask, Edition, Frame, Mark, Message, View, Walked, hear, pack};

use crate::features::greet::answer;
use crate::features::home::{Found, Home};
use marks::Keeper;
use waiting::Waiting;

/// The game's side of the connection. It listens on this computer only, and never makes the game wait.
#[derive(Debug)]
pub struct Host {
    note: Found,
    asked: Arc<Waiting>,
    shared: Arc<Mutex<Shared>>,
    door: Option<JoinHandle<()>>,
}

/// What the app wants: a step in the story, for [`Host::walked`], or a picture, for [`Host::picture`].
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    Walk(Ask),
    View(View),
}

#[derive(Debug, Default)]
struct Shared {
    edition: Option<Arc<Vec<u8>>>,
    line: Option<Line>,
    keeper: Keeper,
    marks: Marks,
    closed: bool,
}

#[derive(Debug)]
struct Line {
    send: Sender<Arc<Vec<u8>>>,
    stream: TcpStream,
}

const PATIENCE: Duration = Duration::from_secs(2);

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn written<M: Message>(message: &M) -> Option<Arc<Vec<u8>>> {
    pack(message).ok().map(Arc::new)
}

impl Shared {
    fn send(&self, bytes: Option<Arc<Vec<u8>>>) {
        if let (Some(line), Some(bytes)) = (&self.line, bytes) {
            drop(line.send.send(bytes));
        }
    }
}

impl Host {
    /// Opens the game for the app of the person who is logged in, under a name for them to read.
    pub fn open(name: &str) -> io::Result<Self> {
        Self::open_in(&Home::user()?, name)
    }

    pub fn open_in(home: &Home, name: &str) -> io::Result<Self> {
        let door = TcpListener::bind(("127.0.0.1", 0))?;
        let note = home.leave(name, door.local_addr()?.port())?;
        let shared = Arc::new(Mutex::new(Shared::default()));
        let asked = Arc::new(Waiting::default());
        let (own, theirs, send) = (shared.clone(), note.clone(), asked.clone());
        let door = thread::spawn(move || welcome(&door, &theirs, &own, &send));
        Ok(Self {
            note,
            asked,
            shared,
            door: Some(door),
        })
    }

    /// Keeps the marks in this file of the game's repo. Give a full path: another depends on where the game was started.
    #[must_use]
    pub fn marks(self, file: impl Into<PathBuf>) -> Self {
        lock(&self.shared).keeper = Keeper::new(file.into());
        self
    }

    /// Shows this edition, now and to every app that joins later. Call it again when the content has changed.
    pub fn show(&self, edition: &mut Edition) {
        edition.name.clone_from(&self.note.name);
        let mut shared = lock(&self.shared);
        edition.marks = shared.keeper.read();
        shared.marks.clone_from(&edition.marks);
        shared.edition = written(edition);
        shared.send(shared.edition.clone());
    }

    /// The next thing that the app wants, if there is one. Ask until there is none, once a frame.
    #[must_use]
    pub fn asked(&self) -> Option<Asked> {
        self.asked.next()
    }

    /// Waits for the next thing that the app wants. For a game that has nothing else to do.
    #[must_use]
    pub fn wait(&self, longest: Duration) -> Option<Asked> {
        self.asked.wait(longest)
    }

    pub fn walked(&self, walked: &Walked) {
        lock(&self.shared).send(written(walked));
    }

    /// Answers a view with its pixels: red, green, blue and alpha, row by row from the top.
    pub fn picture(&self, view: &View, pixels: Vec<u8>) {
        let frame: Option<Frame> = view.frame(pixels);
        let bytes = frame.as_ref().and_then(written);
        lock(&self.shared).send(bytes);
    }

    /// Whether an app has joined.
    #[must_use]
    pub fn joined(&self) -> bool {
        lock(&self.shared).line.is_some()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.note.forget();
        let mut shared = lock(&self.shared);
        shared.closed = true;
        if let Some(line) = shared.line.take() {
            drop(line.stream.shutdown(Shutdown::Both));
        }
        drop(shared);
        if TcpStream::connect(("127.0.0.1", self.note.port)).is_ok()
            && let Some(door) = self.door.take()
        {
            drop(door.join());
        }
    }
}

fn welcome(door: &TcpListener, note: &Found, shared: &Arc<Mutex<Shared>>, asked: &Arc<Waiting>) {
    for line in door.incoming() {
        if lock(shared).closed {
            return;
        }
        if let Ok(line) = line {
            drop(join(line, note, shared, asked));
        }
    }
}

fn join(
    mut line: TcpStream,
    note: &Found,
    shared: &Arc<Mutex<Shared>>,
    asked: &Arc<Waiting>,
) -> io::Result<()> {
    line.set_read_timeout(Some(PATIENCE))?;
    line.set_write_timeout(Some(PATIENCE))?;
    let taken = lock(shared).line.is_some();
    if !answer(&mut line, &note.word, taken)? {
        return Ok(());
    }
    line.set_read_timeout(None)?;
    line.set_nodelay(true)?;
    let (send, bytes) = mpsc::channel::<Arc<Vec<u8>>>();
    let mut to = line.try_clone()?;
    thread::spawn(move || {
        while let Ok(bytes) = bytes.recv() {
            if io::Write::write_all(&mut to, &bytes).is_err() {
                drop(to.shutdown(Shutdown::Both));
                return;
            }
        }
    });
    let mut own = lock(shared);
    own.line = Some(Line {
        send,
        stream: line.try_clone()?,
    });
    own.send(own.edition.clone());
    let marks = own.keeper.read();
    if own.edition.is_some() && marks != own.marks {
        own.send(written(&marks));
    }
    drop(own);
    let (shared, asked) = (shared.clone(), asked.clone());
    thread::spawn(move || {
        while listen(&mut line, &shared, &asked).is_some() {}
        drop(line.shutdown(Shutdown::Both));
        lock(&shared).line = None;
    });
    Ok(())
}

fn listen(line: &mut TcpStream, shared: &Mutex<Shared>, asked: &Arc<Waiting>) -> Option<()> {
    let heard = hear(line).ok()?;
    if let Some(ask) = heard.read::<Ask>() {
        asked.put(Asked::Walk(ask.ok()?));
        Some(())
    } else if let Some(view) = heard.read::<View>() {
        asked.put(Asked::View(view.ok()?));
        Some(())
    } else if let Some(mark) = heard.read::<Mark>() {
        let shared = lock(shared);
        match shared.keeper.keep(mark.ok()?) {
            Ok(marks) => shared.send(written(&marks)),
            Err(said) => shared.send(written(&said)),
        }
        Some(())
    } else {
        Some(())
    }
}
