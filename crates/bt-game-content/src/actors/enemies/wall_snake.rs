//! The wall snake (`overlays/ch/wallsnakebaddy.c`, overlay `chwallsnakebaddy`, 6 functions): it
//! waits in a hole of a wall and lunges up or down at a player who comes near. Shot, it bursts into
//! pieces and smoke and may drop a reward. Bottles' revenge can possess it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chwallsnakebaddy_entrypoint_0` | [`info`] |
//! | `func_80800000_chwallsnakebaddy` | [`update`] |
//! | `func_8080027C_chwallsnakebaddy` | [`draw`] |
//! | `func_808004FC_chwallsnakebaddy` | [`die`] |
//! | `func_808005D8_chwallsnakebaddy` | [`on_message`] |
//! | `func_80800650_chwallsnakebaddy` | [`first_update`] |
//!
//! - **\[D\] The services are one narrow trait.** [`WallSnakeServices`] has the callees whose port
//!   items are bound by more than the framework. Everything else is called directly.
//! - **\[D\] [`die`] takes the actor alone.** The original's second parameter is read nowhere.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::color::Rgba8;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, set_xz_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::deferred::float_word;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{
    ActorWorld, EmitterSetting, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::player::PlayerSlot;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

#[cfg(test)]
mod tests;

/// The overlay `chwallsnakebaddy`'s place in the overlay table.
pub const OVERLAY: u16 = 471;
/// The descriptor of the snake (`D_808007B4_chwallsnakebaddy`).
pub const WALL_SNAKE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_07B4);
/// The snake's actor id.
pub const WALL_SNAKE: ActorId = ActorId(0x111);

/// The snake's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// In its hole, waiting for a player.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Lunging at a player below or above the hole.
    pub const LUNGE_DOWN: AnimationIndex = AnimationIndex(2);
    pub const LUNGE_UP: AnimationIndex = AnimationIndex(3);
    /// Shot in a lunge down, and in any other state.
    pub const DYING_DOWN: AnimationIndex = AnimationIndex(4);
    pub const DYING_UP: AnimationIndex = AnimationIndex(5);
}
use state::{DYING_DOWN, DYING_UP, LUNGE_DOWN, LUNGE_UP, WAIT};

/// The button a possessed snake lunges by, held for just this many frames.
const LUNGE_BUTTON: i32 = 1;
const LUNGE_FRAMES: i32 = 1;
/// How far below and above its hole the snake lunges, and its rest after a lunge in seconds.
const REACH_BELOW: f32 = 500.0;
const REACH_ABOVE: f32 = 360.0;
const REST: f32 = 0.4;
/// Where in the lunge the snake hisses and bites, and where the lunge is over.
const HISS_MARKS: [f32; 2] = [0.18, 0.31];
const BITE_MARK: f32 = 0.6;
const LUNGE_END: f32 = 0.999;
/// Where in the death the smoke stops.
const SMOKE_END: f32 = 0.7;
/// The parts of the model that are switched: the snake out of its hole, alive and dying.
const OUT_PART: i32 = 3;
const LIVE_PART: i32 = 4;
const DYING_PART: i32 = 5;
/// The point of the drawn model the burst and the smoke come from, the burst's dust, and the size
/// of the smoke behind it.
const BURST_POINT: i32 = 4;
const DUST_COUNT: i32 = 5;
const SMOKE_SCALE: f32 = 0.35;
/// The reward a dead snake may drop, and how far in front of it.
const REWARD: ActorId = ActorId(3);
const REWARD_REACH: f32 = 60.0;
/// How far in front of the snake its driver's camera looks.
const ATTACH_REACH: f32 = 150.0;

/// One kind of pieces of the burst.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BurstPart {
    /// How many pieces fly.
    pub count: u8,
    /// The asset they are drawn with.
    pub asset: u16,
}

