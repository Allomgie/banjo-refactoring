//! `actors::player::states::kazooie::talon_torpedo` (TU `bs/kaz/torpedo.c`): Kazooie as the talon
//! torpedo. Eight states share one session: the start (0x153), the swim (0x154, the cruise), the
//! boost (0x159), the spin (0x15A, after a hit), the hurt (0x168, the player's own knock back), the
//! rest (0x155) and the drone (0x156) wrappers, and the return to Banjo (0x158). The torpedo's own
//! block (the time, the bends, the mode, the spin rate) is the ability's (4c-6's `TalonTorpedo`);
//! this file is the part of the states.
//!
//! Equivalence decisions:
//! - The state's scratch: word 0 asks to end the torpedo ([`torpedo_end_requested`]), word 1 says
//!   Kazooie is far from Banjo, float 0 is the thrust, float 1 a spare the boost stores 0 in and
//!   nobody reads, float 2 the spin angle of the return.
//! - The session ([`enter_talon_torpedo_session`], [`leave_talon_torpedo_session`]) runs only when
//!   the state before (after) lacks the trait [`StateTraits::UNDERWATER`] (the original's trait 2),
//!   so a change between two states of the torpedo keeps it; it does not call the family's
//!   `enter_kazooie_state` (the torpedo is not on foot).
//! - The ability's byte modes are passed as the original's literals (`TalonTorpedo::set_mode(u8)`).
//! - Interrupt dispatch of the boost keeps the original's double dispatch ([`torpedo_boost_interrupt`]).
//! - The return's glitch (no Banjo to fly to) is a panic, see below.
//! - The seven state tables are the getters `*_hook` (`D_80801730_bskaztorpedo` and the others).
//! - The random draw of the bubble trail goes through [`TalonTorpedoServices::rng_mut`], so the
//!   random state is part of what the oracle compares.
//!
//! Glitch candidates (panics, one DEVIATIONS row): the return state or the interrupt 0x50 without
//! a Banjo (`_plsu_entrypoint_1(0xA)` answers -1 and the original reads the slot -1):
//! `"talon torpedo return: no Banjo"`, `"talon torpedo interrupt: no Banjo"`.

use super::die::KazooieMovesBounds;
use super::{held, hook_of, pressed, scratch_word, set_scratch_word};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::abilities::talon_torpedo::TorpedoWorld;
use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::movement::modes::goto::start_goto;
use crate::actors::player::state_machine::answers::HitOrigin;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::kazooie::KazooieServices;
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest, update_rest};
use crate::actors::player::{
    DuoState, FirstPersonMode, InterruptId, InterruptReply, PartyMode, PlayerAnimUpdateMode,
    PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    StateTraits, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::normalize_degrees_signed;
use bt_core::math::vec3::{Vec3, distance_squared};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;
use bt_render::particles::manager::EmitterId;

/// The states of the torpedo (the ids of the original's state table).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// The start (0x153).
    pub const KAZOOIE_TORPEDO_START: PlayerStateId = PlayerStateId(0x153);
    /// The swim, the cruise (0x154).
    pub const KAZOOIE_TORPEDO: PlayerStateId = PlayerStateId(0x154);
    /// The rest wrapper (0x155).
    pub const KAZOOIE_TORPEDO_REST: PlayerStateId = PlayerStateId(0x155);
    /// The drone wrapper (0x156).
    pub const KAZOOIE_TORPEDO_DRONE: PlayerStateId = PlayerStateId(0x156);
    /// The return to Banjo (0x158).
    pub const KAZOOIE_TORPEDO_RETURN: PlayerStateId = PlayerStateId(0x158);
    /// The boost (0x159).
    pub const KAZOOIE_TORPEDO_BOOST: PlayerStateId = PlayerStateId(0x159);
    /// The spin after a hit (0x15A).
    pub const KAZOOIE_TORPEDO_SPIN: PlayerStateId = PlayerStateId(0x15A);
    /// The hurt state (0x168).
    pub const KAZOOIE_TORPEDO_HURT: PlayerStateId = PlayerStateId(0x168);
}

use ids::{
    KAZOOIE_TORPEDO, KAZOOIE_TORPEDO_BOOST, KAZOOIE_TORPEDO_REST, KAZOOIE_TORPEDO_RETURN,
    KAZOOIE_TORPEDO_SPIN,
};

/// Flag 0x35: set while the boost runs.
pub(super) const TORPEDO_BOOSTING: PlayerFlagId = PlayerFlagId(0x35);

/// Banjo's transformation id, which `_plsu_entrypoint_1` takes.
const BANJO: i32 = 0xA;
/// The state Banjo is in when he is on his way back into the backpack (the original's 0xED); the
/// rejoin sends him to 0x84 then.
const BANJO_BACKPACK_STATE: PlayerStateId = PlayerStateId(0xED);
/// The state Banjo goes on in after the rejoin.
pub const BANJO_AFTER_REJOIN: PlayerStateId = PlayerStateId(0x84);

/// The animations of the states.
const START_ANIMATION: i32 = 0x133;
const SWIM_ANIMATION: i32 = 0x132;
const RETURN_ANIMATION: i32 = 0x135;
const SPIN_ANIMATION: i32 = 0x134;

/// The scratch's words and floats.
const END_REQUESTED: usize = 0;
const FAR_FROM_BANJO: usize = 1;
const THRUST: usize = 0;
const BOOST_SPARE: usize = 1;
const RETURN_SPIN: usize = 2;

