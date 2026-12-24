//! The mortar shell of [Hag 1](super) and its bomblets (`overlays/ch/digger/bossshell.c`).
//!
//! The **shell** is spawned with the point it is to hit and flies there in an arc of 45 degrees,
//! trailing smoke. At the height of that point, or when it is shot, it explodes, and splits into
//! four **bomblets**. A bomblet runs straight on until it hits a wall or is shot, and explodes; one
//! that meets nothing fades out.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggerbossshell_entrypoint_0` | [`shell_entry`] |
//! | `chdiggerbossshell_entrypoint_1` | [`bomblet_entry`] |
//! | `func_80800018_chdiggerbossshell` | [`first_update`] |
//! | `func_808000B4_chdiggerbossshell` | [`update`] |
//! | `func_80800188_chdiggerbossshell` | [`on_message`] |
//! | `func_808001EC_chdiggerbossshell` | [`explode`] |
//! | `func_808002CC_chdiggerbossshell` | [`flash`] |
//! | `func_80800330_chdiggerbossshell` | [`split`] |
//! | `func_8080044C_chdiggerbossshell` | [`bomblet_first_update`] |
//! | `func_8080045C_chdiggerbossshell` | [`bomblet_update`] |
//! | `func_808004C8_chdiggerbossshell` | [`bomblet_on_message`] |
//! | `func_80800504_chdiggerbossshell` | [`bomblet_explode`] |
//!
//! - **The spawn hook** of the descriptors is the framework's own (`func_80107C2C`) and the first
//!   hook of a frame on a path is empty (`func_80102EC0`); the kinds set the others.
//! - **The local block is a [`Motion`]**: the shell's anchor is the point it is to hit, and its speed
//!   is not its own but the one its bomblets get. Who spawns a shell writes both.
//! - **The shell's target yaw** turns the cross of the bomblets away from the player.
//! - **\[D\]** `func_808002CC` is declared to return an `int` but returns nothing, and
//!   `func_80800330` returns its argument for its one caller to delete; both return nothing here.
//! - **\[D\]** `func_80800330` asks for the yaw to the player without the actor, which is still in its
//!   register.

use crate::actor_ids::{HAG1_BOMBLET, HAG1_SHELL};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{Vec3, add_assign_scaled, distance_xz, set_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::{HandlersRef, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

#[cfg(test)]
mod tests;

/// The overlay's number, and the descriptors of the shell and of the bomblet
/// (`D_80800560_chdiggerbossshell`, `D_808005A8_chdiggerbossshell`).
const OVERLAY: u16 = 380;
pub const SHELL_DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_0560);
pub const BOMBLET_DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_05A8);

/// The one state in which a shell flies and a bomblet runs.
const MOVING: u32 = 1;
/// The animation of a shell that has exploded; it splits at the animation's end.
const EXPLODED: AnimationIndex = AnimationIndex(2);

/// The pitch a shell is fired at.
const LAUNCH_PITCH: f32 = 45.0;
/// The gravity of the shell, in units per second squared.
const GRAVITY: f32 = 9800.0;
/// The turn from the direction of the flight to the pitch of the model.
const MODEL_PITCH: f32 = 90.0;
const SMOKE_SCALE: f32 = 1.0;

/// How far above the shell its explosion is, and above that the flash.
const EXPLOSION_HEIGHT: f32 = 50.0;
const FLASH_HEIGHT: f32 = 50.0;
const EXPLOSION_SCALE: f32 = 1.4;
/// The shake of the camera: the amplitude and the decay.
const SHAKE: (f32, f32) = (20.0, 0.9);
/// The rumble: the controller's channel, the intensity and the seconds.
const RUMBLE: (usize, f32, f32) = (0, 2.0, 0.25);
const FLASH_RADII: (f32, f32) = (600.0, 1000.0);
/// The fading of the flash: the seconds and the fader's flags.
const FLASH_FADE: (f32, i32) = (1.4, 5);

