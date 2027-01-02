# Screen readers

Lets Orca on Linux and Narrator or NVDA on Windows read the windows of your program and use them.

It needs packages of its own, so it is a feature:

```toml
rcubes = { version = "0.13", features = ["reader"] }
```

What is read is what every block [tells already](Accessibility.md#what-the-blocks-know-already): its role, its name and its state. Your program does two things.

**It listens.** `reader::start()` goes with the start of the program, and `reader::settings` round the settings of its window:

```rust
fn main() -> iced::Result {
    iced::application(boot, update, view)
        .title("Letters")
        .window(reader::settings(window::Settings::default()))
        .run()
}

fn boot() -> (App, Task<Message>) {
    (App::default(), reader::start())
}
```

**It puts `reader::Window` round the window**, outside of `focus::Window`:

```rust
fn view(app: &App) -> Element<'_, Message> {
    let page = input::field("Name", &app.name).on_input(Message::Name);
    reader::Window::new(focus::Window::new(page), "Letters").into()
}
```

**With several windows** it listens with `reader::listen`, opens each one with `reader::open` instead of `window::open`, and says which one it draws:

```rust
fn first() -> (App, Task<Message>) {
    let (_, opened) = reader::open(window::Settings::default());
    let tasks = [reader::listen(), opened.discard()];
    (App::default(), Task::batch(tasks))
}

fn view_of(app: &App, id: window::Id) -> Element<'_, Message> {
    let page = column![
        input::field("Name", &app.name).on_input(Message::Name),
        input::button("Another window", Some(Message::Another)),
    ];
    reader::Window::new(focus::Window::new(page), "Letters")
        .id(id)
        .into()
}
```

## Settings

| Call | What it does |
| --- | --- |
| `reader::Window::new(content, title)` | Tells the content under the title of the window. It changes nothing of how the window looks and behaves. Leave it there for as long as the window is open. |
| `.id(window::Id)` | Which window it is. A program with several needs it. |
| `.scale(1.25)` | How much larger your program draws than the system asks for, if it uses `scale_factor` of iced. Only the places on the screen depend on it. |
| `reader::start()` | Listens, for a program with one window that iced opens. |
| `reader::listen()` | Listens, for a program that opens all its windows itself. Use one of both, once. |
| `reader::settings(settings)` | For the window that iced opens. On Windows it is hidden until `start` shows it, because Windows wants to know of a reader before a window is seen. |
| `reader::open(settings)` | Opens a window that readers can find. |

A program can leave the choice to its user: without `start` or `listen` nothing of it runs.

## What a reader hears

- **Every control** with its name, role, state, value and place, and which one of how many it is. Rows of a list that are not built are not told, only how many there are.
- **The focus**, as it moves.
- **Fields** with their letters, so that they can be read letter by letter. In a field of one line also the caret and what is marked. A password is never told, and the field says that it is one, so that a reader does not speak the keys.
- **The text editor** (feature `rich`) with its paragraphs, headings, lists with their numbers, quotes, tables with row and column, links with the hint of your program, pictures, with the caret and what is marked, and with bold, italic, underlined and struck letters. That something stands above or below the line only Windows gets, and that a line is a third heading or a list deeper inside, too: the way on Linux has no place for it.
- **While a dialog, a popover or a menu bar is open** only what is in it. What lies behind can be neither read nor pressed.
- **Messages by themselves:** a toast, a bar of messages, a status, a pane that is empty or failed, with its reason, and the words why a field is wrong are announced when they come or change.

## What a reader can do

It can press, go to a control, scroll it into sight, write into a field, choose one of several options and set a slider, a range, a knob or stars to a number. On Windows it can also open and close. Everything happens as with the keyboard or the mouse, and your program gets the same messages. What is disabled stays so.

- A row of a list is chosen by its list, whatever stands in it or lies over it. Everything else is clicked where nothing lies over it, and not at all if there is no such place.
- A slider goes to its number step by step, one for each picture, so your program hears all of them.
- A wish that could not be fulfilled for five seconds, because the window was covered, is forgotten.

## What it costs

Without a reader a picture costs one look at a number, and on Linux one thread waits. While a reader is there, the controls are collected with each picture and handed over only when something has changed.

## Take care

- **It was tried on Linux** with a test that asks as Orca does, over the same bus. The test has two windows. No person has listened to it with Orca yet. **On Windows it is built, not tried.**
- **On a Mac nothing is told.** The program compiles and works as without the feature.
- A long text is gone through again only when it has changed, the caret has moved or it has scrolled.
- A reader can open a `Combo` and choose in it, but not write into it by itself. Typing on the keyboard works.
- A reader cannot replace all of a text with formats at once, because that would take the formats away. Neither system has a way to write where the caret is, so that is left to the keyboard.
- A control whose words change while it stays the same, such as "Play" and "Pause", needs an `id`, or a reader takes it for another one and loses its place.
- On Linux the reader does not hear where a window stands on the screen, only where the controls are in the window.
- In fields of several lines the caret is not told. A disc, a waveform and a timeline tell their value in words, not as a number.
- If another part of your program switches on the feature `tokio` of `zbus`, the thread for Linux ends at its start, and nothing is told.
- **On Windows use `reader::settings` or `reader::open` for every window.** One that is seen before a reader could know of it stays without readers.
- On Linux a reader cannot open a row of a tree by itself, because the way there knows only one press, and that chooses the row. The arrow keys work.
- Plain words of a page that belong to no control are not told, and the cells of a table only for the row with the cursor.
- Of several controls with the same name in the same place, such as a "Remove" in each line, a reader knows only the order. When the first one goes, a late press meets the next one. Give each of them an `id`.
- In tests nothing talks to the system, because no test of a view runs `start`.
