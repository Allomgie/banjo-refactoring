//! The stone dart gun heads (`overlays/ch/stonedartgunhead.c`, overlay `chstonedartgunhead`, 13
//! functions): a head on a base prop rises when the player comes within the base's reach, turns to
//! the player and fires [`dart`]s; it sinks back when the player leaves. Struck on its top it spins
//! until it is dazed, an egg crumbles it. Bottles' revenge can possess it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chstonedartgunhead_entrypoint_0` | [`info`] |
//! | `func_80800000_chstonedartgunhead` | [`first_update`] |
//! | `func_808000A8_chstonedartgunhead` | [`fire_dart`] |
//! | `func_808001B4_chstonedartgunhead` | [`spin`] |
//! | `func_80800224_chstonedartgunhead` | [`set_state`] |
//! | `func_80800364_chstonedartgunhead` | [`update`] |
//! | `func_80800908_chstonedartgunhead` | [`crumble`] |
//! | `func_80800AA4_chstonedartgunhead` | [`on_message`] |
//! | `func_80800B6C_chstonedartgunhead` | [`draw`] |
//!
//! - **\[D\] The services are one narrow trait.** [`StoneDartGunServices`] has the callees whose
//!   port items are bound by more than the framework, for the gun and its dart; everything else is
//!   called directly.
//! - **\[E\] The spin has no frame time:** its steps are per frame, as in the original.
//! - **\[G\] A gun without a base prop and a dart that cannot be made panic** (the original reads
//!   and writes through NULL). The second is never reached: the dart's descriptor has the standard
//!   constructor, which never fails.

pub mod dart;

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::pitch_between_points;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{clamp_f32, remap_unchecked};
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::{Vec3, distance_xz};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::markers::{MarkerId, prop_position_f32};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::props::NodePropRef;
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;
use dart::{DART, DartData};

#[cfg(test)]
mod tests;

/// The overlay `chstonedartgunhead`'s place in the overlay table.
pub const OVERLAY: u16 = 475;
/// The descriptor of the gun head (`D_80800F10_chstonedartgunhead`).
pub const STONE_DART_GUN_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0F10);
/// The gun head's actor id.
pub const STONE_DART_GUN: ActorId = ActorId(0x113);
/// The id of the prop the head sits on: its distance is the gun's reach, its parameter the aims
/// per shot and the darts' speed.
pub const BASE_PROP: i32 = 0x122;

/// The gun head's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Sunk into the base.
    pub const DORMANT: AnimationIndex = AnimationIndex(1);
    /// Rising.
    pub const RISE: AnimationIndex = AnimationIndex(2);
    /// Turning to the player.
    pub const AIM: AnimationIndex = AnimationIndex(3);
    /// Firing a dart.
    pub const FIRE: AnimationIndex = AnimationIndex(4);
    /// Sinking back.
    pub const RETRACT: AnimationIndex = AnimationIndex(5);
    /// Struck: spinning faster and faster.
    pub const SPIN_UP: AnimationIndex = AnimationIndex(6);
    /// Spinning on, then slower and slower.
    pub const SPIN_DOWN: AnimationIndex = AnimationIndex(7);
    /// Dazed by the spin.
    pub const DAZED: AnimationIndex = AnimationIndex(8);
    /// The head's table has an animation for it, but nothing in the overlay puts the head into this
    /// state and the update does nothing in it. A strike leaves it alone, as it does a spinning or a
    /// dazed head.
    pub const UNENTERED: AnimationIndex = AnimationIndex(9);
}
use state::{AIM, DAZED, DORMANT, FIRE, RETRACT, RISE, SPIN_DOWN, SPIN_UP, UNENTERED};

