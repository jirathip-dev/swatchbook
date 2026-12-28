use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs, io};

/// Something that a feature adds to a list of its crate, by a `pub(crate) const` with this name.
pub struct List {
    pub name: &'static str,
    pub into: &'static str,
    pub of: &'static str,
}

/// Names every folder of `src/features` as a module, gives out what is `pub` in it, and fills the lists.
pub fn collect(lists: &[List]) -> io::Result<()> {
    let root = env::var_os("CARGO_MANIFEST_DIR").ok_or(io::ErrorKind::NotFound)?;
    let out = env::var_os("OUT_DIR").ok_or(io::ErrorKind::NotFound)?;
    let folder = Path::new(&root).join("src/features");
    io::Write::write_all(
        &mut io::stdout(),
        format!("cargo::rerun-if-changed={}\n", folder.display()).as_bytes(),
    )?;
    let mut found = Vec::new();
    for entry in fs::read_dir(&folder)? {
        let file = entry?.path().join("mod.rs");
        let name = file
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str());
        if let (Some(name), Ok(text)) = (name, fs::read_to_string(&file)) {
            found.push((name.to_owned(), file.display().to_string(), text));
        }
    }
    found.sort();
    let mut all = String::new();
    for (name, file, text) in &found {
        let given = text.lines().any(|line| line.starts_with("pub "));
        let given = if given {
            format!("pub use {name}::*;\n")
        } else {
            String::new()
        };
        write!(all, "#[path = {file:?}]\npub(crate) mod {name};\n{given}")
            .map_err(io::Error::other)?;
    }
    for List { name, into, of } in lists {
        let mark = format!("pub(crate) const {name}:");
        let own = found.iter().filter(|(_, _, text)| text.contains(&mark));
        let own: Vec<_> = own
            .map(|(feature, ..)| format!("{feature}::{name}"))
            .collect();
        let own = own.join(", ");
        writeln!(all, "pub(crate) const {into}: &[{of}] = &[{own}];").map_err(io::Error::other)?;
    }
    fs::write(Path::new(&out).join("features.rs"), all)
}
