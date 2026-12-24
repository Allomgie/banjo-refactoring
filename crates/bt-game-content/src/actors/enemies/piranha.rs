//! The piranha schools of Jolly Roger's Lagoon (`overlays/ch/piranha.c`, overlay `chpiranha`, 22
//! functions): one actor is a whole school. Every fish springs towards its own target around the
//! school's centre, and the centre springs towards the school's anchor. A school guards an actor
//! near it or roams, chases a player who comes into its territory and bites them. A player of the
//! movement class [`FISH_KILLER`] kills it fish by fish instead.
//!
//! | Original | Rust |
//! |---|---|
//! | `chpiranha_entrypoint_0`, `_1`, `_2` | [`info_wide`], [`info_aggressive`], [`info_plain`] |
//! | `func_80800000_chpiranha` | [`on_remove`] |
//! | `func_8080003C_chpiranha` | [`draw`] |
//! | `func_80800218_chpiranha` | [`start_state`] |
//! | `func_80800280_chpiranha` | [`first_update`] |
//! | `func_808002A0_chpiranha` | [`update`] |
//! | `func_80800CAC_chpiranha` | [`player_speed_squared`] |
//! | `func_80800CEC_chpiranha` | [`draw_target`] |
//! | `func_80800DD0_chpiranha` | [`retarget_fish`] |
//! | `func_80800EFC_chpiranha` | [`retarget_school`] |
//! | `func_8080106C_chpiranha` | [`fill_school`] |
//! | `func_80801210_chpiranha` | [`rescale`] |
//! | `func_80801250_chpiranha` | [`spring_step`] |
//! | `func_80801420_chpiranha` | [`steer_fish`] |
//! | `func_80801508_chpiranha` | [`notice_player`] |
//! | `func_8080154C_chpiranha` | [`maybe_give_up`] |
//! | `func_80801638_chpiranha` | [`guard_replaced`] |
//! | `func_80801690_chpiranha` | [`splash`] |
//! | `func_808016D0_chpiranha` | [`find_guard`] |
//! | `func_8080182C_chpiranha` | [`on_message`] |
//!
//! The school moves itself: its [`Motion`]'s anchor is what the centre springs towards, its speed
//! the most the centre moves by.
//!
//! - **\[D\] The services are one narrow trait.** [`PiranhaServices`] has the callees whose port
//!   items are bound by more than the framework. Everything else is called directly.
//! - **\[D\] [`spring_step`] keeps its acceleration to itself** ([`spring_acceleration`]). The
//!   original writes it to an output no caller reads.
//! - **\[A\] A guard can be out of range.** Without a living actor of the first guarded kind,
//!   [`find_guard`] compares the others with the distance 0 of the empty search: the first one it
//!   finds is taken from anywhere.
//! - **\[G\] A bite at a school without fish panics later.** The count wraps from 0, and the
//!   original steers and draws 511 fish of memory that is not the school's. It is never reached:
//!   the school is marked for deletion with its last fish.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, block, block_mut, local_mut};
use crate::state::ContentWorld;
use bt_audio::sfx::SourceId;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::vec3::{
    Vec3, add, add_assign, distance_squared_xz, dot, length, normalize, scale_assign, scale_into,
    set_xz_direction, subtract,
};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::nearest_to_point;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ActorWorld, AssetRef, ParticleScriptRef};
use bt_game_core::actors::player::state_machine::HitSource;
use bt_game_core::actors::player::{AnchorId, MovementClass};
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;

/// The overlay `chpiranha`'s place in the overlay table.
pub const OVERLAY: u16 = 458;
/// The descriptors of the three schools (`D_80801B60_`, `D_80801BA8_`, `D_80801BF0_chpiranha`).
pub const WIDE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_1B60);
pub const AGGRESSIVE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_1BA8);
pub const PLAIN_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_1BF0);
/// The actor ids of the three schools.
pub const WIDE_SCHOOL: ActorId = ActorId(0x2FC);
pub const AGGRESSIVE_SCHOOL: ActorId = ActorId(0x2FD);
pub const PLAIN_SCHOOL: ActorId = ActorId(0x2FE);

/// The school's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Around the actor a wide school guards.
    pub const IDLE: AnimationIndex = AnimationIndex(1);
    /// Around its own place, looking for a player.
    pub const ROAM: AnimationIndex = AnimationIndex(2);
    /// After the player.
    pub const CHASE: AnimationIndex = AnimationIndex(3);
    /// At the player.
    pub const BITE: AnimationIndex = AnimationIndex(4);
    /// Back to its place.
    pub const RETREAT: AnimationIndex = AnimationIndex(5);
    /// Thrown back by a wall.
    pub const BOUNCED: AnimationIndex = AnimationIndex(6);
    /// Hidden in the actor it guards.
    pub const GUARD: AnimationIndex = AnimationIndex(7);
}
use state::{BITE, BOUNCED, CHASE, GUARD, IDLE, RETREAT, ROAM};

