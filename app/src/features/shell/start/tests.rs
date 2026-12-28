use super::asked;
use crate::features::theme::Wanted;

fn told(words: &str) -> super::Asked {
    asked(words.split(' ').map(str::to_owned))
}

#[test]
fn an_agent_can_open_the_app_at_one_thing() {
    let asked = told("item/oil-lamp --light --size 2560x1600");
    assert_eq!(asked.go.as_deref(), Some("item/oil-lamp"));
    assert_eq!(
        (asked.theme, asked.size),
        (Wanted::Light, Some([2560.0, 1600.0]))
    );
}

#[test]
fn a_size_that_makes_no_sense_is_left_out() {
    assert_eq!(told("--size big").size, None);
    assert_eq!(told("--size 12xhigh").size, None);
    assert_eq!(told("--size").size, None);
}

#[test]
fn an_option_that_it_does_not_know_is_no_entry() {
    assert_eq!(told("-psn_0_12345 --what").go, None);
}
