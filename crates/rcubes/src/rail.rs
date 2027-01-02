//! The places of a program below each other at the edge of its window.
//!
//! ```
//! # use rcubes::{Element, icon::Icon, rail::{Place, rail}};
//! # #[derive(Clone, PartialEq)] enum Page { Files, Search, Settings }
//! # #[derive(Clone)] enum Message { Go(Page) }
//! # fn view<'a>(page: &Page, found: bool) -> Element<'a, Message> {
//! let place = |icon, name, to: Page| {
//!     let is_here = *page == to;
//!     Place::new(icon, name, Some(Message::Go(to))).chosen(is_here)
//! };
//! rail("Pages", "More pages", [
//!     place(Icon::Folder, "Files", Page::Files),
//!     place(Icon::Search, "Search", Page::Search).dot(found.then_some("new results")),
//! ])
//! .apart([place(Icon::Settings, "Settings", Page::Settings)])
//! .into()
//! # }
//! ```

use std::rc::Rc;

use iced_core::layout::Limits;
use iced_core::text::{Alignment, Renderer, Wrapping};
use iced_core::{Font, Length, Point, Size, Theme, border};
use iced_widget::{Column, Row, Space, container};

use crate::Element;
use crate::bar::{
    self, Act, Behind, Does, Face, Goal, Held, Items, Line, Now, One, more_name, names,
};
use crate::float::{Entry, Item, Menu, Tooltip};
use crate::focus::Stop;
use crate::icon::{self, Glyph};
use crate::layout::Placed;
use crate::list::Hand;
use crate::look::{self, Focus};
use crate::theme::Density;

/// One place in a [`rail`].
#[derive(Debug, Clone)]
pub struct Place<Message> {
    name: String,
    icon: Glyph,
    on_press: Option<Message>,
    chosen: bool,
    marked: bool,
    dot: Option<String>,
    keys: String,
    hint: Option<String>,
    menu: Option<Own<Message>>,
    menu_lit: Option<Vec<usize>>,
    menu_on_lit: Option<Says<[usize], Message>>,
    put: Option<Message>,
    aim: Option<(Message, Message)>,
    aimed: bool,
    /// Whether the program has the keyboard on it, when it has the keyboard at all.
    lit: Option<bool>,
    hover: Option<(Message, Message)>,
}

/// The menu of a right click.
#[derive(Debug, Clone)]
struct Own<Message> {
    label: String,
    items: Option<Vec<Item<Message>>>,
    on_open: Message,
    on_close: Message,
}

/// A function of the program.
struct Says<In: ?Sized, Message>(Rc<dyn Fn(&In) -> Message>);

impl<In: ?Sized, Message> Clone for Says<In, Message> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<In: ?Sized, Message> std::fmt::Debug for Says<In, Message> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a function")
    }
}

/// What happens with the menu of the last button, see [`Rail::leads_more`]. The places count from 0 in the
/// order of the rail, those of [`Rail::apart`] behind all others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum More {
    /// These places have no room now and are in the menu, in this order. It comes at first, also
    /// with none, and when that changes.
    Hides(Vec<usize>),
    /// Somebody opened or closed it with the pointer, or it has nothing to show any more.
    Open(bool),
    /// The pointer went to this place in the open menu, or to none.
    Lit(Option<usize>),
}

impl<Message> Place<Message> {
    /// Leads there with a press. Without a message it is disabled.
    pub fn new(icon: impl Into<Glyph>, name: impl Into<String>, on_press: Option<Message>) -> Self {
        Self {
            name: name.into(),
            icon: icon.into(),
            on_press,
            chosen: false,
            marked: false,
            dot: None,
            keys: String::new(),
            hint: None,
            menu: None,
            menu_lit: None,
            menu_on_lit: None,
            put: None,
            aim: None,
            aimed: false,
            lit: None,
            hover: None,
        }
    }

    /// Takes what is in the hand of the rail, see [`Rail::takes`], and says this when it is put here. Give
    /// it only to a place that can take what is on its way now. A disabled place takes nothing, and
    /// neither does one that has no room and is in the menu.
    #[must_use]
    pub fn on_put(mut self, put: Message) -> Self {
        self.put = Some(put);
        self
    }

    /// Says when something comes over this place that it [takes](Self::on_put), and when that leaves it
    /// again, for words at the pointer or to show the place itself. Once it is put here nothing leaves.
    #[must_use]
    pub fn on_aim(mut self, over: Message, left: Message) -> Self {
        self.aim = Some((over, left));
        self
    }

