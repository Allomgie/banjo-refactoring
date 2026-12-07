//! `actors::transformations::snowball::states` (TU `bs/snowball.c`, overlay `bssnowball`): the
//! states of the snowball (Hailfire Peaks' transformation, class 22): idle, roll, jump, fall,
//! spin-out, death, drone, bounce and rest, one module per state. This module holds what they
//! share: the names, the services, the scratch views, the table's rows, the session (the
//! family's enter, leave and update), the roll animation, the stick's speed, the ground's
//! decision and the interrupt.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook`, and each
//! hook ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - A float the C passes as its bit pattern through an `int` is the float it stands for (G3).
//! - A call without arguments (`bssnowball_entrypoint_0()`, `_bsdrone_entrypoint_2()`, …) passes
//!   the player still in `$a0` (G4); a hook declared `int`, `s32` or `f32` without `return`
//!   returns nothing (G5).
//! - The `next_state` argument the fall and the jump pass to `func_8009D3A8` is the local still
//!   at 0 there: [`DetonatorStates::align_to_floor`] (no flag).
//! - The thin interrupt hooks the table names (`func_80099AA8`, `_basudie_entrypoint_11`,
//!   `_bsdrone_entrypoint_3`) are the detonator's.
//! - The crunch's toggle (+0x164) and the spinning flag (+0x165) are `bool`s over bytes of the
//!   scratch (G2, O1); the roll phase the crunch compares with (+0x174) is the scratch's third
//!   float.
//! - The services the states call on other owners' code are the narrow trait
//!   [`SnowballServices`], besides the detonator's family traits (the family has one module for
//!   both translation units; the file is `states.rs` with the states in `states/`, as the
//!   washer's and the van's).
//!
//! [`DetonatorStates::align_to_floor`]: crate::actors::transformations::detonator::states::DetonatorStates::align_to_floor

use super::component::{
    enter_snowball_form, leave_snowball_form, roll_angle, update_snowball_form,
};
use crate::actors::framework::world::{BoneOverridesRef, ParticleScriptRef};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    PlayerFlagId, PlayerSlot, PlayerStateId, StateClass, StateHook, StateScript, TransformationId,
    YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{DetonatorBounds, DetonatorStates};
