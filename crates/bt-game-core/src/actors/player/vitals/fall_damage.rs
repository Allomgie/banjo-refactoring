//! Fall damage (`FallDamage`, `core2/1E6EC70.c`).
//!
//! The block at +0x7C of a player: where a fall started, how it is tracked, and the damage (kind
//! and amount) the ROM table gives for the height fallen. Wave 4c's rest ports the table walk
//! ([`damage_of`], [`fall_damage_for`]), the block's getters and setters ([`fall_damage`],
//! [`fall_height`], [`FallDamage::mode`], [`set_fall_mode`], [`reset_fall_height`]) and its steps
//! ([`init_fall_damage`], [`update_fall_damage`]).
//!
//! Equivalence decisions:
//!
//! * The ROM table (`D_80117E60`, rows of a height, a kind and an amount) comes from
//!   [`FallDamageServices::fall_rows`], from its fourth word on, where the original starts to
//!   walk; a negative height ends it. A table without one would run off in the original; the
//!   port stops at the slice's end (the ROM's table has one).
//! * The height of a fall is the difference of the heights as an `i32`
//!   ([`truncate_to_i32`]: it panics where the console's
//!   conversion stops the game, for a height of 2^31 or more).
//! * [`damage_of`] leaves the kind alone when no row applies (the original's out-parameter);
//!   [`fall_damage_for`] zeroes it first.
//! * `func_8009557C` (the mode's getter) is [`FallDamage::mode`] on the block, not a function of
//!   the player; `func_80095588` is [`set_fall_mode`], which restarts the fall from here for the
//!   modes 2 and 3.
//! * `func_8009561C` asks the movement class, the stability and the state first and the medium
//!   only when the player is not stable, as the original does.

use crate::actors::player::{
    MediumClass, MovementClass, PlayerSlot, PlayerStateId, PlayersState, StateClass,
};
use crate::subsystems::cheats::{Cheat, CheatWorld};

/// The cheat that zeroes the kind of the fall damage handed out ([`fall_damage`]).
const NO_FALL_KIND_CHEAT: Cheat = Cheat(3);

/// The states that restart the fall from the player's position ([`update_fall_damage`]).
const FALL_RESTART_STATE_A: PlayerStateId = PlayerStateId(0xBE);
const FALL_RESTART_STATE_B: PlayerStateId = PlayerStateId(0x15C);

/// The tolerance every row's height gets (`func_80095388`'s 1000).
const FALL_TOLERANCE: i32 = 1000;

/// The extra tolerance Banjo gets in a state of the class [`StateClass::SHACK_PACK`].
const BANJO_FALL_BONUS: i32 = 1000;

use crate::actors::player::TransformationId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;

/// One row of the fall damage's table (`D_80117E60`: 4 bytes; ROM content, read at run time).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FallRow {
    /// The height a fall must exceed (with the tolerance); negative: the end of the table.
    pub height: i16,
    pub kind: u8,
    pub amount: u8,
}

