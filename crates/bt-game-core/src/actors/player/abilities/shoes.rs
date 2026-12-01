//! The shoes (`Shoes`) and the claw clamber boots' wall walk.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/shoes.md` fills it in. Step K0-c ported
//! [`Shoes::mode`] (`bashoes_entrypoint_1`) and [`Shoes::set_time`] (`bashoes_entrypoint_12`);
//! the rest of 4c's `g6/shoes` ports the other level-1 methods, the shoes' lifecycle and update
//! ([`set_shoes`] and its private steps, [`update_shoes`], [`init_shoes`], [`free_shoes`],
//! [`leave_shoes_state`], [`enter_shoes_state`]), the five particle puffs and the wall walk of the
//! claw clamber boots (`overlays/ba/shoessuck.c`: [`wall_normal`], [`clamber_exit_point`],
//! [`enter_wall_walk`], [`leave_wall_walk`], [`update_wall_walk`], [`attach_to_clamber`]).
//!
//! # Equivalence decisions
//!
//! - **The world's side of every function is a narrow trait,** one method per callee of the
//!   original ([`ShoesWorld`], [`ZoneMusic`], [`PuffWorld`], [`ClamberWorld`]). Where a wide
//!   trait of the game answers the callee, a blanket impl forwards to it ([`ShoesWorld`],
//!   [`PuffWorld`]); [`ZoneMusic`] and [`ClamberWorld`] have no wide trait on main (the
//!   music layer's zone state, the cube searches and the path queries of 4d's `GridWorld`), so
//!   the world implements them. The oracle's world implements the narrow traits.
//! - **The ROM tables** (the overlay's particle records, the eight wall probes and the clamber
//!   markers' ids) are handed out by [`ShoesScripts`] and [`ClamberWorld::clamber_probes`]; no table
//!   is in the repository.
//! - **The hooks** are function pointers of the world's type, as in the original (4d's states
//!   store them); a change hook runs last in [`set_shoes`], an update hook first in
//!   [`update_shoes`].
//! - **Without `return`:** `func_808000D4_bashoes`, `func_80800128_bashoes`,
//!   `bashoes_entrypoint_6`, `_8`, `_11`, `_16` to `_20` and `bashoessuck_entrypoint_1` are
//!   declared with a result and have no `return`; no caller reads it, the port returns nothing
//!   (the exit point of `bashoessuck_entrypoint_1` is the buffer the caller hands in).

use crate::actors::framework::props::NodePropRef;
use crate::actors::framework::world::{MusicWorld, ParticleScriptRef, ParticleWorld};
use crate::actors::player::OptionalComponent;
use crate::actors::player::PlayerFlagId;
use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateTimerId;
use crate::actors::player::PlayersState;
use crate::actors::player::ShoesMode;
use crate::actors::player::StateTraits;
use crate::actors::player::TransformationId;
use crate::actors::player::api::main_player::main_player_yaw;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::effects::PlayerEffectsWorld;
use crate::actors::player::effects::timer_alarm::{AlarmBounds, free_alarm, new_alarm};
use crate::actors::player::lifecycle::handover::Arrival;
use crate::actors::player::party::PartyWorld;
use crate::subsystems::paths::PathId;
use crate::world::manager::{ManagerState, ManagerWorld, MapOptions, map_has};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::{
    signed_angle_difference, sine_between, yaw_of_xz_vector, yaw_towards_point,
};
use bt_core::math::scalar::{abs_f32, remap_clamped};
use bt_core::math::trig::arcsin_degrees;
use bt_core::math::vec3::{
    Vec3, cross, distance_squared, distance_xz, dot, length_squared, rotate_y, scale_into,
    set_xz_direction_keep_y, subtract,
};
use bt_render::particles::manager::EmitterId;

/// The flag that is set while the player touches the turbo trainers' pad (`0x10`), the claw
/// clamber boots' (`0x37`) and the springy step shoes' (`0x38`).
const TURBO_FLAG: PlayerFlagId = PlayerFlagId::TOUCHING_TURBO_TRAINERS;
const CLAMBER_FLAG: PlayerFlagId = PlayerFlagId(0x37);
const SPRINGY_FLAG: PlayerFlagId = PlayerFlagId(0x38);
/// The sound track the turbo trainers play when the map has the option (`func_800FC660(0x2B)`).
const TURBO_TRACK: i32 = 0x2B;
/// The voice sound of the run-out: Kazooie's, and the other's (`func_8009DE38`).
const KAZOOIE_RUN_OUT_SOUND: i32 = 0x459D;
const OTHER_RUN_OUT_SOUND: i32 = 0x3EB;

