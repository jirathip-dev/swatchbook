use std::{env, fs, io, process};

use super::Home;

fn home(name: &str) -> Home {
    let folder = env::temp_dir().join(format!("swatchbook-{name}-{}", process::id()));
    drop(fs::remove_dir_all(&folder));
    Home::at(folder)
}

#[test]
fn a_note_is_found_until_it_is_taken_away() -> io::Result<()> {
    let home = home("note");
    assert_eq!(home.games()?, []);
    let left = home.leave("A ship / in the\nfog", 4711)?;
    let second = home.leave("Another", 4712)?;
    assert_eq!(home.games()?, [left.clone(), second.clone()]);
    assert_eq!(left.name, "A ship / in thefog");
    assert_ne!(left.word, second.word);
    assert!(!format!("{left:?}").contains("word: Word(["));
    left.forget();
    assert_eq!(home.games()?, [second]);
    fs::remove_dir_all(home.0)
}

#[cfg(unix)]
#[test]
fn nobody_else_can_read_a_note() -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    let home = home("mode");
    fs::create_dir_all(home.0.join("games"))?;
    fs::set_permissions(home.0.join("games"), fs::Permissions::from_mode(0o777))?;
    let left = home.leave("A game", 1)?;
    for (path, mode) in [
        (home.0.clone(), 0o700),
        (home.0.join("games"), 0o700),
        (left.file, 0o600),
    ] {
        assert_eq!(
            fs::metadata(&path)?.permissions().mode() & 0o777,
            mode,
            "{path:?}"
        );
    }
    fs::remove_dir_all(home.0)
}

#[test]
fn a_note_that_makes_no_sense_is_passed_over() -> io::Result<()> {
    let home = home("nonsense");
    let left = home.leave("A game", 1)?;
    let good = fs::read_to_string(&left.file)?;
    let folder = home.0.join("games");
    fs::write(folder.join("empty"), "")?;
    fs::write(folder.join("other"), good.replace("note 1", "note 9"))?;
    fs::write(
        folder.join("word"),
        good.trim_end()
            .trim_end_matches(|letter: char| letter.is_ascii_hexdigit()),
    )?;
    fs::write(folder.join("bytes"), [0xff; 9000])?;
    assert_eq!(home.games()?, [left]);
    fs::remove_dir_all(home.0)
}

#[test]
fn each_game_keeps_its_last_edition() -> io::Result<()> {
    let home = home("saved");
    home.save("One: a game", b"first")?;
    home.save("One: a game", b"second")?;
    assert_eq!(home.saved()?, [b"second"]);
    home.save("Two", b"third")?;
    assert_eq!(home.saved()?.len(), 2);
    fs::remove_dir_all(home.0)
}