/// The marker kinds of the wide and the aggressive school.
const WIDE_MARKER: u32 = 0x2C1;
const AGGRESSIVE_MARKER: u32 = 0x2C2;
/// The actors a school guards, in the order it looks for them, and how near they must be.
const GUARDED: [ActorId; 3] = [ActorId(0x211), ActorId(0x199), ActorId(0x19A)];
const GUARD_RANGE: f32 = 500.0;
/// The marker kind of the guarded actor that takes the school along, and how far the school is
/// above it.
const DRAGGING_MARKER: u32 = 0x22F;
const DRAG_HEIGHT: f32 = 250.0;
/// The state of the guarded actor that sets the hidden school free.
const GUARD_OPEN: AnimationIndex = AnimationIndex(2);
/// How far above its place a school swims, a wide one and the others, and how much a freed one
/// rises.
const WIDE_HEIGHT: f32 = 250.0;
const HEIGHT: f32 = 100.0;
const FREED_RISE: f32 = 150.0;
/// Where the search for the floor below the school starts and ends.
const FLOOR_ABOVE: f32 = 50.0;
const FLOOR_BELOW: f32 = 500.0;

/// Set while a school is heard, and set when a school guards something.
const SCHOOL_HEARD: GameFlag = GameFlag(0x6A8);
const SCHOOL_GUARDS: GameFlag = GameFlag(0x34);
/// The distances to the player within which the school is heard and notices the player.
const SOUND_RANGE: i32 = 1500;
const NOTICE_RANGE: i32 = 900;

/// The movement class of the player that kills the fish, and the seconds per fish.
pub const FISH_KILLER: MovementClass = MovementClass(3);
const KILL_PERIOD: f32 = 0.2;
/// The bite's kind of hit, the seconds between two bites, and the squared speed of the player an
/// aggressive school bites at.
const BITE_HIT: i32 = 0xD;
const BITE_PERIOD: f32 = 0.5;
const BITE_SPEED_SQUARED: f32 = 5000.0;
/// How far above the player's head the school aims.
const AIM_HEIGHT: f32 = 50.0;

/// The squared distances on the ground plane within which something has reached its target, within
/// which an aggressive school reaches the player, and beyond which its speed varies.
const REACHED_SQUARED: f32 = 2500.0;
const CAUGHT_SQUARED: f32 = 2750.0;
const FAR_SQUARED: f32 = 7500.0;
/// An aggressive school aims this far ahead of the player. Its speed grows and shrinks by these
/// factors within these limits.
const LEAD: f32 = 100.0;
const SPEED_UP: f32 = 1.1;
const SPEED_DOWN: f32 = 0.9;
const CHASE_SPEED_MAX: f32 = 250.0;
/// The speed any chasing school tends to, and the others' step towards it.
const CHASE_SPEED: f32 = 100.0;
const CHASE_SPEED_STEP: f32 = 5.0;
/// An aggressive school gives a player up who is slower than this (squared) after a time between
/// the bounds in seconds, and roams again when the player is faster than that (squared).
const SLOW_SQUARED: f32 = 2500.0;
const PATIENCE_MIN: i32 = 25;
const PATIENCE_MAX: i32 = 75;
const FAST_SQUARED: f32 = 7500.0;

/// The school's size for the walls, how many steps its way is tested in, how much of the speed a
/// wall gives back and how far from it the school is sent.
const WALL_RADIUS: f32 = 75.0;
const WALL_STEPS: i32 = 3;
const WALL_BOUNCE: f32 = -1.5;
const WALL_DISTANCE: f32 = 37.5;

/// How often a target is drawn that is not farther than the radius from where the asker is.
const TARGET_TRIES: usize = 10;
/// The radius and the speed of a hidden school's targets.
const HIDDEN_RADIUS: f32 = 5.0;
const HIDDEN_SPEEDS: (f32, f32) = (5.0, 5.0);
/// The speeds of the centre, retreating and otherwise.
const RETREAT_SPEEDS: (f32, f32) = (20.0, 20.0);
const CENTRE_SPEEDS: (f32, f32) = (25.0, 30.0);
/// The speeds of the fish, of an idle school and otherwise.
const IDLE_FISH_SPEEDS: (f32, f32) = (20.0, 40.0);
const FISH_SPEEDS: (f32, f32) = (40.0, 80.0);
/// The radii of the targets: the centre's around its place and around the player; the fish's, and
/// those of a chasing and of a biting school that is not aggressive.
const PLACE_RADIUS: f32 = 100.0;
const PLAYER_RADIUS: f32 = 50.0;
const FISH_RADIUS: f32 = 150.0;
const CHASE_FISH_RADIUS: f32 = 100.0;
const BITE_FISH_RADIUS: f32 = 50.0;
/// Where the fish of a school that is not wide start.
const FISH_START: Vec3 = Vec3::new(0.0, -50.0, 0.0);

/// The spring's distances: within twice this the acceleration is the larger one. The
/// accelerations are multiples of the top speed.
const CENTRE_NEAR: f32 = 100.0;
const FISH_NEAR: f32 = 150.0;
const NEAR_ACCELERATION: f32 = 8.0;
const FAR_ACCELERATION: f32 = 2.0;

/// The render mode, the alpha and the scale of a fish, and those of its shadow.
const RENDER_MODE: u32 = 2;
const FISH_ALPHA: i32 = 0xFF;
const FISH_SCALE: f32 = 0.075;
const SHADOW_ALPHA: i32 = 0xC0;
const SHADOW_SCALE: f32 = 0.1;
/// The model's front is this far off its yaw.
const MODEL_YAW: f32 = 90.0;
/// The shadow's model, how many fish have one, and how far it is above the floor.
const SHADOW_MODEL: u16 = 0x637;
const SHADOWS: usize = 10;
const SHADOW_HEIGHT: f32 = 6.0;

