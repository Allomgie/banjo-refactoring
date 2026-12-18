//! `actors::player::states::bill_drill` (TU `bs/bbilldrill.c`): Banjo's bill drill (state 0xB6).
//!
//! Equivalence decisions:
//! - The scratch is a view: the phase byte (+0x15C), the still counter (+0x15D), the impact sound's
//!   source (+0x160), the spin sound's source (+0x164), the light (+0x168 as a word, 0 for none),
//!   the spin angle (float 0, +0x16C) and the spin speed (float 1, +0x170).
//! - `set_drill_phase` stores the phase byte first, as the original does.
//! - The ROM tables (`D_80800AB0`, `D_80800AC8`, `D_80800B10`, `D_80800B30`, `D_80800B50`) come
//!   through [`BillDrillTablesWorld`]; the states' hook table (`D_80800B68`) is [`bill_drill_hook`].
//! - The rumble's fifth argument is a `double` literal in the C and the callee takes a `float`
//!   (declared prototype): the conversion is the `f32` literal.
//! - The dust function returns the particle run's result although the C has no `return`
//!   (`func_80800158`): the emitter the run gave.

use super::beak_barge::BeakBargeBounds;
use super::kazooie::hook_of;
use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::states::answers::StateAnswers;
#[cfg(doc)]
use crate::actors::player::states::beak_barge::AttackServices;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScratch, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::SourceId;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::PlaybackType;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// The ROM tables of the bill drill's overlay (initialised data of `bs/bbilldrill.c`).
#[derive(Clone, Debug, PartialEq)]
pub struct BillDrillTables {
    /// `D_80800AB0_bsbbilldrill`: the light's two colours (by the frame's parity).
    pub light_colors: [[u32; 3]; 2],
    /// `D_80800AC8_bsbbilldrill`: the dust's particle script.
    pub dust_script: [i16; 36],
    /// `D_80800B10_bsbbilldrill`: the spin sound's script.
    pub spin_sound: SoundScriptRef,
    /// `D_80800B30_bsbbilldrill`: the dragon Kazooie's spin sound.
    pub spin_sound_dragon: SoundScriptRef,
    /// `D_80800B50_bsbbilldrill`: the impact's sound.
    pub impact_sound: SoundScriptRef,
}

/// The world's bill drill tables.
pub trait BillDrillTablesWorld {
    /// The tables read from the overlay's data.
    fn bill_drill_tables(&self) -> &BillDrillTables;
}

/// What the bill drill asks of other owners' code besides [`AttackServices`]: one method per
/// original callee.
pub trait BillDrillServices {
    /// `func_800BF8E4`. The map's light state (above 0: the light is wanted).
    fn map_light_state(&mut self) -> i32;
    /// `func_800C8A98`. Allocates a light.
    fn allocate_light(&mut self) -> LightId;
    /// `func_800C8E54`. The light's inner and outer radius.
    fn set_light_radii(&mut self, light: LightId, inner: f32, outer: f32);
    /// `func_800C8F64`. The light's flags.
    fn set_light_flags(&mut self, light: LightId, flags: i32);
    /// `func_800C8CB8`. The light's position.
    fn set_light_position(&mut self, light: LightId, position: &Vec3);
    /// `func_800C8E84`. The light's colour.
    fn set_light_color(&mut self, light: LightId, color: &[u32; 3]);
    /// `func_8001210C`. The frame counter masked.
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `_chlightfader_entrypoint_1`. Fades a light out; the new handle (always 0).
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
    /// `func_800DC0C0`. A random number in [0, 1).
    fn next_unit(&mut self) -> f32;
    /// `func_800B5BE4`. The emitter of a move group's slot.
    fn slot_emitter(&mut self, slot: i32) -> EmitterId;
    /// `func_800BABB8`. Runs a particle script at a point; the emitter.
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        point: &Vec3,
        scale: f32,
        script: &[i16],
    ) -> EmitterId;
    /// `func_800BA7C4`. The emitter's start size range.
    fn set_start_size_range(&mut self, emitter: EmitterId, min: f32, max: f32);
    /// `func_800BA7FC`. The emitter's end size range.
    fn set_end_size_range(&mut self, emitter: EmitterId, min: f32, max: f32);
    /// `func_800BA22C`. Spawns particles of the emitter.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `_fxdlsmoke_entrypoint_0`. A puff of smoke at a point; the emitter.
    fn spawn_smoke_puff(&mut self, point: &Vec3) -> EmitterId;
    /// `func_8009D454`. Starts a sound source at the player.
    fn start_source(
        &mut self,
        player: PlayerSlot,
        source: Option<SourceId>,
        script: SoundScriptRef,
    ) -> SourceId;
    /// `func_8009EA2C`. Whether the player is the dragon Kazooie.
    fn is_dragon_kazooie(&mut self) -> bool;
    /// `func_80098520`. The neck's stretch.
    fn set_neck_stretch(&mut self, player: PlayerSlot, factor: f32);
    /// `func_80092BF4`. The height of the point the model turns about.
    fn pivot_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_80093300`. Sets the height of the point the model turns about.
    fn set_pivot_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_8009328C`. The yaw the model is drawn at.
    fn set_drawn_yaw(&mut self, player: PlayerSlot, yaw: f32);
    /// `func_800931AC`. Which way the model faces.
    fn set_model_facing(&mut self, player: PlayerSlot, facing: i32);
    /// `func_8009C1F8`. Sets the displacement of the position still to apply.
    fn set_pending(&mut self, player: PlayerSlot, displacement: &Vec3);
    /// `func_800962D4`. The player's height above the floor.
    fn height_above_floor(&mut self, player: PlayerSlot) -> f32;
}

