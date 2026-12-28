use swatchbook::Reference;
use swatchbook_story::Dial;

use super::{is_switch, step, told, typed, values};

fn dial(value: i64, least: i64, most: i64) -> Dial {
    Dial {
        of: Reference::near("fact", "trust"),
        value,
        least,
        most,
    }
}

#[test]
fn a_typed_number_counts_only_within_what_the_game_allows() {
    let trust = dial(0, -50, 50);
    for (text, value) in [("40", 40), (" -15 ", -15), ("\u{2212}15", -15), ("+7", 7)] {
        assert_eq!(typed(&trust, text), Ok(value), "{text}");
    }
    for text in ["", "-", "51", "-51", "4o", "1.5", "99999999999999999999"] {
        let said = typed(&trust, text);
        assert_eq!(said, Err("Type a number from -50 to 50.".to_owned()));
    }
}

#[test]
fn a_small_step_stays_within_reach_and_says_when_there_is_none() {
    assert_eq!(step(&dial(0, -5, 5), -1), Some(-1));
    assert_eq!(step(&dial(-5, -5, 5), -1), None);
    assert_eq!(step(&dial(5, 0, 5), 1), None);
    assert_eq!(step(&dial(9, 0, 5), 1), Some(5), "a value out of reach");
}

#[test]
fn a_short_reach_is_picked_from_and_a_long_one_is_typed() {
    assert_eq!(values(&dial(0, -1, 2)), [-1, 0, 1, 2]);
    assert_eq!(values(&dial(0, 0, 40)).len(), 0);
    assert!(is_switch(&dial(0, 0, 1)) && !is_switch(&dial(0, -1, 1)));
    assert_eq!(told(&dial(3, 0, 40)), "3 of 40");
    assert_eq!(told(&dial(-3, -10, 10)), "-3");
}

#[test]
fn limits_that_make_no_sense_never_stop_the_app() {
    for odd in [
        dial(3, 9, -9),
        dial(0, i64::MIN, i64::MAX),
        dial(i64::MIN, 0, 1),
    ] {
        let moved = [step(&odd, 1), step(&odd, -1)];
        assert!(moved.iter().flatten().all(|to| *to != odd.value));
        assert!(values(&odd).len() <= 11 && !told(&odd).is_empty());
    }
    assert!(typed(&dial(3, 9, -9), "0").is_err());
}
