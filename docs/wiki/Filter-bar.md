# Filter bar

What a list is filtered by, each filter to be taken away by itself.

| Light | Dark |
| --- | --- |
| ![The chips "Kind: picture" and "Since last week", each with a cross, and a button "Remove all"](pictures/filters-light.png) | ![The same in dark colours](pictures/filters-dark.png) |

```rust
use iced::Task;
use rcubes::Element;
use rcubes::chips::Chip;
use rcubes::filter::Filters;

struct App {
    filters: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Remove(usize),
    Clear,
}

fn view(app: &App) -> Element<'_, Message> {
    let chips: Vec<_> = app.filters.iter().map(Chip::new).collect();
    Filters::new("Filters", chips, "Remove", Message::Remove)
        .clear("Remove all", Message::Clear)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Remove(at) => drop(app.filters.remove(at)),
        Message::Clear => app.filters.clear(),
    }
    Task::none()
}
```

The bar only shows what is set. The program filters. Without a filter the bar takes no room, so it can always be there.

## Settings

| Call | What it does |
| --- | --- |
| `Filters::new(label, filters, cross, on_remove)` | The label names the bar for tools that read the window, and `cross` names what takes one filter away. The message hears the number of the filter. A filter is a `Chip`, see [Chips](Chips.md). |
| `.clear(words, message)` | A button behind them that takes all away |
| `.on_open(message)` | A filter can be opened to change it. The message hears its number. |
| `.id(id)` | Keeps it the same control when its label changes, and lets an operation find it |
| `.look(look::Chips)` | Your own style of the chips, see [Look of your program](Look-of-your-program.md) |

## Keyboard

The bar is one stop, and its button is another one.

| Key | What happens |
| --- | --- |
| Left, Right, Home, End | go through the filters |
| Delete, Backspace | take one away; the keyboard stays on the one behind it, else on the last one |
| Enter, F2, or a double click | open one, with `.on_open` |

## Take care

- Say in each filter what it is about: "Kind: picture" and not only "Picture".
- When the filters leave nothing of a list, say so and offer to take them away, see [empty view](Empty-view-count-and-fold.md).
- When none is left, Tab goes on from where the bar was.
