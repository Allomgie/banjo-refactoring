//! `actors::transformations::submarine::states` (TU `bs/sub.c`, overlay `bssub`): the states of
//! the Submarine of Jolly Roger's Lagoon (class 15, [`StateClass::SUBMARINE`]): death, drone,
//! cruise, spin-out, knocked, knockback, rest and idle, with the session (the family's enter and
//! leave), the steering the cruise and the idle share (the throttle, the roll, yaw and pitch
//! from the stick, the buttons) and the death's two forms (a spin-out death on a map with option
//! 0x40, else a death on the spot with debris).
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook`, and each
//! update ends in at most one `set_state`. The services of other owners' code the states call
//! are the narrow trait [`SubmarineStateServices`]; the detonator's family traits and the
//! submarine block's [`SubmarineServices`] (unit `t3/submarine_component`) are the rest of the
//! bounds. The torpedo's and the sonar ping's units are not ported yet: their calls are the
//! block's functions of `component.rs` (`queue_torpedo`, `detonate_torpedoes`, `ping`), which
//! reach those units through [`SubmarineServices`].
//!
//! Provenance:
//! - The original globals are the scratch's words: word 0 (+0x15C) is the death's spin flag and
//!   float 0 (+0x16C) is the throttle's speed, which the session and the rest clear; float 1
//!   (+0x170) is cleared by the session and read by nothing. The wake, smoke, debris and bubble
//!   scripts and the ten debris parts (`D_808016E0_bssub`, `D_8080172C_bssub`, `D_80801748_bssub`,
//!   `D_80801774_bssub`, `D_808017A0_bssub`, `D_808017CC_bssub`, `D_80801840_bssub`) are ROM
//!   data the world holds by symbol; the eight tables of hooks (`D_80801890_bssub` to
//!   `D_80801900_bssub`) are code: the getters' `match`.
//!
//! Equivalence decisions:
//! - A float the C passes as its bit pattern through an `int` is the float it stands for (G3).
//! - A call without arguments (`_basub_entrypoint_14()`, `_baspin_entrypoint_1()`, …) passes the
//!   player still in `$a0` (G4); a hook declared `int` without a `return` returns nothing (G5).
//! - The death's spin flag is stored as the 0 or 1 of the map's option test (O1) and read as
//!   "not zero".
//! - The throttle's two helpers (`func_80800030_bssub`, `func_80800048_bssub`) do not read their
//!   first argument (the speed): the Rust functions drop it.

use super::component::{
    SubmarineServices, detonate_torpedoes, enter_submarine_form, leave_submarine_form, ping,
    update_submarine_form,
};
use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest, update_rest};
use crate::actors::player::{
    InterruptId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateClass,
    StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{
    DetonatorBounds, DetonatorEffects, DetonatorStates, DetonatorWorld, drone_interrupt_hook,
};
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::scalar::{clamp_f32, lerp, remap_clamped, remap_clamped_mirrored};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::ControllerTiming;
use bt_render::particles::manager::EmitterId;

// ===================================================================== names

impl PlayerStateId {
    /// The submarine's death.
    pub const SUBMARINE_DEATH: Self = Self(0x12E);
    /// The submarine's drone.
    pub const SUBMARINE_DRONE: Self = Self(0x130);
    /// The submarine's cruise.
    pub const SUBMARINE_CRUISE: Self = Self(0x12C);
    /// The submarine's spin-out.
    pub const SUBMARINE_SPIN_OUT: Self = Self(0x12D);
    /// The submarine's knocked state (the class's, in `form_data`).
    pub const SUBMARINE_KNOCKED: Self = Self(0x83);
    /// The submarine's knockback.
    pub const SUBMARINE_KNOCKBACK: Self = Self(0x46);
    /// The submarine's rest.
    pub const SUBMARINE_REST: Self = Self(0x12F);
    /// The submarine's idle.
    pub const SUBMARINE_IDLE: Self = Self(0x131);
}

impl InterruptId {
    /// The minisub challenge starts (word 0 is 1) or ends (word 0 is 0) the fast torpedoes (sent
    /// by `ch/minisubgame.c`).
    pub const FAST_TORPEDOES: Self = Self(0x85);
    /// The shooting games' controller brings the player back; a float is the invulnerability's
    /// time (sent by `ch/fpsgame.c`).
    pub const RESPAWN: Self = Self(0x83);
}

/// The animation of the death, the cruise's slow loop and the idle's.
const SLOW_ANIMATION: i32 = 0x12E;
/// The cruise's fast animation (the speed is 300 or more).
const FAST_ANIMATION: i32 = 0x12F;
/// The animation of the spin-outs' start (`_baspin_entrypoint_2`'s first argument).
const SPIN_ANIMATION: i32 = 0x130;
/// How long the spin-outs and the spin death turn, in seconds.
const SPIN_DURATION: f32 = 1.8;
/// The spin death's step timer.
const SPIN_DEATH_TIMER: StepTimerId = StepTimerId(9);
/// The track the spin death starts (4a's music).
const SPIN_DEATH_TRACK: i32 = 0x19;
/// The sound of the death on the spot.
const DEATH_SOUND: i32 = 0x413;
/// The volume of that sound.
const DEATH_VOLUME: i32 = 0x7FFF;
/// The number of debris parts the death on the spot throws.
const DEBRIS_PARTS: usize = 10;
/// The camera's height the death on the spot starts at (the bit pattern 0x41F00000).
const DEATH_CAMERA_HEIGHT: f32 = 30.0;
/// The framework call the end of a spin death makes (`func_80101180`'s first two arguments).
pub const SPIN_DEATH_MESSAGE: (i32, i32) = (0x2C4, 0x71);
/// The throttle's step per second going up and going down.
const THROTTLE_UP: f32 = 300.0;
const THROTTLE_DOWN: f32 = 428.571_44;

/// The state class's scripts of the particles, by symbol (G10): places in the tables the world
/// loads, in the order of the symbols of the overlay.
pub mod scripts {
    use super::ParticleScriptRef;
    /// `D_808016E0_bssub`: the wake of a sub moving on land.
    pub const WAKE: ParticleScriptRef = ParticleScriptRef(0);
    /// `D_8080172C_bssub`: the debris' first script.
    pub const DEBRIS: ParticleScriptRef = ParticleScriptRef(1);
    /// `D_80801748_bssub`: the debris in water.
    pub const DEBRIS_WATER: ParticleScriptRef = ParticleScriptRef(2);
    /// `D_80801774_bssub`: the debris in the air.
    pub const DEBRIS_AIR: ParticleScriptRef = ParticleScriptRef(3);
    /// `D_808017A0_bssub`: the death's smoke.
    pub const SMOKE: ParticleScriptRef = ParticleScriptRef(4);
    /// `D_808017CC_bssub`: the air bubbles of a death in water.
    pub const BUBBLES: ParticleScriptRef = ParticleScriptRef(5);
}

// ================================================================== services

/// The services of other owners' code the submarine's states call (level 4) and the overlay's
/// tables the world holds by symbol (G10).
pub trait SubmarineStateServices {
    /// `D_80801840_bssub` (10 pairs): the debris part `index`, `(type, sprite)`.
    fn debris_part(&mut self, index: usize) -> (i32, i32);
    /// `func_800A3048`. The player's size factor.
    fn size_factor(&mut self, player: PlayerSlot) -> f32;
    /// `_badata_entrypoint_34`. The state in which the player's transformation rests (the
    /// form table's row is ROM content the world holds).
    fn resting_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_800961AC`. The collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_80095964`. Whether the player's collision skips the water surfaces.
    fn skip_water_surfaces(&mut self, player: PlayerSlot, on: bool);
    /// `func_80093360`. The model's offset height.
    fn set_offset_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_8009BDAC`. Makes the player invulnerable for a time.
    fn make_invulnerable(&mut self, player: PlayerSlot, time: f32);
    /// `func_80093370`. Whether the model is shown.
    fn set_model_shown(&mut self, player: PlayerSlot, shown: bool);
    /// `func_800910BC`. The mode of the breath bubbles.
    fn set_breath_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `_bafpctrl_entrypoint_18`. The first-person ride (on or off).
    fn set_first_person_ride(&mut self, player: PlayerSlot, on: bool);
    /// `_bafpctrl_entrypoint_19`. Leaves the first person when it is active.
    fn first_person_off_if_active(&mut self, player: PlayerSlot);
    /// `func_800914FC`. The bubble trail of a speed, wide or narrow.
    fn bubble_trail_default(&mut self, player: PlayerSlot, speed: f32, wide: bool);
    /// Whether the button is held (`bakey_held`).
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `func_800EA068(0x40)`. Whether the map has the option of the multiplayer arena.
    fn map_is_arena(&mut self) -> bool;
    /// `func_800995B8(player, 3)`. Sets where the last hit came from: the interrupt's position.
    fn set_hit_origin_position(&mut self, player: PlayerSlot);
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
    /// `func_800B53A4`. A new emitter of a kind (the debris parts' type).
    fn new_emitter(&mut self, kind: i32) -> EmitterId;
    /// `func_800BA670`. Sets an emitter's sprite.
    fn set_asset_type_from(&mut self, emitter: EmitterId, sprite: i32);
    /// `func_800BA77C`. Sets the rotation of a new particle.
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);
    /// `func_800BABB8(emitter, position, position, scale, script)`. Starts a script on an
    /// emitter at a position (the second position is the same local) and hands out the emitter it
    /// started.
    fn start_particle_script(
        &mut self,
        emitter: EmitterId,
        position: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `_fxairbub_entrypoint_1`. Starts the air bubbles of a death in water and hands out their
    /// emitter.
    fn spawn_air_bubbles(
        &mut self,
        position: &Vec3,
        radius: f32,
        water_height: f32,
        scale: f32,
    ) -> EmitterId;
    /// `func_80101180`. Stage F's call by its stub: the framework call the end of a spin death
    /// makes with the two numbers of [`SPIN_DEATH_MESSAGE`] and the player's slot.
    fn framework_call(&mut self, first: i32, second: i32, slot: i32);
}

