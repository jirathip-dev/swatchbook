use swatchbook::Reference;

/// A game's own rules and one state of its story. Those from `leave` on can be left out.
pub trait World {
    fn open(&self, at: &Reference) -> bool;

    fn choose(&mut self, at: &Reference) -> Option<Reference>;

    fn facts(&self) -> Vec<Fact>;

    fn set(&mut self, of: &Reference, value: i64);

    fn leave(&mut self) {}

    fn resume(&mut self, at: &Reference) {
        let _ = at;
    }

    fn least(&self, of: &Reference) -> i64 {
        let _ = of;
        0
    }

    fn outcomes(&self, at: &Reference) -> Vec<Outcome> {
        let _ = at;
        Vec::new()
    }

    fn choose_as(&mut self, at: &Reference, outcome: &str) -> Option<Reference> {
        let _ = outcome;
        self.choose(at)
    }
}

/// One of the ways in which a choice can end when the game rolls for it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Outcome {
    /// The name that [`World::choose_as`] gets back.
    pub id: String,
    /// What a person reads.
    pub words: String,
}

/// Something the story remembers. With a `most` of 1 it is on or off; with more it counts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fact {
    pub of: Reference,
    pub value: i64,
    pub most: i64,
}