/// The calls the torpedo's states make into other units, one method per original callee that is not
/// a function of the player's own blocks (the oracle stubs each at its address; plan
/// `s4/talon_torpedo` §9). A new narrow trait (note 12): the concrete world forwards each method to
/// its owner's function.
pub trait TalonTorpedoServices {
    /// The core's random generator (`EngineWorld::rng_mut`; the draw of `func_800DC178`).
    fn rng_mut(&mut self) -> &mut Rng;
    /// `_plsu_entrypoint_1`. The first slot in use with the transformation; `None` for no one.
    fn slot_of_transformation(&mut self, transformation: i32) -> Option<PlayerSlot>;
    /// `func_800F9BC4`. Asks the party to regroup.
    fn request_regroup(&mut self);
    /// `bakaztorpedo_entrypoint_1`. The torpedo's time left.
    fn torpedo_time_left(&mut self, player: PlayerSlot) -> f32;
    /// `bakaztorpedo_entrypoint_6`. The torpedo's mode byte.
    fn set_torpedo_mode(&mut self, player: PlayerSlot, mode: u8);
    /// `bakaztorpedo_entrypoint_7`. The torpedo's spin rate.
    fn set_torpedo_spin_rate(&mut self, player: PlayerSlot, spin_rate: f32);
    /// `bakaztorpedo_entrypoint_5`. Where the tail and the body bend to.
    fn set_torpedo_bend_targets(&mut self, player: PlayerSlot, tail: f32, body: f32);
    /// `bakaztorpedo_entrypoint_4`. The torpedo ability's enter.
    fn enter_talon_torpedo(&mut self, player: PlayerSlot);
    /// `bakaztorpedo_entrypoint_2`. The torpedo ability's leave.
    fn leave_talon_torpedo(&mut self, player: PlayerSlot);
    /// `bakaztorpedo_entrypoint_8`. The torpedo ability's update.
    fn update_talon_torpedo(&mut self, player: PlayerSlot);
    /// `func_800A0DC4`. The face's torpedo pose.
    fn set_torpedo_pose(&mut self, player: PlayerSlot, pose: i32);
    /// `func_8008C984`. The animation's root bone.
    fn set_root_bone(&mut self, player: PlayerSlot, bone: i32);
    /// `func_800959C8`. The collision's lift and radius.
    fn set_collision_size(&mut self, player: PlayerSlot, lift: f32, radius: f32);
    /// `func_80095A40`. The collision's size back to the default.
    fn reset_collision_size(&mut self, player: PlayerSlot);
    /// `func_8009650C`. Whether the player touches something.
    fn has_contact(&mut self, player: PlayerSlot) -> bool;
    /// `func_800910BC`. The breath bubbles' mode.
    fn set_breath_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800947EC`. Sets or clears an option of the egg selection.
    fn set_egg_option(&mut self, player: PlayerSlot, option: EggOptions, on: bool);
    /// `bafpctrl_entrypoint_11`. Sets or clears options of the first person's control.
    fn set_first_person_options(&mut self, player: PlayerSlot, mask: u32, on: bool);
    /// `bafpctrl_entrypoint_9`. Whether the first person follows the body.
    fn set_first_person_follows_body(&mut self, player: PlayerSlot, follows: u8);
    /// `bafpctrl_entrypoint_10`. Whether the eggs are blocked.
    fn set_first_person_eggs_blocked(&mut self, player: PlayerSlot, blocked: u8);
    /// `func_800A38F0`. The player's two push switches.
    fn set_push_switches(&mut self, player: PlayerSlot, pushable: u8, pushes_others: u8);
    /// `func_8009BD88`. A brief invulnerability.
    fn make_invulnerable_briefly(&mut self, player: PlayerSlot);
    /// `func_800F5A00`. Where another player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F53D0`. The player of a slot (the port's handle is the slot itself).
    fn get_player(&mut self, slot: PlayerSlot) -> PlayerSlot;
    /// `bs_getCurrentState`. The state a player is in.
    fn player_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_800F82C0`. Marks a player as leaving the roster.
    fn mark_leaving(&mut self, player: PlayerSlot);
    /// `func_800A3410`. Sets the transformation the player's record keeps.
    fn set_transformation(&mut self, player: PlayerSlot, id: i32);
    /// `func_800A3904`. Sets the player's "rejoined" byte.
    fn set_rejoined(&mut self, player: PlayerSlot, value: u8);
    /// `func_800A0CF4`. Sets the player's expression.
    fn set_expression(&mut self, player: PlayerSlot, expression: i32);
    /// `bs_setState` of another player than the one of the state.
    fn set_player_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_8009DA40`. The next step sound of the hurt state.
    fn play_hurt_step_sound(&mut self, player: PlayerSlot);
    /// `func_800F7B9C`. Delivers an interrupt to a player's state.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_800F452C`. Puts the player at a point.
    fn place(&mut self, player: PlayerSlot, point: &Vec3);
    /// `func_800F911C`. Sets the party's mode.
    fn set_party_mode(&mut self, mode: PartyMode);
    /// `_baduo_entrypoint_7`. Sets the pair's state.
    fn set_duo_state(&mut self, player: PlayerSlot, state: DuoState);
    /// `func_800995B8`. Stores where the hit came from and what kind it was.
    fn set_hit_origin(&mut self, player: PlayerSlot, origin: HitOrigin);
    /// `func_800961AC`. Sets the collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `func_8009BC34`. The fall limits back to their defaults.
    fn reset_fall_limits(&mut self, player: PlayerSlot);
    /// `_batranslate_entrypoint_3`. The root motion's mode.
    fn set_root_motion_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `bafpctrl_entrypoint_14`. The first person's mode.
    fn set_first_person(&mut self, player: PlayerSlot, mode: FirstPersonMode);
    /// `func_80091290`. The torpedo's bubble trail at a point of the model.
    fn bubble_trail(&mut self, player: PlayerSlot, speed: f32, wide: bool, point: i32);
    /// `func_8009DB04`. A sound at a position, with a pitch and a volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_800D5234`. Sets the shared health.
    fn set_shared_health(&mut self, shared: i32);
    /// `func_800A16BC`. Resets the health display.
    fn reset_health_display(&mut self);
    /// `func_8009FBB0`. The air bubbles' emitter of a player at a point.
    fn spawn_player_air_bubbles(
        &mut self,
        player: PlayerSlot,
        point: &Vec3,
        half_size: f32,
    ) -> EmitterId;
    /// `func_800BABB8` with `D_80801770_bskaztorpedo`: the burst of bubbles where the return ends.
    /// The script is the table's words
    /// ([`SoloStateTables::torpedo_rejoin_particles`](super::super::solo_tables::SoloStateTables)).
    fn run_rejoin_script(
        &mut self,
        emitter: EmitterId,
        from: &Vec3,
        to: &Vec3,
        script: &[i32],
    ) -> EmitterId;
    /// `func_800BABB8` with one of the boost's three scripts (`D_808017F4_bskaztorpedo`,
    /// `D_80801824_bskaztorpedo`, `D_80801854_bskaztorpedo`): one burst of the boost. The script is
    /// the words of one row of
    /// [`SoloStateTables::torpedo_boost_particles`](super::super::solo_tables::SoloStateTables).
    fn run_boost_script(&mut self, emitter: EmitterId, point: &Vec3, script: &[i32]) -> EmitterId;
    /// `func_8009E154`. The position of the player's first hit sphere.
    fn hit_sphere_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `_bareact_entrypoint_1` (the reaction table is ROM content). Selects the hit reaction of the
    /// interrupt's kind.
    fn select_hit_reaction(&mut self, player: PlayerSlot, kind: i32);
    /// `_bareact_entrypoint_4`. The reaction's horizontal speed.
    fn hit_reaction_speed(&mut self, player: PlayerSlot) -> f32;
    /// `_baspin_entrypoint_1`. Ends the spin out.
    fn end_spin_out(&mut self, player: PlayerSlot);
    /// `_baspin_entrypoint_2`. Starts the spin out.
    fn start_spin_out(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        turns: i32,
        first_person: i32,
    );
    /// `_baspin_entrypoint_3`. A step of the spin out; its phase.
    fn spin_out_step(&mut self, player: PlayerSlot) -> i32;
}

/// The bound of the torpedo's states: the family's, the ability's world and the narrow services.
pub trait TalonTorpedoBounds: KazooieMovesBounds + TorpedoWorld + TalonTorpedoServices {}

impl<W> TalonTorpedoBounds for W where W: KazooieMovesBounds + TorpedoWorld + TalonTorpedoServices {}

/// Speed as a percentage of the 1500 maximum (`func_80800000_bskaztorpedo`).
#[doc(alias = "func_80800000_bskaztorpedo")]
pub fn speed_percent<W: TalonTorpedoBounds>(world: &W, player: PlayerSlot) -> f32 {
    (world.player(player).physics.speed() * 100.0) / 1500.0
}

/// Whether the end was asked for (word 0 of the scratch).
#[must_use]
pub fn torpedo_end_requested<W: TalonTorpedoBounds>(world: &W, player: PlayerSlot) -> bool {
    scratch_word(world, player, END_REQUESTED) != 0
}

/// Ends the torpedo on request, a B press or when the time is out (`func_80800034_bskaztorpedo`).
#[doc(alias = "func_80800034_bskaztorpedo")]
pub fn check_torpedo_end<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    if torpedo_end_requested(world, player)
        || pressed(world, player, ControllerButton::B)
        || world.torpedo_time_left(player) == 0.0
    {
        set_scratch_word(world, player, END_REQUESTED, 1);
        world.request_regroup();
    }
}

