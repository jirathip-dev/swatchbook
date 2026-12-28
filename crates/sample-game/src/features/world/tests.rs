use super::World;
use crate::features::content::TALKS;

fn play(world: &mut World, steps: &[&str]) {
    for step in steps {
        let talk = world.talks().find(|talk| talk.id == *step);
        let reply = world.replies().find(|reply| reply.id == *step);
        let road = world.roads().find(|road| road == step);
        let item = world.lies().find(|item| item == step);
        match (reply, talk, road, item) {
            (Some(reply), ..) => world.answer(reply),
            (_, Some(talk), ..) => world.begin(talk),
            (.., Some(road), _) => world.go(road),
            (.., Some(item)) => world.pick(item),
            _ => assert_eq!(*step, "", "cannot be done in {world:?}"),
        }
    }
}

const LIGHT: &[&str] = &[
    "dry-lamp",
    "help",
    "oil",
    "leave",
    "harbour",
    "workshop",
    "counter",
    "key",
    "leave",
    "harbour",
    "lighthouse",
    "dry-lamp",
    "pour",
    "leave",
    "harbour",
    "ashore",
    "light",
];
const BELL: &[&str] = &[
    "dry-lamp",
    "help",
    "noise",
    "leave",
    "harbour",
    "steps",
    "promise",
    "leave",
    "workshop",
    "counter",
    "boat",
    "leave",
    "harbour",
    "reef",
    "reef-bell",
    "ring",
    "harbour",
    "ashore",
    "bell",
];

#[test]
fn both_endings_can_be_played() {
    for (steps, ending) in [(LIGHT, "light"), (BELL, "bell")] {
        let mut world = World::new();
        play(&mut world, steps);
        assert_eq!(world.ending, Some(ending));
    }
}

#[test]
fn a_thing_can_be_picked_up_once() {
    let mut world = World::new();
    play(&mut world, &["hand-lamp"]);
    assert_eq!(world.bag().collect::<Vec<_>>(), ["hand-lamp"]);
    assert_eq!(world.lies().count(), 0);
}

#[test]
fn a_task_shows_from_its_beginning_until_it_is_done() {
    let mut world = World::new();
    assert_eq!(world.tasks().count(), 0);
    let now = |world: &World| world.tasks().map(|step| step.id).collect::<Vec<_>>();
    play(&mut world, &["dry-lamp", "help"]);
    assert_eq!(now(&world), ["find"]);
    play(&mut world, &["noise"]);
    assert_eq!(now(&world), ["guide"]);
}

#[test]
fn a_closed_road_and_a_talk_elsewhere_do_nothing() {
    let mut world = World::new();
    world.go("harbour");
    world.go("reef");
    assert_eq!(world.place, "harbour");
    assert!(world.talks().all(|talk| talk.at == "harbour"));
    assert!(TALKS.iter().any(|talk| talk.at.is_empty()));
}
