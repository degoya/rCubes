//! Asks the blocks what is dragged and what would become of it.

use std::any::Any;
use std::cell::RefCell;

use iced_core::keyboard::{self, Modifiers};
use iced_core::mouse::{self, Button};
use iced_core::touch::{self, Finger};
use iced_core::widget::{Id, Operation};
use iced_core::{Event, Point, Rectangle, window};

use super::{Effect, There};
use crate::icon::Icon;
use crate::list::Hand;
use crate::look;

/// What a block says of a drag, in its `operate`.
#[derive(Debug)]
pub(crate) enum Report<'a> {
    /// This is in the hand. The block learns whether a sign at the pointer shows it, so that it draws none itself.
    Holds {
        hand: &'a Hand,
        signed: &'a mut bool,
        /// How the block would draw the words.
        look: Option<&'a look::Drag>,
    },
    /// The pointer is over this part of the window.
    Over(Here),
}

/// What is over a part of the window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Here {
    /// What can be done with it here. Empty when nobody has said that.
    pub effects: Vec<Effect>,
    /// What happens for certain, whatever may be done with it elsewhere. Else it is chosen from `effects`.
    pub does: Option<Effect>,
    /// What it is called.
    pub name: Option<String>,
    /// What the block says itself in place of the name of what is dragged, such as the number that it gets.
    pub words: Option<String>,
    /// What happens in the words of the program, with its picture, in place of an effect.
    pub says: Option<(Icon, String)>,
    /// It is where it was, so nothing happens.
    pub rests: bool,
    /// It takes nothing of this, and why if that is known.
    pub refused: Option<Option<String>>,
}

impl Here {
    /// This happens here.
    pub fn does(effect: Effect) -> Self {
        Self {
            does: Some(effect),
            ..Self::default()
        }
    }

    /// It can go to something of this name.
    pub fn to(name: &str) -> Self {
        Self {
            name: Some(name.to_owned()).filter(|name| !name.is_empty()),
            ..Self::default()
        }
    }

    /// It cannot go here.
    pub fn refuses() -> Self {
        Self {
            refused: Some(None),
            ..Self::default()
        }
    }
}

/// Whether a block says something of a drag with it.
pub(crate) fn is_report(state: &dyn Any) -> bool {
    state.is::<Held>() || state.is::<Here>()
}

impl Report<'_> {
    /// Says what is in the hand, for a block that shows no sign of its own. Gives the keys that are held, if it is
    /// the window that asks.
    pub fn holds(
        hand: &Hand,
        operation: &mut dyn Operation,
        bounds: Rectangle,
    ) -> Option<Modifiers> {
        let signed = &mut false;
        let look = None;
        Report::Holds { hand, signed, look }.tell(operation, bounds)
    }

    pub fn tell(self, operation: &mut dyn Operation, bounds: Rectangle) -> Option<Modifiers> {
        // An operation takes only what lives on its own, so it gets a copy and gives back what it learnt.
        match self {
            Self::Holds { hand, signed, look } => {
                let mut held = Held {
                    hand: hand.clone(),
                    signed: false,
                    look: look.cloned(),
                    modifiers: None,
                };
                operation.custom(None, bounds, &mut held);
                // Every other operation leaves it as it was.
                if held.signed {
                    *signed = true;
                }
                held.modifiers
            }
            Self::Over(mut here) => {
                operation.custom(None, bounds, &mut here);
                None
            }
        }
    }
}

struct Held {
    hand: Hand,
    signed: bool,
    look: Option<look::Drag>,
    modifiers: Option<Modifiers>,
}

thread_local! {
    /// The look that the survey found. iced sends operations between threads, and a look holds what cannot go
    /// along, so it lies here while the survey runs.
    static LOOK: RefCell<Option<look::Drag>> = const { RefCell::new(None) };
}

/// What the blocks of a window say.
#[derive(Debug, Default)]
struct Survey {
    /// The window draws no sign, so the blocks go on with what they draw themselves.
    hidden: bool,
    modifiers: Modifiers,
    hand: Option<Hand>,
    here: Option<Here>,
}

impl Operation for Survey {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn Any) {
        if let Some(held) = state.downcast_mut::<Held>() {
            held.signed = !self.hidden;
            held.modifiers = Some(self.modifiers);
            self.hand = Some(held.hand.clone());
            LOOK.with_borrow_mut(|look| *look = look.take().or(held.look.take()));
        } else if let Some(here) = state.downcast_ref::<Here>() {
            // What lies inside of it says it later, and knows better.
            self.here = Some(here.clone());
        }
    }
}

/// What the sign shows.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Shown {
    pub hand: Hand,
    pub at: Point,
    /// What letting go does, if anybody said that.
    pub effect: Option<Effect>,
    /// The part of the window that takes it, or that refuses it. `None` where nothing does either.
    pub here: Option<Here>,
}

