//! How the rows of a menu look.

use iced_core::{Color, Font, Point, Rectangle, Size, Theme, border, renderer, text};

use super::Open;
use crate::float::{Entry, Item, paint};
use crate::focus::{mark, place as label_place};
use crate::icon::{Glyph, Pictures};
use crate::input::dots;
use crate::look::{self, BarStatus, Letters, MenuStyle, draw_bar};
use crate::shortcut::caps;
use crate::theme::{Colors, EDGE, RADIUS, RING_WIDTH, Role};

/// The mark at the right of a menu that scrolls.
const THUMB: f32 = 3.0;

/// The bar beside the entry that is on, in a menu without ticks: how wide it is, and how far it is from the
/// edge, inside of the ring.
const BAR: (f32, f32) = (3.0, 3.0);

/// So much of the ground of the lit entry has the one under the pointer, while the program has the keyboard
/// on another one.
const PALE: f32 = 0.5;

/// How wide the parts of a menu are.
pub(super) struct Columns {
    pub(super) lead: f32,
    /// How large a picture is, or the icon in its place.
    picture: Size,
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
        let lead = self.lead(items);
        let (mut words, mut keys) = (0.0_f32, 0.0_f32);
        for (item, (label, key)) in items.iter().zip(&self.state.levels[at].widths) {
            let lead = if matches!(item, Item::Entry(_)) {
                lead
            } else {
                0.0
            };
            if label.is_finite() {
                words = words.max(lead + label);
            }
            keys = keys.max(*key);
        }
        // A whole dot more than needed, so that rounding shortens nothing.
        let mut columns = Columns {
            lead,
            picture: self.picture(items),
            words: words.ceil() + 1.0,
            keys: keys.ceil(),
        };
        let wish = self.state.levels[at].wish;
        if wish > 0.0 {
            // A reason stands below the keys, too.
            let least = lead + wish + 1.0 - columns.gap(self.shape.look);
            columns.words = columns.words.max(least);
        }
        columns
    }

    pub(super) fn draw_level<'p, Renderer>(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        (at, menu): (usize, Rectangle),
        pictures: Option<&Pictures<'p, Renderer>>,
    ) where
        Renderer: text::Renderer<Font = Font> + 'p,
    {
        let colors = Colors::of(theme);
        let look = self.shape.look;
        let style = look.paint.style(theme, ());
        paint::card(renderer, menu, &style.card);
        let inner = self.inner(at, menu);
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
                        // The keyboard is on it, or the pointer.
                        let led = self.state.lit.as_ref();
                        let pointed = level.cursor == Some(row);
                        // An entry that the pointer is on has a ground of its own when the program wants it,
                        // or when the program has the keyboard on another one.
                        let pale = pointed
                            && (led.is_some() || (look.hovered.is_some() && self.state.pointer));
                        let lit =
                            level.open == Some(row) || level.lit == Some(row) || (pointed && !pale);
                        let ringed = match led {
                            Some(_) => self.state.ring && self.state.ends(at, row),
                            None => pointed && deepest && !self.state.pointer,
                        };
                        let on = !look.ticks && entry.checked == Some(true);
                        // The edge of the card stays to be seen beside it.
                        let edge = if self.shape.typed.is_some() {
                            (style.card.border.width - look.padding).max(0.0)
                        } else {
                            0.0
                        };
                        if on {
                            let ground = renderer::Quad {
                                bounds: place.shrink([0.0, edge]),
                                border: border::rounded(style.lit_border.radius),
                                ..renderer::Quad::default()
                            };
                            renderer.fill_quad(ground, style.on);
                        }
                        if lit || pale {
                            let ground = renderer::Quad {
                                bounds: place.shrink([0.0, edge]),
                                border: if lit {
                                    style.lit_border
                                } else {
                                    border::rounded(style.lit_border.radius)
                                },
                                ..renderer::Quad::default()
                            };
                            let color = if lit {
                                style.lit
                            } else {
                                match &look.hovered {
                                    Some(paint) => paint.style(theme, ()),
                                    None => style.lit.scale_alpha(PALE),
                                }
                            };
                            renderer.fill_quad(ground, color);
                        }
                        if on && look.bar {
                            // Also on the entry that the pointer or the keyboard is on.
                            let grounds = [Role::Background, Role::Surface, Role::Selection]
                                .map(|role| colors.get(role));
                            let ink = colors.get(Role::Accent).readable(&grounds, EDGE);
                            let bar = Rectangle {
                                x: place.x + BAR.1,
                                y: place.y + 2.0 * BAR.1,
                                width: BAR.0,
                                height: place.height - 4.0 * BAR.1,
                            };
                            paint::fill(renderer, bar, BAR.0 / 2.0, ink.into());
                        }
                        if look.ring && ringed {
                            let ring = renderer::Quad {
                                bounds: place,
                                border: border::rounded(RADIUS)
                                    .width(RING_WIDTH)
                                    .color(colors.get(Role::Text)),
                                ..renderer::Quad::default()
                            };
                            renderer.fill_quad(ring, Color::TRANSPARENT);
                        }
                        // What was not measured is measured to be shortened.
                        let unknown = (f32::INFINITY, 0.0);
                        let widths = level.widths.get(row).copied().unwrap_or(unknown);
                        let widths = if level.widths.is_empty() && entry.at_edge().is_some() {
                            let words = self.set(false, renderer.default_font());
                            (widths.0, self.behind::<Renderer>(entry, words))
                        } else {
                            widths
                        };
                        let paint = (theme, &style, lit);
                        let columns = (&columns, covered);
                        // The words stay in the middle of their own line.
                        let line = Rectangle {
                            height: place.height - level.reason(row),
                            ..place
                        };
                        if look.dots && !entry.is_enabled() {
                            // Not by colour alone. A little smaller, so that two of them do not touch.
                            dots::draw(renderer, &colors, place.shrink(1.0), RADIUS);
                        }
                        self.draw_entry(
                            renderer,
                            paint,
                            (entry, widths),
                            columns,
                            (line, pictures),
                        );
                        if let Some(reason) = entry.hindrance().filter(|_| look.reasons) {
                            let left = place.x + look.sides + columns.0.lead;
                            let room = self.reason_place(at, row, left, place);
                            let words = self.set(false, renderer.default_font());
                            Self::write_reason(renderer, reason, words, style.keys, room, place);
                        }
                    }
                    Item::Heading(words) => {
                        let set = self.set(true, renderer.default_font());
                        let y = place.center_y() + look.heading_down;
                        let at = Point::new(place.x + look.sides, y);
                        let room = place.width - 2.0 * look.sides;
                        let words = paint::fitted::<Renderer>(words, set, room);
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
        self.draw_foot(renderer, &style, at, menu);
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
            let corner = Point::new(menu.x + menu.width - THUMB - look.thumb, inner.y + way);
            let thumb = Rectangle::new(corner, Size::new(THUMB, inner.height * share));
            paint::fill(renderer, thumb, THUMB / 2.0, style.thumb);
        }
    }

    /// The words below the rows, with the line above them.
    fn draw_foot<Renderer: text::Renderer<Font = Font>>(
        &self,
        renderer: &mut Renderer,
        style: &MenuStyle,
        at: usize,
        menu: Rectangle,
    ) {
        let Some(foot) = self.footed(at) else {
            return;
        };
        let look = self.shape.look;
        let place = self.foot_place(at, menu);
        let line = Rectangle {
            x: place.x + look.line.1,
            width: place.width - 2.0 * look.line.1,
            height: 1.0,
            ..place
        };
        paint::fill(renderer, line, 0.0, style.line);
        let middle = place.y + 1.0 + (place.height - 1.0) / 2.0;
        let start = place.x + look.sides;
        if let Some(sign) = foot.sign {
            let set = (self.icon(), sign.font, look.shaping);
            let at = (Point::new(start, middle), style.keys);
            paint::write(renderer, sign.code.to_string(), set, at, place);
        }
        let (_, font, shaping) = self.set(false, renderer.default_font());
        let set = (self.foot_size(), font, shaping);
        let start = start + self.foot_sign();
        let room = place.x + place.width - look.sides - start;
        let words = paint::fitted::<Renderer>(&foot.words, set, room);
        let at = (Point::new(start, middle), style.keys);
        paint::write(renderer, words, set, at, place);
    }

    fn draw_entry<'p, Renderer>(
        &self,
        renderer: &mut Renderer,
        (theme, style, lit): (&Theme, &MenuStyle, bool),
        (entry, (width, keys)): (&Entry<Message>, (f32, f32)),
        (columns, covered): (&Columns, f32),
        (place, pictures): (Rectangle, Option<&Pictures<'p, Renderer>>),
    ) where
        Renderer: text::Renderer<Font = Font> + 'p,
    {
        let look = self.shape.look;
        let plain = self.set(false, renderer.default_font());
        let set = Self::own(entry, plain);
        let indent = Self::indent::<Renderer>(entry, plain);
        let size = set.0;
        let icon_size = self.icon();
        let (ink, soft, tick) = if !entry.is_enabled() {
            (style.disabled, style.disabled, style.disabled)
        } else if lit {
            (style.lit_text, style.keys, style.tick)
        } else if !look.ticks && entry.checked == Some(true) {
            (style.on_text, style.keys, style.tick)
        } else {
            (style.text, style.keys, style.tick)
        };
        let middle = place.center_y();
        let start = place.x + look.sides;
        let dot = entry.more().dot;
        let ticked = look.ticks && entry.checked == Some(true);
        if ticked && dot {
            let side = (icon_size.0 * 0.4).round();
            let corner = Point::new(start + (icon_size.0 - side) / 2.0, middle - side / 2.0);
            let spot = Rectangle::new(corner, Size::new(side, side));
            paint::fill(renderer, spot, side / 2.0, tick);
        }
        // The software renderer clips a text only where it is smaller than its layer, so the clip
        // is the row and not the menu.
        let mut sign = |x: f32, icon: Glyph, ink| {
            let words = icon.code.to_string();
            let set = (icon_size, icon.font, look.shaping);
            paint::write(renderer, words, set, (Point::new(x, middle), ink), place);
        };
        let words = start + columns.lead + indent;
        if ticked && !dot {
            sign(start, look.tick, tick);
        }
        let end = place.x + place.width - covered - look.sides;
        // In a list as wide as its field the words at the edge leave the others at least half.
        let edged = self.shape.typed.is_some() && entry.at_edge().is_some();
        let most = ((end - words) / 2.0).max(0.0);
        let cut = edged && keys > most;
        let keys = if cut { most } else { keys };
        let arrow = entry.leads();
        if let Some(icon) = entry.more().sign {
            // Before the arrow, which belongs to the edge.
            let x = if arrow { end - keys } else { end - icon_size.0 };
            sign(x, icon, style.keys);
        }
        let size_of = columns.picture;
        let picture = words - size_of.width - look.icon.1;
        if let Some(color) = entry.more().swatch {
            let side = icon_size.0 - 2.0;
            let corner = Point::new(picture + 1.0, middle - side / 2.0);
            let edge = if look.spot_edge { 1.0 } else { 0.0 };
            let spot = renderer::Quad {
                bounds: Rectangle::new(corner, Size::new(side, side)),
                border: border::rounded(side / 2.0).width(edge).color(style.keys),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(spot, color);
        } else if let Some((number, pictures)) = entry.more().picture.zip(pictures) {
            let corner = Point::new(picture, middle - size_of.height / 2.0);
            let spot = Rectangle::new(corner, size_of);
            let style = renderer::Style { text_color: ink };
            pictures.draw(renderer, theme, &style, (number, spot), &place);
        } else if let Some(icon) = entry.icon {
            sign(picture, icon, ink);
        }
        let behind = if keys <= 0.0 {
            0.0
        } else if look.keys_column && columns.keys > 0.0 {
            columns.gap(look)
        } else {
            look.keys + keys
        };
        let room = end - behind - words;
        let label = &entry.label.text;
        let detail = self.detail::<Renderer>(entry, plain);
        let shown = if width - indent - detail > room + 0.5 {
            paint::fitted::<Renderer>(label, set, room)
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
        if detail > 0.0 {
            let from = paint::width::<Renderer>(&shown, set) + look.icon.1;
            // Less than a letter and its dots says nothing.
            if room - from > size.0 {
                let more = &entry.more().detail;
                let more = paint::fitted::<Renderer>(more, plain, room - from);
                let at = Point::new(words + from, middle);
                paint::write(renderer, more, plain, (at, soft), place);
            }
        }
        paint::write(renderer, shown, set, (at, ink), place);
        let underlined = match look.letters {
            // Like the ring.
            Letters::Keyboard => !self.state.pointer,
            Letters::Always => true,
            Letters::Held => self.state.held,
            Letters::Never => false,
        } && !self.state.seeks;
        if let Some(letter) = entry
            .label
            .at
            .filter(|at| underlined && (whole || (look.underline.is_some() && *at < count)))
        {
            let part = |count| label.chars().take(count).collect::<String>();
            let width = |count| paint::width::<Renderer>(&part(count), set);
            let from = width(letter);
            let long = if look.underline.is_some() {
                // The letter alone, without what the one before it takes away.
                let alone: String = label.chars().skip(letter).take(1).collect();
                paint::width::<Renderer>(&alone, set).max(1.0)
            } else {
                width(letter + 1) - from
            };
            // As iced underlines: a little below the foot of the letters.
            let y = match look.underline {
                Some(below) => (middle + below).round(),
                None => middle + size.0 * 0.42,
            };
            let corner = Point::new(words + from, y);
            let line = Rectangle::new(corner, Size::new(long, 1.0));
            paint::fill(renderer, line, 0.0, ink);
        }
        if keys > 0.0 {
            let (shown, set) = self.keys(entry, plain);
            let ink = if entry.opens().is_some() && look.deeper.is_none() {
                ink
            } else {
                soft
            };
            let after = if entry.more().sign.is_some() && arrow {
                icon_size.0 + look.icon.1
            } else {
                0.0
            };
            let at = Point::new(end - keys + after, middle);
            if look.drawn_keys && !arrow && entry.at_edge().is_none() {
                caps::draw(renderer, theme, &shown, set, (at, ink), place);
            } else {
                let shown = if cut {
                    paint::fitted::<Renderer>(&shown, set, keys)
                } else {
                    shown.into_owned()
                };
                paint::write(renderer, shown, set, (at, ink), place);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mark lies in the room beside the words, so a menu that scrolls need not be wider for it.
    #[test]
    fn the_mark_of_a_menu_that_scrolls_is_beside_its_words() {
        let usual = look::Menu::usual(crate::theme::Density::default());
        let own = look::Menu::new(MenuStyle::of);
        for look in [usual, own] {
            assert!(THUMB + look.thumb <= look.padding + look.sides);
        }
    }
}