/// The family's bounds: the detonator's bundle, the block's services and the states'.
pub trait SubmarineBounds: DetonatorBounds + SubmarineServices + SubmarineStateServices {}

impl<W> SubmarineBounds for W where W: DetonatorBounds + SubmarineServices + SubmarineStateServices {}

// ================================================================ the scratch

/// T3. Whether the death spins (word 0, +0x15C): stored as 0 or 1 by the enter, read "not zero".
fn spin_death(scratch: &crate::actors::player::state_machine::StateScratch) -> bool {
    scratch.words[0] != 0
}

/// T3. The throttle's speed (float 0, +0x16C).
fn throttle_speed<W: SubmarineBounds>(world: &W, player: PlayerSlot) -> f32 {
    world.player(player).scratch.floats[0]
}

/// The state table's four hooks of a state, as the getters hand them out.
fn row<W>(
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

// =============================================================== the steering

/// Sets the animation's, the yaw's, the turn's and the physics' mode (`func_80800000_bssub`).
#[doc(alias = "func_80800000_bssub")]
pub fn set_submarine_modes<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(15),
    );
}

/// The throttle's step going up (`func_80800030_bssub`; the speed it gets is not read).
#[doc(alias = "func_80800030_bssub")]
pub fn throttle_up(frame_time: f32) -> f32 {
    frame_time * THROTTLE_UP
}

