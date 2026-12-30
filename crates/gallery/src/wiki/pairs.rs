use rcubes::Element;
use rcubes::pairs::{Change, Event, New, Of, Pair, Pairs, State, Words};

struct Head {
    key: u32,
    name: String,
    value: String,
    is_on: bool,
}

struct Request {
    heads: Vec<Head>,
    /// The key of the next new head.
    next: u32,
    shows_secrets: bool,
    state: State<u32>,
}

impl Request {
    fn view(&self) -> Element<'_, Event<u32>> {
        let heads = self.heads.iter().map(|head| {
            let pair = Pair::new(head.key, &head.name, &head.value)
                .on(head.is_on)
                .wrong(self.wrong(head.key, &head.name));
            if head.name == "Authorization" {
                pair.secret(self.shows_secrets)
            } else {
                pair
            }
        });
        Pairs::new("Heads", words(), heads, self.next, &self.state, |event| {
            event
        })
        .into()
    }

    /// What the program has against a name.
    fn wrong(&self, key: u32, name: &str) -> Option<&'static str> {
        let is_other = |head: &&Head| head.key != key && head.name == name;
        if name.is_empty() {
            Some("The name is missing")
        } else {
            let other = self.heads.iter().find(is_other);
            other.map(|_| "This name is there twice")
        }
    }

    fn update(&mut self, event: Event<u32>) {
        match self.state.update(event) {
            Some(Change::Write { texts, ticks, new }) => {
                // What somebody types is refused at once. What comes from the clipboard is marked.
                if let Some((key, Of::Name, name)) = self.state.typed()
                    && let Some(why) = self.wrong(*key, name)
                {
                    self.state.refuse(why);
                    return;
                }
                for (key, of, text) in texts {
                    self.change(key, |head| match of {
                        Of::Name => head.name = text,
                        Of::Value => head.value = text,
                    });
                }
                for (key, is_on) in ticks {
                    self.change(key, |head| head.is_on = is_on);
                }
                for one in new {
                    self.add(one);
                }
            }
            Some(Change::Turn { keys, on }) => {
                for key in keys {
                    self.change(key, |head| head.is_on = on);
                }
            }
            Some(Change::Move { keys, place }) => {
                place.bring(&mut self.heads, &keys, |head| head.key);
            }
            Some(Change::Remove(keys)) => self.heads.retain(|head| !keys.contains(&head.key)),
            Some(Change::Show { shown, .. }) => self.shows_secrets = shown,
            _ => {}
        }
    }

    fn change(&mut self, key: u32, change: impl FnOnce(&mut Head)) {
        if let Some(head) = self.heads.iter_mut().find(|head| head.key == key) {
            change(head);
        }
    }

    fn add(&mut self, New { name, value, on }: New) {
        self.heads.push(Head {
            key: self.next,
            name,
            value,
            is_on: on,
        });
        self.next += 1;
    }
}

fn words() -> Words {
    Words {
        name: "Name".to_owned(),
        value: "Value".to_owned(),
        on: "On".to_owned(),
        off: "Off".to_owned(),
        new: "New name".to_owned(),
        tools: "Change heads".to_owned(),
        up: "Move up".to_owned(),
        down: "Move down".to_owned(),
        remove: "Remove".to_owned(),
        more: "More".to_owned(),
        secret: ["Show", "hidden", "Hide"].map(str::to_owned),
    }
}

// Below: only for the picture and the test.

use iced::Task;
use iced::keyboard::Modifiers;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use rcubes_test::Rig;

use super::{Shoot, framed, shows};

fn open() -> Rig<Request, Event<u32>> {
    let mut request = Request {
        heads: Vec::new(),
        next: 0,
        shows_secrets: false,
        state: State::at(0, Of::Name),
    };
    for (name, value, on) in [
        ("Accept", "text/html", true),
        ("Authorization", "not-a-real-one", true),
        ("Cache-Control", "no-cache", false),
        ("Accept", "image/png", true),
    ] {
        request.add(New {
            name: name.to_owned(),
            value: value.to_owned(),
            on,
        });
    }
    let update = |request: &mut Request, event| {
        request.update(event);
        Task::none()
    };
    let size = (400.0, 330.0);
    let mut rig = Rig::new(request, |request| framed(request.view()), update, size);
    rig.named(Named::Tab);
    rig
}

pub fn pictures(shoot: &mut Shoot) {
    shoot.all_looks("pairs", open);
    shoot.take("pairs-new", || {
        let mut rig = open();
        for _ in 0..4 {
            rig.named(Named::ArrowDown);
        }
        rig.write("Accept");
        rig.named(Named::Enter);
        rig.frame();
        rig
    });
}

#[test]
fn a_name_that_is_there_twice_is_marked_or_refused() {
    let mut rig = open();
    assert!(shows(&mut rig, "This name is there twice"));
    rig.write("Cache-Control");
    rig.named(Named::Enter);
    rig.frame();
    assert_eq!(rig.app.heads[0].name, "Accept", "not taken, but still there");
    rig.write("-2");
    rig.named(Named::Enter);
    rig.named(Named::ArrowUp);
    assert!(!shows(&mut rig, "This name is there twice"));
}

#[test]
fn lines_from_elsewhere_become_heads() {
    let mut rig = open();
    for _ in 0..4 {
        rig.named(Named::ArrowDown);
    }
    rig.copy("Host\texample.org\nRange\tbytes=0-99");
    rig.press(Key::Character("v".into()), Modifiers::COMMAND);
    let last = rig.app.heads.last().unwrap();
    assert_eq!((rig.app.heads.len(), &*last.name), (6, "Range"));
}