/// The animation's, the yaw's, the turn's and the physics' mode of the swim states
/// (`func_8080009C_bskaztorpedo`).
#[doc(alias = "func_8080009C_bskaztorpedo")]
pub fn set_torpedo_modes<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(0xF),
    );
}

/// The rates of the pitch, the roll and the yaw, which differ in water and in air
/// (`func_808000CC_bskaztorpedo`).
#[doc(alias = "func_808000CC_bskaztorpedo")]
pub fn set_torpedo_rates<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let (pitch, roll, yaw) = if world.in_water(player) {
        ((220.0, 3.5), (120.0, 1.8), (290.0, 5.0))
    } else {
        ((250.0, 2.8), (250.0, 2.8), (350.0, 3.5))
    };
    let block = world.player_mut(player);
    block.pitch.set_rate(pitch.0, pitch.1);
    block.roll.set_rate(roll.0, roll.1);
    block.yaw.set_bounded_speed(yaw.0, yaw.1);
}

/// Steers the yaw and the roll from the stick's x axis (`func_8080016C_bskaztorpedo`).
#[doc(alias = "func_8080016C_bskaztorpedo")]
pub fn steer_yaw_and_roll<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let stick_x = world.player(player).stick.x();
    let delta = world.torpedo_frame_delta();
    world
        .player_mut(player)
        .roll
        .set_ideal(remap_clamped(stick_x, -1.0, 1.0, -45.0, 45.0));
    let turn_speed = if world.in_water(player) { 260.0 } else { 350.0 };
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    block
        .yaw
        .set_ideal((remap_clamped(stick_x, -1.0, 1.0, turn_speed, -turn_speed) * delta) + yaw);
}

