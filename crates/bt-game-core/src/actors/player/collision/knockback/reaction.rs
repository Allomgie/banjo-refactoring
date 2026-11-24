//! The hit reaction (`HitReaction`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/collision_knockback.md` fills it in
//! its own step (nothing is ported here yet).

// ---------------------------------------------------------------- collision_knockback
/// T1. +0xEC \[O14\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitReaction {
    pub entry: Option<HitReactionRef>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitReactionRef(pub u16);
