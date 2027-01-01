//! A bar of tools, across or upright. What has no room opens behind its last button.
//!
//! ```
//! # use rcubes::{Element, float::Entry, icon::Icon, input, toolbar::{Tool, toolbar}};
//! # #[derive(Clone)] enum Message { New, Save, SaveAll, Small }
//! # fn view<'a>(is_small: bool) -> Element<'a, Message> {
//! let save = input::icon_button(Icon::Save, "Save", Some(Message::Save));
//! let all = Entry::new("Save all", Some(Message::SaveAll));
//! toolbar("Tools", "More tools", [
//!     Tool::new(input::button("New", Some(Message::New)).icon(Icon::Add)).keys("Ctrl+N"),
//!     Tool::split(save, "Other ways to save", vec![all.into()]),
//!     Tool::line(),
//!     Tool::new(input::button("Small rows", Some(Message::Small)).on(is_small)),
//! ])
//! .into()
//! # }
//! ```

use std::rc::Rc;

use iced_core::text::Renderer;
use iced_core::{Color, Font, Theme};
use iced_widget::{Space, container};

use crate::Element;
use crate::bar::{self, Act, Behind, Face, Items, Line, One, about, more_name, names};
use crate::float::{Entry, Item, Menu, Tooltip};
use crate::focus::{Marked, Stop};
use crate::icon::{Icon, Pictures};
use crate::input::{Button, icon_button, split_button};
use crate::look;
use crate::theme::{Colors, Density, Role, space};

/// The usual size of an icon.
const ICON: f32 = 16.0;
/// Where a line stands, along the bar.
const LINE: f32 = 9.0;

/// One thing in a [`toolbar`].
#[derive(Debug, Clone)]
pub struct Tool<Message>(Kind<Message>);

#[derive(Debug, Clone)]
enum Kind<Message> {
    Button(Box<Pressed<Message>>),
    Line,
}

#[derive(Debug, Clone)]
struct Pressed<Message> {
    button: Button<Message>,
    keys: String,
    hint: Option<String>,
    opens: Option<Opens<Message>>,
    about: Vec<Item<Message>>,
}

#[derive(Debug, Clone)]
struct Opens<Message> {
    items: Vec<Item<Message>>,
    /// The name of the arrow, where the button does something, too.
    split: Option<String>,
}

impl<Message> Tool<Message> {
    /// A [`button`](crate::input::button) or an [`icon_button`], which
    /// may be [`on`](Button::on). The bar sets its height.
    pub fn new(button: Button<Message>) -> Self {
        Self::with(button, None)
    }

    /// The whole button opens a menu. Its own message counts for nothing; without any entry that can
    /// be used it is disabled.
    pub fn menu(button: Button<Message>, items: Vec<Item<Message>>) -> Self {
        Self::with(button, Some(Opens { items, split: None }))
    }

    /// The button does the usual thing at once, and an arrow behind it opens the others. `more` names
    /// the arrow.
    pub fn split(
        button: Button<Message>,
        more: impl Into<String>,
        items: Vec<Item<Message>>,
    ) -> Self {
        let split = Some(more.into());
        Self::with(button, Some(Opens { items, split }))
    }

    /// Separates those before it from those behind it.
    pub fn line() -> Self {
        Self(Kind::Line)
    }

    fn with(button: Button<Message>, opens: Option<Opens<Message>>) -> Self {
        Self(Kind::Button(Box::new(Pressed {
            button,
            keys: String::new(),
            hint: None,
            opens,
            about: Vec::new(),
        })))
    }

    /// The keys that do the same, in words. They stand in the hint and in the menu.
    #[must_use]
    pub fn keys(mut self, words: impl Into<String>) -> Self {
        if let Kind::Button(tool) = &mut self.0 {
            tool.keys = words.into();
        }
        self
    }

    /// These words in its hint, instead of its name and its [`keys`](Self::keys).
    #[must_use]
    pub fn hint(mut self, words: impl Into<String>) -> Self {
        if let Kind::Button(tool) = &mut self.0 {
            tool.hint = Some(words.into());
        }
        self
    }

    /// A menu about this tool, such as "Remove", which stands at the pointer: with a right click, a finger
    /// that rests and the menu key. Without one, that of the [bar](toolbar) opens. While the tool stands
    /// in the menu of the last button, there is none.
    #[must_use]
    pub fn context(mut self, items: Vec<Item<Message>>) -> Self {
        if let Kind::Button(tool) = &mut self.0 {
            tool.about = items;
        }
        self
    }

    fn label(&self) -> &str {
        match &self.0 {
            Kind::Button(tool) => tool.button.told().shows.map_or_else(
                || tool.button.told().label.text.as_str(),
                |(_, label)| label.as_str(),
            ),
            Kind::Line => "",
        }
    }
}

