//! How the rows of a menu look.

use iced_core::{Font, Point, Rectangle, Size, Theme, border, renderer, text};

use super::{ARROW, KEYS_GAP, LINE, Open, PADDING, ROW_PADDING, inner, lead};
use crate::float::{Entry, Item, paint};
use crate::icon::{FAMILY, Icon};
use crate::text::{Cut, shorten};
use crate::theme::{Colors, RADIUS, RADIUS_LARGE, RING_WIDTH, Role, space};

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
    fn gap(&self) -> f32 {
        if self.keys > 0.0 {
            KEYS_GAP + self.keys
        } else {
            0.0
        }
    }

    pub(super) fn width(&self) -> f32 {
        self.words + self.gap() + 2.0 * (PADDING + ROW_PADDING)
    }
}

impl<Message: Clone> Open<'_, Message> {
    pub(super) fn columns(&self, at: usize) -> Columns {
        let items = self.rows(at);
        let lead = lead(items, self.state.size);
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
        let color = |role| colors.get(role).into();
        paint::card(renderer, theme, menu, RADIUS_LARGE);
        let inner = inner(menu);
        let columns = self.columns(at);
        let level = &self.state.levels[at];
        let deepest = at + 1 == self.state.levels.len();
        renderer.with_layer(inner, |renderer| {
            for (row, item) in self.rows(at).iter().enumerate() {
                let place = self.place(at, menu, row);
                if place.intersection(&inner).is_none() {
                    continue;
                }
                match item {
                    Item::Entry(entry) => {
                        let here = level.cursor == Some(row);
                        if here || level.open == Some(row) {
                            paint::fill(renderer, place, RADIUS, color(Role::Selection));
                        }
                        if here && deepest && !self.state.pointer {
                            let ring = renderer::Quad {
                                bounds: place,
                                border: border::rounded(RADIUS)
                                    .width(RING_WIDTH)
                                    .color(colors.get(Role::Text)),
                                ..renderer::Quad::default()
                            };
                            renderer.fill_quad(ring, iced_core::Color::TRANSPARENT);
                        }
                        let widths = level.widths.get(row).copied().unwrap_or_default();
                        self.draw_entry(renderer, &colors, (entry, widths), &columns, place);
                    }
                    Item::Heading(words) => {
                        let style = (self.state.size, renderer.default_font());
                        let at = Point::new(place.x + ROW_PADDING, place.center_y());
                        let room = place.width - 2.0 * ROW_PADDING;
                        let words = fitted::<Renderer>(words, style, room);
                        let ink = color(Role::TextMuted);
                        paint::write(renderer, words, style, (at, ink), place);
                    }
                    Item::Line => {
                        let corner = Point::new(place.x, place.y + (LINE / 2.0).floor());
                        let line = Rectangle::new(corner, Size::new(place.width, 1.0));
                        paint::fill(renderer, line, 0.0, color(Role::Border));
                    }
                }
            }
        });
        let farthest = self.farthest(at, menu);
        if farthest > 0.0 {
            let share = inner.height / (inner.height + farthest);
            let way = inner.height * (1.0 - share) * level.offset / farthest;
            let corner = Point::new(menu.x + menu.width - THUMB - 1.0, inner.y + way);
            let thumb = Rectangle::new(corner, Size::new(THUMB, inner.height * share));
            paint::fill(renderer, thumb, THUMB / 2.0, color(Role::TextMuted));
        }
    }

    fn draw_entry<Renderer>(
        &self,
        renderer: &mut Renderer,
        colors: &Colors,
        (entry, (width, keys)): (&Entry<Message>, (f32, f32)),
        columns: &Columns,
        place: Rectangle,
    ) where
        Renderer: text::Renderer<Font = Font>,
    {
        let size = self.state.size;
        let style = (size, renderer.default_font());
        let icons = (size, FAMILY);
        let muted: iced_core::Color = colors.get(Role::TextMuted).into();
        let (ink, soft) = if entry.is_enabled() {
            (colors.get(Role::Text).into(), muted)
        } else {
            (muted.scale_alpha(0.7), muted.scale_alpha(0.7))
        };
        let middle = place.center_y();
        // The software renderer clips a text only where it is smaller than its layer, so the clip
        // is the row and not the menu.
        let mut sign = |x: f32, icon: Icon| {
            let words = icon.glyph().to_string();
            paint::write(renderer, words, icons, (Point::new(x, middle), ink), place);
        };
        let start = place.x + ROW_PADDING;
        let words = start + columns.lead;
        if entry.checked == Some(true) {
            sign(start, Icon::Confirm);
        }
        if let Some(icon) = entry.icon {
            sign(words - size.0 - space::SMALL, icon);
        }
        let end = place.x + place.width - ROW_PADDING;
        let behind = if keys > 0.0 { KEYS_GAP + keys } else { 0.0 };
        let room = end - behind - words;
        let label = &entry.label.text;
        let shown = if width > room + 0.5 {
            fitted::<Renderer>(label, style, room)
        } else {
            label.clone()
        };
        let whole = shown == *label;
        let at = Point::new(words, middle);
        paint::write(renderer, shown, style, (at, ink), place);
        // The letters show for the keyboard, like the ring.
        if let Some(letter) = entry.label.at.filter(|_| whole && !self.state.pointer) {
            let part = |count| label.chars().take(count).collect::<String>();
            let width = |count| paint::width::<Renderer>(&part(count), size, style.1);
            let (from, to) = (width(letter), width(letter + 1));
            // As iced underlines: a little below the foot of the letters.
            let corner = Point::new(words + from, middle + size.0 * 0.42);
            let line = Rectangle::new(corner, Size::new(to - from, 1.0));
            paint::fill(renderer, line, 0.0, ink);
        }
        if keys > 0.0 {
            let (keys_shown, ink) = if entry.opens().is_some() {
                (ARROW.to_owned(), ink)
            } else {
                (entry.shortcut.clone(), soft)
            };
            let at = Point::new(end - keys, middle);
            paint::write(renderer, keys_shown, style, (at, ink), place);
        }
    }
}

/// The words, shortened where they have too little room.
fn fitted<R: text::Renderer>(
    words: &str,
    style: (iced_core::Pixels, R::Font),
    room: f32,
) -> String {
    let fits = |part: &str| paint::width::<R>(part, style.0, style.1) <= room + 0.5;
    shorten(words, Cut::End, fits).unwrap_or_else(|| words.to_owned())
}