/// The bound of the bill drill's functions.
pub trait BillDrillBounds: BeakBargeBounds + BillDrillServices + BillDrillTablesWorld {}

impl<W> BillDrillBounds for W where W: BeakBargeBounds + BillDrillServices + BillDrillTablesWorld {}

/// The drill's flag "the fall started" (0x22) and "the impact" (0x26).
const FALLING_FLAG: PlayerFlagId = PlayerFlagId(0x22);
const IMPACT_FLAG: PlayerFlagId = PlayerFlagId(0x26);
/// The timer of the phases (step timer 0).
const PHASE_TIMER: StepTimerId = StepTimerId(0);
/// The phase byte (+0x15C), the still counter (+0x15D), the impact source (+0x160), the spin
/// source (+0x164), the light word (+0x168).
const PHASE_BYTE: usize = 0;
const STILL_BYTE: usize = 1;
const IMPACT_SOURCE_BYTE: usize = 4;
const SPIN_SOURCE_BYTE: usize = 8;
const LIGHT_WORD: usize = 3;
/// The animation of the drill.
const DRILL_ANIMATION: i16 = 0x61;
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x72);
const LANDING_STATE: PlayerStateId = PlayerStateId(0x20);

fn drill_phase(scratch: &StateScratch) -> u8 {
    scratch.byte(PHASE_BYTE)
}

/// The drill's light, if there is one (word 3, 0 for none).
fn drill_light(scratch: &StateScratch) -> Option<LightId> {
    match scratch.words[LIGHT_WORD] {
        0 => None,
        word => Some(LightId(word as i32)),
    }
}

/// Forgets the light (`func_80800000_bsbbilldrill`).
#[doc(alias = "func_80800000_bsbbilldrill")]
#[doc(alias = "_func_80800000_bsbbilldrill")]
pub fn clear_drill_light(scratch: &mut StateScratch) {
    scratch.words[LIGHT_WORD] = 0;
}

/// Makes or moves the flickering light under the player (`func_80800008_bsbbilldrill`).
#[doc(alias = "func_80800008_bsbbilldrill")]
pub fn update_drill_light<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    if world.map_light_state() > 0 {
        if drill_light(&world.player(player).scratch).is_none() {
            let light = world.allocate_light();
            world.player_mut(player).scratch.words[LIGHT_WORD] = light.0 as u32;
            world.set_light_radii(light, 80.0, 350.0);
            world.set_light_flags(light, 0x0B);
        }
        let light = LightId(world.player(player).scratch.words[LIGHT_WORD] as i32);
        let mut point = world.position(player);
        point.y -= 10.0;
        world.set_light_position(light, &point);
        let parity = world.frame_masked(1);
        let color = world.bill_drill_tables().light_colors[parity as usize];
        world.set_light_color(light, &color);
    }
}

