use super::Place;
use crate::features::look::{Part, ball, block, cone, rod};
use crate::features::world::When::Knows;

const SEA: Part = rod([0.0, -0.6, 0.0], [4.0, 0.2, 4.0], 0x003f_7f95);
const ROCK: u32 = 0x007d_8583;
const PLANK: u32 = 0x00a5_7a51;

pub(crate) const PLACES: &[Place] = &[
    Place {
        id: "lighthouse",
        name: "The lighthouse",
        about: "Ninety-one steps, and a chair at the top.",
        lies: &["hand-lamp"],
        roads: &[("harbour", &[])],
        look: &[
            SEA,
            ball([0.0, -0.55, 0.0], [2.2, 0.7, 2.0], ROCK),
            cone([0.0, 0.6, 0.0], [1.0, 2.2, 1.0], 0x00ee_e8da),
            rod([0.0, 0.3, 0.0], [0.86, 0.3, 0.86], 0x00c1_4d3f),
            rod([0.0, 1.35, 0.0], [0.7, 0.12, 0.7], 0x003b_3f4a),
            rod([0.0, 1.6, 0.0], [0.4, 0.4, 0.4], 0x00ff_dd8a),
            cone([0.0, 1.95, 0.0], [0.6, 0.3, 0.6], 0x00c1_4d3f),
        ],
    },
    Place {
        id: "harbour",
        name: "The harbour",
        about: "Four boats, two of them afloat.",
        lies: &["sea-map"],
        roads: &[
            ("lighthouse", &[]),
            ("workshop", &[]),
            ("reef", &[Knows("boat-lent")]),
        ],
        look: &[
            SEA,
            block([-0.9, -0.35, 0.0], [1.4, 0.3, 3.0], 0x00b7_ad94),
            block([0.5, -0.3, 0.5], [1.6, 0.1, 0.5], PLANK),
            block([-1.0, 0.1, -0.7], [0.8, 0.7, 0.8], 0x00d9_cdb2),
            cone([-1.0, 0.7, -0.7], [1.3, 0.6, 1.3], 0x008d_4a3a),
            ball([0.7, -0.4, -0.5], [1.1, 0.35, 0.5], 0x00c1_4d3f),
            rod([0.7, 0.2, -0.5], [0.06, 1.1, 0.06], PLANK),
            block([0.92, 0.3, -0.5], [0.4, 0.6, 0.03], 0x00f1_ead9),
        ],
    },
    Place {
        id: "workshop",
        name: "Osk’s workshop",
        about: "Half a boat hangs from the ceiling. The other half is a counter.",
        lies: &["tin-whistle"],
        roads: &[("harbour", &[])],
        look: &[
            block([0.0, -0.7, 0.0], [3.2, 0.15, 2.4], PLANK),
            block([0.0, 0.2, -1.15], [3.2, 1.8, 0.1], 0x00c9_b48c),
            block([-1.55, 0.2, 0.0], [0.1, 1.8, 2.4], 0x00bb_a57d),
            block([0.3, -0.35, 0.2], [1.5, 0.6, 0.5], 0x007a_5636),
            ball([0.2, 0.75, -0.5], [1.7, 0.35, 0.5], 0x004c_7d8c),
            rod([1.1, -0.35, -0.7], [0.45, 0.6, 0.45], 0x008a_5a3c),
            rod([0.8, 0.05, 0.2], [0.2, 0.25, 0.2], 0x00e0_9a3a),
        ],
    },
    Place {
        id: "reef",
        name: "The reef",
        about: "Black rock, green bell and no company.",
        lies: &[],
        roads: &[("harbour", &[])],
        look: &[
            SEA,
            ball([0.0, -0.5, 0.0], [1.8, 0.7, 1.5], 0x004a_5254),
            ball([1.1, -0.55, 0.6], [0.7, 0.4, 0.6], 0x0056_6062),
            block([-0.45, 0.5, 0.0], [0.12, 1.6, 0.12], PLANK),
            block([0.45, 0.5, 0.0], [0.12, 1.6, 0.12], PLANK),
            block([0.0, 1.3, 0.0], [1.2, 0.12, 0.16], PLANK),
            cone([0.0, 0.85, 0.0], [0.7, 0.7, 0.7], 0x005f_9c86),
            ball([0.0, 0.46, 0.0], [0.18, 0.18, 0.18], 0x003d_6e5d),
        ],
    },
];
