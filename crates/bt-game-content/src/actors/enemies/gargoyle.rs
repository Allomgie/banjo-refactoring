//! The gargoyles of Hailfire Peaks' lava side (`overlays/ch/lava/gargoyle.c`, overlay
//! `chlavagargoyle`, 11 functions): a gargoyle sits on a wall, turns its head to the player and
//! spits a [`fireball`] at a player in range. An egg blows it up. Bottles' revenge can possess it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlavagargoyle_entrypoint_0` | [`info`] |
//! | `func_80800000_chlavagargoyle` | [`first_update`] |
//! | `func_80800054_chlavagargoyle` | [`update`] |
//! | `func_80800394_chlavagargoyle` | [`on_message`] |
//! | `func_8080064C_chlavagargoyle` | [`in_range`] |
//!
//! - **\[D\] The services are one narrow trait.** [`GargoyleServices`] has the callees whose port
//!   items are bound by more than the framework, for the gargoyle and its fireball; the lobbed
//!   shot's are [`LobServices`], the point light's `LightServices`. Everything else is called
//!   directly.
//! - **\[D\] The shot is shared:** the arms of [`on_message`] and of the fireball's update that lob
//!   it are [`lob`]'s two functions.
//! - **\[G\] A fireball that cannot be made panics** (the original writes through NULL). It is
//!   never reached: the fireball's descriptor has the standard constructor, which never fails.

pub mod fireball;
pub mod lob;

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local};
use crate::state::ContentWorld;
use bt_core::math::angle::{turn_towards_damped, yaw_between_points};
use bt_core::math::scalar::{clamp_f32, remap_clamped};
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::{Vec3, add_assign, set_xz_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::{faces_player, squared_distance_to_player};
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{BoneOverridesRef, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::effects::water::BounceHook;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::lighting::light_list::LightId;
use bt_render::model::bone_overrides::OverrideKind;
use bt_render::particles::manager::EmitterId;
use fireball::{FIREBALL, FireballData};
use lob::{LobArc, LobServices};

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;

/// The overlay `chlavagargoyle`'s place in the overlay table.
pub const OVERLAY: u16 = 589;
/// The descriptor of the gargoyle (`D_80800D7C_chlavagargoyle`).
pub const GARGOYLE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0D7C);
/// The gargoyle's actor id.
pub const GARGOYLE: ActorId = ActorId(0x401);

/// The gargoyle's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Waiting for a player in range.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Spitting a fireball.
    pub const SPIT: AnimationIndex = AnimationIndex(2);
    /// Blown up.
    pub const DEAD: AnimationIndex = AnimationIndex(3);
}
use state::{DEAD, SPIT, WAIT};

/// The arc of the fireball.
pub const FIREBALL_LOB: LobArc = LobArc {
    speed: 1100.0,
    near: 300.0,
    far: 3000.0,
    low: 100.0,
    high: 600.0,
};

