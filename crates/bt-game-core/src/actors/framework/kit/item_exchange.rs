//! `su/baddie/item.c` (an actor takes an item the player holds out): wave
//! 4a, group 3 (`g3/talk_control.md`), the part `item_joy` of its rest.
//!
//! An actor that wants an item waits until the player holds the item out
//! within reach, lets it travel to a point, and then takes it: a jingle, the
//! item's deletion, the item count, and a message to the actor. Ports all
//! five functions of the TU: [`ItemExchange::init`], [`ItemExchange::set_count`],
//! [`ItemExchange::begin`], [`ItemExchange::update`] and
//! [`ItemExchange::complete`] (the TU's one static function). The kind embeds
//! an [`ItemExchange`], the original's 0x14-byte state block.
//!
//! **Which original global became which field.** None: the exchange keeps
//! its state in the block the kind hands to every entry point; the block is
//! [`ItemExchange`] (the offsets of the original are in the field docs). The
//! pads, the player's item functions, the counters and the music are the
//! world's.
//!
//! **Equivalence decisions.**
//!
//! - \[E\] The state's bytes are typed. The phase and the options are one
//!   byte each ([`ExchangePhase`], [`ExchangeOptions`]; the update switches
//!   on 1 to 3 and ignores every other phase, so the byte stays a number,
//!   O2). The byte at +0x03 is a `bool` ([`ItemExchange::input_frozen`]):
//!   every writer stores 0 or 1 and the update reads it as a test (O1). The
//!   original's integers are truncated where it stores them: the item and
//!   the radius to 16 bits, the options and the count to 8
//!   ([`ItemExchange::init`], [`ItemExchange::set_count`]).
//! - \[E\] The original's `complete` reads the options byte before the
//!   jingle and again after it (an always-true `if` that the matching build
//!   needs). Nothing can change the byte in between, so one read serves.
//! - \[E\] [`ItemExchange::update`] adds the frame's time step to the
//!   elapsed time first, in every phase, also in the idle one and in a phase
//!   outside 1 to 3 (which then does nothing else and answers false). Each
//!   phase is a private method.
//! - \[E\] The original hands its own parameter's address (a pointer to the
//!   receiver) to the player's item test; the port gives the test the
//!   receiver's marker, as the plan fixes it (the test is 4c's).
//!
//! **Assumptions.**
//!
//! - \[A\] An actor of the array has a marker (the framework gives every
//!   actor one in the same call that makes it). The update of a waiting
//!   exchange panics with "kit::item_exchange::update: the receiver has no
//!   marker" otherwise, and so does the point's measuring ([`model_centre`])
//!   when no hand-over point is given; the original would read through a
//!   NULL pointer in the player's test.
//! - \[A\] The tracked item of an exchange on its way is an actor of the
//!   array while its link is valid ([`TrackedActor::validate`] says so).
//!
//! **Bridge methods this port replaces.** None: the kinds call the original's
//! entry points directly.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kit::link::TrackedActor;
use crate::actors::framework::messages::{Message, send_message};
use crate::actors::framework::metrics::model_centre;
use crate::actors::framework::world::{
    ActorWorld, CollectiblesWorld, EngineWorld, ModelWorld, MusicWorld, PlayerWorld,
};
use bt_core::math::vec3::Vec3;

/// The track played when an exchange with [`ExchangeOptions::JINGLE`] ends
/// (`func_800FC660`'s argument).
pub const EXCHANGE_JINGLE: i32 = 0xE;

/// Where an exchange stands (O2: the update's switch ignores the values
/// other than 1 to 3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExchangePhase(pub u8);

impl ExchangePhase {
    /// Nothing to do: before [`ItemExchange::begin`] and after the end.
    pub const IDLE: ExchangePhase = ExchangePhase(0);
    /// The actor waits for the player to hold the item out.
    pub const WAITING_FOR_OFFER: ExchangePhase = ExchangePhase(1);
    /// The item travels to the actor.
    pub const ITEM_ON_ITS_WAY: ExchangePhase = ExchangePhase(2);
    /// The item was taken; the next update ends the exchange.
    pub const FINISHING: ExchangePhase = ExchangePhase(3);
}

/// The options of an exchange (the byte at +0x01; the bits are tests).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExchangeOptions(pub u8);

impl ExchangeOptions {
    /// The item is marked for deletion when it has arrived.
    pub const DELETE_ITEM: ExchangeOptions = ExchangeOptions(0x01);
    /// The jingle [`EXCHANGE_JINGLE`] plays when the item has arrived.
    pub const JINGLE: ExchangeOptions = ExchangeOptions(0x02);

