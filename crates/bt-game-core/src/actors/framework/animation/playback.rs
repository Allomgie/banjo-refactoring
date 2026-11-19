//! A kind's animation table and the actor's controller (`core2/1EDB4D0.c`,
//! `animation.md` C10 to C35, F12 to F35). The types of the table (T1 to T4,
//! T13) are here; of the functions step K0-g1 ports the actor's freeze
//! (`func_80102190`, [`Actor::freeze_animation`]). The table-driven start and
//! the readers and setters of the actor's controller belong to later steps;
//! `func_80102394` is blocked (see [`animation`](super)).

use crate::actors::framework::array::Actor;

impl Actor {
    /// Freezes the actor's animation (`true`: the update does not run it) or
    /// lets it run again (`false`): the animates bit of the behaviour word,
    /// cleared or set. The original's parameter is only tested (O1).
    #[doc(alias = "func_80102190")]
    pub fn freeze_animation(&mut self, freeze: bool) {
        self.behaviour.set_animates(!freeze);
    }
}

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

#[cfg(test)]
mod freeze_tests {
    use super::*;

    #[test]
    fn freezing_clears_the_animates_bit_and_nothing_else() {
        let mut actor = Actor::default();
        actor.behaviour.0 = 0xFFFF_FFFF;
        actor.freeze_animation(true);
        assert_eq!(actor.behaviour.0, !(1u32 << 27));
        assert!(!actor.behaviour.animates());
        actor.freeze_animation(false);
        assert_eq!(actor.behaviour.0, 0xFFFF_FFFF);
        actor.behaviour.0 = 0;
        actor.freeze_animation(false);
        assert_eq!(actor.behaviour.0, 1 << 27);
        actor.freeze_animation(true);
        assert_eq!(actor.behaviour.0, 0);
    }
}
