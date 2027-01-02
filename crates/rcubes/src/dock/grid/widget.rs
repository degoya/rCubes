//! A grid of areas as iced sees it.

use std::rc::Rc;

use iced_core::keyboard::{self, Key as Pressed, Modifiers, key::Named};
use iced_core::layout::{Limits, Node};
use iced_core::mouse::{self, Button};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Event, Font, Layout, Length, Rectangle, Shell, Size, Theme, Vector, Widget, overlay,
    renderer, text, touch, window,
};
use iced_widget::{container, space};

use super::Grid;
use super::plan::{Measures, Plan, neighbour, outer};
use crate::Element;
use crate::access::{self, Info, Role};
use crate::carry::{Effect, Here, Report};
use crate::dock::{Areas, Edge, GridEvent, To};
use crate::focus::{Unfocus, has_focus};
use crate::icon::Icon;
use crate::input;
use crate::look::{self, AreaStatus};
use crate::split::{At, Split};
use crate::tabs::{Dragged, Tab, Tabs, dragged, gap_at, is_focused, pointer};

type OnEvent<'a, Key, Message> = Rc<dyn Fn(GridEvent<Key>) -> Message + 'a>;

/// How thick the mark between two tabs is, where a page would go.
const MARK: f32 = 2.0;

/// An area as the last view had it.
struct Known<Key> {
    pages: Vec<Key>,
    chosen: Key,
}

/// Where a dragged page would go, and what says so.
struct Aim<Key> {
    to: To<Key>,
    shown: Rectangle,
}

struct State<Key> {
    known: Vec<Known<Key>>,
    /// Pages behind another tab. Their trees come last.
    hidden: Vec<Key>,
    /// Those that came to sight again. Whatever had the focus in there has it no more.
    back: Vec<Key>,
    aim: Option<Aim<Key>>,
    /// Where the keyboard is, as the program was told.
    told: Option<Key>,
}

/// The trees: the tabs and the button of each area, then the pages in sight, the borders and the pages
/// behind others.
pub(super) struct Laid<'a, Key, Message, R> {
    areas: Areas<Key>,
    known: Vec<Known<Key>>,
    /// What a reader hears of each area.
    titles: Vec<String>,
    /// All but the borders.
    parts: Vec<Element<'a, Message, R>>,
    borders: Vec<Split<'a, Message, R>>,
    on_event: OnEvent<'a, Key, Message>,
    tabbed: bool,
    /// The key for it is there, too.
    enlarges: bool,
    measures: Measures,
    look: look::Grid,
}

impl<'a, Key, Message, R> Laid<'a, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    pub fn new(grid: Grid<'a, Key, Message, R>) -> Self {
        let on_event: OnEvent<'a, Key, Message> = grid.on_event.into();
        let areas = grid.areas;
        let known: Vec<_> = areas
            .areas()
            .into_iter()
            .map(|(pages, chosen)| Known {
                pages: pages.to_vec(),
                chosen: pages[chosen].clone(),
            })
            .collect();
        let enlarged = areas.enlarged();
        let (mut parts, mut titles) = (Vec::new(), Vec::new());
        for area in &known {
            let all: Vec<_> = area.pages.iter().map(|page| (grid.tab)(page)).collect();
            let shown = area.pages.iter().position(|page| *page == area.chosen);
            let title = shown.map_or("", |at| all[at].title()).to_owned();
            let button = grid.enlarge.as_ref().filter(|_| known.len() > 1);
            let is_large = enlarged.is_some_and(|page| area.pages.contains(page));
            if grid.bare {
                parts.push(space().into());
                parts.push(space().into());
            } else {
                parts.push(tabs(&grid.label, all, area, &on_event, |tabs| {
                    let tabs = match &grid.close {
                        Some(words) => {
                            let on_event = Rc::clone(&on_event);
                            tabs.on_close(words, move |page| on_event(GridEvent::Closed(page)))
                        }
                        None => tabs,
                    };
                    let tabs = match &grid.more {
                        Some(words) => tabs.more(words),
                        None => tabs,
                    };
                    match &grid.look.tabs {
                        Some(look) => tabs.look(look.clone()),
                        None => tabs.density(grid.density),
                    }
                }));
                parts.push(button.map_or_else(
                    || space().into(),
                    |words| {
                        let event = GridEvent::Enlarged(area.chosen.clone(), !is_large);
                        input::icon_button(Icon::Fit, words, Some(on_event(event)))
                            .name(format!("{words}, {title}"))
                            .on(is_large)
                            .density(grid.density)
                            .into()
                    },
                ));
            }
            titles.push(title);
        }
        parts.extend(known.iter().map(|area| (grid.page)(&area.chosen)));
        let measures = Measures {
            least: grid.least,
            gap: grid.look.border.gap,
        };
        let plan = measures.plan(areas.part(), Rectangle::default());
        let names = titles.iter().zip(titles.iter().skip(1));
        let borders = plan.lines.into_iter().zip(names);
        let borders = borders.map(|(line, (before, behind))| {
            let nothing = || space().width(Length::Fill).height(Length::Fill);
            let (border, on_change) = (line.border.clone(), Rc::clone(&on_event));
            let split = Split::new(
                format!("{before} – {behind}"),
                nothing(),
                nothing(),
                At::Share(line.share),
                move |at| on_change(GridEvent::Border(border.clone(), at.value())),
            );
            let split = if line.stacked { split.stacked() } else { split };
            split
                .known_as(format!("{:?}", line.border))
                .least(line.least[0], line.least[1])
                .usual(At::Share(0.5))
                .on_end(on_event(GridEvent::Settled))
                .look(grid.look.border.clone())
        });
        Self {
            borders: borders.collect(),
            areas,
            known,
            titles,
            parts,
            on_event,
            tabbed: grid.tabbed,
            measures,
            enlarges: grid.enlarge.is_some(),
            look: grid.look,
        }
    }
}