/// What the shoes' lifecycle and update ask of the world, one method per callee of the original.
/// The wide traits of the game answer them (blanket impl below); a world of the oracle implements
/// this narrow trait without them.
pub trait ShoesWorld: PlayersState {
    /// `_baalarm_new`. Gives the player an alarm source.
    fn shoes_new_alarm(&mut self, player: PlayerSlot);
    /// `_baalarm_free`. Gives the alarm's source back.
    fn shoes_free_alarm(&mut self, player: PlayerSlot);
    /// `_baalarm_entrypoint_3`. The beeps of a countdown between two times.
    fn shoes_alarm_beep(&mut self, player: PlayerSlot, previous: f32, time: f32);
    /// `func_8009DE38`. A sound on the player's voice source.
    fn shoes_play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_800FC660`. Starts a music track with its own volume.
    fn shoes_start_track(&mut self, track: i32);
    /// `func_800EA068(0x800)`. Whether the map's record has the option that mutes the shoes'
    /// music.
    fn shoes_music_off(&mut self) -> bool;
    /// `func_8008DAA8`. Whether the player is the main player (in the level 0x1B every player is).
    fn shoes_player_is_controlled(&mut self, player: PlayerSlot) -> bool;
    /// `func_800D9078`. Counts a timer down by the frame's time.
    fn shoes_step_timer(&mut self, timer: &mut f32);
}

/// The map option that turns the worn shoes' own music off (`func_800EA068(0x800)`).
const MAP_OPTION_SHOES_MUSIC_OFF: MapOptions = MapOptions(0x800);

impl<W> ShoesWorld for W
where
    W: PlayersState
        + AlarmBounds
        + PlayerEffectsWorld
        + MusicWorld
        + ManagerState
        + ManagerWorld
        + PartyWorld,
{
    fn shoes_new_alarm(&mut self, player: PlayerSlot) {
        new_alarm(self, player);
    }
    fn shoes_free_alarm(&mut self, player: PlayerSlot) {
        free_alarm(self, player);
    }
    fn shoes_alarm_beep(&mut self, player: PlayerSlot, previous: f32, time: f32) {
        PlayerEffectsWorld::alarm_beep(self, player, previous, time);
    }
    fn shoes_play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32) {
        PlayerEffectsWorld::play_voice(self, player, sound, pitch);
    }
    fn shoes_start_track(&mut self, track: i32) {
        MusicWorld::start_track(self, track);
    }
    fn shoes_music_off(&mut self) -> bool {
        map_has(self, MAP_OPTION_SHOES_MUSIC_OFF)
    }
    fn shoes_player_is_controlled(&mut self, player: PlayerSlot) -> bool {
        PartyWorld::is_controlled(self, player)
    }
    fn shoes_step_timer(&mut self, timer: &mut f32) {
        let frame = *self.frame_time();
        frame.step_timer(timer);
    }
}

/// The zone state of the music layer (`func_800C77DC`), which no wide world trait carries: the
/// shoes' music. A world of the production answers it with `bt_audio::music::Music::set_zone_state`.
pub trait ZoneMusic {
    /// `func_800C77DC`. Switches the music layer's zone state (1 is the plain state).
    fn set_zone_music_state(&mut self, state: i32);
}

/// `ShoesBounds`: what the shoes' lifecycle functions ask of the world.
pub trait ShoesBounds: ShoesWorld + ZoneMusic {}
impl<W: ShoesWorld + ZoneMusic> ShoesBounds for W {}

/// The overlay's particle records the shoes run (ROM content, by reference).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShoesScript {
    /// `D_80800AD0_bashoes`: the small spring puff.
    SpringSmall,
    /// `D_80800B4C_bashoes`: the large spring puff.
    SpringLarge,
    /// `D_80800B90_bashoes`: a foot's puff.
    Foot,
    /// `D_80800BD4_bashoes`: the turbo trainers' dust.
    TurboDust,
}

/// The shoes' ROM tables, by reference: the world loads the overlay's content.
pub trait ShoesScripts {
    /// The overlay's record of a particle script.
    fn shoes_script(&mut self, script: ShoesScript) -> ParticleScriptRef;
}

/// What the shoes' particle puffs ask of the world, one method per callee of the original.
pub trait PuffWorld: PlayersState {
    /// `func_800B53A4`. A new emitter with room for `capacity` particles.
    fn puff_add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BABB8(emitter, position, position, 1.0, record)`. Runs the script at a point
    /// (both the position and the point of the original are `position`).
    fn puff_run_script(&mut self, emitter: EmitterId, position: &Vec3, script: ShoesScript);
    /// `func_800BBCB8(position, 0, 1.0, 1, record)`. One burst of a script at a point.
    fn puff_burst(&mut self, position: &Vec3, script: ShoesScript);
    /// `func_80092E08` (9), `func_80092E2C` (10). A point of the player's model.
    fn puff_model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3;
    /// `func_80090010`. The main player's yaw.
    fn puff_main_yaw(&mut self) -> f32;
}

impl<W: PlayersState + ParticleWorld + AppearanceWorld + ShoesScripts> PuffWorld for W {
    fn puff_add_emitter(&mut self, capacity: i32) -> EmitterId {
        self.add_emitter(capacity)
    }
    fn puff_run_script(&mut self, emitter: EmitterId, position: &Vec3, script: ShoesScript) {
        let script = self.shoes_script(script);
        self.run_particle_script(emitter, Some(position), Some(position), 1.0, script);
    }
    fn puff_burst(&mut self, position: &Vec3, script: ShoesScript) {
        let script = self.shoes_script(script);
        self.create_from_script(position, None, 1.0, 1, script);
    }
    fn puff_model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3 {
        self.model_point(player, point)
    }
    fn puff_main_yaw(&mut self) -> f32 {
        main_player_yaw(self)
    }
}