/// The throttle's step going down (`func_80800048_bssub`; the speed it gets is not read).
#[doc(alias = "func_80800048_bssub")]
pub fn throttle_down(frame_time: f32) -> f32 {
    -frame_time * THROTTLE_DOWN
}

/// The interrupt of six states (`func_80800064_bssub`): the fast torpedoes' switch (no reply set),
/// a throw into the knockback, else the family's answer.
#[doc(alias = "func_80800064_bssub")]
pub fn submarine_interrupt<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    if interrupt == InterruptId::FAST_TORPEDOES {
        let fast = world.player(player).interrupt.word(0) != 0;
        world.player_mut(player).submarine.set_torpedo_mode(fast);
    } else if interrupt == InterruptId::THROWN {
        world.set_hit_origin_position(player);
        world
            .player_mut(player)
            .state
            .set_reply(crate::actors::player::InterruptReply::ACCEPTED);
        world.set_state(player, PlayerStateId::SUBMARINE_KNOCKBACK);
    } else {
        DetonatorStates::answer_interrupt(world, player);
    }
}

/// The pitch's rate and acceleration, the roll's and the yaw's bounds from the speed
/// (`func_808000F0_bssub`).
#[doc(alias = "func_808000F0_bssub")]
pub fn set_turn_rates<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let speed_t = remap_clamped(world.player(player).physics.speed(), 0.0, 225.0, 0.0, 1.0);
    let rate;
    let acceleration;
    if world.player(player).in_water() != 0 {
        rate = lerp(speed_t, 50.0, 150.0);
        acceleration = lerp(speed_t, 0.5, 2.0);
        let roll_rate = lerp(speed_t, 40.0, 150.0);
        let roll_acceleration = lerp(speed_t, 0.6, 3.0);
        let block = world.player_mut(player);
        block.roll.set_rate(roll_rate, roll_acceleration);
        block.yaw.set_bounded_speed(250.0, 20.0);
    } else {
        rate = 250.0;
        acceleration = 2.8;
        let block = world.player_mut(player);
        block.roll.set_rate(250.0, acceleration);
        block.yaw.set_bounded_speed(300.0, 3.0);
    }
    let look_scale = world.player(player).first_person.look_scale();
    let rate = rate * remap_clamped(look_scale, 0.1, 1.0, look_scale * look_scale, 1.0);
    world.player_mut(player).pitch.set_rate(rate, acceleration);
}

