use swatchbook::{Book, Colour, Entry, Kind, Link, Marks, Print, Reference, TEXT};

use crate::{Edition, Torn, Walked};

fn edition() -> Edition {
    let mut book = Book::default();
    let light = Entry::new("light").field("Then", Link::way_to("fact", "lit"));
    let keeper = Entry::new("keeper").group("The harbour").parts([light]);
    let captain = Entry::new("captain").field("When", Link::needs("fact", "lit"));
    book.add(
        Kind::new("talk", "Talks").expects([TEXT]),
        [keeper, captain],
    );
    let fact = Entry::new("lit").field("Glow", Colour([9, 8, 7]));
    book.add(Kind::new("fact", "Facts"), [fact]);
    let mut marks = Marks::default();
    marks.mark(Reference::near("talk", "captain"), Print::new(["fine"]));
    Edition {
        name: "A quiet night".to_owned(),
        marks,
        book,
        talks: vec!["talk".to_owned()],
        more: Vec::new(),
        walked: Some(Walked {
            path: vec![Reference::near("talk", "keeper")],
            ..Walked::default()
        }),
    }
}

#[test]
fn a_saved_file_gives_the_same_map_gaps_and_walk() -> Result<(), Torn> {
    let first = edition();
    let again = Edition::read(&first.file())?;
    assert_eq!(first.map().roads.len(), 1);
    assert_eq!(again.map(), first.map());
    assert_eq!(again.book.gaps(), first.book.gaps());
    assert_eq!(again.walked, first.walked);
    assert_eq!((&again.name, &again.marks), (&first.name, &first.marks));
    assert_eq!(again.file(), first.file());
    Ok(())
}

#[test]
fn a_file_that_is_cut_anywhere_is_torn() {
    let file = edition().file();
    for end in 0..file.len() {
        let cut = file.get(..end).unwrap_or_default();
        assert_eq!(Edition::read(cut).map(|_| ()), Err(Torn), "{end}");
    }
}

#[test]
fn a_file_with_any_byte_changed_is_read_or_torn_but_never_worse() {
    let file = edition().file();
    for place in 0..file.len() {
        for change in [1, 0x80, 0xff] {
            let mut file = file.clone();
            if let Some(byte) = file.get_mut(place) {
                *byte ^= change;
            }
            if let Ok(edition) = Edition::read(&file) {
                assert!(edition.map().stops.len() <= file.len());
            }
        }
    }
}

#[test]
fn a_file_of_another_version_is_torn_and_no_crash() {
    let file = Edition::default().file();
    assert!(Edition::read(&file).is_ok());
    for version in *b"013" {
        let other = file.iter().enumerate();
        let other = other.map(|(n, byte)| if n == 11 { version } else { *byte });
        assert!(Edition::read(&other.collect::<Vec<_>>()).is_err());
    }
}
