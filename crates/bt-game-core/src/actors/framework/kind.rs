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
use super::draw::DrawHook;
use super::markers::HandlersRef;
use super::messages::Message;
use super::props::NodePropRef;
use super::respawn::RespawnTableRef;
use super::world::ActorWorld;
use crate::subsystems::progress::GameFlag;
use bt_core::math::vec3::IntVec3;

/// An actor kind: its place in the registry of `bt_game`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KindRef(pub u16);

/// The number of a kind in the game's tables (N3 of the interface plan of
/// wave 4a): twelve bits in the actor's id word
/// ([`ActorIds`](super::flags::ActorIds)), up to sixteen in a descriptor and
/// in the spawners' arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorId(pub u16);

/// A kind's table of animations: its place in the world's tables (O14).
/// The table's entries are ROM content, loaded at run time; the animation
/// unit of group 1 (`animation.rs`) declares the entry type and
/// reads the table through `AnimationWorld`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnimationTableRef(pub u16);

/// A flag of a kind's descriptor, as the original selects it: a mask of
/// the descriptor's first flag word, or with bit 31 set of its second.
/// Whether a kind has it is asked with `kind_has` (`func_80102F74`, wave
/// 4a's group 1).
///
/// The named constants are those the units of wave 4a decide on (R-bit):
/// group 1's resource set-up, group 2's snapshot. The constructor copies
/// about thirty more bits that have no name yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KindFlag(pub u32);

impl KindFlag {
    /// Bit 1 of the first word: the actor shares the world's point buffer
    /// when its marker has none (group 1).
    pub const SHARED_POINTS: KindFlag = KindFlag(0x2);
    /// Bit 2 of the first word: the snapshot leaves the actor out
    /// (group 2).
    pub const NOT_IN_SNAPSHOT: KindFlag = KindFlag(0x4);
    /// Bit 5 of the first word: the actor has a block of bone matrices
    /// (group 1).
    pub const HAS_BONE_MATRICES: KindFlag = KindFlag(0x20);
    /// Bit 6 of the first word: the actor has a point buffer, the
    /// collision object of its marker (group 1).
    pub const HAS_POINT_BUFFER: KindFlag = KindFlag(0x40);
    /// Bit 7 of the first word: the snapshot keeps only the actor's
    /// placement number (group 2).
    pub const PLACEMENT_ONLY_IN_SNAPSHOT: KindFlag = KindFlag(0x80);
    /// Bit 12 of the first word: the actor has a mesh effect (group 1).
    pub const HAS_MESH_FX: KindFlag = KindFlag(0x1000);
    /// Bit 14 of the first word: the actor has a surface attachment
    /// (group 1).
    pub const HAS_SURFACE_ATTACHMENT: KindFlag = KindFlag(0x4000);
    /// Bit 18 of the first word: the actor has a floor record (group 1).
    pub const HAS_FLOOR_RECORD: KindFlag = KindFlag(0x4_0000);
    /// Bit 19 of the first word: the snapshot keeps the actor across maps
    /// (group 2).
    pub const KEPT_BY_SNAPSHOT: KindFlag = KindFlag(0x8_0000);
    /// Bit 10 of the second word: the actor exists only during a cutscene
    /// (group 2).
    pub const CUTSCENE_ONLY: KindFlag = KindFlag(0x8000_0400);
    /// Bit 19 of the second word: an actor whose resources are acquired
    /// releases them before the kind's first update.
    pub const RELEASE_BEFORE_FIRST_UPDATE: KindFlag = KindFlag(0x8008_0000);
    /// Bit 25 of the second word: the actor's shadow is not lit
    /// (group 1).
    pub const UNLIT_SHADOW: KindFlag = KindFlag(0x8200_0000);
    /// Bit 27 of the second word: the actor's handlers hear of contacts
    /// while it is busy (the selector `func_800EB15C` passes to the kind
    /// test; step R-D, `g3/damage_targets.md` 4).
    pub const CONTACTS_WHILE_BUSY: KindFlag = KindFlag(0x8800_0000);
}