/// A path's spline as the wall walk's queries take it (`func_800D7520`'s answer).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClamberSpline(pub u32);

/// What the wall walk asks of the world, one method per callee of the original (no wide trait of
/// the game carries them yet: the cube searches and the path queries are 4d's `GridWorld`, the
/// ROM tables are the overlay's content). The world implements the trait.
pub trait ClamberWorld: PlayersState {
    /// `D_80800740_bashoessuck`: the eight probes, each a start and an end relative to the
    /// player's position (ROM content).
    fn clamber_probes(&mut self) -> [[Vec3; 2]; 8];
    /// `D_80800800_bashoessuck`: the ids of the props a clamber can start from (ROM content; the
    /// original's list ends with -1).
    fn clamber_marker_ids(&mut self) -> Vec<i32>;
    /// `func_800C6A7C`. The first hit of a segment from `start` to `end` (which moves to the
    /// hit) with the surfaces `skip` skipped; the hit's normal.
    fn clamber_probe_hit(
        &mut self,
        start: &Vec3,
        end: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> bool;
    /// `_gccubesearch_entrypoint_1`. The first node prop with an id, in the cubes around a
    /// position first.
    fn first_prop_with_id_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_5`. The node prop with one of the ids that is nearest to a
    /// position, over all cubes.
    fn nearest_prop_with_ids(&mut self, ids: &[i32], position: &Vec3) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`. The position of a prop, as floats.
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;
    /// The prop's id (the halfword at +8 of the node).
    fn prop_id(&mut self, prop: NodePropRef) -> i32;
    /// `_glsplinefind_entrypoint_3`. The path with a node exactly at a position.
    fn find_path_with_node_at(&mut self, position: &Vec3) -> PathId;
    /// `func_800D7520`. The spline of a path.
    fn clamber_spline(&mut self, path: PathId) -> ClamberSpline;
    /// `func_800C82CC`. The parameter of the spline's point nearest to a point.
    fn nearest_path_parameter(&mut self, spline: ClamberSpline, point: &Vec3) -> f32;
    /// `func_800C7A68`. The point of a spline at a parameter.
    fn clamber_path_position(&mut self, spline: ClamberSpline, parameter: f32) -> Vec3;
    /// `_bamovespline_entrypoint_0`. The direction of the path the player moves along.
    fn clamber_path_tangent(&mut self, player: PlayerSlot) -> Vec3;
    /// `_bamovespline_entrypoint_4`. Whether the player's movement follows its path.
    fn clamber_on_path(&mut self, player: PlayerSlot) -> bool;
    /// `_bamovespline_entrypoint_7`, `_9`. Puts the player on a path and, with a parameter, at it.
    fn clamber_enter_path(&mut self, player: PlayerSlot, path: PathId, parameter: Option<f32>);
    /// `func_800961AC`. Sets the player's collision mode.
    fn clamber_set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `baphysics_set_type`. Sets the player's physics mode.
    fn clamber_set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
}

/// U2 T1. +0x10C (0x18 bytes).
pub struct Shoes<W> {
    pub time: f32,
    pub mode: ShoesMode,
    pub alarm_muted: u8,
    pub on_change: Option<fn(&mut W, PlayerSlot, ShoesMode, ShoesMode)>,
    pub on_update: Option<fn(&mut W, PlayerSlot, ShoesMode)>,
    pub clamber_kind: u8,
    pub grip: f32,
}

impl<W> Shoes<W> {
    /// The shoes' mode (1 none, 2 available, 3 to 5 worn).
    #[must_use]
    #[doc(alias = "bashoes_entrypoint_1")]
    pub fn mode(&self) -> ShoesMode {
        self.mode
    }

    /// Sets the time the worn shoes have left.
    #[doc(alias = "bashoes_entrypoint_12")]
    pub fn set_time(&mut self, time: f32) {
        self.time = time;
    }

    /// The kind of the claw clamber boots' wall (1 or 2 once the player clambers; 0 before).
    #[must_use]
    #[doc(alias = "bashoes_entrypoint_2")]
    pub fn clamber_kind(&self) -> u8 {
        self.clamber_kind
    }

    /// Whether the claw clamber boots hold on a wall (the grip is above 0).
    #[must_use]
    #[doc(alias = "bashoes_entrypoint_9")]
    pub fn has_grip(&self) -> bool {
        self.grip > 0.0
    }

    /// Mutes the countdown's beeps and the shoes' run-out (the byte is stored as it comes).
    #[doc(alias = "bashoes_entrypoint_5")]
    pub fn set_alarm_muted(&mut self, muted: u8) {
        self.alarm_muted = muted;
    }

    /// Sets the hook that hears of every change of mode (old, new).
    #[doc(alias = "bashoes_entrypoint_7")]
    pub fn set_on_change(&mut self, hook: Option<fn(&mut W, PlayerSlot, ShoesMode, ShoesMode)>) {
        self.on_change = hook;
    }

    /// Sets the hook that the shoes' update calls first, with the mode.
    #[doc(alias = "bashoes_entrypoint_8")]
    pub fn set_on_update(&mut self, hook: Option<fn(&mut W, PlayerSlot, ShoesMode)>) {
        self.on_update = hook;
    }

