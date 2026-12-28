use crate::Check;

/// Expects every link to lead to an entry. Each kind has this check from the start.
pub const LOST_LINK: Check = Check {
    title: "Link to nowhere",
    find: |book, kind| {
        let mut lost = Vec::new();
        for (home, _) in book.of(&kind.id) {
            for (at, part) in book.parts(home) {
                let links = part.links();
                for (field, link) in links.filter(|(_, link)| book.get(&link.to).is_none()) {
                    lost.push((at.clone(), format!("{}: {}", field.label, link.to)));
                }
            }
        }
        lost
    },
};

#[cfg(test)]
mod tests;