/// The seconds between two shots: at random between the two, or fixed for a possessed gargoyle.
const REST_MIN: f32 = 5.0;
const REST_MAX: f32 = 8.0;
const DRIVEN_REST: f32 = 4.0;
/// The button a possessed gargoyle spits by.
const SPIT_BUTTON: i32 = 1;
/// The squared distances to the player between which the gargoyle spits, and how far the player may
/// be off its pitch and yaw.
const NEAR_SQUARED: f32 = 90_000.0;
const FAR_SQUARED: f32 = 9_000_000.0;
const PITCH_TOLERANCE: f32 = 45.0;
const YAW_TOLERANCE: f32 = 75.0;
/// Where in the animation the fireball leaves the mouth.
const SPIT_MARK: f32 = 0.18;
/// The roar rises up to the first mark of the animation and falls from the second on.
const ROAR_RISE_END: f32 = 0.35;
const ROAR_FALL_START: f32 = 0.65;
const ROAR_RANGE: i32 = 2500;
/// The spit's sound and its distances, packed.
const SPIT_SOUND: i32 = 0xA63B_5DD1_u32 as i32;
const SPIT_DISTANCES: i32 = 0x0FA0_00FA;
/// The two sounds of an explosion (the gargoyle's and its fireball's) and their distances, packed.
const EXPLOSION_SOUNDS: [i32; 2] = [0x7FFB_5C13, 0x7FFB_5C17];
const EXPLOSION_DISTANCES: i32 = 0x04B0_00FA;
/// The head: its bone, the room for overrides, and how far it turns to either side.
const HEAD_BONE: u8 = 0x12;
const HEAD_OVERRIDES: u32 = 2;
const HEAD_RANGE: f32 = 75.0;
/// The head's turn towards the player: the share of the way, the dead zone and the largest step.
const HEAD_TURN: f32 = 0.5;
const HEAD_DEAD_ZONE: f32 = 1.0;
const HEAD_MAX_STEP: f32 = 7.0;
/// The gargoyle blows up around a point this far behind it, into the pieces of this model, with
/// this set of bounce sounds.
const EXPLOSION_BEHIND: f32 = 400.0;
const PIECES_MODEL: i32 = 0x902;
const PIECES_SOUND_SET: i32 = 2;
const DEBRIS_COUNT: i32 = 2;

/// The gargoyle's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GargoyleLocal {
    /// Words 0 to 2: the point the debris script is given. The gargoyle never writes it.
    pub debris_point: Vec3,
}

impl KindState for GargoyleLocal {}

/// The ROM content of the gargoyle and its fireball.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GargoyleData {
    /// `D_80800D2C_chlavagargoyle`: the roar of the spit animation.
    pub roar: SoundScriptRef,
    /// `D_80800D3C_chlavagargoyle`: the debris of the blown up gargoyle.
    pub debris_script: ParticleScriptRef,
    /// The fireball's content.
    pub fireball: FireballData,
}