/// The column around the head that keeps the players out, and how far above and below the head the
/// player is noticed.
const COLUMN_TOP: i32 = 0x154;
const COLUMN_RADIUS: i32 = 0x64;
const HEIGHT_BAND: i32 = 400;
/// The head's largest turn in a frame, how many degrees the stick at its end turns it, and how far
/// the player may be off its yaw when it fires.
const TURN_STEP: f32 = 4.0;
const STICK_TURN: f32 = 4.0;
const AIM_TOLERANCE: f32 = 15.0;
/// The button a possessed gun fires by, and where in the animation it may fire again.
const FIRE_BUTTON: i32 = 1;
const REFIRE_MARK: f32 = 0.2;
/// Marks of the animations: the head is up, the dart leaves, the animation is over.
const RISEN_MARK: f32 = 0.856;
const DART_MARK: f32 = 0.052;
const END_MARK: f32 = 0.999;
/// The marks of the shot's three sounds.
const SHOT_SOUND_MARKS: [f32; 3] = [0.45, 0.7, 0.989];
/// The seconds until the next shot, of the spin before it slows, and of the daze.
const FIRE_SECONDS: f32 = 0.75;
const SPIN_SECONDS: f32 = 1.159_988_4;
const DAZED_SECONDS: f32 = 20.0;
/// The spin in degrees per frame: at the start, its largest, and how it grows and shrinks.
const SPIN_START: f32 = 20.0;
const SPIN_LIMIT: f32 = 87.0;
const SPIN_GAIN: f32 = 7.444_444_7;
const SPIN_LOSS: f32 = 1.74;
/// The seconds the turning sound stays on after a turn.
const TURN_SOUND_SECONDS: f32 = 0.2;
/// The dart: how high above the head it starts (for a scale of 1), how high above the player's
/// position it aims, how steep it may fly, and its speed in units per second for one unit of the
/// base's parameter.
const MUZZLE_HEIGHT: f32 = 104.0;
const TARGET_HEIGHT: f32 = 60.0;
const DART_PITCH_RANGE: f32 = 10.0;
const DART_SPEED_UNIT: f32 = 0.125;
const FRAMES_PER_SECOND: f32 = 30.0;
/// The contact kind of a strike on the head's top.
const TOP_CONTACT: u32 = 1;
/// The crumbling head: its layers, the lowest one's height (for a scale of 1), the distance between
/// two, how much smaller the next one is, the pieces of each and how far below the head they land.
const LAYERS: usize = 4;
const FIRST_LAYER_HEIGHT: f32 = 70.0;
const LAYER_DISTANCE: f32 = 115.0;
const LAYER_SHRINK: f32 = 0.19;
const LAYER_PIECES: i32 = 8;
const PIECES_FLOOR: f32 = 5.0;
/// The crumbling's sound: id, pitch, volume, near and far distance.
const CRUMBLE_SOUND: i32 = 0x413;
const CRUMBLE_PITCH: f32 = 0.7;
const CRUMBLE_VOLUME: i32 = 0x7D00;
const CRUMBLE_NEAR: f32 = 1250.0;
const CRUMBLE_FAR: f32 = 2500.0;

/// The gun head's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DartGunLocal {
    /// Word 0: the horizontal distance to the base prop, within which the player is noticed.
    pub reach: f32,
    /// Word 1: how often the gun must have the player in its sight before it fires.
    pub aims_per_shot: f32,
    /// Word 2: how often it has had since the last shot.
    pub aims: f32,
    /// Word 3, which the gun does not use.
    pub unused: f32,
    /// Word 4: the darts' speed, as the base's parameter gives it.
    pub dart_speed: f32,
    /// Word 5: the direction of the spin, 1 or -1.
    pub spin_direction: f32,
    /// Word 6: the spin's speed in degrees per frame.
    pub spin_speed: f32,
    /// Word 7: the seconds the turning sound stays on.
    pub turn_sound_time: f32,
}

impl KindState for DartGunLocal {}

/// The ROM content of the gun head and its dart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoneDartGunData {
    /// `D_80800E78_chstonedartgunhead`: the dart leaves the gun.
    pub fire_sound: SoundScriptRef,
    /// `D_80800E80_chstonedartgunhead`, `D_80800E8C_chstonedartgunhead`,
    /// `D_80800E9C_chstonedartgunhead`: the three sounds of the firing animation.
    pub shot_sounds: [SoundScriptRef; 3],
    /// `D_80800EAC_chstonedartgunhead`: the loop sound of the turning head.
    pub turn_sound: SoundScriptRef,
    /// `D_80800EBC_chstonedartgunhead`, `D_80800EE0_chstonedartgunhead`: the pieces and the dust of
    /// a layer of the crumbling head.
    pub crumble_scripts: [ParticleScriptRef; 2],
    /// The dart's content.
    pub dart: DartData,
}