impl<Message> From<Button<Message>> for Tool<Message> {
    fn from(button: Button<Message>) -> Self {
        Self::new(button)
    }
}

/// Tools beside or below each other, made by [`toolbar`].
#[derive(Debug, Clone)]
pub struct Toolbar<Message> {
    label: String,
    more: String,
    tools: Vec<Tool<Message>>,
    apart: Vec<Tool<Message>>,
    upright: bool,
    framed: bool,
    density: Density,
    icon: f32,
    look: Option<look::Toolbar>,
}

/// Tools in a line, each with its name in a hint when only its icon shows. Those without room stand in
/// the menu of a last button, in their order and with their names, states and submenus. `more` is what
/// that button is called.
///
/// All of it is one stop for Tab. The arrows go from tool to tool, Home and End to the ends. The bar
/// keeps itself which menu is open. For a menu of the bar itself put it into
/// [`Menu::context`](crate::float::Menu::context): that also hears the menu key.
///
/// Nobody sees the label. It names the bar for whoever cannot see it.
pub fn toolbar<Message>(
    label: impl Into<String>,
    more: impl Into<String>,
    tools: impl IntoIterator<Item = Tool<Message>>,
) -> Toolbar<Message> {
    Toolbar {
        label: label.into(),
        more: more.into(),
        tools: tools.into_iter().collect(),
        apart: Vec::new(),
        upright: false,
        framed: false,
        density: Density::default(),
        icon: ICON,
        look: None,
    }
}

/// How many of the first tools of a bar show, when each is so long and the last button is `more` long: all
/// when they fit, else as many as leave room for that button. The order never changes for a shorter one.
///
/// The bar asks this itself. It is here for a program that wants to know it, too.
pub fn room_for(lengths: &[f32], more: f32, spacing: f32, room: f32) -> usize {
    bar::room_for(lengths, more, spacing, room)
}

impl<Message> Toolbar<Message> {
    /// These stand at the far end, and stay while others go into the menu. The bar takes all the room
    /// there is then.
    #[must_use]
    pub fn apart(mut self, tools: impl IntoIterator<Item = Tool<Message>>) -> Self {
        self.apart = tools.into_iter().collect();
        self
    }

    /// From the top to the bottom.
    #[must_use]
    pub fn upright(mut self) -> Self {
        self.upright = true;
        self
    }

    /// Each tool has an edge, else only under the pointer and when it is on.
    #[must_use]
    pub fn framed(mut self) -> Self {
        self.framed = true;
        self
    }

    /// How high the tools are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The size of the icons, such as 16, 24, 32 or 48. Larger ones make the tools higher.
    #[must_use]
    pub fn icon_size(mut self, size: impl Into<iced_core::Pixels>) -> Self {
        self.icon = size.into().0;
        self
    }

    /// Makes the [pictures](Button::picture) of its tools, in the bar and in its menus. In the bar they
    /// are as large as its icons, so 48 dots in a bar with [`icon_size(48)`](Self::icon_size). Say
    /// everything else about the bar before.
    pub fn pictures<'a, R>(self, pictures: Pictures<'a, R>) -> Pictured<'a, Message, R> {
        Pictured {
            bar: self,
            pictures,
        }
    }

    /// Draws it as the program does, instead of its [`density`](Self::density), its
    /// [`icon_size`](Self::icon_size) and its [frames](Self::framed). A button with a look of its own
    /// keeps that.
    #[must_use]
    pub fn look(mut self, look: look::Toolbar) -> Self {
        self.look = Some(look);
        self
    }
}

/// A [`Toolbar`] with the pictures of the program, made by [`Toolbar::pictures`].
#[derive(Debug, Clone)]
pub struct Pictured<'a, Message, Renderer = iced_widget::Renderer> {
    bar: Toolbar<Message>,
    pictures: Pictures<'a, Renderer>,
}

/// How all tools of a bar are drawn.
struct Shape<'a, R> {
    framed: bool,
    density: Density,
    icon: f32,
    upright: bool,
    look: Option<look::Toolbar>,
    pictures: Option<Pictures<'a, R>>,
}

