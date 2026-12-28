use super::{Line, Reply, Talk};
use crate::features::world::Then::{End, Give, Learn, Set, Take};
use crate::features::world::When::{Any, Has, Knows, Least, Not};

const fn leave(words: &'static str) -> Reply {
    Reply {
        id: "leave",
        words,
        when: &[],
        then: &[],
        to: "",
    }
}

pub(crate) const TALKS: &[Talk] = &[
    Talk {
        id: "dry-lamp",
        name: "The lamp is dry",
        at: "lighthouse",
        with: "maud",
        when: &[Not(&Any(&[Knows("lamp-lit"), Knows("bell-rung")]))],
        lines: &[
            Line {
                id: "hello",
                words: "The lamp drank its last oil at noon, and the Petrel is due by dark.",
                replies: &[
                    Reply {
                        id: "help",
                        words: "What can I do?",
                        when: &[],
                        then: &[Learn("ship-due")],
                        to: "task",
                    },
                    Reply {
                        id: "pour",
                        words: "I have oil. Hold the funnel.",
                        when: &[Has("lamp-oil"), Knows("ship-due")],
                        then: &[Take("lamp-oil"), Learn("lamp-lit")],
                        to: "burning",
                    },
                    leave("I only came for the view."),
                ],
            },
            Line {
                id: "task",
                words: "Oil would do. Or noise. A captain steers by either.",
                replies: &[
                    Reply {
                        id: "oil",
                        words: "I will find oil.",
                        when: &[Not(&Has("brass-key")), Not(&Has("lamp-oil"))],
                        then: &[Give("brass-key")],
                        to: "key",
                    },
                    Reply {
                        id: "noise",
                        words: "I will find noise.",
                        when: &[Not(&Has("bell-rope"))],
                        then: &[Give("bell-rope")],
                        to: "rope",
                    },
                    leave("Let me think."),
                ],
            },
            Line {
                id: "key",
                words: "Then take my key to Osk. He will remember what he owes me.",
                replies: &[leave("I will hurry.")],
            },
            Line {
                id: "rope",
                words: "There is a bell on the reef, and this was its rope. You need a boat.",
                replies: &[leave("I will be loud.")],
            },
            Line {
                id: "burning",
                words: "Look at her go. Now sit down at the harbour, and wait for a very surprised captain.",
                replies: &[leave("Good night, Maud.")],
            },
        ],
    },
    Talk {
        id: "counter",
        name: "Osk’s counter",
        at: "workshop",
        with: "osk",
        when: &[],
        lines: &[
            Line {
                id: "price",
                words: "Oil is one smoked fish a jar. Boats are a favour.",
                replies: &[
                    Reply {
                        id: "fish",
                        words: "One smoked fish.",
                        when: &[Has("smoked-fish")],
                        then: &[Take("smoked-fish"), Give("lamp-oil")],
                        to: "sold",
                    },
                    Reply {
                        id: "key",
                        words: "Maud sent you this key.",
                        when: &[Has("brass-key")],
                        then: &[Take("brass-key"), Give("lamp-oil")],
                        to: "sold",
                    },
                    Reply {
                        id: "boat",
                        words: "The Petrel is out there. Lend me the boat.",
                        when: &[Knows("ship-due"), Not(&Knows("boat-lent"))],
                        then: &[Learn("boat-lent")],
                        to: "lent",
                    },
                    Reply {
                        id: "cellar",
                        words: "What is in the cellar?",
                        when: &[Knows("osk-trusts")],
                        then: &[],
                        to: "cellar",
                    },
                    Reply {
                        id: "dice",
                        words: "I will roll you for a jar.",
                        when: &[
                            Not(&Has("lamp-oil")),
                            Least("points", 0),
                            Not(&Least("points", 1)),
                        ],
                        then: &[],
                        to: "",
                    },
                    Reply {
                        id: "friend",
                        words: "A jar for a friend?",
                        when: &[Least("points", 40), Not(&Has("lamp-oil"))],
                        then: &[Give("lamp-oil")],
                        to: "sold",
                    },
                    Reply {
                        id: "sorry",
                        words: "Sorry about the dice.",
                        when: &[Not(&Least("points", 0))],
                        then: &[Set("points", 0)],
                        to: "price",
                    },
                    leave("Just looking."),
                ],
            },
            Line {
                id: "sold",
                words: "Mind the lid. It is the only thing between you and smelling of whale.",
                replies: &[leave("Thank you, Osk.")],
            },
            Line {
                id: "won",
                words: "Take it. Those were my lucky dice, and I would like them to know I am disappointed.",
                replies: &[leave("Better luck tomorrow.")],
            },
            Line {
                id: "lost",
                words: "Ha! Nobody has lost that well in years. Come back when you want something.",
                replies: &[leave("I will practise.")],
            },
            Line {
                id: "lent",
                words: "Bring it back the same shape.",
                replies: &[leave("More or less.")],
            },
            Line {
                id: "cellar",
                words: "Eels. Glass ones. They sing when it is about to rain.",
                replies: &[leave("I wish I had not asked.")],
            },
        ],
    },
    Talk {
        id: "steps",
        name: "Pim on the steps",
        at: "harbour",
        with: "pim",
        when: &[Not(&Knows("pim-promised"))],
        lines: &[
            Line {
                id: "bell",
                words: "There is a bell on the reef that nobody ever rings. I am not allowed to row.",
                replies: &[
                    Reply {
                        id: "promise",
                        words: "I will ring it for you.",
                        when: &[],
                        then: &[Learn("pim-promised"), Give("smoked-fish")],
                        to: "supper",
                    },
                    leave("Quite right too."),
                ],
            },
            Line {
                id: "supper",
                words: "Then you need my supper more than I do.",
                replies: &[leave("It is still warm.")],
            },
        ],
    },
    Talk {
        id: "reef-bell",
        name: "The green bell",
        at: "reef",
        with: "",
        when: &[Not(&Knows("bell-rung"))],
        lines: &[Line {
            id: "bell",
            words: "The bell is green and cold, and the fog leans in to listen.",
            replies: &[
                Reply {
                    id: "ring",
                    words: "Tie the rope and pull.",
                    when: &[Has("bell-rope")],
                    then: &[Take("bell-rope"), Learn("bell-rung")],
                    to: "",
                },
                leave("Row back."),
            ],
        }],
    },
    Talk {
        id: "ashore",
        name: "The captain comes ashore",
        at: "harbour",
        with: "captain-ines",
        when: &[Any(&[Knows("lamp-lit"), Knows("bell-rung")])],
        lines: &[Line {
            id: "thanks",
            words: "Forty people and a goat, all dry. Whom do I thank?",
            replies: &[
                Reply {
                    id: "light",
                    words: "Maud, and a jar of oil.",
                    when: &[Knows("lamp-lit")],
                    then: &[Set("thanked", 1), End("light")],
                    to: "",
                },
                Reply {
                    id: "bell",
                    words: "Pim, who wanted to hear a bell.",
                    when: &[Knows("bell-rung"), Knows("pim-promised")],
                    then: &[Set("thanked", 2), End("bell")],
                    to: "",
                },
                Reply {
                    id: "nobody",
                    words: "Nobody. It was a loud night.",
                    when: &[Knows("bell-rung"), Not(&Knows("pim-promised"))],
                    then: &[Set("thanked", 3), End("bell")],
                    to: "",
                },
            ],
        }],
    },
    Talk {
        id: "eel-song",
        name: "What the eels sing",
        at: "",
        with: "osk",
        when: &[],
        lines: &[Line {
            id: "song",
            words: "Rain by nine, they say. They are never wrong, and never invited.",
            replies: &[leave("I will take a coat.")],
        }],
    },
];
