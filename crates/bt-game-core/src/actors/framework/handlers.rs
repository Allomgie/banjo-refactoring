//! The collision handlers of a marker (`core2/1EC3810.c`, the four senders
//! and the options of `core2/1EE27C0.c`): wave 4a, group 3
//! (`damage_targets.md`). Step K0-D declared the types; the rest of the plan
//! (this step) ports `func_800EB15C` ([`handlers_enabled`]), `func_800EB210`
//! ([`dispatch_contact`]), `func_800EB2DC` ([`dispatch_hit`]), the senders
//! `func_80109F18`, `func_80109F40` and `func_80109F68` ([`report_touch`],
//! [`report_strike`], [`report_shot`]) and `func_80109F90`
//! ([`ask_accepts_hit`]), `func_80109FB8` ([`set_target_of`]),
//! `func_80109FE8` ([`set_handlers_enabled`]) and the four accessors of the
//! actor's ignored hit sources, `func_80109EE0`, `func_80109EEC`,
//! `func_80109EF4` and `func_80109F08` (methods of [`LifecycleFlags`], here
//! rather than in `flags.rs`: the step may not edit shared files, R-D's
//! report). The move of stage F's [`markers::handlers`] here (the plan's F1)
//! is not this step's.
//!
//! A marker's getter (`Marker::handlers`, a [`HandlersRef`]) hands out a
//! table of five hooks. The original's table is a block of five function
//! pointers; the port's is the value [`MarkerHandlers`], `Copy`, which the
//! registry of `bt_game` gives out through `HandlerWorld::marker_handlers`
//! (INTERFACE §15, F3, Q-g3-7): a caller copies it out and calls the hook with
//! the world (the pattern of §5.3, step 5).
//!
//! - **Which original global became which field.** The marker's mute is
//!   [`Marker::handlers_muted`] (bit 0 of the halfword at +0x1A), the marker's
//!   collidable bit is [`MarkerPacked::collidable`] (bit 9 of the word at
//!   +0x28), the actor's +0x66 halfword is the low half of
//!   [`LifecycleFlags`], and the word at actor +0x3C is
//!   [`Actor::partner`] (the plan calls it `target`).
//! - **Equivalence decision (Q-g3-12, assumed (a)).** The senders pass "the
//!   other marker" on as the message's `i32` argument; the original passes the
//!   pointer. The port passes [`marker_argument`]: the slot plus one, 0 for
//!   none. The conversion is here, not in `messages.rs`, because the step may
//!   not edit that file; the coordinator moves it at integration.
//! - **\[D\]** The decompilation declares the four senders as returning an
//!   `int` without a `return`; they pass the reply of the message on in the
//!   result register (the plan's C4 and C5 say so: "the reply is returned as
//!   it is"), and the port returns it.
//! - The bridge: no `PhysicsWorld` method is replaced by this file.
//!
//! [`HandlersRef`]: super::markers::HandlersRef
//! [`Marker::handlers_muted`]: super::markers::Marker::handlers_muted
//! [`MarkerPacked::collidable`]: super::markers::MarkerPacked::collidable
//! [`Actor::partner`]: super::array::Actor::partner
//! [`markers::handlers`]: super::markers::handlers

use super::array::ActorIndex;
use super::flags::LifecycleFlags;
use super::kind::{KindFlag, kind_has};
use super::markers::{MarkerId, handlers};
use super::messages::{Message, send_to_marker};
use super::world::{ActorWorld, Framework, HandlerWorld, PlayerWorld};
use crate::actors::player::party::PartyWorld;
use crate::session::SessionWorld;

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

    /// The index of the hook in [`MarkerHandlers::contact`]; `None` for a
    /// value that is none of the three slots (the dispatch does nothing for
    /// them, O2).
    pub fn hook_index(self) -> Option<usize> {
        usize::try_from(self.0).ok().filter(|&index| index < 3)
    }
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

/// The argument a message carries for "the other marker": the slot plus one,
/// 0 for none (Q-g3-12, assumed (a); the original passes the pointer).
pub fn marker_argument(marker: Option<MarkerId>) -> i32 {
    marker.map_or(0, |marker| i32::from(marker.0) + 1)
}

/// Whether the marker's collision handlers hear of contacts and hits.
///
/// Not when they are muted ([`Marker::handlers_muted`]); always for a marker
/// whose kind is 0; otherwise in multiplayer, and when the main player can
/// interact (`PlayerWorld::can_interact`, asked only if the first answer is
/// no); and else only for a marker of an actor whose kind has
/// [`KindFlag::CONTACTS_WHILE_BUSY`].
///
/// [`Marker::handlers_muted`]: super::markers::Marker::handlers_muted
///
/// # Panics
///
/// If the marker has an actor and the actor has no kind (the original calls
/// through the NULL pointer), or the actor array does not exist.
#[doc(alias = "func_800EB15C")]
pub fn handlers_enabled<W>(world: &mut W, marker: MarkerId) -> bool
where
    W: ActorWorld + PlayerWorld + PartyWorld + SessionWorld,
{
    let this = world.markers().get(marker);
    if this.handlers_muted() {
        return false;
    }
    if this.packed.kind() == 0 {
        return true;
    }
    if world.in_multiplayer() {
        return true;
    }
    let player = world.main_player();
    if world.can_interact(player) {
        return true;
    }
    if !world.markers().get(marker).has_actor() {
        return false;
    }
    let actor = world.actors().of_marker(world.markers(), marker);
    kind_has(world, actor, KindFlag::CONTACTS_WHILE_BUSY)
}

