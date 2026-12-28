use crate::{BadMark, Marks, Print, Reference, State};

fn lamp() -> Reference {
    Reference::near("item", "oil-lamp")
}

#[test]
fn a_mark_drops_when_the_thing_changes() {
    let [old, new] = ["old", "new"].map(|text| Print::new([text]));
    let mut marks = Marks::default();
    assert_eq!(marks.state(&lamp(), old), State::New);
    marks.mark(lamp(), old);
    assert_eq!(marks.state(&lamp(), old), State::Fine);
    assert_eq!(marks.state(&lamp(), new), State::Changed);
    marks.mark(lamp(), new);
    assert_eq!(marks.state(&lamp(), new), State::Fine);
    assert_eq!(marks.state(&lamp(), old), State::Changed);
    marks.unmark(&lamp());
    assert_eq!(marks.state(&lamp(), new), State::New);
}

#[test]
fn marks_read_back_one_a_line_in_order_of_name() -> Result<(), BadMark> {
    let mut marks = Marks::default();
    for name in ["wick", "oil-lamp"] {
        marks.mark(Reference::near("item", name), Print::new([name]));
    }
    let text = marks.to_string();
    let names: Vec<_> = text
        .lines()
        .filter_map(|line| line.split(' ').next())
        .collect();
    assert_eq!(names, ["#", "item/oil-lamp", "item/wick"]);
    assert_eq!(text.parse::<Marks>()?, marks);
    assert_eq!(text.replace('\n', "\r\n").parse::<Marks>()?, marks);
    Ok(())
}

#[test]
fn after_a_merge_that_keeps_both_lines_each_print_counts() -> Result<(), BadMark> {
    let [ours, theirs] = ["ours", "theirs"].map(|text| Print::new([text]));
    let mut marks: Marks = format!("{0} {ours}\n{0} {theirs}\n", lamp()).parse()?;
    assert_eq!(marks.state(&lamp(), ours), State::Fine);
    assert_eq!(marks.state(&lamp(), theirs), State::Fine);
    marks.mark(lamp(), ours);
    assert_eq!(marks.state(&lamp(), theirs), State::Changed);
    Ok(())
}

#[test]
fn a_line_that_is_no_mark_is_named_by_its_number() {
    let text = format!("# fine\n\n{} {}\n<<<<<<< ours\n", lamp(), Print::new([""]));
    assert_eq!(text.parse::<Marks>(), Err(BadMark(4)));
}