    /// Sets the claw clamber boots' grip on the wall.
    #[doc(alias = "bashoes_entrypoint_10")]
    pub fn set_grip(&mut self, grip: f32) {
        self.grip = grip;
    }

    /// Sets the kind of the wall the boots clamber on.
    #[doc(alias = "bashoes_entrypoint_11")]
    pub fn set_clamber_kind(&mut self, kind: u8) {
        self.clamber_kind = kind;
    }
}

/// Starts the worn shoes' timer and picks the music of the mode (`func_80800020_bashoes`): with
/// the map's option the turbo trainers play their own track and the other shoes keep the music,
/// without it the zone state of the mode (3, 6 and 5 for the modes 3, 4 and 5).
#[doc(alias = "func_80800020_bashoes")]
fn start_worn_music<W: ShoesBounds>(world: &mut W, player: PlayerSlot) {
    let time = world.player(player).shoes.time;
    world
        .player_mut(player)
        .state_timers
        .set(PlayerStateTimerId::TURBO_TRAINERS, time);
    let mode = world.player(player).shoes.mode;
    if world.shoes_music_off() {
        if mode == ShoesMode::TURBO_TRAINERS {
            world.shoes_start_track(TURBO_TRACK);
        }
    } else {
        match mode {
            ShoesMode::TURBO_TRAINERS => world.set_zone_music_state(3),
            ShoesMode::CLAW_CLAMBER_BOOTS => world.set_zone_music_state(6),
            ShoesMode::SPRINGY_STEP_SHOES => world.set_zone_music_state(5),
            _ => {}
        }
    }
}

/// Ends the old mode's worn shoes (`func_808000D4_bashoes`; the original is declared `int` and
/// has no `return`): the alarm is freed and the feet get their model 1; when the new mode is not
/// 0 the music goes back to the plain state and the timer to 0.
#[doc(alias = "func_808000D4_bashoes")]
fn take_off<W: ShoesBounds>(world: &mut W, player: PlayerSlot, new_mode: ShoesMode) {
    world.shoes_free_alarm(player);
    world.player_mut(player).appearance.set_feet(1);
    if new_mode != ShoesMode::UNSET {
        world.set_zone_music_state(1);
        world
            .player_mut(player)
            .state_timers
            .set(PlayerStateTimerId::TURBO_TRAINERS, 0.0);
    }
}

/// Starts the new mode's worn shoes (`func_80800128_bashoes`; `int` without `return`): a new
/// alarm, the mode's flag cleared, the feet's model; when the old mode was not 0 the timer and
/// the music start as well.
#[doc(alias = "func_80800128_bashoes")]
fn put_on<W: ShoesBounds>(
    world: &mut W,
    player: PlayerSlot,
    flag: PlayerFlagId,
    feet_model: i32,
    old_mode: ShoesMode,
) {
    world.shoes_new_alarm(player);
    world.player_mut(player).flags.clear(flag);
    world.player_mut(player).appearance.set_feet(feet_model);
    if old_mode != ShoesMode::UNSET {
        start_worn_music(world, player);
    }
}

/// One step of the worn shoes (`func_80800180_bashoes`): unless the alarm is muted, the beeps of
/// the countdown and, once, the run-out sound (the time just reached 0, the flag 0x14 clear:
/// Kazooie's sound for Kazooie, the other for anyone else); when the mode's flag is set it is
/// cleared and the shoes start again (a second store of the timer, as the original); when the
/// timer is done and the alarm not muted the shoes become available again.
#[doc(alias = "func_80800180_bashoes")]
fn update_worn<W: ShoesBounds>(world: &mut W, player: PlayerSlot, flag: PlayerFlagId) {
    let timers = &world.player(player).state_timers;
    let previous = timers.previous(PlayerStateTimerId::TURBO_TRAINERS);
    let time = timers.get(PlayerStateTimerId::TURBO_TRAINERS);
    if world.player(player).shoes.alarm_muted == 0 {
        world.shoes_alarm_beep(player, previous, time);
        if time == 0.0
            && previous != time
            && world
                .player(player)
                .flags
                .is_clear(PlayerFlagId::LOSE_BOGGY_RACE)
        {
            let sound = if world.player(player).common.transformation() == TransformationId::KAZOOIE
            {
                KAZOOIE_RUN_OUT_SOUND
            } else {
                OTHER_RUN_OUT_SOUND
            };
            world.shoes_play_voice(player, sound, 1.0);
        }
    }
    if world.player(player).flags.get(flag) != 0 {
        world.player_mut(player).flags.clear(flag);
        start_worn_music(world, player);
        let time = world.player(player).shoes.time;
        world
            .player_mut(player)
            .state_timers
            .set(PlayerStateTimerId::TURBO_TRAINERS, time);
    }
    if world
        .player(player)
        .state_timers
        .is_done(PlayerStateTimerId::TURBO_TRAINERS)
        && world.player(player).shoes.alarm_muted == 0
    {
        set_shoes(world, player, ShoesMode::AVAILABLE);
    }
}

/// Changes the shoes' mode (`bashoes_entrypoint_6`, `set_shoes`; the original is declared `int`
/// and has no `return`): the end of the old worn mode (3 to 5), the mode stored, the shoes'
/// component switched off for 1 and on for 2 to 5, the start of the new worn mode (flags 0x10,
/// 0x37 and 0x38, feet models 2, 3 and 4), then the change hook with the old and the new mode.
/// Modes outside 1 to 5 are stored and nothing else happens.
#[doc(alias = "bashoes_entrypoint_6")]
pub fn set_shoes<W: ShoesBounds>(world: &mut W, player: PlayerSlot, mode: ShoesMode) {
    let old_mode = world.player(player).shoes.mode;
    if (ShoesMode::TURBO_TRAINERS..=ShoesMode::SPRINGY_STEP_SHOES).contains(&old_mode) {
        take_off(world, player, mode);
    }
    world.player_mut(player).shoes.mode = mode;
    let switches = &mut world.player_mut(player).switches;
    match mode {
        ShoesMode::NONE => switches.set(OptionalComponent::Shoes, 0),
        ShoesMode::AVAILABLE => switches.set(OptionalComponent::Shoes, 1),
        ShoesMode::TURBO_TRAINERS => {
            switches.set(OptionalComponent::Shoes, 1);
            put_on(world, player, TURBO_FLAG, 2, old_mode);
        }
        ShoesMode::CLAW_CLAMBER_BOOTS => {
            switches.set(OptionalComponent::Shoes, 1);
            put_on(world, player, CLAMBER_FLAG, 3, old_mode);
        }
        ShoesMode::SPRINGY_STEP_SHOES => {
            switches.set(OptionalComponent::Shoes, 1);
            put_on(world, player, SPRINGY_FLAG, 4, old_mode);
        }
        _ => {}
    }
    if let Some(hook) = world.player(player).shoes.on_change {
        hook(world, player, old_mode, mode);
    }
}

/// The state trait of the states that keep the shoes (0x80; the shoes are reset when the player
/// goes into a state without it).
const KEEPS_SHOES: StateTraits = StateTraits(0x80);

/// Puts the shoes into the mode of the first flag that is set, in order; whether one was.
fn switch_if_flagged<W: ShoesBounds>(
    world: &mut W,
    player: PlayerSlot,
    flags: &[(PlayerFlagId, ShoesMode)],
) -> bool {
    for &(flag, mode) in flags {
        if world.player(player).flags.get(flag) != 0 {
            set_shoes(world, player, mode);
            return true;
        }
    }
    false
}

/// The shoes' component update (`bashoes_entrypoint_13`): the update hook with the mode first,
/// then by mode: available shoes become the worn kind whose flag is set (the first in the order
/// 0x10, 0x37, 0x38); worn shoes step (the claw clamber boots step the grip down first) and then
/// switch to the other kind whose flag is set (the two others in the order of the original).
#[doc(alias = "bashoes_entrypoint_13")]
pub fn update_shoes<W: ShoesBounds>(world: &mut W, player: PlayerSlot) {
    let shoes = &world.player(player).shoes;
    let (hook, mode) = (shoes.on_update, shoes.mode);
    if let Some(hook) = hook {
        hook(world, player, mode);
    }
    let turbo = (TURBO_FLAG, ShoesMode::TURBO_TRAINERS);
    let clamber = (CLAMBER_FLAG, ShoesMode::CLAW_CLAMBER_BOOTS);
    let springy = (SPRINGY_FLAG, ShoesMode::SPRINGY_STEP_SHOES);
    match world.player(player).shoes.mode {
        ShoesMode::AVAILABLE => {
            switch_if_flagged(world, player, &[turbo, clamber, springy]);
        }
        ShoesMode::TURBO_TRAINERS => {
            update_worn(world, player, TURBO_FLAG);
            switch_if_flagged(world, player, &[clamber, springy]);
        }
        ShoesMode::CLAW_CLAMBER_BOOTS => {
            let mut grip = world.player(player).shoes.grip;
            world.shoes_step_timer(&mut grip);
            world.player_mut(player).shoes.grip = grip;
            update_worn(world, player, CLAMBER_FLAG);
            switch_if_flagged(world, player, &[turbo, springy]);
        }
        ShoesMode::SPRINGY_STEP_SHOES => {
            update_worn(world, player, SPRINGY_FLAG);
            switch_if_flagged(world, player, &[turbo, clamber]);
        }
        _ => {}
    }
}

/// The leave of the states that keep the shoes (`bashoes_entrypoint_14`): when the next state
/// does not keep them and no player is being removed, the shoes are taken off (mode 1).
#[doc(alias = "bashoes_entrypoint_14")]
pub fn leave_shoes_state<W: ShoesBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    let next_keeps = world.player(player).state.next_has(table, KEEPS_SHOES);
    let removing_all = world.players().removing_all;
    if !next_keeps && removing_all == 0 {
        set_shoes(world, player, ShoesMode::NONE);
    }
}

