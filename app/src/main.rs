#![forbid(unsafe_code)]

mod features {
    include!(concat!(env!("OUT_DIR"), "/features.rs"));
}

fn main() {
    features::shell::start();
}
