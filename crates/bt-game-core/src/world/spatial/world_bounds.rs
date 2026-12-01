//! The player's world-bounds check: whether the player left the map's box
//! (`core2/1E72180.c`, Player +0xBC; plan `g1/spatial_map.md` T1 to T3 and
//! F16 to F19 with the helpers H3 and H4).
//!
//! Step rest_spatial_map ports [`init_world_bounds`] (`func_80098898`),
//! [`check_world_bounds`] (`func_800989E4`) with the helper `leave_world`,
//! [`WorldBoundsCheck::set_enabled`] (`func_80098B4C`),
//! [`WorldBoundsCheck::corners`] (`func_80098B5C`) and
//! [`WorldBoundsMargins::for_map`] (the table walk of `func_80098898`).
//! `func_80098890`, the size of the block (0x1C bytes) for the player's
//! allocator, is dropped (D-20: the block is a field of the player).
//!
//! [`WorldBoundsCheck`] is the player's block (R-component, 4b §3.3: 4c's
//! `Player` holds it, the 4b function takes it beside the world and the slot);
//! [`WorldBoundsMargins`] is the ROM table `D_80117EC0`
//! ([`Spatial::bounds_margins`](super::Spatial::bounds_margins), loaded at
//! start-up by `bt_game`).
//!
//! Equivalence decisions:
//!
//! * The original's table walk stops at the first row whose map is 0 (the
//!   row every other map gets) or equals the current map; a table without
//!   such a row makes it read past the table, and the port panics
//!   ([`WorldBoundsMargins::for_map`]).
//! * `func_800989E4` is called with the player's pointer, and reads the
//!   slot from the player's +0x184; the port takes the slot and the block
//!   beside the world. Its callees reach the port through 4c's service
//!   traits as far as they exist on main (`PartyWorld::is_controlled`,
//!   `SessionWorld::return_to_replay_menu` and `MovementWorld::set_physics_mode`
//!   are declared by this step; `PlayerWorld` is stage F's stand-in for the
//!   rest). The transformation, the party mode, the interrupts and the
//!   physics mode are the words the original compares and passes
//!   ([`KAZOOIE`], [`CLOCKWORK_KAZOOIE`], the interrupts and [`FALLING_OUT`]);
//!   4c names them, and the values are what this module needs.
//! * The original's `func_8008DAA8` and the callees that take the player's
//!   pointer are asked with the slot; `func_800F7B9C` with the player's
//!   index, which is the slot.
//!
//! Bugs of the original: none reproduced here.

use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::InterruptId;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::session::SessionWorld;
use crate::world::manager::ManagerWorld;
use crate::world::scene::SceneWorld;
use crate::world::scene::map_layers::SectionCheck;
use crate::world::spatial::SpatialState;
use crate::world::transit::TransitWorld;
use bt_core::math::geometry::is_point_in_box;
use bt_core::math::vec3::{Vec3, int_to_float};

/// T1 \[fixed, 4b §3.3\]. The player's block at +0xBC (0x1C bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldBoundsCheck {
    /// +0x00.
    pub high: Vec3,
    /// +0x0C.
    pub low: Vec3,
    /// +0x18 \[O1 form: the writers store 0 and 1\]: the player was found outside.
    pub outside: u8,
    /// +0x19 \[O1 form: the setter stores the negation of its argument\].
    pub disabled: u8,
}

/// T2 \[fixed\]. A row of the table `D_80117EC0` (ROM content): how far a
/// map's check reaches beyond the map's box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldBoundsMargin {
    pub map: i16,
    /// Taken off the low corner.
    pub below: [i16; 3],
    /// Added to the high corner.
    pub above: [i16; 3],
}

/// T3 \[fixed\]. The table: rows by map, then the row every other map gets
/// (its map is 0). Loaded at start-up by `bt_game`; a field of `Spatial` in the port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldBoundsMargins(pub Vec<WorldBoundsMargin>);