use bt_core::math::scalar::{fmod, lerp, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::particles::manager::EmitterId;

pub mod bounce;
pub mod die;
pub mod drone;
pub mod fall;
pub mod idle;
pub mod jump;
pub mod rest;
pub mod roll;
pub mod spin_out;

// ===================================================================== names

impl PlayerStateId {
    /// The snowball's idle.
    pub const SNOWBALL_IDLE: Self = Self(0x17D);
    /// The snowball's roll (its walk).
    pub const SNOWBALL_ROLL: Self = Self(0x17E);
    /// The snowball's jump.
    pub const SNOWBALL_JUMP: Self = Self(0x17F);
    /// The snowball's fall.
    pub const SNOWBALL_FALL: Self = Self(0x180);
    /// The snowball's spin-out.
    pub const SNOWBALL_SPIN_OUT: Self = Self(0x181);
    /// The snowball's death.
    pub const SNOWBALL_DIE: Self = Self(0x182);
    /// The snowball's drone.
    pub const SNOWBALL_DRONE: Self = Self(0x183);
    /// The snowball's bounce (the hurt one).
    pub const SNOWBALL_BOUNCE: Self = Self(0x184);
    /// The snowball's rest.
    pub const SNOWBALL_REST: Self = Self(0x185);
}

impl PlayerFlagId {
    /// Set while the snowball boosts (P1-05: the flag's writer names it, 4c-2 declares it; not on
    /// main yet).
    pub const SNOWBALL_BOOST: Self = Self(0x3C);
}

/// The sounds of the size's transition, of the roll's crunch and of the death.
pub const GROW_SOUND: i32 = 0x65A;
pub const SHRINK_SOUND: i32 = 0x65B;
pub const CRUNCH_SOUND: i32 = 0x5F2;
pub const DEATH_SOUND: i32 = 0x694;
/// The track (a loop) of the boost, and the jingle of a level grown.
pub const BOOST_TRACK: i32 = 0x1C;
pub const GROW_JINGLE: i32 = 8;
/// The bone the roll angle turns.
pub const ROLL_BONE: u8 = 0x43;

/// The particle scripts, by symbol (G10): places in the tables the world loads, in the order of
/// the symbols of each overlay.
pub mod scripts {
    use super::ParticleScriptRef;
    /// `D_80801098_basnowball`: the debris.
    pub const DEBRIS: ParticleScriptRef = ParticleScriptRef(0);
    /// `D_808010F0_basnowball`: a puff of the boost's trail.
    pub const BOOST_PUFF: ParticleScriptRef = ParticleScriptRef(1);
    /// `D_8080110C_basnowball`: the snow a rolling ball throws.
    pub const ROLL_SNOW: ParticleScriptRef = ParticleScriptRef(2);
    /// `D_80800F30_bssnowball`: the death's clouds.
    pub const DEATH_CLOUDS: ParticleScriptRef = ParticleScriptRef(3);
    /// `D_80800F84_bssnowball`: the death's burst.
    pub const DEATH_BURST: ParticleScriptRef = ParticleScriptRef(4);
    /// `D_80801028_bssnowball`: the death's flash.
    pub const DEATH_FLASH: ParticleScriptRef = ParticleScriptRef(5);
}

/// The buttons the states read: the jump button (`bakey_pressed(player, 8)`) and the boost's
/// (`bakey_held(player, 9)`).
pub(super) const JUMP_BUTTON: ControllerButton = ControllerButton::A;
pub(super) const BOOST_BUTTON: ControllerButton = ControllerButton::B;

/// The animations of the states (animation assets by number): the roll's (fall, jump, roll) and
/// the idle's (idle, bounce, spin-out).
pub(super) const ROLL_ANIMATION: i32 = 0x5F;
pub(super) const IDLE_ANIMATION: i32 = 0x5E;

/// The speed the boost asks for.
const BOOST_SPEED: f32 = 1400.0;

// ================================================================== services

/// The services of other owners' code the snowball's states and block call (level 4), and the
/// overlay's tables the world holds by symbol (G10).
pub trait SnowballServices {
    /// `D_80801020_basnowball` (6 floats): the scale of a level.
    fn level_scale(&mut self, level: usize) -> f32;
    /// `D_80801038_basnowball` (6 pairs): the collision size of a level, `(lift, radius)`.
    fn level_collision(&mut self, level: usize) -> (f32, f32);
    /// `D_80801068_basnowball` (6 pairs): the camera's zoom scales of a level, `(flat, height)`.
    fn level_zoom(&mut self, level: usize) -> (f32, f32);
    /// `D_808010C0_basnowball` (4 triples): where a lump of the debris starts (x, z) and its
    /// rotation.
    fn debris_offset(&mut self, index: usize) -> [f32; 3];
    /// `func_800A1760`. The player's most health.
    fn max_health(&mut self, player: PlayerSlot) -> i32;
    /// `func_800FC74C`. Stops a track.
    fn stop_track(&mut self, track: i32);
    /// `func_800A4D6C`. The camera's zoom scales for the player.
    fn set_zoom_scales(&mut self, player: PlayerSlot, flat: f32, height: f32);
    /// `_bawobble_entrypoint_8`. The wobble's frame.
    fn update_wobble(&mut self, player: PlayerSlot);
    /// `func_800958A4`. Whether the player's sphere, raised by `raise`, touches geometry within
    /// `radius`.
    fn touches_wall(&mut self, player: PlayerSlot, raise: f32, radius: f32) -> bool;
    /// `func_8008DE50`. Whether the surface under the player is of the kind.
    fn on_surface_kind(&mut self, player: PlayerSlot, kind: i32) -> bool;
    /// `func_800EA068(1)`. Whether the map's record has the option that melts the snowball.
    fn map_melts_snow(&mut self) -> bool;
    /// `func_8009919C`. Sets the call the next update makes once after every block.
    fn defer_call(&mut self, player: PlayerSlot, hook: fn(&mut Self, i32), argument: i32)
    where
        Self: Sized;
    /// `func_800F796C`. A hit of a kind on the player of a slot (the interrupt of the hit that
    /// comes from no side).
    fn hit_by_slot(&mut self, slot: PlayerSlot, kind: i32);
    /// `bakey_held`. The button is down.
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `func_8009DBB0`. A sound at a random pitch between two bounds, at a volume.
    fn play_sound_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume: i32,
    );
    /// `func_800A02DC`. The state the player's flags ask for instead of `state`.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `_baspin_entrypoint_2`. Starts the spin-out.
    fn start_spin_out(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        turns: i32,
        first_person: i32,
    );
    /// `_baspin_entrypoint_1`. Ends the spin-out.
    fn end_spin_out(&mut self, player: PlayerSlot);
    /// `_baspin_entrypoint_3`. The spin-out's step (2 when it is over).
    fn spin_out_step(&mut self, player: PlayerSlot) -> i32;
    /// `func_80092AD8`. The list of bone overrides of the player's model.
    ///
    /// # Panics
    ///
    /// For a model without a list.
    fn snowball_bone_overrides(&mut self, player: PlayerSlot) -> BoneOverridesRef;
    /// `func_800E0AF0`. Sets the list's weight.
    fn snowball_set_bone_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`. Adds a rotation of a bone.
    fn snowball_add_bone_rotation(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        rotation: Vec3,
    );
    /// `func_800B53A4`. A new emitter with room for `capacity` particles.
    fn new_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA730`. Makes an emitter's spawn shape a cylinder (radius range, height range
    /// `[from, to]`).
    fn set_spawn_cylinder(&mut self, emitter: EmitterId, radius: [i16; 2], height: [i16; 2]);
    /// `func_800BA77C`. Sets the rotation of a new particle.
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);
    /// `func_800BABB8`. Starts a script on a shared emitter and hands out the emitter it started
    /// (the debris sets its sizes on that one).
    fn start_particle_script(
        &mut self,
        emitter: EmitterId,
        position: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800BABB8` with a second position (the point the script's opcodes read).
    fn run_particle_script_to(
        &mut self,
        emitter: EmitterId,
        position: &Vec3,
        point: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    );
}

/// The family's bounds (T5): the detonator's bundle and the snowball's services.
pub trait SnowballBounds: DetonatorBounds + SnowballServices {}

impl<W> SnowballBounds for W where W: DetonatorBounds + SnowballServices {}

// ================================================================ the scratch

/// T3. The crunch's toggle (+0x164): which of the two pitches the next crunch takes.
pub(super) fn crunch_toggle(scratch: &StateScratch) -> bool {
    scratch.byte(8) != 0
}

/// T3. Sets the crunch's toggle.
pub(super) fn set_crunch_toggle(scratch: &mut StateScratch, toggle: bool) {
    scratch.set_byte(8, u8::from(toggle));
}

/// T3. Whether the snowball spins out (+0x165).
pub(super) fn spinning(scratch: &StateScratch) -> bool {
    scratch.byte(9) != 0
}

/// T3. Sets the spinning flag.
pub(super) fn set_spinning(scratch: &mut StateScratch, spinning: bool) {
    scratch.set_byte(9, u8::from(spinning));
}

/// +0x174: the roll phase of the last frame (the crunch compares with it).
pub(super) const PREVIOUS_PHASE_SLOT: usize = 2;

// ============================================================ the table's rows

/// The state table's four hooks of a state, as the getters hand them out.
pub(super) fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    Some(match script {
        StateScript::Exit => exit,
        StateScript::Enter => enter,
        StateScript::Update => update,
        StateScript::Interrupt => interrupt,
    })
}

// ================================================================== the session

/// Leaves the family (`bssnowball_entrypoint_0`, K&R; every exit hook of the family): unless the
/// next state is of the class too, the egg option, the pitch's and roll's targets and rates, the
/// stick's zones and the two floor flags are put back, the block leaves the form and the shadow
/// is 1.
#[doc(alias = "bssnowball_entrypoint_0")]
pub fn leave_snowball_session<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .next_is(&world.players().state_table, StateClass::SNOWBALL)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.pitch.reset_rate();
    block.roll.reset_rate();
    block.stick.pop_zones();
    block.flags.clear(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    block.flags.clear(PlayerFlagId::SLIPPERY_FLOOR_SAFE);
    leave_snowball_form(world, player);
    world.player_mut(player).model.set_shadow_scale(1.0);
}

/// Enters the family (`bssnowball_entrypoint_1`, K&R; every enter hook of the family): unless the
/// previous state is of the class too, the block enters the form, the pitch's and roll's rates,
/// the stick's zones, the two floor flags and the egg option are set, the spinning flag is
/// cleared and the shadow is 1.0999908.
#[doc(alias = "bssnowball_entrypoint_1")]
pub fn enter_snowball_session<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .previous_is(&world.players().state_table, StateClass::SNOWBALL)
    {
        return;
    }
    enter_snowball_form(world, player);
    let block = world.player_mut(player);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    block.flags.set(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    block.flags.set(PlayerFlagId::SLIPPERY_FLOOR_SAFE);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    set_spinning(&mut block.scratch, false);
    block.model.set_shadow_scale(1.099_990_8);
}

/// The family's update (`bssnowball_entrypoint_2`, K&R; every update hook of the family but the
/// bounce's): while the transformation is the snowball, the block's rolling speed is the
/// horizontal speed (0 while the ball spins out), it settles while it spins out or the target
/// speed is 0, and the block runs its frame.
#[doc(alias = "bssnowball_entrypoint_2")]
pub fn update_snowball_session<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).common.transformation() != TransformationId::SNOWBALL {
        return;
    }
    let block = world.player_mut(player);
    let spinning = spinning(&block.scratch);
    let speed = if spinning {
        0.0
    } else {
        block.physics.horizontal_speed()
    };
    block.snowball.set_roll_speed(speed);
    let settling = spinning || block.physics.target_speed() == 0.0;
    block.snowball.set_settling(settling);
    update_snowball_form(world, player);
}

// ============================================================== shared helpers

/// The roll animation's phase (`func_80800000_bssnowball`; declared `f32`): the roll angle over
/// 360 as a fraction of a turn is the animation's timer; the phase is returned.
#[doc(alias = "func_80800000_bssnowball")]
pub fn sync_roll_animation<W: SnowballBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    let angle = roll_angle(world, player);
    let phase = fmod(remap_clamped(angle, 0.0, 360.0, 0.0, 1.0), 1.0);
    world
        .player_mut(player)
        .animation
        .set_animation_timer(phase);
    phase
}

/// The speed the stick asks for (`func_80800064_bssnowball`): with the boost allowed and B held,
/// 1400 and a boost request; in the stick's dead zone 0; else the zone's position over 30 to 700.
#[doc(alias = "func_80800064_bssnowball")]
pub fn apply_stick_speed<W: SnowballBounds>(world: &mut W, player: PlayerSlot, allow_boost: bool) {
    let position = world.player(player).stick.zone_position();
    if allow_boost && world.button_held(player, BOOST_BUTTON) {
        let block = world.player_mut(player);
        block.physics.set_target_speed(BOOST_SPEED);
        block.snowball.request_boost();
    } else if world.player(player).stick.zone() == StickZone::Dead {
        world.player_mut(player).physics.set_target_speed(0.0);
    } else {
        world
            .player_mut(player)
            .physics
            .set_target_speed(lerp(position, 30.0, 700.0));
    }
}

/// The state the first person or the jump button asks for on the ground
/// (`func_8080010C_bssnowball`); the last asked wins.
#[doc(alias = "func_8080010C_bssnowball")]
pub fn ground_next_state<W: SnowballBounds>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> PlayerStateId {
    let mut next = state;
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::SNOWBALL_JUMP;
    }
    next
}

/// The yaw's update type 3 and its bounded speed (`func_80800164_bssnowball`; declared `int`
/// without a `return`: nothing).
#[doc(alias = "func_80800164_bssnowball")]
pub fn set_turning<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let yaw = &mut world.player_mut(player).yaw;
    yaw.set_update_mode(YawUpdateMode(3));
    yaw.set_bounded_speed(300.0, 6.0);
}

/// The ideal pitch and roll to 0 (`func_8009BF5C(player, 0)`, `baroll_setIdeal(player, 0)`).
pub(super) fn level_out<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
}

/// Plays an animation as a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
pub(super) fn play_loop_smooth<W: SnowballBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

// ================================================================== interrupts

/// The interrupt of six states (`func_808008F0_bssnowball`; the original calls
/// `func_80099B94()`, which gets the player): the family's answer of most states.
#[doc(alias = "func_808008F0_bssnowball")]
pub fn snowball_interrupt<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::answer_interrupt(world, player);
}

#[cfg(test)]
mod tests {
    use super::{
        PlayerStateId, StateScratch, crunch_toggle, set_crunch_toggle, set_spinning, spinning,
    };

    #[test]
    fn the_toggle_and_the_spinning_flag_are_two_bytes_of_the_scratch() {
        let mut scratch = StateScratch::default();
        assert!(!crunch_toggle(&scratch));
        assert!(!spinning(&scratch));
        set_crunch_toggle(&mut scratch, true);
        assert!(crunch_toggle(&scratch));
        assert!(!spinning(&scratch));
        assert_eq!(scratch.words[2], 0x0100_0000);
        set_spinning(&mut scratch, true);
        assert_eq!(scratch.words[2], 0x0101_0000);
        set_crunch_toggle(&mut scratch, false);
        assert_eq!(scratch.words[2], 0x0001_0000);
    }

    #[test]
    fn the_states_have_the_ids_of_the_build() {
        let ids = [
            (PlayerStateId::SNOWBALL_IDLE, 0x17D),
            (PlayerStateId::SNOWBALL_ROLL, 0x17E),
            (PlayerStateId::SNOWBALL_JUMP, 0x17F),
            (PlayerStateId::SNOWBALL_FALL, 0x180),
            (PlayerStateId::SNOWBALL_SPIN_OUT, 0x181),
            (PlayerStateId::SNOWBALL_DIE, 0x182),
            (PlayerStateId::SNOWBALL_DRONE, 0x183),
            (PlayerStateId::SNOWBALL_BOUNCE, 0x184),
            (PlayerStateId::SNOWBALL_REST, 0x185),
        ];
        for (state, id) in ids {
            assert_eq!(state.0, id);
        }
    }
}
