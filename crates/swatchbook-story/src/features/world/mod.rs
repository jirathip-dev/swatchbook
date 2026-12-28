use swatchbook::Reference;

/// A game's own rules and one state of its story. `choose` gives the line or the ending that comes next.
pub trait World {
    fn open(&self, at: &Reference) -> bool;

    fn choose(&mut self, at: &Reference) -> Option<Reference>;

    fn facts(&self) -> Vec<Fact>;

    fn set(&mut self, of: &Reference, value: i64);
}

/// Something the story remembers. With a `most` of 1 it is on or off; with more it counts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fact {
    pub of: Reference,
    pub value: i64,
    pub most: i64,
}
