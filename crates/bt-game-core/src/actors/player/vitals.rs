//! Health, air, fall damage and invulnerability.
//!
//! This file holds the health of a player (`core2/1E7AB30.c`): the player's own health in a
//! deathmatch, its transformation's otherwise; the damage switch, the cheats and the
//! regeneration. The table of healths is [`mod@health`], the air [`air`], the fall damage
//! [`fall_damage`], the invulnerability [`invulnerability`] and the extra honeycombs
//! [`extra_health`].
//!
//! Equivalence decisions:
//!
//! * The original asks the player's ammunition (`+0x158`) in each function whether a deathmatch
//!   runs; the port asks `Player::deathmatch`. A deathmatch keeps each player's health by its slot
//!   (`Player::slot`, +0x184).
//! * [`change_health`] in a deathmatch ignores the damage switch; outside one the switch refuses
//!   damage only (a negative delta), a transformation without health refuses everything.
//! * The original's `func_800A18C8` and `func_800A1870` hand the slot to the slot's health
//!   function and leave the value in the register it was passed in; the port passes it
//!   ([`init_deathmatch_health`], [`set_health`]).
//! * The functions whose result nobody reads and that have no `return` in the original
//!   (`func_800A1618`, `func_800A16F4`, `func_800A18C8`, `func_800A1870`, `func_800A17A8`)
//!   return nothing; `func_800A1718` and `func_800A1760` hand the callee's result through in the
//!   assembly, so [`fn@health`] and [`max_health`] return it.
//! * The regeneration step takes the frame's time as an argument ([`regenerate`]): the original
//!   reads it inside the timer's countdown.

pub mod air;
pub mod extra_health;
pub mod fall_damage;
pub mod health;
pub mod invulnerability;

use crate::actors::framework::world::MusicWorld;
use crate::actors::player::Player;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::StepTimerId;
use crate::actors::player::TransformationId;
use crate::actors::player::vitals::health::{
    add_health, change_slot_health, set_slot_health, set_slot_max_health, slot_health,
    slot_max_health,
};
use crate::subsystems::cheats::{Cheat, CheatWorld};
use bt_render::animation::AnimationEvaluator;

/// The cheat that makes the player regenerate (`func_800D3E40(4)`).
const REGENERATION_CHEAT: Cheat = Cheat(4);

/// The step timer of the regeneration (`_batimer_set(player, 0xE, 3.0)`) and its time.
const REGENERATION_TIMER: StepTimerId = StepTimerId(0xE);
const REGENERATION_TIME: f32 = 3.0;

/// The track played when the regeneration heals (`func_800FC660(8)`).
const REGENERATION_JINGLE: i32 = 8;

/// What a change of health asks of the health display.
pub trait HealthDisplayWorld {
    /// `func_800A1294`. Shows the health counter; `at_once`: without the rolling count.
    fn health_changed(&mut self, at_once: bool);
}

/// Refuses the damage: sets the byte that does (`func_800A1618`; the original has no `return`).
#[doc(alias = "func_800A1618")]
pub fn set_damage_blocked<W: PlayersState>(world: &mut W, blocked: i32) {
    world.players_mut().health.damage_blocked = blocked as u8;
}

/// The player's health: its slot's in a deathmatch, else its transformation's (`func_800A1718`).
#[doc(alias = "func_800A1718")]
#[doc(alias = "func_800F5578")]
pub fn health<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    let player = world.player(player);
    if player.deathmatch.is_some() {
        i32::from(slot_health(world, player.slot))
    } else {
        i32::from(
            world
                .players()
                .health
                .current(player.common.transformation()),
        )
    }
}

/// The player's highest health, as [`fn@health`] (`func_800A1760`; the original passes the player as
/// an extra argument).
#[doc(alias = "func_800A1760")]
#[doc(alias = "func_800F55A4")]
pub fn max_health<W: PlayersState>(world: &W, player: PlayerSlot) -> i32 {
    let player = world.player(player);
    if player.deathmatch.is_some() {
        i32::from(slot_max_health(world, player.slot))
    } else {
        i32::from(world.players().health.max(player.common.transformation()))
    }
}

/// Adds `delta` to the player's health (`func_800A17A8`). In a deathmatch the slot's health
/// changes. Else a refused damage (the switch) and a transformation without health change
/// nothing; the cheat 9 turns `delta` into the highest health; the display is told; the cheat 4
/// starts the regeneration's timer.
#[doc(alias = "func_800A17A8")]
#[doc(alias = "func_800F4924")]
pub fn change_health<W: PlayersState + MusicWorld + CheatWorld + HealthDisplayWorld>(
    world: &mut W,
    player: PlayerSlot,
    delta: i32,
) {
    let (deathmatch, slot, character) = {
        let player = world.player(player);
        (
            player.deathmatch.is_some(),
            player.slot,
            player.common.transformation(),
        )
    };
    if deathmatch {
        change_slot_health(world, slot, delta);
        return;
    }
    if delta < 0 && world.players().health.damage_blocked != 0 {
        return;
    }
    let max = world.players().health.max(character);
    if max == 0 {
        return;
    }
    let delta = if world.cheat_active(Cheat::HONEYKING) {
        i32::from(world.players().health.max(character))
    } else {
        delta
    };
    add_health(world, character, delta);
    world.health_changed(false);
    if world.cheat_active(REGENERATION_CHEAT) {
        world
            .player_mut(player)
            .step_timers
            .set(REGENERATION_TIMER, REGENERATION_TIME);
    }
}

