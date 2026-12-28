use crate::{Book, Entry, Kind, Link, Links, Reference, Value as _, Way};

#[test]
fn links_say_what_they_name_and_what_is_noted() {
    let parts = [("wick", 1), ("tin", 3)];
    let links: Links = parts
        .iter()
        .map(|(name, count)| Link::to("item", name).note(count))
        .collect();
    assert_eq!(links.words(), "item/wick 1, item/tin 3");
    assert_eq!(Link::to("item", "tin").words(), "item/tin");
    let none = Link::to("item", "").note(3);
    assert_eq!((none.words().as_str(), none.links()), ("", [].as_slice()));
    assert_eq!(Links::from_iter([none]), Links::default());
}

#[test]
fn an_entry_knows_who_names_it() {
    let mut book = Book::default();
    let chest = Entry::new("sea-chest").field("Holds", Link::way_to("item", "oil-lamp").note(2));
    book.add(Kind::new("chest", "Chests"), [chest]);
    let shop = Entry::new("chandler").field("Sells", Link::to("item", "oil-lamp"));
    book.add(Kind::new("shop", "Shops"), [shop]);
    let lamp = Reference::near("item", "oil-lamp");
    let users = book.users(&lamp).iter();
    let users: Vec<_> = users
        .map(|user| (user.by.to_string(), user.field.as_str(), user.link.way))
        .collect();
    assert_eq!(
        users,
        [
            ("chest/sea-chest".to_owned(), "Holds", Way::To),
            ("shop/chandler".to_owned(), "Sells", Way::None),
        ]
    );
    assert_eq!(book.users(&Reference::near("item", "tin")), []);
}
