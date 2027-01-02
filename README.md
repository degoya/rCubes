# rCubes

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/degoya/rCubes/main/crates/gallery/resources/brand/logo-dark.png">
  <img src="https://raw.githubusercontent.com/degoya/rCubes/main/crates/gallery/resources/brand/logo.png" alt="rCubes" width="480">
</picture>

[Wiki](https://github.com/degoya/rCubes/wiki) · [crates.io](https://crates.io/crates/rcubes) · [API docs](https://docs.rs/rcubes) · [Changelog](https://github.com/degoya/rCubes/blob/main/CHANGELOG.md)

Building blocks for desktop programs with [iced](https://iced.rs): lists and tables with a hundred thousand rows, cells to edit, an editor for text with formats and one for source code, trees, also of JSON, two versions of a text beside each other, properties, a calendar, a timeline, charts, a free surface, a picture with notes, a print preview with a PDF to print, a waveform, level meters, pads, tabs, a window divided into areas, floating panels, a title bar of its own, a ribbon, buttons, fields, a month to choose a day or a span of days in, sliders with one end or two, a choice of fonts, a knob, a colour picker, menus, a command palette, dialogs, wizards, messages and pages of settings. Everything works with the keyboard, and every text keeps enough contrast, only disabled ones are paler. A second package has tools that test your windows without a screen.

**[The wiki](https://github.com/degoya/rCubes/wiki) shows and explains every block.**

![The gallery in dark colours: buttons and text fields](https://raw.githubusercontent.com/degoya/rCubes/main/crates/gallery/pictures/window-dark.png)

![The gallery in light colours: a colour picker](https://raw.githubusercontent.com/degoya/rCubes/main/crates/gallery/pictures/window-light.png)

The pictures come from the gallery, which shows every block in four looks and four languages:

```sh
cargo run --locked -p gallery
```

## The smallest program

```toml
[dependencies]
iced = { version = "0.14", features = ["advanced"] }
rcubes = "0.15"
```

With `rcubes = { git = "https://github.com/degoya/rCubes" }` you get the newest state from GitHub instead.

```rust
//! A button that counts, in a dark window.

use iced::widget::{center, column, text};
use iced::{Element, Theme};
use rcubes::focus::Window;
use rcubes::input::{Kind, button};
use rcubes::theme::{Colors, space};

fn main() -> iced::Result {
    iced::application(u32::default, update, view)
        .title("Counter")
        .theme(|_: &u32| -> Theme { Colors::DARK.theme("Dark") })
        .font(rcubes::icon::FONT)
        .run()
}

fn update(count: &mut u32, (): ()) {
    *count += 1;
}

fn view(count: &u32) -> Element<'_, ()> {
    let add = button("Add one", Some(())).kind(Kind::Main);
    let page = column![text(format!("Counter: {count}")), add].spacing(space::MEDIUM);
    Window::new(center(page)).into()
}
```

Tab, Space and Enter already work here, and the ring shows where the focus is. `cargo run --locked -p gallery --example smallest` starts it.

On Windows a debug build of a larger window can need more than the usual 1 MiB of stack. [.cargo/config.toml](https://github.com/degoya/rCubes/blob/main/.cargo/config.toml) shows how this repository gives it 8.

## What to know first

- **Your program keeps the state.** A block draws and reports, nothing more.
- **There are no texts in the library.** Your program gives them in, in its languages.
- **Colours go by role**, ten of them. Light, dark and two looks of high contrast are ready, 28 known colour schemes such as Nord and Solarized come with them, and your own are checked for contrast.
- **No `unsafe` and no C code** in these packages. `rcubes` switches on only `advanced` of iced, so your program alone chooses how it draws. The features `board`, `chart`, `disc`, `knob`, `ring`, `timeline` and `wave` add the canvas of iced for the board, for the charts, for the disc, for the round knob, for the ring and the spinner, for the timeline and for the waveform. The feature `image` adds the pictures of iced, and `annotate` both. `print` is a board with pages, and `pdf` adds the two packages that write a PDF and open it. The features `ribbon`, `code`, `rich` and `words` add only code. `compare` adds one small package that finds differences, and `html` one that takes HTML apart. `themes` adds one that reads the files of themes. `system` adds one that reads the settings of the system, with D-Bus on Linux and the interfaces of the system on Windows and macOS. `reader` adds the packages that talk to screen readers.
- **[`rcubes-test`](https://crates.io/crates/rcubes-test)** finds text that nobody can read, controls that the keyboard does not reach, windows that draw at rest, and changed pictures.

[docs/architecture.md](https://github.com/degoya/rCubes/blob/main/docs/architecture.md) has the rules behind this, [docs/design.md](https://github.com/degoya/rCubes/blob/main/docs/design.md) how the blocks look.

## State

| rCubes | iced | Rust |
| --- | --- | --- |
| 0.15 | 0.14 | 1.98 |
| 0.14 | 0.14 | 1.98 |
| 0.13 | 0.14 | 1.98 |
| 0.12 | 0.14 | 1.98 |
| 0.11 | 0.14 | 1.98 |
| 0.10 | 0.14 | 1.98 |
| 0.9 | 0.14 | 1.98 |
| 0.8 | 0.14 | 1.98 |
| 0.7 | 0.14 | 1.98 |
| 0.6 | 0.14 | 1.98 |
| 0.5 | 0.14 | 1.98 |
| 0.4 | 0.14 | 1.98 |
| 0.3 | 0.14 | 1.98 |
| 0.2 | 0.14 | 1.98 |
| 0.1 | 0.14 | 1.101 |

This is an early version, and its interface will still change. Before 1.0 a change that breaks your code raises the second number.

What nobody has checked:

- **macOS:** the tests run there for each change, but no person has worked with it there. On Windows somebody has used a program with version 0.3: the sheen, knobs, tabs and dragging with scrolling work there. What is new since 0.4 nobody has tried there yet.
- **Screen readers** read a window with the feature `reader`, on Linux and Windows. On Linux a test does what a reader does, on Windows it is built and not yet tried, and nobody has listened to it so far.
- **Touch screens:** only tested with simulated fingers.

## Licence

MIT or Apache-2.0, at your choice: [LICENSE-MIT](https://github.com/degoya/rCubes/blob/main/LICENSE-MIT), [LICENSE-APACHE](https://github.com/degoya/rCubes/blob/main/LICENSE-APACHE). [NOTICE](https://github.com/degoya/rCubes/blob/main/NOTICE) names what comes from others. The name, the logo and the icon of rCubes are not under these licences, `NOTICE` says how you may use them.

Questions and faults are welcome as issues. [CONTRIBUTING.md](https://github.com/degoya/rCubes/blob/main/CONTRIBUTING.md) says how a change gets in, [SECURITY.md](https://github.com/degoya/rCubes/blob/main/SECURITY.md) how to report a weakness.
