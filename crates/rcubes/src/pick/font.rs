//! One of many fonts.

use std::fmt;
use std::sync::Arc;

use iced_core::alignment::Vertical;
use iced_core::text::{LineHeight, Renderer, Shaping};
use iced_core::widget::Id;
use iced_core::{Font, Length, Point, Size, Theme, border};
use iced_widget::text::Style;
use iced_widget::{Column, Row, container};

use crate::Element;
use crate::float::{Combo, Select};
use crate::focus::{Label, Marked};
use crate::input::{Field, Tick};
use crate::layout::{Lay, Placed};
use crate::look::{self, Listed};
use crate::text::{Cut, muted, shortened};
use crate::theme::{Colors, Density, RADIUS, Role, space};

/// The room of the sample. The largest letters stand in it, so nothing moves when the size does.
const SAMPLE: f32 = 96.0;
/// Its letters are never larger, so that a line fits.
const LARGEST: f32 = 72.0;
/// The field for the size, and how wide the name is at least beside it.
const SIZE: f32 = 96.0;
const NAME: f32 = 156.0;

/// A font that can be picked: its name, and what iced draws it with.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    name: Arc<str>,
    font: Font,
    letters: bool,
}

impl Face {
    /// A font with letters. Its name is written in itself.
    pub fn new(name: impl Into<Arc<str>>, font: Font) -> Self {
        Self {
            name: name.into(),
            font,
            letters: true,
        }
    }

    /// It has no letters but signs, so its name is written in the font of the program.
    #[must_use]
    pub fn symbols(mut self) -> Self {
        self.letters = false;
        self
    }

    /// The name that is shown, searched for, and saved by the program.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What iced draws it with.
    pub fn font(&self) -> Font {
        self.font
    }
}

impl fmt::Display for Face {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// A choice of fonts, made by [`font`].
pub struct FontPicker<'a, Message> {
    label: Marked,
    fonts: &'a [Face],
    chosen: &'a str,
    on_choose: Box<dyn Fn(Face) -> Message + 'a>,
    missing: String,
    placeholder: String,
    empty: String,
    size: Option<Field<'a, Message>>,
    sample: Option<(String, f32)>,
    beside: Option<Tick<Message>>,
    note: Option<String>,
    enabled: bool,
    id: Option<Id>,
    density: Density,
    width: Length,
    look: Option<look::Fonts>,
}

/// A [choice with a search](crate::float::Combo) for one of many fonts. Each is written in itself in
/// the list. `chosen` is the name of the one that is used now, empty for none.
///
/// The library does not look which fonts there are: the program gives the list, in the order in which
/// it shows, and keeps it. Only the rows in sight are drawn, so only their fonts are loaded.
pub fn font<'a, Message>(
    label: impl Into<Marked>,
    fonts: &'a [Face],
    chosen: &'a str,
    on_choose: impl Fn(Face) -> Message + 'a,
) -> FontPicker<'a, Message> {
    FontPicker {
        label: label.into(),
        fonts,
        chosen,
        on_choose: Box::new(on_choose),
        missing: String::new(),
        placeholder: String::new(),
        empty: String::new(),
        size: None,
        sample: None,
        beside: None,
        note: None,
        enabled: true,
        id: None,
        density: Density::default(),
        width: Length::Fill,
        look: None,
    }
}

impl<'a, Message> FontPicker<'a, Message> {
    /// What stands behind the name of the chosen font when it is not in the list, such as "not
    /// installed". The name stays to be read.
    #[must_use]
    pub fn missing(mut self, words: impl Into<String>) -> Self {
        self.missing = words.into();
        self
    }

    /// What can be typed, while no font is chosen.
    #[must_use]
    pub fn placeholder(mut self, words: impl Into<String>) -> Self {
        self.placeholder = words.into();
        self
    }

    /// What the list says when nothing was found.
    #[must_use]
    pub fn empty(mut self, words: impl Into<String>) -> Self {
        self.empty = words.into();
        self
    }

    /// A field for the size behind the name, best a [number](crate::input::number). In a narrow place
    /// it stands below.
    #[must_use]
    pub fn size(mut self, field: Field<'a, Message>) -> Self {
        self.size = Some(field);
        self
    }

    /// Shows these words below, in the chosen font and so large. Its room is always the same. Letters
    /// that are larger than 72 are drawn with 72.
    #[must_use]
    pub fn sample(mut self, words: impl Into<String>, size: f32) -> Self {
        self.sample = Some((words.into(), size));
        self
    }

    /// A checkbox or a switch behind the name, such as "Only fonts of equal width". The program gives
    /// another list then.
    #[must_use]
    pub fn beside(mut self, tick: Tick<Message>) -> Self {
        self.beside = Some(tick);
        self
    }

