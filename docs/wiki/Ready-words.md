# Ready words

The blocks have no words of their own: a program says them in its language. With the feature `words` it can take them ready made, in English, German, French and Spanish, also as in the United States, Austria, Switzerland and Mexico.

```toml
rcubes = { version = "0.11", features = ["words"] }
```

| Light | Dark |
| --- | --- |
| ![A field, a month and two buttons in German](pictures/words-german-light.png) | ![The same in dark colours](pictures/words-german-dark.png) |
| ![The same in Spanish](pictures/words-spanish-light.png) | ![The same in Spanish in dark colours](pictures/words-spanish-dark.png) |

```rust
use iced::widget::{column, row};
use rcubes::Element;
use rcubes::date::{self, Day};
use rcubes::focus::{Window, assign};
use rcubes::input::{self, EditMenu, Kind};
use rcubes::theme::space;
use rcubes::words::{Language, Word};

struct App {
    /// What somebody chose, else that of the system: `Language::of("fr-CA")`.
    language: Language,
    note: String,
    due: Option<Day>,
    /// From the clock of the program.
    today: Day,
}

#[derive(Debug, Clone)]
enum Message {
    Note(String),
    Due(Day),
    Save,
    Close,
}

fn view(app: &App) -> Element<'_, Message> {
    let language = app.language;
    // Letters for the keyboard that do not clash, whatever the language is.
    let words = [Word::Name, Word::Save, Word::Cancel].map(|word| language.say(word));
    let [name, save, cancel] = assign(&words).try_into().expect("three words");
    let due = language.say(Word::To);
    let page = column![
        input::field(name, &app.note).on_input(Message::Note),
        date::month(due, app.due, app.today, language)
            .first(language.first_weekday())
            .on_choose(Message::Due),
        row![
            input::button(save, Some(Message::Save)).kind(Kind::Main),
            input::button(cancel, Some(Message::Close)),
        ]
        .spacing(space::SMALL),
    ];
    // The menu for the right mouse button in every field.
    let menu = own_menu(language).keys(move |chord| chord.shown(|key| language.key(key)));
    Window::new(page.spacing(space::MEDIUM).padding(space::LARGE))
        .field_menu(&menu)
        .into()
}

fn update(app: &mut App, message: Message) {
    match message {
        Message::Note(note) => app.note = note,
        Message::Due(day) => app.due = Some(day),
        Message::Save | Message::Close => {}
    }
}
```

## What there is

`Language` has the words. `Language::of(tag)` finds it by a tag such as `de`, `fr-CA` or `en_US.UTF-8`, or by a list such as `it:de_AT:en`, of which it takes the first language that is there. It says `None` when there is none.

| Tag | Language | What differs |
| --- | --- | --- |
| `en` and all other English | `Language::English` | as in Britain |
| `en-US` | `Language::AmericanEnglish` | a few letters, days such as 03/24/2027, 12 hours, weeks from Sunday |
| `de` and all other German | `Language::German` | as in Germany |
| `de-AT` | `Language::AustrianGerman` | Jänner for Januar |
| `de-CH`, `de-LI` | `Language::SwissGerman` | ss for ß, numbers such as 1'500.25 |
| `fr` and all other French | `Language::French` | as in France |
| `es` and all other Spanish | `Language::Spanish` | as in Spain, numbers such as 1.500,25 |
| `es-MX`, `es-US`, `es-419`, `es-BZ`, `es-CU`, `es-DO`, `es-GT`, `es-HN`, `es-NI`, `es-PA`, `es-PE`, `es-PR`, `es-SV` | `Language::MexicanSpanish` | the words of Spain, numbers such as 1,500.25, 12 hours, weeks from Sunday |

The list of the countries with a decimal point is that of CLDR 48, the data that most systems use.

| Call | For |
| --- | --- |
| `language` itself | `date::month` and `calendar`, because it is their `Words` |
| `.say(word)` | a usual `Word` of a button, a field or a message, such as `Word::Close` or `Word::NothingFound` |
| `.edit_words()` | the menu of the text fields |
| `.drag_words()` | the sign at what is [dragged](Dragging.md) |
| `.key(name)` | the name of a key, such as Strg or Suppr: `chord.shown` with it |
| `.dates()`, `.times()`, `.separators()` | how days, times and numbers are written |
| `.first_weekday()` | the day that a week begins with: Monday as in Britain, Germany, France and Spain, or Sunday |
| `.month_name(day)`, `.weekday_name(weekday)` | the names alone |
| `.out_of(value, count)` | "3.5 of 5", for [stars](Stars.md), with two places behind the point at most |
| `.step_of(step, count)` | "Step 2 of 4", for a wizard |
| `.between(low, high)`, `.number_error(error)` | what is wrong with a number |
| `.title_words()` | the title bar |
| `.panel_words()` | floating panels |
| `.color_words()` | the area to choose a colour |
| `.data_words()` | the data tree |
| `.property_words()`, `.pair_words()` | properties, and names with values |
| `.chooser_words()` | the choice of columns |
| `.find_words()` | the find bar, with the feature `code` or `rich` |
| `.rich_words()`, `.rich_table_words()` | the tools of the text editor, with the feature `rich` |
| `.compare_words()` | the comparison, with the feature `compare` |
| `.print_words()` | the form to print, with the feature `print` |
| `.ribbon_words()`, `.arranger_words()` | the ribbon and its page, with the feature `ribbon` |

## Words of your own

Most of them are fields that a program changes afterwards:

```rust
/// The menu with another word for one entry.
fn own_menu(language: Language) -> EditMenu {
    let mut words = language.edit_words();
    if language == Language::German {
        words.paste = "Hier &einsetzen".to_owned();
    }
    EditMenu::new(words)
}
```

## Countries that differ

These get the right words, but not all of their days, times and numbers. A program for them asks the system, or takes `Separators`, `Dates` and `Times` of its own.

| Tag | What it gets | What is usual there, by CLDR 48 |
| --- | --- | --- |
| `en-ZA`, and English in countries of Europe with a decimal comma, such as `en-DE` | 1,500.25 | 1 500,25 in South Africa, 1.500,25 in Germany. **A field reads "1,500" as 1500, not as 1.5** |
| `en-CA` | 24/03/2027, 24 hours, weeks from Monday | 2027-03-24, 12 hours, weeks from Sunday. The numbers are right |
| `en-IN` | 24 hours, weeks from Monday | 12 hours, weeks from Sunday, and 12,34,567, which a field does not read |
| `en-AU`, `en-NZ` | 24 hours | 12 hours |
| `en-PH` | 24/03/2027 | 3/24/2027, 12 hours, weeks from Sunday |
| `fr-CH` | 1 500,25 and 24/03/2027 | 1'500,25, which a field does not read, and 24.03.2027 |
| `fr-CA` | 24/03/2027, 21:05, weeks from Monday | 2027-03-24, 21 h 05, weeks from Sunday. The numbers are right |
| `es-PA`, `es-PR` | 24/03/2027 | 03/24/2027 |
| `es-CU`, `es-419` | weeks from Sunday | weeks from Monday |
| Spanish in South America but Peru, and in Costa Rica | 24 hours | 12 hours, and in some countries weeks from Sunday |

## Take care

- `Word` has no letters for the keyboard, because they depend on what stands beside each other. `focus::assign` gives them, as in the example. The menu of the text fields has its letters.
- The formats are those that most people know. A program that asks the system for them takes those.
- German, French and Spanish speak to people politely, with Sie, vous and usted.
- No native speaker has read the French and the Spanish yet.
- More words may come with a new version, so a `match` on `Word` or `Language` needs a `_`.
