use super::play;

fn played(typed: &str) -> String {
    let mut out = Vec::new();
    let done = play(typed.replace(' ', "\n").as_bytes(), &mut out);
    assert!(done.is_ok());
    String::from_utf8(out).unwrap_or_default()
}

#[test]
fn a_person_can_play_to_the_end_by_typing_numbers() {
    let told = played("1 1 1 1 3 4 1 1 1 3 3 1 2 1 2 2 1");
    assert!(told.contains("Then take my key to Osk."), "{told}");
    assert!(told.contains("You carry: A jar of lamp oil"), "{told}");
    assert!(told.ends_with("nobody woke her.\n"), "{told}");
}

#[test]
fn anything_but_a_number_on_the_list_changes_nothing() {
    let told = played("99 fish 0");
    assert_eq!(told.matches("Type one of the numbers.").count(), 3);
    assert_eq!(told.matches("The lighthouse.").count(), 4);
}