/// Tells the marker's handlers of a contact: calls the hook of `slot` of the
/// marker's table with the marker and `other`, if the handlers are enabled
/// ([`handlers_enabled`]) and the table has the hook. A slot other than 0, 1
/// and 2 does nothing (O2); the hook's result is dropped.
///
/// # Panics
///
/// As [`handlers_enabled`] and [`markers::handlers`](super::markers::handlers).
#[doc(alias = "func_800EB210")]
pub fn dispatch_contact<W>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
    slot: ContactSlot,
) where
    W: ActorWorld + HandlerWorld + PlayerWorld + PartyWorld + SessionWorld,
{
    if !handlers_enabled(world, marker) {
        return;
    }
    let table = handlers(world, marker);
    if let Some(hook) = slot.hook_index().and_then(|index| table.contact[index]) {
        hook(world, marker, other);
    }
}

/// Tells the marker's handlers of a hit: if the handlers are enabled and the
/// marker is collidable, calls the table's hit hook (when there is one) with
/// the marker, the attacker and the hit. The marker's table is asked only for
/// a collidable marker.
///
/// # Panics
///
/// As [`dispatch_contact`].
#[doc(alias = "func_800EB2DC")]
pub fn dispatch_hit<W>(world: &mut W, marker: MarkerId, attacker: Option<MarkerId>, hit: HitMatch)
where
    W: ActorWorld + HandlerWorld + PlayerWorld + PartyWorld + SessionWorld,
{
    if !handlers_enabled(world, marker) {
        return;
    }
    if !world.markers().get(marker).packed.collidable() {
        return;
    }
    if let Some(hook) = handlers(world, marker).hit {
        hook(world, marker, attacker, hit);
    }
}

/// Sends the message to the actor of a marker with "the other marker" as its
/// argument and returns the reply (-1 if the actor takes no messages).
fn send_contact<W: ActorWorld>(
    world: &mut W,
    marker: MarkerId,
    message: Message,
    other: Option<MarkerId>,
) -> i32 {
    send_to_marker(world, marker, message, marker_argument(other))
}

/// The touch hook of the standard handler tables: sends
/// [`Message::TOUCHED`] to the marker's actor and returns the reply.
///
/// # Panics
///
/// As [`send_to_marker`].
#[doc(alias = "func_80109F18")]
pub fn report_touch<W: ActorWorld>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    send_contact(world, marker, Message::TOUCHED, other)
}

/// The strike hook of the standard handler tables: sends
/// [`Message::STRUCK`] to the marker's actor and returns the reply.
///
/// # Panics
///
/// As [`report_touch`].
#[doc(alias = "func_80109F40")]
pub fn report_strike<W: ActorWorld>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    send_contact(world, marker, Message::STRUCK, other)
}

/// The shot hook of the standard handler tables: sends [`Message::SHOT`] to
/// the marker's actor and returns the reply.
///
/// # Panics
///
/// As [`report_touch`].
#[doc(alias = "func_80109F68")]
pub fn report_shot<W: ActorWorld>(world: &mut W, marker: MarkerId, other: Option<MarkerId>) -> i32 {
    send_contact(world, marker, Message::SHOT, other)
}

/// The accepts-hit hook of the standard handler table: sends
/// [`Message::HIT_QUERY`] to the marker's actor and returns the reply: 0
/// refuses the hit, -1 (an actor that takes no messages) accepts it.
///
/// # Panics
///
/// As [`report_touch`].
#[doc(alias = "func_80109F90")]
pub fn ask_accepts_hit<W: ActorWorld>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    send_contact(world, marker, Message::HIT_QUERY, other)
}

/// Stores the marker `target` in the actor of the marker `marker` (the field
/// [`Actor::partner`](super::array::Actor::partner); the collision's on-hit
/// callback of `ch/statuebossbits` is its caller).
///
/// # Panics
///
/// If the actor array does not exist.
#[doc(alias = "func_80109FB8")]
pub fn set_target_of(framework: &mut Framework, target: Option<MarkerId>, marker: MarkerId) {
    let actor = framework.actors.of_marker(&framework.markers, marker);
    framework.actors.get_mut(actor).partner = target;
}

/// Lets the actor's marker hear of contacts again (`enabled`) or mutes its
/// handlers ([`Marker::handlers_muted`](super::markers::Marker::handlers_muted)).
/// The original's parameter is the clear flag: any non-zero value clears the
/// mute, so it is `enabled` here.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[doc(alias = "func_80109FE8")]
pub fn set_handlers_enabled(framework: &mut Framework, actor: ActorIndex, enabled: bool) {
    let marker = framework
        .actors
        .get(actor)
        .marker
        .expect("set_handlers_enabled: the actor has a marker");
    framework
        .markers
        .get_mut(marker)
        .set_handlers_muted(!enabled);
}