/// Fades the light out and keeps the new handle (`func_808000C0_bsbbilldrill`).
#[doc(alias = "func_808000C0_bsbbilldrill")]
pub fn fade_drill_light<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(light) = drill_light(&world.player(player).scratch) {
        let handle = world.fade_out_light(light, 0.6, 2);
        world.player_mut(player).scratch.words[LIGHT_WORD] = handle as u32;
    }
}

/// Shakes the model's pivot: the height flips its sign each frame, 0 starting at 8
/// (`func_80800100_bsbbilldrill`).
#[doc(alias = "func_80800100_bsbbilldrill")]
pub fn shake_drill_pivot<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    let mut height = world.pivot_height(player);
    if height == 0.0 {
        height = 8.0;
    }
    world.set_pivot_height(player, -height);
}

/// Runs the dust's particle script at a point and gives its emitter (`func_80800158_bsbbilldrill`).
#[doc(alias = "func_80800158_bsbbilldrill")]
pub fn drill_dust_emitter<W: BillDrillBounds>(world: &mut W, point: &Vec3) -> EmitterId {
    let emitter = world.slot_emitter(9);
    let script = world.bill_drill_tables().dust_script;
    world.run_particle_script(emitter, point, 1.0, &script)
}

/// Throws a dust particle under the player, sized by one random draw
/// (`func_8080019C_bsbbilldrill`).
#[doc(alias = "func_8080019C_bsbbilldrill")]
pub fn throw_drill_dust<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    let scale = if world.next_unit() <= 0.2 { 0.15 } else { 0.09 };
    let mut point = world.position(player);
    point.y -= 80.0;
    let emitter = drill_dust_emitter(world, &point);
    world.set_start_size_range(emitter, scale, scale);
    world.set_end_size_range(emitter, scale, scale);
    world.spawn_particles(emitter, 2);
}

/// Puffs smoke under the player (`func_80800250_bsbbilldrill`).
#[doc(alias = "func_80800250_bsbbilldrill")]
pub fn puff_drill_smoke<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    let mut point = world.position(player);
    point.y -= 80.0;
    let emitter = world.spawn_smoke_puff(&point);
    world.spawn_particles(emitter, 1);
}

/// The walk's speed, a tenth of it (`func_80800298_bsbbilldrill`).
#[doc(alias = "func_80800298_bsbbilldrill")]
pub fn slow_drill_walk<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    world.apply_walk_speed(player);
    let this = world.player_mut(player);
    let speed = this.physics.target_speed() * 0.1;
    this.physics.set_target_speed(speed);
}

/// Sets the phase (`func_808002DC_bsbbilldrill`): the phase byte first, then 1 starts the spin, 2
/// the full spin, 3 the dive, 4 the impact and 5 the recovery.
#[doc(alias = "func_808002DC_bsbbilldrill")]
pub fn set_drill_phase<W: BillDrillBounds>(world: &mut W, player: PlayerSlot, phase: u8) {
    world.player_mut(player).scratch.set_byte(PHASE_BYTE, phase);
    match phase {
        1 => {
            let this = world.player_mut(player);
            this.scratch.floats[0] = this.yaw.get();
            this.scratch.floats[1] = 0.0;
            world.set_neck_stretch(player, 0.0);
            world.player_mut(player).step_timers.set(PHASE_TIMER, 0.3);
            let tables = world.bill_drill_tables();
            let (normal, dragon) = (tables.spin_sound, tables.spin_sound_dragon);
            let script = if world.is_dragon_kazooie() {
                dragon
            } else {
                normal
            };
            let source = world.start_source(player, None, script);
            let this = world.player_mut(player);
            this.scratch.set_byte(SPIN_SOURCE_BYTE, source.0);
            this.scratch.set_byte(STILL_BYTE, 0);
        }
        2 => {
            world.player_mut(player).scratch.floats[1] = 1500.0;
            world.set_neck_stretch(player, 1.0);
            world.player_mut(player).step_timers.set(PHASE_TIMER, 0.15);
        }
        3 => {
            world.play_voice_with_volume(player, 0x442F, 1.2, 30000);
            let this = world.player_mut(player);
            this.physics.set_terminal_velocity(-5000.0);
            this.physics.set_gravity(-20000.0);
            this.physics.set_vertical_velocity(2300.0);
            this.physics.set_target_speed(0.0);
            world.set_hit_height(player, 1, -100.0);
        }
        4 => {
            let height = world.height_above_floor(player);
            world.set_pending(player, &Vec3::new(0.0, 80.0 - height, 0.0));
            let height = world.height_above_floor(player);
            world.landing_rings(player, -height);
            let this = world.player_mut(player);
            this.flags.set(IMPACT_FLAG);
            this.physics.set_gravity(0.0);
            this.physics.set_velocity(None);
            this.step_timers.set(PHASE_TIMER, 0.8);
            world.rumble(
                player,
                RumbleRequest::Envelope {
                    peak: 1.0,
                    sustain_level: 0.7,
                    attack: 0.01,
                    decay: 0.1,
                    sustain: 0.7,
                    release: 0.4,
                },
            );
            world.impact_shake_quiet(player, 3, 2);
            let script = world.bill_drill_tables().impact_sound;
            let source = world.start_source(player, None, script);
            world
                .player_mut(player)
                .scratch
                .set_byte(IMPACT_SOURCE_BYTE, source.0);
            world.play_voice(player, 0x40D, 1.0);
        }
        5 => {
            world.set_hit_height(player, 1, 0.0);
            let this = world.player_mut(player);
            this.flags.clear(FALLING_FLAG);
            let yaw = this.yaw.get();
            world.set_drawn_yaw(player, yaw);
            let this = world.player_mut(player);
            this.physics.set_vertical_velocity(730.0);
            this.physics.set_gravity(-2400.0);
            this.animation.set_end_and_duration(0.7299, 2.1);
            fade_drill_light(world, player);
        }
        _ => {}
    }
}