impl<'a, R: Renderer<Font = Font> + 'a> Shape<'a, R> {
    fn tip(&self) -> look::Tooltip {
        let tip = self.look.as_ref().map(|look| look.tip.clone());
        tip.unwrap_or_default()
    }

    fn hinted<Message>(
        &self,
        stop: Stop<'a, Act<Message>, R>,
        words: Option<String>,
    ) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
    {
        let Some(words) = words else {
            return stop.into();
        };
        let tip = Tooltip::new(stop, words).look(self.tip());
        if self.upright { tip.beside() } else { tip }.into()
    }

    fn hung<Message>(
        &self,
        face: Face<'a, Message, R>,
        label: &str,
        items: Option<Items<Message>>,
    ) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
    {
        self.drawn(Menu::new(face, label, items, Act::Close))
    }

    fn drawn<Message>(&self, menu: Menu<'a, Act<Message>, R>) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
    {
        let menu = menu.maybe_pictures(self.pictures.clone());
        match self.look.as_ref().and_then(|look| look.menu.clone()) {
            Some(look) => menu.look(look),
            None => menu.density(self.density),
        }
        .into()
    }

    fn dress<Message>(&self, button: Button<Message>) -> Button<Message> {
        let is_on = button.told().on == Some(true);
        let button = button.in_bar(self.framed, self.icon, self.density);
        match &self.look {
            Some(look) => button.look_or(|| if is_on { &look.on } else { &look.one }.clone()),
            None => button,
        }
    }

    /// The button behind which all is that has no room.
    fn more<Message>(
        &self,
        words: &str,
        Behind { items, on, .. }: Behind<Message>,
    ) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
    {
        let opens = Act::Open(more_name());
        let sign = self
            .look
            .as_ref()
            .map_or(Icon::More.into(), |look| look.more);
        let is_open = items.is_some();
        let button = icon_button(sign, words, Some(opens.clone()));
        let button = if on || is_open {
            button.on(true)
        } else {
            button
        };
        let last = self.look.as_ref().and_then(|look| look.last.clone());
        let button = match last {
            Some(last) => button.look(last),
            None => button,
        };
        let mut stop = self
            .dress(button)
            .stop()
            .opens(Some(opens))
            .expanded(is_open);
        stop.info.state.checked = None;
        self.hung(self.hinted(stop, Some(words.to_owned())), words, items)
    }

    fn tool<Message>(
        &self,
        name: u64,
        tool: &Pressed<Message>,
        is_open: bool,
    ) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
    {
        let Pressed {
            button,
            keys,
            hint,
            opens,
            about: _,
        } = tool;
        let (told, opens) = (button.told(), opens.as_ref());
        let label = told.label.text.clone();
        let hint = hint.clone().or_else(|| match (told.alone, keys.as_str()) {
            (true, "") => Some(label.clone()),
            (false, "") => None,
            _ => Some(format!("{label} ({keys})")),
        });
        let opening = opens.filter(|opens| has_any(&opens.items));
        let on_open = opening.map(|_| Act::Open(name));
        let items = opening.filter(|_| is_open).map(|opens| said(&opens.items));
        let button = self.dress(button.clone().map(Act::Say));
        let Some(opens) = opens else {
            let stop = button.stop_with(self.pictures.as_ref());
            let stop = if keys.is_empty() {
                stop
            } else {
                stop.keys(keys.clone())
            };
            return self.hinted(stop, hint);
        };
        if let Some(more) = &opens.split {
            let split = split_button(button.hinted(hint), more.clone(), on_open).open(is_open);
            let look = self.look.as_ref().and_then(|look| look.split.clone());
            let split = match look {
                Some(look) => split.look(look),
                None => split,
            };
            return self.hung(split.shown(self.pictures.as_ref()), more, items);
        }
        let button = button.pressing(on_open.clone()).opening();
        let button = if is_open { button.on(true) } else { button };
        let mut stop = button
            .stop_with(self.pictures.as_ref())
            .opens(on_open)
            .expanded(is_open);
        if is_open {
            stop.info.state.checked = None;
        }
        self.hung(self.hinted(stop, hint), &label, items)
    }

    /// With the menu about it, where it has one.
    fn about<Message>(
        &self,
        face: Face<'a, Message, R>,
        name: u64,
        (tool, is_open): (&Pressed<Message>, bool),
    ) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
    {
        if !has_any(&tool.about) {
            return face;
        }
        let label = tool.button.told().label.text.as_str();
        let items = is_open.then(|| said(&tool.about));
        let opens = Act::Open(about(name));
        self.drawn(Menu::context(face, label, items, opens, Act::Close))
    }

    fn line<Message>(&self) -> Face<'a, Message, R>
    where
        Message: 'a,
    {
        let usual = self.density.control().max(self.icon + 2.0 * space::TINY);
        let (room, high, paint) = match &self.look {
            Some(look) => (look.line.0, look.line.1, Some(look.line_color.clone())),
            None => (LINE, usual - 2.0 * space::TINY, None),
        };
        let line = container(Space::new()).style(move |theme: &Theme| {
            let color = match &paint {
                Some(paint) => paint.style(theme, ()),
                None => Color::from(Colors::of(theme).get(Role::Border)),
            };
            container::background(color)
        });
        if self.upright {
            container(line.width(high).height(1)).center_y(room).into()
        } else {
            container(line.width(1).height(high)).center_x(room).into()
        }
    }
}

