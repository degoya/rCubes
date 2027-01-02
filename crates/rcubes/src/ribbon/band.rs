//! The ribbon as iced sees it.
//!
//! What a command looks like depends on the width, so its parts are made when they are laid out, as in
//! `Responsive` of iced. Each keeps its state under its name, wherever it stands: the focus stays on a
//! command that gets small.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use iced_core::layout::{Limits, Node};
use iced_core::text::{Renderer, Shaping};
use iced_core::widget::operation::{Focusable, Outcome, black_box};
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Border, Clipboard, Event, Font, Layout, Length, Pixels, Point, Rectangle, Shell, Size, Theme,
    Vector, Widget, keyboard, mouse, overlay, renderer, touch, window,
};

use super::Ribbon;
use super::command::Command;
use super::face::{self, Act, Maker, Sizes, say};
use super::fit::{Fit, Form, Item, Room, Slab, Slim, two_lines};
use super::letters::{Ear, Keys, Table, Watch, table};
use super::press::escape;
use super::quick::{Side, with_number};
use super::relay::{Above, relay};
use super::state::{Bar, Change, Display, Event as Said, Gone, State};
use super::tips::Letters;
use crate::Element;
use crate::access::{self, Info, Role};
use crate::float::{is_press, paint};
use crate::focus::{self, Edge};
use crate::layout::follow;
use crate::look;

/// The row of the tabs, and between it and the band.
pub(super) const TAB_ROW: f32 = 34.0;
pub(super) const TAB_GAP: f32 = 2.0;
/// Between the edge of the band and what stands in it.
pub(super) const PAD: f32 = 6.0;
/// The button that unfolds the ribbon.
pub(super) const UNFOLD: Size = Size::new(24.0, 24.0);
/// So many widths of words are kept.
const KEPT: usize = 2000;

/// How the words of the commands are set.
type Set = (Pixels, Font);

/// What stays while the view is built anew.
#[derive(Default)]
pub(super) struct Kept {
    /// The names of the parts that the states belong to.
    names: Vec<u64>,
    ear: Ear,
    /// The part that has the keyboard.
    focus: Option<u64>,
    /// The program was told already that this does not show.
    told: Gone,
    /// The finger that came down first. The buttons themselves do not tell one from another.
    finger: Option<touch::Finger>,
    /// The words that were measured, all set in the same way.
    widths: HashMap<String, f32>,
    /// The first row in sight of each list in the band, by the name of the command that opens all of it.
    pub scrolled: HashMap<u64, Rc<Cell<usize>>>,
    set: Option<Set>,
}

/// What a part is for whoever cannot see it, beside what it says itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// The tabs, or the command before them. They follow each other in their row.
    Top,
    /// A button of the ribbon's own at its place.
    Placed,
    /// A command outside of the band, with the number of its bar.
    InBar(usize),
    /// The only one there is.
    Loose,
    /// The name of a group.
    Caption(usize),
    /// A command, and whether it is a large one.
    Command(bool),
    /// Letters after Alt.
    Letters(At),
}

pub(super) struct Parts<'a, T, Message, R> {
    names: Vec<u64>,
    kinds: Vec<Kind>,
    all: Vec<Element<'a, Act<T, Message>, R>>,
    /// Where each stands and the most it may take.
    places: Vec<Rectangle>,
}

impl<'a, T, Message, R> Parts<'a, T, Message, R> {
    pub(super) fn add(
        &mut self,
        kind: Kind,
        name: impl std::hash::Hash,
        part: Element<'a, Act<T, Message>, R>,
        place: Rectangle,
    ) {
        self.kinds.push(kind);
        self.names.push(focus::key(name));
        self.all.push(part);
        self.places.push(place);
    }
}

/// Where the letters of a command stand: never on its words.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum At {
    /// In the middle of the lower edge.
    Middle,
    /// In the lower left corner.
    Corner,
    /// In the lower left corner of a large icon.
    Picture,
}