/// The ROM content of the wall snake.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WallSnakeData {
    /// `D_808006F4_chwallsnakebaddy`: the start of a lunge.
    pub wake_sound: SoundScriptRef,
    /// `D_80800700_chwallsnakebaddy`: the hiss of a lunge.
    pub hiss_sound: SoundScriptRef,
    /// `D_80800710_chwallsnakebaddy`: the bite at its end.
    pub bite_sound: SoundScriptRef,
    /// `D_8080079C_chwallsnakebaddy`, `D_808007A8_chwallsnakebaddy`: the death.
    pub death_sounds: [SoundScriptRef; 2],
    /// `D_8080075C_chwallsnakebaddy` (the counts), `D_80800750_chwallsnakebaddy` (the assets): the
    /// pieces of the burst.
    pub burst: [BurstPart; 5],
    /// `D_80800764_chwallsnakebaddy`: how the pieces fly.
    pub burst_script: ParticleScriptRef,
    /// `D_80800720_chwallsnakebaddy`: the smoke.
    pub smoke_script: ParticleScriptRef,
    /// `D_8080078C_chwallsnakebaddy`: what makes the smoke the burst's dust.
    pub dust_script: ParticleScriptRef,
    /// `D_80800798_chwallsnakebaddy`: the colour of the smoke behind a dying snake.
    pub smoke_colour: Rgba8,
}

/// What the snake reaches of the rest of the game: one method per callee that leaves the content,
/// with the port item and its bound.
pub trait WallSnakeServices: ActorWorld {
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5F7C`: a player's height (`player::movement::position::Position::y`; bound
    /// `PlayersState`).
    fn player_height(&mut self, player: PlayerSlot) -> f32;
    /// The frame's time, which the rest counts down by (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_8001211C`: the frames counted so far (`FrameCounter::frames`; bound `EngineWorld`).
    fn frame_count(&mut self) -> i32;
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
    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor at a position
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);
    /// `func_80107070`: sets the actor's respawn state (`respawn::set_respawn_state`; bound
    /// `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld +
    /// TriggerWorld`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;
    /// `func_80105010`: looks for the floor ahead of the actor (`floor::probe_floor_ahead`; bound
    /// `ActorWorld + SpatialWorld`).
    fn probe_floor_ahead(&mut self, actor: ActorIndex) -> bool;
    /// `func_8010A430`: whether a beaten actor drops its reward (`combat::drops_reward`; bound
    /// `HitWorld`).
    fn drops_reward(&mut self, actor: ActorIndex) -> bool;
    /// `_chbaddiesetup_entrypoint_5` with `_chbaddiesetup_entrypoint_10` as the hook: spawns a
    /// reward through the bounce after the actor loop. The words are the actor id and the
    /// position's and the yaw's floats (`HitWorld::queue_reward_spawn`; bound `HitWorld`).
    fn queue_reward_spawn(&mut self, words: [u32; 5]);
    /// `func_800DF744`: switches a part of the next model drawn
    /// (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_800DBEFC`: where a point of the model just drawn is, one of `BodyState::shared_points`
    /// (`func_80104130`; `ModelPoints::get`; bound `EngineWorld`).
    fn bone_position(&mut self, bone: i32) -> Vec3;
    /// `func_800B53A4`: a new emitter with room for some particles (`EmitterManager::add`; bound
    /// `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA670`: the asset an emitter's particles are drawn with, as its asset type only
    /// (`Emitter::set_asset_type_from`; bound `ParticleWorld`).
    fn set_emitter_asset_type_from(&mut self, emitter: EmitterId, sprite: u16);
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
    /// `func_800BAB80`: one setting of an emitter, the colour here
    /// (`ParticleWorld::configure_emitter`; bound `ParticleWorld`).
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting);
    /// `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
}

/// What the snake's functions need of the world.
pub trait WallSnakeWorld: WallSnakeServices + ContentWorld {}

impl<W: WallSnakeServices + ContentWorld> WallSnakeWorld for W {}

