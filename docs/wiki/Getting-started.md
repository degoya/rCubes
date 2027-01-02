# Getting started

rCubes needs iced 0.14 and Rust 1.98 or later.

## Add it

```toml
[dependencies]
iced = { version = "0.14", features = ["advanced"] }
rcubes = "0.13"

[dev-dependencies]
rcubes-test = "0.12"
```

This is an early version, and its interface will still change. Before 1.0 a change that breaks your code raises the second number, the [changelog](https://github.com/degoya/rCubes/blob/main/CHANGELOG.md) names it.

The newest state, before it is a version, comes from GitHub:

```toml
rcubes = { git = "https://github.com/degoya/rCubes" }
```

`Cargo.lock` keeps the commit that you started with. `cargo update rcubes` takes the newest one.

## The smallest program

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

Four things are the same in every program:

1. **The theme** comes from `Colors`. Every block takes its colours from there. See [Colours and themes](Colours-and-themes.md).
2. **The font** `rcubes::icon::FONT` holds the icons. Without it an empty box or nothing stands where an icon belongs.
3. **`Window`** goes round the content of each window. It leads Tab, Shift+Tab and the letters. Without it Tab and the letters do nothing, and only a text field that was clicked takes keys. See [Keyboard and focus](Keyboard-and-focus.md).
4. **The program keeps the state** and gives in all texts. A block draws what it is given and sends a message when somebody uses it.

## Good to know

- Your `Message` needs `#[derive(Clone)]`, the blocks ask for it.
- Call the functions with the name of their module where iced has the same name: `input::button(…)` beside `iced::widget::button`.
- The blocks mix with the widgets of iced. A control of iced needs a `Stop` round it to be reached with the keyboard.
- On Windows a debug build of a larger window can need more than the usual 1 MiB of stack. [.cargo/config.toml](https://github.com/degoya/rCubes/blob/main/.cargo/config.toml) shows how to give it 8.
- The gallery shows every block in four looks and four languages: `cargo run --locked -p gallery` in a copy of the repository.
