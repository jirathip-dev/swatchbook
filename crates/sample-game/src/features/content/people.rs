use super::Person;
use crate::features::look::{ball, block, cone, rod};

const SKIN: u32 = 0x00e8_b894;
const DARK: u32 = 0x003b_3f4a;

pub(crate) const PEOPLE: &[Person] = &[
    Person {
        id: "maud",
        name: "Maud",
        about: "She has kept the lamp for forty years and still counts the steps.",
        sells: &[],
        look: &[
            cone([0.0, -0.4, 0.0], [1.1, 1.6, 1.1], 0x0043_6a86),
            ball([0.0, 0.45, 0.0], [0.6, 0.62, 0.6], SKIN),
            ball([0.0, 0.62, -0.06], [0.66, 0.5, 0.64], 0x00d9_dbd6),
            ball([-0.12, 0.45, 0.28], [0.07, 0.09, 0.06], DARK),
            ball([0.12, 0.45, 0.28], [0.07, 0.09, 0.06], DARK),
        ],
    },
    Person {
        id: "osk",
        name: "Osk",
        about: "He mends boats, sells oil and forgets favours.",
        sells: &["lamp-oil", "anchor"],
        look: &[
            rod([0.0, -0.5, 0.0], [1.15, 1.4, 0.85], 0x008a_5a3c),
            block([0.0, -0.45, 0.4], [0.7, 1.0, 0.1], 0x00d8_c9a4),
            ball([0.0, 0.45, 0.0], [0.62, 0.62, 0.6], SKIN),
            ball([0.0, 0.28, 0.12], [0.56, 0.4, 0.5], 0x00a8_4b2a),
            ball([-0.12, 0.5, 0.28], [0.07, 0.09, 0.06], DARK),
            ball([0.12, 0.5, 0.28], [0.07, 0.09, 0.06], DARK),
        ],
    },
    Person {
        id: "pim",
        name: "Pim",
        about: "Seven years old, and the only one who asks about the bell.",
        sells: &[],
        look: &[
            rod([0.0, -0.45, 0.0], [0.7, 0.9, 0.6], 0x00e2_b33c),
            ball([0.0, 0.3, 0.0], [0.62, 0.62, 0.6], SKIN),
            cone([0.0, 0.7, 0.0], [0.6, 0.4, 0.6], 0x00c1_4d3f),
            ball([-0.12, 0.32, 0.28], [0.07, 0.09, 0.06], DARK),
            ball([0.12, 0.32, 0.28], [0.07, 0.09, 0.06], DARK),
        ],
    },
    Person {
        id: "captain-ines",
        name: "Captain Ines",
        about: "Her ship is late, and she is not.",
        sells: &[],
        look: &[
            rod([0.0, -0.45, 0.0], [0.95, 1.5, 0.7], 0x002f_3f63),
            ball([0.0, 0.5, 0.0], [0.58, 0.62, 0.58], 0x00a8_7450),
            rod([0.0, 0.82, 0.0], [0.75, 0.16, 0.75], 0x0026_314d),
            block([0.0, 0.76, 0.3], [0.5, 0.06, 0.25], 0x0026_314d),
            ball([-0.12, 0.52, 0.27], [0.07, 0.09, 0.06], DARK),
            ball([0.12, 0.52, 0.27], [0.07, 0.09, 0.06], DARK),
        ],
    },
];