    /// Whether something that the program itself drags is over this place and can be put here. It looks as
    /// one that [takes](Self::on_put) what is in the hand of the rail, and needs none of that. Say it with
    /// [`on_hover`](Self::on_hover).
    #[must_use]
    pub fn aimed(mut self, aimed: bool) -> Self {
        self.aimed = aimed;
        self
    }

    /// Says when the pointer or a finger comes over this place, and when it leaves it again.
    ///
    /// A finger that is lifted is nowhere, so `left` comes with the lift, before the program hears of that
    /// from its own events. A program that drags keeps the last place until it has put down what it drags.
    ///
    /// When the program takes the place away or gives it another name while the pointer is on it, `left` does
    /// not come: the program forgets it with the place.
    #[must_use]
    pub fn on_hover(mut self, over: Message, left: Message) -> Self {
        self.hover = Some((over, left));
        self
    }

    /// The program has the keyboard, and says whether that is on this place. Then it has the
    /// [ring](look::Rail::ring) and is told to whoever cannot see it. As soon as this is called for one
    /// place, also with `false`, none of the rail uses a key or takes the focus. Only the menu key and
    /// Shift+F10 still open the [menu](Self::menu) of the place that is lit.
    ///
    /// Behind the last button, where the places without room are, that button has the ring.
    #[must_use]
    pub fn lit(mut self, lit: bool) -> Self {
        self.lit = Some(lit);
        self
    }

    /// Whether it is the one that shows.
    #[must_use]
    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    /// Its icon has the colour of the accent, because something is there. A colour alone says nothing to
    /// many people, so the name has to say it, too: "3 messages", not "Messages".
    #[must_use]
    pub fn marked(mut self, marked: bool) -> Self {
        self.marked = marked;
        self
    }

    /// A dot at its icon, and what it means, such as "new results". The words stand in the hint and in the
    /// menu, and a screen reader has them.
    #[must_use]
    pub fn dot(mut self, means: Option<impl Into<String>>) -> Self {
        self.dot = means.map(Into::into);
        self
    }

    /// The keys that do the same, in words. They stand in the hint and in the menu.
    #[must_use]
    pub fn keys(mut self, words: impl Into<String>) -> Self {
        self.keys = words.into();
        self
    }

    /// These words in its hint, instead of its name with what the dot means and the keys.
    #[must_use]
    pub fn hint(mut self, words: impl Into<String>) -> Self {
        self.hint = Some(words.into());
        self
    }

    /// A menu of its own at a right click, a resting finger and the menu key. The program keeps
    /// whether it is open and gives the entries only then, as for
    /// [`Menu::context`](crate::float::Menu::context).
    #[must_use]
    pub fn menu(
        mut self,
        label: impl Into<String>,
        items: Option<Vec<Item<Message>>>,
        on_open: Message,
        on_close: Message,
    ) -> Self {
        self.menu = Some(Own {
            label: label.into(),
            items,
            on_open,
            on_close,
        });
        self
    }

    /// The program has the keyboard of the [menu](Self::menu), too, and says which entry that is on, see
    /// [`Menu::lit`]. The menu uses no key then.
    #[must_use]
    pub fn menu_lit(mut self, way: impl IntoIterator<Item = usize>) -> Self {
        self.menu_lit = Some(way.into_iter().collect());
        self
    }

    /// Says when the pointer goes to another entry than the one that is [lit](Self::menu_lit), see
    /// [`Menu::on_lit`].
    #[must_use]
    pub fn menu_on_lit(mut self, message: impl Fn(&[usize]) -> Message + 'static) -> Self {
        self.menu_on_lit = Some(Says(Rc::new(message)));
        self
    }

    /// What there is to say besides the name.
    fn hints(&self) -> String {
        if let Some(words) = &self.hint {
            return words.clone();
        }
        let more = self.dot.iter().chain(Some(&self.keys));
        let more: Vec<_> = more.filter(|words| !words.is_empty()).cloned().collect();
        if more.is_empty() {
            self.name.clone()
        } else {
            format!("{} ({})", self.name, more.join(", "))
        }
    }
}

