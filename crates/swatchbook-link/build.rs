#[path = "../../tools/features.rs"]
mod features;

fn main() -> std::io::Result<()> {
    features::collect(&[])
}