/// Sets the player's health (`func_800A1870`): its slot's in a deathmatch, else its
/// transformation's, and the display is told. The original passes the slot only to the slot's
/// function (the value stays in the register); the port passes the value.
#[doc(alias = "func_800A1870")]
#[doc(alias = "func_800F81A8")]
pub fn set_health<W: PlayersState + HealthDisplayWorld>(
    world: &mut W,
    player: PlayerSlot,
    value: i32,
) {
    let (deathmatch, slot, character) = {
        let player = world.player(player);
        (
            player.deathmatch.is_some(),
            player.slot,
            player.common.transformation(),
        )
    };
    if deathmatch {
        set_slot_health(world, slot, value);
    } else {
        world.players_mut().health.set_current(character, value);
        world.health_changed(true);
    }
}

/// Sets the player's slot's highest health in a deathmatch (`func_800A18C8`; the original passes
/// the slot only and leaves the value in the register).
#[doc(alias = "func_800A18C8")]
pub fn init_deathmatch_health<W: PlayersState>(world: &mut W, player: PlayerSlot, max: i32) {
    let slot = world.player(player).slot;
    set_slot_max_health(world, slot, max);
}

impl<W: AnimationEvaluator> Player<W> {
    /// The init step of the regeneration: the timer starts (`func_800A16F4`; the original has no
    /// `return`).
    #[doc(alias = "func_800A16F4")]
    pub fn init_regeneration(&mut self) {
        self.step_timers.set(REGENERATION_TIMER, REGENERATION_TIME);
    }
}

/// The regeneration step: when its timer runs out and the player's transformation has health
/// below its highest, a jingle plays and the health goes up by 1 (`func_800A18E8`). `delta` is
/// the frame's time.
#[doc(alias = "func_800A18E8")]
pub fn regenerate<W: PlayersState + MusicWorld + CheatWorld + HealthDisplayWorld>(
    world: &mut W,
    player: PlayerSlot,
    delta: f32,
) {
    let ran_out = world
        .player_mut(player)
        .step_timers
        .count_down(REGENERATION_TIMER, delta);
    if !ran_out {
        return;
    }
    let character = world.player(player).common.transformation();
    let table = &world.players().health;
    let health = table.current(character);
    if health != 0 && health < table.max(character) {
        world.start_track(REGENERATION_JINGLE);
        change_health(world, player, 1);
    }
}

/// F6. `player::vitals`.
pub trait VitalsWorld {
    /// `func_800A1718`. The player's health: its own in a deathmatch, else its transformation's.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A1760`. The highest health, as `health`.
    fn max_health(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A1870`. Sets the health to a value and tells the display.
    fn set_health(&mut self, player: PlayerSlot, value: i32);
    /// `func_800D517C`. Fills the health table: each transformation's base and the extra honeycombs.
    fn init_health(&mut self);
    /// `func_800CF264`. A frame of the air while the world plays.
    fn update_air(&mut self);
    /// `func_800CF840`. Pauses or resumes the air's timer.
    fn pause_air(&mut self, paused: i32);
    /// new: `func_800956B8` (g3's demand; vitals.md).
    fn reset_fall_height(&mut self, player: PlayerSlot);
    /// new: `func_800CF7F4` (answers Q-4b4-14: the air meter, not a low-health timer).
    fn show_air_meter(&mut self, show: bool);
    /// new: `func_800CF2D4`, `func_800CF494` (the overlays' entries to the air; air.md).
    fn enter_water(&mut self, water: i32);
    fn leave_water(&mut self);
    /// new: `func_800CEF7C`, `func_800CF2B0`, `func_800CEF6C`, `func_800CF700` (gc/level, gc/game, ch/gold/fish).
    fn init_air(&mut self);
    fn save_air(&mut self);
    fn forget_air(&mut self);
    fn learn_air_upgrade(&mut self);
    /// new: `func_800A1618` (session, gc/goto).
    fn set_damage_blocked(&mut self, blocked: i32);
    /// new: `func_800A18C8` (the first person's and the fps game's deathmatch health).
    fn init_deathmatch_health(&mut self, player: PlayerSlot, max: i32);
    /// new: `func_800D4E7C`, `func_800D4EB8`, `func_800D5034`, `func_800D5210`, `func_800D5234`, `func_800D5240` (4b-4's names: progress.md).
    fn health_of(&mut self, transformation: TransformationId) -> u8;
    fn max_health_of(&mut self, transformation: TransformationId) -> u8;
    fn refill_health_on_change(&mut self, from: TransformationId, to: TransformationId);
    fn health_hud_icon(&mut self, transformation: TransformationId) -> u8;
    fn set_shared_health(&mut self, shared: i32);
    fn shared_health(&mut self) -> i32;
}