/// The three schools, which differ in how they behave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchoolKind {
    /// Its fish start apart from each other, and it swims around what it guards.
    Wide,
    /// It bites only a player who moves, heads them off and loses patience with a slow one.
    Aggressive,
    Plain,
}

/// Where a fish points, in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heading {
    pub pitch: f32,
    pub yaw: f32,
}

/// A fish of a school.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fish {
    /// Where the fish is and what it swims to, from the school's centre.
    pub offset: Vec3,
    pub velocity: Vec3,
    pub target: Vec3,
    pub heading: Heading,
    /// The top speed.
    pub speed: f32,
}

/// The school's data block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct School {
    /// Whether a fish or a shadow was in view since the last update.
    pub drawn: bool,
    /// The state a wall interrupted.
    pub saved_state: u32,
    /// The school's place.
    pub place: Vec3,
    /// The height the shadows are drawn at.
    pub floor_height: f32,
    /// The number of the guarded actor's marker, 0 for none.
    pub guard_number: i32,
    /// The fish the school began with; the first [`fish_count`] are alive.
    pub fish: Vec<Fish>,
}

impl KindState for School {}

/// The ROM content of the schools.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PiranhaData {
    /// `D_80801B10_chpiranha`: the splash of a killed fish.
    pub splash: ParticleScriptRef,
}

/// What the schools reach of the rest of the game: one method per callee that leaves the content,
/// with the port item and its bound.
pub trait PiranhaServices: ActorWorld {
    /// The frame's time, which the timer and the springs read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC128`: a random integer from the first bound up to, not including, the second
    /// (`Rng::next_int_in`; bound `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_80101FDC`: starts an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_800C2FDC`: finishes a sound source (`SoundWorld::finish_source`; bound `SoundWorld`).
    fn finish_source(&mut self, source: SourceId);
    /// `func_800DA298`: whether a game flag is set (`ProgressWorld::progress_flag`; bound
    /// `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA3B8`: stores a game flag (`ProgressWorld::store_progress_flag`; bound
    /// `ProgressWorld`).
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `func_800DB9B0`: whether a cutscene runs (`CutsceneWorld::in_cutscene`; bound
    /// `CutsceneWorld`).
    fn in_cutscene(&mut self) -> bool;
    /// `func_8010C500`: whether the main player is in the actor's territory
    /// (`player_sense::player_in_territory`; bound `ActorWorld + SpatialWorld`).
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;
    /// `func_8008FE94`: one of the main player's anchors (`main_player::main_player_anchor`; bound
    /// `PartyWorld + PlayerWorld`).
    fn main_player_anchor(&mut self, anchor: AnchorId) -> Vec3;
    /// `func_80090010`: the main player's yaw (`main_player::main_player_yaw`; bound
    /// `PlayersState`).
    fn main_player_yaw(&mut self) -> f32;
    /// `func_8008FFBC`: the main player's velocity (`main_player::main_player_velocity`; bound
    /// `PlayersState`).
    fn main_player_velocity(&mut self) -> Vec3;
    /// `func_80090434`: hits the main player (`main_player::main_player_hit`; bound `PartyWorld +
    /// StateMachineWorld`).
    fn main_player_hit(&mut self, kind: i32, from: HitSource<'_>) -> bool;
    /// `func_800BEF00`: the surface of the map a segment meets; `to` and `normal` become the point
    /// and the normal of the hit (`spatial::map_query::map_segment_hit`; bound `MapQueryWorld`).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800BF0E0`: the surface of the map a moving sphere meets, as `map_segment_hit`, in
    /// `steps` steps (`spatial::map_query::map_sweep_hit`; bound `MapQueryWorld`).
    fn map_sweep_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800BBCB8`: makes an emitter from a script at a position and spawns `count` particles
    /// (`ParticleWorld::create_from_script`; bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_801039E4`: the model of a marker, made ready to be drawn (`model::model_of`; bound
    /// `ResourceWorld`).
    fn model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;
    /// `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound
    /// `ModelWorld`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800DF410`: the alpha of the next draw's environment colour
    /// (`ModelRenderWorld::set_env_alpha`; bound `ModelRenderWorld`).
    fn set_env_alpha(&mut self, alpha: i32);
    /// `func_800DF830`: the render mode of the next draw (`ModelRenderWorld::set_render_mode`;
    /// bound `ModelRenderWorld`).
    fn set_render_mode(&mut self, mode: u32);
    /// `func_800DE448`, `func_800DF350`: draws a model; whether it was in view, which it is not
    /// without a model (`ModelRenderWorld::draw_model`; bound `ModelRenderWorld`).
    fn draw_model(
        &mut self,
        list: &mut DisplayList,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
        scale: f32,
        offset: Option<[f32; 2]>,
        model: Option<AssetRef>,
    ) -> bool;
}

/// What the schools' functions need of the world.
pub trait PiranhaWorld: PiranhaServices + ContentWorld {}

impl<W: PiranhaServices + ContentWorld> PiranhaWorld for W {}

/// The kinds of the module: the three schools.
pub fn piranha_kinds<W: PiranhaWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (WIDE_SCHOOL, entry(WIDE_DATA, info_wide::<W>)),
        (
            AGGRESSIVE_SCHOOL,
            entry(AGGRESSIVE_DATA, info_aggressive::<W>),
        ),
        (PLAIN_SCHOOL, entry(PLAIN_DATA, info_plain::<W>)),
    ]
}

/// A school's entry for the registry.
fn entry<W: PiranhaWorld>(data: KindDataRef, info: fn() -> ActorInfo<W>) -> KindEntry<W> {
    KindEntry { data, info }
}

/// The wide school's descriptor.
#[doc(alias = "chpiranha_entrypoint_0")]
pub fn info_wide<W: PiranhaWorld>() -> ActorInfo<W> {
    school_info()
}

/// The aggressive school's descriptor.
#[doc(alias = "chpiranha_entrypoint_1")]
pub fn info_aggressive<W: PiranhaWorld>() -> ActorInfo<W> {
    school_info()
}

/// The plain school's descriptor.
#[doc(alias = "chpiranha_entrypoint_2")]
pub fn info_plain<W: PiranhaWorld>() -> ActorInfo<W> {
    school_info()
}

/// The hooks the three descriptors share; they differ in their data only.
fn school_info<W: PiranhaWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        on_remove: Some(on_remove::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The school's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The school's marker.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    let marker = world.actors().get(actor).marker;
    marker.expect("the piranha school has a marker")
}

/// Which of the three schools the actor is, by its marker's kind.
///
/// # Panics
///
/// If the actor has no marker.
pub fn school_kind<W: ActorWorld>(world: &W, actor: ActorIndex) -> SchoolKind {
    match world.markers().get(marker_of(world, actor)).packed.kind() {
        WIDE_MARKER => SchoolKind::Wide,
        AGGRESSIVE_MARKER => SchoolKind::Aggressive,
        _ => SchoolKind::Plain,
    }
}

/// How many fish are alive.
pub fn fish_count<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    world.actors().get(actor).ids.kind_value() as usize
}

