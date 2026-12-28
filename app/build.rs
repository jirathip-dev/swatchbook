#[path = "../tools/features.rs"]
mod features;

use features::{List, collect};

fn main() -> std::io::Result<()> {
    collect(&[List {
        name: "PAGE",
        into: "PAGES",
        of: "desk::Sheet",
    }])
}
