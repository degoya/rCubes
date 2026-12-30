//! fixed-colour: it is the colour of a thing that somebody draws

use rcubes::Element;
use rcubes::input::{ColorWords, Numbers, Separators};
use rcubes::properties::{Change, Event, Group, Properties, Property, State, Value, Words};
use rcubes::theme::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Of {
    Look,
    Name,
    Width,
    Line,
    Colour,
    Filled,
    Server,
    Token,
}

struct Shape {
    values: Vec<(Of, Value)>,
    folded: Vec<Of>,
    shows_token: bool,
    state: State<Of>,
}

const LINES: [&str; 3] = ["Solid", "Dotted", "Dashed"];
const WIDTHS: Numbers = Numbers::new(Separators::ENGLISH).units(&["mm"]);

/// What each property has as long as nobody changes it.
fn usual() -> Vec<(Of, Value)> {
    let lines = LINES.map(str::to_owned).to_vec();
    vec![
        (Of::Name, Value::Text("Circle".to_owned())),
        (Of::Width, Value::Number(12.0, WIDTHS.between(1.0..=100.0))),
        (Of::Line, Value::Choice(lines, Some(0))),
        (Of::Colour, Value::Color(Rgb([31, 95, 191]))),
        (Of::Filled, Value::Tick(true)),
        (Of::Token, Value::Text("not-a-real-one".to_owned())),
    ]
}

impl Shape {
    fn property(&self, of: Of, name: &str) -> Property<Of> {
        let find = |all: &[(Of, Value)]| all.iter().find(|(key, _)| *key == of).unwrap().1.clone();
        let value = find(&self.values);
        let is_changed = value != find(&usual());
        Property::new(of, name, value).changed(is_changed)
    }

    fn view(&self) -> Element<'_, Event<Of>> {
        let is_open = |group| !self.folded.contains(&group);
        let look = [
            self.property(Of::Name, "Name"),
            self.property(Of::Width, "Width")
                .help("From edge to edge, without the line.")
                .wrong("From 1 to 100, please"),
            self.property(Of::Line, "Line"),
            self.property(Of::Colour, "Colour"),
            self.property(Of::Filled, "Filled"),
        ];
        let token = self.property(Of::Token, "Token").secret(self.shows_token);
        let groups = [
            Group::new(Of::Look, "Look", look).open(is_open(Of::Look)),
            Group::new(Of::Server, "Server", [token]).open(is_open(Of::Server)),
        ];
        Properties::new("Circle", words(), groups, &self.state, |event| event).into()
    }

    fn update(&mut self, event: Event<Of>) {
        match self.state.update(event) {
            Some(Change::Set(values)) => {
                for (of, value) in values {
                    if of == Of::Name && value == Value::Text(String::new()) {
                        self.state.refuse("It needs a name");
                    } else {
                        self.set(of, value);
                    }
                }
            }
            Some(Change::Reset(of)) => {
                let value = usual().into_iter().find(|(key, _)| *key == of);
                self.set(of, value.unwrap().1);
            }
            Some(Change::Fold { key, open: false }) => self.folded.push(key),
            Some(Change::Fold { key, .. }) => self.folded.retain(|group| *group != key),
            Some(Change::Show { shown, .. }) => self.shows_token = shown,
            _ => {}
        }
    }

    fn set(&mut self, of: Of, value: Value) {
        if let Some(one) = self.values.iter_mut().find(|(key, _)| *key == of) {
            one.1 = value;
        }
    }
}

fn words() -> Words {
    Words {
        name: "Property".to_owned(),
        value: "Value".to_owned(),
        reset: "Reset".to_owned(),
        changed: "changed".to_owned(),
        folded: "closed".to_owned(),
        on: "Yes".to_owned(),
        off: "No".to_owned(),
        secret: ["Show", "hidden", "Hide"].map(str::to_owned),
        wrong: "A number, please".to_owned(),
        color: ColorWords {
            shade: "Saturation and brightness".to_owned(),
            hue: "Hue".to_owned(),
            hex: "Hex value".into(),
            wrong: "Please a colour such as #1db954.".to_owned(),
        },
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed, shows};

fn open(at: Of) -> Rig<Shape, Event<Of>> {
    let shape = Shape {
        values: usual(),
        folded: Vec::new(),
        shows_token: false,
        state: State::at(at),
    };
    let update = |shape: &mut Shape, event| {
        shape.update(event);
        Task::none()
    };
    let mut rig = Rig::new(shape, |shape| framed(shape.view()), update, (380.0, 380.0));
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    let changed = || {
        let mut rig = open(Of::Width);
        rig.write("16");
        rig.named(Named::Enter);
        rig.named(Named::ArrowUp);
        rig
    };
    shoot.all_looks("properties", changed);
    shoot.take("properties-wrong", || {
        let mut rig = open(Of::Width);
        rig.write("160");
        rig.named(Named::Enter);
        rig.frame();
        rig
    });
}

#[test]
fn a_shape_needs_a_name() {
    let mut rig = open(Of::Name);
    rig.named(Named::F2);
    rig.named(Named::Backspace);
    rig.named(Named::Enter);
    rig.frame();
    assert!(shows(&mut rig, "It needs a name"));
    rig.write("Ring");
    rig.named(Named::Enter);
    assert_eq!(rig.app.values[0].1, Value::Text("Ring".to_owned()));
    rig.named(Named::ArrowUp);
    rig.named(Named::ArrowRight);
    rig.named(Named::Enter);
    assert_eq!(rig.app.values[0].1, Value::Text("Circle".to_owned()));
}