pub(super) struct Band<'a, T, Message, R> {
    pub ribbon: Ribbon<'a, T, Message, R>,
    pub look: look::Ribbon,
    /// All commands of the groups, and what counts of each group.
    pub commands: Vec<Command<'a, Message>>,
    pub groups: Vec<(String, Slab)>,
    /// The command of the groups whose menu or panel is open.
    pub open: Option<usize>,
    /// The command that has it, wherever it stands.
    opened: Option<u64>,
    table: Table<T, Message>,
    parts: Parts<'a, T, Message, R>,
    /// Where the tabs begin in their row, and where they have to end.
    pub row: (f32, f32),
    /// The band and the lines in it, from the corner of the ribbon.
    pub ground: Option<Rectangle>,
    pub lines: Vec<Rectangle>,
    /// Even the first group alone has too little room.
    pub is_cut: bool,
    /// The commands in the list, in its order.
    pub out: Vec<usize>,
    /// What the program takes for open and does not show.
    pub gone: Gone,
}

/// Gives the keyboard to the first that takes it.
struct Take(bool);

impl Operation for Take {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn focusable(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Focusable) {
        if std::mem::take(&mut self.0) {
            state.focus();
        }
    }
}

pub(super) fn rectangle(x: f32, y: f32, size: Size) -> Rectangle {
    Rectangle::new(Point::new(x, y), size)
}

impl<'a, T, Message, R> Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    pub fn new(mut ribbon: Ribbon<'a, T, Message, R>) -> Self {
        let look = ribbon.look.take().unwrap_or_else(look::Ribbon::usual);
        let table = table(&ribbon, &look);
        // What cannot show is not open, whatever the program was told.
        let opened = ribbon.opened();
        let is_in_band = opened.is_some_and(|one| one.spot.bar == Bar::Band);
        let opened = opened.map(Command::key);
        let mut commands = Vec::new();
        let mut groups = Vec::new();
        for group in std::mem::take(&mut ribbon.groups) {
            let from = commands.len();
            commands.extend(group.commands);
            let slab = Slab {
                items: group.items.iter().map(|item| item.moved(from)).collect(),
                launcher: group.launcher.map(|at| at + from),
                caption: 0.0,
            };
            groups.push((group.label, slab));
        }
        let mut gone = Gone::default();
        if is_in_band && ribbon.state.is_folded() {
            // It needs the commands to stand at one.
            ribbon.state.display = Display::All;
            gone.unfold.clone_from(&ribbon.state.menu);
        }
        let open = commands
            .iter()
            .position(|one: &Command<'_, Message>| Some(one.key()) == opened);
        if opened.is_none() {
            gone.menu = ribbon.state.menu.take();
        }
        let tips = &mut ribbon.state.tips;
        if tips.on() && (ribbon.covered || !table.has(tips)) {
            gone.tips = Some(std::mem::replace(tips, Letters::Off));
        }
        Self {
            ribbon,
            look,
            commands,
            groups,
            open,
            opened,
            table,
            parts: Parts {
                names: Vec::new(),
                kinds: Vec::new(),
                all: Vec::new(),
                places: Vec::new(),
            },
            row: (0.0, 0.0),
            ground: None,
            lines: Vec::new(),
            is_cut: false,
            out: Vec::new(),
            gone,
        }
    }

    pub fn is_open(&self, command: &Command<'_, Message>) -> bool {
        self.opened == Some(command.key())
    }

    /// The width of words as the commands have them.
    pub(super) fn width_of(kept: &mut Kept, sizes: &Sizes, font: Font, words: &str) -> f32 {
        let set = (sizes.words, font);
        if kept.set != Some(set) {
            kept.widths.clear();
            kept.set = Some(set);
        }
        if let Some(width) = kept.widths.get(words) {
            return *width;
        }
        let width = paint::width::<R>(words, (sizes.words, font, Shaping::Advanced)).ceil();
        kept.widths.insert(words.to_owned(), width);
        width
    }

