# Mentions

Names that a text field, a text area or the text editor proposes while somebody writes, after a sign such as `@`. The program says which sign and which names.

| Light | Dark |
| --- | --- |
| ![A note with "@an" at its end. A list below it shows three names with their departments, and the second one is lit](pictures/mentions-light.png) | ![The same in dark colours](pictures/mentions-dark.png) |

```rust
use iced::Task;
use iced::widget::text_editor::{Action, Content};
use rcubes::Element;
use rcubes::float::{Mention, Mentions, Suggestions};
use rcubes::input::text_area;

struct App {
    people: Vec<Mention>,
    note: Content,
    /// The keys of those who are to hear of it.
    told: Vec<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Note(Action),
    Mentioned(Mention),
}

fn view(app: &App) -> Element<'_, Message> {
    let note = text_area("Note", &app.note).on_action(Message::Note);
    Mentions::area(note, '@', Suggestions::of(&app.people))
        .on_choose(Message::Mentioned)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Note(action) => app.note.perform(action),
        Message::Mentioned(person) => app.told.push(person.key),
    }
    Task::none()
}
```

## Where it works

| Call | What a mention is there |
| --- | --- |
| `Mentions::new(field, sign, names)` | Text in a [text field](Text-field.md). `.on_choose` says who is meant. |
| `Mentions::area(area, sign, names)` | Text in a [text area](Text-area.md), as above |
| `Mentions::editor(editor, sign, names)` | One piece in the [text editor](Text-editor.md), which knows its key. It needs the feature `rich`. |

The names are `Suggestions`, as for a [field with suggestions](Suggestions.md): `Suggestions::of(names)` finds them itself, `Suggestions::to(typed, names)` shows what your program found. A `Mention::new(key, name)` has a `.detail(words)` that tells it from others.

| Call | What it does |
| --- | --- |
| `.on_choose(message)` | Hears of each `Mention` that was taken |
| `.on_search(message)` | Hears what was typed behind the sign, to ask a server. Until the answer is there, those names stay that still fit. |
| `.density(Density)` | The height of the names |
| `.look(look::Combo)` | Your own style, see [Look of your program](Look-of-your-program.md) |

## In the text editor

The caret goes over a mention, a click stands beside it, a double click selects it, and Backspace or Delete takes all of it. Undo brings it back, and what is copied within your program is still a mention.

| Call | What it does |
| --- | --- |
| `rich.document().mentions()` | All in the text, each a `Mentioned` with its `key`, its `words`, its `block` and its `place` |
| `mentions::key_of(target)` in `rich::doc` | Who is meant, when somebody follows a mention with Ctrl and a click: it comes as `Event::Follow` like a link. `None` for a real link. |
| `with_mentions(html, pictures)` in `rich::doc::html_in` | Reads the HTML of your own program with its mentions. `from_html` and `with_pictures` make them words, so that a foreign text mentions nobody. |

## Keyboard

| Key | What happens |
| --- | --- |
| The sign, letters | open the list and look for a name, also for its second word and for the detail |
| Down, Up | go through the names |
| Enter, Tab | take the name that is lit, which is the first one until somebody goes on. Nothing is sent and no line begins. |
| Escape | closes only the list. It stays closed for this sign. |

## Take care

- The sign opens the list only at the beginning of a word, so a mail address opens none. Where nothing fits there is no list, and Enter belongs to the field.
- While an input method has its own list open, this one waits.
- In a field and in a text area somebody can change the name later. Look at the text once more before you tell anybody.
- `.to_html()` writes a mention as a link with the target `mention:` and its key. Markdown gets the same, but reading Markdown makes it words.
- Two mentions of the same key right beside each other, without a blank, are one.
- A text that a password hides gets no list.