/// The bomblets of a shell: how many, the first one's model (the others' follow), and the degrees
/// from one to the next.
const BOMBLETS: u16 = 4;
const FIRST_BOMBLET_MODEL: u16 = 0x905;
const BOMBLET_SPREAD: f32 = 90.0;
/// The height of the arena's floor, the least the bomblets start from, and how far above it they
/// start.
const ARENA_FLOOR: f32 = 7500.0;
const BOMBLET_HEIGHT: f32 = 60.0;
/// The seconds a bomblet runs.
const BOMBLET_LIFE: f32 = 1.75;
/// The step forward at the bomblet's speed and the wall sweep.
const BOMBLET_STEPS: MoveSteps = MoveSteps(0x40_0005);
const BOMBLET_PARTICLES: i32 = 3;

/// The callees of the two kinds that leave the content: one method each, named as the port item it
/// stands for, grouped by the kinds that use them.
pub trait ShellServices: ActorWorld {
    // Used by both.

    /// `func_800D8FF8`, `func_800D9078`: the time of the last frame and the timers it steps
    /// (`EngineWorld::frame_time`; bound `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;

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

    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    // Used by the shell.

    /// `_fxegg_entrypoint_5`: a puff of an egg's smoke (`egg_effects::spawn_egg_smoke`; bound
    /// `EggBounds`).
    fn spawn_egg_smoke(
        &mut self,
        position: &Vec3,
        velocity: Option<&Vec3>,
        scale: f32,
    ) -> EmitterId;

    /// `_fxgenlist_entrypoint_2`: the script of the explosives (`generic_presets::explosion_script`;
    /// bound `GenericPresets`).
    fn explosion_script(&mut self) -> ParticleScriptRef;

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);

    /// `func_800E1610`: shakes the camera from a point (`shakes::start_shake_at`; bound
    /// `CameraState + EngineWorld`).
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;

    /// `func_80018820`: a constant rumble of a controller's channel (`Rumble::request_constant`;
    /// bound `EngineWorld`).
    fn request_constant(&mut self, channel: usize, intensity: f32, duration: f32);

    /// `_chlightfader_entrypoint_1`: fades a light out over a time (`lights::fader::fade_out_light`;
    /// bound `LightFadeBounds`).
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;

    /// `func_80101FDC`: starts an animation, whose index is also the state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_80108B04`: queues the message `AFTER_LOOP` for an actor (`spawn::defer_message`; bound
    /// `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);

    /// `func_80103140`: gives the actor another model (`model::set_model`; bound `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    // Used by the bomblet.

    /// `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
}

/// What the functions of the two kinds need of the world.
pub trait ShellWorld: ShellServices + LightServices + ContentWorld {}

impl<W: ShellServices + LightServices + ContentWorld> ShellWorld for W {}

/// The ROM content of the shell and the bomblet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShellData {
    /// `D_808005F0_chdiggerbossshell`: the sound of the explosion.
    pub explosion_sound: SoundDesc,
    /// `D_80800600_chdiggerbossshell`: the colour of the flash.
    pub flash_colour: IntRgb,
    /// `D_8080060C_chdiggerbossshell`: the particles of a bomblet's explosion.
    pub bomblet_particles: ParticleScriptRef,
}

fn data<W: ShellWorld>(world: &W) -> ShellData {
    world.content().bosses.hag1_shell
}

/// The shell's first update: the velocity of the arc of 45 degrees that comes down at the anchor. An
/// anchor further above the shell than away from it, or at the shell itself, has no such arc: the
/// original stops the game at the invalid operation, the port goes on with a velocity that is not a
/// number.
///
/// # Panics
///
/// As [`yaw_towards`].
#[doc(alias = "func_80800018_chdiggerbossshell")]
pub fn first_update<W: ShellWorld>(world: &mut W, actor: ActorIndex) {
    let anchor = local::<W, Motion>(world, actor).anchor;
    let this = world.actors_mut().get_mut(actor);
    let distance = distance_xz(&this.position, &anchor);
    let height = this.position.y - anchor.y;
    this.rotation.x = LAUNCH_PITCH;
    this.rotation.y = yaw_towards(this, &anchor);
    let (pitch, yaw) = (this.rotation.x, this.rotation.y);
    let speed = ((distance * distance * GRAVITY) / (distance + height)).sqrt();
    let velocity = &mut local_mut::<W, Motion>(world, actor).velocity;
    set_direction(velocity, pitch, yaw, speed);
}

