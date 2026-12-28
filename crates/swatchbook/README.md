# swatchbook

The book itself: what a game holds, without a window and without a dependency.

Every entry has a short reference, its kind and its name. A person copies it from the book and pastes it
into a message to say exactly which thing they mean.

```rust
use swatchbook::Reference;

let lamp: Reference = "item/oil-lamp".parse()?;
assert_eq!((lamp.kind(), lamp.name()), ("item", "oil-lamp"));
assert_eq!(lamp.to_string(), "item/oil-lamp");
# Ok::<(), swatchbook::BadReference>(())
```