/// Steers the pitch from the stick's y axis (`func_8080024C_bskaztorpedo`).
#[doc(alias = "func_8080024C_bskaztorpedo")]
pub fn steer_pitch<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let stick_y = block.stick.y();
    if stick_y < 0.0 {
        block
            .pitch
            .set_ideal(remap_clamped(stick_y, -1.0, 0.0, 275.0, 360.0));
        return;
    }
    block
        .pitch
        .set_ideal(remap_clamped(stick_y, 0.0, 1.0, 0.0, 85.0));
}

/// The thrust, the drag, the mode and the bends of one frame (`func_808002E0_bskaztorpedo`).
#[doc(alias = "func_808002E0_bskaztorpedo")]
pub fn torpedo_thrust<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let in_water = world.in_water(player);
    let thrust = world.player(player).scratch.floats[THRUST];
    let block = world.player_mut(player);
    if in_water {
        block.physics.set_gravity(0.0);
        block.physics.set_terminal_velocity(-4000.0);
        block.physics.thrust.set_drag(0.85);
        block.physics.thrust.set_speed(thrust);
    } else {
        block.physics.set_gravity(-1800.0);
        block.physics.set_terminal_velocity(-4000.0);
        block.physics.thrust.set_drag(0.93);
        block.physics.thrust.set_speed(thrust * 0.05);
    }
    if held(world, player, ControllerButton::A) {
        world.set_torpedo_mode(player, 3);
        world.player_mut(player).scratch.floats[THRUST] = 225.0;
        if world.has_contact(player) {
            world.player_mut(player).scratch.floats[THRUST] *= 0.5;
        }
    } else {
        world.set_torpedo_mode(player, 2);
        world.player_mut(player).scratch.floats[THRUST] = 22.5;
    }
    set_torpedo_rates(world, player);
    let speed = world.player(player).physics.speed();
    world.set_torpedo_spin_rate(player, remap_clamped(speed, 0.0, 1500.0, 300.0, 1200.0));
    let block = world.player_mut(player);
    let ideal_pitch = block.pitch.ideal();
    let pitch_delta = normalize_degrees_signed(ideal_pitch - block.pitch.get());
    let ideal_yaw = block.yaw.ideal();
    let yaw_delta = normalize_degrees_signed(ideal_yaw - block.yaw.get());
    world.set_torpedo_bend_targets(player, pitch_delta * 0.75, yaw_delta * 0.75);
    if in_water {
        let thrust = world.player(player).scratch.floats[THRUST];
        let size = world.rng_mut().next_float_in(5.0, 10.0);
        world.bubble_trail(
            player,
            remap_clamped(thrust, 0.0, 225.0, size, 60.0),
            false,
            0xD,
        );
    }
}

/// The state's leave (`func_80800508_bskaztorpedo`): when the next state is not one of the
/// water's, the torpedo's session ends and the player's blocks get their ordinary values back.
#[doc(alias = "func_80800508_bskaztorpedo")]
pub fn leave_talon_torpedo_session<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .next_has(table, StateTraits::UNDERWATER)
    {
        return;
    }
    world.set_torpedo_pose(player, 0);
    world.set_root_bone(player, 3);
    world.set_collision_mode(player, CollisionMode::SWEEP);
    world.reset_fall_limits(player);
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.pitch.reset_rate();
    block.roll.reset_rate();
    block.stick.pop_zones();
    world.reset_collision_size(player);
    world.player_mut(player).model.set_offset_height(0.0);
    world.leave_talon_torpedo(player);
    world.set_breath_mode(player, 1);
    world.set_egg_option(player, EggOptions::NO_CYCLE, false);
    world.set_first_person_options(player, 4, false);
    world.set_first_person(player, FirstPersonMode(1));
    world.player_mut(player).hit_spheres.restore();
}

/// The state's enter (`func_808005F0_bskaztorpedo`): when the state before is not one of the
/// water's, the torpedo's session starts.
#[doc(alias = "func_808005F0_bskaztorpedo")]
pub fn enter_talon_torpedo_session<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .previous_has(table, StateTraits::UNDERWATER)
    {
        return;
    }
    world.set_torpedo_pose(player, 1);
    world.enter_talon_torpedo(player);
    world.player_mut(player).scratch.floats[THRUST] = 0.0;
    world.set_root_bone(player, 0x6A);
    let block = world.player_mut(player);
    block.physics.set_gravity(0.0);
    block.physics.set_terminal_velocity(-399.99);
    world.set_collision_mode(player, CollisionMode(9));
    let block = world.player_mut(player);
    block.physics.set_approach_rate(2.0);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    world.set_collision_size(player, 70.0, 40.0);
    let block = world.player_mut(player);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 70.0);
    block.hit_spheres.set_radius(1, 0.0);
    block.hit_spheres.set_radius(2, 0.0);
    block.model.set_offset_height(50.0);
    world.set_breath_mode(player, 4);
    set_torpedo_rates(world, player);
    world.set_first_person(player, FirstPersonMode(2));
    world.set_first_person_follows_body(player, 1);
    world.set_first_person_eggs_blocked(player, 1);
    world.set_first_person_options(player, 4, true);
    world.set_push_switches(player, 0, 0);
    world.set_egg_option(player, EggOptions::NO_CYCLE, true);
    let block = world.player_mut(player);
    block.scratch.words[END_REQUESTED] = 0;
    block.scratch.words[FAR_FROM_BANJO] = 0;
}

