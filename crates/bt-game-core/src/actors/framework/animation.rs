//! The actors' animation controllers and the shared animations
//! (`core2/1EDB4D0.c`, `1EDDA60.c`, `1EDD9C0.c`, `1EE73D0.c`): wave 4a,
//! group 1 (`animation.md`, §6). **Step K0-D declares the types**; the
//! functions are the unit's.
//!
//! The plan cuts the unit into `animation/{pool, playback, posing, shared}.rs`;
//! the mapping names no module below `animation`, so the four parts are
//! sections of this one file (`tools/check_mapping.py tree`):
//!
//! - the pool of controllers ([`ActorAnimations`]), a component of the actor
//!   (its id is [`AnimationId`]);
//! - a kind's animation table (entries, flags) and the actor's controller
//!   (start, set, read);
//! - the two helpers that pose vertices or bones outside the draw
//!   (`func_80102204`, `func_8010262C`; nothing declared);
//! - the shared animations of `core2/1EE73D0.c`.

use super::components::{AnimationId, BoneMatricesId};
use bt_core::collections::FreeListPool;
use bt_render::animation::AnimationEvaluator;
use bt_render::animation::controller::AnimationController;
use bt_render::camera::current::MatrixSlot;
use bt_render::model::vertex_instances::InstanceId;

// ---------------------------------------------------------------- the pool
/// The pool of the actors' animation controllers (T14 of the interface
/// plan). The state depends on the world's type (a controller evaluates
/// through the world), so it is not a field of `Framework`: it is reached
/// through `AnimationWorld` (R-generic).
///
/// The element is an `Option` because the pool needs `Default` and a
/// controller has none; a free slot holds `None`.
pub struct ActorAnimations<W: AnimationEvaluator> {
    /// The pool; `None` before `init` and after `free` (the original's NULL
    /// pointer, `D_80136E70`). The pool starts with room for 0x20
    /// controllers.
    pub pool: Option<FreeListPool<Option<AnimationController<W>>>>,
}

impl<W: AnimationEvaluator> Default for ActorAnimations<W> {
    /// No pool: the state before `init`.
    fn default() -> Self {
        ActorAnimations { pool: None }
    }
}

#[cfg(test)]
mod pool_tests {
    use super::*;
    use bt_render::animation::{PoseBuffers, PoseHandle};

    struct NoWorld;

    impl PoseBuffers for NoWorld {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for NoWorld {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    #[test]
    fn there_is_no_pool_before_init() {
        let animations = ActorAnimations::<NoWorld>::default();
        assert!(animations.pool.is_none());
    }
}

// ------------------------------------------------------ the animation table

/// An entry of a kind's animation table, by its index. The "none" of the
/// callers that have one (-1) is an `Option` (O4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationIndex(pub u32);

/// The flags of an animation entry (+0x06): a mask (N32). The cascade of
/// the playback set-up tests bits, and values pass through (O2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationEntryFlags(pub u16);

impl AnimationEntryFlags {
    /// The animation loops.
    pub const LOOP: u16 = 0x1;
    /// The animation plays once.
    pub const ONCE: u16 = 0x2;
    /// The animation starts stopped.
    pub const STOPPED: u16 = 0x4;
    /// The animation plays forward.
    pub const FORWARD: u16 = 0x8;
    /// The animation plays backward.
    pub const BACKWARD: u16 = 0x10;
    /// The animation is frozen.
    pub const FROZEN: u16 = 0x20;
    /// The animation starts at its start.
    pub const FROM_START: u16 = 0x40;
    /// The animation starts at its end.
    pub const FROM_END: u16 = 0x80;
    /// The animation is not restarted when it is already playing.
    pub const NO_RESTART: u16 = 0x100;
    /// The animation starts without a transition.
    pub const NO_TRANSITION: u16 = 0x200;
    /// The animation starts at a random time.
    pub const RANDOM_START: u16 = 0x400;
    /// The animation plays in a random direction.
    pub const RANDOM_DIRECTION: u16 = 0x800;