/// The actor the school guards, if it takes the school along.
fn dragging_guard<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<ActorIndex> {
    let guard = world.actors().get(actor).partner?;
    let drags = world.markers().get(guard).packed.kind() == DRAGGING_MARKER;
    drags.then(|| world.actors().of_marker(world.markers(), guard))
}

/// Puts the school and its anchor at its place.
fn put_at_place<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let place = block::<W, School>(world, actor, 0).place;
    local_mut::<W, Motion>(world, actor).anchor = place;
    world.actors_mut().get_mut(actor).position = place;
}

/// The school leaves: its fish and its guard are forgotten.
#[doc(alias = "func_80800000_chpiranha")]
pub fn on_remove<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.local_data[0].clear();
    this.partner = None;
    world.store_progress_flag(SCHOOL_HEARD, 0);
}

/// Draws every fish, and the shadows of the first ones on the floor.
///
/// # Panics
///
/// If the actor has no marker, or the school no fish data ([`fill_school`]).
#[doc(alias = "func_8080003C_chpiranha")]
pub fn draw<W: PiranhaWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let marker = marker_of(world, actor);
    let model = world.model_of(marker);
    for index in 0..fish_count(world, actor) {
        let school = block::<W, School>(world, actor, 0);
        let fish = school.fish[index];
        let shadow_height = school.floor_height + SHADOW_HEIGHT;
        let rotation = Vec3::new(0.0, fish.heading.yaw - MODEL_YAW, 0.0);
        let mut position = Vec3::ZERO;
        add(
            &mut position,
            &world.actors().get(actor).position,
            &fish.offset,
        );

        world.set_render_mode(RENDER_MODE);
        world.set_env_alpha(FISH_ALPHA);
        let mut drawn = world.draw_model(
            list,
            Some(&position),
            Some(&rotation),
            FISH_SCALE,
            None,
            model,
        );
        if index < SHADOWS
            && let Some(shadow) = world.cached_asset(SHADOW_MODEL)
        {
            position.y = shadow_height;
            world.set_env_alpha(SHADOW_ALPHA);
            world.set_render_mode(RENDER_MODE);
            drawn |= world.draw_model(
                list,
                Some(&position),
                Some(&rotation),
                SHADOW_SCALE,
                None,
                Some(shadow),
            );
        }
        block_mut::<W, School>(world, actor, 0).drawn |= drawn;
    }
}

/// Changes the state. The school is invisible while it hides in the actor it guards.
#[doc(alias = "func_80800218_chpiranha")]
pub fn start_state<W: PiranhaWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    if state_of(world, actor) == GUARD {
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_visible(true);
    }
    world.start_animation(actor, state);
    if state == GUARD {
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_visible(false);
    }
}

/// The first update: the placement says how many fish the school has.
#[doc(alias = "func_80800280_chpiranha")]
pub fn first_update<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let fish = this.behaviour.placement_value();
    this.ids.set_kind_value(fish);
}

