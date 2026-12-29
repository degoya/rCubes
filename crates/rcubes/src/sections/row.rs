//! What stands in a section.

use iced_core::mouse::Interaction;
use iced_core::{
    Alignment, Clipboard, Event, Font, Layout, Length, Padding, Rectangle, Shell, Theme, Widget,
    mouse, text, widget::Tree, widget::tree,
};
use iced_widget::{Row as Line, container, mouse_area, space};

use crate::Element;
use crate::float::{Tooltip, is_press};
use crate::icon::{Glyph, icon};
use crate::input::icon_button;
use crate::layout::beside;
use crate::look;
use crate::text::{Cut, Size, reveal, shortened};
use crate::theme::Density;

/// A row in a [`Section`](super::Section): a place to go to, a mere label, or a fact.
#[derive(Debug, Clone)]
pub struct Row<Key, Message> {
    pub(super) key: Key,
    name: String,
    /// It is a fact, and this is what is true.
    value: Option<String>,
    icon: Option<Glyph>,
    note: Option<String>,
    cut: Option<Cut>,
    hint: String,
    inner: bool,
    pub(super) current: bool,
    /// Whether a press means something.
    pub(super) opens: bool,
    button: Option<(Glyph, String, Option<Message>)>,
}

impl<Message> Row<String, Message> {
    /// A fact: what it is about, and what is true. Its key is the label, so no two facts in a section may
    /// have the same one. What nobody knows is left out by the program.
    pub fn fact(label: impl Into<String>, value: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            value: Some(value.into()),
            opens: false,
            ..Self::new(label.clone(), label)
        }
    }
}

impl<Key, Message> Row<Key, Message> {
    /// A place with its name.
    pub fn new(key: Key, name: impl Into<String>) -> Self {
        Self {
            key,
            name: name.into(),
            value: None,
            icon: None,
            note: None,
            cut: None,
            hint: String::new(),
            inner: false,
            current: false,
            opens: true,
            button: None,
        }
    }

    /// A picture before the name.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<Glyph>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A few quiet words at the right, such as the free space.
    #[must_use]
    pub fn note(mut self, words: impl Into<String>) -> Self {
        self.note = Some(words.into());
        self
    }

    /// More about it, while the pointer is on it.
    #[must_use]
    pub fn hint(mut self, words: impl Into<String>) -> Self {
        self.hint = words.into();
        self
    }

    /// Where the name is shortened when it is too long, else at its end. The pointer shows all of it.
    #[must_use]
    pub fn cut(mut self, cut: Cut) -> Self {
        self.cut = Some(cut);
        self
    }

    /// It stands further to the right, below the row that it belongs to.
    #[must_use]
    pub fn inner(mut self) -> Self {
        self.inner = true;
        self
    }

    /// It is where the user is now. Several may be, when they mean the same place.
    #[must_use]
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// It only names what follows it, and a click does nothing.
    #[must_use]
    pub fn label(mut self) -> Self {
        self.opens = false;
        self
    }

    /// A small button at its end that shows only an icon. Without a message it does nothing, such as while
    /// its work is going on. A press on it never opens the row.
    #[must_use]
    pub fn button(
        mut self,
        icon: impl Into<Glyph>,
        name: impl Into<String>,
        on_press: Option<Message>,
    ) -> Self {
        self.button = Some((icon.into(), name.into(), on_press));
        self
    }

    /// Whether its words are quiet.
    fn is_label(&self) -> bool {
        !self.opens && self.value.is_none()
    }

    /// All its words, the name first.
    pub(super) fn words(&self) -> String {
        match self.value.as_ref().or(self.note.as_ref()) {
            Some(more) => format!("{}: {more}", self.name),
            None => self.name.clone(),
        }
    }

