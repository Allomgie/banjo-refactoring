//! The invisibility (`Invisibility`, `overlays/ba/invisible.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/invisibility.md` fills it in. Step K0-c ports
//! the alpha reader `bainvisible_entrypoint_2` (level 0) as a method of the block. The state
//! changes, the limits and the per-frame update need the world and are not part of this step.
//!
//! Equivalence decisions:
//! - The original indexes the block's two 0x30-byte parts with an `int` and no test; a part
//!   beyond the two reads beside the block. Its callers pass 0 or 1 (glitch candidate): the
//!   port panics with a message of its own.

use crate::actors::player::{PlayerSlot, PlayersState};
use bt_core::math::vec3::{Vec3, distance_squared_xz};

/// T1. The invisibility (0x7C bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Invisibility {
    /// +0x00, +0x0C: the position and the yaw at the last update of the activity.
    pub last_position: Vec3,
    pub last_yaw: f32,
    /// +0x10: how much the player moves or turns, 0 to 1.
    pub activity: f32,
    /// +0x14, +0x18: the speed and the turn rate at which the activity is full.
    pub full_speed: f32,
    pub full_turn_rate: f32,
    /// +0x1C, +0x4C: the model's two parts (the first is the one that sounds).
    pub parts: [InvisiblePart; 2],
}

/// T2. One part's fade (0x30 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct InvisiblePart {
    pub state: FadeState, // +0x00 [O2]
    /// +0x04: the time before the fade out starts.
    pub delay: f32,
    pub target_alpha: f32, // +0x08
    pub alpha: f32,        // +0x0C
    pub min_alpha: f32,    // +0x10
    pub max_alpha: f32,    // +0x14
    /// +0x18: the time the limits hold.
    pub limit_time: f32,
    /// +0x1C: the limits hold \[O1: 0 and 1\].
    pub limited: bool,
    /// +0x20 to +0x2C: the forced fade: its alpha, where it started, its timer, its duration.
    pub forced_alpha: f32,
    pub forced_from: f32,
    pub forced_timer: f32,
    pub forced_duration: f32,
}

/// T3. A part's state \[O2: 0 to 4 are written, all literals\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FadeState(pub u8);
impl FadeState {
    pub const VISIBLE: Self = Self(0);
    pub const FADING_IN: Self = Self(1);
    pub const STARTING: Self = Self(2);
    pub const INVISIBLE: Self = Self(3);
    pub const FORCED: Self = Self(4);
}

impl Invisibility {
    /// The current alpha of a part, 0 to 1 (`bainvisible_entrypoint_2`,
    /// `_bainvisible_entrypoint_2`).
    ///
    /// # Panics
    ///
    /// For a part other than 0 and 1, where the original reads beside the block (glitch
    /// candidate; its callers pass 0 or 1).
    #[doc(alias = "bainvisible_entrypoint_2")]
    #[doc(alias = "_bainvisible_entrypoint_2")]
    pub fn alpha(&self, part: i32) -> f32 {
        let part = usize::try_from(part)
            .ok()
            .and_then(|part| self.parts.get(part))
            .unwrap_or_else(|| {
                panic!("Invisibility::alpha: the part {part} is not one of the two parts (0 or 1)")
            });
        part.alpha
    }
}

/// The most players the sort holds: the original keeps their distances in an array of eight.
const SORT_CAPACITY: usize = 8;

/// Sorts the players by their distance in the XZ plane to a point, farthest first
/// (`bainvisible_entrypoint_9`): a stable insertion sort of the slots, in place.
///
/// # Panics
///
/// "sort_by_distance: more than eight players" for a longer list (the original writes beside its
/// eight distances; glitch candidate, the count is the roster's drawn-last count).
#[doc(alias = "bainvisible_entrypoint_9")]
#[doc(alias = "_bainvisible_entrypoint_9")]
pub fn sort_by_distance<W: PlayersState>(world: &W, slots: &mut [PlayerSlot], from: &Vec3) {
    assert!(
        slots.len() <= SORT_CAPACITY,
        "sort_by_distance: more than eight players"
    );
    let mut distances = [0.0_f32; SORT_CAPACITY];
    for i in 0..slots.len() {
        let current = slots[i];
        let distance = distance_squared_xz(&world.player(current).physics.work_position(), from);
        let mut j = i;
        while j > 0 && distances[j - 1] < distance {
            slots[j] = slots[j - 1];
            distances[j] = distances[j - 1];
            j -= 1;
        }
        slots[j] = current;
        distances[j] = distance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(alpha: f32) -> InvisiblePart {
        InvisiblePart {
            state: FadeState::VISIBLE,
            delay: 0.0,
            target_alpha: 0.0,
            alpha,
            min_alpha: 0.0,
            max_alpha: 0.0,
            limit_time: 0.0,
            limited: false,
            forced_alpha: 0.0,
            forced_from: 0.0,
            forced_timer: 0.0,
            forced_duration: 0.0,
        }
    }

    fn block() -> Invisibility {
        Invisibility {
            last_position: Vec3::ZERO,
            last_yaw: 0.0,
            activity: 0.0,
            full_speed: 0.0,
            full_turn_rate: 0.0,
            parts: [part(0.25), part(0.75)],
        }
    }

    #[test]
    fn alpha_reads_the_part() {
        assert_eq!(block().alpha(0), 0.25);
        assert_eq!(block().alpha(1), 0.75);
    }

    #[test]
    #[should_panic(expected = "the part 2 is not one of the two parts")]
    fn a_third_part_panics() {
        block().alpha(2);
    }

    #[test]
    #[should_panic(expected = "the part -1 is not one of the two parts")]
    fn a_negative_part_panics() {
        block().alpha(-1);
    }
}