/// The kind of the module.
pub fn wall_snake_kinds<W: WallSnakeWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(WALL_SNAKE, entry())]
}

/// The snake's entry for the registry.
pub fn entry<W: WallSnakeWorld>() -> KindEntry<W> {
    KindEntry {
        data: WALL_SNAKE_DATA,
        info: info::<W>,
    }
}

/// The snake's descriptor: the hooks of this module.
#[doc(alias = "chwallsnakebaddy_entrypoint_0")]
pub fn info<W: WallSnakeWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The snake's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The lifecycle's first latch of the kind: the snake was shot and bursts in its next draw.
fn burst_pending(snake: &Actor) -> bool {
    snake.lifecycle.kind_latch()
}

/// The lifecycle's second latch of the kind: the dying snake smokes.
fn smoking(snake: &Actor) -> bool {
    snake.lifecycle.kind_latch_2()
}

/// The first update: the snake looks for the floor ahead of its hole.
#[doc(alias = "func_80800650_chwallsnakebaddy")]
pub fn first_update<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex) {
    world.probe_floor_ahead(actor);
}

/// A frame of the snake's state.
#[doc(alias = "func_80800000_chwallsnakebaddy")]
pub fn update<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        WAIT => wait(world, actor),
        LUNGE_DOWN | LUNGE_UP => lunge(world, actor),
        DYING_DOWN | DYING_UP => {
            if world.is_stopped(actor) {
                world.set_respawn_state(actor, RespawnState::WAITING);
            }
            if SMOKE_END < world.animation_timer(actor) {
                let this = world.actors_mut().get_mut(actor);
                this.lifecycle.set_kind_latch_2(false);
            }
        }
        _ => {}
    }
}

/// Waiting: a rested snake lunges at a player in reach, a possessed one by the button.
fn wait<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    let this = world.actors_mut().get_mut(actor);
    if 0.0 < this.timer {
        this.timer -= delta;
        return;
    }
    let position = this.position;
    let driven = this.lifecycle.player_driven();
    let radius = this.behaviour.placement_value() as i32;
    let player = world.main_player();
    let height = world.player_height(player);
    let strikes = if driven {
        world.button_frames(actor, LUNGE_BUTTON) == LUNGE_FRAMES
    } else {
        let sense = &world.framework().player_sense;
        sense.noticeable_player_within_circle(&position, radius)
    };
    if !strikes {
        return;
    }
    let (in_reach, state) = if height <= position.y {
        (position.y - REACH_BELOW <= height, LUNGE_DOWN)
    } else {
        (height <= position.y + REACH_ABOVE, LUNGE_UP)
    };
    if in_reach {
        world.play_animation(actor, state);
        let sound = world.content().enemies.wall_snake.wake_sound;
        world.play_one_shot(actor, &position, sound);
    }
}

/// Lunging: the snake hisses and bites, then rests.
fn lunge<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let data = &world.content().enemies.wall_snake;
    let (hiss, bite) = (data.hiss_sound, data.bite_sound);
    if HISS_MARKS
        .into_iter()
        .any(|mark| world.has_passed(actor, mark))
    {
        world.play_one_shot(actor, &position, hiss);
    }
    if world.has_passed(actor, BITE_MARK) {
        world.play_one_shot(actor, &position, bite);
    }
    if world.has_passed(actor, LUNGE_END) {
        world.play_animation(actor, WAIT);
        world.actors_mut().get_mut(actor).timer = REST;
    }
}

/// Whether the snake is in its respawn cycle.
fn in_cycle<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let framework = world.framework();
    framework.respawns.in_cycle(framework.actors.get(actor))
}