/// The tabs of an area.
fn tabs<'a, Key, Message, R>(
    label: &str,
    all: Vec<Tab<'a, Key, Message, R>>,
    area: &Known<Key>,
    on_event: &OnEvent<'a, Key, Message>,
    with: impl FnOnce(Tabs<'a, Key, Message, R>) -> Tabs<'a, Key, Message, R>,
) -> Element<'a, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone + 'a,
    R: text::Renderer<Font = Font> + 'a,
{
    let [choose, move_to, menu] = [(); 3].map(|()| Rc::clone(on_event));
    let tabs = Tabs::new(label, all, area.chosen.clone(), move |page| {
        choose(GridEvent::Chosen(page))
    });
    let tabs = tabs
        .several()
        .on_move(move |page: Key, at| move_to(GridEvent::Moved(page.clone(), To::Tab(page, at))))
        .on_menu(move |page| menu(GridEvent::Menu(page)));
    with(tabs).into()
}

impl<Key, Message, R> Laid<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn count(&self) -> usize {
        self.known.len()
    }

    /// Whether this area can be seen, and not only the enlarged one.
    fn stands(&self, area: usize) -> bool {
        let large = self.areas.enlarged();
        large.is_none_or(|page| self.known[area].pages.contains(page))
    }

    /// The area that a part belongs to, and whether it is its page.
    fn area_of(&self, part: usize) -> (usize, bool) {
        let heads = 2 * self.count();
        if part < heads {
            (part / 2, false)
        } else {
            (part - heads, true)
        }
    }

    fn page_of(&self, area: usize) -> usize {
        2 * self.count() + area
    }

    fn is_seen(&self, part: usize) -> bool {
        self.stands(self.area_of(part).0)
    }

    fn plan(&self, bounds: Rectangle) -> Plan {
        let mut plan = self.measures.plan(self.areas.part(), bounds);
        if self.areas.enlarged().is_some() {
            for (at, area) in plan.areas.iter_mut().enumerate() {
                if self.stands(at) {
                    *area = bounds;
                }
            }
        }
        plan
    }

    /// What of a page may be seen.
    fn clip(&self, area: Rectangle, viewport: &Rectangle) -> Rectangle {
        let inset = self.look.inset;
        let inside = (area.width.min(area.height) > 2.0 * inset).then(|| area.shrink(inset));
        let seen = inside.and_then(|inside| inside.intersection(viewport));
        seen.unwrap_or_default()
    }

    /// The page that is dragged now, and out of which area.
    fn held(&self, trees: &[Tree], layout: Layout<'_>) -> Option<(usize, Dragged<Key>)> {
        let mut areas = (0..self.count()).filter(|at| self.stands(*at));
        areas.find_map(|at| {
            let bounds = layout.child(2 * at).bounds();
            Some((at, dragged::<Key>(&trees[2 * at], bounds)?))
        })
    }

    /// Where the page would go that is dragged out of the area `from`.
    fn aim(
        &self,
        from: usize,
        held: &Dragged<Key>,
        trees: &[Tree],
        layout: Layout<'_>,
    ) -> Option<Aim<Key>> {
        if held.at_home || self.areas.enlarged().is_some() {
            return None;
        }
        let bounds = layout.bounds();
        let outcome = |to: To<Key>| {
            let shown = self.measures.outcome(&self.areas, &held.key, &to, bounds)?;
            Some(Aim { to, shown })
        };
        if let Some(edge) = outer(bounds, held.at).filter(|_| self.count() > 1) {
            return outcome(To::Outer(edge));
        }
        let plan = self.plan(bounds);
        let at = plan.areas.iter().position(|area| area.contains(held.at))?;
        let goal = &self.known[at].chosen;
        if self.tabbed && at != from {
            let head = 2 * at;
            let place = layout.child(head).bounds();
            if let Some((gap, mark)) = gap_at::<Key>(&trees[head], place, held.at) {
                let aim = outcome(To::Tab(goal.clone(), gap))?;
                return Some(Aim { shown: mark, ..aim });
            }
        }
        if let Some(edge) = self.measures.side(plan.areas[at], held.at) {
            return outcome(To::Beside(goal.clone(), edge));
        }
        if at == from {
            return None;
        }
        outcome(if self.tabbed {
            To::Tab(goal.clone(), usize::MAX)
        } else {
            To::Swap(goal.clone())
        })
    }

    /// Where a key takes the page that shows in this area.
    fn leads(&self, from: usize, edge: Edge, bounds: Rectangle) -> Option<To<Key>> {
        let area = &self.known[from];
        let plan = self.plan(bounds);
        let next = neighbour(&plan.areas, from, edge);
        let next = next.map(|next| self.known[next].chosen.clone());
        let to = if !self.tabbed {
            next.map_or(To::Outer(edge), To::Swap)
        } else if area.pages.len() > 1 && self.measures.has_room(plan.areas[from].size(), edge) {
            To::Beside(area.chosen.clone(), edge)
        } else {
            next.map_or(To::Outer(edge), |next| To::Tab(next, usize::MAX))
        };
        let can = self
            .measures
            .outcome(&self.areas, &area.chosen, &to, bounds);
        can.map(|_| to)
    }

    /// What a key means while the tabs of this area have the keyboard.
    fn key(&self, area: usize, event: &Event, bounds: Rectangle) -> Option<Option<GridEvent<Key>>> {
        let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Pressed::Named(key),
            modifiers,
            repeat,
            ..
        }) = event
        else {
            return None;
        };
        if *modifiers != Modifiers::COMMAND | Modifiers::SHIFT {
            return None;
        }
        let page = self.known[area].chosen.clone();
        let edge = match key {
            Named::ArrowLeft => Edge::Left,
            Named::ArrowRight => Edge::Right,
            Named::ArrowUp => Edge::Top,
            Named::ArrowDown => Edge::Bottom,
            Named::Enter if self.enlarges => {
                let on = self.areas.enlarged().is_none();
                let can = !repeat && self.count() > 1;
                return Some(can.then_some(GridEvent::Enlarged(page, on)));
            }
            _ => return None,
        };
        let can = !repeat && self.areas.enlarged().is_none();
        let to = can.then(|| self.leads(area, edge, bounds)).flatten();
        Some(to.map(|to| GridEvent::Moved(page, to)))
    }

    /// Lays a part out below its area.
    fn lay(&mut self, part: usize, tree: &mut Tree, renderer: &R, size: Size) -> Node {
        let size = Size::new(size.width.max(0.0), size.height.max(0.0));
        let limits = Limits::new(Size::ZERO, size);
        self.parts[part]
            .as_widget_mut()
            .layout(tree, renderer, &limits)
    }
}