/// The ability's own update (`func_8080076C_bskaztorpedo`).
#[doc(alias = "func_8080076C_bskaztorpedo")]
pub fn update_torpedo_block<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.update_talon_torpedo(player);
}

/// Banjo's slot, or the panic the original's read of the slot -1 stands for.
fn banjo_slot<W: TalonTorpedoBounds>(world: &mut W, message: &str) -> PlayerSlot {
    world
        .slot_of_transformation(BANJO)
        .unwrap_or_else(|| panic!("{message}"))
}

/// Ends the torpedo on the ground and keeps the flag of the distance to Banjo, with a hysteresis
/// (`func_8080078C_bskaztorpedo`): set beyond 150 units (22500 squared), cleared within 120
/// (14400); clearing it also asks to end.
#[doc(alias = "func_8080078C_bskaztorpedo")]
pub fn track_banjo<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let banjo = world.slot_of_transformation(BANJO);
    if world.is_stable(player) && !world.in_water(player) {
        set_scratch_word(world, player, END_REQUESTED, 1);
    }
    let Some(banjo) = banjo else {
        return;
    };
    let mut banjo_position = world.player_position(banjo);
    let mut position = world.player(player).position();
    banjo_position.y += 50.0;
    position.y += 50.0;
    let distance = distance_squared(&banjo_position, &position);
    if scratch_word(world, player, FAR_FROM_BANJO) != 0 {
        if distance < 14400.0 {
            set_scratch_word(world, player, END_REQUESTED, 1);
            set_scratch_word(world, player, FAR_FROM_BANJO, 0);
        }
    } else if distance > 22500.0 {
        set_scratch_word(world, player, FAR_FROM_BANJO, 1);
    }
}

/// A hit of a kind: the hit's origin is stored and the spin state starts, unless it runs
/// (`func_8080088C_bskaztorpedo`).
#[doc(alias = "func_8080088C_bskaztorpedo")]
pub fn torpedo_hit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot, origin: HitOrigin) {
    world.set_hit_origin(player, origin);
    if world.player_state(player) != KAZOOIE_TORPEDO_SPIN {
        world.set_state(player, KAZOOIE_TORPEDO_SPIN);
        world.player_mut(player).state.set_reply(InterruptReply(2));
    }
}

/// The interrupts of the states of the torpedo (`func_808008D4_bskaztorpedo`).
#[doc(alias = "func_808008D4_bskaztorpedo")]
pub fn torpedo_interrupt<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).state.interrupt().0 {
        0x50 => {
            let banjo = banjo_slot(world, "talon torpedo interrupt: no Banjo");
            world.send_interrupt(banjo, InterruptId(0x71));
            let position = world.player(player).interrupt.position();
            world.place(player, &position);
            world.set_state(player, KAZOOIE_TORPEDO_RETURN);
            world.player_mut(player).state.set_reply(InterruptReply(2));
        }
        0x6F => world.player_mut(player).state.set_reply(InterruptReply(1)),
        0x21 => torpedo_hit(world, player, HitOrigin::Marker),
        0x1F | 0x20 | 0x24 | 0x2D | 0x2E | 0x4E | 0x51 | 0x52 => {
            torpedo_hit(world, player, HitOrigin::Position)
        }
        0x88 => {
            set_scratch_word(world, player, END_REQUESTED, 1);
            world.player_mut(player).state.set_reply(InterruptReply(2));
        }
        _ => world.answer_interrupt(player),
    }
}

/// The boost's interrupts (`func_80800A34_bskaztorpedo`): while the boost's flag is clear the
/// ordinary ones run first; then the hit kinds are answered with 2 and the others go to the
/// ordinary ones once more (the original's double dispatch).
#[doc(alias = "func_80800A34_bskaztorpedo")]
pub fn torpedo_boost_interrupt<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).flags.is_clear(TORPEDO_BOOSTING) {
        torpedo_interrupt(world, player);
    }
    match world.player(player).state.interrupt().0 {
        0x1F | 0x20 | 0x21 | 0x24 | 0x2D | 0x2E | 0x4E | 0x51 | 0x52 => {
            world.player_mut(player).state.set_reply(InterruptReply(2));
        }
        _ => torpedo_interrupt(world, player),
    }
}

/// The start's exit (`func_80800AF0_bskaztorpedo`).
#[doc(alias = "func_80800AF0_bskaztorpedo")]
pub fn talon_torpedo_start_exit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.set_root_motion_mode(player, 1);
    leave_talon_torpedo_session(world, player);
    let block = world.player_mut(player);
    block.scratch.floats[THRUST] = 225.0;
    block.thrust_velocity(225.0);
}

/// The start's enter (`func_80800B34_bskaztorpedo`).
#[doc(alias = "func_80800B34_bskaztorpedo")]
pub fn talon_torpedo_start_enter<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_torpedo_session(world, player);
    let settings = world.animation_settings();
    world.player_mut(player).animation.play_once_smooth_from(
        &settings,
        START_ANIMATION,
        1.5,
        0.2308,
    );
    set_torpedo_modes(world, player);
    let block = world.player_mut(player);
    block.physics.set_target_velocity(None);
    block.physics.set_velocity(None);
    world.set_root_motion_mode(player, 2);
}

/// The start's update (`func_80800BA0_bskaztorpedo`): the swim when the animation reaches 0.9424.
#[doc(alias = "func_80800BA0_bskaztorpedo")]
pub fn talon_torpedo_start_update<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.9424) {
        next = KAZOOIE_TORPEDO;
    }
    world.set_state(player, next);
}