    /// Whether any bit of the flag is set.
    pub fn has(self, flag: u16) -> bool {
        self.0 & flag != 0
    }
}

/// An entry of an animation table (8 bytes; ROM content, loaded at run
/// time).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimationEntry {
    /// The animation's duration (+0x00).
    pub duration: f32,
    /// The animation asset (+0x04); 0 for no animation (the controller is
    /// released).
    pub animation: u16,
    /// The entry's flags (+0x06).
    pub flags: AnimationEntryFlags,
}

/// The three numbers `set_duration_by_speed` gets as one vector by value
/// (T13).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedDuration {
    /// The duration at speed 0.
    pub base: f32,
    /// The change of duration per unit of speed.
    pub per_unit: f32,
    /// The shortest duration.
    pub minimum: f32,
}

#[cfg(test)]
mod playback_tests {
    use super::*;

    #[test]
    fn an_entry_flag_is_a_mask_of_the_flags_word() {
        let flags = AnimationEntryFlags(AnimationEntryFlags::LOOP | AnimationEntryFlags::FROM_END);
        assert!(flags.has(AnimationEntryFlags::LOOP));
        assert!(flags.has(AnimationEntryFlags::FROM_END));
        assert!(!flags.has(AnimationEntryFlags::ONCE));
        assert!(!AnimationEntryFlags(0).has(AnimationEntryFlags::RANDOM_DIRECTION));
        assert!(flags.has(AnimationEntryFlags::LOOP | AnimationEntryFlags::ONCE));
    }

    #[test]
    fn the_flag_constants_are_the_twelve_bits() {
        let all = [
            AnimationEntryFlags::LOOP,
            AnimationEntryFlags::ONCE,
            AnimationEntryFlags::STOPPED,
            AnimationEntryFlags::FORWARD,
            AnimationEntryFlags::BACKWARD,
            AnimationEntryFlags::FROZEN,
            AnimationEntryFlags::FROM_START,
            AnimationEntryFlags::FROM_END,
            AnimationEntryFlags::NO_RESTART,
            AnimationEntryFlags::NO_TRANSITION,
            AnimationEntryFlags::RANDOM_START,
            AnimationEntryFlags::RANDOM_DIRECTION,
        ];
        for (bit, flag) in all.iter().enumerate() {
            assert_eq!(*flag, 1 << bit);
        }
    }
}

// -------------------------------------------------------- shared animations

/// The number of shared animations (R-4.11: a fixed table; an index beyond
/// it panics).
pub const SHARED_ANIMATION_COUNT: usize = 11;

/// How a shared animation reaches the vertices (bits 17 and 16 of the table
/// entry's second word; O2: all four values exist in the type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedVertexMode {
    /// 0: the animation poses no vertices.
    None,
    /// 1: the animation uses its own vertex instance.
    OwnInstance,
    /// 2: the animation shares the bone matrices.
    SharedMatrices,
    /// 3: no table entry has it; neither branch runs.
    Unused,
}

/// An entry of the table of shared animations (`D_80124740`, 8 bytes; ROM
/// content, loaded at run time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharedAnimationEntry {
    /// The animation's duration.
    pub duration: f32,
    /// The animation asset (14 bits).
    pub animation: u16,
    /// How the animation reaches the vertices.
    pub vertex_mode: SharedVertexMode,
    /// The entry's flags, as the animation table's
    /// ([`AnimationEntryFlags`]).
    pub flags: AnimationEntryFlags,
}

/// A shared animation (0x14 bytes; `D_80136D88`, eleven of them).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedAnimationSlot {
    /// The bone matrices (+0x00).
    pub matrices: Option<BoneMatricesId>,
    /// The animation's controller (+0x02).
    pub controller: Option<AnimationId>,
    /// The number of actors that use the animation (+0x04).
    pub users: u8,
    /// Whether the animation was applied this frame (+0x05; O1: only 0
    /// and 1 are stored, and the value is only tested).
    pub applied: bool,
    /// Which buffer of the instance is drawn (+0x06); nothing in the unit
    /// writes it.
    pub instance_buffer: u8,
    /// The vertex instance (+0x08).
    pub instance: Option<InstanceId>,
    /// The model's skinning word saved while the instance is used (+0x0C).
    pub saved_skinning: u32,
    /// The skin matrices (+0x10).
    pub skin_matrices: Option<MatrixSlot>,
}

/// Which shared animation: 0 to 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SharedAnimation(pub u8);