/// The per-frame propulsion of the cruise, the idle and the drone (`func_80800254_bssub`): the
/// physics of the water or the land, the throttle, the propeller's, the engine's and the fins'
/// values, the bubble trail or the wake, and the turn rates last. One draw per frame on each
/// path (the water's bubble speed, the land's wake rotation), in the call order.
#[doc(alias = "func_80800254_bssub")]
pub fn update_propulsion<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let max_speed = world.size_factor(player) * 90.0;
    let frame_time = ControllerTiming::frame_delta(world);
    let in_water = world.player(player).in_water() != 0;
    let speed = throttle_speed(world, player);
    {
        let block = world.player_mut(player);
        if in_water {
            block.physics.set_gravity(0.0);
            block.physics.set_terminal_velocity(-4000.0);
            block.physics.thrust.set_drag(0.9);
            block.physics.thrust.set_speed(speed);
        } else {
            block.physics.set_gravity(-1800.0);
            block.physics.set_terminal_velocity(-4000.0);
            block.physics.thrust.set_drag(0.95);
            block.physics.thrust.set_speed(speed * 0.25);
        }
    }
    let held = world.button_held(player, ControllerButton::A);
    let step = if held || world.player(player).submarine.boost_speed() != 0.0 {
        throttle_up(frame_time)
    } else {
        throttle_down(frame_time)
    };
    let boost_speed = world.player(player).submarine.boost_speed();
    let speed = if boost_speed != 0.0 {
        clamp_f32(
            speed + step,
            0.0,
            world.player(player).submarine.boost_speed(),
        )
    } else {
        clamp_f32(speed + step, 0.0, max_speed)
    };
    world.player_mut(player).scratch.floats[0] = speed;
    let block = world.player_mut(player);
    block
        .submarine
        .set_propeller_speed(remap_clamped(speed, 0.0, max_speed, 200.0, 1350.0));
    let mut pitch = remap_clamped(speed, 0.0, max_speed, 0.8, 1.1);
    let yaw_ideal = block.yaw.ideal();
    let yaw = block.yaw.get();
    let turning = signed_angle_difference(yaw_ideal, yaw).abs() / frame_time;
    pitch += remap_clamped(turning, 0.0, 128.0, 0.0, -0.12);
    if !in_water {
        pitch += 0.7;
    }
    block.submarine.set_engine_pitch(pitch);
    let mut angle = block.pitch.ideal();
    if angle > 180.0 {
        angle -= 360.0;
    }
    block
        .submarine
        .set_fin_target(remap_clamped_mirrored(angle, 0.0, 85.0, 0.0, 60.0));
    if in_water {
        if world.player(player).submarine.boost_speed() != 0.0 {
            world.bubble_trail_default(player, 60.0, true);
        } else {
            let draw = DetonatorEffects::random_in(world, 1.0, 3.0);
            world.bubble_trail_default(
                player,
                remap_clamped(speed, 0.0, max_speed, draw, 40.0),
                false,
            );
        }
    } else if speed > 0.0 && world.player(player).is_stable() {
        let position = world.player(player).position.get();
        let emitter = world.slot_emitter(8);
        world.run_particle_script(emitter, &position, 1.0, scripts::WAKE);
        let rotation = DetonatorEffects::random_in(world, 0.0, 359.0);
        world.set_initial_rotation(emitter, 0, 0, truncate_to_i16(rotation));
        world.spawn_particles(emitter, 1);
    }
    set_turn_rates(world, player);
}

/// The roll and the yaw from the stick's x (`func_80800634_bssub`).
#[doc(alias = "func_80800634_bssub")]
pub fn steer_roll_and_yaw<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let stick_x = world.player(player).stick.x();
    let frame_time = ControllerTiming::frame_delta(world);
    let speed = world.player(player).physics.speed();
    let max_roll = remap_clamped(speed, 0.0, 225.0, 11.25, 45.0);
    world
        .player_mut(player)
        .roll
        .set_ideal(remap_clamped(stick_x, -1.0, 1.0, -max_roll, max_roll));
    let turn_rate = if world.player(player).in_water() != 0 {
        let speed = world.player(player).physics.speed();
        remap_clamped(speed, 0.0, 225.0, 42.666_668, 128.0)
    } else {
        300.0
    };
    let mut delta = remap_clamped(stick_x, -1.0, 1.0, turn_rate, -turn_rate) * frame_time;
    delta *= world.player(player).first_person.look_scale();
    let yaw = &mut world.player_mut(player).yaw;
    let ideal = yaw.ideal();
    yaw.set_ideal(ideal + delta);
}

/// The pitch's target from the stick's y (`func_80800768_bssub`).
#[doc(alias = "func_80800768_bssub")]
pub fn steer_pitch<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let (max_down, max_up) = if world.player(player).in_water() != 0 {
        (275.0, 85.0)
    } else {
        (325.0, 30.0)
    };
    let stick_y = world.player(player).stick.y();
    let pitch = if stick_y < 0.0 {
        remap_clamped(stick_y, -1.0, 0.0, max_down, 360.0)
    } else {
        remap_clamped(stick_y, 0.0, 1.0, 0.0, max_up)
    };
    world.player_mut(player).pitch.set_ideal(pitch);
}

/// The buttons (`func_80800834_bssub`): L detonates the torpedoes, Z queues one, B boosts in the
/// arena and pings the sonar elsewhere.
#[doc(alias = "func_80800834_bssub")]
pub fn handle_weapons<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    if DetonatorStates::button_pressed(world, player, ControllerButton::L) {
        detonate_torpedoes(world, player);
    }
    if DetonatorStates::button_pressed(world, player, ControllerButton::Z) {
        world.player_mut(player).submarine.queue_torpedo();
    }
    if DetonatorStates::button_pressed(world, player, ControllerButton::B) {
        if world.map_is_arena() {
            world.player_mut(player).submarine.start_boost(160.0, 1.0);
        } else {
            ping(world, player);
        }
    }
}

// ================================================================== the session

/// Leaves the family (`func_808008D8_bssub`; every exit hook of the family): unless the next
/// state is of the class too, the egg option, the collision mode, the fall limits, the pitch's
/// and roll's targets and rates, the stick's zones, the size, the water surfaces, the offset
/// height, the form, the bubbles, the first-person ride, the hit spheres and the shadow are put
/// back.
#[doc(alias = "func_808008D8_bssub")]
pub fn leave_submarine_session<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .next_is(&world.players().state_table, StateClass::SUBMARINE)
    {
        return;
    }
    world
        .player_mut(player)
        .egg_selection
        .set_option(EggOptions::NO_CYCLE, false);
    world.set_collision_mode(player, 1);
    DetonatorWorld::reset_fall_limits(world, player);
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.pitch.reset_rate();
    block.roll.reset_rate();
    block.stick.reset_zones();
    block.collision.reset_size();
    world.skip_water_surfaces(player, false);
    world.set_offset_height(player, 0.0);
    leave_submarine_form(world, player);
    world.set_breath_mode(player, 1);
    world.set_first_person_ride(player, false);
    let block = world.player_mut(player);
    block.hit_spheres.restore();
    block.model.set_shadow_scale(1.0);
}

