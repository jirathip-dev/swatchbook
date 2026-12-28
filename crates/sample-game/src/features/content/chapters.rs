use super::{Chapter, Scene};

const fn main(kind: &'static str, name: &'static str) -> Scene {
    Scene {
        kind,
        name,
        note: "",
    }
}

const fn side(kind: &'static str, name: &'static str) -> Scene {
    Scene {
        note: "side",
        ..main(kind, name)
    }
}

const fn only_if(kind: &'static str, name: &'static str, note: &'static str) -> Scene {
    Scene {
        note,
        ..main(kind, name)
    }
}

pub(crate) const CHAPTERS: &[Chapter] = &[
    Chapter {
        id: "dark-lamp",
        name: "A dark lamp",
        about: "A ship is due in the fog, and the lamp has no oil.",
        wants: "light or noise, before the Petrel arrives",
        scenes: &[
            main("talk", "dry-lamp"),
            side("talk", "steps"),
            main("talk", "counter"),
            side("talk", "reef-bell"),
        ],
    },
    Chapter {
        id: "ship-comes-in",
        name: "The ship comes in",
        about: "The Petrel is safe, and her captain wants to thank somebody.",
        wants: "to tell the captain whose night it was",
        scenes: &[
            main("card", "ashore"),
            main("card", "goat"),
            main("card", "jars"),
            side("card", "ring-again"),
            main("ending", "light"),
            only_if("ending", "bell", "you rang the bell"),
        ],
    },
];

pub(crate) const WANTED: &[(&str, &str)] = &[
    ("counter", "a jar of oil, for less than Osk asks"),
    ("steps", "to know what is out on the reef"),
];