/// The start's state table (`D_80801730_bskaztorpedo`, `bskaztorpedo_entrypoint_0`).
#[doc(alias = "bskaztorpedo_entrypoint_0")]
#[must_use]
pub fn talon_torpedo_start_hook<W: TalonTorpedoBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_start_exit::<W>,
        talon_torpedo_start_enter::<W>,
        talon_torpedo_start_update::<W>,
        torpedo_interrupt::<W>,
    )
}

/// The swim's exit (`func_80800BF8_bskaztorpedo`).
#[doc(alias = "func_80800BF8_bskaztorpedo")]
pub fn talon_torpedo_exit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_blink_sequence(player);
    leave_talon_torpedo_session(world, player);
}

/// The swim's enter (`func_80800C20_bskaztorpedo`).
#[doc(alias = "func_80800C20_bskaztorpedo")]
pub fn talon_torpedo_enter<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_torpedo_session(world, player);
    set_torpedo_modes(world, player);
    let settings = world.animation_settings();
    let animation = &mut world.player_mut(player).animation;
    animation.play_loop_smooth(&settings, SWIM_ANIMATION, 1.0);
    animation.set_duration_range(0.3, 10.0);
    animation.set_speed_range(150.0, 1500.0, 1.0, 0.3);
    animation.set_update_mode(PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED);
    world.start_blink_sequence(player, BlinkSequence::IDLE);
}

/// The swim's update (`func_80800CAC_bskaztorpedo`): the boost above 48 percent of the top speed.
#[doc(alias = "func_80800CAC_bskaztorpedo")]
pub fn talon_torpedo_update<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_torpedo_block(world, player);
    track_banjo(world, player);
    steer_yaw_and_roll(world, player);
    steer_pitch(world, player);
    torpedo_thrust(world, player);
    check_torpedo_end(world, player);
    if speed_percent(world, player) > 48.0 {
        next = KAZOOIE_TORPEDO_BOOST;
    }
    world.set_state(player, next);
}

/// The swim's state table (`D_80801740_bskaztorpedo`, `bskaztorpedo_entrypoint_1`).
#[doc(alias = "bskaztorpedo_entrypoint_1")]
#[must_use]
pub fn talon_torpedo_hook<W: TalonTorpedoBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_exit::<W>,
        talon_torpedo_enter::<W>,
        talon_torpedo_update::<W>,
        torpedo_interrupt::<W>,
    )
}

/// The rest wrapper's exit (`func_80800D48_bskaztorpedo`).
#[doc(alias = "func_80800D48_bskaztorpedo")]
pub fn talon_torpedo_rest_exit<W: TalonTorpedoBounds + RestBounds>(
    world: &mut W,
    player: PlayerSlot,
) {
    leave_rest(world, player);
    leave_talon_torpedo_session(world, player);
}

/// The rest wrapper's enter (`func_80800D70_bskaztorpedo`).
#[doc(alias = "func_80800D70_bskaztorpedo")]
pub fn talon_torpedo_rest_enter<W: TalonTorpedoBounds + RestBounds>(
    world: &mut W,
    player: PlayerSlot,
) {
    enter_talon_torpedo_session(world, player);
    enter_rest(world, player);
    world.player_mut(player).physics.set_velocity(None);
}

/// The rest wrapper's update (`func_80800DA4_bskaztorpedo`): the swim when the rest is over.
#[doc(alias = "func_80800DA4_bskaztorpedo")]
pub fn talon_torpedo_rest_update<W: TalonTorpedoBounds + RestBounds>(
    world: &mut W,
    player: PlayerSlot,
) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = KAZOOIE_TORPEDO;
    }
    update_torpedo_block(world, player);
    track_banjo(world, player);
    <W as KazooieServices>::set_state(world, player, next);
}

/// The rest wrapper's state table (`D_80801750_bskaztorpedo`, `bskaztorpedo_entrypoint_2`).
#[doc(alias = "bskaztorpedo_entrypoint_2")]
#[must_use]
pub fn talon_torpedo_rest_hook<W: TalonTorpedoBounds + RestBounds>(
    script: StateScript,
) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_rest_exit::<W>,
        talon_torpedo_rest_enter::<W>,
        talon_torpedo_rest_update::<W>,
        torpedo_interrupt::<W>,
    )
}

/// The drone wrapper's exit (`func_80800E04_bskaztorpedo`).
#[doc(alias = "func_80800E04_bskaztorpedo")]
pub fn talon_torpedo_drone_exit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_talon_torpedo_session(world, player);
}

/// The drone wrapper's enter (`func_80800E2C_bskaztorpedo`).
#[doc(alias = "func_80800E2C_bskaztorpedo")]
pub fn talon_torpedo_drone_enter<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_torpedo_session(world, player);
    world.drone_enter(player);
}

/// The drone wrapper's update (`func_80800E54_bskaztorpedo`).
#[doc(alias = "func_80800E54_bskaztorpedo")]
pub fn talon_torpedo_drone_update<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    update_torpedo_block(world, player);
    torpedo_thrust(world, player);
    world.drone_update(player);
}

/// The drone wrapper's state table (`D_80801760_bskaztorpedo`, `bskaztorpedo_entrypoint_3`).
#[doc(alias = "bskaztorpedo_entrypoint_3")]
#[must_use]
pub fn talon_torpedo_drone_hook<W: TalonTorpedoBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_drone_exit::<W>,
        talon_torpedo_drone_enter::<W>,
        talon_torpedo_drone_update::<W>,
        torpedo_interrupt::<W>,
    )
}