    /// Measures the words of these commands. Gives what counts of each.
    pub fn measure<'c>(
        &self,
        kept: &mut Kept,
        sizes: &Sizes,
        font: Font,
        commands: impl Iterator<Item = &'c Command<'a, Message>>,
    ) -> Vec<Slim>
    where
        'a: 'c,
    {
        let mut width = |words: &str| Self::width_of(kept, sizes, font, words);
        // Drawn without kerning they are wider.
        let exact = |words: &str| paint::width::<R>(words, (sizes.words, font, self.look.shaping));
        let slims = commands.map(|command| {
            if command.in_list {
                // As wide as the list, whatever it says.
                return Slim::ROW;
            }
            let (first, second) = two_lines(&command.label);
            Slim {
                form: command.form,
                gives: command.gives,
                menu: command.has_arrow(),
                split: command
                    .has_two_parts()
                    .then(|| face::split_more(&self.look)),
                words: width(&command.label),
                listed: command.listed.as_deref().map_or(0.0, &mut width),
                lines: [width(first), width(second)],
                beside_box: match command.form {
                    Form::Check => exact(&command.label),
                    _ => 0.0,
                },
                value: match command.form {
                    // A long one is shortened there as well.
                    Form::Field(most) => width(&command.value).min(most),
                    _ => 0.0,
                },
            }
        });
        slims.collect()
    }

    /// What counts of each group, with the width of its name.
    pub fn measure_groups(&self, kept: &mut Kept, sizes: &Sizes, font: Font) -> Vec<Slab> {
        let more = sizes.caption.0 / sizes.words.0;
        let slabs = self.groups.iter().map(|(label, slab)| {
            let own = Self::width_of(kept, sizes, font, label);
            // As wide as in the size of the commands, or wider where the names are larger.
            let own = if more > 1.0 { (own * more).ceil() } else { own };
            let launcher = slab
                .launcher
                .map_or(0.0, |_| face::corner(&self.look).width + 4.0);
            Slab {
                caption: own + launcher,
                ..slab.clone()
            }
        });
        slabs.collect()
    }

    /// Makes all parts for this width. Gives the size of the ribbon.
    pub fn make(&mut self, kept: &mut Kept, sizes: Sizes, font: Font, width: f32) -> Size {
        let look = self.look.clone();
        let quiet = self.ribbon.covered || !self.ribbon.hints || self.ribbon.state.is_open();
        let state = &self.ribbon.state;
        let mut tabs = self.ribbon.tabs.iter();
        let letters = tabs.find(|tab| tab.key == state.tab);
        let letters = letters.map_or(String::new(), |tab| tab.letters.clone());
        let alt = self.ribbon.words.alt.clone();
        let maker = Maker {
            look: &look,
            sizes,
            quiet,
            led_list: self.ribbon.led_list,
            alt: (&alt, &letters),
        };
        let mut parts = Parts {
            names: Vec::new(),
            kinds: Vec::new(),
            all: Vec::new(),
            places: Vec::new(),
        };
        self.lines.clear();
        self.ground = None;
        self.is_cut = false;
        self.out.clear();
        self.gone.listed = None;
        self.row = (0.0, 0.0);
        let mut size = Size::new(width, 0.0);
        if self.ribbon.loose {
            size = self.make_loose(&maker, &mut parts, (&mut *kept, font));
        } else if self.ribbon.state.is_away() {
            size.height = self.make_away(&maker, &mut parts, width);
        } else {
            let set = (&mut *kept, font);
            size.height += self.make_quick(&maker, &mut parts, set, Side::Above, (0.0, width));
            let has_row = self.has_row();
            if has_row {
                let place = (size.height, width);
                self.make_top(&maker, &mut parts, (&mut *kept, font), place);
                size.height += TAB_ROW;
            }
            let is_empty = self.ribbon.tabs.is_empty() && self.groups.is_empty();
            if !is_empty && !self.ribbon.state.is_folded() {
                let gap = if has_row { TAB_GAP } else { 0.0 };
                let place = (size.height + gap, width);
                let set = (&mut *kept, font);
                size.height += gap;
                size.height += if self.ribbon.one_row {
                    self.make_one_row(&maker, &mut parts, set, place)
                } else {
                    self.make_band(&maker, &mut parts, set, place)
                };
            }
            // Nothing below nothing, so without a bar nothing is added.
            let top = size.height + TAB_GAP;
            let set = (&mut *kept, font);
            let below = self.make_quick(&maker, &mut parts, set, Side::Below, (top, width));
            if below > 0.0 {
                size.height = top + below;
            }
        }
        self.parts = parts;
        size
    }

    /// The part that gets the keyboard because the one that had it is gone: the button behind which its
    /// command is now, or the tabs when the program does not have it any more. Never another command: that
    /// would run with an Enter that was meant for the one that is gone.
    fn takes_focus(&self, had: Option<u64>) -> Option<usize> {
        let at = |name: u64| self.parts.names.iter().position(|one| *one == name);
        let had = had.filter(|had| at(*had).is_none())?;
        let tabs = at(focus::key("tabs"));
        if self.ribbon.state.is_away() {
            return at(focus::key("away"));
        }
        if had == focus::key("away") {
            let mut back = ["unfold", "end", "tabs"].into_iter();
            return back.find_map(|one| at(focus::key(one)));
        }
        for quick in &self.ribbon.quick {
            let mut keys = quick.commands.iter().map(|one| focus::key(one.key()));
            if keys.clone().any(|key| key == had) {
                // The last one that has room.
                return keys.by_ref().rev().find_map(at);
            }
        }
        let own = ["unfold", "more", "end"].map(focus::key);
        // The rows of a gallery that has no room for them are behind its command.
        let slabs = self.groups.iter().flat_map(|(_, slab)| &slab.items);
        let mut alls = slabs.filter_map(|item| match item {
            Item::Gallery { all, .. } => Some(self.commands[*all].key()),
            _ => None,
        });
        if let Some(all) = alls.find(|all| focus::key(("list", *all)) == had) {
            return at(focus::key(all)).or_else(|| at(focus::key("more")));
        }
        let mut names = self.commands.iter().map(Command::key);
        let is_behind = names.any(|name| focus::key(name) == had);
        let button = match (self.ribbon.state.is_folded(), own.contains(&had)) {
            (true, is_own) if is_own || is_behind => at(focus::key("unfold")),
            (false, true) => at(focus::key("end")),
            (false, false) if is_behind => at(focus::key("more")),
            _ => None,
        };
        button.or(tabs)
    }

    /// The letters that show now, at the places of what they lead to.
    fn make_letters(&mut self, sizes: Sizes, top: impl Iterator<Item = Rectangle>) {
        let state = &self.ribbon.state;
        let mut shown = Vec::new();
        for ((letters, _), place) in self.table.tabs.iter().zip(top) {
            if state.tips.shows(letters, true) {
                shown.push((letters.clone(), place, At::Middle));
            }
        }
        let quick = self.ribbon.quick.iter().flat_map(|quick| &quick.commands);
        let outside = self.ribbon.beside.iter().chain(quick);
        let all =
            { self.commands.iter().map(|one| (one, false)) }.chain(outside.map(|one| (one, true)));
        for (command, of_tab) in all {
            if !state.tips.shows(&command.letters, of_tab) {
                continue;
            }
            let name = focus::key(command.key());
            let at = self.parts.names.iter().position(|one| *one == name);
            if let Some(at) = at {
                let place = self.parts.places[at];
                let at = match self.parts.kinds[at] {
                    // As those of the tabs.
                    _ if command.spot.bar == Bar::Row => At::Middle,
                    Kind::Command(true) => At::Picture,
                    _ => At::Corner,
                };
                shown.push((command.letters.clone(), place, at));
            }
        }
        let look = &self.look;
        let maker = Maker {
            look,
            sizes,
            quiet: true,
            led_list: false,
            alt: ("", ""),
        };
        for (number, (letters, place, at)) in shown.into_iter().enumerate() {
            let part = maker.letters(&letters);
            let name = ("letters", number);
            self.parts.add(Kind::Letters(at), name, part, place);
        }
    }
}