/// A frame: the school bounces off the walls, its centre springs towards the anchor, the state
/// decides on the next anchor, and the fish follow if they were in view.
///
/// # Panics
///
/// If the actor has no marker, or the school no fish data ([`fill_school`]).
#[doc(alias = "func_808002A0_chpiranha")]
pub fn update<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    silence_when_far(world, actor);
    if let Some(guard) = dragging_guard(world, actor) {
        let mut place = world.actors().get(guard).position;
        place.y += DRAG_HEIGHT;
        block_mut::<W, School>(world, actor, 0).place = place;
    }
    bounce_off_walls(world, actor, delta);

    let mut motion = *local_mut::<W, Motion>(world, actor);
    let mut position = world.actors().get(actor).position;
    spring_step(
        delta,
        &motion.anchor,
        &mut position,
        &mut motion.velocity,
        motion.speed,
        CENTRE_NEAR,
        None,
    );
    world.actors_mut().get_mut(actor).position = position;
    *local_mut::<W, Motion>(world, actor) = motion;

    let head = world.main_player_anchor(AnchorId::HEAD);
    let distance = distance_squared_xz(&position, &motion.anchor);
    let reached = distance < REACHED_SQUARED;
    match state_of(world, actor) {
        GUARD => guard(world, actor),
        IDLE => {
            if guard_replaced(world, actor) {
                start_state(world, actor, ROAM);
            }
            if dragging_guard(world, actor).is_some() {
                put_at_place(world, actor);
            }
            if reached {
                retarget_around_place(world, actor);
            }
        }
        ROAM => {
            if reached {
                retarget_around_place(world, actor);
            }
            notice_player(world, actor);
        }
        CHASE => chase(world, actor, &head, distance, delta),
        BITE => bite(world, actor, &head, distance, delta),
        RETREAT => {
            let place = block::<W, School>(world, actor, 0).place;
            local_mut::<W, Motion>(world, actor).anchor = place;
            if school_kind(world, actor) == SchoolKind::Aggressive {
                if player_speed_squared(world) > FAST_SQUARED && reached {
                    start_state(world, actor, ROAM);
                }
            } else {
                if reached {
                    start_state(world, actor, ROAM);
                }
                notice_player(world, actor);
            }
        }
        BOUNCED if reached => {
            let saved = block::<W, School>(world, actor, 0).saved_state;
            start_state(world, actor, AnimationIndex(saved));
        }
        _ => {}
    }

    if block::<W, School>(world, actor, 0).drawn && state_of(world, actor) != GUARD {
        steer_fish(world, actor);
    }
    block_mut::<W, School>(world, actor, 0).drawn = false;
}

/// Ends the school's loop sound when no player it may notice is near.
fn silence_when_far<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sense = &world.framework().player_sense;
    if sense.noticeable_player_within(&position, SOUND_RANGE) {
        return;
    }
    if let Some(source) = world.actors().get(actor).loop_sound {
        world.finish_source(source);
        world.actors_mut().get_mut(actor).loop_sound = None;
        world.store_progress_flag(SCHOOL_HEARD, 0);
    }
}

/// Throws the school back from a wall its next step would meet: it swims away from the wall until
/// it has reached a point in front of it, then goes on in the state it was in.
fn bounce_off_walls<W: PiranhaWorld>(world: &mut W, actor: ActorIndex, delta: f32) {
    let position = world.actors().get(actor).position;
    let velocity = local_mut::<W, Motion>(world, actor).velocity;
    let mut next = Vec3::ZERO;
    scale_into(&mut next, &velocity, delta);
    add_assign(&mut next, &position);
    let mut normal = Vec3::ZERO;
    let hit = world.map_sweep_hit(
        &position,
        &mut next,
        WALL_RADIUS,
        &mut normal,
        WALL_STEPS,
        SurfaceFlags(0),
    );
    if hit.is_none() {
        return;
    }
    normalize(&mut normal);
    let motion = local_mut::<W, Motion>(world, actor);
    let speed = dot(&velocity, &normal) * WALL_BOUNCE;
    scale_into(&mut motion.velocity, &normal, speed);
    scale_into(&mut motion.anchor, &normal, WALL_DISTANCE);
    add_assign(&mut motion.anchor, &position);
    let state = state_of(world, actor);
    if state != BOUNCED {
        block_mut::<W, School>(world, actor, 0).saved_state = state.0;
        start_state(world, actor, BOUNCED);
    }
}

/// Hidden: the school comes out when the actor it guards opens, or at once after the player
/// without one.
fn guard<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let Some(partner) = world.actors().get(actor).partner else {
        block_mut::<W, School>(world, actor, 0).place.y += FREED_RISE;
        start_state(world, actor, CHASE);
        return;
    };
    if dragging_guard(world, actor).is_some() {
        put_at_place(world, actor);
    }
    let guarded = world.actors().of_marker(world.markers(), partner);
    if state_of(world, guarded) != GUARD_OPEN {
        return;
    }
    block_mut::<W, School>(world, actor, 0).place.y += FREED_RISE;
    retarget_around_place(world, actor);
    start_state(world, actor, ROAM);
    let this = world.actors_mut().get_mut(actor);
    this.partner = None;
    this.timer = 0.0;
}

/// Whether the school can bite the player now: it has rested, it has fish left, and the player
/// does not kill them; an aggressive one only bites a player who moves.
fn can_bite<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) -> bool {
    world.actors().get(actor).timer > BITE_PERIOD
        && fish_count(world, actor) > 0
        && world.framework().player_sense.movement_class() != FISH_KILLER.0
        && (school_kind(world, actor) != SchoolKind::Aggressive
            || player_speed_squared(world) > BITE_SPEED_SQUARED)
}