/// What the gargoyle and its fireball reach of the rest of the game besides the lobbed shot's
/// services and the point lights: one method per callee that leaves the content, with the port
/// item and its bound.
pub trait GargoyleServices: LobServices {
    /// `func_800F5A00`: where a player is (`PlayerWorld::player_position_of`; bound `PlayerWorld`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F6478`: whether the actors may notice a player
    /// (`player::lifecycle::queries::is_noticeable`; bound `PlayersState + PlayerWorld +
    /// PlayerCollisionWorld + ManagerWorld`).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_8010C908`: pushes the players out of the actor's scaled model
    /// (`physics::push_out::push_players_out_of_actor_scaled`; bound `PhysicsEnv`).
    fn push_players_out_of_actor_scaled(&mut self, actor: ActorIndex, centre: &Vec3);
    /// `func_80105010`: looks for the floor ahead of the actor (`floor::probe_floor_ahead`; bound
    /// `ActorWorld + SpatialWorld`).
    fn probe_floor_ahead(&mut self, actor: ActorIndex) -> bool;
    /// The frame's time, which the timers and the flight read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_8001210C`: the frame counter masked (`FrameCounter::masked`; bound `EngineWorld`).
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC128`: a random integer between two bounds (`Rng::next_int_in`; bound
    /// `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_80101F24`: how far the actor's animation has run, 0 to 1
    /// (`animation::playback::timer`; bound `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time in this frame
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80102424`: plays an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `_subaddiejoy_entrypoint_6`: the frames a button of the actor's controller has been held
    /// (`kit::joy::button_frames`; bound `JoyWorld`).
    fn button_frames(&mut self, actor: ActorIndex, button: i32) -> i32;
    /// `_subaddieaudioloop_entrypoint_0`: sets the pitch of the actor's loop sound
    /// (`kit::audio::set_loop_pitch`; bound `ActorWorld + SoundWorld`).
    fn set_loop_pitch(&mut self, actor: ActorIndex, pitch: f32);
    /// `_subaddieaudioloop_entrypoint_2`: stops the actor's loop sound
    /// (`kit::audio::stop_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn stop_loop_sound(&mut self, actor: ActorIndex);
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool;
    /// `_subaddieaudioloop_entrypoint_5`: as `update_loop_sound`, only within a range of the
    /// player (`kit::audio::update_loop_sound_in_range`; bound `ActorWorld + SoundWorld +
    /// PlayerWorld + CutsceneWorld + ViewWorld`).
    fn update_loop_sound_in_range(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        range: Option<i32>,
        sound: SoundScriptRef,
    );
    /// `func_800C4140`: plays a packed sound at a position
    /// (`SoundWorld::play_packed_positional_sound`; bound `SoundWorld`).
    fn play_packed_positional_sound(
        &mut self,
        packed_sound: i32,
        position: &Vec3,
        packed_distances: i32,
    );
    /// `func_80108B04`: queues the message `AFTER_LOOP` for an actor (`spawn::defer_message`;
    /// bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_8010262C`: the bone overrides of a marker's bone matrices, cleared
    /// (`animation::posing::bone_overrides_of`; bound `ActorWorld + ModelRenderWorld`).
    fn bone_overrides_of(&mut self, marker: MarkerId, capacity: u32) -> Option<BoneOverridesRef>;
    /// `func_800E0AFC`: adds an override of a bone (`ModelRenderWorld::add_bone_override`; bound
    /// `ModelRenderWorld`).
    fn add_bone_override(
        &mut self,
        overrides: Option<BoneOverridesRef>,
        kind: OverrideKind,
        bone: u8,
        weight: f32,
        value: Vec3,
    );
    /// `func_80103EAC`: the radius of the actor's model times its scale
    /// (`metrics::scaled_model_radius`; bound `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;
    /// `_chskeletonexplode_entrypoint_6`: blows an actor up around a point into the pieces of a
    /// model posed by an animation (`exploder::skeleton::explode_skeleton`; bound
    /// `ExploderBounds`).
    fn explode_skeleton(&mut self, actor: ActorIndex, position: &Vec3, models: [i32; 2]);
    /// `_chskeletonexplode_entrypoint_4`: selects the bounce sounds of an exploder's pieces
    /// (`exploder::skeleton::set_skeleton_sound_set`; bound `ExploderBounds`).
    fn set_skeleton_sound_set(&mut self, exploder: ActorIndex, set: i32);
    /// `func_80107070`: sets the actor's respawn state (`respawn::set_respawn_state`; bound
    /// `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld +
    /// TriggerWorld`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;
    /// `func_800B53A4`: a new emitter with room for some particles (`EmitterManager::add`; bound
    /// `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA544`: the function an emitter runs where a particle's last bounce ends
    /// (`EmitterSettings::set_last_bounce_callback`; bound `ParticleWorld`).
    fn set_bounce_hook(&mut self, emitter: EmitterId, hook: BounceHook<Self>);
    /// `func_800BABB8`: runs a particle script on an emitter
    /// (`ParticleWorld::run_particle_script`; bound `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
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
    /// `func_800BF340`: the surface of the map the way from `from` to `towards`, `length` longer,
    /// meets; `towards` and `normal` become the point and the normal of the hit
    /// (`spatial::map_query::map_ray_hit`; bound `MapQueryWorld`).
    fn map_ray_hit(
        &mut self,
        from: &Vec3,
        towards: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
        length: f32,
    ) -> Option<TriangleHit>;
    /// `_chlightfader_entrypoint_1`: fades a light out over a time
    /// (`EffectsWorld::fade_out_light`; bound `EffectsWorld`).
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
}

/// What the gargoyle's and the fireball's functions need of the world.
pub trait GargoyleWorld: GargoyleServices + LightServices + ContentWorld {}

impl<W: GargoyleServices + LightServices + ContentWorld> GargoyleWorld for W {}

/// The kinds of the module: the gargoyle and its fireball.
pub fn gargoyle_kinds<W: GargoyleWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(GARGOYLE, entry()), (FIREBALL, fireball::entry())]
}

/// The gargoyle's entry for the registry.
pub fn entry<W: GargoyleWorld>() -> KindEntry<W> {
    KindEntry {
        data: GARGOYLE_DATA,
        info: info::<W>,
    }
}