/// What the gun head and its dart reach of the rest of the game: one method per callee that leaves
/// the content, with the port item and its bound.
pub trait StoneDartGunServices: ActorWorld {
    /// `func_8010C820`: pushes the players out of a column around the actor
    /// (`physics::push_out::push_players_out_of_actor_column`; bound `PhysicsEnv`).
    fn push_players_out_of_actor_column(&mut self, actor: ActorIndex, top: i32, radius: i32);
    /// `_gccubesearch_entrypoint_13`: the position of the node prop of an id nearest to a point in
    /// the plane (`spatial::prop_search::nearest_prop_position_by_id_flat`; bound `SpatialState +
    /// ActorWorld`).
    fn nearest_prop_position_by_id_flat(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
    /// `_gccubesearch_entrypoint_1`: the first node prop of an id in the cubes around a point
    /// (`spatial::prop_search::first_prop_with_id_near`; bound `SpatialState + ActorWorld`).
    fn first_prop_with_id_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef>;
    /// The frame's time, which the timers and the dart's flight read (`EngineWorld::frame_time`;
    /// bound `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_80101F24`: how far the actor's animation has run, 0 to 1
    /// (`animation::playback::timer`; bound `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101EE4`: sets how far the actor's animation has run
    /// (`animation::playback::set_timer`; bound `AnimationWorld`).
    fn set_animation_timer(&mut self, actor: ActorIndex, time: f32);
    /// `func_80101E14`: whether the actor's animation has passed a time in this frame
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101FDC`: starts an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80102424`: plays an animation of the kind's table with its flags and makes it the
    /// actor's state (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `_subaddiejoy_entrypoint_6`: the frames a button of the actor's controller has been held
    /// (`kit::joy::button_frames`; bound `JoyWorld`).
    fn button_frames(&mut self, actor: ActorIndex, button: i32) -> i32;
    /// `func_80016068`: the stick of the actor's controller (`kit::joy::stick`; bound `JoyWorld`).
    fn stick(&mut self, actor: ActorIndex) -> [f32; 2];
    /// `_subaddieaudioquick_entrypoint_2`: plays a sound of the actor once at a position
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);
    /// `_subaddieaudioquick_entrypoint_3`: plays a sound once when the actor's animation has passed
    /// a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        time: f32,
    ) -> bool;
    /// `_subaddieaudioloop_entrypoint_0`: sets the pitch of the actor's loop sound
    /// (`kit::audio::set_loop_pitch`; bound `ActorWorld + SoundWorld`).
    fn set_loop_pitch(&mut self, actor: ActorIndex, pitch: f32);
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool;
    /// `func_800C4104`: plays a sound at a position, muffled underwater
    /// (`SoundWorld::play_positional_sound_muffled_underwater`; bound `SoundWorld`).
    fn play_positional_sound_muffled_underwater(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );
    /// `func_80108B04`: queues the message `AFTER_LOOP` for an actor (`spawn::defer_message`;
    /// bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_800E3AA4`: the current view's yaw relative to an angle, 0 to 359
    /// (`bt_render::camera::current::yaw_relative_to`; bound `ViewWorld`).
    fn yaw_relative_to(&mut self, angle: f32) -> i32;
    /// `func_800BABB8`: runs a particle script on an emitter, a new one for the default id
    /// (`ParticleWorld::run_particle_script`; bound `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800BA4D0`: the height an emitter's particles bounce at (`EmitterSettings::set_min_y`;
    /// bound `ParticleWorld`).
    fn set_emitter_min_y(&mut self, emitter: EmitterId, min_y: i16);
    /// `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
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
    /// `func_800DF744`: sets the shown state of a part of the model
    /// (`ModelSettings::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_80101870`: draws the actor the standard way (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
}

/// What the gun head's and the dart's functions need of the world.
pub trait StoneDartGunWorld: StoneDartGunServices + ContentWorld {}

impl<W: StoneDartGunServices + ContentWorld> StoneDartGunWorld for W {}

/// The kinds of the module: the gun head and its dart.
pub fn stone_dart_gun_kinds<W: StoneDartGunWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(STONE_DART_GUN, entry()), (DART, dart::entry())]
}

/// The gun head's entry for the registry.
pub fn entry<W: StoneDartGunWorld>() -> KindEntry<W> {
    KindEntry {
        data: STONE_DART_GUN_DATA,
        info: info::<W>,
    }
}

/// The gun head's descriptor: the hooks of this module.
#[doc(alias = "chstonedartgunhead_entrypoint_0")]
pub fn info<W: StoneDartGunWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The gun's own marker.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    let marker = world.actors().get(actor).marker;
    marker.expect("the stone dart gun has a marker")
}