/// The two flag words of a descriptor (+0x24 and +0x3C). Which of them a
/// [`KindFlag`] selects, and the test itself, are `KindFlags::has`
/// (`func_80102FA0`, group 1 of wave 4a).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KindFlags {
    /// The word at +0x24.
    pub first: u32,
    /// The word at +0x3C.
    pub second: u32,
}

impl KindFlags {
    /// Whether the kind has a flag: bit 31 of `flag` selects the second word
    /// and is masked off, then any common bit counts (`func_80102FA0`).
    #[doc(alias = "func_80102FA0")]
    pub fn has(self, flag: KindFlag) -> bool {
        let word = if flag.0 & 0x8000_0000 != 0 {
            self.second
        } else {
            self.first
        };
        word & 0x7FFF_FFFF & flag.0 != 0
    }
}

/// What a spawner hands to the kind's spawn hook: the original's word (Q-4a-6,
/// O5). A spawn from a placement passes the node prop (its index plus one);
/// other spawners pass 0 or words of their own, which the kinds of wave 5
/// know.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpawnArgument(pub u32);

impl SpawnArgument {
    /// No argument.
    pub const NONE: SpawnArgument = SpawnArgument(0);

    /// The argument of a spawn from a placement: the node prop's index plus
    /// one.
    pub fn from_placement(placement: NodePropRef) -> SpawnArgument {
        SpawnArgument(u32::from(placement.0) + 1)
    }

    /// The placement the word names; `None` for 0.
    ///
    /// # Panics
    ///
    /// If the word is larger than any placement can be (it is no
    /// placement: the caller asked for the wrong reading).
    pub fn placement(self) -> Option<NodePropRef> {
        let index = self.0.checked_sub(1)?;
        Some(NodePropRef(u16::try_from(index).expect(
            "a spawn argument that is a placement fits an index",
        )))
    }
}

/// The spawn hook of a kind (descriptor +0x38): makes an actor of the kind
/// at a position (whole units) and yaw; the kind and the argument are the
/// spawner's. Called without a test.
pub type SpawnHook<W> = fn(&mut W, &IntVec3, i32, KindRef, SpawnArgument) -> Option<ActorIndex>;

/// A hook of a kind that gets the actor.
pub type ActorHook<W> = fn(&mut W, ActorIndex);

/// The message hook of a kind: the actor, the message and its argument;
/// returns the reply.
pub type MessageHook<W> = fn(&mut W, ActorIndex, Message, i32) -> i32;