/// Turns the model by the spin speed (`func_808005C0_bsbbilldrill`); the angle is not normalised.
#[doc(alias = "func_808005C0_bsbbilldrill")]
pub fn spin_drill<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    let this = world.player_mut(player);
    this.scratch.floats[0] += this.scratch.floats[1] * delta;
    let angle = this.scratch.floats[0];
    world.set_drawn_yaw(player, angle);
}

/// The drill's exit hook (`bsbbilldrill_entrypoint_0`).
#[doc(alias = "bsbbilldrill_entrypoint_0")]
pub fn bill_drill_exit<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    world.set_model_facing(player, 1);
    world.set_pivot_height(player, 0.0);
    world.set_neck_stretch(player, 1.0);
    world.reset_gravity(player);
    world.reset_terminal_velocity(player);
    world.set_expression(player, 0);
    let this = world.player_mut(player);
    this.flags.clear(FALLING_FLAG);
    this.flags.clear(IMPACT_FLAG);
    world.restore_hit_spheres(player);
    fade_drill_light(world, player);
}

/// The drill's enter hook (`bsbbilldrill_entrypoint_1`).
#[doc(alias = "bsbbilldrill_entrypoint_1")]
pub fn bill_drill_enter<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(DRILL_ANIMATION);
    controller.set_duration(1.02);
    controller.set_start(0.3637);
    controller.set_subrange(0.0, 0.4546);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let this = world.player_mut(player);
    this.physics.set_gravity(0.0);
    this.physics.set_target_speed(0.0);
    world.set_expression(player, 1);
    let this = world.player_mut(player);
    this.flags.clear(FALLING_FLAG);
    this.flags.clear(IMPACT_FLAG);
    world.set_model_facing(player, 3);
    world.save_hit_spheres(player);
    let this = world.player_mut(player);
    this.scratch.set_byte(SPIN_SOURCE_BYTE, 0);
    this.scratch.set_byte(IMPACT_SOURCE_BYTE, 0);
    this.scratch.set_byte(PHASE_BYTE, 0);
    set_drill_phase(world, player, 1);
    clear_drill_light(&mut world.player_mut(player).scratch);
}