/// The enter of the states that keep the shoes (`bashoes_entrypoint_15`): when the previous state
/// did not keep them both hooks are cleared, and then (only if the shoes are in the mode 1) they
/// become the worn kind whose flag is set, else the available shoes.
#[doc(alias = "bashoes_entrypoint_15")]
pub fn enter_shoes_state<W: ShoesBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    let previous_keeps = world.player(player).state.previous_has(table, KEEPS_SHOES);
    if previous_keeps {
        return;
    }
    let shoes = &mut world.player_mut(player).shoes;
    shoes.on_change = None;
    shoes.on_update = None;
    if shoes.mode() == ShoesMode::NONE
        && !switch_if_flagged(
            world,
            player,
            &[
                (TURBO_FLAG, ShoesMode::TURBO_TRAINERS),
                (CLAMBER_FLAG, ShoesMode::CLAW_CLAMBER_BOOTS),
                (SPRINGY_FLAG, ShoesMode::SPRINGY_STEP_SHOES),
            ],
        )
    {
        set_shoes(world, player, ShoesMode::AVAILABLE);
    }
}

/// The lifecycle's free (`bashoes_entrypoint_3`): the shoes are taken off.
#[doc(alias = "bashoes_entrypoint_3")]
pub fn free_shoes<W: ShoesBounds>(world: &mut W, player: PlayerSlot) {
    set_shoes(world, player, ShoesMode::UNSET);
}