/// Sets the goto's destination 50 above Banjo (`func_80800E98_bskaztorpedo`).
#[doc(alias = "func_80800E98_bskaztorpedo")]
pub fn aim_at_banjo<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let banjo = banjo_slot(world, "talon torpedo return: no Banjo");
    let mut point = world.player_position(banjo);
    point.y += 50.0;
    world
        .player_mut(player)
        .physics
        .goto
        .set_destination(&point);
}

/// The return's exit (`func_80800EE8_bskaztorpedo`).
#[doc(alias = "func_80800EE8_bskaztorpedo")]
pub fn talon_torpedo_return_exit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    leave_talon_torpedo_session(world, player);
}

/// The return's enter (`func_80800F08_bskaztorpedo`).
#[doc(alias = "func_80800F08_bskaztorpedo")]
pub fn talon_torpedo_return_enter<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_torpedo_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, RETURN_ANIMATION, 0.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(0),
    );
    world.set_collision_mode(player, CollisionMode(6));
    let goto = &mut world.player_mut(player).physics.goto;
    goto.reset();
    goto.set_duration(0.6);
    aim_at_banjo(world, player);
    start_goto(world, player);
    world.set_push_switches(player, 0, 0);
    world.set_first_person(player, FirstPersonMode(1));
    world.player_mut(player).scratch.floats[RETURN_SPIN] = 0.0;
}

/// The return's update (`func_80800FB4_bskaztorpedo`): flies to Banjo, spinning, and rejoins him
/// on arrival.
#[doc(alias = "func_80800FB4_bskaztorpedo")]
pub fn talon_torpedo_return_update<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    aim_at_banjo(world, player);
    let overrides = world.torpedo_bone_overrides(player);
    world.torpedo_set_bone_weight(overrides, 1.0);
    let spin = world.player(player).scratch.floats[RETURN_SPIN];
    world.torpedo_add_bone_rotation(overrides, 0x6A, 1.0, Vec3::new(0.0, 0.0, spin));
    if world.player(player).animation.is_at(0.0001) || world.player(player).animation.is_at(0.5) {
        world.play_voice_with_volume(player, 0x3FF, 1.0, 0x3E80);
    }
    let delta = world.torpedo_frame_delta();
    world.player_mut(player).scratch.floats[RETURN_SPIN] += 1200.0 * delta;
    world.bubble_trail(player, 40.0, false, 0xD);
    if world.player(player).physics.goto.arrived() {
        rejoin_banjo(world, player);
    }
}

/// The end of the return (the second half of `func_80800FB4_bskaztorpedo`): the burst of bubbles,
/// the party back to its mode, Banjo's state, the sound, and Banjo goes on from the backpack.
pub(super) fn rejoin_banjo<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position();
    let below = Vec3::new(position.x, position.y - 50.0, position.z);
    let emitter = world.spawn_player_air_bubbles(player, &position, 80.0);
    let script = world.solo_state_tables().torpedo_rejoin_particles;
    world.run_rejoin_script(emitter, &position, &below, &script);
    world.mark_leaving(player);
    world.set_party_mode(PartyMode(1));
    let banjo = banjo_slot(world, "talon torpedo return: no Banjo");
    let banjo = world.get_player(banjo);
    world.set_duo_state(banjo, DuoState(1));
    world.set_transformation(banjo, 1);
    world.set_rejoined(banjo, 1);
    world.set_shared_health(0);
    world.reset_health_display();
    world.play_sound(player, 0x45A5, 1.0, 0x55F0);
    if world.player_state(banjo) == BANJO_BACKPACK_STATE {
        world.set_player_state(banjo, BANJO_AFTER_REJOIN);
        return;
    }
    world.set_expression(banjo, 1);
}

/// The return's state table (`D_808017E4_bskaztorpedo`, `bskaztorpedo_entrypoint_4`); its
/// interrupt hook is the deferring answer.
#[doc(alias = "bskaztorpedo_entrypoint_4")]
#[must_use]
pub fn talon_torpedo_return_hook<W: TalonTorpedoBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_return_exit::<W>,
        talon_torpedo_return_enter::<W>,
        talon_torpedo_return_update::<W>,
        <W as StateAnswers>::answer_interrupt_later,
    )
}

/// The boost's three bursts of particles at the first hit sphere (`func_808011A4_bskaztorpedo`).
#[doc(alias = "func_808011A4_bskaztorpedo")]
pub fn boost_particles<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let point = world.hit_sphere_position(player);
    let emitter = world.slot_emitter(0x24);
    let scripts = world.solo_state_tables().torpedo_boost_particles;
    let emitter = world.run_boost_script(emitter, &point, &scripts[0]);
    let emitter = world.run_boost_script(emitter, &point, &scripts[1]);
    world.run_boost_script(emitter, &point, &scripts[2]);
}

/// The boost's exit (`func_8080123C_bskaztorpedo`).
#[doc(alias = "func_8080123C_bskaztorpedo")]
pub fn talon_torpedo_boost_exit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).flags.clear(TORPEDO_BOOSTING);
    leave_talon_torpedo_session(world, player);
}

/// The boost's enter (`func_80801268_bskaztorpedo`).
#[doc(alias = "func_80801268_bskaztorpedo")]
pub fn talon_torpedo_boost_enter<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_torpedo_session(world, player);
    let settings = world.animation_settings();
    let animation = &mut world.player_mut(player).animation;
    animation.play_once_smooth_from(&settings, SWIM_ANIMATION, 0.3, 0.5);
    animation
        .controller_mut()
        .set_playback_type(PlaybackType::Stopped);
    set_torpedo_modes(world, player);
    let block = world.player_mut(player);
    block.flags.set(TORPEDO_BOOSTING);
    block.scratch.floats[BOOST_SPARE] = 0.0;
}