/// Stores whether the gun aims, a bit of its marker: the draw shows it, and a gun that spins or is
/// dazed does not.
fn set_aiming<W: ActorWorld>(world: &mut W, actor: ActorIndex, aiming: bool) {
    let marker = marker_of(world, actor);
    let marker = world.markers_mut().get_mut(marker);
    marker.packed.set_marker_bit_13(aiming);
}

/// The first update: the gun takes its reach, its aims per shot and its darts' speed from the base
/// prop.
///
/// # Panics
///
/// If there is no base prop (the original reads through NULL) or the actor has no marker.
#[doc(alias = "func_80800000_chstonedartgunhead")]
pub fn first_update<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let base = world
        .nearest_prop_position_by_id_flat(BASE_PROP, &position)
        .unwrap_or(Vec3::ZERO);
    let prop = world
        .first_prop_with_id_near(BASE_PROP, &base)
        .expect("stone dart gun: no base prop");
    let parameter = world.framework().props.node(prop).parameter;
    let local = local_mut::<W, DartGunLocal>(world, actor);
    local.reach = distance_xz(&position, &base);
    local.aims_per_shot = parameter.high() as f32 + 1.0;
    local.dart_speed = parameter.low() as f32;
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_lifecycle_bit_24(true);
    set_aiming(world, actor, true);
}

/// Fires a dart at the player's chest, no steeper than the gun can.
///
/// # Panics
///
/// If the dart cannot be made.
#[doc(alias = "func_808000A8_chstonedartgunhead")]
pub fn fire_dart<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let dart = spawn_at_actor(world, DART, actor).expect("stone dart gun: dart spawn failed");
    let this = world.actors().get(actor);
    let (position, yaw, scale) = (this.position, this.rotation.y, this.scale);
    let speed = local::<W, DartGunLocal>(world, actor).dart_speed;
    local_mut::<W, Motion>(world, dart).speed = speed * DART_SPEED_UNIT * FRAMES_PER_SECOND;
    let mut target = world.framework().player_sense.position();
    target.y += TARGET_HEIGHT;
    let shot = world.actors_mut().get_mut(dart);
    shot.rotation.y = yaw;
    shot.position.y += MUZZLE_HEIGHT * scale;
    let pitch = normalize_degrees_signed(pitch_between_points(&shot.position, &target));
    shot.rotation.x = clamp_f32(pitch, -DART_PITCH_RANGE, DART_PITCH_RANGE);
    let sound = world.content().enemies.stone_dart_gun.fire_sound;
    world.play_one_shot(actor, &position, sound);
}

/// Keeps the turning sound on if the head has turned by a whole degree since its yaw was
/// `previous`.
///
/// # Panics
///
/// If a yaw does not fit an `i32`.
fn note_turn<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex, previous: f32) {
    let yaw = world.actors().get(actor).rotation.y;
    if truncate_to_i32(previous) != truncate_to_i32(yaw) {
        local_mut::<W, DartGunLocal>(world, actor).turn_sound_time = TURN_SOUND_SECONDS;
    }
}

/// One frame of the spin.
#[doc(alias = "func_808001B4_chstonedartgunhead")]
pub fn spin<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let local = local::<W, DartGunLocal>(world, actor);
    let step = local.spin_direction * local.spin_speed;
    let this = world.actors_mut().get_mut(actor);
    let previous = this.rotation.y;
    this.rotation.y = normalize_degrees(previous + step);
    note_turn(world, actor, previous);
}

/// Puts the gun into a state: plays its animation and sets what the state starts with. A gun that
/// was dazed is active in its kind's radius again, one that starts to spin is active everywhere.
#[doc(alias = "func_80800224_chstonedartgunhead")]
pub fn set_state<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    if state_of(world, actor) == DAZED {
        reset_activity_radius(world, actor, false);
    }
    world.play_animation(actor, state);
    match state_of(world, actor) {
        FIRE => world.actors_mut().get_mut(actor).timer = FIRE_SECONDS,
        AIM | RETRACT => world.set_animation_timer(actor, RISEN_MARK),
        SPIN_UP => {
            let yaw = world.actors().get(actor).rotation.y;
            let from_view = world.yaw_relative_to(yaw);
            let local = local_mut::<W, DartGunLocal>(world, actor);
            local.spin_direction = if from_view < 180 { -1.0 } else { 1.0 };
            local.spin_speed = SPIN_START;
            world.actors_mut().get_mut(actor).timer = SPIN_SECONDS;
            reset_activity_radius(world, actor, true);
        }
        DAZED => world.actors_mut().get_mut(actor).timer = DAZED_SECONDS,
        _ => {}
    }
}