/// A frame of the shell's flight; at the anchor's height it explodes. The nose follows the velocity,
/// also in the frame of the explosion.
#[doc(alias = "func_808000B4_chdiggerbossshell")]
pub fn update<W: ShellWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() != MOVING {
        return;
    }
    let delta = world.frame_time().delta();
    let Motion {
        anchor, velocity, ..
    } = *local::<W, Motion>(world, actor);
    let position = world.actors().get(actor).position;
    world.spawn_egg_smoke(&position, Some(&velocity), SMOKE_SCALE);
    let this = world.actors_mut().get_mut(actor);
    add_assign_scaled(&mut this.position, &velocity, delta);
    if this.position.y < anchor.y {
        this.position.y = anchor.y;
        explode(world, actor);
    }
    let motion = local_mut::<W, Motion>(world, actor);
    motion.velocity.y -= GRAVITY * delta;
    let velocity = motion.velocity;
    let rotation = &mut world.actors_mut().get_mut(actor).rotation;
    pitch_and_yaw_of_vector(&velocity, rotation);
    rotation.x += MODEL_PITCH;
}

/// The shell's messages: a shot sets it off, and the message its explosion has queued splits it.
/// Answers whether it took the message.
#[doc(alias = "func_80800188_chdiggerbossshell")]
pub fn on_message<W: ShellWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => explode(world, actor),
        Message::AFTER_LOOP => {
            split(world, actor);
            world.framework_mut().mark_for_deletion(actor);
        }
        _ => return 0,
    }
    1
}

/// The shell's explosion: particles, sound, a shake, a rumble and a flash. The shell cannot be hit
/// any more and waits for the message to split.
#[doc(alias = "func_808001EC_chdiggerbossshell")]
pub fn explode<W: ShellWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let mut point = position;
    point.y += EXPLOSION_HEIGHT;
    let script = world.explosion_script();
    world.create_from_script(&point, None, EXPLOSION_SCALE, 1, script);
    let sound = data(world).explosion_sound;
    world.play_one_shot(actor, Some(&point), sound);
    let (amplitude, decay) = SHAKE;
    world.start_shake_at(ShakeAxis::UP, amplitude, decay, &position);
    let (channel, intensity, seconds) = RUMBLE;
    world.request_constant(channel, intensity, seconds);
    point.y += FLASH_HEIGHT;
    flash(world, &point);
    set_collidable(world, actor, false);
    world.start_animation(actor, EXPLODED);
    world.defer_message(actor, 0);
}

/// The light of an explosion, which fades by itself.
#[doc(alias = "func_808002CC_chdiggerbossshell")]
pub fn flash<W: ShellWorld>(world: &mut W, position: &Vec3) {
    let light = world.allocate_light();
    world.set_light_position(light, position);
    let colour = data(world).flash_colour;
    world.set_light_colour(light, &colour);
    let (inner, outer) = FLASH_RADII;
    world.set_light_radii_pair(light, inner, outer);
    let (seconds, flags) = FLASH_FADE;
    world.fade_out_light(light, seconds, flags);
}