/// The lifecycle's init (`bashoes_entrypoint_4`): the clamber kind, the grip, the muted byte, the
/// change hook and the mode are cleared (the update hook is not, as the original), then the shoes
/// the player brought into the map are put on: the controlled player who arrives in the turned
/// way gets the handed-over mode (if it is not 0), everyone else the mode 1.
#[doc(alias = "bashoes_entrypoint_4")]
pub fn init_shoes<W: ShoesBounds>(world: &mut W, player: PlayerSlot) {
    let shoes = &mut world.player_mut(player).shoes;
    shoes.clamber_kind = 0;
    shoes.grip = 0.0;
    shoes.alarm_muted = 0;
    shoes.on_change = None;
    shoes.mode = ShoesMode::UNSET;
    if world.shoes_player_is_controlled(player)
        && world.players().handover.arrival() == Arrival::TURNED
    {
        let mode = world.players().handover.shoes_mode();
        if mode != 0 {
            set_shoes(world, player, ShoesMode(mode));
            return;
        }
    }
    set_shoes(world, player, ShoesMode::NONE);
}

/// What the probes hit: the mask the segment queries skip.
const PROBE_SKIP: SurfaceFlags = SurfaceFlags(0x20020);
/// A wall steeper than this (the normal's y below it) can be walked on.
const WALL_NORMAL_Y_MAX: f32 = 0.8;

/// Probes the eight directions around the player for a steep wall (`bashoessuck_entrypoint_0`)
/// and hands out the normal of the first wall hit whose normal is steeper than the bound; `None`
/// when no probe finds one (the original then writes "up" into its caller's buffer, which its
/// caller does not read).
#[doc(alias = "bashoessuck_entrypoint_0")]
pub fn wall_normal<W: ClamberWorld>(world: &mut W, player: PlayerSlot) -> Option<Vec3> {
    let position = world.player(player).position.get();
    for [from, to] in world.clamber_probes() {
        let start = Vec3::new(
            position.x + from.x,
            position.y + from.y,
            position.z + from.z,
        );
        let mut end = Vec3::new(position.x + to.x, position.y + to.y, position.z + to.z);
        let mut normal = Vec3::default();
        if world.clamber_probe_hit(&start, &mut end, &mut normal, PROBE_SKIP)
            && normal.y < WALL_NORMAL_Y_MAX
        {
            return Some(normal);
        }
    }
    None
}

/// The prop whose position the clamber exit takes (`bashoessuck_entrypoint_1`).
const EXIT_PROP_ID: i32 = 0x16D;

/// Where the player leaves the wall walk (`bashoessuck_entrypoint_1`; the original's
/// `func_8009C128` has no out-pointer and the position lands in the caller's buffer): the
/// position of the first prop with the id 0x16D near the player, or the player's own position.
#[doc(alias = "bashoessuck_entrypoint_1")]
pub fn clamber_exit_point<W: ClamberWorld>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let position = world.player(player).position.get();
    match world.first_prop_with_id_near(EXIT_PROP_ID, &position) {
        Some(prop) => world.prop_position(prop),
        None => position,
    }
}

/// Starts the wall walk (`bashoessuck_entrypoint_3`; the trot's clamber calls it on enter, P2-99):
/// the collision mode 10.
#[doc(alias = "bashoessuck_entrypoint_3")]
pub fn enter_wall_walk<W: ClamberWorld>(world: &mut W, player: PlayerSlot) {
    world.clamber_set_collision_mode(player, CollisionMode::HIT_SPLINE);
}

/// Leaves the wall walk (`bashoessuck_entrypoint_2`; the trot's clamber calls it on exit, P2-99):
/// no yaw override, the pitch and roll ideals 0, the plain sweeping collision.
#[doc(alias = "bashoessuck_entrypoint_2")]
pub fn leave_wall_walk<W: ClamberWorld>(world: &mut W, player: PlayerSlot) {
    let state = world.player_mut(player);
    state.model.set_yaw_override_on(0);
    state.pitch.set_ideal(0.0);
    state.roll.set_ideal(0.0);
    world.clamber_set_collision_mode(player, CollisionMode::SWEEP);
}

