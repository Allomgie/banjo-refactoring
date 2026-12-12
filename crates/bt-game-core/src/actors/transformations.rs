//! Humba Wumba's transformations.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::transformations` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod bee;
pub mod clockwork_kazooie;
pub mod detonator;
pub mod golden_goliath;
pub mod mumbo;
pub mod snowball;
pub mod stony;
pub mod submarine;
pub mod trex;
pub mod van;
pub mod vehicle_swim;
pub mod washing_machine;

/// F2. The transformations (4d), as far as the player's core, the first person and the states call them
/// by name. 4d-0 declares the methods of INTERFACE 5.2.1; the owners' plans add the rest (R-up). The concrete
/// world forwards each method to its function from the step that ports it on (wave 4d's rules for the steps).
pub trait TransformationsWorld {
    /// `_basnowball_entrypoint_4`. The snowball's size factor. (State, read through the block; kept as a method for 4c's callers.)
    fn snowball_scale(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
    /// `_basnowball_entrypoint_5`. The player's health mapped from 1..5 to 0..1 (the callee is called without arguments) \[D\].
    fn snowball_size_for_health(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
    /// `_basnowball_entrypoint_10`. Throws four lumps of snow off the snowball, scaled by its size.
    fn spawn_snowball_debris(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsvan_entrypoint_2`. The van's dust on a footstep event of the form (4c-5 calls it on every step; P1-11).
    fn spawn_van_step_dust(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bswasher_entrypoint_0`. The washing machine's dust on a footstep event of the form (P1-11).
    fn spawn_washer_step_dust(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsmum_entrypoint_2`. Mumbo's session set-up, unless the previous state is of his class (6).
    fn enter_mumbo_session(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsmum_entrypoint_1`. The session's end, unless the next state is of the class.
    fn leave_mumbo_session(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsmum_entrypoint_0`. Mumbo's answer to an interrupt: forwards to T2's `mumbo_interrupt`; S3's swimming Mumbo names it as its interrupt entry through a thin hook (P3-02).
    fn answer_mumbo_interrupt(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bababykaz_entrypoint_8`. Sets the egg's fuse to 20 seconds and starts its music or counter.
    fn start_clockwork_fuse(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bababykaz_entrypoint_9`. Restores the music mode at the fuse's end, outside the maps with option 0x800 (T2's name; P1-10).
    fn stop_clockwork_fuse_music(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsbabykaz_entrypoint_0`. Spawns nothing: calls 4c-6's explosion at the player (T2's name; P1-10).
    fn explode_clockwork_kazooie(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsbabykaz_entrypoint_4`. The clockwork Kazooie's session set-up, unless the previous state is of its class.
    fn enter_clockwork_session(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsbabykaz_entrypoint_3`. The session's end, unless the next state is of its class.
    fn leave_clockwork_session(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsbabykaz_entrypoint_5`. A frame of the session: asks for the detonation when its owner is gone or it stands on the hazard floor.
    fn update_clockwork_session(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsbabykaz_entrypoint_14`. Whether a clockwork Kazooie fits at a position (two segments and a sphere against the collision). 4c-1's facade F19 `clockwork_fits_at(&position)` forwards here; the position the K&R call leaves in the register is this parameter (P4-09, P2-01).
    fn clockwork_fits_at(&mut self, position: &bt_core::math::vec3::Vec3) -> bool;
    /// `_bsstatue_entrypoint_1`. Starts the golden goliath's game timer (75 seconds).
    fn start_goliath_timer(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bstrexlarge_entrypoint_7`. Whether the large T-Rex's roar reaches a point (near, or in the cone ahead).
    fn large_trex_roar_reaches(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        target: &bt_core::math::vec3::Vec3,
    ) -> bool;
    /// `_bstrexsmall_entrypoint_7`. The same for the small T-Rex, with its own distances.
    fn small_trex_roar_reaches(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        target: &bt_core::math::vec3::Vec3,
    ) -> bool;
}
