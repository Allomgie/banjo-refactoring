//! Mumbo's wand sparkles (`MumboForm`, TU `ba/mum.c`, overlay `bamum`).
//!
//! While Mumbo's form is on, the wand throws sparkles from the second wand bone along the
//! line between the two bones, as many as the form's intensity asks for. The player's lifecycle
//! calls the three steps ([`init_mumbo_form`], [`update_mumbo_form`], [`free_mumbo_form`]); the
//! states call [`show_wand`] and [`MumboForm::set_intensity`].
//!
//! Provenance (R-6.2):
//! * `bamum_entrypoint_0` (the block's size) is dropped (G2, D-20): [`MumboForm`] carries the
//!   alias.
//! * The block at +0xD0 of the player, a pointer in the original, is the field
//!   [`Player::mumbo`](crate::actors::player::Player); the two words are `unknown_00` (no reader
//!   or writer found, Q-4dT2-12) and the intensity.
//! * `D_80800280_bamum` (0x30 bytes, ROM) is the particle script the sparkles run; it is the
//!   world's ([`MumboFormServices::wand_sparkle_script`]).
//! * The callees `func_800B5BE4` (the move group's shared emitter 0xD), `func_80092C6C` and
//!   `func_80092C48` (the model's points 6 and 7), `func_800BA994`, `func_800BABB8` and
//!   `func_800BA22C` (the emitter's cone, script and particles) are calls through the world's
//!   traits; the vector helpers and the position's getters run as they are.
//!
//! Equivalence decisions:
//! * `func_80800008_bamum` and `bamum_entrypoint_2` and `_3` are K&R functions that call their
//!   callee without an argument: the player is still in the argument register of the caller, so
//!   the port passes it (the plan's G5).
//! * The random offset the plan names for the sparkles' place is not random: the callee
//!   `func_800EFD24` clears the vector (`vec3::clear`), so the sparkles start at the second
//!   wand bone itself and the function draws no random number.

use crate::actors::framework::world::{EmitterSetting, ParticleScriptRef, ParticleWorld};
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::{OptionalComponent, PlayerSlot, PlayersState};
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{self, Vec3};
use bt_render::particles::emitter::VelocityCone;

pub mod spells;
pub mod states;
pub mod wand_glow;

/// T4. +0xD0 (8 bytes, `ba/mum.c`): Mumbo's wand sparkles. Owner: group T2; no other user.
#[doc(alias = "bamum_entrypoint_0")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MumboForm {
    pub unknown_00: u32, // +0x00: no access found in `ba/mum.c`
    /// +0x04: 0.0 is off (the test of the update).
    pub intensity: f32,
}

impl MumboForm {
    /// Clears the intensity: the wand throws nothing (`func_80800008_bamum`, K&R: the player
    /// comes from the caller).
    #[doc(alias = "func_80800008_bamum")]
    pub fn clear(&mut self) {
        self.intensity = 0.0;
    }

    /// Sets the intensity (`bamum_entrypoint_5`).
    #[doc(alias = "bamum_entrypoint_5")]
    pub fn set_intensity(&mut self, intensity: f32) {
        self.intensity = intensity;
    }
}

/// N1. The wand's component of the player's model (the switch byte of component 5).
pub const WAND_COMPONENT: OptionalComponent = OptionalComponent::Mumbo;

/// The slot of the move group's shared emitter the sparkles use.
const WAND_EMITTER_SLOT: u32 = 0xD;
/// The model's points the wand's bones are (`func_80092C6C` and `func_80092C48`).
const WAND_BONE_FIRST: i32 = 6;
const WAND_BONE_TIP: i32 = 7;
/// How far the sparkles' direction may differ from the wand's line, in degrees (pitch, yaw).
const PITCH_SPREAD: f32 = 20.0;
const YAW_SPREAD: f32 = 40.0;
/// The sparkles' speed (both ends of the cone).
const SPARKLE_SPEED: i16 = 400;

/// What the wand's sparkles ask of the world beyond the worlds of the player's model and the
/// particles: the one table of the overlay.
pub trait MumboFormServices {
    /// `D_80800280_bamum` (0x30 bytes, ROM content): the particle script of the sparkles.
    fn wand_sparkle_script(&mut self) -> ParticleScriptRef;
}

/// The worlds the wand's sparkles need.
pub trait MumboFormBounds:
    PlayersState + AppearanceWorld + ParticleWorld + MumboFormServices
{
}

impl<W> MumboFormBounds for W where
    W: PlayersState + AppearanceWorld + ParticleWorld + MumboFormServices
{
}

/// A float cast to `s32` and handed to an `s16` parameter: truncated, then the low halfword.
fn halfword(value: f32) -> i16 {
    truncate_to_i32(value) as i16
}