/// The gun's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Whether the player is within the base's reach, not too far above or below the head.
fn player_in_reach<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let reach = truncate_to_i32(local::<W, DartGunLocal>(world, actor).reach);
    let position = world.actors().get(actor).position;
    let sense = &world.framework().player_sense;
    sense.player_within_cylinder(&position, reach, HEIGHT_BAND, -HEIGHT_BAND)
}

/// Whether the actor's timer has run out.
fn timer_is_over<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).timer <= 0.0
}

/// A frame: the gun pushes the players out, does what its state asks and sounds while it turns.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800364_chstonedartgunhead")]
pub fn update<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    world.push_players_out_of_actor_column(actor, COLUMN_TOP, COLUMN_RADIUS);
    let state = state_of(world, actor);
    set_aiming(world, actor, !matches!(state, SPIN_UP | SPIN_DOWN | DAZED));
    match state {
        DORMANT if player_in_reach(world, actor) => set_state(world, actor, RISE),
        RISE if world.has_passed(actor, RISEN_MARK) => set_state(world, actor, AIM),
        AIM => aim(world, actor),
        FIRE => fire(world, actor),
        RETRACT if world.has_passed(actor, END_MARK) => set_state(world, actor, DORMANT),
        SPIN_UP => {
            spin(world, actor);
            let speed = &mut local_mut::<W, DartGunLocal>(world, actor).spin_speed;
            *speed += SPIN_GAIN;
            if *speed > SPIN_LIMIT {
                *speed = SPIN_LIMIT;
                set_state(world, actor, SPIN_DOWN);
            }
        }
        SPIN_DOWN => {
            spin(world, actor);
            if timer_is_over(world, actor) {
                let speed = &mut local_mut::<W, DartGunLocal>(world, actor).spin_speed;
                *speed -= SPIN_LOSS;
                if *speed < 0.0 {
                    set_state(world, actor, DAZED);
                }
            }
        }
        DAZED if timer_is_over(world, actor) => set_state(world, actor, DORMANT),
        _ => {}
    }
    turn_sound(world, actor);
    let time = *world.frame_time();
    time.step_timer(&mut world.actors_mut().get_mut(actor).timer);
}

/// Aiming: the head turns to the player, or by the stick, and fires when the player has been in its
/// sight often enough, or by the button. It retracts when the player leaves.
fn aim<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    if !player_in_reach(world, actor) {
        set_state(world, actor, RETRACT);
        return;
    }
    if world.actors().get(actor).lifecycle.player_driven() {
        turn_by_stick(world, actor);
        if world.button_frames(actor, FIRE_BUTTON) != 0 && timer_is_over(world, actor) {
            set_state(world, actor, FIRE);
        }
        return;
    }
    let yaw = yaw_to_player(world.framework(), actor);
    turn_to(world, actor, yaw);
    if timer_is_over(world, actor)
        && world.actors().get(actor).facing_target(AIM_TOLERANCE)
        && world.framework().player_sense.noticeable() != 0
    {
        let local = local_mut::<W, DartGunLocal>(world, actor);
        local.aims += 1.0;
        if local.aims >= local.aims_per_shot {
            local.aims = 0.0;
            set_state(world, actor, FIRE);
        }
    }
}

/// Firing: the sounds and the dart come at their marks of the animation. A possessed gun turns on
/// and can fire again early.
fn fire<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sounds = world.content().enemies.stone_dart_gun.shot_sounds;
    for (sound, mark) in sounds.into_iter().zip(SHOT_SOUND_MARKS) {
        world.play_one_shot_at(actor, Some(&position), sound, mark);
    }
    if world.actors().get(actor).lifecycle.player_driven() {
        if world.animation_timer(actor) >= REFIRE_MARK
            && timer_is_over(world, actor)
            && world.button_frames(actor, FIRE_BUTTON) != 0
        {
            set_state(world, actor, FIRE);
        }
        turn_by_stick(world, actor);
    }
    if world.has_passed(actor, END_MARK) {
        set_state(world, actor, AIM);
    } else if world.has_passed(actor, DART_MARK) {
        world.defer_message(actor, 0);
    }
}

