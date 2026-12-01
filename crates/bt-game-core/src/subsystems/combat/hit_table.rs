//! `subsystems::combat::hit_table` (TU `gl/hittableDll.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l9/combat.md` fills it.

/// T24. What the hit table answers for an attacker and a target (`_glhittableDll_entrypoint_4`): the
/// row in the high and the column in the low halfword, or one of two sentinels \[O4: two "none" that the
/// callers treat differently, so a typed id, not an `Option`\]. The value passes through (O2). Owner:
/// group L9 (4a's K0-D declared it provisionally in `actors::framework::handlers`, which re-exports it).
/// Used by the player's collision (4c group 4), the eggs (4c group 6), `subsystems::combat` and the
/// kinds of wave 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HitMatch(pub i32);

impl HitMatch {
    /// -1: the target's kind has no row (`resolve_hit` answers `false`).
    pub const NO_ROW: HitMatch = HitMatch(-1);
    /// -2: the row has no rule for the attacker (`resolve_hit` answers `true` without a hit).
    pub const NO_RULE: HitMatch = HitMatch(-2);
}

#[cfg(test)]
mod tests {
    use super::HitMatch;

    #[test]
    fn the_two_sentinels_are_the_originals_negative_answers() {
        assert_eq!(HitMatch::NO_ROW, HitMatch(-1));
        assert_eq!(HitMatch::NO_RULE, HitMatch(-2));
        assert_ne!(HitMatch::NO_ROW, HitMatch::NO_RULE);
    }
}
