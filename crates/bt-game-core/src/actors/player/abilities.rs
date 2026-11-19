//! Attacks, carrying and egg ammunition.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::abilities` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// The scratch block of the taxi pack's flight (`D_80136BC0`, 0x28 bytes;
/// one flight at a time). T3 of 4c-6's plan (`taxi_pack.md`).
///
/// **Provisional declaration of wave 4a's step K0-D.** The owner is 4c-6
/// (`abilities::taxi_pack`); 4a's `BodyState` holds the block
/// (Q-4c6-22, P4-01) and needs the type to compile. 4c-6 completes it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaxiFlight {
    /// Where the flight started (+0x00).
    pub start: bt_core::math::vec3::Vec3,
    /// Where it goes (+0x0C).
    pub target: bt_core::math::vec3::Vec3,
    /// The passenger's scale before the flight (+0x18).
    pub saved_scale: f32,
    /// The flight's timer (+0x1C).
    pub timer: f32,
    /// The next volume of 4a's fade-in burst (+0x20).
    pub burst_cursor: u16,
}
