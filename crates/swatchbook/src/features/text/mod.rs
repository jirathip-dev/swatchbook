use crate::Check;

/// Expects a text about each entry.
pub const TEXT: Check = Check {
    title: "No text",
    find: |book, kind| {
        let bare = book
            .of(&kind.id)
            .filter(|(_, entry)| entry.text.trim().is_empty());
        bare.map(|(at, _)| (at.clone(), "Nothing is written about it".to_owned()))
            .collect()
    },
};

#[cfg(test)]
mod tests;
