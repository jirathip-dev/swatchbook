use swatchbook::Reference;

use crate::{Bytes, Torn, Wire};

fn back<T: Wire>(value: &T) -> Result<T, Torn> {
    let mut bytes = Vec::new();
    value.put(&mut bytes);
    let mut bytes = Bytes::new(&bytes);
    let value = T::take(&mut bytes)?;
    bytes.end().map(|()| value)
}

#[test]
fn plain_values_read_back() {
    let words = vec![Some("the café".to_owned()), None, Some(String::new())];
    assert_eq!(back(&words), Ok(words));
    let numbers = vec![i64::MIN, -1, 0, i64::MAX];
    assert_eq!(back(&numbers), Ok(numbers));
    let lamp = Reference::near("item", "oil-lamp/wick");
    assert_eq!(back(&lamp), Ok(lamp));
}

#[test]
fn a_length_beyond_the_end_takes_no_memory_and_is_torn() {
    let mut bytes = Vec::new();
    u64::MAX.put(&mut bytes);
    assert_eq!(String::take(&mut Bytes::new(&bytes)), Err(Torn));
    assert_eq!(Vec::<u64>::take(&mut Bytes::new(&bytes)), Err(Torn));
}

#[test]
fn a_text_that_is_no_reference_is_torn() {
    let mut bytes = Vec::new();
    "Oil Lamp".to_owned().put(&mut bytes);
    assert_eq!(Reference::take(&mut Bytes::new(&bytes)), Err(Torn));
}
