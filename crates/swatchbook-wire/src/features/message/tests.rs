use std::io::ErrorKind;

use swatchbook::Reference;

use crate::{Ask, Torn, Walked, hear, tell};

#[test]
fn messages_come_out_in_the_order_they_went_in() {
    let asks = [
        Ask::Tell,
        Ask::Choose(Reference::near("talk", "keeper/hail")),
        Ask::Set(Reference::near("fact", "lit"), -3),
        Ask::Leave,
        Ask::Back,
        Ask::StartOver,
    ];
    let mut line = Vec::new();
    for ask in &asks {
        assert!(tell(&mut line, ask).is_ok());
    }
    let mut line = line.as_slice();
    for ask in asks {
        let heard = hear(&mut line).ok();
        assert_eq!(heard.and_then(|heard| heard.read::<Ask>()), Some(Ok(ask)));
    }
    assert_eq!(
        hear(&mut line).map_err(|fault| fault.kind()),
        Err(ErrorKind::UnexpectedEof)
    );
}

#[test]
fn a_message_of_another_sort_can_be_passed_over() {
    let mut line = Vec::new();
    assert!(tell(&mut line, &Walked::default()).is_ok());
    let heard = hear(&mut line.as_slice()).ok();
    assert_eq!(heard.and_then(|heard| heard.read::<Ask>()), None);
}

#[test]
fn a_message_that_is_cut_short_or_too_long_is_refused() {
    let mut line = Vec::new();
    assert!(tell(&mut line, &Ask::Tell).is_ok());
    line.pop();
    let kind = |line: &[u8]| hear(&mut &*line).map_err(|fault| fault.kind());
    assert_eq!(kind(&line), Err(ErrorKind::UnexpectedEof));
    assert_eq!(kind(&u64::MAX.to_le_bytes()), Err(ErrorKind::InvalidData));
}

#[test]
fn more_bytes_than_the_message_has_are_torn() {
    let mut line = Vec::new();
    assert!(tell(&mut line, &Ask::Tell).is_ok());
    line.push(9);
    if let Some(first) = line.first_mut() {
        *first += 1;
    }
    let heard = hear(&mut line.as_slice()).ok();
    assert_eq!(heard.and_then(|heard| heard.read::<Ask>()), Some(Err(Torn)));
}
