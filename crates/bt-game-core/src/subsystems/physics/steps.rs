//! The move steps: the table of six rows of steps that move an actor
//! (`core2/1EE4B30.c`, `func_8010B990` and its neighbours).
//!
//! Skeleton of wave 4b's step K0-D: the records `g2/physics_steps.md` T1 to T5.
//! [`LastStep`] is the state of the last wall and floor tests
//! ([`Physics::last_step`](super::Physics::last_step)); [`Motion`], [`MoveSteps`]
//! and [`MoveResult`] are the arguments and the result of the move methods of
//! [`PhysicsWorld`](super::PhysicsWorld). The functions (F1 to F21 and F29 to
//! F35) are ported by the rest of that plan.

use bt_core::math::vec3::Vec3;

/// T1 \[fixed: S7's third field\]. The results of the last wall and floor
/// tests, for the kinds to read after a move.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LastStep {
    /// `D_80136F20`: where the last wall test ended (the hit point, or the
    /// tested end).
    pub end: Vec3,
    /// `D_80136F30`: the normal of the last wall hit.
    pub wall_normal: Vec3,
    /// `D_80136F40`: the normal of the last floor hit.
    pub floor_normal: Vec3,
}

/// T3 \[fixed, Q-5b1-2 option (a)\]. The local block (+0x18, 0x20 bytes) of
/// every actor the move steps move: eight floats. The kind keeps it as its
/// local-block state or embeds it (5-0's `KindState`); the caller copies it
/// out, passes it and stores it back (4a §4.6).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// +0x18: no step reads it (the kinds' anchor, 5b-1; the eggs' last
    /// move, 4c-6: P4-05, Q-4c6-19).
    pub anchor: Vec3,
    /// +0x24: the forward speed of the motion row (per frame or per
    /// second, by the step).
    pub speed: f32,
    /// +0x28: added by the velocity steps.
    pub velocity: Vec3,
    /// +0x34: the fall steps' vertical speed (added per frame), the
    /// gravity of the vertical-velocity and integrating steps (Q-4b2-21).
    pub vertical: f32,
}

impl Motion {
    /// The block's size.
    pub const SIZE: usize = 0x20;
}

/// T4 \[fixed\]. The move word: six 4-bit selectors, row `r` in bits
/// `4r + 3 .. 4r`; the bits above 23 are not read. Callers name their words
/// as constants (wave 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MoveSteps(pub u32);

impl MoveSteps {
    /// The rows, in the order they run.
    pub const ROWS: usize = 6;
}

/// T5 \[fixed\]. The result bits of a move: a step's 1 shifted by its row.
/// The motion row's steps never answer 1, row 4 has none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MoveResult(pub u32);

impl MoveResult {
    pub const NONE: MoveResult = MoveResult(0);
    /// Row 1: a separation step pushed the actor out of another (Q-4b2-18).
    pub const BUMPED_ACTOR: MoveResult = MoveResult(0x2);
    /// Row 2: the route step put the actor back or its route ended.
    pub const ROUTE_BLOCKED: MoveResult = MoveResult(0x4);
    /// Row 3: the vertical step hit or held the floor (or the cap).
    pub const LANDED: MoveResult = MoveResult(0x8);
    /// Row 5: the wall step hit.
    pub const HIT_WALL: MoveResult = MoveResult(0x20);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_move_results_are_the_bits_of_their_rows() {
        assert_eq!(MoveSteps::ROWS, 6);
        assert_eq!(Motion::SIZE, 0x20);
        assert_eq!(MoveResult::NONE.0, 0);
        assert_eq!(MoveResult::BUMPED_ACTOR.0, 1 << 1);
        assert_eq!(MoveResult::ROUTE_BLOCKED.0, 1 << 2);
        assert_eq!(MoveResult::LANDED.0, 1 << 3);
        assert_eq!(MoveResult::HIT_WALL.0, 1 << 5);
    }
}