/// Enters the family (`func_808009B0_bssub`; every enter hook of the family): unless the
/// previous state is of the class too, the block enters the form, the throttle and float 1 are
/// cleared, the physics, the collision mode, the water surfaces, the approach rate, the stick's
/// zones, the size, the hit spheres, the offset height, the bubbles, the turn rates, the
/// first-person ride, the egg option and the shadow are set.
#[doc(alias = "func_808009B0_bssub")]
pub fn enter_submarine_session<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .previous_is(&world.players().state_table, StateClass::SUBMARINE)
    {
        return;
    }
    enter_submarine_form(world, player);
    let block = world.player_mut(player);
    block.scratch.floats[0] = 0.0;
    block.scratch.floats[1] = 0.0;
    block.physics.set_gravity(0.0);
    block.physics.set_terminal_velocity(-399.99);
    world.set_collision_mode(player, 9);
    world.skip_water_surfaces(player, true);
    let block = world.player_mut(player);
    block.physics.set_approach_rate(2.0);
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    block.collision.set_size(90.0, 70.0);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 70.0);
    block.hit_spheres.set_radius(1, 0.0);
    block.hit_spheres.set_radius(2, 0.0);
    world.set_offset_height(player, 55.0);
    world.set_breath_mode(player, 4);
    set_turn_rates(world, player);
    world.set_first_person_ride(player, true);
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
    block.model.set_shadow_scale(2.0);
}

/// The first call of every update but the rest's and the death's spin (`func_80800AEC_bssub`):
/// the block's frame.
#[doc(alias = "func_80800AEC_bssub")]
pub fn update_form<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    update_submarine_form(world, player);
}

/// Ends the spin-out (`func_80800B0C_bssub`).
#[doc(alias = "func_80800B0C_bssub")]
pub fn end_spin<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    world.end_spin_out(player);
}

fn truncate_to_i16(value: f32) -> i16 {
    bt_core::math::float::truncate_to_i32(value) as i16
}

// ===================================================================== death

/// The spin death's start (`func_80800B2C_bssub`): the loop, the modes, the thrust's speed and
/// drag, the engine and the propeller, the spin-out, the 1.8 s timer and the track.
#[doc(alias = "func_80800B2C_bssub")]
pub fn start_spin_death<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    play_loop_smooth(world, player, SLOW_ANIMATION, 6.0);
    set_submarine_modes(world, player);
    let block = world.player_mut(player);
    block.physics.thrust.set_speed(0.0);
    block.physics.thrust.set_drag(0.9);
    block.submarine.set_engine_pitch(0.6);
    block.submarine.set_propeller_speed(1.0);
    world.start_spin_out(player, SPIN_ANIMATION, SPIN_DURATION, 3, 1);
    world
        .player_mut(player)
        .step_timers
        .set(SPIN_DEATH_TIMER, SPIN_DURATION);
    DetonatorEffects::start_track(world, SPIN_DEATH_TRACK);
}

/// The spin death's frame (`func_80800BD8_bssub`; declared `int` without a `return`): the
/// spin-out's step (its result dropped), the timer counted down; at its end the framework call.
#[doc(alias = "func_80800BD8_bssub")]
pub fn update_spin_death<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    world.spin_out_step(player);
    let frame_time = ControllerTiming::frame_delta(world);
    if world
        .player_mut(player)
        .step_timers
        .count_down(SPIN_DEATH_TIMER, frame_time)
    {
        let slot = world.player(player).slot.0;
        world.framework_call(SPIN_DEATH_MESSAGE.0, SPIN_DEATH_MESSAGE.1, slot);
    }
}

/// The death on the spot's burst (`func_80800C60_bssub`): the sound, the smoke, ten debris
/// emitters, and the air bubbles of a death in water, then the ten run with the script of the
/// water or the air and spawned.
#[doc(alias = "func_80800C60_bssub")]
pub fn burst_into_debris<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorEffects::play_sound(world, player, DEATH_SOUND, 1.0, DEATH_VOLUME);
    world.play_step_sound(player, false);
    let position = world.player(player).position.get();
    world.create_from_script(&position, 1.0, 1, scripts::SMOKE);
    let mut emitters = [EmitterId::default(); DEBRIS_PARTS];
    for (index, slot) in emitters.iter_mut().enumerate() {
        let (kind, sprite) = world.debris_part(index);
        let emitter = world.new_emitter(kind);
        world.set_asset_type_from(emitter, sprite);
        *slot = world.start_particle_script(emitter, &position, 1.0, scripts::DEBRIS);
    }
    let script = if world.player(player).in_water() != 0 {
        let height = SubmarineServices::water_height(world, player);
        let bubbles = world.spawn_air_bubbles(&position, 100.0, height, 1.0);
        world.start_particle_script(bubbles, &position, 1.0, scripts::BUBBLES);
        scripts::DEBRIS_WATER
    } else {
        scripts::DEBRIS_AIR
    };
    for slot in &mut emitters {
        *slot = world.start_particle_script(*slot, &position, 1.0, script);
    }
    for (index, emitter) in emitters.iter().enumerate() {
        let (kind, _) = world.debris_part(index);
        world.spawn_particles(*emitter, kind);
    }
}

