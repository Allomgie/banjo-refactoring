//! `actors::player::states::first_person::combat` (TU `bs/firstp.c`): firing, hits, dying and
//! knockback of the first person.
//!
//! Declared empty by wave 4d's step 4d-0; the plan `plans/4d/s5/combat.md` fills it. Wave 4d's
//! step K-S5 ported the fire state's reset ([`reset_fire`], [`clear_fire_state`]), which the
//! session's reset calls forward.

use super::memory_mut;
use crate::actors::player::{PlayerSlot, PlayersState};

/// Resets the fire state (`func_80802ED4`, and its wrapper `func_80802F00`): the original stores
/// 4 and then calls [`clear_fire_state`], which stores 0, so the state ends at 0; the first store
/// is kept in the order of the original.
#[doc(alias = "func_80802ED4_bsfirstp")]
#[doc(alias = "func_80802F00_bsfirstp")]
pub fn reset_fire<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    memory_mut(world, player).fire_state = 4;
    clear_fire_state(world, player);
}

/// Sets the fire state to ready (`func_80803124`; its second argument is unread).
#[doc(alias = "func_80803124_bsfirstp")]
pub fn clear_fire_state<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    memory_mut(world, player).fire_state = 0;
}

#[cfg(test)]
mod tests {
    use super::super::memory;
    use super::super::testing::{Probe, SLOT};
    use super::*;

    #[test]
    fn the_reset_ends_with_the_fire_state_at_zero() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).fire_state = 3;
        reset_fire(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fire_state, 0);
    }

    #[test]
    fn clearing_stores_zero() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).fire_state = -1;
        clear_fire_state(&mut world, SLOT);
        assert_eq!(memory(&world, SLOT).fire_state, 0);
    }
}