/// Turns the head by the stick of the player who drives it.
fn turn_by_stick<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let [x, _] = world.stick(actor);
    let yaw = world.actors().get(actor).rotation.y + x * STICK_TURN;
    turn_to(world, actor, yaw);
}

/// Turns the head towards a yaw by one step.
fn turn_to<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex, target_yaw: f32) {
    let this = world.actors_mut().get_mut(actor);
    let previous = this.rotation.y;
    this.target_yaw = target_yaw;
    this.turn_yaw_by(TURN_STEP);
    note_turn(world, actor, previous);
}

/// While the head has turned lately, its sound is on, higher the faster it spins.
fn turn_sound<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex) {
    let local = *local::<W, DartGunLocal>(world, actor);
    if local.turn_sound_time > 0.0 {
        let pitch = remap_unchecked(local.spin_speed, 0.0, SPIN_LIMIT, 0.7, 1.0);
        let position = world.actors().get(actor).position;
        let sound = world.content().enemies.stone_dart_gun.turn_sound;
        world.update_loop_sound(actor, &position, true, sound);
        world.set_loop_pitch(actor, pitch);
        let delta = world.frame_time().delta();
        local_mut::<W, DartGunLocal>(world, actor).turn_sound_time -= delta;
    }
}

/// The gun crumbles in layers, away from its attacker, and goes.
///
/// # Panics
///
/// If the attacker has no prop.
#[doc(alias = "func_80800908_chstonedartgunhead")]
pub fn crumble<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex, attacker: MarkerId) {
    let this = world.actors().get(actor);
    let (position, mut scale) = (this.position, this.scale);
    let from = prop_position_f32(world, attacker);
    let [pieces, dust] = world.content().enemies.stone_dart_gun.crumble_scripts;
    let mut layer = position;
    layer.y += FIRST_LAYER_HEIGHT * scale;
    for _ in 0..LAYERS {
        let emitter = EmitterId::default();
        let emitter = world.run_particle_script(emitter, Some(&layer), Some(&from), scale, pieces);
        world.set_emitter_min_y(emitter, truncate_to_i32(position.y - PIECES_FLOOR) as i16);
        world.spawn_particles(emitter, LAYER_PIECES);
        world.create_from_script(&layer, Some(&from), scale, 1, dust);
        layer.y += LAYER_DISTANCE;
        scale -= LAYER_SHRINK;
    }
    world.play_positional_sound_muffled_underwater(
        CRUMBLE_SOUND,
        CRUMBLE_PITCH,
        CRUMBLE_VOLUME,
        &position,
        CRUMBLE_NEAR,
        CRUMBLE_FAR,
    );
    world.framework_mut().mark_for_deletion(actor);
}

/// The message hook; 1 for a message the gun handles, also for a strike that does nothing. A strike
/// on its top makes the gun spin, unless it spins, is dazed or in the state `UNENTERED`.
///
/// # Panics
///
/// If the actor has no marker when it is struck, if a shot names no marker, and as [`fire_dart`].
#[doc(alias = "func_80800AA4_chstonedartgunhead")]
pub fn on_message<W: StoneDartGunWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => fire_dart(world, actor),
        Message::STRUCK => {
            let state = state_of(world, actor);
            let marker = marker_of(world, actor);
            if !matches!(state, SPIN_UP | SPIN_DOWN | DAZED | UNENTERED)
                && world.markers().get(marker).contact_kind() == TOP_CONTACT
            {
                set_state(world, actor, SPIN_UP);
            }
        }
        Message::SHOT => {
            let attacker = word_marker(argument as u32).expect("a shot names its marker");
            crumble(world, actor, attacker);
        }
        _ => return 0,
    }
    1
}

/// Draws the head, with the part that shows whether it aims.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800B6C_chstonedartgunhead")]
pub fn draw<W: StoneDartGunWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let marker = marker_of(world, actor);
    let aiming = world.markers().get(marker).packed.marker_bit_13();
    world.set_part_selector(2, 1);
    world.set_part_selector(3, 0);
    world.set_part_selector(4, if aiming { 1 } else { 2 });
    world.set_standard_draw(actor, list);
}
