//! The collision handlers of a marker (`core2/1EC3810.c`, the four senders
//! and the two options of `core2/1EE27C0.c`): wave 4a, group 3
//! (`damage_targets.md`). **Step K0-D declares the types**; the functions
//! (`dispatch_contact`, `dispatch_hit`, the senders and the options, and the
//! move of stage F's [`markers::handlers`](super::markers::handlers) here) are
//! the unit's.
//!
//! A marker's getter (`Marker::handlers`, a [`HandlersRef`]) hands out a
//! table of five hooks. The original's table is a block of five function
//! pointers; the port's is the value [`MarkerHandlers`], `Copy`, which the
//! registry of `bt_game` gives out through `HandlerWorld::marker_handlers`
//! (INTERFACE §15, F3, Q-g3-7): a caller copies it out and calls the hook with
//! the world (the pattern of §5.3, step 5).
//!
//! [`HandlersRef`]: super::markers::HandlersRef

use super::markers::MarkerId;

/// What kind of hit reaches an actor: the result of the collision's entry 4,
/// which indexes the hit table of `subsystems::combat`. The value passes
/// through (O2). Renamed from the planners' `HitKind` (P1-14).
///
/// **Provisional declaration of wave 4a's step K0-D** (T10 of the interface
/// plan): the owner of the type is 4d's combat (`HitMatch`, with its named
/// values); 4a's hooks and `apply_hit` take it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HitMatch(pub i32);

/// Which of a table's three contact hooks a contact goes to (O2: the
/// dispatch does nothing for other values, and the value comes from data).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContactSlot(pub i32);

impl ContactSlot {
    /// The hook at +0x00: a touch.
    pub const TOUCH: ContactSlot = ContactSlot(0);
    /// The hook at +0x04: a strike.
    pub const STRIKE: ContactSlot = ContactSlot(1);
    /// The hook at +0x08: a shot.
    pub const SHOT: ContactSlot = ContactSlot(2);
}

/// A hook that hears of a contact: the marker and the other marker (the
/// original's second word, NULL for none); the result is the handler's.
pub type ContactHook<W> = fn(&mut W, MarkerId, Option<MarkerId>) -> i32;

/// The hook that takes a hit: the victim, the attacker and the hit.
pub type HitHook<W> = fn(&mut W, MarkerId, Option<MarkerId>, HitMatch);

/// A table of collision handlers, 0x14 bytes in the original: five hooks.
/// `None` is the original's NULL.
pub struct MarkerHandlers<W> {
    /// The hooks at +0x00, +0x04 and +0x08, indexed by [`ContactSlot`].
    pub contact: [Option<ContactHook<W>>; 3],
    /// The hook at +0x0C: takes a hit.
    pub hit: Option<HitHook<W>>,
    /// The hook at +0x10: asked before a hit; 0 refuses it.
    pub accepts_hit: Option<ContactHook<W>>,
}

impl<W> Clone for MarkerHandlers<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for MarkerHandlers<W> {}

impl<W> Default for MarkerHandlers<W> {
    /// The framework's empty table (`D_80123540`): five absent hooks.
    fn default() -> Self {
        MarkerHandlers {
            contact: [None; 3],
            hit: None,
            accepts_hit: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(_: &mut (), _: MarkerId, _: Option<MarkerId>) -> i32 {
        7
    }

    #[test]
    fn the_empty_table_has_no_hook_and_a_table_is_copied_by_value() {
        let empty = MarkerHandlers::<()>::default();
        assert!(empty.contact.iter().all(Option::is_none));
        assert!(empty.hit.is_none() && empty.accepts_hit.is_none());
        let mut table = empty;
        table.contact[usize::try_from(ContactSlot::STRIKE.0).unwrap()] = Some(touch);
        let copy = table;
        assert!(empty.contact[1].is_none());
        assert_eq!(
            copy.contact[1].map(|hook| hook(&mut (), MarkerId(0), None)),
            Some(7)
        );
    }

    #[test]
    fn the_three_contact_slots_are_the_first_three_words() {
        assert_eq!(
            [
                ContactSlot::TOUCH.0,
                ContactSlot::STRIKE.0,
                ContactSlot::SHOT.0
            ],
            [0, 1, 2]
        );
    }
}
