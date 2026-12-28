use swatchbook_story::Card;

fn two<'a>(words: &'a str, between: &str) -> (&'a str, &'a str) {
    let (one, other) = words.split_once(between).unwrap_or((words, ""));
    (one.trim(), other.trim())
}

pub(super) fn card(name: &str, words: &str) -> Card {
    let mut lines = words.lines();
    let title = lines.next().unwrap_or_default();
    let card = Card::new(name)
        .title(title)
        .text(lines.next().unwrap_or_default())
        .file(format!("crates/sample-game/words/card/{name}.txt"));
    lines.fold(card, |card, line| {
        let (sort, rest) = two(line, ":");
        let (first, second) = two(rest, "=");
        match sort {
            "wants" => card.wants(rest),
            "place" => card.place(rest),
            "who" => card.who(first, second),
            "choice" => card.choice(first, second),
            "built" => {
                let (kind, name) = two(rest, "/");
                card.built(kind, name)
            }
            _ => card,
        }
    })
}