/// Tells the window that the arrows go through the commands in here.
struct Lead<'a, Message, R> {
    content: Element<'a, Message, R>,
}

pub(super) fn lead<'a, Message: 'a, R: iced_core::Renderer + 'a>(
    content: impl Into<Element<'a, Message, R>>,
) -> Element<'a, Message, R> {
    Element::new(Lead {
        content: content.into(),
    })
}

impl<Message, Renderer: iced_core::Renderer> Widget<Message, Theme, Renderer>
    for Lead<'_, Message, Renderer>
{
    pass_on!(children, size, layout, update, mouse_interaction, draw);
    pass_on!(overlay);

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        operation.custom(None, bounds, &mut Edge::Bar(true));
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
        operation.custom(None, bounds, &mut Edge::Bar(false));
    }
}

/// Names what follows it.
fn heading(label: &str) -> Info {
    Info::new(Role::Heading, label)
}

/// The places of the tabs in the row that was just laid out.
fn places_of_tabs<Message, R: iced_core::Renderer>(
    tabs: &mut Element<'_, Message, R>,
    tree: &mut Tree,
    node: &Node,
    renderer: &R,
) -> Vec<Option<Rectangle>> {
    let mut nodes = access::tree();
    let tabs = tabs.as_widget_mut();
    tabs.operate(
        tree,
        Layout::new(node),
        renderer,
        &mut black_box(&mut nodes),
    );
    let Outcome::Some(nodes) = nodes.finish() else {
        return Vec::new();
    };
    let mut places = Vec::new();
    for node in nodes.into_iter().filter(|node| node.info.role == Role::Tab) {
        if let Some((at, of)) = node.info.state.position {
            places.resize(of, None);
            places[at - 1] = Some(node.bounds);
        }
    }
    places
}

