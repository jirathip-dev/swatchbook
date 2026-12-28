use swatchbook::Reference;
use swatchbook_story::{Map, NEVER, Walk, survey};

use super::super::{book, built_in};
use crate::features::world::World;

const LIMIT: usize = 10_000;

fn at(kind: &str, name: &str) -> Reference {
    Reference::near(kind, name)
}

#[test]
fn a_person_can_walk_to_an_ending_and_back() {
    let book = book(&built_in);
    let mut walk = Walk::new(World::new(), ["talk"]);
    for step in [
        "dry-lamp",
        "dry-lamp/hello/help",
        "dry-lamp/task/oil",
        "dry-lamp/key/leave",
        "counter",
        "counter/price/key",
        "counter/sold/leave",
        "dry-lamp",
        "dry-lamp/hello/pour",
        "dry-lamp/burning/leave",
        "ashore",
        "ashore/thanks/light",
    ] {
        let step = at("talk", step);
        let choices = walk.choices(&book);
        assert!(
            choices
                .iter()
                .any(|choice| choice.to == step && choice.open),
            "{step}"
        );
        assert!(walk.choose(&step), "{step}");
    }
    assert_eq!(walk.at(), Some(&at("ending", "light")));
    while walk.back() {}
    assert_eq!((walk.at(), walk.path().count()), (None, 0));
}

#[test]
fn a_fact_switched_on_opens_what_the_game_says_it_opens() {
    let mut walk = Walk::new(World::new(), ["talk"]);
    let (bell, rope) = (at("talk", "reef-bell"), at("item", "bell-rope"));
    assert!(!walk.choose(&bell));
    walk.set(&at("fact", "boat-lent"), 1);
    walk.set(&rope, 1);
    assert!(walk.choose(&bell) && walk.choose(&at("talk", "reef-bell/bell/ring")));
    let rope = walk.facts().into_iter().find(|fact| fact.of == rope);
    assert_eq!(rope.map(|fact| fact.value), Some(0));
}

#[test]
fn only_the_cellar_and_the_eels_never_happen() {
    let mut book = book(&built_in);
    let found = survey(&book, &World::new(), ["talk"], LIMIT);
    assert!(found.whole);
    found.report(&mut book, ["talk", "ending"]);
    let gaps = book.gaps();
    let never = gaps.iter().filter(|(_, gap)| gap.title == NEVER);
    let never: Vec<_> = never.map(|(at, _)| at.to_string()).collect();
    assert_eq!(
        never,
        [
            "talk/counter/cellar",
            "talk/counter/price/cellar",
            "talk/eel-song"
        ]
    );
}

#[test]
fn the_map_shows_what_makes_each_talk_possible() {
    let map = Map::story(&book(&built_in), ["quest", "talk", "ending"]);
    let road = |from: Reference, to: Reference| {
        let mut roads = map.roads.iter();
        let road = roads.find(|road| road.from == from && road.to == to);
        road.map(|road| {
            road.through
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        })
    };
    let straight = road(at("talk", "ashore"), at("ending", "bell"));
    assert_eq!(straight, Some(vec![]));
    let boat = road(at("talk", "counter"), at("talk", "reef-bell"));
    assert_eq!(boat, Some(vec!["fact/boat-lent".to_owned()]));
    let lamp = road(at("talk", "dry-lamp"), at("quest", "fog"));
    assert!(lamp.is_some_and(|through| through.contains(&"fact/ship-due".to_owned())));
    assert_eq!(road(at("talk", "ashore"), at("talk", "steps")), None);
}

#[test]
fn points_go_below_0_and_a_number_set_at_once_opens_what_it_should() {
    let mut walk = Walk::new(World::new(), ["talk"]);
    let points = at("fact", "points");
    let dial = |walk: &Walk<World>| walk.dials().into_iter().find(|dial| dial.of == points);
    let dials = dial(&walk).map(|dial| (dial.value, dial.least, dial.most));
    assert_eq!(dials, Some((0, -50, 50)));
    assert!(walk.choose(&at("talk", "counter")));
    let [friend, sorry] =
        ["friend", "sorry"].map(|reply| at("talk", &format!("counter/price/{reply}")));
    for (value, open) in [
        (39, [false, false]),
        (40, [true, false]),
        (-1, [false, true]),
    ] {
        walk.set(&points, value);
        let choices = walk.choices(&book(&built_in));
        let is_open = |to: &Reference| choices.iter().any(|one| one.to == *to && one.open);
        assert_eq!([&friend, &sorry].map(is_open), open, "{value}");
    }
    walk.set(&points, i64::MIN);
    assert_eq!(dial(&walk).map(|dial| dial.value), Some(-50));
}

#[test]
fn a_roll_ends_as_a_person_picks_and_by_itself_in_one_of_the_same_ways() {
    let mut walk = Walk::new(World::new(), ["talk"]);
    let dice = at("talk", "counter/price/dice");
    assert!(walk.choose(&at("talk", "counter")));
    let ends = [("win", "counter/won"), ("lose", "counter/lost")];
    for (outcome, line) in ends {
        assert!(walk.choose_as(&dice, outcome));
        assert_eq!(walk.at(), Some(&at("talk", line)));
        assert!(walk.back());
    }
    assert!(walk.choose(&dice));
    let known = ends
        .iter()
        .any(|(_, line)| walk.at() == Some(&at("talk", line)));
    assert!(known, "{:?}", walk.at());
}