/// The actor's ignored hit sources are the low half of the lifecycle word
/// (+0x66): bit n-1 for the collision's source n (Q-g3-19). The parameters
/// are the original's `int`s, whose low sixteen bits act (O5).
impl LifecycleFlags {
    /// The ignored hit sources that are among `sources`: the halfword and
    /// the mask (the mask's bits above 15 never count).
    #[doc(alias = "func_80109EE0")]
    pub fn ignored_hit_sources_among(self, sources: u32) -> u32 {
        (self.0 & 0xFFFF) & sources
    }

    /// Replaces the ignored hit sources by the low sixteen bits of
    /// `sources`.
    #[doc(alias = "func_80109EEC")]
    pub fn set_ignored_hit_sources(&mut self, sources: u32) {
        self.0 = (self.0 & !0xFFFF) | (sources & 0xFFFF);
    }

    /// Stops ignoring the hit sources among `sources` (clears their bits
    /// of the halfword).
    #[doc(alias = "func_80109EF4")]
    pub fn heed_hit_sources(&mut self, sources: u32) {
        self.0 &= !(sources & 0xFFFF);
    }

    /// Ignores the hit sources among `sources` (sets their bits of the
    /// halfword).
    #[doc(alias = "func_80109F08")]
    pub fn ignore_hit_sources(&mut self, sources: u32) {
        self.0 |= sources & 0xFFFF;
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

    #[test]
    fn a_contact_slot_outside_the_table_has_no_hook() {
        let found: Vec<Option<usize>> = [-1, 0, 1, 2, 3, i32::MIN, i32::MAX]
            .into_iter()
            .map(|slot| ContactSlot(slot).hook_index())
            .collect();
        assert_eq!(found, [None, Some(0), Some(1), Some(2), None, None, None]);
    }

    #[test]
    fn the_message_argument_is_the_slot_plus_one() {
        assert_eq!(marker_argument(None), 0);
        assert_eq!(marker_argument(Some(MarkerId(0))), 1);
        assert_eq!(marker_argument(Some(MarkerId(199))), 200);
        assert_eq!(marker_argument(Some(MarkerId(255))), 256);
    }

    #[test]
    fn the_ignored_hit_sources_are_the_low_half_of_the_lifecycle_word() {
        let flags = LifecycleFlags(0xABCD_1234);
        assert_eq!(flags.ignored_hit_sources_among(0xFFFF_FFFF), 0x1234);
        assert_eq!(flags.ignored_hit_sources_among(0x1_0004), 0x0004 & 0x1234);
        assert_eq!(flags.ignored_hit_sources_among(0xFFFF_0000), 0);

        let mut flags = flags;
        flags.set_ignored_hit_sources(0xFFFF_00F0);
        assert_eq!(flags.0, 0xABCD_00F0);
        flags.ignore_hit_sources(0x1_0F00);
        assert_eq!(flags.0, 0xABCD_0FF0);
        flags.heed_hit_sources(0xFFFF_0030);
        assert_eq!(flags.0, 0xABCD_0FC0);
        flags.heed_hit_sources(0xFFFF_FFFF);
        assert_eq!(flags.0, 0xABCD_0000);
    }

    /// A framework with one actor and its marker.
    fn framework_with_one_actor() -> Framework {
        use crate::actors::framework::array::{Actor, Actors};
        let mut framework = Framework {
            actors: Actors::from_actors(vec![Actor {
                marker: Some(MarkerId(3)),
                ..Actor::default()
            }]),
            ..Framework::default()
        };
        framework
            .markers
            .get_mut(MarkerId(3))
            .set_actor_index(ActorIndex(0));
        framework
    }

    #[test]
    fn a_target_is_stored_in_the_actor_of_the_marker() {
        let mut framework = framework_with_one_actor();
        set_target_of(&mut framework, Some(MarkerId(9)), MarkerId(3));
        assert_eq!(
            framework.actors.get(ActorIndex(0)).partner,
            Some(MarkerId(9))
        );
        set_target_of(&mut framework, None, MarkerId(3));
        assert_eq!(framework.actors.get(ActorIndex(0)).partner, None);
    }

    #[test]
    fn the_handlers_are_muted_by_bit_zero_of_the_slot_halfword_alone() {
        let mut framework = framework_with_one_actor();
        let marker = framework.markers.get_mut(MarkerId(3));
        marker.actor_slot = 0xFFFE;
        set_handlers_enabled(&mut framework, ActorIndex(0), false);
        assert_eq!(framework.markers.get(MarkerId(3)).actor_slot, 0xFFFF);
        set_handlers_enabled(&mut framework, ActorIndex(0), true);
        assert_eq!(framework.markers.get(MarkerId(3)).actor_slot, 0xFFFE);
        assert!(!framework.markers.get(MarkerId(3)).handlers_muted());
    }
}