/// Draws the snake with the parts of its state, then the burst and the smoke of its death, at the
/// point the draw has just posed.
#[doc(alias = "func_8080027C_chwallsnakebaddy")]
pub fn draw<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let state = state_of(world, actor);
    let dying = matches!(state, DYING_DOWN | DYING_UP);
    let out = state != WAIT && !in_cycle(world, actor);
    world.set_part_selector(OUT_PART, i32::from(out));
    world.set_part_selector(LIVE_PART, i32::from(!dying));
    world.set_part_selector(DYING_PART, i32::from(dying));
    world.set_standard_draw(actor, list);

    let this = world.actors_mut().get_mut(actor);
    if !this.activity.drawn_this_frame() {
        return;
    }
    if burst_pending(this) {
        this.lifecycle.set_kind_latch(false);
        this.lifecycle.set_kind_latch_2(true);
        burst(world, actor);
    }
    if smoking(world.actors().get(actor)) {
        if in_cycle(world, actor) {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch_2(false);
        }
        smoke(world, actor);
    }
}

/// The burst: five kinds of pieces and the dust.
fn burst<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex) {
    let point = world.bone_position(BURST_POINT);
    let scale = world.actors().get(actor).scale;
    let WallSnakeData {
        burst,
        burst_script,
        smoke_script,
        dust_script,
        ..
    } = world.content().enemies.wall_snake;
    for BurstPart { count, asset } in burst {
        let count = i32::from(count);
        let emitter = world.add_emitter(count);
        world.set_emitter_asset_type_from(emitter, asset);
        world.run_particle_script(emitter, Some(&point), Some(&point), scale, burst_script);
        world.spawn_particles(emitter, count);
    }
    let dust = world.add_emitter(DUST_COUNT);
    world.run_particle_script(dust, Some(&point), None, scale, smoke_script);
    world.run_particle_script(dust, Some(&point), None, scale, dust_script);
    world.spawn_particles(dust, DUST_COUNT);
}

/// The smoke behind a dying snake: a puff every other frame.
fn smoke<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex) {
    let point = world.bone_position(BURST_POINT);
    if world.frame_count() & 1 == 0 {
        return;
    }
    let scale = world.actors().get(actor).scale * SMOKE_SCALE;
    let data = &world.content().enemies.wall_snake;
    let (script, colour) = (data.smoke_script, data.smoke_colour);
    let puff = world.add_emitter(1);
    world.run_particle_script(puff, Some(&point), None, scale, script);
    world.configure_emitter(puff, EmitterSetting::Color(colour));
    world.spawn_particles(puff, 1);
}

/// The death: the snake bursts in its next draw and may drop its reward in front of the hole.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_808004FC_chwallsnakebaddy")]
pub fn die<W: WallSnakeWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(true);
    set_collidable(world, actor, false);
    let dying = match state_of(world, actor) {
        LUNGE_DOWN => DYING_DOWN,
        _ => DYING_UP,
    };
    world.play_animation(actor, dying);
    let Actor {
        position, rotation, ..
    } = *world.actors().get(actor);
    for sound in world.content().enemies.wall_snake.death_sounds {
        world.play_one_shot(actor, &position, sound);
    }
    if world.drops_reward(actor) {
        let mut at = position;
        add_assign_xz_direction(&mut at, rotation.y, REWARD_REACH);
        let [x, y, z, yaw] = [at.x, at.y, at.z, rotation.y].map(float_word);
        world.queue_reward_spawn([u32::from(REWARD.0), x, y, z, yaw]);
    }
}

/// The message hook; 1 for a message the snake handles.
///
/// # Panics
///
/// As [`die`].
#[doc(alias = "func_808005D8_chwallsnakebaddy")]
pub fn on_message<W: WallSnakeWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _: i32,
) -> i32 {
    match message {
        Message::SHOT => die(world, actor),
        Message::ATTACH_POINT => {
            let mut ahead = Vec3::ZERO;
            let yaw = world.actors().get(actor).rotation.y;
            set_xz_direction(&mut ahead, yaw, ATTACH_REACH);
            world.replies_mut().set_vector(&ahead);
        }
        _ => return 0,
    }
    1
}
