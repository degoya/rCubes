# rcubes-test

Tests the windows of programs with [iced](https://iced.rs) without a screen. It opens your real view, presses real keys and clicks in it, and finds:

- text that is squeezed, cut off, outside of the window or below other text, also in small windows and at 150 and 200 percent
- a window that asks to be drawn again although nothing happens
- pictures that changed
- in the source: controls without the keyboard, fields without a label and fixed colours

```toml
[dev-dependencies]
rcubes-test = "0.1"
```

**[Testing](https://github.com/degoya/rcubes/wiki/Testing) in the wiki** has a whole example and all calls.

It needs iced 0.14 and Rust 1.101 or later. It does not need [rcubes](https://crates.io/crates/rcubes), the building blocks that it was made for.

MIT or Apache-2.0, at your choice: [LICENSE-MIT](https://github.com/degoya/rcubes/blob/main/LICENSE-MIT), [LICENSE-APACHE](https://github.com/degoya/rcubes/blob/main/LICENSE-APACHE).
