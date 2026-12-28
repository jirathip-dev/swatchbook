use std::{env, fs, io, process};

use super::{Files, Settling, now};

fn files(names: &[(&str, u64)]) -> Files {
    let file = |(name, size): &(&str, u64)| (name.into(), (None, *size));
    names.iter().map(file).collect()
}

#[test]
fn a_change_is_told_once_and_only_when_it_has_settled() {
    let mut settling = Settling {
        last: files(&[("lamp", 5)]),
        moving: false,
    };
    let half = || files(&[("lamp", 2)]);
    let done = || files(&[("lamp", 7), ("wick", 1)]);
    let told = [half(), done(), done(), done()].map(|now| settling.settled(now));
    assert_eq!(told, [false, false, true, false]);
    let gone = [files(&[]), files(&[])].map(|now| settling.settled(now));
    assert_eq!(gone, [false, true]);
}

#[test]
fn files_in_folders_inside_are_seen_and_a_missing_place_is_none() -> io::Result<()> {
    let folder = env::temp_dir().join(format!("swatchbook-watch-{}", process::id()));
    fs::create_dir_all(folder.join("items/old"))?;
    fs::write(folder.join("items/old/lamp.txt"), "Lamp")?;
    let places = [folder.clone(), folder.join("nowhere")];
    let before = now(&places);
    assert_eq!(before.len(), 1);
    fs::write(folder.join("items/old/lamp.txt"), "An oil lamp")?;
    assert_ne!(now(&places), before);
    fs::remove_dir_all(folder)
}