/// The wall walk's three angles from the wall's normal and the offset of the path's direction
/// from it, in the original's float order: the wall's own yaw (the tilt), the pitch and the yaw
/// of the player (`bashoessuck_entrypoint_4`).
fn wall_angles(normal: &Vec3, offset: &Vec3) -> (f32, f32, f32) {
    if normal.y > 0.99 {
        return (0.0, 0.0, 0.0);
    }
    let up = Vec3::new(0.0, 1.0, 0.0);
    let flat_normal = Vec3::new(normal.x, 0.0, normal.z);
    let tilt = yaw_of_xz_vector(&flat_normal).unwrap_or(0.0);
    let pitch = arcsin_degrees(sine_between(&up, normal));
    let mut axis = Vec3::default();
    cross(&mut axis, &up, &flat_normal);
    let mut yaw = (arcsin_degrees(sine_between(offset, &axis)) - 90.0) + 180.0;
    if offset.y < 0.0 {
        yaw = 180.0 - yaw;
    }
    let mut rotated = Vec3::default();
    rotate_y(&mut rotated, offset, -tilt);
    if rotated.x < 0.0 {
        yaw = 360.0 - yaw;
    }
    (tilt, pitch, yaw)
}

/// One frame of the wall walk (`bashoessuck_entrypoint_4`): off the path the yaw ideal is the
/// target yaw; on it, with a wall, the grip is set and the player's tilt, pitch and yaw follow
/// the wall's normal and the path's direction.
#[doc(alias = "bashoessuck_entrypoint_4")]
pub fn update_wall_walk<W: ClamberWorld>(world: &mut W, player: PlayerSlot) {
    let override_on = world.player(player).model.yaw_override_on() != 0;
    world.player_mut(player).model.set_yaw_override_on(0);
    if !world.clamber_on_path(player) {
        let target_yaw = world.player(player).physics.target_yaw();
        world.player_mut(player).yaw.set_ideal(target_yaw);
        return;
    }
    let direction = world.clamber_path_tangent(player);
    let Some(normal) = wall_normal(world, player) else {
        return;
    };
    world.player_mut(player).model.set_yaw_override_on(1);
    world.player_mut(player).shoes.set_grip(1.0);
    let mut along_normal = Vec3::default();
    scale_into(&mut along_normal, &normal, dot(&direction, &normal));
    let mut offset = Vec3::default();
    subtract(&mut offset, &direction, &along_normal);
    let (tilt, pitch, mut yaw) = wall_angles(&normal, &offset);
    let target_yaw = world.player(player).physics.target_yaw();
    if override_on && target_yaw > 180.0 {
        yaw += 180.0;
    }
    let state = world.player_mut(player);
    state.model.set_yaw_override(tilt);
    state.pitch.set_ideal(pitch);
    state.yaw.set_ideal(yaw);
    state.roll.set_ideal(0.0);
    if !override_on {
        state.yaw.apply_ideal();
    }
}

/// The distance the player may be from the path's nearest point to attach at once, squared.
const ATTACH_DISTANCE_SQUARED: f32 = 1764.0;
/// The game's two clamber markers and the kind each starts.
const MARKER_KIND_ONE: i32 = 0x16B;
const MARKER_KIND_TWO: i32 = 0x16C;

/// Tries to attach the claw clamber boots to a wall path (`bashoessuck_entrypoint_5`): not while
/// gripping, not when the horizontal speed is below 1; the nearest clamber marker is searched for
/// from the point, the marker's path is followed to its end and the markers are searched again
/// from there (their id decides the clamber kind 1 or 2); within 42 units of the path's nearest
/// point the player is put on the path at that parameter; else when the marker is ahead (within
/// 45 degrees, 20 units of height and the flat distance) the player is put on the path to find
/// its place. `from` is the caller's point; the original reuses it as scratch and the callers do
/// not read it back (plan §7), so the port works on a copy.
#[doc(alias = "bashoessuck_entrypoint_5")]
pub fn attach_to_clamber<W: ClamberWorld>(world: &mut W, player: PlayerSlot, from: &Vec3) -> bool {
    if world.player(player).shoes.has_grip() {
        return false;
    }
    let mut velocity = world.player(player).physics.velocity();
    velocity.y = 0.0;
    if length_squared(&velocity) < 1.0 {
        return false;
    }
    let yaw = world.player(player).yaw.get();
    let ids = world.clamber_marker_ids();
    let Some(marker) = world.nearest_prop_with_ids(&ids, from) else {
        return false;
    };
    let marker_position = world.prop_position(marker);
    let path = world.find_path_with_node_at(&marker_position);
    let spline = world.clamber_spline(path);
    let path_end = world.clamber_path_position(spline, 1.0);
    let Some(marker) = world.nearest_prop_with_ids(&ids, &path_end) else {
        return false;
    };
    match world.prop_id(marker) {
        MARKER_KIND_ONE => world.player_mut(player).shoes.set_clamber_kind(1),
        MARKER_KIND_TWO => world.player_mut(player).shoes.set_clamber_kind(2),
        _ => {}
    }
    let player_position = world.player(player).position.get();
    let spline = world.clamber_spline(path);
    let parameter = world.nearest_path_parameter(spline, &player_position);
    let path_point = world.clamber_path_position(spline, parameter);
    if distance_squared(&player_position, &path_point) < ATTACH_DISTANCE_SQUARED {
        world.clamber_set_physics_mode(player, PlayerPhysicsMode::SPLINE);
        world.clamber_enter_path(player, path, Some(parameter));
        return true;
    }
    let marker_yaw = yaw_towards_point(&player_position, &marker_position).unwrap_or(0.0);
    if abs_f32(signed_angle_difference(marker_yaw, yaw)) > 45.0 {
        return false;
    }
    let height_difference = player_position.y - marker_position.y;
    if abs_f32(height_difference) > 20.0 {
        return false;
    }
    if distance_xz(&player_position, &marker_position) < height_difference {
        return false;
    }
    world.clamber_set_physics_mode(player, PlayerPhysicsMode::SPLINE);
    world.clamber_enter_path(player, path, None);
    true
}

