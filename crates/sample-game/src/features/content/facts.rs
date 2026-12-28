use super::Fact;

const fn switch(id: &'static str, name: &'static str) -> Fact {
    Fact {
        id,
        name,
        least: 0,
        most: 1,
    }
}

pub(crate) const FACTS: &[Fact] = &[
    switch("ship-due", "The Petrel is out in the fog"),
    switch("boat-lent", "Osk lent you the boat"),
    switch("pim-promised", "You promised Pim to ring the bell"),
    switch("lamp-lit", "The great lamp burns again"),
    switch("bell-rung", "The reef bell rang all evening"),
    switch("osk-trusts", "Osk trusts you with the cellar"),
    Fact {
        id: "points",
        name: "Points with Osk",
        least: -50,
        most: 50,
    },
    Fact {
        id: "thanked",
        name: "Whom the captain thanked: 1 Maud, 2 Pim, 3 nobody",
        least: 0,
        most: 3,
    },
];
