#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod features {
    include!(concat!(env!("OUT_DIR"), "/features.rs"));
}

pub use features::*;

#[cfg(doctest)]
#[doc = include_str!("../../../docs/joining.md")]
mod guide {}