/// The death's exit (`func_80800C1C_bssub`): the spin form ends its spin-out, the other form
/// leaves the death on the spot; then the session's leave.
#[doc(alias = "func_80800C1C_bssub")]
pub fn death_exit<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    if spin_death(&world.player(player).scratch) {
        end_spin(world, player);
    } else {
        world.leave_death_in_place(player);
    }
    leave_submarine_session(world, player);
}

/// The death's enter (`func_80800E34_bssub`; the player is a K&R `s32` the C indexes as words:
/// word 0x57 is +0x15C): the session's enter, the flag from the map's option, then the spin
/// death's start or the first person off, the death on the spot and the burst.
#[doc(alias = "func_80800E34_bssub")]
pub fn death_enter<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    enter_submarine_session(world, player);
    let arena = world.map_is_arena();
    world.player_mut(player).scratch.words[0] = u32::from(arena);
    if arena {
        start_spin_death(world, player);
    } else {
        world.first_person_off_if_active(player);
        world.start_death_in_place(player, DEATH_CAMERA_HEIGHT);
        burst_into_debris(world, player);
    }
}

/// The death's update (`func_80800E98_bssub`; declared `int` without a `return`): the block's
/// frame, then the spin death's frame or the death on the spot's.
#[doc(alias = "func_80800E98_bssub")]
pub fn death_update<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    update_form(world, player);
    if spin_death(&world.player(player).scratch) {
        update_spin_death(world, player);
    } else {
        world.update_death_in_place(player);
    }
}

/// The death's interrupt (`func_80800EE0_bssub`; declared `int` without a `return`): the
/// respawn makes the player invulnerable for the float it carries, shows the model and goes to
/// the idle, accepted; else the death's answer.
#[doc(alias = "func_80800EE0_bssub")]
pub fn death_interrupt<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::RESPAWN {
        let time = world.player(player).interrupt.value(0);
        world.make_invulnerable(player, time);
        world.set_model_shown(player, true);
        world.set_state(player, PlayerStateId::SUBMARINE_IDLE);
        world
            .player_mut(player)
            .state
            .set_reply(crate::actors::player::InterruptReply::ACCEPTED);
    } else {
        world.answer_death_interrupt(player);
    }
}

/// The death's row of the state table (`bssub_entrypoint_0`).
#[doc(alias = "bssub_entrypoint_0")]
pub fn death_hook<W: SubmarineBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        death_exit,
        death_enter,
        death_update,
        death_interrupt,
    )
}

// ==================================================================== drone

/// The drone's exit (`func_80800F70_bssub`): the drone's, then the session's.
#[doc(alias = "func_80800F70_bssub")]
pub fn drone_exit<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_exit(world, player);
    leave_submarine_session(world, player);
}

/// The drone's enter (`func_80800F98_bssub`): the session's, then the drone's.
#[doc(alias = "func_80800F98_bssub")]
pub fn drone_enter<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    enter_submarine_session(world, player);
    DetonatorStates::drone_enter(world, player);
}

/// The drone's update (`func_80800FC0_bssub`): the block's frame, the propulsion, the drone's.
#[doc(alias = "func_80800FC0_bssub")]
pub fn drone_update<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    update_form(world, player);
    update_propulsion(world, player);
    DetonatorStates::drone_update(world, player);
}

/// The drone's row of the state table (`bssub_entrypoint_1`).
#[doc(alias = "bssub_entrypoint_1")]
pub fn drone_hook<W: SubmarineBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}

// =================================================================== cruise

/// Plays an animation as a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
fn play_loop_smooth<W: SubmarineBounds>(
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

/// The cruise's animation (`func_8080102C_bssub`): the update mode 2, and by the speed the slow
/// loop (under 300) or the fast one, started when the controller plays another, with the speed
/// range of the animation.
#[doc(alias = "func_8080102C_bssub")]
pub fn play_cruise_animation<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let current = world
        .player_mut(player)
        .animation
        .controller_mut()
        .animation_id();
    world
        .player_mut(player)
        .animation
        .set_update_mode(PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED);
    if world.player(player).physics.speed() < 300.0 {
        if current != SLOW_ANIMATION {
            play_loop_smooth(world, player, SLOW_ANIMATION, 6.0);
            set_transition_duration(world, player);
        }
        world
            .player_mut(player)
            .animation
            .set_speed_range(0.0, 900.0, 6.0, 6.0);
    } else {
        if current != FAST_ANIMATION {
            play_loop_smooth(world, player, FAST_ANIMATION, 0.45);
            set_transition_duration(world, player);
        }
        world
            .player_mut(player)
            .animation
            .set_speed_range(0.0, 900.0, 1.5, 0.45);
    }
}

fn set_transition_duration<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_transition_duration(0.4);
}