impl WorldBoundsMargins {
    /// H3 \[preferred\]. The row of a map: the first row with the map, or the
    /// row with map 0 (the original's walk stops at either).
    ///
    /// # Panics
    ///
    /// For a table that has neither a row of the map nor a row with map 0:
    /// the original reads past the table (the game's table ends with such a
    /// row).
    pub fn for_map(&self, map: i32) -> &WorldBoundsMargin {
        self.0
            .iter()
            .find(|row| row.map == 0 || i32::from(row.map) == map)
            .expect("the world-bounds table has no row for the map and no row with map 0")
    }
}

impl WorldBoundsCheck {
    /// F18 \[fixed\]. Switches the check on or off (the argument is only
    /// tested): `disabled` becomes 0 or 1, the negation of the argument.
    /// \[D\]: `int` without a result.
    #[doc(alias = "func_80098B4C")]
    pub fn set_enabled(&mut self, enabled: bool) {
        self.disabled = u8::from(!enabled);
    }

    /// F19 \[fixed; O6: returned\]. The low and the high corner. \[D\]: `int`
    /// without a result.
    #[doc(alias = "func_80098B5C")]
    #[doc(alias = "func_800F586C")]
    pub fn corners(&self) -> (Vec3, Vec3) {
        (self.low, self.high)
    }
}

/// The transformation id of Kazooie, which the check treats apart.
pub const KAZOOIE: TransformationId = TransformationId(0xB);
/// The transformation id of the clockwork Kazooie, which the check treats
/// apart.
pub const CLOCKWORK_KAZOOIE: TransformationId = TransformationId(0x11);
/// The party mode in which Kazooie leaving the world gets its own interrupt.
pub const PARTY_MODE_SPLIT_FALL: PartyMode = PartyMode(3);
/// The interrupt a clockwork Kazooie gets when it leaves the world.
pub const INTERRUPT_CLOCKWORK_OUT: InterruptId = InterruptId(0x1F);
/// The interrupt Kazooie gets when it leaves the world in the party mode
/// [`PARTY_MODE_SPLIT_FALL`].
pub const INTERRUPT_KAZOOIE_OUT: InterruptId = InterruptId(0x88);
/// The physics mode a player outside the world is put in on every later
/// frame.
pub const FALLING_OUT: PlayerPhysicsMode = PlayerPhysicsMode(7);

/// F16 \[fixed\]. Sets the block up for the current map: the map's play
/// bounds as floats (the high corner first in the block), widened by the
/// map's margins (the low corner less the row's first three halfwords, the
/// high corner plus the last three); not outside, not disabled.
#[doc(alias = "func_80098898")]
pub fn init_world_bounds<W: ManagerWorld + SceneWorld + SpatialState>(
    world: &mut W,
    check: &mut WorldBoundsCheck,
) {
    let map = world.current_map();
    let (low, high) = world.play_bounds();
    int_to_float(&mut check.low, &low);
    int_to_float(&mut check.high, &high);
    let margin = *world.spatial().bounds_margins.for_map(i32::from(map.0));
    check.low.x -= f32::from(margin.below[0]);
    check.low.y -= f32::from(margin.below[1]);
    check.low.z -= f32::from(margin.below[2]);
    check.high.x += f32::from(margin.above[0]);
    check.high.y += f32::from(margin.above[1]);
    check.high.z += f32::from(margin.above[2]);
    check.outside = 0;
    check.disabled = 0;
}

/// What the check reaches.
pub trait BoundsCheckWorld:
    SceneWorld
    + PartyWorld
    + MovementWorld
    + StateMachineWorld
    + SessionWorld
    + PlayerWorld
    + TransitWorld
{
}

impl<
    W: SceneWorld
        + PartyWorld
        + MovementWorld
        + StateMachineWorld
        + SessionWorld
        + PlayerWorld
        + TransitWorld,
> BoundsCheckWorld for W
{
}