/// Places below each other, made by [`rail`].
#[derive(Debug, Clone)]
pub struct Rail<Message> {
    label: String,
    more: String,
    places: Vec<Place<Message>>,
    apart: Vec<Place<Message>>,
    named: bool,
    density: Density,
    held: Option<Held<Message>>,
    look: Option<look::Rail>,
    led: Option<(bool, Says<More, Message>)>,
}

/// The places of a program, each an icon with its name in a hint. In a low window those without room stand
/// in the menu of a last button, which is called `more`.
///
/// All of it is one stop for Tab. The arrows go up and down and round at the ends, Home and End to the
/// ends. It is as high as its room.
///
/// Nobody sees the label. It names the places for whoever cannot see them.
pub fn rail<Message>(
    label: impl Into<String>,
    more: impl Into<String>,
    places: impl IntoIterator<Item = Place<Message>>,
) -> Rail<Message> {
    Rail {
        label: label.into(),
        more: more.into(),
        places: places.into_iter().collect(),
        apart: Vec::new(),
        named: false,
        density: Density::default(),
        held: None,
        look: None,
        led: None,
    }
}

impl<Message> Rail<Message> {
    /// These stand at the bottom, such as the settings, and stay while others go into the menu.
    #[must_use]
    pub fn apart(mut self, places: impl IntoIterator<Item = Place<Message>>) -> Self {
        self.apart = places.into_iter().collect();
        self
    }

    /// The names stand below the icons and not in hints. That takes more width.
    #[must_use]
    pub fn named(mut self, named: bool) -> Self {
        self.named = named;
        self
    }

    /// What is in the hand can be put onto the places that [take](Place::on_put) it. The program has it
    /// from the list it was dragged out of, see [`List::gives`](crate::list::List::gives), or made it with
    /// [`Hand::new`]. The place under the pointer shows that it takes it, and over the others the pointer
    /// says that they do not. Ctrl+V puts what was cut in the list.
    ///
    /// `let_go` comes when it goes nowhere. The list says so, too, so it may come twice.
    #[must_use]
    pub fn takes(mut self, hand: Option<&Hand>, let_go: Message) -> Self {
        self.held = hand.cloned().map(|hand| Held { hand, let_go });
        self
    }

    /// The program says whether the menu of the last button is open, and hears which places are in it, when
    /// somebody opens or closes it with the pointer, and where the pointer is in it.
    ///
    /// When the program has the keyboard, see [`Place::lit`], that is so in the menu, too: a place in it that
    /// is lit has the light there while it is open, and the button has the ring while it is closed.
    ///
    /// ```
    /// # use rcubes::rail::{More, Rail};
    /// # #[derive(Clone)] enum Message { More(More) }
    /// # #[derive(Default)] struct App { hidden: Vec<usize>, is_open: bool, lit: Option<usize> }
    /// # fn view(app: &App, rail: Rail<Message>) -> Rail<Message> {
    /// rail.leads_more(app.is_open, Message::More)
    /// # }
    /// # fn update(app: &mut App, more: More) {
    /// match more {
    ///     More::Hides(places) => app.hidden = places,
    ///     More::Open(open) => app.is_open = open,
    ///     More::Lit(place) => app.lit = place,
    /// }
    /// # }
    /// ```
    #[must_use]
    pub fn leads_more(mut self, open: bool, message: impl Fn(More) -> Message + 'static) -> Self {
        self.led = Some((
            open,
            Says(Rc::new(move |more: &More| message(more.clone()))),
        ));
        self
    }

    /// How large the places are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Draws it as the program does, instead of its [`density`](Self::density).
    #[must_use]
    pub fn look(mut self, look: look::Rail) -> Self {
        self.look = Some(look);
        self
    }
}

/// How all places are drawn.
struct Shape {
    named: bool,
    look: look::Rail,
    /// The program has the keyboard.
    led: bool,
}

