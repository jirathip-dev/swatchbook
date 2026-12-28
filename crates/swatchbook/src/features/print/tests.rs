use crate::{BadPrint, Book, Entry, Kind, Link, PICTURE, Print, Reference};

fn print(lamp: Entry, others: &[&str]) -> Option<Print> {
    let mut book = Book::default();
    let others = others.iter().map(|name| Entry::new(*name).drawn(true));
    let kind = Kind::new("item", "Items").expects([PICTURE]);
    book.add(kind, [lamp].into_iter().chain(others));
    book.print(&Reference::near("item", "oil-lamp"), &book.gaps())
}

fn lamp() -> Entry {
    Entry::new("oil-lamp")
        .text("It smells of the sea.")
        .drawn(true)
        .field("Needs", Link::to("item", "wick"))
}

#[test]
fn a_print_never_changes_between_versions() {
    assert_eq!(Print::new(["a"; 0]).to_string(), "cbf29ce484222325");
    assert_eq!(Print::new(["item", "lamp"]).to_string(), "da0b32dfdbe33388");
    assert_ne!(Print::new(["ab", "c"]), Print::new(["a", "bc"]));
}

#[test]
fn a_print_reads_back_and_refuses_anything_else() -> Result<(), BadPrint> {
    let small: Print = "00000000000000fe".parse()?;
    assert_eq!(small.to_string(), "00000000000000fe");
    for text in [
        "",
        "fe",
        "+0000000000000fe",
        "00000000000000feb",
        "zz000000000000fe",
    ] {
        assert_eq!(text.parse::<Print>(), Err(BadPrint), "{text}");
    }
    Ok(())
}

#[test]
fn whatever_the_book_shows_of_an_entry_changes_its_print() {
    let first = print(lamp(), &["wick"]);
    assert!(first.is_some());
    assert_eq!(print(lamp().file("items/lamp.txt"), &["wick"]), first);
    assert_eq!(print(lamp(), &["wick", "tin"]), first);
    for changed in [
        lamp().title("Lamp"),
        lamp().text("It smells of fish."),
        lamp().drawn(false),
        lamp().made_of(b"a new model"),
        lamp().field("Weight", 2),
        lamp().gap("Too bright", ""),
        lamp().parts([Entry::new("wick")]),
    ] {
        let name = format!("{changed:?}");
        assert_ne!(print(changed, &["wick"]), first, "{name}");
    }
}

#[test]
fn a_change_or_a_gap_in_a_part_changes_the_print_of_the_whole() {
    let with = |part: Entry| print(lamp().parts([part]), &["wick"]);
    let first = with(Entry::new("base").text("Tin."));
    assert_ne!(with(Entry::new("base").text("Brass.")), first);
    let lost = Entry::new("base").text("Tin.").gap("Bent", "");
    assert_ne!(with(lost), first);
}

#[test]
fn a_new_gap_changes_the_print_of_an_entry_that_stayed_the_same() {
    assert_ne!(print(lamp(), &[]), print(lamp(), &["wick"]));
}
