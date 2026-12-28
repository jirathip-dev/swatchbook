use crate::{Entry, Reference};

impl Entry {
    pub(crate) fn walk(&self, at: &Reference) -> Vec<(Reference, &Self)> {
        let mut all = vec![(at.clone(), self)];
        for part in &self.parts {
            all.extend(part.walk(&at.part(&part.name)));
        }
        all
    }
}

#[cfg(test)]
mod tests;