/// The boost's update (`func_808012DC_bskaztorpedo`): back to the swim below 43 percent.
#[doc(alias = "func_808012DC_bskaztorpedo")]
pub fn talon_torpedo_boost_update<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_torpedo_block(world, player);
    track_banjo(world, player);
    steer_yaw_and_roll(world, player);
    steer_pitch(world, player);
    torpedo_thrust(world, player);
    boost_particles(world, player);
    check_torpedo_end(world, player);
    if speed_percent(world, player) < 43.0 {
        next = KAZOOIE_TORPEDO;
    }
    world.set_state(player, next);
}

/// The boost's state table (`D_80801884_bskaztorpedo`, `bskaztorpedo_entrypoint_5`).
#[doc(alias = "bskaztorpedo_entrypoint_5")]
#[must_use]
pub fn talon_torpedo_boost_hook<W: TalonTorpedoBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_boost_exit::<W>,
        talon_torpedo_boost_enter::<W>,
        talon_torpedo_boost_update::<W>,
        torpedo_boost_interrupt::<W>,
    )
}

/// The spin's exit (`func_80801380_bskaztorpedo`).
#[doc(alias = "func_80801380_bskaztorpedo")]
pub fn talon_torpedo_spin_exit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.end_spin_out(player);
    world.set_torpedo_mode(player, 2);
    leave_talon_torpedo_session(world, player);
}

/// The spin's enter (`func_808013B4_bskaztorpedo`).
#[doc(alias = "func_808013B4_bskaztorpedo")]
pub fn talon_torpedo_spin_enter<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_torpedo_session(world, player);
    world.set_torpedo_mode(player, 4);
    world.start_spin_out(player, SPIN_ANIMATION, 1.8, 0, 1);
}

/// The spin's update (`func_80801400_bskaztorpedo`): when the spin ends, the rest if the player is
/// locked, else the swim.
#[doc(alias = "func_80801400_bskaztorpedo")]
pub fn talon_torpedo_spin_update<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.bubble_trail(player, 80.0, true, 0xD);
    if world.spin_out_step(player) == 2 {
        if world.player(player).is_locked() {
            next = KAZOOIE_TORPEDO_REST;
        } else {
            next = KAZOOIE_TORPEDO;
        }
    }
    world.set_state(player, next);
}

/// The spin's state table (`D_80801894_bskaztorpedo`, `bskaztorpedo_entrypoint_6`).
#[doc(alias = "bskaztorpedo_entrypoint_6")]
#[must_use]
pub fn talon_torpedo_spin_hook<W: TalonTorpedoBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_spin_exit::<W>,
        talon_torpedo_spin_enter::<W>,
        talon_torpedo_spin_update::<W>,
        torpedo_interrupt::<W>,
    )
}

/// The hurt's exit (`func_80801484_bskaztorpedo`).
#[doc(alias = "func_80801484_bskaztorpedo")]
pub fn talon_torpedo_hurt_exit<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    world.make_invulnerable_briefly(player);
    world.enable_marker_collision(player);
    world.open_eyes(player);
    let block = world.player_mut(player);
    let yaw = block.model.drawn_yaw();
    block.yaw.set_ideal(yaw);
    block.yaw.apply_ideal();
    block.set_model_facing(1);
    world.set_torpedo_mode(player, 2);
    leave_talon_torpedo_session(world, player);
}

/// The hurt's enter (`func_808014F8_bskaztorpedo`): thrown away from where the hit came from.
#[doc(alias = "func_808014F8_bskaztorpedo")]
pub fn talon_torpedo_hurt_enter<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_torpedo_session(world, player);
    world.set_torpedo_mode(player, 4);
    let kind = world.player(player).interrupt.word(0);
    world.select_hit_reaction(player, kind);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, SPIN_ANIMATION, 1.1);
    world.play_hurt_step_sound(player);
    let position = world.player(player).position();
    let origin = world.player(player).common.hit_origin();
    let yaw = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    let block = world.player_mut(player);
    block.yaw.set_ideal(yaw);
    block.yaw.apply_ideal();
    block.roll.set_ideal(0.0);
    block.pitch.set_ideal(0.0);
    let speed = world.hit_reaction_speed(player);
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_speed(speed);
    physics.set_target_yaw(yaw);
    let target = physics.target_speed();
    physics.set_horizontal_velocity(yaw, target);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    world.disable_marker_collision(player);
    world.close_eyes(player);
}

/// The hurt's update (`func_80801614_bskaztorpedo`): the swim when the animation is over.
#[doc(alias = "func_80801614_bskaztorpedo")]
pub fn talon_torpedo_hurt_update<W: TalonTorpedoBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.bubble_trail(player, 80.0, true, 0xD);
    if world.player(player).animation.is_at(0.5) {
        world.open_eyes(player);
    }
    if world.player(player).animation.is_stopped() {
        next = KAZOOIE_TORPEDO;
    }
    world.set_state(player, next);
}

/// The hurt's state table (`D_808018A4_bskaztorpedo`, `bskaztorpedo_entrypoint_7`).
#[doc(alias = "bskaztorpedo_entrypoint_7")]
#[must_use]
pub fn talon_torpedo_hurt_hook<W: TalonTorpedoBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        talon_torpedo_hurt_exit::<W>,
        talon_torpedo_hurt_enter::<W>,
        talon_torpedo_hurt_update::<W>,
        torpedo_interrupt::<W>,
    )
}