    /// Words below the name, such as what is drawn in place of a font that is not installed.
    #[must_use]
    pub fn note(mut self, words: Option<impl Into<String>>) -> Self {
        self.note = words.map(Into::into);
        self
    }

    /// Whether a font can be chosen.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Names the choice whatever its label says, and lets an operation find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// How high the choice and its entries are.
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How wide all of it is, else as wide as its room.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Draws the choice as the program does, instead of its [`density`](Self::density), and without
    /// the label. With a [`look::Select`] it is a list without a search.
    #[must_use]
    pub fn look(mut self, look: impl Into<look::Fonts>) -> Self {
        self.look = Some(look.into());
        self
    }
}

impl<'a, Message, R> From<FontPicker<'a, Message>> for Element<'a, Message, R>
where
    Message: Clone + 'a,
    R: Renderer<Font = Font> + 'a,
{
    fn from(picker: FontPicker<'a, Message>) -> Self {
        let FontPicker {
            label,
            fonts,
            chosen,
            on_choose,
            missing,
            placeholder,
            empty,
            size,
            sample,
            beside,
            note,
            enabled,
            id,
            density,
            width,
            look,
        } = picker;
        let found = fonts.iter().find(|face| *face.name == *chosen).cloned();
        let font = found.as_ref().map(Face::font);
        let shown = found.or_else(|| {
            let name = match missing.as_str() {
                _ if chosen.is_empty() => return None,
                "" => chosen.to_owned(),
                missing => format!("{chosen} ({missing})"),
            };
            Some(Face::new(name, Font::default()).symbols())
        });
        let look::Fonts {
            list,
            name: wide,
            gap,
            note: written,
            plain,
        } = look
            .clone()
            .unwrap_or_else(|| look::Combo::usual(density).into());
        let choice: Element<'a, Message, R> = match list {
            Listed::Searched(look) => {
                let combo = Combo::new(label.clone(), fonts, shown, on_choose)
                    .fonts(|face: &Face| face.letters.then_some(face.font))
                    .placeholder(placeholder)
                    .empty(empty)
                    .look(*look)
                    .enabled(enabled);
                match id {
                    Some(id) => combo.id(id).into(),
                    None => combo.into(),
                }
            }
            Listed::Whole(look) => {
                let select = Select::new(label.clone(), fonts, shown, on_choose)
                    .placeholder(placeholder)
                    .look(look)
                    .enabled(enabled);
                match id {
                    Some(id) => select.id(id).into(),
                    None => select.into(),
                }
            }
        };
        let label = look.is_none().then(|| Label::new(label));
        let choice = container(choice).width(wide.map_or(Length::Fill, Length::Fixed));
        let name = Column::new().push(label).push(choice).spacing(space::TINY);
        let name: Element<'a, Message, R> = match beside {
            Some(tick) => Row::new()
                .push(name)
                .push(tick)
                .spacing(space::MEDIUM)
                .align_y(if look.is_some() {
                    Vertical::Center
                } else {
                    Vertical::Bottom
                })
                .into(),
            None => name.into(),
        };
        let first = match size {
            Some(size) => Element::new(Placed {
                width: Length::Fill,
                parts: vec![name, size.into()],
                place: Box::new(place),
                keys: vec![0, 1],
                row: false,
            }),
            None => name,
        };
        let note = note.map(|words| {
            let words = shortened(words).cut(Cut::Lines(u16::MAX));
            match written {
                Some((size, paint)) => {
                    words
                        .points(size)
                        .shaping(Shaping::default())
                        .style(move |theme| Style {
                            color: Some(paint.style(theme, ())),
                        })
                }
                None => words.size(crate::text::Size::Note).style(muted),
            }
        });
        let sample = sample.map(|(words, size)| {
            let size = if plain { size } else { size.min(LARGEST) }.max(1.0);
            let line = LineHeight::default().to_absolute(size.into()).0;
            let lines = if plain {
                u16::MAX
            } else {
                (SAMPLE / line).floor().max(1.0) as u16
            };
            let mut words = shortened(words).points(size).cut(Cut::Lines(lines));
            if let Some(font) = font {
                words = words.font(font);
            }
            if plain {
                // Letters that stand alone, as the `text` of iced has them.
                return container(words.shaping(Shaping::default()));
            }
            container(words)
                .padding([0.0, space::SMALL])
                .width(Length::Fill)
                .height(SAMPLE)
                .align_y(Vertical::Center)
                .clip(true)
                .style(paper)
        });
        Column::new()
            .push(first)
            .push(note)
            .push(sample)
            .spacing(gap)
            .width(width)
            .into()
    }
}