/// The descriptor of an actor kind (0x50 bytes in the original), in the
/// original's order. The hooks are stage F's and group 3's (`draw`); the
/// data fields are those the units of wave 4a read (T4 of the interface
/// plan), named by group 2 (the constructor reads nearly all of them) and
/// group 1.
pub struct ActorInfo<W> {
    /// The kind's marker kind (+0x00), stored into the marker's ten bits.
    pub marker_kind: i16,
    /// The kind's actor id (+0x02).
    pub actor_id: ActorId,
    /// The kind's model asset (+0x04); [`ActorInfo::NO_MODEL`] (all ones)
    /// for none. The integer stays: the constructor compares with all ones
    /// while the marker treats 0 and all ones as none (O4).
    pub model: u16,
    /// The kind's initial state number (+0x06).
    pub initial_state: i16,
    /// The kind's table of animations (+0x08); `None` for none.
    pub animations: Option<AnimationTableRef>,
    /// The update of each frame (+0x0C); `None` skips it.
    pub update: Option<ActorHook<W>>,
    /// The update an actor with the alternative-update flag runs instead
    /// (+0x10); called without a test.
    pub alternative_update: Option<ActorHook<W>>,
    /// Draws the actor (+0x14), through `draw_with_kind` (group 3).
    pub draw: Option<DrawHook<W>>,
    /// The radius within which the actor is active (+0x18).
    pub activity_radius: u16,
    /// The distance the draw fades at (+0x1A), as the 2.5D draw reads it.
    pub draw_distance: u16,
    /// The scale of the actor's blob shadow (+0x1C); 0.0 for none.
    pub shadow_scale: f32,
    /// The game flag that deletes the actor when set (+0x20); `None` for
    /// the stored 0 (O4: one test).
    pub removal_flag: Option<GameFlag>,
    /// The marker's animation asset (+0x22).
    pub animation_asset: u16,
    /// The two flag words (+0x24, +0x3C).
    pub flags: KindFlags,
    /// Runs when the actor is removed (+0x28); `None` skips it.
    pub on_remove: Option<ActorHook<W>>,
    /// The getter of the kind's own collision handlers (+0x2C); `None`
    /// gives the marker the actors' own handlers.
    pub handlers: Option<HandlersRef>,
    /// The sizes of the first two extra data blocks (+0x30, +0x32).
    pub local_data_sizes: [u16; 2],
    /// Runs once, before the first update (+0x34); `None` skips the whole
    /// one-time step.
    pub first_update: Option<ActorHook<W>>,
    /// Spawns an actor of the kind (+0x38); called without a test.
    pub spawn: Option<SpawnHook<W>>,
    /// Handles a message (+0x40); called without a test for an actor that
    /// accepts messages.
    pub on_message: Option<MessageHook<W>>,
    /// The kind's respawn table (+0x44); `None` for none.
    pub respawn: Option<RespawnTableRef>,
    /// The word at +0x48 (no reader found; the first unit that touches it
    /// names it).
    pub unknown_48: u32,
    /// The word at +0x4C (as `unknown_48`).
    pub unknown_4c: u32,
}

impl<W> ActorInfo<W> {
    /// The model id that stands for none in the descriptor.
    pub const NO_MODEL: u16 = 0xFFFF;
}

impl<W> Clone for ActorInfo<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for ActorInfo<W> {}

