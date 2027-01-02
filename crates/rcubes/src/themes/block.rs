//! The list, the editor and the questions.

use std::rc::Rc;

use iced_core::{Color, Length, alignment::Vertical, border};
use iced_widget::{Column, Row, Space, container};

use super::state::{Asks, Did, Editing, Event, Group, Kit, Known, Place, State};
use crate::Element;
use crate::float::{Popover, Tooltip};
use crate::icon::Icon;
use crate::input::{self, ColorWords, color_button, color_picker, field, icon_button};
use crate::layout::{self, Buttons, Entry, Settings, dialog, question};
use crate::list::{Keys, List};
use crate::notice::{Kind, Note, note};
use crate::text::shortened;
use crate::theme::{Density, Filled, Rgb, space};

/// So many themes show before the list scrolls.
const MOST_ROWS: usize = 10;
const SPOT: f32 = 14.0;
/// A column of the editor is at least so wide.
const COLUMN: f32 = 340.0;

/// The words of [`Themes`], in the language of the program.
#[derive(Debug, Clone)]
#[allow(missing_docs, reason = "each is the words that it is named after")]
pub struct Words {
    /// The marks of a theme in the list.
    pub light: String,
    pub dark: String,
    pub built_in: String,
    pub own: String,
    /// The buttons below the list. What is new is called so, too.
    pub new: String,
    pub new_name: String,
    pub duplicate: String,
    pub edit: String,
    pub delete: String,
    pub import: String,
    pub export: String,
    /// Why a theme cannot be changed, and why it cannot be deleted.
    pub only_duplicate: String,
    pub in_use: String,
    /// The questions, and their answers.
    pub delete_title: String,
    pub taken_title: String,
    pub replace: String,
    pub keep_both: String,
    pub cancel: String,
    /// The editor.
    pub theme: String,
    pub name: String,
    pub name_missing: String,
    pub system_accent: String,
    pub accent: String,
    pub reset: String,
    pub save: String,
    /// What kind of message it is that something cannot be read well, for whoever does not see its sign, and
    /// what it says before the names of the colours.
    pub warning: String,
    pub weak: String,
    /// What kind of message it is that a file was not taken.
    pub error: String,
    /// Those of the picker.
    pub color: ColorWords,
}

type Tell<'a, Message> = Rc<dyn Fn(Event) -> Message + 'a>;

/// The list of the themes with its buttons, or the editor while one is edited. See the [module](super).
///
/// It is as high as what is in it, so it stands in a `scrollable`. The questions come from
/// [`Themes::dialog`].
pub struct Themes<'a, Message> {
    label: String,
    words: Words,
    kit: &'a Kit,
    themes: &'a [Known],
    state: &'a State,
    tell: Tell<'a, Message>,
    sample: Option<Element<'a, Message>>,
    density: Density,
}

