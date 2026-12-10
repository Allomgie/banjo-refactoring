//! `actors::player::states::drone` (TU `bs/drone.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/s1/drone.md` fills it.
//!
//! Wave 4d's unit s1/drone_transform adds here what both of its modes share (the plan's F1 and
//! the particle services of its two modes); the rest of the root is the unit s1/drone's.
//!
//! Equivalence decisions of the sparkle items:
//! - The two modes' particle scripts are ROM content (`D_808011F0_bsdronexform` and the eight
//!   scripts after it, `D_80800560_bsdronevanish`, `D_8080056C_bsdronevanish`,
//!   `D_80800578_bsdronevanish`): they come through [`DroneSparkleTablesWorld`] as halfword
//!   lists; no value is written in the code.
//! - The two near copies `func_80800000_bsdronexform` and `func_8080019C_bsdronevanish` differ
//!   in the script only: [`start_emitter`] takes it as an argument (4d §6.1's form).

use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

pub mod bitten;
pub mod bubbled;
pub mod fall_die;
pub mod fired;
pub mod goto;
pub mod jump;
pub mod look;
pub mod slide;
pub mod suck_under;
pub mod transform;
pub mod vanish;
pub mod wait_clockwork_kazooie;

/// T11 (part). The particle scripts of the transform and vanish modes, read from the ROM (D-11):
/// the halfwords of each table of the two overlays' data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DroneSparkleScripts {
    /// `D_808011F0_bsdronexform` and the words after it: the script of the two spiral emitters.
    pub transform_emitter: Vec<i16>,
    /// `D_8080121C_bsdronexform`, `D_80801248_bsdronexform`, `D_80801274_bsdronexform`,
    /// `D_808012B8_bsdronexform`, `D_808012D0_bsdronexform`, `D_808012F0_bsdronexform`,
    /// `D_80801334_bsdronexform`, `D_8080134C_bsdronexform`: the scripts of the burst, in order.
    pub transform_burst: [Vec<i16>; 8],
    /// `D_80800578_bsdronevanish`: the script of the vanish's two emitters.
    pub vanish_emitter: Vec<i16>,
    /// `D_80800560_bsdronevanish`: the sparkles at the player's feet.
    pub vanish_low: Vec<i16>,
    /// `D_8080056C_bsdronevanish`: the sparkles above.
    pub vanish_high: Vec<i16>,
}

/// Where the world keeps the drone's particle scripts (the plan's `StateTablesWorld` of group S1
/// is not on main; this narrow trait stands for its `sparkles` field).
pub trait DroneSparkleTablesWorld {
    /// The scripts read from the two overlays' data.
    fn drone_sparkle_scripts(&self) -> &DroneSparkleScripts;
}

/// What the drone's two particle modes ask of other owners' code, one method per original
/// callee (the verification adapter answers each by a stub at the callee's address).
pub trait DroneSparkleServices {
    /// `func_800D8FF8`. The frame's time in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `func_800B53A4`. Adds an emitter of a capacity.
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800B5450`. Removes an emitter.
    fn remove_emitter(&mut self, emitter: EmitterId);
    /// `func_800BABB8`. Runs a particle script on an emitter (none: the script makes one) at a
    /// position (none: wherever the emitter is); the emitter the script ends on. The original's
    /// second pointer (the point of the radial velocity) is always none here.
    fn run_particle_script(
        &mut self,
        target: Option<EmitterId>,
        position: Option<&Vec3>,
        scale: f32,
        script: &[i16],
    ) -> Option<EmitterId>;
    /// `func_800BA3FC`. Sets the emitter's asset (the original's second argument is declared as a
    /// pointer in the vanish's copy of the setter; it carries the asset number, \[D\]).
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: i32);
}

/// Starts an emitter: the script runs on it and its asset is set (`func_80800000_bsdronexform`,
/// `func_8080019C_bsdronevanish`; they differ in the script only). The original's first argument
/// (the player) is not used.
#[doc(alias = "func_80800000_bsdronexform")]
#[doc(alias = "func_8080019C_bsdronevanish")]
pub fn start_emitter<W: DroneSparkleServices>(
    world: &mut W,
    emitter: EmitterId,
    script: &[i16],
    asset: i32,
) {
    world.run_particle_script(Some(emitter), None, 1.0, script);
    world.set_emitter_asset(emitter, asset);
}

/// What the family's thin hooks ask of 4c's interrupt answers (one method per original callee; the
/// verification of the hooks is the unit drone's: they stand here because 4d's T8 places them in
/// `states::drone`).
pub trait DroneInterruptServices {
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The answer of the states that take none now.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
}

/// T8. The family's interrupt hook for 4c's default answer (the table's `func_80099B94`; the
/// original's `bsdronelook_entrypoint_4` and `bsdronebubbled_entrypoint_6` are the same hook).
/// The aliases stay with 4c's function.
pub fn drone_answer_interrupt<W: DroneInterruptServices>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

/// T8. The family's interrupt hook for 4c's deferring answer (the table's `func_80099AA8`; the
/// original's `bsdronefired_entrypoint_2`, `bsdronejump_entrypoint_3` and
/// `bsdronebitten_entrypoint_2` and `_8` are the same hook). The aliases stay with 4c's function.
pub fn drone_answer_interrupt_later<W: DroneInterruptServices>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_later(player);
}

#[cfg(test)]
mod tests {
    use super::transform::probe::{DroneProbe, SLOT};
    use super::*;
    use crate::actors::player::StateHook;

    #[test]
    fn each_thin_hook_asks_its_own_answer_once() {
        let mut probe = DroneProbe::new();
        drone_answer_interrupt(&mut probe, SLOT);
        assert_eq!(probe.log, ["answer_interrupt"]);
        probe.log.clear();
        drone_answer_interrupt_later(&mut probe, SLOT);
        assert_eq!(probe.log, ["answer_interrupt_later"]);
    }

    #[test]
    fn the_two_thin_hooks_are_two_functions() {
        let now: StateHook<DroneProbe> = drone_answer_interrupt::<DroneProbe>;
        let later: StateHook<DroneProbe> = drone_answer_interrupt_later::<DroneProbe>;
        assert!(std::ptr::fn_addr_eq(
            now,
            drone_answer_interrupt::<DroneProbe> as StateHook<DroneProbe>
        ));
        assert!(std::ptr::fn_addr_eq(
            later,
            drone_answer_interrupt_later::<DroneProbe> as StateHook<DroneProbe>
        ));
        assert!(!std::ptr::fn_addr_eq(now, later));
    }
}
