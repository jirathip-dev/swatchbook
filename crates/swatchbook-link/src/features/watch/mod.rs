use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};
use std::{fs, thread};

type Files = BTreeMap<PathBuf, (Option<SystemTime>, u64)>;

/// Watches the content files of a game on a thread of its own, so that the game can read them again.
#[derive(Debug)]
pub struct Watch(Arc<AtomicBool>);

const PAUSE: Duration = Duration::from_millis(300);

#[derive(Debug, Default)]
struct Settling {
    last: Files,
    moving: bool,
}

fn look(path: &Path, files: &mut Files) {
    let Ok(about) = fs::metadata(path) else {
        return;
    };
    if about.is_dir() {
        let inside = fs::read_dir(path).into_iter().flatten().flatten();
        inside.for_each(|one| look(&one.path(), files));
    } else {
        files.insert(path.to_owned(), (about.modified().ok(), about.len()));
    }
}

fn now(places: &[PathBuf]) -> Files {
    let mut files = Files::new();
    for place in places {
        look(place, &mut files);
    }
    files
}

impl Settling {
    fn settled(&mut self, now: Files) -> bool {
        if now != self.last {
            self.last = now;
            self.moving = true;
            return false;
        }
        std::mem::take(&mut self.moving)
    }
}

impl Watch {
    /// Watches these files, and all files in these folders.
    pub fn new(places: impl IntoIterator<Item = impl Into<PathBuf>>) -> Self {
        let places: Vec<_> = places.into_iter().map(Into::into).collect();
        let changed = Arc::new(AtomicBool::new(false));
        let theirs = Arc::downgrade(&changed);
        let mut settling = Settling {
            last: now(&places),
            moving: false,
        };
        thread::spawn(move || {
            while let Some(changed) = theirs.upgrade() {
                if settling.settled(now(&places)) {
                    changed.store(true, Ordering::Release);
                }
                drop(changed);
                thread::sleep(PAUSE);
            }
        });
        Self(changed)
    }

    /// Whether a file has changed, come or gone since this last said so. It waits until nobody writes any more.
    #[must_use]
    pub fn changed(&self) -> bool {
        self.0.swap(false, Ordering::AcqRel)
    }
}

#[cfg(test)]
mod tests;