/// What the fall damage asks of other parts of the game: the ROM table, the player's states and
/// its movement. One method per original callee.
pub trait FallDamageServices: PlayersState {
    /// `D_80117E60`, from its fourth word on: the rows of the table.
    fn fall_rows(&self) -> &[FallRow];
    /// `func_8009E71C`. Whether the player's state is of the class.
    fn state_class_is(&mut self, player: PlayerSlot, class: StateClass) -> bool;
    /// `func_800F3ED0`. How the player moves.
    fn movement_class(&mut self, player: PlayerSlot) -> MovementClass;
    /// `func_800F6C5C`. Whether the player is stable (`PlayerWorld::is_stable`; that trait is
    /// too wide to ask for one method).
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F40EC`. 0, 1 or 2: in the air or under water.
    fn medium_class(&mut self, player: PlayerSlot) -> MediumClass;
}

/// The fall damage's block (+0x7C, 0x18 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FallDamage {
    /// +0x00: where the fall started.
    pub start: Vec3,
    pub mode: FallMode, // +0x0C
    /// +0x10, +0x14: the damage's kind and amount of the fall so far.
    pub kind: i32,
    pub damage: i32,
}

impl FallDamage {
    /// How the fall is tracked (`func_8009557C`).
    #[doc(alias = "func_8009557C")]
    pub fn mode(&self) -> FallMode {
        self.mode
    }
}

/// The kind and the amount of the first row whose height plus the tolerance and `bonus` is below
/// the height fallen; `None` when no row applies (`func_80095388`).
#[doc(alias = "func_80095388")]
pub fn damage_of(rows: &[FallRow], height: i32, bonus: i32) -> Option<(u8, u8)> {
    let tolerance = bonus.wrapping_add(FALL_TOLERANCE);
    rows.iter()
        .take_while(|row| row.height >= 0)
        .find(|row| i32::from(row.height).wrapping_add(tolerance) < height)
        .map(|row| (row.kind, row.amount))
}

/// The kind and the damage of a fall from `height`: none for a negative height; Banjo in a state
/// of the class [`StateClass::SHACK_PACK`] gets the tolerance `BANJO_FALL_BONUS`
/// (`func_800953E0`).
pub fn fall_damage_for<W: FallDamageServices>(
    world: &mut W,
    player: PlayerSlot,
    height: i32,
) -> (i32, i32) {
    if height < 0 {
        return (0, 0);
    }
    let banjo = world.player(player).common.transformation() == TransformationId::BANJO;
    let bonus = if banjo && world.state_class_is(player, StateClass::SHACK_PACK) {
        BANJO_FALL_BONUS
    } else {
        0
    };
    damage_of(world.fall_rows(), height, bonus).map_or((0, 0), |(kind, amount)| {
        (i32::from(kind), i32::from(amount))
    })
}

/// Stores the damage of the fall so far in the block (`func_80095490`).
fn store_fall_damage<W: FallDamageServices>(world: &mut W, player: PlayerSlot) {
    let height = fall_height_of(world, player);
    let (kind, damage) = fall_damage_for(world, player, height);
    let block = &mut world.player_mut(player).fall_damage;
    block.kind = kind;
    block.damage = damage;
}

/// The height fallen so far, in whole units.
fn fall_height_of<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    let player = world.player(player);
    truncate_to_i32(player.fall_damage.start.y - player.position.get().y)
}

/// The damage and the kind of the fall so far (`func_800954E8`); the cheat 3 zeroes the kind.
#[doc(alias = "func_800954E8")]
pub fn fall_damage<W: PlayersState + CheatWorld>(world: &mut W, player: PlayerSlot) -> (i32, i32) {
    let block = world.player(player).fall_damage;
    let kind = if world.cheat_active(NO_FALL_KIND_CHEAT) {
        0
    } else {
        block.kind
    };
    (block.damage, kind)
}

/// The height fallen so far, as a float (`func_80095534`).
#[doc(alias = "func_80095534")]
pub fn fall_height<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    fall_height_of(world, player) as f32
}

/// Sets how the fall is tracked (`func_80095588`); the modes 2 and 3 restart the fall from here.
#[doc(alias = "func_80095588")]
pub fn set_fall_mode<W: PlayersState>(world: &mut W, player: PlayerSlot, mode: i32) {
    let mode = FallMode(mode as u8);
    world.player_mut(player).fall_damage.mode = mode;
    if mode == FallMode::RESTART || mode == FallMode::RESTART_JUMP {
        reset_fall_height(world, player);
    }
}

/// Restarts the fall from the player's position (`func_800956B8`).
#[doc(alias = "func_800956B8")]
pub fn reset_fall_height<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let player = world.player_mut(player);
    player.fall_damage.start = player.position.get();
}

/// The init step: the fall starts here and is tracked, with no damage (`func_800955CC`).
#[doc(alias = "func_800955CC")]
pub fn init_fall_damage<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.fall_damage.start = block.position.get();
    block.fall_damage.mode = FallMode::NONE;
    set_fall_mode(world, player, i32::from(FallMode::TRACKING.0));
    let block = &mut world.player_mut(player).fall_damage;
    block.kind = 0;
    block.damage = block.kind;
}

/// The update step: a stable player, one in a medium, in one of two states or flying restarts the
/// fall from its position; then the damage so far is stored (`func_8009561C`).
#[doc(alias = "func_8009561C")]
pub fn update_fall_damage<W: FallDamageServices>(world: &mut W, player: PlayerSlot) {
    let movement = world.movement_class(player);
    let stable = world.is_stable(player);
    let state = world.player(player).state.current;
    if stable
        || world.medium_class(player) != MediumClass::GROUND
        || state == FALL_RESTART_STATE_A
        || state == FALL_RESTART_STATE_B
        || movement == MovementClass::FLYING
    {
        reset_fall_height(world, player);
        set_fall_mode(world, player, i32::from(FallMode::TRACKING.0));
    }
    store_fall_damage(world, player);
}

/// How a fall is tracked (+0x0C) \[O2: the setter's callers store 1, 2, 3\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FallMode(pub u8);
impl FallMode {
    pub const NONE: Self = Self(0);
    pub const TRACKING: Self = Self(1);
    /// Restart from here (the flap, the peck).
    pub const RESTART: Self = Self(2);
    /// Restart from here (the jump).
    pub const RESTART_JUMP: Self = Self(3);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<FallRow> {
        [(10, 1, 2), (5, 3, 4), (-1, 9, 9), (0, 7, 7)]
            .into_iter()
            .map(|(height, kind, amount)| FallRow {
                height,
                kind,
                amount,
            })
            .collect()
    }

    #[test]
    fn the_first_row_below_the_fall_gives_its_kind_and_amount() {
        let rows = rows();
        // Tolerance 1000: the first row applies above 1010, the second above 1005.
        assert_eq!(damage_of(&rows, 1011, 0), Some((1, 2)));
        assert_eq!(damage_of(&rows, 1010, 0), Some((3, 4)));
        assert_eq!(damage_of(&rows, 1006, 0), Some((3, 4)));
        assert_eq!(damage_of(&rows, 1005, 0), None);
        // The bonus raises every row's bound.
        assert_eq!(damage_of(&rows, 1011, 1000), None);
        assert_eq!(damage_of(&rows, 2011, 1000), Some((1, 2)));
    }

    #[test]
    fn a_negative_height_ends_the_walk() {
        let rows = rows();
        assert_eq!(damage_of(&rows, i32::MAX, 0), Some((1, 2)));
        assert_eq!(damage_of(&rows[2..], i32::MAX, 0), None);
        assert_eq!(damage_of(&[], 5000, 0), None);
    }

    #[test]
    fn the_block_holds_the_modes_the_callers_store() {
        let mut block = FallDamage::default();
        assert_eq!(block.mode(), FallMode::NONE);
        block.mode = FallMode::RESTART_JUMP;
        assert_eq!(block.mode(), FallMode(3));
    }
}
