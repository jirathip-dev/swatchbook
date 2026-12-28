use std::any::Any;
use std::fmt;

use crate::Link;

/// What a field holds, as plain text to show, search and compare. Whatever can be printed is one.
pub trait Value: Any + fmt::Debug + Send + Sync {
    fn words(&self) -> String;

    fn links(&self) -> &[Link] {
        &[]
    }
}

impl<T: fmt::Display + Any + fmt::Debug + Send + Sync> Value for T {
    fn words(&self) -> String {
        self.to_string()
    }
}