/// F4. Throws the sparkles of the wand (`func_80800018_bamum`): the shared emitter 0xD is asked
/// for first; with an intensity other than 0 the player's last step is added to both wand
/// bones, the cone points along the line between them (the pitch's sign turned), the script
/// runs at the second bone and `intensity × 3 + 0.5` particles are made.
#[doc(alias = "func_80800018_bamum")]
pub fn emit_wand_sparkles<W: MumboFormBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.slot_emitter(WAND_EMITTER_SLOT);
    let intensity = world.player(player).mumbo.intensity;
    if intensity == 0.0 {
        return;
    }
    let position = world.player(player).position.get();
    let previous = world.player(player).position.previous();
    let mut step = Vec3::ZERO;
    vec3::subtract(&mut step, &position, &previous);
    let mut first = world.model_point(player, WAND_BONE_FIRST);
    let mut tip = world.model_point(player, WAND_BONE_TIP);
    vec3::add_assign(&mut first, &step);
    vec3::add_assign(&mut tip, &step);
    let mut line = Vec3::ZERO;
    vec3::subtract(&mut line, &tip, &first);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&line, &mut angles);
    angles.x = -angles.x;
    let mut offset = Vec3::ZERO;
    vec3::clear(&mut offset);
    let mut origin = Vec3::ZERO;
    vec3::add(&mut origin, &tip, &offset);
    let cone = VelocityCone {
        pitch: [
            halfword(angles.x - PITCH_SPREAD),
            halfword(angles.x + PITCH_SPREAD),
        ],
        yaw: [
            halfword(angles.y - YAW_SPREAD),
            halfword(angles.y + YAW_SPREAD),
        ],
        speed: [SPARKLE_SPEED; 2],
    };
    world.configure_emitter(emitter, EmitterSetting::VelocityCone(cone));
    let script = world.wand_sparkle_script();
    world.run_particle_script(emitter, Some(&origin), None, 1.0, script);
    let count = truncate_to_i32(intensity * 3.0 + 0.5);
    world.spawn_particles(emitter, count);
}

/// F2. The lifecycle's init step (`bamum_entrypoint_2`): clears the intensity and switches the
/// wand's component off.
#[doc(alias = "bamum_entrypoint_2")]
pub fn init_mumbo_form<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let form = world.player_mut(player);
    form.mumbo.clear();
    form.switches.set(WAND_COMPONENT, 0);
}

/// F2. The lifecycle's update step (`bamum_entrypoint_3`, K&R: the player comes from the
/// caller): throws the sparkles.
#[doc(alias = "bamum_entrypoint_3")]
pub fn update_mumbo_form<W: MumboFormBounds>(world: &mut W, player: PlayerSlot) {
    emit_wand_sparkles(world, player);
}

/// F2. The lifecycle's free step (`bamum_entrypoint_1`): empty, kept so that the free list's call
/// stays (G3, Q-4dT2-6).
#[doc(alias = "bamum_entrypoint_1")]
pub fn free_mumbo_form<W>(_world: &mut W, _player: PlayerSlot) {}

/// F5. Shows or hides the wand (`bamum_entrypoint_4`): on switches the component on and clears
/// the intensity, off only switches it off.
#[doc(alias = "bamum_entrypoint_4")]
pub fn show_wand<W: PlayersState>(world: &mut W, player: PlayerSlot, on: bool) {
    let form = world.player_mut(player);
    if on {
        form.switches.set(WAND_COMPONENT, 1);
        form.mumbo.clear();
    } else {
        form.switches.set(WAND_COMPONENT, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::Player;
    use crate::actors::player::test_world::TestWorld;

    fn world() -> TestWorld {
        let mut world = TestWorld::default();
        world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        world
    }

    #[test]
    fn the_form_clears_and_sets_its_intensity() {
        let mut form = MumboForm {
            unknown_00: 7,
            intensity: 2.5,
        };
        form.clear();
        assert_eq!(form.intensity, 0.0);
        assert_eq!(form.unknown_00, 7);
        form.set_intensity(-1.5);
        assert_eq!(form.intensity, -1.5);
    }

    #[test]
    fn init_clears_the_intensity_and_switches_the_wand_off() {
        let mut world = world();
        let player = world.player_mut(PlayerSlot(0));
        player.mumbo.intensity = 3.0;
        player.switches.set(WAND_COMPONENT, 1);
        init_mumbo_form(&mut world, PlayerSlot(0));
        let player = world.player(PlayerSlot(0));
        assert_eq!(player.mumbo.intensity, 0.0);
        assert_eq!(player.switches.get(WAND_COMPONENT), 0);
    }

    #[test]
    fn showing_the_wand_switches_it_on_and_clears_the_intensity_hiding_only_switches_it_off() {
        let mut world = world();
        world.player_mut(PlayerSlot(0)).mumbo.intensity = 3.0;
        show_wand(&mut world, PlayerSlot(0), true);
        let player = world.player(PlayerSlot(0));
        assert_eq!(player.switches.get(WAND_COMPONENT), 1);
        assert_eq!(player.mumbo.intensity, 0.0);
        world.player_mut(PlayerSlot(0)).mumbo.intensity = 3.0;
        show_wand(&mut world, PlayerSlot(0), false);
        let player = world.player(PlayerSlot(0));
        assert_eq!(player.switches.get(WAND_COMPONENT), 0);
        assert_eq!(player.mumbo.intensity, 3.0);
    }

    #[test]
    fn the_free_step_does_nothing() {
        let mut world = world();
        world.player_mut(PlayerSlot(0)).mumbo.intensity = 1.0;
        free_mumbo_form(&mut world, PlayerSlot(0));
        assert_eq!(world.player(PlayerSlot(0)).mumbo.intensity, 1.0);
    }

    #[test]
    fn the_cone_halfwords_are_the_low_half_of_the_truncated_angle() {
        assert_eq!(halfword(45.9), 45);
        assert_eq!(halfword(-45.9), -45);
        assert_eq!(halfword(70000.0), 4464);
    }
}
