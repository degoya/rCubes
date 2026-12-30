# Link

A link leads somewhere: to an address, a page, a help text. It stands alone or in the middle of a text.

| Light | Dark |
| --- | --- |
| ![A sentence with a link in it and a link below, in light colours](pictures/link-light.png) | ![The same in dark colours](pictures/link-dark.png) |

```rust
use iced::widget::column;
use rcubes::Element;
use rcubes::input::{self, link};
use rcubes::theme::space;

#[derive(Debug, Clone, PartialEq)]
enum Message {
    /// The program looks at the address and opens it.
    Address(&'static str),
    Help,
}

fn view((): &()) -> Element<'_, Message> {
    let terms = link("terms of use", Some(Message::Address("https://example.org")));
    column![
        // The pieces follow each other as they are, with their own spaces.
        input::linked_text(["Before you go on, please read the ".into(), terms.into(), ".".into()]),
        link("Open the help", Some(Message::Help)),
    ]
    .spacing(space::SMALL)
    .into()
}
```

The text breaks into lines as one text, and a link goes over to the next line with it. It has the colour of the text round it.

## Settings

| Call | What it does |
| --- | --- |
| `link(words, message)` | A `Link`. `None` as the message disables it: pale words above a dotted line. |
| `.id(Id)` | Names a `Link` for `focus` of iced |
| `.look(look::Button)` | Draws a link that stands alone as your program does, see [Look of your program](Look-of-your-program.md) |
| `linked_text(parts)` | A `LinkedText`. Each `Part` is a text or a link, and `into` makes one from either. |
| `.size(size)` | The size of a `LinkedText`, else that of your program |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab, Shift+Tab | go to the next and the previous link |
| Enter, Space | press it |

## Take care

- A link only says that it was pressed. Whether an address is safe, and what opens it, is up to your program. Look at addresses that come from outside before you open them.
- What changes something is a [button](Buttons.md), not a link.
- The words say where the link leads: "the terms of use", not "here".
- In another language the link stands at another place of the sentence. Give your translators the whole sentence, and make the parts from what they wrote.
- A link has no letter for Alt, because its words are underlined already.
