//! The by-slot interface: tests of the state machine, the flags and the effects.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/api_by_slot.md` fills it in
//! its own steps. Wave 4c's step K1a ports [`is_coughing`] (`func_800F6604`), [`has_flag_17`]
//! (`func_800F690C`) and [`state_has_interrupt_hook`] (`func_800F6C1C`). Wave 4c's step K1b adds
//! [`in_first_person_family`] (`func_800F6720`).
//!
//! Wave 4c's rest adds the tests of the state (`func_800F4B4C` ... `func_800F72DC`): free
//! functions bound by [`PlayersState`] (they read the roster's state table and the blocks of one
//! player), and by [`BySlotServices`] where the original calls another unit.
//!
//! Equivalence decisions: [`has_flag_17`] returns the flag's byte as it is (the original has no
//! `return`: the callee's result stays in the register; the plan's `bool` would lose the raw
//! values of the flag block \[O1\]).

use super::services::BySlotServices;
use crate::actors::player::DroneMode;
use crate::actors::player::EggKind;
use crate::actors::player::PlayerFlagId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::PlayersState;
use crate::actors::player::ShoesMode;
use crate::actors::player::StateClass;
use crate::actors::player::StateScript;
use crate::actors::player::StateTraits;
use crate::actors::player::TransformationId;
use crate::actors::player::effects::cough::CoughState;
use crate::actors::player::party::PartyByte;
use crate::actors::player::state_machine::StateTableWorld;
use crate::actors::player::state_machine::state_class;
use crate::actors::player::state_machine::state_has;

/// Whether the player is coughing (its cough's state is on).
#[doc(alias = "func_800F6604")]
pub fn is_coughing<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).cough.state() == CoughState::ON.0
}

/// The flag 0x17 (the first-person view) of the player, as the byte stored.
#[doc(alias = "func_800F690C")]
pub fn has_flag_17<W: PlayersState>(world: &W, player: PlayerSlot) -> u8 {
    world
        .player(player)
        .flags
        .get(PlayerFlagId::FIRST_PERSON_VIEW)
}

/// Whether the player's current state has an interrupt hook (the state table's getter hands out
/// one for the interrupt script).
#[doc(alias = "func_800F6C1C")]
pub fn state_has_interrupt_hook<W: PlayersState + StateTableWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let current = world.player(player).state.current();
    world.state_hook(current, StateScript::Interrupt).is_some()
}

/// Whether the player's state is of the class 9 (the flight) or has the trait 0x4000 (the bee in
/// the air): the first person's family of states. Both tests read the state table of the roster.
#[doc(alias = "func_800F6720")]
pub fn in_first_person_family<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let table = &world.players().state_table;
    let player = world.player(player);
    player.state.current_is(table, StateClass::FLY) || player.in_trait_4000_state(table)
}

/// Whether the player's current state lacks the trait 0x200000.
#[doc(alias = "func_800F4B4C")]
pub fn state_lacks_trait_200000<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    !world
        .player(player)
        .state
        .current_has(&world.players().state_table, StateTraits(0x20_0000))
}

/// Whether the player's current state lacks the trait 0x20000.
#[doc(alias = "func_800F4BE4")]
pub fn state_lacks_trait_20000<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    !world
        .player(player)
        .state
        .current_has(&world.players().state_table, StateTraits(0x2_0000))
}

/// Whether the player's current state has the traits, by the state table's own test (the
/// original asks the table about the state it reads off the player).
fn has_traits<W: PlayersState>(world: &W, player: PlayerSlot, traits: u32) -> bool {
    let current = world.player(player).state.current();
    state_has(&world.players().state_table, current, StateTraits(traits))
}

/// Whether the player's current state is of the class, by the state table's class of the id.
fn has_class<W: PlayersState>(world: &W, player: PlayerSlot, class: i16) -> bool {
    let current = world.player(player).state.current();
    state_class(&world.players().state_table, current) == StateClass(class)
}

/// Whether the player's state has the trait 0x400000.
#[doc(alias = "func_800F64DC")]
pub fn in_state_traits_400000<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_traits(world, player, 0x40_0000)
}

/// Whether the player's state has the trait 0x200.
#[doc(alias = "func_800F67EC")]
pub fn in_state_traits_200<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_traits(world, player, 0x200)
}

/// Whether the player's state has the trait 0x100000.
#[doc(alias = "func_800F6E00")]
pub fn in_state_traits_100000<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_traits(world, player, 0x10_0000)
}