/// The foot puffs' lowering, in game units.
const FOOT_PUFF_DROP: f32 = 30.0;

/// Runs a spring puff's record at the player (`bashoes_entrypoint_16` and `_17`): a new emitter
/// of `capacity` particles, the script run at the player's position.
fn spring_puff<W: PuffWorld>(
    world: &mut W,
    player: PlayerSlot,
    capacity: i32,
    script: ShoesScript,
) {
    let emitter = world.puff_add_emitter(capacity);
    let position = world.player(player).position.get();
    world.puff_run_script(emitter, &position, script);
}

/// The small puff of the springy step shoes (`bashoes_entrypoint_16`).
#[doc(alias = "bashoes_entrypoint_16")]
pub fn spring_puff_small<W: PuffWorld>(world: &mut W, player: PlayerSlot) {
    spring_puff(world, player, 6, ShoesScript::SpringSmall);
}

/// The large puff of the springy step shoes (`bashoes_entrypoint_17`).
#[doc(alias = "bashoes_entrypoint_17")]
pub fn spring_puff_large<W: PuffWorld>(world: &mut W, player: PlayerSlot) {
    spring_puff(world, player, 0x1E, ShoesScript::SpringLarge);
}

/// A puff at a foot, lowered (`bashoes_entrypoint_18` and `_19`).
fn foot_puff<W: PuffWorld>(world: &mut W, player: PlayerSlot, model_point: i32) {
    let emitter = world.puff_add_emitter(0xA);
    let mut position = world.puff_model_point(player, model_point);
    position.y -= FOOT_PUFF_DROP;
    world.puff_run_script(emitter, &position, ShoesScript::Foot);
}

/// The left foot's puff (`bashoes_entrypoint_18`; `func_80092E08` is the model's point 9).
#[doc(alias = "bashoes_entrypoint_18")]
pub fn left_foot_puff<W: PuffWorld>(world: &mut W, player: PlayerSlot) {
    foot_puff(world, player, 9);
}

/// The right foot's puff (`bashoes_entrypoint_19`; `func_80092E2C` is the model's point 10).
#[doc(alias = "bashoes_entrypoint_19")]
pub fn right_foot_puff<W: PuffWorld>(world: &mut W, player: PlayerSlot) {
    foot_puff(world, player, 10);
}

/// The turbo trainers' dust (`bashoes_entrypoint_20`): one burst at the player, pushed along the
/// main player's yaw by a distance from the player's speed (10 at rest to 50 at 1000), and
/// raised by 6.
#[doc(alias = "bashoes_entrypoint_20")]
pub fn turbo_dust<W: PuffWorld>(world: &mut W, player: PlayerSlot) {
    let mut position = world.player(player).position.get();
    let speed = world.player(player).physics.horizontal_speed();
    let distance = remap_clamped(speed, 0.0, 1000.0, 10.0, 50.0);
    let yaw = world.puff_main_yaw();
    let mut offset = Vec3::default();
    set_xz_direction_keep_y(&mut offset, yaw, distance);
    offset.y = 0.0;
    position.x += offset.x;
    position.y += offset.y;
    position.z += offset.z;
    position.y += 6.0;
    world.puff_burst(&position, ShoesScript::TurboDust);
}

impl<W> Default for Shoes<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            time: Default::default(),
            mode: Default::default(),
            alarm_muted: Default::default(),
            on_change: Default::default(),
            on_update: Default::default(),
            clamber_kind: Default::default(),
            grip: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_is_read_and_the_time_is_stored() {
        let mut shoes: Shoes<()> = Shoes {
            time: 0.0,
            mode: ShoesMode::AVAILABLE,
            alarm_muted: 0,
            on_change: None,
            on_update: None,
            clamber_kind: 0,
            grip: 0.0,
        };
        assert_eq!(shoes.mode(), ShoesMode::AVAILABLE);
        shoes.set_time(12.5);
        assert_eq!(shoes.time, 12.5);
    }

    #[test]
    fn the_small_setters_store_their_value() {
        let mut shoes: Shoes<()> = Shoes {
            time: 0.0,
            mode: ShoesMode::AVAILABLE,
            alarm_muted: 0,
            on_change: None,
            on_update: None,
            clamber_kind: 0,
            grip: 0.0,
        };
        shoes.set_alarm_muted(1);
        shoes.set_clamber_kind(2);
        shoes.set_grip(1.0);
        assert_eq!(shoes.alarm_muted, 1);
        assert_eq!(shoes.clamber_kind(), 2);
        assert!(shoes.has_grip());
        shoes.set_grip(0.0);
        assert!(!shoes.has_grip());
    }
}