/// The exit of the cruise and the idle (`func_80801004_bssub` and `func_80801578_bssub`, the
/// same code): the blink stops, then the session's leave.
#[doc(alias = "func_80801004_bssub")]
#[doc(alias = "func_80801578_bssub")]
pub fn stop_blinking_exit<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_blink(player);
    leave_submarine_session(world, player);
}

/// The cruise's enter (`func_80801130_bssub`; declared `int` without a `return`; the C's
/// `player | 0` is no operation): the session's, the animation, the duration range 0.3 to 10,
/// the scale 1, the idle blink.
#[doc(alias = "func_80801130_bssub")]
pub fn cruise_enter<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    enter_submarine_session(world, player);
    play_cruise_animation(world, player);
    let animation = &mut world.player_mut(player).animation;
    animation.set_duration_range(0.3, 10.0);
    animation.set_duration_scale(1.0);
    world.start_idle_blink(player);
}

/// The cruise's update (`func_80801188_bssub`): the block's frame, the animation, the steering,
/// the propulsion and the buttons; with the speed at 0, the idle.
#[doc(alias = "func_80801188_bssub")]
pub fn cruise_update<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_form(world, player);
    play_cruise_animation(world, player);
    steer_roll_and_yaw(world, player);
    steer_pitch(world, player);
    update_propulsion(world, player);
    handle_weapons(world, player);
    if throttle_speed(world, player) == 0.0 {
        next = PlayerStateId::SUBMARINE_IDLE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The cruise's row of the state table (`bssub_entrypoint_2`).
#[doc(alias = "bssub_entrypoint_2")]
pub fn cruise_hook<W: SubmarineBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        stop_blinking_exit,
        cruise_enter,
        cruise_update,
        submarine_interrupt,
    )
}

// ================================================== spin-out and knocked

/// The exit of the spin-out and the knocked state (`func_8080121C_bssub`, `func_808012F0_bssub`:
/// the same code): the spin-out ends, then the session's leave.
#[doc(alias = "func_8080121C_bssub")]
#[doc(alias = "func_808012F0_bssub")]
pub fn spin_exit<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    world.end_spin_out(player);
    leave_submarine_session(world, player);
}

/// The enter of the spin-out and the knocked state (`func_80801244_bssub`, `func_80801318_bssub`:
/// the same code): the session's, then the spin-out starts.
#[doc(alias = "func_80801244_bssub")]
#[doc(alias = "func_80801318_bssub")]
pub fn spin_enter<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    enter_submarine_session(world, player);
    world.start_spin_out(player, SPIN_ANIMATION, SPIN_DURATION, 3, 1);
}

/// The update of the spin-out and the knocked state (`func_80801284_bssub`,
/// `func_80801358_bssub`: the same code): the block's frame, a narrow bubble trail, the idle when
/// the spin-out's step is 2.
#[doc(alias = "func_80801284_bssub")]
#[doc(alias = "func_80801358_bssub")]
pub fn spin_update<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_form(world, player);
    world.bubble_trail_default(player, 40.0, false);
    if world.spin_out_step(player) == 2 {
        next = PlayerStateId::SUBMARINE_IDLE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The spin-out's row of the state table (`bssub_entrypoint_3`).
#[doc(alias = "bssub_entrypoint_3")]
pub fn spin_out_hook<W: SubmarineBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        spin_exit,
        spin_enter,
        spin_update,
        submarine_interrupt,
    )
}

/// The knocked state's row of the state table (`bssub_entrypoint_4`): the spin-out's functions.
#[doc(alias = "bssub_entrypoint_4")]
pub fn knocked_hook<W: SubmarineBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        spin_exit,
        spin_enter,
        spin_update,
        submarine_interrupt,
    )
}

// ================================================================ knockback

/// The knockback's exit (`func_808013C4_bssub`): the knockback ends, then the session's leave.
#[doc(alias = "func_808013C4_bssub")]
pub fn knockback_exit<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorWorld::end_knockback(world, player);
    leave_submarine_session(world, player);
}

/// The knockback's enter (`func_808013EC_bssub`; declared `int` without a `return`): the
/// session's, the knockback of mode 2 and its animation.
#[doc(alias = "func_808013EC_bssub")]
pub fn knockback_enter<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    enter_submarine_session(world, player);
    DetonatorWorld::start_knockback(world, player, 2);
    DetonatorWorld::play_knockback_animation(world, player, SLOW_ANIMATION, 6.0);
}

/// The knockback's update (`func_80801428_bssub`): the block's frame, a narrow bubble trail,
/// the idle when the knockback is done.
#[doc(alias = "func_80801428_bssub")]
pub fn knockback_update<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_form(world, player);
    world.bubble_trail_default(player, 40.0, false);
    if DetonatorWorld::knockback_done(world, player) {
        next = PlayerStateId::SUBMARINE_IDLE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The knockback's row of the state table (`bssub_entrypoint_5`).
#[doc(alias = "bssub_entrypoint_5")]
pub fn knockback_hook<W: SubmarineBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit,
        knockback_enter,
        knockback_update,
        submarine_interrupt,
    )
}

// ===================================================================== rest

/// The rest's exit (`func_80801490_bssub`): the rest's leave, then the session's.
#[doc(alias = "func_80801490_bssub")]
pub fn rest_exit<W: SubmarineBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_submarine_session(world, player);
}