impl<W> Default for ActorInfo<W> {
    /// A kind without hooks, data or flags (all zero, the model aside:
    /// none).
    fn default() -> Self {
        ActorInfo {
            marker_kind: 0,
            actor_id: ActorId(0),
            model: Self::NO_MODEL,
            initial_state: 0,
            animations: None,
            update: None,
            alternative_update: None,
            draw: None,
            activity_radius: 0,
            draw_distance: 0,
            shadow_scale: 0.0,
            removal_flag: None,
            animation_asset: 0,
            flags: KindFlags::default(),
            on_remove: None,
            handlers: None,
            local_data_sizes: [0; 2],
            first_update: None,
            spawn: None,
            on_message: None,
            respawn: None,
            unknown_48: 0,
            unknown_4c: 0,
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

/// Whether the actor's kind has a flag ([`KindFlags::has`] of the kind's
/// descriptor).
///
/// # Panics
///
/// If the actor has no kind (the original calls through the NULL pointer).
#[doc(alias = "func_80102F74")]
pub fn kind_has<W: ActorWorld>(world: &mut W, actor: ActorIndex, flag: KindFlag) -> bool {
    actor_info(world, actor).flags.has(flag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_placement_is_the_node_index_plus_one() {
        assert_eq!(SpawnArgument::NONE.placement(), None);
        assert_eq!(SpawnArgument(1).placement(), Some(NodePropRef(0)));
        assert_eq!(
            SpawnArgument(0x1_0000).placement(),
            Some(NodePropRef(0xFFFF))
        );
        assert_eq!(
            SpawnArgument::from_placement(NodePropRef(0)),
            SpawnArgument(1)
        );
        assert_eq!(
            SpawnArgument::from_placement(NodePropRef(41)),
            SpawnArgument(42)
        );
        for node in [0, 1, 7, 0xFFFF] {
            let argument = SpawnArgument::from_placement(NodePropRef(node));
            assert_eq!(argument.placement(), Some(NodePropRef(node)));
        }
    }

    #[test]
    #[should_panic(expected = "a spawn argument that is a placement fits an index")]
    fn a_word_that_is_no_placement_panics() {
        let _ = SpawnArgument(0x1_0002).placement();
    }

    #[test]
    fn the_kind_flags_name_distinct_bits_of_their_words() {
        let first = [
            KindFlag::SHARED_POINTS,
            KindFlag::NOT_IN_SNAPSHOT,
            KindFlag::HAS_BONE_MATRICES,
            KindFlag::HAS_POINT_BUFFER,
            KindFlag::PLACEMENT_ONLY_IN_SNAPSHOT,
            KindFlag::HAS_MESH_FX,
            KindFlag::HAS_SURFACE_ATTACHMENT,
            KindFlag::HAS_FLOOR_RECORD,
            KindFlag::KEPT_BY_SNAPSHOT,
        ];
        let second = [
            KindFlag::CUTSCENE_ONLY,
            KindFlag::RELEASE_BEFORE_FIRST_UPDATE,
            KindFlag::UNLIT_SHADOW,
            KindFlag::CONTACTS_WHILE_BUSY,
        ];
        for (i, flag) in first.iter().enumerate() {
            assert_eq!(flag.0 >> 31, 0, "{flag:?} selects the first word");
            assert_eq!(flag.0.count_ones(), 1);
            assert!(first[..i].iter().all(|other| other.0 != flag.0));
        }
        for (i, flag) in second.iter().enumerate() {
            assert_eq!(flag.0 >> 31, 1, "{flag:?} selects the second word");
            assert!(second[..i].iter().all(|other| other.0 != flag.0));
        }
        assert_eq!(KindFlag::CUTSCENE_ONLY.0 & 0x7FFF_FFFF, 1 << 10);
        assert_eq!(KindFlag::UNLIT_SHADOW.0 & 0x7FFF_FFFF, 1 << 25);
        assert_eq!(KindFlag::CONTACTS_WHILE_BUSY.0 & 0x7FFF_FFFF, 1 << 27);
        assert_eq!(
            KindFlag::RELEASE_BEFORE_FIRST_UPDATE.0 & 0x7FFF_FFFF,
            1 << 19
        );
    }

    #[test]
    fn a_kind_has_a_flag_in_the_word_the_flag_selects() {
        let flags = KindFlags {
            first: 0xFFFF_FFFF,
            second: 0x0000_0000,
        };
        assert!(flags.has(KindFlag::HAS_FLOOR_RECORD));
        assert!(!flags.has(KindFlag(0x1 | 0x8000_0000)));
        assert!(!flags.has(KindFlag::UNLIT_SHADOW));
        let flags = KindFlags {
            first: 0,
            second: 0xFFFF_FFFF,
        };
        assert!(!flags.has(KindFlag::HAS_FLOOR_RECORD));
        assert!(flags.has(KindFlag::UNLIT_SHADOW));
        assert!(flags.has(KindFlag::CUTSCENE_ONLY));
        // Bit 31 of the flag only selects the word: alone it tests nothing,
        // and a stored bit 31 is masked.
        assert!(!flags.has(KindFlag(0x8000_0000)));
        let flags = KindFlags {
            first: 0x8000_0000,
            second: 0x8000_0000,
        };
        assert!(!flags.has(KindFlag(0x8000_0000)));
        assert!(!flags.has(KindFlag(0x8000_0001)));
        // Flags that share no bit.
        let flags = KindFlags {
            first: 0x0010,
            second: 0,
        };
        assert!(!flags.has(KindFlag(0x0020)));
        assert!(flags.has(KindFlag(0x0030)));
    }

    #[test]
    fn a_default_descriptor_has_no_hooks_and_no_model() {
        let info = ActorInfo::<()>::default();
        assert_eq!(ActorInfo::<()>::NO_MODEL, 0xFFFF);
        assert_eq!(info.model, ActorInfo::<()>::NO_MODEL);
        assert!(info.update.is_none() && info.draw.is_none() && info.spawn.is_none());
        assert_eq!(
            info.flags,
            KindFlags {
                first: 0,
                second: 0
            }
        );
        let copy = info;
        assert_eq!(copy.local_data_sizes, [0, 0]);
    }
}
