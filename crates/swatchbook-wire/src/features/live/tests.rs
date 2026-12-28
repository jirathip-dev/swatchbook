use swatchbook::Reference;

use crate::{Bytes, Frame, Torn, View, WIDEST, Wire};

fn view(size: [u32; 2], zoom: f32) -> View {
    View {
        at: Reference::near("item", "oil-lamp"),
        number: 7,
        size,
        turn: -0.5,
        tilt: 0.25,
        zoom,
    }
}

fn back<T: Wire>(value: &T) -> Result<T, Torn> {
    let mut bytes = Vec::new();
    value.put(&mut bytes);
    T::take(&mut Bytes::new(&bytes))
}

#[test]
fn a_view_and_its_picture_read_back() {
    let view = view([2, 3], 1.5);
    assert_eq!(back(&view), Ok(view.clone()));
    let frame = view.frame((0..24).collect());
    assert!(frame.is_some());
    assert_eq!(frame.as_ref().map(back), frame.map(Ok));
    assert_eq!(view.frame(vec![0; 23]), None);
}

#[test]
fn a_size_that_is_nothing_or_too_much_is_torn() {
    for size in [[0, 3], [3, 0], [WIDEST + 1, 1], [u32::MAX, u32::MAX]] {
        assert_eq!(back(&view(size, 1.0)), Err(Torn), "{size:?}");
    }
    assert_eq!(back(&view([2, 2], f32::NAN)), Err(Torn));
    let frame = Frame {
        at: Reference::near("item", "oil-lamp"),
        number: 0,
        size: [WIDEST, WIDEST],
        pixels: vec![1, 2, 3],
    };
    assert_eq!(back(&frame), Err(Torn));
}
