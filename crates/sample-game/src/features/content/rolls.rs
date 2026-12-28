use super::Roll;
use crate::features::world::Then::{Give, Set};

const DICE: [&str; 3] = ["counter", "price", "dice"];

pub(crate) const ROLLS: &[Roll] = &[
    Roll {
        reply: DICE,
        id: "win",
        words: "You win the jar",
        then: &[Give("lamp-oil"), Set("points", -15)],
        to: "won",
    },
    Roll {
        reply: DICE,
        id: "lose",
        words: "Osk wins, and likes you for it",
        then: &[Set("points", 40)],
        to: "lost",
    },
];
