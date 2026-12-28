use std::path::PathBuf;
use std::{fs, io};

use swatchbook::Marks;
use swatchbook_wire::{Mark, Said};

use crate::features::home::replace;

/// The game's small file of marks. It is read again before each change, since git may have changed it.
#[derive(Debug, Default)]
pub struct Keeper(Option<PathBuf>);

impl Keeper {
    pub fn new(file: PathBuf) -> Self {
        Self(Some(file))
    }

    fn load(&self) -> Result<Marks, Said> {
        let Some(file) = &self.0 else {
            return Ok(Marks::default());
        };
        let text = match fs::read_to_string(file) {
            Err(fault) if fault.kind() == io::ErrorKind::NotFound => return Ok(Marks::default()),
            text => text.map_err(|fault| Said(format!("{}: {fault}", file.display())))?,
        };
        text.parse().map_err(|bad| {
            let file = file.display();
            Said(format!("The marks can't be read. {file}: {bad}"))
        })
    }

    pub fn read(&self) -> Marks {
        self.load().unwrap_or_default()
    }

    pub fn keep(&self, mark: Mark) -> Result<Marks, Said> {
        let Some(file) = &self.0 else {
            return Err(Said("This game does not keep marks.".to_owned()));
        };
        let mut marks = self.load()?;
        match mark.print {
            Some(print) => marks.mark(mark.at, print),
            None => marks.unmark(&mark.at),
        }
        let text = marks.to_string();
        replace(file, text.as_bytes()).map_err(|fault| {
            Said(format!(
                "The mark was not kept. {}: {fault}",
                file.display()
            ))
        })?;
        Ok(marks)
    }
}
