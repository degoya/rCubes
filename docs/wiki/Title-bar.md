# Title bar

A title bar that your program draws, for a window without the frame of the system. It has room for a search field or for tabs.

| Light | Dark |
| --- | --- |
| ![A sign and a title, a search field in the middle, three buttons at the right, in light colours](pictures/title-bar-light.png) | ![The same in dark colours](pictures/title-bar-dark.png) |
| ![The same in high contrast on white](pictures/title-bar-high-contrast-light.png) | ![The same in high contrast on black](pictures/title-bar-high-contrast.png) |
| ![While another window has the keyboard, in light colours](pictures/title-bar-inactive-light.png) | ![The same in dark colours](pictures/title-bar-inactive-dark.png) |
| ![A maximized window, in light colours](pictures/title-bar-maximized-light.png) | ![The same in dark colours](pictures/title-bar-maximized-dark.png) |

```rust
use iced::{Fill, Size, Subscription, Task, window};
use rcubes::focus::Window;
use rcubes::icon::Icon;
use rcubes::input;
use rcubes::look;
use rcubes::title::{TitleEvent, Words, title_bar, window_frame};
use rcubes::{Element, theme::space};

#[derive(Debug, Clone)]
enum Message {
    Title(TitleEvent),
    Resized(window::Id),
    Maximized(bool),
    Search(String),
}

#[derive(Default)]
struct App {
    maximized: bool,
    search: String,
}

/// For `iced::application(..).window(..)`: a window without the frame of the system.
fn window_settings() -> window::Settings {
    window::Settings {
        size: Size::new(900.0, 600.0),
        // A Mac keeps its three buttons, and the page goes up to the top below them.
        decorations: cfg!(target_os = "macos"),
        #[cfg(target_vendor = "apple")]
        platform_specific: window::settings::PlatformSpecific {
            title_hidden: true,
            titlebar_transparent: true,
            fullsize_content_view: true,
        },
        ..window::Settings::default()
    }
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Title(event) => {
                return window::latest().and_then(move |id| match event {
                    TitleEvent::Drag => window::drag(id),
                    TitleEvent::Menu => window::show_system_menu(id),
                    TitleEvent::Minimize => window::minimize(id, true),
                    TitleEvent::Maximize => window::toggle_maximize(id),
                    TitleEvent::Close => window::close(id),
                    TitleEvent::Resize(edge) => window::drag_resize(id, edge),
                    _ => Task::none(),
                });
            }
            Message::Resized(id) => return window::is_maximized(id).map(Message::Maximized),
            Message::Maximized(maximized) => self.maximized = maximized,
            Message::Search(search) => self.search = search,
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        window::resize_events().map(|(id, _)| Message::Resized(id))
    }

    fn view(&self) -> Element<'_, Message> {
        let words = Words {
            bar: "Window".into(),
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            close: "Close".into(),
        };
        let search = input::search("Search", &self.search, "Empty the search")
            .placeholder("Search")
            .on_input(Message::Search)
            .look(look::Field::in_bar());
        let bar = title_bar("Garden", words, Message::Title)
            .icon(Icon::Folder)
            .middle(iced::widget::container(search).width(200))
            .maximized(self.maximized);
        let page = iced::widget::container("Twelve beds, three of them empty.");
        let window = iced::widget::column![bar, page.padding(space::LARGE).height(Fill)];
        let window = window_frame(window, Message::Title).maximized(self.maximized);
        Window::new(window).into()
    }
}
```

The bar and the frame only say what is to happen, as a `TitleEvent`. Your program hands it on to iced, as `update` does here. Each event names its task in the documentation of the crate.

Wherever nothing can be pressed, the bar moves the window. A double click there maximizes it, and a right click asks for the menu of the system.

## Settings

| Call | What it does |
| --- | --- |
| `title_bar(title, words, on_event)` | Makes a `TitleBar`. `Words` are the names of the buttons in the language of your program. |
| `.icon(icon)` | A sign before the title |
| `.content(block)` | In place of the title, with all the room there is, such as [tabs](Tabs.md) |
| `.middle(block)` | In the middle of the window, as far as the other parts let it. Give it a width. `look::Field::in_bar()` makes a field low enough. |
| `.part(block)` | At the right, before the buttons. Call it once for each. |
| `.maximized(maximized)` | Whether the window has the whole screen. The button says "Restore" then. |
| `.double_click(control)` | What a double click on the bar does: a `Control` or nothing. Else it maximizes. The system does not tell what somebody has chosen there, so let them choose it in your settings. |
| `.controls(&left, &right)` | Which `Control`s stand at which side: `Minimize`, `Maximize`, `Close` |
| `.room(width)` | Free room at the left, for the buttons of the system on a Mac |
| `.look(look::TitleBar)` | Your own ground, buttons and distances, see [Look of your program](Look-of-your-program.md) |

| Call | What it does |
| --- | --- |
| `window_frame(content, on_event)` | Makes a `WindowFrame` round all of the window: a thin line, and edges and corners that change its size |
| `.maximized(maximized)` | A maximized window has neither line nor edges |
| `.fixed()` | Only the line, for a window whose size stays |
| `.look(look::WindowFrame)` | Your own line |

## Systems

| | Linux and Windows | Mac |
| --- | --- | --- |
| Buttons | three at the right, drawn by the bar | none, the window keeps those of the system |
| `room` | 0 | 78 |
| Edges | the frame changes the size | the window does it itself |
| Menu of the system | on Windows and Wayland, not on X11 | none |

These are the values without your own. iced does not say where somebody wants the buttons on Linux, so make that a setting of your program if it matters.

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | to the parts of the bar, and to the buttons: all three are one stop |
| Left, Right, Home, End | go through the buttons |
| Space, Enter | press one |

## Take care

- Your own bar is a choice, not a duty. The bar of the system does everything that people know from it.
- On Windows 11 the system shows layouts when the pointer rests on its own button to maximize. It does not do so on a drawn one. The Windows key with an arrow still works.
- On Linux a window without the frame of the system has no shadow. The line of `window_frame` tells it from the window behind it.
- `close` ends the window at once. Ask before that when something is not saved.
