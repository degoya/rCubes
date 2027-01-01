# Chat

Messages of two sides below each other, and the field to write the next one: for people, or for an assistant whose answer arrives bit by bit. The program sends and receives; nothing here uses a network.

| Light | Dark |
| --- | --- |
| ![Two questions at the right and two answers at the left, the last one with "Writing …" below it. Under them stands a field with a button to stop and one to send](pictures/chat-light.png) | ![The same in dark colours](pictures/chat-dark.png) |

```rust
use iced::Task;
use iced::widget::column;
use iced::widget::text_editor::{Action, Content};
use rcubes::Element;
use rcubes::chat::{Chat, Entry, Post, Side};
use rcubes::list::Keys;

struct Said {
    side: Side,
    words: String,
}

struct App {
    talk: Vec<Said>,
    draft: Content,
    /// The last message is an answer that still arrives.
    answers: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(Action),
    Send,
    More(String),
    Stop,
}

fn view(app: &App) -> Element<'_, Message> {
    let keys = Keys::new(app.talk.len(), |at| at);
    let chat = Chat::new("Messages", keys, |at| {
        let Said { side, words } = &app.talk[at];
        let from = if *side == Side::Own { "You" } else { "Helper" };
        let post = Post::text(*side, from, words);
        if app.answers && at + 1 == app.talk.len() {
            post.grows("Writing …")
        } else {
            post
        }
    });
    let mut entry = Entry::new("Message", "Send", &app.draft).on_action(Message::Edit);
    if app.answers {
        entry = entry.on_cancel("Stop the answer", Message::Stop);
    } else {
        entry = entry.on_send(Message::Send);
    }
    column![chat.to_end("To the newest"), entry]
        .spacing(8)
        .into()
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    let empty = |side| Said {
        side,
        words: String::new(),
    };
    match message {
        Message::Edit(action) => app.draft.perform(action),
        Message::Send => {
            let words = app.draft.text().trim().to_owned();
            app.draft = Content::new();
            app.talk.extend([
                Said {
                    words,
                    ..empty(Side::Own)
                },
                empty(Side::Other),
            ]);
            app.answers = true;
            // Ask for the answer here, and send `More` for each part of it.
        }
        Message::More(words) => {
            if let Some(last) = app.talk.last_mut().filter(|_| app.answers) {
                last.words.push_str(&words);
            }
        }
        Message::Stop => app.answers = false,
    }
    Task::none()
}
```

## The messages

| Call | What it does |
| --- | --- |
| `Chat::new(label, keys, post)` | The messages, the oldest one first. `Keys` as in a [list](List.md) tell them apart, and `post` builds one. |
| `.to_end(words)` | A button that leads to the end, while somebody reads further up |
| `.empty(content)` | What stands there without messages |
| `.id(id)` | Another talk at this place needs another id, and begins at its end |
| `.width(Length)`, `.height(Length)` | All the room without a call |
| `.look(look::Chat)` | [Your own look](Look-of-your-program.md): the ground, the widest message, the distances |

Who is at the end stays at the end while more arrives. Who reads further up stays at the same line, also when older messages come in front of the first one. A message of one's own leads to the end.

| Call | What it does |
| --- | --- |
| `Post::text(side, from, words)` | Plain words. `Side::Own` stands at the right, `Side::Other` at the left. |
| `Post::new(side, from, words, content)` | Any content, with the words that a screen reader says for it |
| `.detail(words)` | Stands behind the name, such as the time |
| `.grows(words)` | More of it is to come, and these words say so |

### With formats, to mark and to copy

`chat::reading(side, label, &rich)` shows a [`Rich`](Text-editor.md) in a message, as high as its text. It needs the feature `rich`. Give its `Event::Act` to `rich.act(action)`, and each new version of a text that arrives to `rich.renew(document)`: what somebody has marked stays marked. Pictures and tables show as in the [text editor](Text-editor.md); it has no blocks of code with colours.

## The field

| Call | What it does |
| --- | --- |
| `Entry::new(label, send, &content)` | A [text area](Text-area.md) of one to eight lines, and a button with this name |
| `.on_action(message)` | What is sent when somebody writes. Without it the field is disabled. |
| `.on_send(message)` | What the button and Enter send, only when there are words |
| `.on_cancel(name, message)` | A button to stop an answer. Escape in the field does the same. |
| `.mentions(sign, names, on_choose, on_search)` | Proposes names, see [Mentions](Mentions.md) |
| `.area(change)` | Changes the text area itself, such as its placeholder |

## Keyboard

| Key | What happens |
| --- | --- |
| Tab | leads to the messages, to what can be used in them, to the button and to the field |
| Up, Down, Page Up, Page Down | scroll the messages |
| Home, End | lead to the first message and to the last one |
| Enter, in the field | sends |
| Shift+Enter, in the field | begins a new line |
| Escape, in the field | closes the list of names, or else stops the answer |

## Take care

- A screen reader hears a message of the other side once, when it does not grow any more: `access` tells it as `Role::Status`. Who sends no `.grows` for a part makes it hear each part.
- Only the messages in sight are built, so ten thousand cost as little as ten. The scroll bar takes the usual height for those that nobody has seen yet, and gets more exact on the way.
- Do not put a chat into a scrollable. It fills its room and scrolls by itself.
