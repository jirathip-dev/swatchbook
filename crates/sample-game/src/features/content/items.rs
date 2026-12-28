use super::Item;
use crate::features::look::{ball, block, cone, rod};

const TIN: u32 = 0x00a7_b0b5;
const BRASS: u32 = 0x00d9_a441;
const WOOD: u32 = 0x0094_6844;

pub(crate) const ITEMS: &[Item] = &[
    Item {
        id: "lamp-oil",
        name: "A jar of lamp oil",
        about: "Enough for one night, if nobody reads in bed.",
        look: &[
            rod([0.0, 0.0, 0.0], [1.0, 1.1, 1.0], 0x00e0_9a3a),
            rod([0.0, 0.65, 0.0], [0.6, 0.2, 0.6], 0x00c9_d6d2),
            rod([0.0, 0.8, 0.0], [0.7, 0.16, 0.7], WOOD),
        ],
    },
    Item {
        id: "hand-lamp",
        name: "Oil lamp",
        about: "It smells of the sea and of everybody who ever carried it.",
        look: &[
            rod([0.0, -0.7, 0.0], [1.1, 0.25, 1.1], BRASS),
            rod([0.0, 0.0, 0.0], [0.75, 1.15, 0.75], 0x00ff_dd8a),
            cone([0.0, 0.8, 0.0], [1.0, 0.45, 1.0], BRASS),
            block([-0.5, 0.0, 0.0], [0.08, 1.3, 0.08], BRASS),
            block([0.5, 0.0, 0.0], [0.08, 1.3, 0.08], BRASS),
            ball([0.0, 1.1, 0.0], [0.2, 0.2, 0.2], BRASS),
        ],
    },
    Item {
        id: "brass-key",
        name: "Maud’s brass key",
        about: "It opens something of Osk’s, or it did once.",
        look: &[
            rod([0.0, 0.0, 0.0], [0.18, 1.4, 0.18], BRASS),
            block([0.22, -0.55, 0.0], [0.4, 0.14, 0.14], BRASS),
            block([0.18, -0.3, 0.0], [0.3, 0.14, 0.14], BRASS),
            ball([0.0, 0.85, 0.0], [0.65, 0.65, 0.22], BRASS),
        ],
    },
    Item {
        id: "bell-rope",
        name: "The bell’s rope",
        about: "Nine arms long, and stiff with salt.",
        look: &[
            rod([0.0, -0.3, 0.0], [1.5, 0.22, 1.5], 0x00cd_b588),
            rod([0.0, -0.08, 0.0], [1.35, 0.22, 1.35], 0x00bb_a071),
            rod([0.0, 0.14, 0.0], [1.2, 0.22, 1.2], 0x00cd_b588),
            rod([0.0, 0.36, 0.0], [1.0, 0.22, 1.0], 0x00bb_a071),
        ],
    },
    Item {
        id: "smoked-fish",
        name: "Pim’s smoked fish",
        about: "Somebody has already had the best bit.",
        look: &[
            ball([0.0, 0.0, 0.0], [1.6, 0.6, 0.35], 0x00c2_7b48),
            block([-0.95, 0.0, 0.0], [0.35, 0.65, 0.08], 0x009c_5c33),
            ball([0.6, 0.1, 0.13], [0.1, 0.1, 0.1], 0x0022_2222),
        ],
    },
    Item {
        id: "sea-map",
        name: "A map of the sandbanks",
        about: "Drawn by somebody who found every one of them.",
        look: &[
            block([0.0, 0.0, 0.0], [1.6, 0.05, 1.1], 0x00ef_e3c2),
            rod([-0.85, 0.05, 0.0], [0.2, 0.2, 0.2], WOOD),
            block([0.2, 0.04, 0.1], [0.5, 0.04, 0.3], 0x0072_a6b8),
            block([-0.3, 0.04, -0.2], [0.4, 0.04, 0.25], 0x009f_b07a),
        ],
    },
    Item {
        id: "tin-whistle",
        name: "A tin whistle",
        about: "It knows two songs.",
        look: &[],
    },
    Item {
        id: "glass-eel",
        name: "A glass eel",
        about: "",
        look: &[
            ball([-0.5, 0.1, 0.0], [0.7, 0.25, 0.25], 0x00b8_e0e4),
            ball([0.0, -0.05, 0.0], [0.7, 0.25, 0.25], 0x00a5_d2d8),
            ball([0.5, 0.1, 0.0], [0.7, 0.22, 0.22], 0x00b8_e0e4),
            ball([-0.75, 0.16, 0.1], [0.07, 0.07, 0.07], TIN),
        ],
    },
];
