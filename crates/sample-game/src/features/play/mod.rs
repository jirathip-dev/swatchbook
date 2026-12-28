use std::io::{self, BufRead, Write};

use super::content::{ENDINGS, ITEMS, PLACES, Reply, Talk};
use super::world::World;

#[derive(Clone, Copy)]
enum Move {
    Answer(&'static Reply),
    Talk(&'static Talk),
    Pick(&'static str, &'static str),
    Go(&'static str, &'static str),
}

fn moves(world: &World) -> Vec<Move> {
    if world.line().is_some() {
        return world.replies().map(Move::Answer).collect();
    }
    let lies = |id| ITEMS.iter().find(|item| item.id == id);
    let roads = |id| PLACES.iter().find(|place| place.id == id);
    let talks = world.talks().map(Move::Talk);
    let lies = world.lies().filter_map(lies);
    let roads = world.roads().filter_map(roads);
    talks
        .chain(lies.map(|item| Move::Pick(item.id, item.name())))
        .chain(roads.map(|place| Move::Go(place.id, place.name)))
        .collect()
}

fn told(all: &Move) -> String {
    match all {
        Move::Answer(reply) => reply.words.to_owned(),
        Move::Talk(talk) => talk.name.to_owned(),
        Move::Pick(_, name) => format!("Take: {name}"),
        Move::Go(_, name) => format!("Go to: {name}"),
    }
}

fn act(world: &mut World, next: Move) {
    match next {
        Move::Answer(reply) => world.answer(reply),
        Move::Talk(talk) => world.begin(talk),
        Move::Pick(item, _) => world.pick(item),
        Move::Go(place, _) => world.go(place),
    }
}

fn scene(world: &World, out: &mut impl Write) -> io::Result<()> {
    if let Some((_, line)) = world.line() {
        return writeln!(out, "\n{}", line.words);
    }
    if let Some(place) = world.place() {
        writeln!(out, "\n{}. {}", place.name, place.about)?;
    }
    for task in world.tasks() {
        writeln!(out, "  To do: {}", task.name)?;
    }
    let bag = ITEMS
        .iter()
        .filter(|item| world.bag().any(|own| own == item.id));
    for item in bag {
        writeln!(out, "  You carry: {}. {}", item.name(), item.about())?;
    }
    Ok(())
}

pub(crate) fn play(from: impl BufRead, out: &mut impl Write) -> io::Result<()> {
    let mut world = World::new();
    let mut lines = from.lines();
    loop {
        if let Some(ending) = ENDINGS.iter().find(|own| Some(own.id) == world.ending) {
            return writeln!(out, "\n{}\n{}", ending.name, ending.about);
        }
        scene(&world, out)?;
        let moves = moves(&world);
        for (number, one) in (1..).zip(&moves) {
            writeln!(out, "{number}  {}", told(one))?;
        }
        let Some(line) = lines.next().transpose()? else {
            return Ok(());
        };
        let chosen = line
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1));
        match chosen.and_then(|n| moves.get(n)) {
            Some(next) => act(&mut world, *next),
            None => writeln!(out, "Type one of the numbers.")?,
        }
    }
}

#[cfg(test)]
mod tests;
