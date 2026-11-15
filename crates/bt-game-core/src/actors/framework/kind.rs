//! The descriptor of an actor kind (`ActorInfo`, ARCHITECTURE §4.3) and
//! how an actor reaches it.
//!
//! In the original an actor holds a function pointer (+0x10) that returns
//! its kind's descriptor, and the framework calls it every time it needs
//! the descriptor (`func_80100368`). The port holds a [`KindRef`], the
//! kind's place in the registry of `bt_game`, and asks the world for the
//! descriptor ([`ActorWorld::kind_info`]), an up-call: the registry lies
//! above the framework.
//!
//! A descriptor is data and hooks. A hook the original tests for NULL
//! before the call is an `Option` whose `None` is that path; a hook the
//! original calls without a test is an `Option` too, and the call site
//! panics on `None` with a message, as the console stops at a call through
//! NULL (PORTING_GUIDE §6.5).

use super::array::ActorIndex;
use super::messages::Message;
use super::world::ActorWorld;

/// An actor kind: its place in the registry of `bt_game`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KindRef(pub u16);

/// A flag of a kind's descriptor, as the original selects it: a mask of
/// the descriptor's first flag word, or with bit 31 set of its second.
/// Whether a kind has it is asked with `kind_has` (`func_80102F74`, wave
/// 4a's group 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KindFlag(pub u32);

impl KindFlag {
    /// Bit 19 of the second word: an actor whose resources are acquired
    /// releases them before the kind's first update.
    pub const RELEASE_BEFORE_FIRST_UPDATE: KindFlag = KindFlag(0x8008_0000);
}

/// A hook of a kind that gets the actor.
pub type ActorHook<W> = fn(&mut W, ActorIndex);

/// The message hook of a kind: the actor, the message and its argument;
/// returns the reply.
pub type MessageHook<W> = fn(&mut W, ActorIndex, Message, i32) -> i32;

/// The descriptor of an actor kind (0x50 bytes in the original). The skeleton
/// names the hooks; the kind's data (ids, flag words, the shadow scale)
/// comes with the units that read it.
pub struct ActorInfo<W> {
    /// The update of each frame (+0x0C); `None` skips it.
    pub update: Option<ActorHook<W>>,
    /// The update an actor with the alternative-update flag runs instead
    /// (+0x10); called without a test.
    pub alternative_update: Option<ActorHook<W>>,
    /// Runs when the actor is removed (+0x28); `None` skips it.
    pub on_remove: Option<ActorHook<W>>,
    /// Runs once, before the first update (+0x34); `None` skips the whole
    /// one-time step.
    pub first_update: Option<ActorHook<W>>,
    /// Handles a message (+0x40); called without a test for an actor that
    /// accepts messages.
    pub on_message: Option<MessageHook<W>>,
}

impl<W> Clone for ActorInfo<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for ActorInfo<W> {}

impl<W> Default for ActorInfo<W> {
    /// A kind without hooks.
    fn default() -> Self {
        ActorInfo {
            update: None,
            alternative_update: None,
            on_remove: None,
            first_update: None,
            on_message: None,
        }
    }
}

/// The descriptor of an actor's kind.
///
/// # Panics
///
/// If the actor has no kind (the original calls through the NULL
/// pointer).
#[doc(alias = "func_80100368")]
pub fn actor_info<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> ActorInfo<W> {
    let kind = world
        .actors()
        .get(actor)
        .kind
        .expect("the actor has a kind");
    *world.kind_info(kind)
}