impl<Key, Message, R> Widget<Message, Theme, R> for Laid<'_, Key, Message, R>
where
    Key: Clone + PartialEq + 'static,
    Message: Clone,
    R: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Key> {
            known: self.known.iter().map(Known::again).collect(),
            hidden: Vec::new(),
            back: Vec::new(),
            aim: None,
            told: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        let borders = self.borders.iter().map(border_tree);
        self.parts.iter().map(Tree::new).chain(borders).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State<Key>>();
        let old = std::mem::take(&mut state.known);
        let mut trees = std::mem::take(&mut tree.children).into_iter();
        let mut heads: Vec<_> = old
            .iter()
            .map(|_| Some([trees.next(), trees.next()]))
            .collect();
        let mut pages: Vec<_> = old
            .iter()
            .map(|area| area.chosen.clone())
            .zip(trees.by_ref())
            .collect();
        let mut borders: Vec<_> = trees.by_ref().take(old.len().saturating_sub(1)).collect();
        let hidden = std::mem::take(&mut state.hidden);
        let first_hidden = pages.len();
        pages.extend(hidden.iter().cloned().zip(trees));

        // Which of the old areas goes on in each: the one with the same page in sight, so that the
        // focus goes with a page that moves, else one that has a page of it.
        let mut goes_on: Vec<Option<usize>> = Vec::new();
        for area in &self.known {
            let same = old.iter().position(|one| one.chosen == area.chosen);
            goes_on.push(same);
        }
        for (at, area) in self.known.iter().enumerate() {
            if goes_on[at].is_none() {
                let free = |(one, was): (usize, &Known<Key>)| {
                    let is_free = !goes_on.contains(&Some(one));
                    let is_it = was.pages.iter().any(|page| area.pages.contains(page));
                    (is_free && is_it).then_some(one)
                };
                goes_on[at] = old.iter().enumerate().find_map(free);
            }
        }
        let mut children = Vec::with_capacity(4 * self.count());
        for (at, was) in goes_on.into_iter().enumerate() {
            let was = was.and_then(|was| heads[was].take()).unwrap_or_default();
            for (part, tree) in self.parts[2 * at..].iter().zip(was) {
                children.push(followed(part, tree));
            }
        }
        for (at, area) in self.known.iter().enumerate() {
            let place = pages.iter().position(|(page, _)| *page == area.chosen);
            if place.is_some_and(|place| hidden.contains(&pages[place].0) && place >= first_hidden)
            {
                state.back.push(area.chosen.clone());
            }
            let was = place.map(|place| {
                // The others keep their numbers.
                std::mem::replace(&mut pages[place].1, Tree::empty())
            });
            children.push(followed(&self.parts[self.page_of(at)], was));
        }
        borders.truncate(self.borders.len());
        for (at, border) in self.borders.iter().enumerate() {
            match borders.get_mut(at) {
                Some(tree) => {
                    let widget: &dyn Widget<Message, Theme, R> = border;
                    tree.diff(widget);
                    children.push(std::mem::replace(tree, Tree::empty()));
                }
                None => children.push(border_tree(border)),
            }
        }
        for (page, tree) in pages {
            let mut areas = self.known.iter();
            if areas.any(|area| area.chosen != page && area.pages.contains(&page)) {
                state.hidden.push(page);
                children.push(tree);
            }
        }
        state.known = self.known.iter().map(Known::again).collect();
        tree.children = children;
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &Limits) -> Node {
        let size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
        let plan = self.plan(Rectangle::with_size(size));
        let count = self.count();
        let mut nodes = vec![Node::default(); 2 * count];
        let (edge, padding) = (self.look.head, self.look.padding);
        for (at, area) in plan.areas.iter().enumerate() {
            let (head, button) = (2 * at, 2 * at + 1);
            let wide = area.width - 2.0 * edge;
            let room = Size::new(wide, area.height - 2.0 * edge);
            let tree = &mut tree.children;
            nodes[button] = self.lay(button, &mut tree[button], renderer, room);
            let taken = nodes[button].size();
            nodes[head] = self.lay(
                head,
                &mut tree[head],
                renderer,
                Size::new(wide - taken.width, room.height),
            );
            let high = nodes[head].size().height.max(taken.height);
            let corner = area.position() + Vector::new(edge, edge);
            nodes[head].move_to_mut(corner);
            nodes[button].move_to_mut(corner + Vector::new(wide - taken.width, 0.0));
            let above = if high > 0.0 {
                edge + high + padding.top
            } else {
                padding.top
            };
            let inside = Size::new(
                area.width - padding.left - padding.right,
                area.height - above - padding.bottom,
            );
            let page = self.page_of(at);
            let node = self.lay(page, &mut tree[page], renderer, inside);
            nodes.push(node.move_to(area.position() + Vector::new(padding.left, above)));
        }
        for (at, line) in plan.lines.iter().enumerate() {
            let limits = Limits::new(Size::ZERO, line.bounds.size());
            let tree = &mut tree.children[3 * count + at];
            let node = self.borders[at].layout(tree, renderer, &limits);
            nodes.push(node.move_to(line.bounds.position()));
        }
        // What had the focus when another tab covered it does not take it back.
        let back = std::mem::take(&mut tree.state.downcast_mut::<State<Key>>().back);
        for page in back {
            if let Some(at) = self.known.iter().position(|area| area.chosen == page) {
                let part = self.page_of(at);
                let (tree, place) = (&mut tree.children[part], Layout::new(&nodes[part]));
                let page = self.parts[part].as_widget_mut();
                page.operate(tree, place, renderer, &mut Unfocus);
            }
        }
        Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let count = self.count();
        let aim = tree.state.downcast_ref::<State<Key>>().aim.as_ref();
        // The tabs say what is dragged, and also where it goes in their own row.
        if let Some(aim) = aim {
            let area = |page: &Key| self.known.iter().position(|area| area.pages.contains(page));
            let here = match &aim.to {
                To::Tab(page, _) => Here {
                    name: area(page).and_then(|at| self.titles.get(at).cloned()),
                    ..Here::does(Effect::Move)
                },
                _ => Here::does(Effect::Order),
            };
            Report::Over(here).tell(operation, layout.bounds());
        }
        let plan = self.plan(layout.bounds());
        for at in 0..count {
            let stands = self.stands(at);
            if stands {
                let info = Info::new(Role::Region, self.titles[at].clone());
                access::report(operation, None, plan.areas[at], &info, false);
            }
            for part in [2 * at, 2 * at + 1, self.page_of(at)] {
                let (child, place) = (&mut tree.children[part], layout.child(part));
                let part = self.parts[part].as_widget_mut();
                if stands {
                    operation.traverse(&mut |operation| {
                        part.operate(child, place, renderer, operation);
                    });
                } else {
                    // Behind the enlarged one nothing has the focus.
                    part.operate(child, place, renderer, &mut Unfocus);
                }
            }
            if let Some(border) = self.borders.get_mut(at) {
                let at = 3 * count + at;
                let (child, place) = (&mut tree.children[at], layout.child(at));
                if self.areas.enlarged().is_none() {
                    border.operate(child, place, renderer, operation);
                } else {
                    border.operate(child, place, renderer, &mut Unfocus);
                }
            }
        }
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
        let (count, bounds) = (self.count(), layout.bounds());
        let state = tree.state.downcast_mut::<State<Key>>();
        let trees = &mut tree.children;
        let before = self.held(trees, layout);
        if !shell.is_event_captured()
            && before.is_none()
            && let Some(area) = (0..count).find(|at| is_focused::<Key>(&trees[2 * at]))
            && let Some(event) = self.key(area, event, bounds)
        {
            if let Some(event) = event {
                shell.publish((self.on_event)(event));
            }
            shell.capture_event();
            return;
        }

        // The borders first, as in a dock. The one that is held comes before the others.
        let mut cursor = cursor;
        let whole = self.areas.enlarged().is_none();
        let mut borders: Vec<_> = self
            .borders
            .iter_mut()
            .zip(&mut trees[3 * count..])
            .enumerate()
            .filter(|_| whole)
            .map(|(at, (border, tree))| (border, tree, layout.child(3 * count + at)))
            .collect();
        borders.sort_by_key(|(border, tree, place)| {
            let away = mouse::Cursor::Unavailable;
            let held = border.mouse_interaction(tree, *place, away, viewport, renderer);
            held == mouse::Interaction::None
        });
        for (border, tree, place) in borders {
            let theirs = if before.is_some() {
                mouse::Cursor::Unavailable
            } else {
                cursor
            };
            border.update(
                tree, event, place, theirs, renderer, clipboard, shell, viewport,
            );
            let taken = border.mouse_interaction(tree, place, theirs, viewport, renderer);
            if taken != mouse::Interaction::None {
                cursor = mouse::Cursor::Unavailable;
            }
        }

        let plan = self.plan(bounds);
        for part in 0..self.parts.len() {
            if !self.is_seen(part) {
                continue;
            }
            let (area, is_page) = self.area_of(part);
            // The pointer belongs to what is dragged.
            let is_theirs = before
                .as_ref()
                .is_none_or(|(from, _)| *from == area && !is_page);
            let clip = self.clip(plan.areas[area], viewport);
            let (theirs, seen) = match (is_theirs, is_page) {
                (false, _) => (mouse::Cursor::Unavailable, *viewport),
                (true, true) => (within(cursor, &clip), clip),
                (true, false) => (cursor, *viewport),
            };
            let place = layout.child(part);
            self.parts[part].as_widget_mut().update(
                &mut trees[part],
                event,
                place,
                theirs,
                renderer,
                clipboard,
                shell,
                &seen,
            );
        }

        let after = self.held(trees, layout);
        let was = state.aim.as_ref().map(|aim| aim.shown);
        match (before, &after) {
            (_, Some((from, held))) => state.aim = self.aim(*from, held, trees, layout),
            (Some((from, held)), None) => {
                state.aim = None;
                let released = matches!(
                    event,
                    Event::Mouse(mouse::Event::ButtonReleased(Button::Left))
                        | Event::Touch(touch::Event::FingerLifted { .. })
                );
                // A finger may be somewhere else when it goes than with its last move.
                let at = pointer::<Key>(&trees[2 * from]).unwrap_or(held.at);
                let held = Dragged { at, ..held };
                if released && let Some(aim) = self.aim(from, &held, trees, layout) {
                    shell.publish((self.on_event)(GridEvent::Moved(held.key, aim.to)));
                }
            }
            (None, None) => state.aim = None,
        }
        if state.aim.as_ref().map(|aim| aim.shown) != was {
            shell.request_redraw();
        }

        let is_active = |at: usize| {
            let active = self.areas.active();
            active.is_some_and(|page| self.known[at].pages.contains(page))
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let at = cursor.position_over(*viewport);
                let mut areas = (0..count).filter(|at| self.stands(*at));
                let area = at.and_then(|at| areas.find(|area| plan.areas[*area].contains(at)));
                if let Some(area) = area.filter(|area| !is_active(*area)) {
                    let page = self.known[area].chosen.clone();
                    shell.publish((self.on_event)(GridEvent::Active(page)));
                }
            }
            // The window moves the focus after its content saw an event, and draws then.
            Event::Window(window::Event::RedrawRequested(_)) => {
                let mut focused = None;
                for (part, child) in trees.iter_mut().enumerate().take(self.parts.len()) {
                    let (area, _) = self.area_of(part);
                    if focused.is_none()
                        && self.stands(area)
                        && has_focus(&mut self.parts[part], child, layout.child(part), renderer)
                    {
                        focused = Some(area);
                    }
                }
                let page = focused.map(|area| self.known[area].chosen.clone());
                if state.told != page {
                    state.told.clone_from(&page);
                    if let Some(page) = page
                        && focused.is_some_and(|area| !is_active(area))
                    {
                        shell.publish((self.on_event)(GridEvent::Active(page)));
                    }
                }
            }
            _ => {}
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
        let count = self.count();
        if self.held(&tree.children, layout).is_some() {
            return mouse::Interaction::Grabbing;
        }
        if self.areas.enlarged().is_none() {
            let borders = self.borders.iter().zip(&tree.children[3 * count..]);
            let borders = borders.enumerate().map(|(at, (border, tree))| {
                let place = layout.child(3 * count + at);
                border.mouse_interaction(tree, place, cursor, viewport, renderer)
            });
            let border = borders.max().unwrap_or_default();
            if border != mouse::Interaction::None {
                return border;
            }
        }
        let plan = self.plan(layout.bounds());
        let parts = self.parts.iter().enumerate();
        let parts = parts.filter(|(at, _)| self.is_seen(*at));
        let all = parts.map(|(at, part)| {
            let (area, is_page) = self.area_of(at);
            let clip = self.clip(plan.areas[area], viewport);
            let (cursor, seen) = if is_page {
                (within(cursor, &clip), &clip)
            } else {
                (cursor, viewport)
            };
            let (part, place) = (part.as_widget(), layout.child(at));
            part.mouse_interaction(&tree.children[at], place, cursor, seen, renderer)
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
        let (count, bounds) = (self.count(), layout.bounds());
        let plan = self.plan(bounds);
        for (at, area) in plan.areas.iter().enumerate() {
            if !self.stands(at) {
                continue;
            }
            let active = self.areas.active();
            let active = active.filter(|page| self.known[at].pages.contains(page));
            let status = AreaStatus {
                active: count > 1 && active.is_some(),
            };
            let card = self.look.area.style(theme, status);
            container::draw_background(renderer, &card, *area);
            let style = renderer::Style {
                text_color: card.text_color.unwrap_or(style.text_color),
            };
            let clip = self.clip(*area, viewport);
            if clip.width <= 0.0 || clip.height <= 0.0 {
                continue;
            }
            let page = self.page_of(at);
            renderer.with_layer(clip, |renderer| {
                let cursor = within(cursor, &clip);
                let (part, tree) = (self.parts[page].as_widget(), &tree.children[page]);
                let place = layout.child(page);
                part.draw(tree, renderer, theme, &style, place, cursor, &clip);
            });
            // Tabs that have no room lie over the page and not beside the area.
            let Some(seen) = area.intersection(viewport) else {
                continue;
            };
            renderer.with_layer(seen, |renderer| {
                for head in [2 * at, 2 * at + 1] {
                    let (part, tree) = (self.parts[head].as_widget(), &tree.children[head]);
                    let place = layout.child(head);
                    part.draw(tree, renderer, theme, &style, place, cursor, &seen);
                }
            });
        }
        if self.areas.enlarged().is_none() {
            for (at, border) in self.borders.iter().enumerate() {
                let at = 3 * count + at;
                let (tree, place) = (&tree.children[at], layout.child(at));
                border.draw(tree, renderer, theme, style, place, cursor, viewport);
            }
        }
        if let Some(aim) = &tree.state.downcast_ref::<State<Key>>().aim {
            let mut goal = self.look.goal.style(theme, ());
            if aim.shown.width <= MARK {
                // Between two tabs there is only room for the edge.
                goal.background = Some(goal.border.color.into());
            }
            renderer.with_layer(bounds, |renderer| {
                container::draw_background(renderer, &goal, aim.shown);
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
        let seen: Vec<_> = (0..self.parts.len()).map(|at| self.is_seen(at)).collect();
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let above = parts.zip(layout.children()).zip(seen);
        let above = above.filter_map(|(((part, tree), place), seen)| {
            let part = part.as_widget_mut();
            seen.then(|| part.overlay(tree, place, renderer, viewport, moved))?
        });
        let above: Vec<_> = above.collect();
        (!above.is_empty()).then(|| overlay::Group::with_children(above).overlay())
    }
}

impl<Key: Clone> Known<Key> {
    fn again(&self) -> Self {
        Self {
            pages: self.pages.clone(),
            chosen: self.chosen.clone(),
        }
    }
}

/// The pointer for a page: only where that is drawn. What is dragged goes on outside.
fn within(cursor: mouse::Cursor, clip: &Rectangle) -> mouse::Cursor {
    if cursor.land().is_over(*clip) {
        cursor
    } else {
        cursor.levitate()
    }
}

fn border_tree<Message: Clone, R: iced_core::Renderer>(border: &Split<'_, Message, R>) -> Tree {
    let widget: &dyn Widget<Message, Theme, R> = border;
    Tree::new(widget)
}

/// The tree of a part, which goes on when there is one.
fn followed<Message, R: iced_core::Renderer>(
    part: &Element<'_, Message, R>,
    tree: Option<Tree>,
) -> Tree {
    let Some(mut tree) = tree else {
        return Tree::new(part);
    };
    tree.diff(part);
    tree
}