/// Spawns the four bomblets of the shell in a cross, which the shell's target yaw turns away from the
/// player. They get the shell's size and the speed it carries for them.
///
/// # Panics
///
/// "shell: bomblet spawn failed" if a bomblet is not spawned (the original writes through the null
/// pointer), and as [`spawn_at_point`].
#[doc(alias = "func_80800330_chdiggerbossshell")]
pub fn split<W: ShellWorld>(world: &mut W, actor: ActorIndex) {
    let speed = local::<W, Motion>(world, actor).speed;
    let shell = world.actors().get(actor);
    let scale = shell.scale;
    let mut point = shell.position;
    let mut yaw = yaw_to_player(world.framework(), actor) + shell.target_yaw;
    if point.y < ARENA_FLOOR {
        point.y = ARENA_FLOOR;
    }
    point.y += BOMBLET_HEIGHT;
    for bomblet in 0..BOMBLETS {
        let spawned = spawn_at_point(world, HAG1_BOMBLET, &point, truncate_to_i32(yaw))
            .expect("shell: bomblet spawn failed");
        world.actors_mut().get_mut(spawned).set_scale(scale);
        world.set_model(spawned, FIRST_BOMBLET_MODEL + bomblet, 0);
        local_mut::<W, Motion>(world, spawned).speed = speed;
        yaw = normalize_degrees(yaw + BOMBLET_SPREAD);
    }
}

/// The bomblet's first update: the time it has.
#[doc(alias = "func_8080044C_chdiggerbossshell")]
pub fn bomblet_first_update<W: ShellWorld>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).timer = BOMBLET_LIFE;
}

/// A frame of the bomblet: it runs, explodes at a wall, and fades out when its time is over.
#[doc(alias = "func_8080045C_chdiggerbossshell")]
pub fn bomblet_update<W: ShellWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() != MOVING {
        return;
    }
    let mut motion = *local::<W, Motion>(world, actor);
    let moved = world.move_actor(actor, &mut motion, BOMBLET_STEPS);
    *local_mut::<W, Motion>(world, actor) = motion;
    if moved.any(MoveResult::HIT_WALL) {
        bomblet_explode(world, actor);
    }
    let time = *world.frame_time();
    let this = world.actors_mut().get_mut(actor);
    if time.step_timer(&mut this.timer) {
        this.start_fade_out_and_delete();
    }
}

/// The bomblet's messages: a shot sets it off. Answers whether it took the message.
#[doc(alias = "func_808004C8_chdiggerbossshell")]
pub fn bomblet_on_message<W: ShellWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    bomblet_explode(world, actor);
    1
}

/// The bomblet's explosion, its end.
#[doc(alias = "func_80800504_chdiggerbossshell")]
pub fn bomblet_explode<W: ShellWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let particles = data(world).bomblet_particles;
    world.create_from_script(
        &position,
        Some(&position),
        1.0,
        BOMBLET_PARTICLES,
        particles,
    );
    set_collidable(world, actor, false);
    world.framework_mut().mark_for_deletion(actor);
}

/// The shell's descriptor.
pub fn shell_info<W: ShellWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: HAG1_SHELL,
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(W::set_standard_draw),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The bomblet's descriptor.
pub fn bomblet_info<W: ShellWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: HAG1_BOMBLET,
        update: Some(bomblet_update::<W> as ActorHook<W>),
        draw: Some(W::set_standard_draw),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(bomblet_first_update::<W>),
        on_message: Some(bomblet_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the shell: the descriptor and the hooks.
#[doc(alias = "chdiggerbossshell_entrypoint_0")]
pub fn shell_entry<W: ShellWorld>() -> KindEntry<W> {
    KindEntry {
        data: SHELL_DESCRIPTOR,
        info: shell_info::<W>,
    }
}

/// The registry's entry of the bomblet: the descriptor and the hooks.
#[doc(alias = "chdiggerbossshell_entrypoint_1")]
pub fn bomblet_entry<W: ShellWorld>() -> KindEntry<W> {
    KindEntry {
        data: BOMBLET_DESCRIPTOR,
        info: bomblet_info::<W>,
    }
}

/// The two kinds, each with the actor id it is registered under.
pub fn shell_kinds<W: ShellWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (HAG1_SHELL, shell_entry::<W>()),
        (HAG1_BOMBLET, bomblet_entry::<W>()),
    ]
}