/// The drill's update hook (`bsbbilldrill_entrypoint_2`).
#[doc(alias = "bsbbilldrill_entrypoint_2")]
pub fn bill_drill_update<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match drill_phase(&world.player(player).scratch) {
        1 => {
            slow_drill_walk(world, player);
            let timer = world.player(player).step_timers.get(PHASE_TIMER);
            world.player_mut(player).scratch.floats[1] =
                remap_clamped(timer, 0.0, 0.3, 1500.0, 50.0);
            spin_drill(world, player);
            world.set_neck_stretch(player, remap_clamped(timer, 0.0, 0.3, 1.0, 0.0));
            if count_down_phase(world, player) {
                set_drill_phase(world, player, 2);
            }
        }
        2 => {
            slow_drill_walk(world, player);
            spin_drill(world, player);
            if count_down_phase(world, player) {
                set_drill_phase(world, player, 3);
            }
        }
        3 => drill_dive(world, player, &mut next),
        4 => {
            world.player_mut(player).flags.clear(IMPACT_FLAG);
            spin_drill(world, player);
            puff_drill_smoke(world, player);
            shake_drill_pivot(world, player);
            throw_drill_dust(world, player);
            update_drill_light(world, player);
            if count_down_phase(world, player) {
                set_drill_phase(world, player, 5);
            }
        }
        5 => {
            world.apply_walk_speed(player);
            if world.in_water(player) {
                next = WATER_STATE;
            }
            if world.is_stable(player) {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 1.9);
                next = LANDING_STATE;
            }
        }
        _ => {}
    }
    world.set_state(player, next);
}

/// Counts the phase timer down by the frame; whether it ran out.
fn count_down_phase<W: BillDrillBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let delta = world.frame_delta();
    world
        .player_mut(player)
        .step_timers
        .count_down(PHASE_TIMER, delta)
}

/// The dive's frame (the update's phase 3).
fn drill_dive<W: BillDrillBounds>(world: &mut W, player: PlayerSlot, next: &mut PlayerStateId) {
    let displacement = world.displacement(player);
    let this = world.player_mut(player);
    let still = if displacement.y.abs() < 1.0 {
        this.scratch.byte(STILL_BYTE).wrapping_add(1)
    } else {
        0
    };
    this.scratch.set_byte(STILL_BYTE, still);
    spin_drill(world, player);
    let this = world.player_mut(player);
    if this.physics.velocity().y < 0.0 {
        this.flags.set(FALLING_FLAG);
    }
    if world.in_water(player) {
        *next = WATER_STATE;
    } else if world.about_to_land(player, 0x50) || still >= 4 {
        if world.fall_damage(player).0 != 0 {
            *next = FALL_DAMAGE_STATE;
        } else {
            set_drill_phase(world, player, 4);
        }
    }
}