impl Shape {
    fn face<'a, Message, R>(&self, place: &Place<Message>, least: f32) -> Stop<'a, Act<Message>, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let press = place.on_press.clone().map(Act::Say);
        self.button(place, press, least)
    }

    fn button<'a, Message, R, To>(
        &self,
        place: &Place<To>,
        press: Option<Act<Message>>,
        least: f32,
    ) -> Stop<'a, Act<Message>, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let all = &self.look;
        let look = if place.aimed {
            all.aimed.as_ref().unwrap_or(&all.chosen)
        } else if place.chosen {
            &all.chosen
        } else {
            &all.one
        };
        let (ink, enabled) = (look.icon_color.clone(), press.is_some());
        let mark = (place.marked && enabled).then(|| all.marked.clone());
        let sign = icon::icon::<Theme, R>(place.icon, look.icon).style(move |theme: &Theme| {
            let color = match &mark {
                Some(mark) => Some(mark.style(theme, ())),
                None => ink.as_ref().map(|ink| ink.style(theme, enabled)),
            };
            iced_widget::text::Style { color }
        });
        let sign = match place.dot {
            Some(_) => dotted(sign.into(), all),
            None => sign.into(),
        };
        let name = self.named.then(|| {
            let name = iced_widget::text(place.name.clone()).font_maybe(look.font);
            let name = name
                .wrapping(Wrapping::WordOrGlyph)
                .align_x(Alignment::Center);
            match look.text {
                Some(size) => name.size(size),
                None => name,
            }
        });
        let face = Column::new().push(sign).push(name).spacing(look.gap);
        let face = container(face.align_x(iced_core::Alignment::Center)).center_x(Length::Fill);
        let size = if self.named { all.named_size } else { all.size };
        // A name that takes more lines makes its place higher.
        let least = size.height.max(least) - look.padding.y();
        let least = Space::new().height(least.max(0.0));
        let face = Row::new().push(face).push(least);
        let paint = look.paint.clone();
        // no-keyboard: the stop goes round it
        let button = iced_widget::button(face.align_y(iced_core::Alignment::Center))
            .padding(look.padding)
            .width(size.width)
            .style(move |theme, status| paint.style(theme, status))
            .on_press_maybe(press.clone());
        let focus = if self.led { Focus::Program } else { look.focus };
        let stop = Stop::button(button, place.name.clone(), press).look(focus);
        let stop = if place.lit == Some(true) {
            stop.lit(all.ring)
        } else {
            stop
        };
        let stop = match &place.dot {
            Some(means) => stop.description(means.clone()),
            None => stop,
        };
        if place.keys.is_empty() {
            stop
        } else {
            stop.keys(place.keys.clone())
        }
    }

    fn hinted<'a, Message, R>(
        &self,
        stop: Stop<'a, Act<Message>, R>,
        words: String,
        name: &str,
    ) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        if self.named && words == name {
            return stop.into();
        }
        let tip = Tooltip::new(stop, words).look(self.look.tip.clone());
        if self.look.tips_below {
            tip
        } else {
            tip.beside()
        }
        .into()
    }

    fn place<'a, Message, R>(&self, place: &Place<Message>, least: f32) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let stop = self.face(place, least).checked(place.chosen);
        let face = self.hinted(stop, place.hints(), &place.name);
        let Some(own) = place.menu.clone() else {
            return face;
        };
        let items = own.items.map(|items| {
            let items = items.into_iter();
            items
                .map(|item| item.map(&|message, _| Act::Say(message)))
                .collect()
        });
        let (open, close) = (Act::Say(own.on_open), Act::Say(own.on_close));
        let menu = Menu::context(face, own.label, items, open, close);
        let menu = menu.look(self.look.menu.clone());
        let Some(way) = &place.menu_lit else {
            return menu.into();
        };
        let menu = menu.lit(way.iter().copied());
        match place.menu_on_lit.clone() {
            Some(says) => menu.on_lit(move |way| Act::Say(says.0(way))).into(),
            None => menu.into(),
        }
    }

    /// The button behind which all is that has no room.
    ///
    /// With `led` the program leads the menu. It has the places that are lit, by their number.
    fn more<'a, Message, R>(
        &self,
        words: &str,
        behind: Behind<Message>,
        led: Option<(Option<usize>, Says<More, Message>)>,
    ) -> Face<'a, Message, R>
    where
        Message: Clone + 'a,
        R: Renderer<Font = Font> + 'a,
    {
        let is_open = behind.items.is_some();
        let opens = Act::Open(more_name());
        let mut place = Place::<()>::new(self.look.more, words, None);
        place.chosen = behind.on || is_open;
        place.dot = behind.dot;
        // While the menu of the program is open, the light is in there.
        place.lit = Some(behind.lit && !(is_open && led.is_some()));
        let hint = place.hints();
        let stop = self.button(&place, Some(opens.clone()), behind.least);
        let stop = stop.opens(Some(opens)).expanded(is_open);
        let face = self.hinted(stop, hint, words);
        let menu = Menu::new(face, words, behind.items, Act::Close);
        let menu = menu.look(self.look.menu.clone());
        let Some((lit, says)) = led else {
            return menu.into();
        };
        let places = behind.places;
        let row = lit.and_then(|lit| places.iter().position(|place| *place == lit));
        let menu = menu.on_lit(move |way| {
            let place = way.first().and_then(|row| places.get(*row)).copied();
            Act::Say(says.0(&More::Lit(place)))
        });
        // Without a light from the program the menu has its own keyboard.
        if self.led { menu.lit(row) } else { menu }.into()
    }
}

