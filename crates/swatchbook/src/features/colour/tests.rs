use crate::{Colour, Value as _};

#[test]
fn a_colour_says_itself_the_way_it_was_given() {
    let amber = Colour::hex(0x00ff_880a);
    assert_eq!(amber, Colour([0xff, 0x88, 0x0a]));
    assert_eq!(amber.words(), "#ff880a");
}