impl<'a, T, Message, R> Widget<Message, Theme, R> for Band<'a, T, Message, R>
where
    T: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Kept>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Kept::default())
    }

    /// The parts follow when they are laid out.
    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<Kept>().ear.renew();
    }

    fn size(&self) -> Size<Length> {
        let width = if self.ribbon.loose {
            Length::Shrink
        } else {
            Length::Fill
        };
        Size::new(width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let kept = tree.state.downcast_mut::<Kept>();
        if kept.widths.len() > KEPT {
            // Never within a layout, which would measure all of them again and again.
            kept.widths.clear();
        }
        let sizes = Sizes::of(&self.look, renderer.default_size());
        let width = limits.max().width;
        let width = if width.is_finite() {
            width
        } else {
            // In something that scrolls to the side nothing has to give way.
            let font = renderer.default_font();
            let slims = self.measure(kept, &sizes, font, self.commands.iter());
            let slabs = self.measure_groups(kept, &sizes, font);
            let room = Room {
                commands: &slims,
                groups: &slabs,
            };
            let whole = if self.ribbon.one_row {
                room.row_width(&self.in_one_row(&room))
            } else {
                room.width(&vec![Fit::Full; slabs.len()])
            };
            let bars = self.whole_width(kept, sizes, font);
            bars.max(whole + 2.0 * PAD)
        };
        let size = self.make(kept, sizes, renderer.default_font(), width);
        let old = std::mem::replace(&mut kept.names, self.parts.names.clone());
        // Something outside may have got the keyboard since it was kept.
        kept.focus = kept.focus.filter(|had| {
            let mut trees = old.iter().zip(&tree.children);
            trees.any(|(name, tree)| name == had && focus::holds_focus(tree))
        });
        follow(&mut tree.children, old, &self.parts.names, &self.parts.all);

        let trees = &mut tree.children;
        let mut nodes = Vec::with_capacity(self.parts.all.len());
        let mut top = Vec::new();
        // The command before the tabs, and then they.
        let (mut from, to) = self.row;
        for at in 0..self.parts.all.len() {
            let (kind, mut place) = (self.parts.kinds[at], self.parts.places[at]);
            let part = &mut self.parts.all[at];
            if kind == Kind::Top {
                place.width = (to - from).max(0.0);
            }
            let limits = Limits::new(Size::ZERO, place.size());
            let widget = part.as_widget_mut();
            let mut node = widget.layout(&mut trees[at], renderer, &limits);
            let own = node.size();
            let corner = match kind {
                Kind::Top => {
                    let corner = Point::new(from, place.y + (TAB_ROW - own.height) / 2.0);
                    from += own.width + self.look.tabs.spacing;
                    corner
                }
                Kind::Caption(_) => {
                    let room = Vector::new(place.width - own.width, place.height - own.height);
                    place.position() + room * 0.5
                }
                _ => place.position(),
            };
            node.move_to_mut(corner);
            if kind == Kind::Top && self.ribbon.state.tips.on() {
                if top.is_empty() && self.ribbon.first.is_some() {
                    top.push(node.bounds());
                } else {
                    let tabs = places_of_tabs(part, &mut trees[at], &node, renderer);
                    top.extend(tabs.into_iter().map(Option::unwrap_or_default));
                }
            }
            nodes.push(node);
        }
        if let Some(at) = self.takes_focus(kept.focus) {
            let part = self.parts.all[at].as_widget_mut();
            let layout = Layout::new(&nodes[at]);
            part.operate(&mut trees[at], layout, renderer, &mut Take(true));
            kept.focus = Some(self.parts.names[at]);
        }

        if self.ribbon.state.tips.on() {
            let from = self.parts.all.len();
            self.make_letters(sizes, top.into_iter());
            kept.names.extend(&self.parts.names[from..]);
            for at in from..self.parts.all.len() {
                let part = &mut self.parts.all[at];
                let place = self.parts.places[at];
                trees.push(Tree::new(&*part));
                let widget = part.as_widget_mut();
                // A look of a program keeps them within the button, as a stack of iced does.
                let most = if self.look.usual {
                    Size::INFINITE
                } else {
                    place.size()
                };
                let limits = Limits::new(Size::ZERO, most);
                let node = widget.layout(&mut trees[at], renderer, &limits);
                let own = node.size();
                let bottom = place.y + place.height - own.height;
                let corner = match self.parts.kinds[at] {
                    Kind::Letters(At::Middle) => {
                        Point::new(place.x + (place.width - own.width) / 2.0, bottom)
                    }
                    Kind::Letters(At::Picture) => {
                        let (x, bottom) = face::beside_picture(place);
                        Point::new(x, bottom - own.height)
                    }
                    _ => Point::new(place.x, bottom),
                };
                nodes.push(node.move_to(corner));
            }
        }
        let Size { width, height } = self.size();
        Node::with_children(limits.resolve(width, height, size), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        if self.ribbon.still {
            return;
        }
        let bounds = layout.bounds();
        let kept = tree.state.downcast_mut::<Kept>();
        operation.custom(None, bounds, &mut kept.ear.alone);
        if let Some(owns) = self.table.owns() {
            operation.custom(None, bounds, &mut focus::Owns(owns));
        }
        operation.container(None, bounds);
        operation.traverse(&mut |operation| {
            let parts = self.parts.all.iter_mut().zip(&mut tree.children);
            let parts = parts.zip(layout.children()).zip(&self.parts.kinds);
            // The arrows go through the commands of one bar.
            let mut bar = None;
            for (((part, tree), layout), kind) in parts {
                let own = match kind {
                    // They only repeat what a key does.
                    Kind::Letters(_) => continue,
                    Kind::Top | Kind::Placed | Kind::Loose => None,
                    Kind::Caption(_) | Kind::Command(_) => Some(0),
                    Kind::InBar(number) => Some(*number),
                };
                if own != bar {
                    if bar.is_some() {
                        operation.custom(None, bounds, &mut Edge::Bar(false));
                    }
                    if own.is_some() {
                        operation.custom(None, bounds, &mut Edge::Bar(true));
                    }
                    bar = own;
                    if let Some(quick) = own.and_then(|own| with_number(&self.ribbon.quick, own)) {
                        let info = heading(&quick.label);
                        access::report(operation, None, layout.bounds(), &info, false);
                    }
                }
                if let Kind::Caption(group) = kind {
                    let info = heading(&self.groups[*group].0);
                    access::report(operation, None, layout.bounds(), &info, false);
                }
                let part = part.as_widget_mut();
                part.operate(tree, layout, renderer, operation);
            }
            if bar.is_some() {
                operation.custom(None, bounds, &mut Edge::Bar(false));
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &R,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.ribbon.still {
            if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                // Buttons find out here how they look. Nobody hears what they say.
                let mut said = Vec::new();
                let mut quiet = Shell::new(&mut said);
                let parts = self.parts.all.iter_mut().zip(&mut tree.children);
                for ((part, tree), layout) in parts.zip(layout.children()) {
                    let nowhere = mouse::Cursor::Unavailable;
                    part.as_widget_mut().update(
                        tree, event, layout, nowhere, renderer, clipboard, &mut quiet, viewport,
                    );
                }
            }
            return;
        }
        let kept = tree.state.downcast_mut::<Kept>();
        let is_frame = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        let is_key = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }));
        if is_frame || is_key {
            // The key may make the part go that has the keyboard.
            let parts = self.parts.all.iter_mut().zip(&mut tree.children);
            let mut parts = parts.zip(layout.children()).zip(&self.parts.names);
            let with = parts.find_map(|(((part, tree), layout), name)| {
                focus::has_focus(part, tree, layout, renderer).then_some(*name)
            });
            kept.focus = with;
        }
        if is_frame {
            if self.gone != kept.told && self.gone != Gone::default() {
                let gone = Change::Gone(self.gone.clone());
                shell.publish((self.ribbon.on_event)(Said(gone)));
            }
            kept.told.clone_from(&self.gone);
        }
        let ends = matches!(
            event,
            Event::Window(window::Event::Unfocused) | Event::Mouse(mouse::Event::ButtonPressed(_))
        );
        let is_open = self.ribbon.state.is_open();
        if ends || is_open || self.ribbon.covered {
            // The end of its touch does not come here any more, or not for sure. What lies above may take the end of its touch.
            kept.finger = None;
        }
        if let Event::Touch(touch) = event {
            let (id, is_over) = match *touch {
                touch::Event::FingerPressed { id, .. } | touch::Event::FingerMoved { id, .. } => {
                    (id, false)
                }
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. } => {
                    (id, true)
                }
            };
            match kept.finger {
                Some(first) if first != id => return,
                Some(_) if is_over => kept.finger = None,
                None if matches!(touch, touch::Event::FingerPressed { .. }) => {
                    kept.finger = Some(id);
                }
                _ => {}
            }
        }
        let on_event = &*self.ribbon.on_event;
        let parts = self.parts.all.iter_mut().zip(&mut tree.children);
        let run = |shell: &mut Shell<'_, Act<T, Message>>| {
            for ((part, tree), layout) in parts.zip(layout.children()) {
                part.as_widget_mut().update(
                    tree, event, layout, cursor, renderer, clipboard, shell, viewport,
                );
            }
        };
        relay(shell, run, |act, shell| {
            say(act, is_open, on_event, &mut |message| {
                shell.publish(message)
            })
        });
        let tips = &self.ribbon.state.tips;
        if self.ribbon.led {
            // The program hears only keys. What else ends the letters it is told.
            let ends = is_press(event);
            let ends_alt = ends
                || matches!(
                    event,
                    Event::Window(window::Event::Unfocused)
                        | Event::Mouse(mouse::Event::WheelScrolled { .. })
                );
            let state = &self.ribbon.state;
            let off = (ends && tips.on()).then_some(Change::Tips(Letters::Off));
            let up = (ends_alt && state.alt).then_some(Change::Alt(false));
            for change in off.into_iter().chain(up) {
                shell.publish(on_event(Said(change)));
            }
            return;
        }
        // While the letters show, their keys go to what lies above.
        if tips.on() {
            return;
        }
        if shell.is_event_captured() {
            kept.ear.alone.alt = false;
            return;
        }
        // Its own list has the keys, too, and the letters close it.
        kept.ear.alone.covered &= !is_open;
        let keeps_alt = self.look.keeps_alt;
        let does = self
            .table
            .hears(event, tips, &mut kept.ear.alone, keeps_alt);
        for act in does.acts {
            say(act, is_open, on_event, &mut |message| {
                shell.publish(message)
            });
        }
        // The menu, the list and the letters hear it before.
        let back = !is_open && !does.takes && !self.ribbon.covered;
        let back = back && self.ribbon.state.is_peeking() && escape(event) == Some(true);
        if back {
            let act = Act::Change(Change::Peek(false));
            say(act, is_open, on_event, &mut |message| {
                shell.publish(message)
            });
        }
        if does.takes || back {
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &R,
    ) -> mouse::Interaction {
        if self.ribbon.still {
            return mouse::Interaction::None;
        }
        let parts = self.parts.all.iter().zip(&tree.children);
        let all = parts.zip(layout.children()).map(|((part, tree), layout)| {
            let part = part.as_widget();
            part.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        all.max().unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let moved = Vector::new(bounds.x, bounds.y);
        let paint = self.look.paint.style(theme, ());
        let ground = self.ground.map(|ground| ground + moved);
        if let Some(bounds) = ground {
            paint::card(renderer, bounds, &paint.band);
            for line in &self.lines {
                // On whole points and dots, as a rule of iced: a command with a box ends between them.
                let mut bounds = *line + moved;
                bounds.x = bounds.x.round();
                let quad = renderer::Quad {
                    bounds,
                    border: Border::default(),
                    snap: true,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, paint.line);
            }
        }
        let ink = renderer::Style {
            text_color: paint.band.text_color.unwrap_or(style.text_color),
        };
        let parts = || {
            let parts = self.parts.all.iter().zip(&tree.children);
            parts.zip(layout.children()).zip(&self.parts.kinds)
        };
        let of = |renderer: &mut R, wanted: fn(&Kind) -> bool| {
            for (((part, tree), layout), kind) in parts() {
                if wanted(kind) {
                    let part = part.as_widget();
                    part.draw(tree, renderer, theme, &ink, layout, cursor, viewport);
                }
            }
        };
        of(renderer, |kind| {
            matches!(
                kind,
                Kind::Top | Kind::Placed | Kind::InBar(_) | Kind::Loose
            )
        });
        let in_band = |kind: &Kind| matches!(kind, Kind::Caption(_) | Kind::Command(_));
        match ground {
            Some(ground) if self.is_cut => {
                renderer.with_layer(ground, |renderer| of(renderer, in_band));
            }
            _ => of(renderer, in_band),
        }
        if self.ribbon.state.tips.on() {
            // A layer has all grounds below all words, so the letters need one above the icons.
            renderer.with_layer(*viewport, |renderer| {
                of(renderer, |kind| matches!(kind, Kind::Letters(_)));
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &R,
        viewport: &Rectangle,
        moved: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, R>> {
        if self.ribbon.still {
            return None;
        }
        let Tree {
            state, children, ..
        } = tree;
        let parts = self.parts.all.iter_mut().zip(children);
        let parts = parts.zip(layout.children());
        let mut above: Vec<_> = parts
            .filter_map(|((part, tree), layout)| {
                let part = part.as_widget_mut();
                part.overlay(tree, layout, renderer, viewport, moved)
            })
            .collect();
        let state_of: &State<T> = &self.ribbon.state;
        if self.ribbon.led {
            // The program hears the keys.
        } else if state_of.tips.on() {
            above.push(overlay::Element::new(Box::new(Keys {
                table: &self.table,
                tips: &state_of.tips,
                ear: &mut state.downcast_mut::<Kept>().ear,
            })));
        } else if self.table.has(&Letters::Tabs) && !self.ribbon.covered {
            let ear = &mut state.downcast_mut::<Kept>().ear;
            let watch = Watch::new(&self.table, ear, self.look.keeps_alt);
            above.push(overlay::Element::new(Box::new(watch)));
        }
        if above.is_empty() {
            return None;
        }
        let is_open = state_of.is_open();
        let on_event = &*self.ribbon.on_event;
        Some(overlay::Element::new(Box::new(Above {
            above: overlay::Group::with_children(above).overlay(),
            say: Rc::new(move |act, shell: &mut Shell<'_, Message>| {
                say(act, is_open, on_event, &mut |message| {
                    shell.publish(message)
                });
            }),
        })))
    }
}

#[cfg(test)]
mod tests {
    use iced_core::Font;

    use super::*;
    use crate::icon::Icon;
    use crate::ribbon::{Command, Group, State, Tab, Words};

    /// The width of a row is that of its list. So a long list costs no measuring, and never empties the
    /// store within a layout.
    #[test]
    fn no_row_of_a_list_is_measured() {
        let command = |name: String| Command::new(name.clone(), name, Icon::Info, Some(()));
        let rows = (0..3000).map(|at| command(format!("Row {at}")));
        let group = Group::new("Steps").gallery(command("All".into()), rows);
        let tabs = vec![Tab::new((), "Home")];
        let state = State::new(());
        let ribbon: Ribbon<'_, (), ()> =
            Ribbon::new(Words::new("Commands"), &state, tabs, vec![group], |_| ());
        let mut band = Band::new(ribbon);
        let sizes = Sizes::of(&band.look, Pixels(16.0));
        let mut kept = Kept::default();
        band.make(&mut kept, sizes, Font::DEFAULT, 900.0);
        assert!(kept.widths.contains_key("Steps"));
        assert!(!kept.widths.keys().any(|words| words.starts_with("Row")));
    }
}