/// Whether the player's state is of the class 0xE.
#[doc(alias = "func_800F70BC")]
pub fn in_class_e<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let table = &world.players().state_table;
    world
        .player(player)
        .state
        .current_is(table, StateClass(0xE))
}

/// Whether the player's state is of the class 0xA.
#[doc(alias = "func_800F6590")]
pub fn in_class_a<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_class(world, player, 0xA)
}

/// Whether the player's state is of the class 2.
#[doc(alias = "func_800F6C88")]
pub fn in_class_2<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_class(world, player, 2)
}

/// Whether the player's state is of the class 0x12.
#[doc(alias = "func_800F6DA0")]
pub fn in_class_12<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_class(world, player, 0x12)
}

/// Whether the player's state is of the class 0x13.
#[doc(alias = "func_800F6E40")]
pub fn in_class_13<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_class(world, player, 0x13)
}

/// Whether the player's state is of the class 8.
#[doc(alias = "func_800F7018")]
pub fn in_class_8<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    has_class(world, player, 8)
}

/// Whether the player is in the state 0x6F.
#[doc(alias = "func_800F66F0")]
pub fn in_state_6f<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).state.current() == PlayerStateId(0x6F)
}

/// Whether the player is in one of the climbing states (0x1A to 0x1E, 0xA4, 0xA5).
#[doc(alias = "func_800F6AA4")]
pub fn in_climb_state<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    matches!(
        world.player(player).state.current().0,
        0x1A..=0x1E | 0xA4 | 0xA5
    )
}

/// Whether the player is a drone (its state has the trait 8) in the drone mode.
fn drone_mode_is<W: PlayersState>(world: &W, player: PlayerSlot, mode: DroneMode) -> bool {
    world
        .player(player)
        .state
        .current_has(&world.players().state_table, StateTraits(8))
        && world.player(player).drone.mode() == mode
}

/// Whether the player is a drone that walks to a target (the mode 1).
#[doc(alias = "func_800F68B8")]
pub fn is_walking_as_drone<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    drone_mode_is(world, player, DroneMode::WALK)
}

/// Whether the player is a drone in the slide mode (9).
#[doc(alias = "func_800F6EAC")]
pub fn drone_mode_is_9<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    drone_mode_is(world, player, DroneMode::SLIDE)
}

/// Whether the player is a drone waiting for the clockwork Kazooie (the mode 0xE).
#[doc(alias = "func_800F7180")]
pub fn drone_mode_is_e<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    drone_mode_is(world, player, DroneMode::WAIT_FOR_CLOCKWORK)
}

/// Whether the player's state is not a drone state (lacks the trait 8).
#[doc(alias = "func_800F711C")]
pub fn is_not_drone<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    !world
        .player(player)
        .state
        .current_has(&world.players().state_table, StateTraits(8))
}

/// Whether the player is not fully invulnerable (the invulnerability's state is not 3).
#[doc(alias = "func_800F70EC")]
pub fn not_fully_invulnerable<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).invulnerability.state() != 3
}

/// Whether the player has the egg kind 7 selected.
#[doc(alias = "func_800F7150")]
pub fn has_egg_kind_7<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world
        .player(player)
        .egg_selection
        .selected(&world.players().egg_lists)
        == EggKind(7)
}

/// Whether the player wears shoes: 0 where its state lacks the trait 0x80, else 2 for the turbo
/// trainers and 1 for any other mode.
#[doc(alias = "func_800F7058")]
pub fn shoes_worn<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    let block = world.player(player);
    if !block
        .state
        .current_has(&world.players().state_table, StateTraits(0x80))
    {
        return 0;
    }
    if block.shoes.mode() == ShoesMode::TURBO_TRAINERS {
        2
    } else {
        1
    }
}

/// Whether the player stands still: it asks for no horizontal speed, is in the state 1, or has the
/// trait 0x1000.
#[doc(alias = "func_800F651C")]
pub fn stands_still<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let block = world.player(player);
    if block.physics.target_speed() == 0.0 {
        return true;
    }
    if block.state.current() == PlayerStateId(1) {
        return true;
    }
    block
        .state
        .current_has(&world.players().state_table, StateTraits(0x1000))
}

