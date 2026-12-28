use super::{BadReference, Reference};

#[test]
fn a_reference_reads_back_as_it_was_written() -> Result<(), BadReference> {
    let lamp = Reference::new("item", "oil-lamp-2")?;
    assert_eq!(lamp.to_string().parse::<Reference>()?, lamp);
    Ok(())
}

#[test]
fn a_text_that_names_no_entry_says_why() {
    for (text, why) in [
        ("oil-lamp", BadReference::Shape),
        ("item/oil/lamp", BadReference::Shape),
        ("/oil-lamp", BadReference::Letters),
        ("item/", BadReference::Letters),
        ("item/Oil lamp", BadReference::Letters),
    ] {
        assert_eq!(text.parse::<Reference>(), Err(why), "{text}");
    }
}