    /// Whether the bit of `option` is set.
    pub fn has(self, option: ExchangeOptions) -> bool {
        self.0 & option.0 != 0
    }
}

/// The state of an exchange, 0x14 bytes in the original; the kind embeds it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemExchange {
    /// +0x00.
    pub phase: ExchangePhase,
    /// +0x01.
    pub options: ExchangeOptions,
    /// +0x02: how many of the item leave the player's count at the end; 0
    /// for none.
    pub count: u8,
    /// +0x03: the exchange froze the player's input and has yet to free it
    /// (O1: every writer stores 0 or 1, and the update only tests it).
    pub input_frozen: bool,
    /// +0x04: the actor id of the item.
    pub item: i16,
    /// +0x06: how near the player must hold the item out.
    pub radius: i16,
    /// +0x08: the item on its way.
    pub carried: TrackedActor,
    /// +0x10: the seconds since [`begin`](Self::begin) (and since
    /// [`init`](Self::init)).
    pub elapsed: f32,
}

impl ItemExchange {
    /// Sets up the state for an item: the phase idle, no count, input not
    /// frozen, no item on its way. The original's integers keep their low
    /// 16 bits (`item`, `radius`) and low 8 (`options`).
    #[doc(alias = "subaddieitem_entrypoint_0")]
    pub fn init(&mut self, item: i32, radius: i32, options: u32) {
        self.phase = ExchangePhase::IDLE;
        self.item = item as i16; // lint: allow(narrowing-cast) the original stores the low 16 bits
        self.radius = radius as i16; // lint: allow(narrowing-cast) the original stores the low 16 bits
        self.options = ExchangeOptions(options as u8); // lint: allow(narrowing-cast) the original stores the low 8 bits
        self.count = 0;
        self.input_frozen = false;
        self.elapsed = 0.0;
        self.carried.clear();
    }

    /// Sets how many of the item leave the player's count when the item is
    /// taken (the low 8 bits of `count`).
    #[doc(alias = "subaddieitem_entrypoint_1")]
    pub fn set_count(&mut self, count: i32) {
        self.count = count as u8; // lint: allow(narrowing-cast) the original stores the low 8 bits
    }

    /// Starts waiting for the player to hold the item out: the player's
    /// input is frozen, the phase is [`ExchangePhase::WAITING_FOR_OFFER`],
    /// the elapsed time and the carried item are cleared.
    #[doc(alias = "subaddieitem_entrypoint_2")]
    pub fn begin<W: PlayerWorld>(&mut self, world: &mut W) {
        world.set_input_frozen(true);
        self.input_frozen = true;
        self.phase = ExchangePhase::WAITING_FOR_OFFER;
        self.elapsed = 0.0;
        self.carried.clear();
    }

    /// Runs the exchange for a frame; `true` in the frame it ends.
    ///
    /// The frame's time step is added to the elapsed time first, in every
    /// phase. A waiting exchange asks the player whether the item is held out
    /// within reach of `receiver`, is the item and is ready; it then tracks
    /// the held item, starts the hand-over towards `hand_over_point` (the
    /// middle of the receiver's model without one) and goes on its way. An
    /// exchange on its way completes ([`complete`](Self::complete)) when the
    /// carried item is gone (without it) or when it has neither of the
    /// hand-over bits (with it). A finishing exchange frees the player's
    /// input, if it froze it, and ends. Any other phase does nothing.
    ///
    /// # Panics
    ///
    /// As [`model_centre`]; if the receiver of a waiting exchange has no
    /// marker (see the module's assumptions).
    #[doc(alias = "subaddieitem_entrypoint_3")]
    pub fn update<W>(
        &mut self,
        world: &mut W,
        receiver: ActorIndex,
        hand_over_point: Option<&Vec3>,
    ) -> bool
    where
        W: ExchangeWorld,
    {
        self.elapsed += world.frame_time().delta();
        match self.phase {
            ExchangePhase::WAITING_FOR_OFFER => {
                self.await_offer(world, receiver, hand_over_point);
                false
            }
            ExchangePhase::ITEM_ON_ITS_WAY => {
                self.await_arrival(world, receiver);
                false
            }
            ExchangePhase::FINISHING => {
                self.finish(world);
                true
            }
            _ => false,
        }
    }

    /// The waiting phase: the player holds the item out near the receiver.
    fn await_offer<W: ExchangeWorld>(
        &mut self,
        world: &mut W,
        receiver: ActorIndex,
        hand_over_point: Option<&Vec3>,
    ) {
        let this = world.actors().get(receiver);
        let position = this.position;
        let marker = this
            .marker
            .expect("kit::item_exchange::update: the receiver has no marker");
        let item = i32::from(self.item);
        if world.offers_item(&position, f32::from(self.radius), item, marker)
            && world.held_item() == item
            && world.held_item_ready()
        {
            let point = match hand_over_point {
                Some(point) => *point,
                None => model_centre(world, receiver),
            };
            let held = world.held_item_marker();
            self.carried.track(world.framework(), held);
            world.hand_over_to(&point);
            self.phase = ExchangePhase::ITEM_ON_ITS_WAY;
        }
    }