impl<'a, Message: Clone + 'a> Themes<'a, Message> {
    /// The label names the list. Each event goes to [`State::update`].
    pub fn new(
        label: impl Into<String>,
        words: Words,
        kit: &'a Kit,
        themes: &'a [Known],
        state: &'a State,
        on_event: impl Fn(Event) -> Message + 'a,
    ) -> Self {
        Self {
            label: label.into(),
            words,
            kit,
            themes,
            state,
            tell: Rc::new(on_event),
            sample: None,
            density: Density::default(),
        }
    }

    /// Something in the editor that shows colours which are not in sight else, such as a few lines of code.
    #[must_use]
    pub fn sample(mut self, sample: impl Into<Element<'a, Message>>) -> Self {
        self.sample = Some(sample.into());
        self
    }

    /// How high the rows and the controls are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    fn does(&self, did: Did) -> Message {
        (self.tell)(Event(did))
    }

    /// The question that is open, for [`layout::over`].
    pub fn dialog(&self) -> Option<Element<'a, Message>> {
        let words = &self.words;
        let stop = self.does(Did::Stop);
        let buttons = Buttons::new().density(self.density);
        let find = |key: &str| self.themes.iter().find(|known| known.key == key);
        let asks = match self.state.asks.as_ref()? {
            Asks::Delete(key) => {
                let yes = Some(self.does(Did::DeleteYes));
                let buttons = buttons
                    .danger(words.delete.clone(), yes)
                    .cancel(words.cancel.clone(), stop);
                question(words.delete_title.clone(), find(key)?.theme.name()).buttons(buttons)
            }
            Asks::Taken { key, new } => {
                // One that comes with the program stays.
                let own = find(key).is_some_and(|known| known.gives_way(new));
                let both = Some(self.does(Did::KeepBoth));
                let buttons = buttons.accept(words.keep_both.clone(), both);
                let buttons = if own {
                    buttons.other(words.replace.clone(), Some(self.does(Did::Replace)))
                } else {
                    buttons
                };
                let name = shortened(new.name().to_owned());
                dialog(words.taken_title.clone(), name)
                    .buttons(buttons.cancel(words.cancel.clone(), stop))
            }
        };
        Some(asks.density(self.density).into())
    }

    fn list(self) -> Element<'a, Message> {
        let Words { light, dark, .. } = self.words.clone();
        let (themes, kit) = (self.themes, self.kit);
        let chosen = self
            .state
            .chosen()
            .and_then(|key| themes.iter().find(|known| known.key == key));
        let marks = {
            let (built_in, own) = (self.words.built_in.clone(), self.words.own.clone());
            move |known: &Known| {
                let mode = if known.theme.dark { &dark } else { &light };
                let kind = if known.own { &own } else { &built_in };
                format!("{mode}, {kind}")
            }
        };
        let told = marks.clone();
        let tell = self.tell.clone();
        let keys = Keys::new(themes.len(), |row| themes[row].key.clone());
        let list = List::new(
            self.label.clone(),
            keys,
            &self.state.chosen,
            move |row| format!("{}, {}", themes[row].theme.name(), told(&themes[row])),
            move |row| {
                let known = &themes[row];
                let all = known.theme.fill(kit.slots, kit.accent);
                let spots = kit.tile.iter().filter_map(|token| all.get(token));
                let name = shortened(known.theme.name().to_owned()).width(Length::FillPortion(3));
                // Both get shorter where there is little room.
                let marks = shortened(marks(known)).width(Length::FillPortion(2));
                Row::new()
                    .push(Row::with_children(spots.map(spot)).spacing(space::TINY))
                    .push(name)
                    .push(marks)
                    .spacing(space::SMALL)
                    .align_y(Vertical::Center)
                    .into()
            },
        )
        .on_event(move |event| tell(Event(Did::List(event))))
        .single()
        .density(self.density);
        let rows = themes.len().clamp(1, MOST_ROWS) as f32;
        // With the room that the look of a list leaves above and below.
        let room = 2.0 * crate::look::List::usual(self.density).padding.0;
        let list = list.height(rows * self.density.row() + room);

        let does = |can: bool, did: Did| can.then(|| self.does(did));
        let words = &self.words;
        let any = chosen.is_some();
        let own = chosen.is_some_and(|known| known.own);
        let used = chosen.is_some_and(|known| known.used);
        let new = Did::New(words.new_name.clone());
        let buttons = [
            (&words.new, Icon::Add, does(true, new)),
            (&words.duplicate, Icon::Copy, does(any, Did::Duplicate)),
            (&words.edit, Icon::Edit, does(own, Did::Edit)),
            (&words.delete, Icon::Delete, does(own && !used, Did::Delete)),
            (&words.import, Icon::Import, does(true, Did::Import)),
            (&words.export, Icon::Export, does(any, Did::Export)),
        ];
        let buttons = buttons.map(|(words, icon, sends)| {
            let button = input::button(words.clone(), sends).icon(icon);
            button.density(self.density).into()
        });
        let buttons = Row::with_children(buttons).spacing(space::SMALL).wrap();
        let why = match chosen {
            Some(known) if !known.own => Some(&words.only_duplicate),
            Some(known) if known.used => Some(&words.in_use),
            _ => None,
        };
        let why = why.map(|why| shortened(why.clone()).cut(crate::text::Cut::Lines(3)));
        let wrong = self.wrong();
        Column::new()
            .push(list)
            .push(buttons)
            .push(why)
            .push(wrong)
            .spacing(space::SMALL)
            .into()
    }

    /// A colour with its name: the picker opens below it, and it goes back to what it was.
    fn color(
        &self,
        editing: &'a Editing,
        all: &Filled,
        place: Place,
        name: &str,
    ) -> Entry<'a, Message> {
        let theme = &editing.theme;
        let color = match place {
            Place::Accent => theme.accent.unwrap_or(self.kit.accent),
            // Only a colour with a slot comes here.
            Place::Token(token) => all.get(token).unwrap_or(self.kit.accent),
        };
        let picks = editing.picks.as_ref().filter(|(open, _)| *open == place);
        let sends = match picks {
            Some(_) => Did::PickEnd,
            None => Did::Pick(place, color),
        };
        let called = match place {
            Place::Accent => name.to_owned(),
            Place::Token(token) => self.called(token).unwrap_or_else(|| name.to_owned()),
        };
        let shows = color_button(
            called.clone(),
            color,
            color.to_string(),
            Some(self.does(sends)),
        );
        let panel = picks.map(|(_, picked)| {
            let tell = self.tell.clone();
            let picker = color_picker(self.words.color.clone(), picked)
                .density(self.density)
                .on_change(move |color| tell(Event(Did::Picked(color))));
            // Room for the ring round the focus.
            iced_widget::scrollable(container(picker).padding(space::TINY)).into()
        });
        let shows = shows.density(self.density);
        let shows = Popover::new(shows, called.clone(), panel, self.does(Did::PickEnd));
        let back = editing
            .goes_back(place)
            .then(|| self.does(Did::Reset(place)));
        let words = format!("{}: {called}", self.words.reset);
        let back = icon_button(Icon::Reset, words, back).density(self.density);
        let back = Tooltip::new(back, self.words.reset.clone());
        let both = Row::new().push(shows).push(back);
        Entry::content(name, both.spacing(space::TINY).align_y(Vertical::Center))
    }

    fn editor(mut self, editing: &'a Editing) -> Element<'a, Message> {
        let sample = self.sample.take();
        let this = &self;
        let (words, theme) = (&this.words, &editing.theme);
        let all = theme.fill(this.kit.slots, this.kit.accent);
        let is_named = !editing.name.trim().is_empty();
        let tell = this.tell.clone();
        let name = field(words.name.clone(), &editing.name)
            .on_input(move |name| tell(Event(Did::Name(name))))
            .error((!is_named).then(|| words.name_missing.clone()))
            .density(this.density);
        let system = theme.accent.is_none();
        let other = Did::Accent(system.then_some(this.kit.accent));
        let other = Some(this.does(other));
        let accent = input::switch(words.system_accent.clone(), system, other);
        let mut first = vec![Entry::field(name), Entry::tick(accent)];
        if !system {
            first.push(this.color(editing, &all, Place::Accent, &words.accent));
        }
        let has = |token: &str| all.get(token).is_some();
        let groups = this.kit.groups.iter().map(|group| {
            let colors = group.colors.iter().filter(|(token, _)| has(token));
            let colors =
                colors.map(|(token, name)| this.color(editing, &all, Place::Token(token), name));
            layout::Group::new(group.name.clone(), colors)
        });
        let first = layout::Group::new(words.theme.clone(), first);
        let page = Settings::new(std::iter::once(first).chain(groups))
            .density(this.density)
            .cards(COLUMN);
        let weak = this.weak(&all);
        let weak = weak.map(|weak| note(Kind::Warning, words.warning.clone(), weak));
        let wrong = this.wrong();
        let save = is_named.then(|| this.does(Did::Save));
        let buttons = Buttons::new()
            .density(this.density)
            .accept(words.save.clone(), save)
            .cancel(words.cancel.clone(), this.does(Did::Cancel));
        Column::new()
            .push(page)
            .push(sample)
            .push(weak)
            .push(wrong)
            .push(buttons)
            .spacing(space::MEDIUM)
            .into()
    }

    fn wrong(&self) -> Option<Note> {
        let wrong = self.state.wrong.as_ref()?;
        Some(note(Kind::Danger, self.words.error.clone(), wrong.clone()))
    }

    /// What a colour is called, with its group when another one has the same name.
    fn called(&self, token: &str) -> Option<String> {
        let colors = |group: &'a Group| group.colors.iter().map(move |color| (group, color));
        let all = || self.kit.groups.iter().flat_map(colors);
        let (group, (_, name)) = all().find(|(_, (known, _))| *known == token)?;
        let same = all().filter(|(_, (_, other))| other == name).count();
        Some(if same > 1 {
            format!("{}: {name}", group.name)
        } else {
            name.clone()
        })
    }

    /// Which colours are hard to read, and on what.
    fn weak(&self, all: &Filled) -> Option<String> {
        let name = |token: &str| self.called(token).unwrap_or_else(|| token.to_owned());
        let pairs = all.weak().into_iter();
        let pairs: Vec<_> = pairs
            .map(|faint| format!("{} / {}", name(faint.token), name(faint.ground)))
            .collect();
        (!pairs.is_empty()).then(|| format!("{} {}", self.words.weak, pairs.join(", ")))
    }
}

impl<'a, Message: Clone + 'a> From<Themes<'a, Message>> for Element<'a, Message> {
    fn from(themes: Themes<'a, Message>) -> Self {
        let (who, page) = (crate::focus::key(&themes.label), themes.state.page);
        let shown = match &themes.state.editing {
            Some(editing) => themes.editor(editing),
            None => themes.list(),
        };
        layout::pages(who, page, shown)
    }
}

/// A small square of a colour of a theme.
fn spot<'a, Message: 'a>(color: Rgb) -> Element<'a, Message> {
    container(Space::new())
        .width(SPOT)
        .height(SPOT)
        .style(move |theme: &iced_core::Theme| {
            let edge = crate::theme::Colors::of(theme).field_border();
            container::background(Color::from(color))
                .border(border::rounded(2.0).width(1.0).color(Color::from(edge)))
        })
        .into()
}
