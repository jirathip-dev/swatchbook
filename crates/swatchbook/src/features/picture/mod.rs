use crate::Check;

/// Expects the game to have something to draw for each entry.
pub const PICTURE: Check = Check {
    title: "Nothing to show",
    find: |book, kind| {
        let unseen = book.of(&kind.id).filter(|(_, entry)| !entry.drawn);
        unseen
            .map(|(at, _)| (at.clone(), "The game draws nothing for it".to_owned()))
            .collect()
    },
};

#[cfg(test)]
mod tests;
