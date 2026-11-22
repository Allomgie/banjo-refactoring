//! Health, air, fall damage and invulnerability.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::vitals` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// Up-calls into `actors::player::vitals` (4c's `VitalsWorld`). A new trait of
/// `g1/manager.md` (F11, D-4b-5); 4c adds the rest of its methods.
pub trait VitalsWorld {
    /// A frame of the players' air (`func_800CF264`; `g1/manager.md` F11).
    fn update_air(&mut self);
}