/// The icon with a dot, which may lie over its edge.
fn dotted<'a, Message: 'a, R: Renderer<Font = Font> + 'a>(
    sign: Element<'a, Message, R>,
    look: &look::Rail,
) -> Element<'a, Message, R> {
    let (size, at, color) = (look.dot, look.dot_at, look.dot_color.clone());
    let round = border::rounded(size / 2.0);
    let dot = container(Space::new()).width(size).height(size);
    let dot = dot.style(move |theme| container::background(color.style(theme, ())).border(round));
    Element::new(Placed {
        parts: vec![sign, dot.into()],
        place: Box::new(move |lay, room| {
            lay(1, Limits::new(Size::ZERO, Size::new(size, size)));
            (
                lay(0, Limits::new(Size::ZERO, room)),
                vec![Point::ORIGIN, at],
            )
        }),
        keys: vec![0, 1],
        row: false,
        width: Length::Shrink,
    })
}

fn entry<Message: Clone>(place: &Place<Message>) -> Items<Message> {
    let name = match &place.dot {
        Some(means) => format!("{} ({means})", place.name),
        None => place.name.clone(),
    };
    let entry = Entry::new(name, place.on_press.clone().map(Act::Say));
    let entry = entry.icon(place.icon).shortcut(place.keys.clone());
    vec![entry.checked(place.chosen).into()]
}

impl<'a, Message, R> From<Rail<Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(rail: Rail<Message>) -> Self {
        let Rail {
            label,
            more,
            places,
            apart,
            named,
            density,
            held,
            look,
            led: more_led,
        } = rail;
        let look = look.unwrap_or_else(|| look::Rail::usual(density));
        let (ground, padding, spacing) = (look.ground.clone(), look.padding, look.spacing);
        let (apart_spacing, fills) = (look.apart_spacing.unwrap_or(spacing), look.fills);
        let last = apart.len();
        let places: Vec<_> = places.into_iter().chain(apart).collect();
        let led = places.iter().any(|place| place.lit.is_some());
        let lit = places.iter().position(|place| place.lit == Some(true));
        let shape = Rc::new(Shape { named, look, led });
        let names = names(places.iter().map(|place| place.name.as_str()));
        let ones = places.into_iter().zip(names).map(|(place, name)| {
            let (own, shape) = (place.clone(), Rc::clone(&shape));
            One {
                name,
                is_line: false,
                enabled: place.on_press.is_some(),
                on: place.chosen,
                lit: place.lit == Some(true),
                hover: place.hover.clone(),
                dot: place.dot.clone(),
                goal: { place.put.clone().filter(|_| place.on_press.is_some()) }.map(|put| Goal {
                    name: place.name.to_string(),
                    put,
                    aim: place.aim.clone(),
                }),
                make: Box::new(move |Now { aimed, least, .. }| {
                    let place = Place {
                        aimed: aimed || own.aimed,
                        ..own.clone()
                    };
                    shape.place(&place, least)
                }),
                items: Box::new(move || entry(&place)),
            }
        });
        let ones = ones.collect();
        let says = more_led.as_ref().map(|(_, says)| (lit, says.clone()));
        let more = Box::new(move |behind| shape.more(&more, behind, says.clone()));
        let mut line = Line::new(label, ones, last, more, (true, spacing));
        (line.apart_spacing, line.fills) = (apart_spacing, fills);
        line.held = held;
        line.led = more_led.map(|(open, says)| bar::Led {
            open,
            say: Box::new(move |does| {
                says.0(&match does {
                    Does::Hides(places) => More::Hides(places),
                    Does::Open(open) => More::Open(open),
                })
            }),
        });
        container(Element::new(line))
            .padding(padding)
            .height(Length::Fill)
            .style(move |theme| ground.style(theme, ()))
            .into()
    }
}

#[cfg(test)]
mod tests;
