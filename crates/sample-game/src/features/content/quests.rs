use super::{Quest, Step};
use crate::features::world::When::{Any, Has, Knows};

pub(crate) const QUESTS: &[Quest] = &[
    Quest {
        id: "fog",
        name: "A ship in the fog",
        about: "The Petrel is due by dark, and the great lamp is dry.",
        from: "ship-due",
        steps: &[
            Step {
                id: "find",
                name: "Find oil for the lamp, or something loud",
                done: &[Any(&[Has("lamp-oil"), Has("bell-rope")])],
            },
            Step {
                id: "guide",
                name: "Guide the Petrel home",
                done: &[Any(&[Knows("lamp-lit"), Knows("bell-rung")])],
            },
        ],
    },
    Quest {
        id: "pims-bell",
        name: "Pim’s bell",
        about: "Pim has never heard the bell on the reef.",
        from: "pim-promised",
        steps: &[Step {
            id: "ring",
            name: "Ring it for Pim",
            done: &[Knows("bell-rung")],
        }],
    },
];