impl Shown {
    /// Whether it can be let go here.
    pub fn goes(&self) -> bool {
        self.here
            .as_ref()
            .is_some_and(|here| here.refused.is_none())
    }

    /// What the pointer shows.
    pub fn looks(&self) -> mouse::Interaction {
        match self.effect {
            _ if !self.goes() => mouse::Interaction::NotAllowed,
            Some(Effect::Copy) => mouse::Interaction::Copy,
            Some(Effect::Link) => mouse::Interaction::Alias,
            _ => mouse::Interaction::Grabbing,
        }
    }
}

/// Follows a drag through a window.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    modifiers: Modifiers,
    /// The left button is down.
    pressed: bool,
    /// The fingers that are down, the first one first.
    fingers: Vec<(Finger, Point)>,
    at: Option<Point>,
    pub shown: Option<Shown>,
    /// What the program drags itself, and what it says of the place under the pointer.
    pub own: Option<(Hand, Option<There>)>,
    /// The program wants no sign.
    pub hidden: bool,
    /// How the block that it comes from draws the words.
    pub look: Option<look::Drag>,
    /// The effect that the program was told last.
    told: Option<Effect>,
}

impl Watch {
    /// The effect, when it is another one than the program knows.
    pub fn news(&mut self) -> Option<Option<Effect>> {
        let effect = self.shown.as_ref().and_then(|shown| shown.effect);
        (effect != std::mem::replace(&mut self.told, effect)).then_some(effect)
    }

    /// Hears an event. Whether something may be on its way, so that it is worth to look.
    pub fn hears(&mut self, event: &Event) -> bool {
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(held)) => self.modifiers = *held,
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => self.pressed = true,
            Event::Mouse(mouse::Event::CursorMoved { position }) => self.at = Some(*position),
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                self.fingers.retain(|(finger, _)| finger != id);
                self.fingers.push((*id, *position));
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                let mut fingers = self.fingers.iter_mut();
                if let Some((_, at)) = fingers.find(|(finger, _)| finger == id) {
                    *at = *position;
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => self.pressed = false,
            Event::Touch(
                touch::Event::FingerLifted { id, .. } | touch::Event::FingerLost { id, .. },
            ) => {
                self.fingers.retain(|(finger, _)| finger != id);
            }
            // The release may be heard by another window.
            Event::Window(window::Event::Unfocused) if self.shown.is_none() => {
                self.pressed = false;
                self.fingers.clear();
            }
            Event::Mouse(mouse::Event::CursorLeft)
            | Event::Keyboard(_)
            | Event::Window(window::Event::RedrawRequested(_) | window::Event::Unfocused) => {}
            _ => return false,
        }
        self.pressed || !self.fingers.is_empty() || self.shown.is_some()
    }

    /// Hears an event after the blocks did. Whether the sign is another one now.
    pub fn after(&mut self, event: &Event, run: &mut dyn FnMut(&mut dyn Operation)) -> bool {
        // A press only begins something, and what it opens is not laid out yet.
        let begins = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if !self.hears(event) || begins && self.shown.is_none() {
            return false;
        }
        let was = self.shown.take();
        self.shown = self.find(run);
        self.shown != was
    }

    fn find(&mut self, run: &mut dyn FnMut(&mut dyn Operation)) -> Option<Shown> {
        if !self.pressed && self.fingers.is_empty() {
            return None;
        }
        let mut survey = Survey {
            hidden: self.hidden,
            modifiers: self.modifiers,
            ..Survey::default()
        };
        LOOK.take();
        run(&mut survey);
        let look = LOOK.take();
        let (hand, there) = match &self.own {
            Some((hand, there)) => (hand.clone(), there.clone()),
            None => (survey.hand?, None),
        };
        let at = match hand.finger() {
            Some(id) => {
                let own = self.fingers.iter().find(|(finger, _)| *finger == id);
                own.map(|(_, at)| *at)
            }
            None if self.pressed => self.at,
            None => self.fingers.first().map(|(_, at)| *at),
        }?;
        let mut here = there.map(|there| there.0).or(survey.here);
        if let Some(here) = &mut here
            && here.does.is_none()
            && here.says.is_none()
            && here.refused.is_none()
            && !Effect::fits(hand.may(), &here.effects)
        {
            here.refused = Some(None);
        }
        self.look = look;
        let effect = here
            .as_ref()
            .filter(|here| here.refused.is_none() && here.says.is_none() && !here.rests)
            .and_then(|here| {
                here.does
                    .or_else(|| Effect::chosen(hand.may(), &here.effects, self.modifiers))
            });
        Some(Shown {
            hand,
            at,
            effect,
            here,
        })
    }
}