/// The gargoyle's descriptor: the hooks of this module.
#[doc(alias = "chlavagargoyle_entrypoint_0")]
pub fn info<W: GargoyleWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the gargoyle rests before its first shot, with its head straight.
#[doc(alias = "func_80800000_chlavagargoyle")]
pub fn first_update<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_lifecycle_bit_24(true);
    world.actors_mut().get_mut(actor).timer = world.next_float_in(REST_MIN, REST_MAX);
    world.probe_floor_ahead(actor);
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = this.rotation.y;
}

/// A frame: the gargoyle pushes the players out, spits when it may (unless suspended) and turns its
/// head to the player.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800054_chlavagargoyle")]
pub fn update<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.push_players_out_of_actor_scaled(actor, &position);
    let this = world.actors().get(actor);
    if !this.presentation.presentation_bit_2() {
        match AnimationIndex(this.territory.kind_state()) {
            WAIT => wait(world, actor),
            SPIT => spit(world, actor),
            _ => {}
        }
    }
    turn_head(world, actor);
}

/// Waiting: a possessed gargoyle spits by the button, any other when it has rested.
fn wait<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let spits = if world.actors().get(actor).lifecycle.player_driven() {
        in_range(world, actor) && world.button_frames(actor, SPIT_BUTTON) != 0
    } else {
        let time = *world.frame_time();
        time.step_timer_or_expire(&mut world.actors_mut().get_mut(actor).timer)
            && in_range(world, actor)
    };
    if spits {
        world.play_animation(actor, SPIT);
    }
}

/// Spitting: the roar rises, pauses and falls with the animation, the fireball leaves the mouth at
/// its mark, and at the end the gargoyle rests.
fn spit<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let progress = world.animation_timer(actor);
    if world.is_stopped(actor) {
        let rest = if world.actors().get(actor).lifecycle.player_driven() {
            DRIVEN_REST
        } else {
            world.next_float_in(REST_MIN, REST_MAX)
        };
        world.actors_mut().get_mut(actor).timer = rest;
        world.play_animation(actor, WAIT);
        world.stop_loop_sound(actor);
    } else if progress <= ROAR_RISE_END {
        let pitch = remap_clamped(progress, 0.0, ROAR_RISE_END, 0.8, 0.9);
        roar(world, actor, pitch);
    } else if progress >= ROAR_FALL_START {
        let pitch = remap_clamped(progress, ROAR_FALL_START, 1.0, 0.9, 0.8);
        roar(world, actor, pitch);
    } else {
        world.stop_loop_sound(actor);
    }
    if world.has_passed(actor, SPIT_MARK) && in_range(world, actor) {
        world.defer_message(actor, 0);
        let position = world.actors().get(actor).position;
        world.play_packed_positional_sound(SPIT_SOUND, &position, SPIT_DISTANCES);
    }
}

/// Keeps the roar on at a pitch.
fn roar<W: GargoyleWorld>(world: &mut W, actor: ActorIndex, pitch: f32) {
    let position = world.actors().get(actor).position;
    let sound = world.content().enemies.gargoyle.roar;
    world.update_loop_sound_in_range(actor, &position, true, Some(ROAR_RANGE), sound);
    world.set_loop_pitch(actor, pitch);
}

/// Turns the head's bone towards the main player, as far as it goes. The actor's target yaw is the
/// yaw the head turns to, relative to the body, and its target pitch the yaw the head has.
fn turn_head<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let marker = world.actors().get(actor).marker;
    let marker = marker.expect("the gargoyle has a marker");
    let Some(overrides) = world.bone_overrides_of(marker, HEAD_OVERRIDES) else {
        return;
    };
    let player = world.main_player();
    let target = world.player_position(player);
    let this = world.actors_mut().get_mut(actor);
    let relative =
        normalize_degrees_signed(yaw_between_points(&this.position, &target) - this.rotation.y);
    this.target_yaw = normalize_degrees(clamp_f32(relative, -HEAD_RANGE, HEAD_RANGE));
    let head_yaw = turn_towards_damped(
        this.target_pitch,
        this.target_yaw,
        HEAD_TURN,
        HEAD_DEAD_ZONE,
        HEAD_MAX_STEP,
    );
    this.target_pitch = head_yaw;
    world.add_bone_override(
        Some(overrides),
        OverrideKind::Rotation,
        HEAD_BONE,
        -1.0,
        Vec3::new(0.0, head_yaw, 0.0),
    );
}

