use std::sync::Arc;
use std::thread;
use std::time::Duration;

use swatchbook_wire::Ask;

use super::super::Asked;
use super::Waiting;

#[test]
fn a_game_that_waits_is_woken_and_one_with_nothing_to_do_goes_on() {
    let waiting = Arc::new(Waiting::default());
    assert_eq!(waiting.next(), None);
    assert_eq!(waiting.wait(Duration::ZERO), None);
    let own = waiting.clone();
    let game = thread::spawn(move || own.wait(Duration::from_secs(10)));
    waiting.put(Asked::Walk(Ask::Tell));
    assert_eq!(game.join().ok().flatten(), Some(Asked::Walk(Ask::Tell)));
    assert_eq!(waiting.next(), None);
}
