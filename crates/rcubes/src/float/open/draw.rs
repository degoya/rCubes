//! How the rows of a menu look.

use iced_core::{Font, Point, Rectangle, Size, Theme, border, renderer, text};

use super::{Open, lead};
use crate::float::{Entry, Item, paint};
use crate::focus::{mark, place as label_place};
use crate::icon::{Glyph, Icon};
use crate::input::dots;
use crate::look::{self, BarStatus, Letters, MenuStyle, draw_bar};
use crate::text::{Cut, shorten};
use crate::theme::{Colors, RADIUS, RING_WIDTH, Role};

/// The mark at the right of a menu that scrolls.
const THUMB: f32 = 3.0;

/// How wide the parts of a menu are.
pub(super) struct Columns {
    lead: f32,
    /// The marks, the icon and the words.
    words: f32,
    /// The keys, 0 where no entry has any.
    keys: f32,
}

impl Columns {
    fn gap(&self, look: &look::Menu) -> f32 {
        if self.keys > 0.0 {
            look.keys + self.keys
        } else {
            0.0
        }
    }

    pub(super) fn width(&self, look: &look::Menu) -> f32 {
        self.words + self.gap(look) + 2.0 * (look.padding + look.sides)
    }
}

impl<Message: Clone> Open<'_, Message> {
    pub(super) fn columns(&self, at: usize) -> Columns {
        let items = self.rows(at);
        let lead = lead(items, self.icon().0 + self.shape.look.icon.1);
        let (mut words, mut keys) = (0.0_f32, 0.0_f32);
        for (item, (label, key)) in items.iter().zip(&self.state.levels[at].widths) {
            let lead = if matches!(item, Item::Entry(_)) {
                lead
            } else {
                0.0
            };
            words = words.max(lead + label);
            keys = keys.max(*key);
        }
        // A whole dot more than needed, so that rounding shortens nothing.
        Columns {
            lead,
            words: words.ceil() + 1.0,
            keys: keys.ceil(),
        }
    }

    pub(super) fn draw_level<Renderer>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        at: usize,
        menu: Rectangle,
    ) where
        Renderer: text::Renderer<Font = Font>,
    {
        let colors = Colors::of(theme);
        let look = self.shape.look;
        let style = look.paint.style(theme, ());
        paint::card(renderer, menu, &style.card);
        let inner = self.inner(menu);
        let columns = self.columns(at);
        let covered = self.covered(at, menu);
        let level = &self.state.levels[at];
        let deepest = at + 1 == self.state.levels.len();
        renderer.with_layer(inner, |renderer| {
            let items = self.rows(at);
            for (row, place) in self.places(at, menu) {
                if place.intersection(&inner).is_none() {
                    continue;
                }
                match &items[row] {
                    Item::Entry(entry) => {
                        let here = level.cursor == Some(row);
                        if here || level.open == Some(row) {
                            // The edge of the card stays to be seen beside it.
                            let edge = if self.shape.typed.is_some() {
                                (style.card.border.width - look.padding).max(0.0)
                            } else {
                                0.0
                            };
                            let ground = renderer::Quad {
                                bounds: place.shrink([0.0, edge]),
                                border: style.lit_border,
                                ..renderer::Quad::default()
                            };
                            renderer.fill_quad(ground, style.lit);
                        }
                        if look.ring && here && deepest && !self.state.pointer {
                            let ring = renderer::Quad {
                                bounds: place,
                                border: border::rounded(RADIUS)
                                    .width(RING_WIDTH)
                                    .color(colors.get(Role::Text)),
                                ..renderer::Quad::default()
                            };
                            renderer.fill_quad(ring, iced_core::Color::TRANSPARENT);
                        }
                        // What was not measured is measured to be shortened.
                        let unknown = (f32::INFINITY, 0.0);
                        let widths = level.widths.get(row).copied().unwrap_or(unknown);
                        let lit = here || level.open == Some(row);
                        let paint = (theme, &style, lit);
                        let columns = (&columns, covered);
                        self.draw_entry(renderer, paint, (entry, widths), columns, place);
                    }
                    Item::Heading(words) => {
                        let set = self.set(true, renderer.default_font());
                        let at = Point::new(place.x + look.sides, place.center_y());
                        let room = place.width - 2.0 * look.sides;
                        let words = fitted::<Renderer>(words, set, room);
                        paint::write(renderer, words, set, (at, style.heading), place);
                    }
                    Item::Line => {
                        let (height, sides) = look.line;
                        let y = place.y + (height / 2.0).floor();
                        let size = Size::new(place.width - 2.0 * sides, 1.0);
                        let line = Rectangle::new(Point::new(place.x + sides, y), size);
                        paint::fill(renderer, line, 0.0, style.line);
                    }
                }
            }
        });
        let farthest = self.farthest(at, menu);
        let own = self.shape.typed.and_then(|typed| typed.bar);
        if let Some(((track, extent), (_, paint))) = self.bar(at, menu).zip(own) {
            let status = match (self.state.grip, self.state.over_bar) {
                (Some(_), _) => BarStatus::Dragged,
                (None, true) => BarStatus::Hovered,
                (None, false) => BarStatus::Resting,
            };
            let (start, length) = extent.thumb(track.height);
            let thumb = Rectangle {
                y: track.y + start,
                height: length,
                ..track
            };
            renderer.with_layer(menu, |renderer| {
                draw_bar(renderer, &paint.style(theme, status), track, thumb);
            });
        } else if farthest > 0.0 {
            let share = inner.height / (inner.height + farthest);
            let way = inner.height * (1.0 - share) * level.offset / farthest;
            let corner = Point::new(menu.x + menu.width - THUMB - 1.0, inner.y + way);
            let thumb = Rectangle::new(corner, Size::new(THUMB, inner.height * share));
            paint::fill(renderer, thumb, THUMB / 2.0, style.thumb);
        }
    }

    fn draw_entry<Renderer>(
        &self,
        renderer: &mut Renderer,
        (theme, style, lit): (&Theme, &MenuStyle, bool),
        (entry, (width, keys)): (&Entry<Message>, (f32, f32)),
        (columns, covered): (&Columns, f32),
        place: Rectangle,
    ) where
        Renderer: text::Renderer<Font = Font>,
    {
        let look = self.shape.look;
        let size = self.state.size;
        let set = self.set(false, renderer.default_font());
        let icon_size = self.icon();
        let (ink, soft, tick) = if !entry.is_enabled() {
            (style.disabled, style.disabled, style.disabled)
        } else if lit {
            (style.lit_text, style.keys, style.tick)
        } else {
            (style.text, style.keys, style.tick)
        };
        if look.dots && !entry.is_enabled() {
            // Not by colour alone. A little smaller, so that two of them do not touch.
            dots::draw(renderer, &Colors::of(theme), place.shrink(1.0), RADIUS);
        }
        let middle = place.center_y();
        // The software renderer clips a text only where it is smaller than its layer, so the clip
        // is the row and not the menu.
        let mut sign = |x: f32, icon: Glyph, ink| {
            let words = icon.code.to_string();
            let set = (icon_size, icon.font, look.shaping);
            paint::write(renderer, words, set, (Point::new(x, middle), ink), place);
        };
        let start = place.x + look.sides;
        let words = start + columns.lead;
        if entry.checked == Some(true) {
            sign(start, Icon::Confirm.into(), tick);
        }
        if let Some(icon) = entry.icon {
            sign(words - icon_size.0 - look.icon.1, icon, ink);
        }
        let end = place.x + place.width - covered - look.sides;
        let behind = if keys > 0.0 { look.keys + keys } else { 0.0 };
        let room = end - behind - words;
        let label = &entry.label.text;
        let shown = if width > room + 0.5 {
            fitted::<Renderer>(label, set, room)
        } else {
            label.clone()
        };
        let whole = shown == *label;
        // Of a shortened text all but its last sign is there.
        let count = shown.chars().count() - usize::from(!whole).min(shown.chars().count());
        // Only for the rows in sight, because many may be found.
        let query = self.shape.typed.and_then(|typed| typed.marks);
        if let Some(query) = query {
            let laid = paint::laid::<Renderer>(&shown, set);
            for part in query.marks(label) {
                let letters = part.start..part.end.min(count);
                if letters.is_empty() {
                    continue;
                }
                // Not measured from the left: some scripts begin at the right.
                for seen in label_place(&laid, &shown, letters) {
                    let line = (size.0 * 1.3).min(place.height);
                    let corner = Point::new(words + seen.x, middle - line / 2.0);
                    mark(
                        renderer,
                        theme,
                        Rectangle::new(corner, Size::new(seen.width, line)),
                    );
                }
            }
        }
        let at = Point::new(words, middle);
        paint::write(renderer, shown, set, (at, ink), place);
        let underlined = match look.letters {
            // Like the ring.
            Letters::Keyboard => !self.state.pointer,
            Letters::Always => true,
            Letters::Never => false,
        };
        if let Some(letter) = entry.label.at.filter(|_| whole && underlined) {
            let part = |count| label.chars().take(count).collect::<String>();
            let width = |count| paint::width::<Renderer>(&part(count), set);
            let (from, to) = (width(letter), width(letter + 1));
            // As iced underlines: a little below the foot of the letters.
            let corner = Point::new(words + from, middle + size.0 * 0.42);
            let line = Rectangle::new(corner, Size::new(to - from, 1.0));
            paint::fill(renderer, line, 0.0, ink);
        }
        if keys > 0.0 {
            let (shown, set) = self.keys(entry, set);
            let ink = if entry.opens().is_some() { ink } else { soft };
            let at = Point::new(end - keys, middle);
            paint::write(renderer, shown.to_owned(), set, (at, ink), place);
        }
    }
}

/// The words, shortened where they have too little room.
fn fitted<R: text::Renderer>(words: &str, set: paint::Set<R::Font>, room: f32) -> String {
    let fits = |part: &str| paint::width::<R>(part, set) <= room + 0.5;
    shorten(words, Cut::End, fits).unwrap_or_else(|| words.to_owned())
}