fn paper(theme: &Theme) -> container::Style {
    let colors = Colors::of(theme);
    container::background(iced_core::Color::from(colors.get(Role::Surface)))
        .color(colors.get(Role::Text))
        .border(
            border::rounded(RADIUS)
                .width(1)
                .color(iced_core::Color::from(colors.get(Role::Border))),
        )
}

/// The size behind the name, or below it where that is too narrow.
fn place(lay: Lay<'_>, room: Size) -> (Size, Vec<Point>) {
    let mut lay = |at, width| {
        let room = Size::new(width, room.height);
        lay(at, iced_core::layout::Limits::new(Size::ZERO, room))
    };
    let left = room.width - SIZE - space::SMALL;
    if left >= NAME {
        let (name, size) = (lay(0, left), lay(1, SIZE));
        let height = name.height.max(size.height);
        let behind = Point::new(left + space::SMALL, 0.0);
        (Size::new(room.width, height), vec![Point::ORIGIN, behind])
    } else {
        let (name, size) = (lay(0, room.width), lay(1, room.width));
        let below = Point::new(0.0, name.height + space::SMALL);
        let height = below.y + size.height;
        (Size::new(room.width, height), vec![Point::ORIGIN, below])
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use iced_core::Font;
    use iced_core::font::Weight;
    use iced_core::keyboard::key::Named;
    use iced_runtime::Task;
    use iced_widget::overlay::menu;
    use iced_widget::pick_list;
    use rcubes_test::{Element, Rig};

    use super::{Face, font};
    use crate::access::{self, Node, Role};
    use crate::focus::Window;
    use crate::input::{Numbers, Separators, checkbox, number};
    use crate::look;

    struct App {
        fonts: Vec<Face>,
        chosen: String,
        size: String,
        with_size: bool,
    }

    #[derive(Debug, Clone)]
    enum Message {
        Took(Face),
        Size(String),
    }

    fn view(app: &App) -> Element<'_, Message> {
        let mut picker = font("Font", &app.fonts, &app.chosen, Message::Took)
            .missing("not installed")
            .placeholder("Search")
            .empty("Nothing found")
            .sample("Sphinx", 20.0);
        if app.with_size {
            let numbers = Numbers::new(Separators::ENGLISH);
            picker = picker.size(number("Size", &app.size, numbers).on_input(Message::Size));
        }
        Window::new(iced_widget::container(picker).padding(10)).into()
    }

    type Tested = Rig<App, Message>;

    fn rig(fonts: Vec<Face>, chosen: &str, width: f32) -> Tested {
        rig_of(view, fonts, chosen, width)
    }

    fn rig_of(
        view: fn(&App) -> Element<'_, Message>,
        fonts: Vec<Face>,
        chosen: &str,
        width: f32,
    ) -> Tested {
        rcubes_test::load_font(crate::icon::FONT);
        let update = |app: &mut App, message| {
            match message {
                Message::Took(face) => app.chosen = face.name().to_owned(),
                Message::Size(size) => app.size = size,
            }
            Task::none()
        };
        let app = App {
            fonts,
            chosen: chosen.to_owned(),
            size: "11".to_owned(),
            with_size: width != 320.0,
        };
        Rig::new(app, view, update, (width, 500.0))
    }

    fn many(count: usize) -> Vec<Face> {
        let face = |at| Face::new(format!("Font {at}"), Font::MONOSPACE);
        (1..=count).map(face).collect()
    }

    fn nodes(rig: &mut Tested, role: Role) -> Vec<Node> {
        let mut nodes = rig.result(access::tree()).unwrap_or_default();
        nodes.retain(|node| node.info.role == role);
        nodes
    }

    #[test]
    fn a_font_is_found_by_typing() {
        let mut rig = rig(many(30), "Font 3", 320.0);
        rig.named(Named::Tab);
        rig.write("27");
        rig.named(Named::Enter);
        assert_eq!(rig.app.chosen, "Font 27");
        let field = nodes(&mut rig, Role::Select).remove(0);
        assert_eq!(field.info.label, "Font");
        assert_eq!(field.info.state.value.as_deref(), Some("Font 27"));
    }

    #[test]
    fn of_thousands_only_those_in_sight_are_there() {
        let mut rig = rig(many(2000), "Font 1500", 320.0);
        rig.named(Named::Tab);
        rig.named(Named::F4);
        let rows = nodes(&mut rig, Role::ListItem);
        assert!((10..=15).contains(&rows.len()), "{}", rows.len());
        assert!(rows.iter().any(|row| row.info.label == "Font 1500"));
        assert_eq!(rows[0].info.state.position.map(|(_, all)| all), Some(2000));
    }

    #[test]
    fn a_missing_one_stays_to_be_read() {
        let mut rig = rig(many(3), "Gone Sans", 320.0);
        let field = nodes(&mut rig, Role::Select).remove(0);
        let words = "Gone Sans (not installed)";
        assert_eq!(field.info.state.value.as_deref(), Some(words));
        rig.named(Named::Tab);
        rig.named(Named::F4);
        let chosen = nodes(&mut rig, Role::ListItem);
        let chosen = chosen
            .iter()
            .any(|row| row.info.state.checked == Some(true));
        assert!(!chosen);
    }

    /// A list in the font of the names looks other than one in that of the program.
    #[test]
    fn each_is_written_in_itself_but_signs_are_not() {
        let bold = Font {
            weight: Weight::Bold,
            ..Font::default()
        };
        let face = Face::new("Signs", bold);
        for (face, wanted) in [(face.clone(), 700), (face.symbols(), 400)] {
            let mut rig = rig(vec![face], "", 320.0);
            rig.named(Named::Tab);
            rig.named(Named::F4);
            assert_eq!(rig.weight(&iced_core::Theme::Light, "Signs"), Some(wanted));
        }
    }

    #[test]
    fn the_size_stands_beside_or_below() {
        for (width, below) in [(300.0, false), (270.0, true)] {
            let mut rig = rig(many(3), "Font 1", width);
            let name = nodes(&mut rig, Role::Select).remove(0).bounds;
            let size = nodes(&mut rig, Role::Field).remove(0).bounds;
            assert_eq!(size.y > name.y + name.height, below, "{width}");
            if !below {
                assert!((size.center_y() - name.center_y()).abs() < 0.6);
            }
        }
    }

    /// The choice as a program has it that searches nothing: a checkbox beside it, a note below.
    #[test]
    fn without_a_search_it_is_a_select() {
        fn view(app: &App) -> Element<'_, Message> {
            let list = look::Select::new(pick_list::default, menu::default);
            let look = look::Fonts::from(list).name(200.0).gap(4.0).plain();
            let only = checkbox(
                "Only of equal width",
                false,
                Some(Message::Size("1".into())),
            );
            let picker = font("Font", &app.fonts, &app.chosen, Message::Took)
                .beside(only)
                .note((app.chosen == "Gone Sans").then_some("It is not installed"))
                .sample("Sphinx", 80.0)
                .look(look);
            Window::new(iced_widget::container(picker).padding(10)).into()
        }
        let mut rig = rig_of(view, many(3), "Gone Sans", 420.0);
        let name = nodes(&mut rig, Role::Select).remove(0);
        assert_eq!(
            (name.info.label.as_str(), name.bounds.width),
            ("Font", 200.0)
        );
        let only = nodes(&mut rig, Role::Checkbox).remove(0).bounds;
        assert_eq!(only.x, name.bounds.x + name.bounds.width + 12.0);
        assert!((only.center_y() - name.bounds.center_y()).abs() < 0.6);
        assert!(rig.find("It is not installed").y > name.bounds.y + name.bounds.height);
        rig.named(Named::Tab);
        rig.named(Named::ArrowDown);
        assert_eq!(rig.app.chosen, "Font 1");
        assert!(
            !rig.texts()
                .iter()
                .any(|(text, _)| text.contains("not installed"))
        );
        rig.named(Named::Tab);
        rig.named(Named::Space);
        assert_eq!(rig.app.size, "1");
        // As high as its words, above the 72 of a sample in its own room.
        assert_eq!(rig.misfits(&iced_core::Theme::Light), Vec::<String>::new());
    }

    #[test]
    fn a_small_window_cuts_nothing_off() {
        // In a lower one the list scrolls, and its last row may be in sight in part.
        for window in [(200.0, 300.0), (300.0, 240.0)] {
            let mut rig = rig(many(30), "Font 3", 300.0);
            rig.resize(window);
            rig.named(Named::Tab);
            rig.named(Named::F4);
            rig.frame();
            assert_eq!(nodes(&mut rig, Role::List).len(), 1);
            let faults = rig.misfits(&iced_core::Theme::Light);
            assert_eq!(faults, Vec::<String>::new(), "{window:?}");
        }
    }

    /// Run by hand: `cargo test --release -- --ignored how_long`.
    #[test]
    #[ignore = "it measures the time of this machine"]
    fn how_long_a_long_list_takes() {
        let mut rig = rig(many(2000), "Font 1500", 320.0);
        rig.named(Named::Tab);
        let start = Instant::now();
        rig.named(Named::F4);
        rig.picture(&iced_core::Theme::Light, 1.0);
        println!("open: {:?}", start.elapsed());
        let start = Instant::now();
        for _ in 0..100 {
            rig.named(Named::ArrowDown);
            rig.frame();
        }
        println!("each of 100 steps: {:?}", start.elapsed() / 100);
    }
}
