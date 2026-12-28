#![forbid(unsafe_code)]
#![cfg_attr(
    not(feature = "dev"),
    allow(dead_code, reason = "some words are only there for the book")
)]

mod features {
    include!(concat!(env!("OUT_DIR"), "/features.rs"));
}

fn main() -> std::io::Result<()> {
    #[cfg(feature = "dev")]
    match std::env::args().nth(1).as_deref() {
        Some("--gaps") => return features::handover::tell(),
        Some("--serve") => return features::serve::serve(),
        Some("--edition") => return features::handover::save(),
        _ => {}
    }
    let (from, mut out) = (std::io::stdin().lock(), std::io::stdout().lock());
    features::play::play(from, &mut out)
}
