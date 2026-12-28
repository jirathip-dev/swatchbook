use super::{BadReference, Reference};

#[test]
fn a_reference_reads_back_as_it_was_written() -> Result<(), BadReference> {
    for name in ["oil-lamp-2", "oil_lamp", "harbour/oil-lamp"] {
        let lamp = Reference::new("item", name)?;
        assert_eq!((lamp.kind(), lamp.name()), ("item", name));
        assert_eq!(lamp.to_string().parse::<Reference>()?, lamp);
    }
    Ok(())
}

#[test]
fn a_text_that_names_no_entry_says_why() {
    for (text, why) in [
        ("oil-lamp", BadReference::Shape),
        ("item/oil//lamp", BadReference::Letters),
        ("/oil-lamp", BadReference::Letters),
        ("item/", BadReference::Letters),
        ("item/Oil lamp", BadReference::Letters),
    ] {
        assert_eq!(text.parse::<Reference>(), Err(why), "{text}");
    }
}

#[test]
fn any_two_texts_give_a_reference_that_reads_back() -> Result<(), BadReference> {
    for (kind, name, near) in [
        ("item", "oil_lamp", "item/oil_lamp"),
        ("Item", "Oil Lamp", "item/oil-lamp"),
        ("a/b", "/harbour//gate/", "a-b/harbour/gate"),
        ("", "", "unnamed/unnamed"),
        ("item", "/", "item/unnamed"),
        ("item", "thé", "item/th-"),
    ] {
        let made = Reference::near(kind, name);
        assert_eq!(made.to_string(), near);
        assert_eq!(near.parse::<Reference>()?, made);
    }
    Ok(())
}