/// Bites the player.
fn hit_player<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    world.main_player_hit(BITE_HIT, HitSource::Unlocated { side: 1 });
    world.actors_mut().get_mut(actor).timer -= BITE_PERIOD;
}

/// The point above the player's head the school aims at.
fn above(head: &Vec3) -> Vec3 {
    Vec3::new(head.x, head.y + AIM_HEIGHT, head.z)
}

/// After the player: an aggressive school heads them off and gets faster, any other keeps to its
/// speed. A school that has reached the player bites.
fn chase<W: PiranhaWorld>(
    world: &mut W,
    actor: ActorIndex,
    head: &Vec3,
    distance: f32,
    delta: f32,
) {
    local_mut::<W, Motion>(world, actor).anchor = above(head);
    let caught = if school_kind(world, actor) == SchoolKind::Aggressive {
        world.actors_mut().get_mut(actor).timer += delta;
        if distance < REACHED_SQUARED && can_bite(world, actor) {
            hit_player(world, actor);
        }
        if distance > REACHED_SQUARED {
            let mut ahead = Vec3::ZERO;
            set_xz_direction(&mut ahead, world.main_player_yaw(), LEAD);
            let motion = local_mut::<W, Motion>(world, actor);
            add_assign(&mut motion.anchor, &ahead);
            if motion.speed < CHASE_SPEED_MAX {
                motion.speed *= SPEED_UP;
            }
        }
        if distance > FAR_SQUARED {
            let motion = local_mut::<W, Motion>(world, actor);
            if motion.speed < CHASE_SPEED_MAX {
                motion.speed *= SPEED_UP;
            } else if motion.speed > CHASE_SPEED {
                motion.speed *= SPEED_DOWN;
            }
        }
        distance < CAUGHT_SQUARED
    } else {
        let motion = local_mut::<W, Motion>(world, actor);
        if motion.speed < CHASE_SPEED {
            motion.speed += CHASE_SPEED_STEP;
        } else if motion.speed > CHASE_SPEED {
            motion.speed -= CHASE_SPEED_STEP;
        }
        distance < REACHED_SQUARED
    };
    if caught {
        retarget_school(world, actor, head, PLAYER_RADIUS);
        start_state(world, actor, BITE);
    }
    maybe_give_up(world, actor);
}

/// At the player: the school bites or loses its fish, one by one, and goes after a player who
/// moves.
fn bite<W: PiranhaWorld>(world: &mut W, actor: ActorIndex, head: &Vec3, distance: f32, delta: f32) {
    world.actors_mut().get_mut(actor).timer += delta;
    if can_bite(world, actor) {
        hit_player(world, actor);
    }
    let killed = world.framework().player_sense.movement_class() == FISH_KILLER.0;
    if world.actors().get(actor).timer > KILL_PERIOD && killed {
        lose_fish(world, actor);
    }
    if fish_count(world, actor) == 0 {
        let marker = marker_of(world, actor);
        world.framework_mut().mark_marker_for_deletion(marker);
    }
    if distance < REACHED_SQUARED {
        retarget_school(world, actor, &above(head), PLAYER_RADIUS);
    }
    if distance > REACHED_SQUARED || player_speed_squared(world) > 0.0 {
        start_state(world, actor, CHASE);
    } else {
        maybe_give_up(world, actor);
    }
}

/// The last fish dies with a splash. The count wraps when there is none.
fn lose_fish<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let count = this.ids.kind_value();
    this.ids.set_kind_value(count.wrapping_sub(1));
    if count == 0 {
        return;
    }
    let mut point = this.position;
    let last = &block::<W, School>(world, actor, 0).fish[count as usize - 1];
    add_assign(&mut point, &last.offset);
    splash(world, &point);
    world.actors_mut().get_mut(actor).timer -= KILL_PERIOD;
}

/// The square of the main player's speed.
#[doc(alias = "func_80800CAC_chpiranha")]
pub fn player_speed_squared<W: PiranhaWorld>(world: &mut W) -> f32 {
    let velocity = world.main_player_velocity();
    velocity.x * velocity.x + velocity.y * velocity.y + velocity.z * velocity.z
}

/// A target at random in the cube of `radius`, farther on the ground plane than the radius from
/// `origin` if one is found in a few tries, and a speed between two bounds.
#[doc(alias = "func_80800CEC_chpiranha")]
pub fn draw_target<W: PiranhaWorld>(
    world: &mut W,
    origin: &Vec3,
    radius: f32,
    (slowest, fastest): (f32, f32),
) -> (Vec3, f32) {
    let mut target = point_in_cube(world, radius);
    let mut tries = 1;
    while tries < TARGET_TRIES && distance_squared_xz(origin, &target) < radius * radius {
        target = point_in_cube(world, radius);
        tries += 1;
    }
    (target, world.next_float_in(slowest, fastest))
}

/// A point at random in the cube of `radius`.
fn point_in_cube<W: PiranhaWorld>(world: &mut W, radius: f32) -> Vec3 {
    let x = world.next_float_in(-radius, radius);
    let y = world.next_float_in(-radius, radius);
    let z = world.next_float_in(-radius, radius);
    Vec3::new(x, y, z)
}