/// Whether the main player is one to spit at: in front of the gargoyle, neither too near nor too
/// far, and noticeable.
#[doc(alias = "func_8080064C_chlavagargoyle")]
pub fn in_range<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let squared = squared_distance_to_player(world.framework(), actor) as f32;
    if !faces_player(world.framework(), actor, PITCH_TOLERANCE, YAW_TOLERANCE)
        || !(NEAR_SQUARED..FAR_SQUARED).contains(&squared)
    {
        return false;
    }
    let player = world.main_player();
    world.is_noticeable(player)
}

/// The message hook; 1 for a message the gargoyle handles.
///
/// # Panics
///
/// If the actor has no marker when it is shot, if the message of its pieces names no exploder, and
/// if the fireball cannot be made.
#[doc(alias = "func_80800394_chlavagargoyle")]
pub fn on_message<W: GargoyleWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => spit_fireball(world, actor),
        Message::SHOT => blow_up(world, actor),
        Message::POSSESSED => {
            world.actors_mut().get_mut(actor).timer = DRIVEN_REST;
            world.play_animation(actor, WAIT);
        }
        Message::RELEASED => world.play_animation(actor, WAIT),
        Message::ATTACH_POINT => {
            let radius = world.scaled_model_radius(actor);
            let mut offset = Vec3::ZERO;
            set_xz_direction(&mut offset, world.actors().get(actor).rotation.y, radius);
            offset.y += 2.0 * radius;
            world.replies_mut().set_vector(&offset);
        }
        Message::SKELETON_EXPLODED => scatter_debris(world, actor),
        _ => return 0,
    }
    1
}

/// Makes the fireball and lobs it at the main player.
fn spit_fireball<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let fireball =
        spawn_at_point(world, FIREBALL, &position, 0).expect("gargoyle: fireball spawn failed");
    let player = world.main_player();
    let target = world.player_position(player);
    lob::launch(world, fireball, &target, &FIREBALL_LOB);
}

/// The gargoyle blows up around a point behind it and vanishes.
fn blow_up<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let marker = this.marker.expect("the gargoyle has a marker");
    let mut centre = Vec3::ZERO;
    set_xz_direction(&mut centre, this.rotation.y - 180.0, EXPLOSION_BEHIND);
    add_assign(&mut centre, &this.position);
    let animation = i32::from(world.markers().get(marker).animation);
    world.explode_skeleton(actor, &centre, [PIECES_MODEL, animation]);
    world.set_respawn_state(actor, RespawnState::VANISHING);
    world.play_animation(actor, DEAD);
}

/// The explosion's pieces are there: they get their bounce sounds, and the debris and the sounds of
/// the explosion follow.
fn scatter_debris<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let Some(ReplyRef::Marker(exploder)) = world.replies().pointer() else {
        panic!("the message of a skeleton explosion names its exploder");
    };
    let exploder = world.actors().of_marker(world.markers(), exploder);
    world.set_skeleton_sound_set(exploder, PIECES_SOUND_SET);
    let position = world.actors().get(actor).position;
    let point = local::<W, GargoyleLocal>(world, actor).debris_point;
    let script = world.content().enemies.gargoyle.debris_script;
    world.create_from_script(&position, Some(&point), 1.0, DEBRIS_COUNT, script);
    play_explosion(world, &position);
}

/// The two sounds of an explosion.
fn play_explosion<W: GargoyleWorld>(world: &mut W, position: &Vec3) {
    for sound in EXPLOSION_SOUNDS {
        world.play_packed_positional_sound(sound, position, EXPLOSION_DISTANCES);
    }
}
