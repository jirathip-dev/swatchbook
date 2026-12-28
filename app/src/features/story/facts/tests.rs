use swatchbook::{Book, Entry, Kind};
use swatchbook_wire::Edition;

use super::called;
use crate::features::desk::Desk;
use crate::features::desk::tests::at;

#[test]
fn a_number_of_a_person_says_whose_it_is() {
    let mut book = Book::default();
    let debt = Entry::new("debt").title("What Osk owes");
    let osk = Entry::new("osk").title("Osk").parts([debt]);
    let maud = Entry::new("maud").title("Maud");
    book.add(Kind::new("person", "People"), [maud, osk]);
    let mut desk = Desk::default();
    desk.take(Edition {
        book,
        ..Edition::default()
    });
    let called = |name| called(&desk, &at("person", name));
    assert_eq!(called("maud/trust"), "Maud: trust");
    assert_eq!(called("osk/debt"), "What Osk owes");
    assert_eq!(called("osk"), "Osk");
}
