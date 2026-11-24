//! Health, air, fall damage and invulnerability.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::vitals` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod air;
pub mod extra_health;
pub mod fall_damage;
pub mod health;
pub mod invulnerability;

use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;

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