/// Gives a fish another target and speed, by the school's state.
///
/// # Panics
///
/// If the school has no such fish.
#[doc(alias = "func_80800DD0_chpiranha")]
pub fn retarget_fish<W: PiranhaWorld>(world: &mut W, actor: ActorIndex, index: usize) {
    let state = state_of(world, actor);
    let radius = match state {
        GUARD => HIDDEN_RADIUS,
        BITE if school_kind(world, actor) != SchoolKind::Aggressive => BITE_FISH_RADIUS,
        CHASE => CHASE_FISH_RADIUS,
        _ => FISH_RADIUS,
    };
    let speeds = match state {
        GUARD => HIDDEN_SPEEDS,
        IDLE => IDLE_FISH_SPEEDS,
        _ => FISH_SPEEDS,
    };
    let offset = block::<W, School>(world, actor, 0).fish[index].offset;
    let (target, speed) = draw_target(world, &offset, radius, speeds);
    let fish = &mut block_mut::<W, School>(world, actor, 0).fish[index];
    fish.target = target;
    fish.speed = speed;
}

/// Gives the school's centre another anchor around `point`, and another speed, by the state.
#[doc(alias = "func_80800EFC_chpiranha")]
pub fn retarget_school<W: PiranhaWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    radius: f32,
) {
    let mut offset = Vec3::ZERO;
    subtract(&mut offset, &world.actors().get(actor).position, point);
    let (radius, speeds) = match state_of(world, actor) {
        GUARD => (HIDDEN_RADIUS, HIDDEN_SPEEDS),
        RETREAT => (radius, RETREAT_SPEEDS),
        _ => (radius, CENTRE_SPEEDS),
    };
    let (target, speed) = draw_target(world, &offset, radius, speeds);
    let motion = local_mut::<W, Motion>(world, actor);
    add(&mut motion.anchor, &target, point);
    motion.speed = speed;
}

/// Gives the school's centre another anchor around its place.
fn retarget_around_place<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let place = block::<W, School>(world, actor, 0).place;
    retarget_school(world, actor, &place, PLACE_RADIUS);
}

/// Makes the school's fish, as many as the actor counts, and gives them and the centre their first
/// targets.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8080106C_chpiranha")]
pub fn fill_school<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let count = fish_count(world, actor);
    let this = world.actors_mut().get_mut(actor);
    let school: &mut School = this.local_data[0].or_default();
    school.fish = vec![Fish::default(); count];
    for index in 0..count {
        let offset = if school_kind(world, actor) == SchoolKind::Wide {
            point_in_cube(world, FISH_RADIUS)
        } else {
            FISH_START
        };
        block_mut::<W, School>(world, actor, 0).fish[index].offset = offset;
        retarget_fish(world, actor, index);
    }
    local_mut::<W, Motion>(world, actor).velocity = Vec3::new(0.0, 1.0, 0.0);
    retarget_around_place(world, actor);
}

/// Gives a vector of `length` the length `new_length`; one without a length stays.
#[doc(alias = "func_80801210_chpiranha")]
pub fn rescale(vector: &mut Vec3, length: f32, new_length: f32) {
    if length != 0.0 {
        scale_assign(vector, new_length / length);
    }
}

/// The acceleration of a spring from `position` towards `target`: a multiple of the top speed,
/// the larger one within twice `near`.
pub fn spring_acceleration(target: &Vec3, position: &Vec3, top_speed: f32, near: f32) -> Vec3 {
    let mut acceleration = Vec3::ZERO;
    subtract(&mut acceleration, target, position);
    let distance = length(&acceleration);
    let strength = if distance < near + near {
        NEAR_ACCELERATION
    } else {
        FAR_ACCELERATION
    };
    rescale(&mut acceleration, distance, strength * top_speed);
    acceleration
}

/// A step of a spring ([`spring_acceleration`]): `position` moves by the velocity, which gets no
/// longer than `top_speed`. With a heading, that becomes the way it moves.
#[doc(alias = "func_80801250_chpiranha")]
pub fn spring_step(
    delta: f32,
    target: &Vec3,
    position: &mut Vec3,
    velocity: &mut Vec3,
    top_speed: f32,
    near: f32,
    heading: Option<&mut Heading>,
) {
    let acceleration = spring_acceleration(target, position, top_speed, near);
    for (place, speed, gain) in [
        (&mut position.x, &mut velocity.x, acceleration.x * delta),
        (&mut position.y, &mut velocity.y, acceleration.y * delta),
        (&mut position.z, &mut velocity.z, acceleration.z * delta),
    ] {
        *place += *speed * delta + gain * delta;
        *speed += gain;
    }
    let speed = length(velocity);
    if top_speed < speed {
        rescale(velocity, speed, top_speed);
    }
    if let Some(heading) = heading {
        let mut angles = Vec3::ZERO;
        pitch_and_yaw_between_points(velocity, &Vec3::ZERO, &mut angles);
        heading.pitch = angles.x;
        heading.yaw = angles.y;
    }
}

/// A step of every fish; one that has reached its target gets another.
///
/// # Panics
///
/// If the school has fewer fish than the actor counts.
#[doc(alias = "func_80801420_chpiranha")]
pub fn steer_fish<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    for index in 0..fish_count(world, actor) {
        let fish = &mut block_mut::<W, School>(world, actor, 0).fish[index];
        spring_step(
            delta,
            &fish.target,
            &mut fish.offset,
            &mut fish.velocity,
            fish.speed,
            FISH_NEAR,
            Some(&mut fish.heading),
        );
        if distance_squared_xz(&fish.offset, &fish.target) < REACHED_SQUARED {
            retarget_fish(world, actor, index);
        }
    }
}