/// The rest's enter (`func_808014B8_bssub`): the session's, the pitch level, the rest's enter,
/// the velocities cleared and the throttle at 0.
#[doc(alias = "func_808014B8_bssub")]
pub fn rest_enter<W: SubmarineBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_submarine_session(world, player);
    world.player_mut(player).pitch.set_ideal(0.0);
    enter_rest(world, player);
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_velocity(None);
    physics.set_velocity(None);
    world.player_mut(player).scratch.floats[0] = 0.0;
}

/// The rest's update (`func_80801518_bssub`): the block's frame; when the rest is over, the state
/// after it.
#[doc(alias = "func_80801518_bssub")]
pub fn rest_update<W: SubmarineBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_form(world, player);
    if update_rest(world, player) {
        next = SubmarineStateServices::resting_state(world, player);
    }
    DetonatorStates::set_state(world, player, next);
}

/// The rest's row of the state table (`bssub_entrypoint_6`).
#[doc(alias = "bssub_entrypoint_6")]
pub fn rest_hook<W: SubmarineBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        submarine_interrupt,
    )
}

// ===================================================================== idle

/// The idle's enter (`func_808015A0_bssub`): the session's, the slow loop (or its duration when
/// the controller already plays it), the idle blink, the modes.
#[doc(alias = "func_808015A0_bssub")]
pub fn idle_enter<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    enter_submarine_session(world, player);
    let current = world
        .player_mut(player)
        .animation
        .controller_mut()
        .animation_id();
    if current == SLOW_ANIMATION {
        world
            .player_mut(player)
            .animation
            .controller_mut()
            .set_duration(6.0);
    } else {
        play_loop_smooth(world, player, SLOW_ANIMATION, 6.0);
    }
    world.start_idle_blink(player);
    set_submarine_modes(world, player);
}

/// The idle's update (`func_80801618_bssub`): the block's frame, the steering, the propulsion and
/// the buttons; with the speed not 0, the cruise.
#[doc(alias = "func_80801618_bssub")]
pub fn idle_update<W: SubmarineBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_form(world, player);
    steer_roll_and_yaw(world, player);
    steer_pitch(world, player);
    update_propulsion(world, player);
    handle_weapons(world, player);
    if throttle_speed(world, player) != 0.0 {
        next = PlayerStateId::SUBMARINE_CRUISE;
    }
    DetonatorStates::set_state(world, player, next);
}

/// The idle's row of the state table (`bssub_entrypoint_7`).
#[doc(alias = "bssub_entrypoint_7")]
pub fn idle_hook<W: SubmarineBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        stop_blinking_exit,
        idle_enter,
        idle_update,
        submarine_interrupt,
    )
}

#[cfg(test)]
mod hook_tests;

#[cfg(test)]
mod tests {
    use super::{
        PlayerStateId, THROTTLE_DOWN, THROTTLE_UP, spin_death, throttle_down, throttle_up,
        truncate_to_i16,
    };
    use crate::actors::player::InterruptId;
    use crate::actors::player::state_machine::StateScratch;

    #[test]
    fn the_states_have_the_ids_of_the_build() {
        let ids = [
            (PlayerStateId::SUBMARINE_DEATH, 0x12E),
            (PlayerStateId::SUBMARINE_DRONE, 0x130),
            (PlayerStateId::SUBMARINE_CRUISE, 0x12C),
            (PlayerStateId::SUBMARINE_SPIN_OUT, 0x12D),
            (PlayerStateId::SUBMARINE_KNOCKED, 0x83),
            (PlayerStateId::SUBMARINE_KNOCKBACK, 0x46),
            (PlayerStateId::SUBMARINE_REST, 0x12F),
            (PlayerStateId::SUBMARINE_IDLE, 0x131),
        ];
        for (state, id) in ids {
            assert_eq!(state.0, id);
        }
        assert_eq!(InterruptId::FAST_TORPEDOES.0, 0x85);
        assert_eq!(InterruptId::RESPAWN.0, 0x83);
    }

    #[test]
    fn the_throttle_steps_scale_with_the_frame_time() {
        assert_eq!(throttle_up(0.0), 0.0);
        assert_eq!(throttle_up(0.5), 150.0);
        assert_eq!(throttle_down(0.5), -0.5 * THROTTLE_DOWN);
        assert_eq!(THROTTLE_UP, 300.0);
        assert_eq!(THROTTLE_DOWN, 428.571_44);
    }

    #[test]
    fn the_spin_flag_is_the_first_scratch_word_not_zero() {
        let mut scratch = StateScratch::default();
        assert!(!spin_death(&scratch));
        scratch.words[0] = 1;
        assert!(spin_death(&scratch));
        scratch.words[0] = 0x8000_0000;
        assert!(spin_death(&scratch));
        scratch.words[1] = 1;
        scratch.words[0] = 0;
        assert!(!spin_death(&scratch));
    }

    #[test]
    fn a_rotation_draw_is_truncated_toward_zero() {
        assert_eq!(truncate_to_i16(0.0), 0);
        assert_eq!(truncate_to_i16(358.9), 358);
        assert_eq!(truncate_to_i16(359.0), 359);
    }
}
