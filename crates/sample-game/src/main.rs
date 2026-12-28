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
    if std::env::args().nth(1).as_deref() == Some("--gaps") {
        return features::handover::tell();
    }
    let (from, mut out) = (std::io::stdin().lock(), std::io::stdout().lock());
    features::play::play(from, &mut out)
}