/// Whether there is something in it that can be used.
fn has_any<Message>(items: &[Item<Message>]) -> bool {
    items.iter().any(Item::is_usable)
}

/// The same entries, whose messages go through the bar.
fn said<Message: Clone>(items: &[Item<Message>]) -> Items<Message> {
    let items = items.iter().cloned();
    items
        .map(|item| item.map(&|message, _| Act::Say(message)))
        .collect()
}

/// What stands for a button in a menu.
fn entry<Message>(
    button: &Button<Message>,
    keys: &str,
    message: Option<Message>,
) -> Entry<Act<Message>>
where
    Message: Clone,
{
    let told = button.told();
    let label = match told.shows {
        Some((_, label)) => Marked::from(format!("{label}: {}", told.label.text)),
        None => told.label.clone(),
    };
    let mut entry = Entry::marked(label, message.map(Act::Say)).shortcut(keys);
    if let Some(icon) = told.icon {
        entry = entry.icon(icon);
    }
    if let Some(number) = told.picture {
        entry = entry.picture(number);
    }
    if let Some((color, _)) = told.shows {
        entry = entry.swatch(Color::from(*color));
    }
    match told.on {
        // Several can be on, so this is no list of values.
        Some(on) => entry.checked(on).acts(),
        None => entry,
    }
}

/// A tool as entries of the menu.
fn entries<Message: Clone>(tool: &Tool<Message>) -> Items<Message> {
    let Kind::Button(tool) = &tool.0 else {
        return vec![Item::Line];
    };
    let Pressed {
        button,
        keys,
        opens,
        ..
    } = &**tool;
    let Some(opens) = opens else {
        return vec![entry(button, keys, button.message().cloned()).into()];
    };
    if let Some(more) = &opens.split {
        let acts = entry(button, keys, button.message().cloned());
        let more = Entry::submenu("", said(&opens.items)).called(more.clone().into());
        return vec![acts.into(), more.into()];
    }
    let own = entry(button, "", None);
    let mut all = Entry::submenu("", said(&opens.items)).called(own.label.clone());
    if let Some(icon) = button.told().icon {
        all = all.icon(icon);
    }
    if let Some(number) = button.told().picture {
        all = all.picture(number);
    }
    vec![all.into()]
}

impl<'a, Message, R> From<Toolbar<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(toolbar: Toolbar<Message>) -> Self {
        toolbar.shown(None)
    }
}

impl<'a, Message, R> From<Pictured<'a, Message, R>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(Pictured { bar, pictures }: Pictured<'a, Message, R>) -> Self {
        bar.shown(Some(pictures))
    }
}

impl<Message> Toolbar<Message> {
    fn shown<'a, R>(self, pictures: Option<Pictures<'a, R>>) -> Element<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let Self {
            label,
            more,
            tools,
            apart,
            upright,
            framed,
            density,
            icon,
            look,
        } = self;
        let spacing = look.as_ref().map_or(space::TINY, |look| look.spacing);
        let shape = Shape {
            framed,
            density,
            icon,
            upright,
            look,
            pictures,
        };
        let shape = Rc::new(shape);
        let last = apart.len();
        let tools: Vec<_> = tools.into_iter().chain(apart).collect();
        let names = names(tools.iter().map(Tool::label));
        let ones = tools.into_iter().zip(names).map(|(tool, name)| {
            let (is_line, enabled, on) = match &tool.0 {
                Kind::Button(tool) => {
                    let told = tool.button.told();
                    let opens = tool
                        .opens
                        .as_ref()
                        .is_some_and(|opens| has_any(&opens.items));
                    (false, told.enabled || opens, told.on == Some(true))
                }
                Kind::Line => (true, false, false),
            };
            let (own, shape) = (tool.clone(), Rc::clone(&shape));
            One {
                name,
                is_line,
                enabled,
                on,
                lit: false,
                hover: None,
                dot: None,
                make: Box::new(move |now| match &own.0 {
                    Kind::Button(tool) => {
                        let face = shape.tool(name, tool, now.open);
                        shape.about(face, name, (tool, now.about))
                    }
                    Kind::Line => shape.line(),
                }),
                goal: None,
                items: Box::new(move || entries(&tool)),
            }
        });
        let ones = ones.collect();
        let more = Box::new(move |behind| shape.more(&more, behind));
        Element::new(Line::new(label, ones, last, more, (upright, spacing)))
    }
}

#[cfg(test)]
mod tests;
