macro_rules! card {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/words/card/",
                $name,
                ".txt"
            )),
        )
    };
}

pub(crate) const CARDS: &[(&str, &str)] = &[
    card!("ashore"),
    card!("goat"),
    card!("jars"),
    card!("ring-again"),
];