    /// The phase of the item on its way: it is gone, or it has arrived.
    fn await_arrival<W: ExchangeWorld>(&mut self, world: &mut W, receiver: ActorIndex) {
        if !self.carried.validate(world.framework()) {
            self.complete(world, receiver, None);
            return;
        }
        let item = self
            .carried
            .actor(world.framework())
            .expect("a link that validates holds an actor");
        let lifecycle = world.actors().get(item).lifecycle;
        if !lifecycle.hand_over_started() && !lifecycle.hand_over_pending() {
            self.complete(world, receiver, Some(item));
        }
    }

    /// The finishing phase: frees the player's input, if the exchange froze
    /// it, and ends the exchange.
    fn finish<W: PlayerWorld>(&mut self, world: &mut W) {
        if self.input_frozen {
            world.set_input_frozen(false);
            self.input_frozen = false;
        }
        self.carried.clear();
        self.phase = ExchangePhase::IDLE;
    }

    /// The item has arrived (`item`) or is gone (`None`): the jingle, the
    /// item's deletion (only for an item that is there), the count taken from
    /// the player's counter, and the message [`Message::ITEM_RECEIVED`] with
    /// the item's id to the receiver. The phase becomes
    /// [`ExchangePhase::FINISHING`].
    ///
    /// # Panics
    ///
    /// As [`Framework::mark_for_deletion`](crate::actors::framework::world::Framework::mark_for_deletion)
    /// and [`send_message`].
    #[doc(alias = "func_80800224_subaddieitem")]
    pub fn complete<W>(&mut self, world: &mut W, receiver: ActorIndex, item: Option<ActorIndex>)
    where
        W: ExchangeWorld,
    {
        if self.options.has(ExchangeOptions::JINGLE) {
            world.start_track(EXCHANGE_JINGLE);
        }
        if self.options.has(ExchangeOptions::DELETE_ITEM)
            && let Some(item) = item
        {
            world.framework_mut().mark_for_deletion(item);
        }
        self.carried.clear();
        if self.count != 0 {
            let counter = world.item_for_actor(i32::from(self.item));
            world.add_to_counter(counter, -i32::from(self.count));
        }
        send_message(
            world,
            receiver,
            Message::ITEM_RECEIVED,
            i32::from(self.item),
        );
        self.phase = ExchangePhase::FINISHING;
    }
}

/// Everything an exchange reaches.
pub trait ExchangeWorld:
    ActorWorld + PlayerWorld + EngineWorld + CollectiblesWorld + MusicWorld + ModelWorld
{
}

impl<W> ExchangeWorld for W where
    W: ActorWorld + PlayerWorld + EngineWorld + CollectiblesWorld + MusicWorld + ModelWorld
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_truncates_and_clears() {
        let mut exchange = ItemExchange {
            phase: ExchangePhase::FINISHING,
            count: 9,
            input_frozen: true,
            elapsed: 2.0,
            carried: TrackedActor {
                marker: Some(crate::actors::framework::markers::MarkerId(1)),
                number: 5,
            },
            ..ItemExchange::default()
        };
        exchange.init(0x12345, -0x18000, 0x1_03);
        assert_eq!(exchange.phase, ExchangePhase::IDLE);
        assert_eq!(exchange.item, 0x2345);
        assert_eq!(exchange.radius, 0x8000_u16 as i16);
        assert_eq!(exchange.options, ExchangeOptions(3));
        assert_eq!(exchange.count, 0);
        assert!(!exchange.input_frozen);
        assert_eq!(exchange.elapsed, 0.0);
        assert_eq!(exchange.carried, TrackedActor::default());
    }

    #[test]
    fn set_count_keeps_the_low_byte() {
        let mut exchange = ItemExchange::default();
        exchange.set_count(0x1_02);
        assert_eq!(exchange.count, 2);
        exchange.set_count(-1);
        assert_eq!(exchange.count, 255);
    }

    #[test]
    fn option_bits() {
        assert!(ExchangeOptions(2).has(ExchangeOptions::JINGLE));
        assert!(!ExchangeOptions(2).has(ExchangeOptions::DELETE_ITEM));
        assert!(ExchangeOptions(0xFD).has(ExchangeOptions::DELETE_ITEM));
    }
}