/// F17 \[fixed\]. A frame of the check for a controlled player: nothing
/// while the check is disabled or the sections hold the player; outside the
/// box (or lost by the sections) the first time: the way out
/// (`leave_world`); every later frame: the player's physics mode for falling
/// out. The player's position is asked before the box is tested, also when
/// the sections lost the player.
#[doc(alias = "func_800989E4")]
pub fn check_world_bounds<W: BoundsCheckWorld>(
    world: &mut W,
    player: PlayerSlot,
    check: &mut WorldBoundsCheck,
) {
    if !PartyWorld::is_controlled(world, player) || check.disabled != 0 {
        return;
    }
    let section = world.section_check();
    if section == SectionCheck::Covered {
        return;
    }
    let position = world.player_own_position(player);
    let lost = section == SectionCheck::Lost;
    if !lost && is_point_in_box(&check.low, &check.high, &position) {
        return;
    }
    if check.outside == 0 {
        check.outside = 1;
        leave_world(world, player);
    } else {
        world.set_physics_mode(player, FALLING_OUT);
    }
}

/// H4 \[preferred\]. The way out of the world, by game mode and
/// transformation: a multiplayer or replay game goes back to the replay
/// menu; a clockwork Kazooie and a Kazooie in party mode 3 get an interrupt;
/// any other player returns to the map.
fn leave_world<W: BoundsCheckWorld>(world: &mut W, player: PlayerSlot) {
    if world.in_multiplayer() || world.in_replay_mode() {
        world.return_to_replay_menu();
        return;
    }
    match world.transformation_of(player) {
        CLOCKWORK_KAZOOIE => {
            world.send_interrupt(player, INTERRUPT_CLOCKWORK_OUT);
            return;
        }
        KAZOOIE if world.party_mode() == PARTY_MODE_SPLIT_FALL => {
            world.send_interrupt(player, INTERRUPT_KAZOOIE_OUT);
            return;
        }
        _ => {}
    }
    world.return_to_map(player);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(map: i16, below: i16, above: i16) -> WorldBoundsMargin {
        WorldBoundsMargin {
            map,
            below: [below; 3],
            above: [above; 3],
        }
    }

    fn table() -> WorldBoundsMargins {
        WorldBoundsMargins(vec![row(0x136, 1, 2), row(0x155, 3, 4), row(0, 5, 6)])
    }

    #[test]
    fn a_map_gets_its_row_and_every_other_map_the_last() {
        let table = table();
        assert_eq!(table.for_map(0x136).below, [1; 3]);
        assert_eq!(table.for_map(0x155).above, [4; 3]);
        assert_eq!(table.for_map(0x137).below, [5; 3]);
        assert_eq!(table.for_map(0).above, [6; 3]);
        assert_eq!(table.for_map(-1).above, [6; 3]);
    }

    #[test]
    fn the_walk_stops_at_the_first_row_with_map_zero() {
        let table = WorldBoundsMargins(vec![row(0, 7, 8), row(0x136, 1, 2)]);
        assert_eq!(table.for_map(0x136).below, [7; 3]);
    }

    #[test]
    #[should_panic(expected = "no row for the map and no row with map 0")]
    fn an_empty_table_panics() {
        WorldBoundsMargins::default().for_map(1);
    }

    #[test]
    fn the_check_is_switched_by_the_negated_argument() {
        let mut check = WorldBoundsCheck::default();
        check.set_enabled(false);
        assert_eq!(check.disabled, 1);
        check.set_enabled(true);
        assert_eq!(check.disabled, 0);
    }

    #[test]
    fn the_corners_are_low_then_high() {
        let check = WorldBoundsCheck {
            high: Vec3::new(1.0, 2.0, 3.0),
            low: Vec3::new(-1.0, -2.0, -3.0),
            ..WorldBoundsCheck::default()
        };
        assert_eq!(check.corners(), (check.low, check.high));
    }
}
