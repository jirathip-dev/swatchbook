use crate::features::walk::tests::{Door, book};
use crate::{NEVER, survey};

#[test]
fn a_survey_finds_what_needs_several_steps_and_what_never_happens() {
    let mut book = book();
    let found = survey(&book, &Door::default(), ["talk"], 100);
    assert!(found.whole);
    assert!(found.seen.iter().any(|at| at.name() == "door/wait/enter"));
    found.report(&mut book, ["talk"]);
    let gaps = book.gaps();
    let never: Vec<_> = gaps
        .iter()
        .map(|(at, gap)| (at.name(), gap.title.as_str()))
        .collect();
    assert_eq!(never, [("window", NEVER)]);
}

#[test]
fn a_survey_that_came_to_its_limit_accuses_nobody() {
    let mut book = book();
    let found = survey(&book, &Door::default(), ["talk"], 2);
    assert!(!found.whole);
    found.report(&mut book, ["talk"]);
    assert_eq!(book.gaps().iter().count(), 0);
}
