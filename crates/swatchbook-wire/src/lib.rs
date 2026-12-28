#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod features {
    include!(concat!(env!("OUT_DIR"), "/features.rs"));
}

pub use features::*;