/// The drill's state table (`bsbbilldrill_entrypoint_3`).
#[doc(alias = "bsbbilldrill_entrypoint_3")]
#[must_use]
pub fn bill_drill_hook<W: BillDrillBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        bill_drill_exit::<W>,
        bill_drill_enter::<W>,
        bill_drill_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::super::beak_barge::probe::{AttackProbe, SLOT};
    use super::*;

    fn in_phase(phase: u8) -> AttackProbe {
        let mut probe = AttackProbe::new();
        probe.me().scratch.set_byte(PHASE_BYTE, phase);
        probe
    }

    fn asked(state: PlayerStateId) -> Vec<String> {
        vec![format!("set_state{:?}", (state,))]
    }

    fn state_asked(probe: &AttackProbe) -> Vec<String> {
        probe
            .calls("set_state")
            .iter()
            .map(|line| line.to_string())
            .collect()
    }

    #[test]
    fn the_light_is_made_once_when_the_map_wants_one() {
        let mut probe = in_phase(4);
        update_drill_light(&mut probe, SLOT);
        assert!(probe.calls("allocate_light").is_empty());
        probe.set("map_light_state", 1);
        probe.set("allocate_light", 7);
        update_drill_light(&mut probe, SLOT);
        update_drill_light(&mut probe, SLOT);
        assert_eq!(probe.calls("allocate_light").len(), 1);
        assert_eq!(probe.me().scratch.words[LIGHT_WORD], 7);
        assert_eq!(
            probe.calls("set_light_radii"),
            [format!(
                "set_light_radii{:?}",
                (LightId(7), 80.0_f32, 350.0_f32)
            )]
        );
        assert_eq!(
            probe.calls("set_light_flags"),
            [format!("set_light_flags{:?}", (LightId(7), 0x0B))]
        );
        assert_eq!(probe.calls("set_light_position").len(), 2);
    }

    #[test]
    fn the_light_sits_ten_below_the_player_and_takes_the_colour_of_the_frames_parity() {
        for (parity, colour) in [(0, [1, 2, 3]), (1, [4, 5, 6])] {
            let mut probe = in_phase(4);
            probe.set("map_light_state", 1);
            probe.set("allocate_light", 3);
            probe.set("frame_masked", parity);
            probe.set_vector("position", Vec3::new(1.0, 100.0, 2.0));
            update_drill_light(&mut probe, SLOT);
            assert_eq!(
                probe.calls("set_light_position"),
                [format!(
                    "set_light_position{:?}",
                    (LightId(3), Vec3::new(1.0, 90.0, 2.0))
                )]
            );
            assert_eq!(
                probe.calls("set_light_color"),
                [format!("set_light_color{:?}", (LightId(3), colour))]
            );
        }
    }

    #[test]
    fn the_light_fades_only_when_there_is_one_and_the_new_handle_is_kept() {
        let mut probe = in_phase(5);
        fade_drill_light(&mut probe, SLOT);
        assert!(probe.calls("fade_out_light").is_empty());
        probe.me().scratch.words[LIGHT_WORD] = 5;
        probe.set("fade_out_light", 9);
        fade_drill_light(&mut probe, SLOT);
        assert_eq!(
            probe.calls("fade_out_light"),
            [format!("fade_out_light{:?}", (LightId(5), 0.6_f32, 2))]
        );
        assert_eq!(probe.me().scratch.words[LIGHT_WORD], 9);
        clear_drill_light(&mut probe.me().scratch);
        assert_eq!(probe.me().scratch.words[LIGHT_WORD], 0);
    }

    #[test]
    fn the_pivot_flips_its_sign_and_starts_at_eight() {
        let mut probe = in_phase(4);
        shake_drill_pivot(&mut probe, SLOT);
        probe.set_float("pivot_height", 8.0);
        shake_drill_pivot(&mut probe, SLOT);
        probe.set_float("pivot_height", -3.0);
        shake_drill_pivot(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_pivot_height"),
            [
                format!("set_pivot_height{:?}", (-8.0_f32,)),
                format!("set_pivot_height{:?}", (-8.0_f32,)),
                format!("set_pivot_height{:?}", (3.0_f32,)),
            ]
        );
    }

    #[test]
    fn the_dust_is_smaller_unless_the_draw_is_at_most_a_fifth() {
        for (draw, size) in [(0.2_f32, 0.15_f32), (0.19, 0.15), (0.21, 0.09), (1.0, 0.09)] {
            let mut probe = in_phase(4);
            probe.set_float("next_unit", draw);
            probe.set_vector("position", Vec3::new(0.0, 100.0, 0.0));
            throw_drill_dust(&mut probe, SLOT);
            assert_eq!(
                probe.calls("set_start_size_range"),
                [format!(
                    "set_start_size_range{:?}",
                    (EmitterId(0), size, size)
                )]
            );
            assert_eq!(
                probe.calls("set_end_size_range"),
                [format!(
                    "set_end_size_range{:?}",
                    (EmitterId(0), size, size)
                )]
            );
            assert_eq!(
                probe.calls("spawn_particles"),
                [format!("spawn_particles{:?}", (EmitterId(0), 2))]
            );
            assert!(probe.calls("run_particle_script")[0].contains("20.0"));
        }
    }

    #[test]
    fn the_smoke_puff_is_eighty_below_and_one_particle() {
        let mut probe = in_phase(4);
        probe.set_vector("position", Vec3::new(0.0, 100.0, 0.0));
        puff_drill_smoke(&mut probe, SLOT);
        assert_eq!(
            probe.calls("spawn_smoke_puff"),
            [format!(
                "spawn_smoke_puff{:?}",
                (Vec3::new(0.0, 20.0, 0.0),)
            )]
        );
        assert_eq!(
            probe.calls("spawn_particles"),
            [format!("spawn_particles{:?}", (EmitterId(0), 1))]
        );
    }

    #[test]
    fn the_walk_is_a_tenth_and_the_spin_turns_by_the_speed_and_the_frame() {
        let mut probe = in_phase(1);
        probe.me().physics.set_target_speed(200.0);
        slow_drill_walk(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 200.0 * 0.1);
        probe.me().scratch.floats[0] = 10.0;
        probe.me().scratch.floats[1] = 1000.0;
        probe.set_float("frame_delta", 0.5);
        spin_drill(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 510.0);
        assert_eq!(
            probe.calls("set_drawn_yaw"),
            [format!("set_drawn_yaw{:?}", (510.0_f32,))]
        );
    }

    #[test]
    fn the_spin_sound_is_the_dragons_for_the_dragon_only() {
        for (dragon, script) in [(0, SoundScriptRef(1)), (1, SoundScriptRef(2))] {
            let mut probe = in_phase(0);
            probe.set("is_dragon_kazooie", dragon);
            probe.set("start_source", 4);
            set_drill_phase(&mut probe, SLOT, 1);
            assert_eq!(
                probe.calls("start_source"),
                [format!("start_source{:?}", (None::<SourceId>, script))]
            );
            assert_eq!(probe.me().scratch.byte(SPIN_SOURCE_BYTE), 4);
            assert_eq!(drill_phase(&probe.me().scratch), 1);
        }
    }

    #[test]
    fn the_impact_phase_starts_the_impact_sound() {
        let mut probe = in_phase(0);
        probe.set("start_source", 6);
        probe.set_float("height_above_floor", 30.0);
        set_drill_phase(&mut probe, SLOT, 4);
        assert_eq!(
            probe.calls("start_source"),
            [format!(
                "start_source{:?}",
                (None::<SourceId>, SoundScriptRef(3))
            )]
        );
        assert_eq!(probe.me().scratch.byte(IMPACT_SOURCE_BYTE), 6);
        assert_eq!(
            probe.calls("set_pending"),
            [format!("set_pending{:?}", (Vec3::new(0.0, 50.0, 0.0),))]
        );
        assert_eq!(
            probe.calls("landing_rings"),
            [format!("landing_rings{:?}", (-30.0_f32,))]
        );
        assert!(!probe.me().flags.is_clear(IMPACT_FLAG));
    }

    #[test]
    fn the_dive_ends_on_the_water_first_then_the_floor_or_four_still_frames() {
        let mut probe = in_phase(3);
        probe.set("in_water", 1);
        probe.set("about_to_land", 0);
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(WATER_STATE));
        assert_eq!(drill_phase(&probe.me().scratch), 3);
        let mut probe = in_phase(3);
        probe.set("about_to_land", 5);
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("about_to_land"),
            [format!("about_to_land{:?}", (0x50,))]
        );
        assert_eq!(drill_phase(&probe.me().scratch), 4);
        let mut probe = in_phase(3);
        probe.set("about_to_land", 5);
        probe.set("fall_damage", 1);
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(FALL_DAMAGE_STATE));
        assert_eq!(drill_phase(&probe.me().scratch), 3);
        let mut probe = in_phase(3);
        probe.set("about_to_land", 1_000);
        for _ in 0..3 {
            bill_drill_update(&mut probe, SLOT);
            assert_eq!(drill_phase(&probe.me().scratch), 3);
        }
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(drill_phase(&probe.me().scratch), 4);
    }

    #[test]
    fn the_recovery_lands_on_a_floor_and_the_water_is_overridden_by_it() {
        let mut probe = in_phase(5);
        probe.set("is_stable", 1);
        probe.set("in_water", 1);
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(LANDING_STATE));
        let mut probe = in_phase(5);
        probe.set("in_water", 1);
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(WATER_STATE));
    }

    #[test]
    fn the_spin_up_slows_with_the_timer_and_moves_on_when_it_runs_out() {
        let mut probe = in_phase(1);
        probe.me().step_timers.set(PHASE_TIMER, 0.15);
        probe.set_float("frame_delta", 0.1);
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(drill_phase(&probe.me().scratch), 1);
        assert!((probe.me().scratch.floats[1] - 775.0).abs() < 0.01);
        assert!(probe.calls("set_neck_stretch")[0].contains("0.5"));
        probe.set_float("frame_delta", 1.0);
        bill_drill_update(&mut probe, SLOT);
        assert_eq!(drill_phase(&probe.me().scratch), 2);
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(bill_drill_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, bill_drill_exit::<P>));
        assert!(is(StateScript::Enter, bill_drill_enter::<P>));
        assert!(is(StateScript::Update, bill_drill_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
