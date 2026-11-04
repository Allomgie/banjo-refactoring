//! Banjo and Kazooie and every other playable character, as one component
//! system (ARCHITECTURE §4.1).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod abilities;
pub mod api;
pub mod appearance;
pub mod collision;
pub mod effects;
pub mod input;
pub mod lifecycle;
pub mod movement;
pub mod party;
pub mod state_machine;
pub mod states;
pub mod vitals;