    pub(super) fn view<'a, R>(&self, acts: bool, look: &look::Sections) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: text::Renderer<Font = Font> + 'a,
    {
        let name = in_size(self.name.clone(), Size::Body, look.text, look.shaping);
        let sides = look.list.sides;
        if let Some(value) = &self.value {
            let value =
                in_size(value.clone(), Size::Body, look.text, look.shaping).cut(Cut::Middle);
            let value = Tooltip::whole(value).look(look.for_whole().clone());
            let name = Tooltip::whole(name.style(look.quiet_text()));
            let name = name.look(look.for_whole().clone());
            let line = beside(name.into(), value.into(), look.label, look.label_stays);
            return container(line).padding([0.0, sides]).into();
        }
        let quiet = self.is_label().then(|| look.quiet_text());
        let name: Element<'a, Message, R> = if look.clipped && self.cut.is_none() {
            let words = iced_widget::text(reveal(&self.name).into_owned());
            let words = words.wrapping(text::Wrapping::None).shaping(look.shaping);
            let words = match look.text {
                Some(size) => words.size(size),
                None => words,
            };
            let words = match quiet {
                Some(quiet) => words.style(quiet),
                None => words,
            };
            container(words).width(Length::Fill).clip(true).into()
        } else {
            let name = name.cut(self.cut.unwrap_or_default());
            let name = match quiet {
                Some(quiet) => name.style(quiet),
                None => name,
            };
            name.width(Length::Fill).into()
        };
        let tip = if self.cut.is_some() {
            look.for_whole()
        } else {
            &look.tip
        };
        let hinted = |content| Tooltip::new(content, self.hint.clone()).look(tip.clone());
        let name = if look.tip_on_name {
            hinted(name).into()
        } else {
            name
        };
        let picture = self.icon.map(|glyph| {
            let size = look.icon.0.unwrap_or(iced_core::Pixels(16.0));
            container(icon(glyph, size)).width(look.icon.1)
        });
        let note = self.note.clone().map(|words| {
            let words = in_size(words, Size::Note, look.note, look.shaping);
            words.style(look.quiet_text())
        });
        let words = Line::new()
            .align_y(Alignment::Center)
            .push(picture)
            .push(name)
            .push(note)
            .spacing(look.gap)
            .height(Length::Fill);
        let indent = if self.inner { look.indent } else { 0.0 };
        let button = self.button.clone();
        let right = if button.is_some() { look.gap } else { sides };
        let words = container(words).padding(Padding::ZERO.left(sides + indent).right(right));
        let words: Element<'a, Message, R> = if look.tip_on_name {
            words.into()
        } else {
            hinted(words.into()).into()
        };
        let button = button.map(|(glyph, name, on_press)| {
            let at_once = look.button_on_press.then(|| on_press.clone()).flatten();
            let button = icon_button(glyph, name.clone(), on_press).density(Density::Compact);
            let button = match &look.button {
                Some(look) => button.look(look.clone()),
                None => button,
            };
            let button = Element::new(Keeps {
                content: button.into(),
                at_once,
            });
            let button = Tooltip::new(button, name).look(look.tip.clone());
            Line::new().push(button).push(space().width(sides))
        });
        let line = Line::new()
            .push(words)
            .push(button)
            .align_y(Alignment::Center);
        if !self.opens || !acts {
            return line.into();
        }
        // no-keyboard: only the pointer, the list has the press and the keys
        mouse_area(line).interaction(Interaction::Pointer).into()
    }
}

/// A text in this size, or in the usual one.
pub(super) fn in_size<'a, R: text::Renderer>(
    words: String,
    usual: Size,
    exact: Option<iced_core::Pixels>,
    shaping: text::Shaping,
) -> crate::text::Shortened<'a, R> {
    let words = shortened(words).size(usual).shaping(shaping);
    match exact {
        Some(points) => words.points(points),
        None => words,
    }
}

/// Keeps a press and the pointer from what lies around a button, also while the button does nothing.
struct Keeps<'a, Message, Renderer> {
    content: Element<'a, Message, Renderer>,
    /// What the mouse does as soon as it goes down.
    at_once: Option<Message>,
}

impl<Message: Clone, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Keeps<'_, Message, Renderer>
{
    pass_on!(children, size, layout, operate, draw, overlay);

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> Interaction {
        let content = self.content.as_widget();
        let child = &tree.children[0];
        match content.mouse_interaction(child, layout, cursor, viewport, renderer) {
            Interaction::None if cursor.is_over(layout.bounds()) => Interaction::Idle,
            own => own,
        }
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let is_mouse = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        if is_mouse
            && cursor.is_over(layout.bounds())
            && let Some(message) = &self.at_once
        {
            // The button hears nothing of it, or it would act once more when it is let go.
            shell.publish(message.clone());
            shell.capture_event();
            return;
        }
        let content = self.content.as_widget_mut();
        let child = &mut tree.children[0];
        content.update(
            child, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if is_press(event) && cursor.is_over(layout.bounds()) {
            shell.capture_event();
        }
    }
}
