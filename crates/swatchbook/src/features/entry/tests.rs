use crate::{Colour, Entry, Link, Links};

#[test]
fn a_field_without_a_value_is_left_out() {
    let lamp = Entry::new("oil-lamp")
        .field("Weight", 0)
        .field("Slot", "")
        .field("Glass", Colour([0, 0, 0]))
        .field("Parts", Links::default());
    let labels: Vec<_> = lamp.fields.iter().map(|field| &field.label).collect();
    assert_eq!(labels, ["Weight", "Glass"]);
}

#[test]
fn an_entry_gives_every_link_with_its_field() {
    let lamp = Entry::new("oil-lamp")
        .field("Maker", Link::to("person", "tinker"))
        .field("Weight", 2)
        .field(
            "Parts",
            ["wick", "tin"]
                .map(|name| Link::to("item", name))
                .into_iter()
                .collect::<Links>(),
        );
    let links: Vec<_> = lamp
        .links()
        .map(|(field, link)| (field.label.as_str(), link.to.to_string()))
        .collect();
    let wanted = [
        ("Maker", "person/tinker"),
        ("Parts", "item/wick"),
        ("Parts", "item/tin"),
    ];
    assert_eq!(links, wanted.map(|(label, to)| (label, to.to_owned())));
}