/// Whether a player the school may notice is near it.
fn player_near<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let position = world.actors().get(actor).position;
    let sense = &world.framework().player_sense;
    sense.noticeable_player_within(&position, NOTICE_RANGE)
}

/// Goes after a player who is near and in the school's territory.
#[doc(alias = "func_80801508_chpiranha")]
pub fn notice_player<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    if world.player_in_territory(actor) && player_near(world, actor) {
        start_state(world, actor, CHASE);
    }
}

/// Turns back from a player who left the territory or got away; an aggressive school from one who
/// has been slow for long.
#[doc(alias = "func_8080154C_chpiranha")]
pub fn maybe_give_up<W: PiranhaWorld>(world: &mut W, actor: ActorIndex) {
    let mut gives_up = !world.player_in_territory(actor);
    if school_kind(world, actor) != SchoolKind::Aggressive {
        gives_up |= !player_near(world, actor);
    } else if player_speed_squared(world) < SLOW_SQUARED {
        let patience = world.next_int_in(PATIENCE_MIN, PATIENCE_MAX) as f32;
        let this = world.actors_mut().get_mut(actor);
        if patience < this.timer {
            this.timer = 0.0;
            gives_up = true;
        }
    }
    if gives_up {
        start_state(world, actor, RETREAT);
        retarget_around_place(world, actor);
    }
}

/// Whether the actor the school guarded is gone: the school has no guard, or its marker belongs to
/// another actor by now.
#[doc(alias = "func_80801638_chpiranha")]
pub fn guard_replaced<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).partner.is_none_or(|guard| {
        let number = world.markers().get(guard).stamp.number();
        i32::from(number) != block::<W, School>(world, actor, 0).guard_number
    })
}

/// The splash of a killed fish.
#[doc(alias = "func_80801690_chpiranha")]
pub fn splash<W: PiranhaWorld>(world: &mut W, point: &Vec3) {
    let script = world.content().enemies.piranha.splash;
    world.create_from_script(point, None, 1.0, 1, script);
}

/// Looks for an actor to guard and makes it the school's partner if it is near enough; returns the
/// nearest one, near enough or not.
#[doc(alias = "func_808016D0_chpiranha")]
pub fn find_guard<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> Option<ActorIndex> {
    let position = world.actors().get(actor).position;
    let [first, others @ ..] = GUARDED;
    let mut nearest = nearest_to_point(world.framework(), &position, Some(first), None);
    for id in others {
        let found = nearest_to_point(world.framework(), &position, Some(id), None);
        if found.actor.is_none() {
            continue;
        }
        // The first one found keeps the distance 0 of the empty search.
        nearest.actor = nearest.actor.or(found.actor);
        if found.distance < nearest.distance || nearest.distance > GUARD_RANGE {
            nearest = found;
        }
    }
    let partner = nearest
        .actor
        .filter(|_| nearest.distance <= GUARD_RANGE)
        .and_then(|guard| world.actors().get(guard).marker);
    world.actors_mut().get_mut(actor).partner = partner;
    nearest.actor
}

/// The message hook: activated, the school gets its fish, looks for an actor to guard and takes its
/// place above it, or above where it was put.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8080182C_chpiranha")]
pub fn on_message<W: PiranhaWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _: i32,
) -> i32 {
    if message != Message::ACTIVATED {
        return 0;
    }
    fill_school(world, actor);
    let nearest = find_guard(world, actor);
    let this = world.actors().get(actor);
    let (start, filter, partner) = (this.position, this.collision_filter, this.partner);
    let wide = school_kind(world, actor) == SchoolKind::Wide;
    let guarded = nearest.filter(|_| partner.is_some());
    let mut place = guarded.map_or(start, |guard| world.actors().get(guard).position);
    place.y += if wide { WIDE_HEIGHT } else { HEIGHT };
    world.actors_mut().get_mut(actor).position = place;
    local_mut::<W, Motion>(world, actor).anchor = place;

    let (mut from, mut to, mut normal) = (place, place, Vec3::ZERO);
    from.y += FLOOR_ABOVE;
    to.y -= FLOOR_BELOW;
    let floor = world.map_segment_hit(&from, &mut to, &mut normal, SurfaceFlags(filter));
    let guard_number = partner.map_or(0, |guard| world.markers().get(guard).stamp.number());
    let school = block_mut::<W, School>(world, actor, 0);
    school.place = place;
    school.floor_height = if floor.is_some() { to.y } else { start.y };
    school.guard_number = i32::from(guard_number);
    school.drawn = true;

    if partner.is_some() {
        world.store_progress_flag(SCHOOL_GUARDS, 1);
    }
    let state = match partner {
        None => ROAM,
        Some(_) if wide => IDLE,
        Some(_) => GUARD,
    };
    start_state(world, actor, state);
    let passive = world.in_cutscene() | world.progress_flag(GameFlag::MAP_STATE_STORE_OFF);
    let this = world.actors_mut().get_mut(actor);
    this.timer = 0.0;
    this.lifecycle.set_kind_latch(passive);
    1
}
