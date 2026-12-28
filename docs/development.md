# Development

## Build and start

`rust-toolchain.toml` names the Rust version. `Cargo.lock` holds the exact versions of all libraries, so always build with `--locked`.

```sh
cargo run --locked -p gallery
cargo test --locked --workspace
```

Without a graphics card, or when the window stays black, `ICED_BACKEND=tiny-skia` draws with the processor.

The Windows program can be built on Linux with [cargo-xwin](https://github.com/rust-cross/cargo-xwin), clang and lld. The first run downloads the Windows SDK; with that you accept Microsoft's licence for it.

```sh
cargo xwin build --locked --target x86_64-pc-windows-msvc
```

## Check

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

The same runs on GitHub for Linux, Windows and macOS, together with [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), which looks at licences and known holes.

## Pictures

The tests draw every page of the gallery without a screen and compare it dot by dot with `crates/gallery/pictures`. After a change that is meant to be seen, write them anew and look at each one before the commit:

```sh
RCUBES_PICTURES=renew cargo test --locked -p gallery
```

## Icons

`scripts/icons.py` makes the icon font and its names from `crates/rcubes/resources/icons.json`. It needs the network and fontTools; `--check` needs neither.
