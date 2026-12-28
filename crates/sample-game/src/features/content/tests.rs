use std::collections::BTreeSet;

use super::{ITEMS, PEOPLE, PLACES, ROLLS, TALKS};

#[test]
fn every_reply_leads_to_a_line_and_every_line_can_be_left() {
    for talk in TALKS {
        for line in talk.lines {
            assert_ne!(line.replies.len(), 0, "{}/{}", talk.id, line.id);
            for reply in line.replies {
                let known = talk.lines.iter().any(|line| line.id == reply.to);
                assert!(known || reply.to.is_empty(), "{}/{}", talk.id, reply.id);
            }
        }
    }
}

#[test]
fn talks_and_roads_name_places_and_people_there_are() {
    let places: BTreeSet<_> = PLACES.iter().map(|place| place.id).collect();
    let people: BTreeSet<_> = PEOPLE.iter().map(|person| person.id).collect();
    for talk in TALKS {
        assert!(
            talk.at.is_empty() || places.contains(talk.at),
            "{}",
            talk.at
        );
        assert!(
            talk.with.is_empty() || people.contains(talk.with),
            "{}",
            talk.with
        );
    }
    for place in PLACES {
        assert!(place.roads.iter().all(|(to, _)| places.contains(to)));
        let lies = |id: &&str| ITEMS.iter().any(|item| item.id == *id);
        assert!(place.lies.iter().all(lies), "{}", place.id);
    }
}

#[test]
fn every_roll_belongs_to_a_reply_and_leads_to_a_line() {
    for roll in ROLLS {
        let [talk, line, reply] = roll.reply;
        let lines = TALKS.iter().filter(|own| own.id == talk);
        let lines: Vec<_> = lines.flat_map(|own| own.lines).collect();
        let from = lines.iter().find(|own| own.id == line);
        let own = from.is_some_and(|line| line.replies.iter().any(|own| own.id == reply));
        assert!(own && lines.iter().any(|line| line.id == roll.to));
    }
}