/// Whether the player is high above the water: the surface is more than 4 above it and the
/// water's flags have 0x2000.
#[doc(alias = "func_800F6968")]
pub fn high_above_water<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let block = world.player(player);
    block.collision.water_height() - block.position.y() > 4.0
        && block.collision.water_flags().0 & 0x2000 != 0
}

/// Whether the player is stable on a floor with the flag 0x2000.
#[doc(alias = "func_800F69E8")]
pub fn stable_on_water_floor<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let block = world.player(player);
    block.is_stable() && block.collision.floor_has(0x2000) != 0
}

/// Whether the player is under the surface and the water's flags have both 0x2000 and 0x20000.
#[doc(alias = "func_800F6A38")]
pub fn swimming_at_surface<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let block = world.player(player);
    block.in_water() != 0 && block.collision.water_flags().0 & 0x2_2000 == 0x2_2000
}

/// Whether the player's party is busy: its state has the trait 4, or the party's byte
/// (`D_801354F9`) is not 0.
#[doc(alias = "func_800F6CC8")]
pub fn is_busy<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world
        .player(player)
        .state
        .current_has(&world.players().state_table, StateTraits(4))
        || world.players().party.byte(PartyByte::MemberDied) != 0
}

/// Whether the player is locked (a control lock is on the stack) and its state has the trait 0x10.
#[doc(alias = "func_800F6D50")]
pub fn locked_and_shrugging<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let block = world.player(player);
    block.is_locked()
        && block
            .state
            .current_has(&world.players().state_table, StateTraits(0x10))
}

/// Whether the player is on the ground (it just landed) or has the flag 0x26.
#[doc(alias = "func_800F72DC")]
pub fn on_floor_or_flag_26<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let block = world.player(player);
    block.collision.just_landed() || block.flags.get(PlayerFlagId(0x26)) != 0
}

/// Whether the state can be used now: no lock, no walking to a target as a drone, not busy, and
/// not in the states 0xED and 0x157.
#[doc(alias = "func_800F4C24")]
pub fn can_use_current<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    if world.player(player).is_locked()
        || is_walking_as_drone(world, player)
        || is_busy(world, player)
    {
        return false;
    }
    !matches!(world.player(player).state.current().0, 0xED | 0x157)
}

/// Whether nothing keeps the player from interacting: no lock, no frozen input, not walking to a
/// target as a drone, not busy, no warp under way.
#[doc(alias = "func_800F6774")]
pub fn can_interact<W: PlayersState + BySlotServices>(world: &mut W, player: PlayerSlot) -> bool {
    !world.player(player).is_locked()
        && !super::actions::input_fully_locked(world, player)
        && !is_walking_as_drone(world, player)
        && !is_busy(world, player)
        && !world.warp_pending()
}

/// Whether the actors may notice the player, the player is not fully invulnerable and its state
/// has an interrupt hook.
#[doc(alias = "func_800F682C")]
pub fn can_be_interrupted<W: PlayersState + StateTableWorld + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if world.player(player).is_locked() {
        return false;
    }
    if !world.noticeable(player) {
        return false;
    }
    if world.player(player).invulnerability.state() == 3 {
        return false;
    }
    state_has_interrupt_hook(world, player)
}

/// Whether the player looks through the first-person view: the flag 0x17 is set, or the camera's
/// first-person state is 3.
#[doc(alias = "func_800F6B40")]
pub fn looks_in_first_person<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    has_flag_17(world, player) != 0 || world.first_person_camera(player).0 == 3
}

/// Whether the player is a snowball with at least 5 health.
#[doc(alias = "func_800F6B94")]
pub fn strong_snowball<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    world.player(player).common.transformation() == TransformationId::SNOWBALL
        && world.health_of_player(player) >= 5
}

/// Whether the player rests for the sub-game: its form walks on the ground, the displacement
/// is 0 in x and z, it is stable, and its vertical velocity matches the floor's slope flag.
#[doc(alias = "func_800F6F00")]
pub fn resting_for_sub_game<W: PlayersState + BySlotServices>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if world.form_walks_on_ground(player) == 0 {
        return true;
    }
    let block = world.player(player);
    let displacement = block.collision.displacement();
    if displacement.x != 0.0 || displacement.z != 0.0 {
        return false;
    }
    if !block.is_stable() {
        return false;
    }
    let vertical = block.physics.velocity().y;
    if block.collision.floor_flags().0 & 0x8000 != 0 {
        return (-1.0..0.0).contains(&vertical);
    }
    vertical == -1.0
}
