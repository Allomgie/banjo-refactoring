//! The lava hands of Hailfire Peaks (`overlays/ch/lava/hand.c`, overlay `chlavahand`, 12
//! functions): a hand waits in the lava, rises on the side of a player who comes near and swipes.
//! An egg sets it on fire and it sinks. Two [`flame`]s follow it. Bottles' revenge can possess it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlavahand_entrypoint_0` | [`info`] |
//! | `func_80800000_chlavahand` | [`first_update`] |
//! | `func_80800024_chlavahand` | [`rise`] |
//! | `func_80800124_chlavahand` | [`update`] |
//! | `func_80800910_chlavahand` | [`update_light`] |
//! | `func_80800A30_chlavahand` | [`throw_flame`] |
//! | `func_80800AAC_chlavahand` | [`on_message`] |
//! | `func_80800D8C_chlavahand` | [`draw`] |
//!
//! The actor's target yaw is the scale of the risen hand, as in the original.
//!
//! - **\[D\] The services are one narrow trait.** [`LavaHandServices`] has the callees whose port
//!   items are bound by more than the framework, for the hand and its flames; the point light's are
//!   `LightServices`. Everything else is called directly.
//! - **\[D\] A light without its bone stays where it is.** The original moves it to a point it has
//!   not set when the model has no palm bone; the hand's models have one.
//! - **\[A\] [`throw_flame`] draws one bone too many.** The last draw reads the word behind the
//!   table, which no bone of the model has: nothing burns then. The port has no bone for it.
//! - **\[G\] A flame that cannot be made panics** (the original writes through NULL). It is never
//!   reached: the flame's descriptor has the standard constructor, which never fails.

pub mod flame;

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::yaw_offset_to_point;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::scalar::{approach, lerp, remap_clamped};
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{Vec3, set_xz_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::{set_collidable, set_draw_layer};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::distance_to_player;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{
    ActorWorld, AssetRef, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;
use flame::{FLAME, INNER_FLAME_MODEL, OUTER_FLAME_MODEL, spawn_flame};

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;

/// The overlay `chlavahand`'s place in the overlay table.
pub const OVERLAY: u16 = 591;
/// The descriptor of the hand (`D_808013D0_chlavahand`).
pub const LAVA_HAND_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_13D0);
/// The hand's actor id.
pub const LAVA_HAND: ActorId = ActorId(0x3E9);

/// The hand's states, which are also the animations they play. Left and right are the sides of the
/// hand the player was on when it rose.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Small in the lava, waiting for a player.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Rising and swiping.
    pub const SWIPE_LEFT: AnimationIndex = AnimationIndex(2);
    pub const SWIPE_RIGHT: AnimationIndex = AnimationIndex(3);
    /// Shot: on fire.
    pub const BURN_LEFT: AnimationIndex = AnimationIndex(4);
    pub const BURN_RIGHT: AnimationIndex = AnimationIndex(5);
    /// Burnt: sinking and fading.
    pub const SINK_LEFT: AnimationIndex = AnimationIndex(6);
    pub const SINK_RIGHT: AnimationIndex = AnimationIndex(7);
    /// Gone from the lava.
    pub const GONE: AnimationIndex = AnimationIndex(8);
}
use state::{BURN_LEFT, BURN_RIGHT, GONE, SINK_LEFT, SINK_RIGHT, SWIPE_LEFT, SWIPE_RIGHT, WAIT};

/// The models for a player on the left and on the right.
const LEFT_MODEL: u16 = 0x925;
const RIGHT_MODEL: u16 = 0x92C;
/// The shadow's modes of a risen and of a shot hand.
const RISEN_SHADOW: u32 = 1;
const SHOT_SHADOW: u32 = 2;
/// The seconds between two swipes, and those of a possessed hand.
const REST: f32 = 2.0;
const DRIVEN_REST: f32 = 1.0;
/// The button a possessed hand rises by.
const RISE_BUTTON: i32 = 1;
/// A placement's value in units, how far above and below the hand it notices a player, and how much
/// farther than it notices one it is active.
const PLACEMENT_UNIT: f32 = 10.0;
const NOTICE_HEIGHT: i32 = 200;
const ACTIVITY_MARGIN: f32 = 1.2;
/// The scale of the waiting hand, and where in the swipe it has grown and shrinks again.
const HIDDEN_SCALE: f32 = 0.1;
const GROWN_MARK: f32 = 0.09;
const SHRINK_MARK: f32 = 0.8;
/// The most a burning hand's scale changes in a frame.
const SCALE_STEP: f32 = 0.1;
/// The distance to the player within which a swiping hand roars, the roar's pitches and its volume.
const ROAR_RANGE: i32 = 1000;
const ROAR_LOW: f32 = 0.8;
const ROAR_HIGH: f32 = 1.2;
const ROAR_VOLUME: f32 = 16_000.0;
/// The swipe's and the burning's sounds: where in the animation, the sound and the bounds of its
/// pitch; and the second one of the burning, whose pitch is fixed.
const SWIPE_SOUND: i32 = 0x1B_5E01;
const SWIPE_CUES: [SoundCue; 2] = [
    SoundCue::new(0.2, SWIPE_SOUND, 0.95, 1.05),
    SoundCue::new(0.52, SWIPE_SOUND, 1.15, 1.25),
];
const BURN_CUE: SoundCue = SoundCue::new(0.02, 0x1D_4E05, 1.4, 1.5);
const BURNT_MARK: f32 = 0.7;
const BURNT_SOUND: i32 = 0x665F_4601;
const SOUND_DISTANCES: i32 = 0x04B0_00FA;
/// A pitch's scale in a packed sound, and where its bits start.
const PITCH_SCALE: f32 = 1023.0;
const PITCH_SHIFT: u32 = 21;
/// The chance of a flame in a frame of the burning.
const FLAME_CHANCE: f32 = 0.1;
/// The layer a burnt hand is drawn in.
const BURNT_LAYER: DrawLayer = DrawLayer(2);
/// The light: its bone, its colour and its radii per scale of the hand; a burning hand's grow to
/// this many times as much.
const PALM_BONE: i32 = 0x2D;
const LIGHT_COLOUR: [i32; 3] = [0xFF, 0xE1, 0xF];
const LIGHT_INNER: f32 = 150.0;
const LIGHT_OUTER: f32 = 300.0;
const BURNT_LIGHT: f32 = 2.0;
/// How far in front of and above the hand its driver's camera looks.
const ATTACH_REACH: f32 = 200.0;
/// The bones [`throw_flame`] draws from: one more than there are.
const BURN_BONES: usize = 12;
const BONE_DRAWS: i32 = 13;

/// A sound at a mark of an animation, with a pitch at random.
#[derive(Clone, Copy, Debug)]
struct SoundCue {
    mark: f32,
    sound: i32,
    low: f32,
    high: f32,
}

impl SoundCue {
    const fn new(mark: f32, sound: i32, low: f32, high: f32) -> SoundCue {
        SoundCue {
            mark,
            sound,
            low,
            high,
        }
    }
}

/// The hand's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LavaHandLocal {
    /// Words 0 to 3, which the hand never uses.
    pub unused: [f32; 4],
    /// Word 4: the light of the risen hand; the original keeps 0 for none.
    pub light: Option<LightId>,
    /// Words 5 and 6: the light's radii.
    pub inner_radius: f32,
    pub outer_radius: f32,
    /// Word 7, which the hand never uses.
    pub unused_end: f32,
}

impl KindState for LavaHandLocal {}

/// The ROM content of the lava hand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LavaHandData {
    /// `D_80801324_chlavahand`: the roar.
    pub roar: SoundScriptRef,
    /// `D_80801330_chlavahand`: the flames of a burning hand.
    pub flame_script: ParticleScriptRef,
    /// `D_808013A0_chlavahand`: the bones that burn.
    pub burn_bones: [i32; BURN_BONES],
}

/// What the hand and its flames reach of the rest of the game besides the point lights: one method
/// per callee that leaves the content, with the port item and its bound.
pub trait LavaHandServices: ActorWorld {
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5A00`: where a player is (`PlayerWorld::player_position_of`; bound `PlayerWorld`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// The frame's time, which the timer reads (`EngineWorld::frame_time`; bound `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_800DC0C0`: a random float in 0 to 1 (`Rng::next_unit`; bound `EngineWorld`).
    fn next_unit(&mut self) -> f32;
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC128`: a random integer from the first bound up to, not including, the second
    /// (`Rng::next_int_in`; bound `EngineWorld`).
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
    /// `func_80103140`: gives the actor another model and animation; the model it had
    /// (`model::set_model`; bound `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;
    /// `_subaddieskeleton_entrypoint_0`: where a bone of the actor's model is, `None` for a model
    /// without the bone (`kit::skeleton::bone_position`; bound `ResourceWorld`).
    fn bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>;
    /// `_subaddieaudioloop_entrypoint_0`: sets the pitch of the actor's loop sound
    /// (`kit::audio::set_loop_pitch`; bound `ActorWorld + SoundWorld`).
    fn set_loop_pitch(&mut self, actor: ActorIndex, pitch: f32);
    /// `_subaddieaudioloop_entrypoint_1`: sets the volume of the actor's loop sound
    /// (`kit::audio::set_loop_volume`; bound `ActorWorld + SoundWorld`).
    fn set_loop_volume(&mut self, actor: ActorIndex, volume: u32);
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
    /// `func_80107070`: sets the actor's respawn state (`respawn::set_respawn_state`; bound
    /// `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld +
    /// TriggerWorld`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;
    /// `func_800BABB8`: runs a particle script on an emitter, a new one for the default
    /// (`ParticleWorld::run_particle_script`; bound `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_801015D0`: what the standard draw does before the model
    /// (`model_draw::standard_pre_draw`; bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound
    /// `ModelWorld`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800DF410`: the alpha of the next draw's environment colour
    /// (`ModelRenderWorld::set_env_alpha`; bound `ModelRenderWorld`).
    fn set_env_alpha(&mut self, alpha: i32);
    /// `func_800DF830`: the render mode of the next draw (`ModelRenderWorld::set_render_mode`;
    /// bound `ModelRenderWorld`).
    fn set_render_mode(&mut self, mode: u32);
    /// `func_800DE498`: draws a model; whether it was drawn (`ModelRenderWorld::draw_model`; bound
    /// `ModelRenderWorld`).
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

/// What the hand's and the flames' functions need of the world.
pub trait LavaHandWorld: LavaHandServices + LightServices + ContentWorld {}

impl<W: LavaHandServices + LightServices + ContentWorld> LavaHandWorld for W {}

/// The kinds of the module: the hand and its flames.
pub fn lava_hand_kinds<W: LavaHandWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(LAVA_HAND, entry()), (FLAME, flame::entry())]
}

/// The hand's entry for the registry.
pub fn entry<W: LavaHandWorld>() -> KindEntry<W> {
    KindEntry {
        data: LAVA_HAND_DATA,
        info: info::<W>,
    }
}

/// The hand's descriptor: the hooks of this module.
#[doc(alias = "chlavahand_entrypoint_0")]
pub fn info<W: LavaHandWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The hand's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The first update: the hand is hidden and keeps the scale it was placed with.
#[doc(alias = "func_80800000_chlavahand")]
pub fn first_update<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_lifecycle_bit_24(true);
    this.lifecycle.set_visible(false);
    this.target_yaw = this.scale;
}

/// Rises on the side the main player is on; behind the hand's back it only becomes touchable.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800024_chlavahand")]
pub fn rise<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_shadow_mode(RISEN_SHADOW);
    let player = world.main_player();
    let target = world.player_position(player);
    let this = world.actors().get(actor);
    let side = yaw_offset_to_point(&this.position, &target, this.rotation.y);
    let swipe = if (-90.0..=0.0).contains(&side) {
        Some((LEFT_MODEL, SWIPE_LEFT))
    } else if 0.0 < side && side <= 90.0 {
        Some((RIGHT_MODEL, SWIPE_RIGHT))
    } else {
        None
    };
    if let Some((model, state)) = swipe {
        let marker = this.marker.expect("the lava hand has a marker");
        let animation = world.markers().get(marker).animation;
        world.set_model(actor, model, animation);
        world.play_animation(actor, state);
    }
    set_collidable(world, actor, true);
}

/// A frame of the hand's state, then its light.
///
/// # Panics
///
/// If the player is so far away from a swiping hand that the squared distance does not fit an `i32`
/// (the console stops there), and if the actor has no marker.
#[doc(alias = "func_80800124_chlavahand")]
pub fn update<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        WAIT => wait(world, actor),
        SWIPE_LEFT | SWIPE_RIGHT => swipe(world, actor),
        BURN_LEFT => burn(world, actor, SINK_LEFT),
        BURN_RIGHT => burn(world, actor, SINK_RIGHT),
        SINK_LEFT | SINK_RIGHT => sink(world, actor),
        GONE if world.actors().get(actor).loop_sound.is_some() => world.stop_loop_sound(actor),
        _ => {}
    }
    update_light(world, actor);
}

/// Waiting: a possessed hand rises by the button, any other when it has rested and a player is near.
fn wait<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let rises = if world.actors().get(actor).lifecycle.player_driven() {
        world.button_frames(actor, RISE_BUTTON) != 0
    } else {
        let time = *world.frame_time();
        let this = world.actors_mut().get_mut(actor);
        let (rested, position) = (time.step_timer_or_expire(&mut this.timer), this.position);
        let radius = truncate_to_i32(this.behaviour.placement_value() as f32 * PLACEMENT_UNIT);
        let sense = &world.framework().player_sense;
        rested
            && sense.noticeable_player_within_cylinder(
                &position,
                radius,
                NOTICE_HEIGHT,
                -NOTICE_HEIGHT,
            )
    };
    if rises {
        rise(world, actor);
    }
    world.actors_mut().get_mut(actor).scale = HIDDEN_SCALE;
}

/// Swiping: the hand grows out of the lava and shrinks back, and rests at the end.
fn swipe<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let progress = world.animation_timer(actor);
    let distance = distance_to_player(world.framework(), actor);
    let this = world.actors_mut().get_mut(actor);
    let full = this.target_yaw;
    let scale = if progress <= GROWN_MARK {
        remap_clamped(progress, 0.0, GROWN_MARK, HIDDEN_SCALE, full)
    } else if progress >= SHRINK_MARK {
        remap_clamped(progress, SHRINK_MARK, 1.0, full, HIDDEN_SCALE)
    } else {
        full
    };
    this.scale = scale;

    let nearness = remap_clamped(distance as f32, ROAR_RANGE as f32, 0.0, ROAR_LOW, ROAR_HIGH);
    roar(world, actor, distance < ROAR_RANGE, nearness);
    let volume = sin_degrees(world.animation_timer(actor) * 180.0);
    set_roar_volume(world, actor, volume);

    let cue = SWIPE_CUES
        .into_iter()
        .find(|cue| world.has_passed(actor, cue.mark));
    if let Some(cue) = cue {
        play_cue(world, actor, cue);
    } else if world.is_stopped(actor) {
        let this = world.actors_mut().get_mut(actor);
        this.timer = if this.lifecycle.player_driven() {
            DRIVEN_REST
        } else {
            REST
        };
        world.play_animation(actor, WAIT);
        world.stop_loop_sound(actor);
    }
    set_light_reach(world, actor, scale * LIGHT_INNER, scale * LIGHT_OUTER);
}

/// Burning: the hand throws flames and grows to its full scale; burnt, it vanishes into `sunk`.
fn burn<W: LavaHandWorld>(world: &mut W, actor: ActorIndex, sunk: AnimationIndex) {
    let progress = world.animation_timer(actor);
    if world.next_unit() < FLAME_CHANCE {
        throw_flame(world, actor);
    }
    roar(world, actor, true, lerp(progress, ROAR_LOW, ROAR_HIGH));
    set_roar_volume(world, actor, progress);
    let this = world.actors_mut().get_mut(actor);
    let full = this.target_yaw;
    this.scale = approach(this.scale, full, SCALE_STEP);
    if world.has_passed(actor, BURN_CUE.mark) {
        play_cue(world, actor, BURN_CUE);
    } else if world.has_passed(actor, BURNT_MARK) {
        play_sound(world, actor, BURNT_SOUND);
    }
    if world.is_stopped(actor) {
        set_draw_layer(world.framework_mut(), actor, BURNT_LAYER);
        world.set_respawn_state(actor, RespawnState::VANISHING);
        world.play_animation(actor, sunk);
    } else {
        let growth = 1.0 + progress;
        set_light_reach(
            world,
            actor,
            full * LIGHT_INNER * growth,
            full * LIGHT_OUTER * growth,
        );
    }
}

/// Sinking: the roar, the flames and the light fade with the hand.
fn sink<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (fade, full) = (f32::from(this.alpha) / 255.0, this.target_yaw);
    roar(world, actor, true, lerp(fade, ROAR_LOW, ROAR_HIGH));
    set_roar_volume(world, actor, fade);
    if world.next_unit() < fade {
        throw_flame(world, actor);
    }
    set_light_reach(
        world,
        actor,
        full * LIGHT_INNER * BURNT_LIGHT * fade,
        full * LIGHT_OUTER * BURNT_LIGHT * fade,
    );
}

/// Keeps the roar on or off, at a pitch.
fn roar<W: LavaHandWorld>(world: &mut W, actor: ActorIndex, on: bool, pitch: f32) {
    let position = world.actors().get(actor).position;
    let sound = world.content().enemies.lava_hand.roar;
    world.update_loop_sound(actor, &position, on, sound);
    world.set_loop_pitch(actor, pitch);
}

/// The roar's volume, as a share of the loudest.
fn set_roar_volume<W: LavaHandWorld>(world: &mut W, actor: ActorIndex, share: f32) {
    world.set_loop_volume(actor, truncate_to_i32(share * ROAR_VOLUME) as u32);
}

/// Plays the sound of a cue with a pitch between its bounds.
fn play_cue<W: LavaHandWorld>(world: &mut W, actor: ActorIndex, cue: SoundCue) {
    let pitch = truncate_to_u32(world.next_float_in(cue.low, cue.high) * PITCH_SCALE) as u16;
    let packed = ((u32::from(pitch) << PITCH_SHIFT) as i32).wrapping_add(cue.sound);
    play_sound(world, actor, packed);
}

/// Plays a packed sound where the hand is.
fn play_sound<W: LavaHandWorld>(world: &mut W, actor: ActorIndex, packed: i32) {
    let position = world.actors().get(actor).position;
    world.play_packed_positional_sound(packed, &position, SOUND_DISTANCES);
}

/// Keeps the radii [`update_light`] gives the light.
fn set_light_reach<W: LavaHandWorld>(world: &mut W, actor: ActorIndex, inner: f32, outer: f32) {
    let local = local_mut::<W, LavaHandLocal>(world, actor);
    local.inner_radius = inner;
    local.outer_radius = outer;
}

/// Shows the hand while it is out of the lava, with a light that follows its palm.
#[doc(alias = "func_80800910_chlavahand")]
pub fn update_light<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let visible = is_out(state_of(world, actor));
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_visible(visible);
    let position = this.position;
    let LavaHandLocal {
        light,
        inner_radius,
        outer_radius,
        ..
    } = *local::<W, LavaHandLocal>(world, actor);
    let light = match (light, visible) {
        (Some(light), false) => {
            world.free_light(light);
            None
        }
        (None, true) => {
            let light = world.allocate_light();
            let [red, green, blue] = LIGHT_COLOUR;
            world.set_light_position(light, &position);
            world.set_light_channels(light, red, green, blue);
            world.set_light_flags(light, 1);
            world.set_light_radii_pair(light, inner_radius, outer_radius);
            world.set_light_lit(light, 1);
            Some(light)
        }
        (light, _) => light,
    };
    local_mut::<W, LavaHandLocal>(world, actor).light = light;
    if let Some(light) = light {
        if let Some(palm) = world.bone_position(actor, PALM_BONE) {
            world.set_light_position(light, &palm);
        }
        world.set_light_radii_pair(light, inner_radius, outer_radius);
    }
}

/// Whether a hand is out of the lava in a state: from the swipe to the end of the sinking.
fn is_out(state: AnimationIndex) -> bool {
    (SWIPE_LEFT.0..=SINK_RIGHT.0).contains(&state.0)
}

/// Throws a flame off one of the burning bones, if the hand was drawn in this frame.
#[doc(alias = "func_80800A30_chlavahand")]
pub fn throw_flame<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let scale = this.scale;
    if !this.activity.drawn_this_frame() {
        return;
    }
    let drawn = world.next_int_in(0, BONE_DRAWS) as usize;
    let data = &world.content().enemies.lava_hand;
    let script = data.flame_script;
    let bone = data.burn_bones.get(drawn).copied();
    if let Some(point) = bone.and_then(|bone| world.bone_position(actor, bone)) {
        world.run_particle_script(EmitterId::default(), Some(&point), None, scale, script);
    }
}

/// The message hook; 1 for a message the hand handles.
///
/// # Panics
///
/// If the actor has no marker, and if a flame cannot be made.
#[doc(alias = "func_80800AAC_chlavahand")]
pub fn on_message<W: LavaHandWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => light_flames(world, actor),
        Message::SHOT => {
            match state_of(world, actor) {
                SWIPE_LEFT => world.play_animation(actor, BURN_LEFT),
                SWIPE_RIGHT => world.play_animation(actor, BURN_RIGHT),
                _ => {}
            }
            let this = world.actors_mut().get_mut(actor);
            this.presentation.set_shadow_mode(SHOT_SHADOW);
            set_collidable(world, actor, false);
        }
        Message::POSSESSED => world.play_animation(actor, WAIT),
        Message::RELEASED => {
            world.actors_mut().get_mut(actor).timer = REST;
            world.play_animation(actor, WAIT);
        }
        Message::ACTIVATED => {
            world.defer_message(actor, 0);
            let this = world.actors_mut().get_mut(actor);
            let notices = this.behaviour.placement_value() as f32 * PLACEMENT_UNIT;
            let radius = truncate_to_u32(notices * ACTIVITY_MARGIN);
            this.activity.set_radius(radius as u16);
        }
        Message::ATTACH_POINT => {
            let this = world.actors().get(actor);
            let reach = 1.0 / this.scale * ATTACH_REACH;
            let mut offset = Vec3::ZERO;
            set_xz_direction(&mut offset, this.rotation.y, reach);
            offset.y += reach;
            world.replies_mut().set_vector(&offset);
        }
        _ => return 0,
    }
    1
}

/// Makes the two flames. The hand draws them through the first, its partner.
fn light_flames<W: LavaHandWorld>(world: &mut W, actor: ActorIndex) {
    let outer =
        spawn_flame(world, actor, OUTER_FLAME_MODEL).expect("lava hand: first flame spawn failed");
    let partner = world.actors().get(outer).marker;
    world.actors_mut().get_mut(actor).partner = partner;
    let inner =
        spawn_flame(world, actor, INNER_FLAME_MODEL).expect("lava hand: second flame spawn failed");
    let activity = world.actors().get(actor).activity;
    let inner = world.actors_mut().get_mut(inner);
    inner.activity.set_radius(activity.radius() as u16);
}

/// Draws the hand and, while it is out of the lava, its partner's flames.
///
/// # Panics
///
/// As [`flame::draw_on_hand`].
#[doc(alias = "func_80800D8C_chlavahand")]
pub fn draw<W: LavaHandWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
    let this = world.actors().get(actor);
    if let Some(partner) = this.partner
        && this.activity.drawn_this_frame()
        && is_out(state_of(world, actor))
    {
        let flame = world.actors().of_marker(world.markers(), partner);
        flame::draw_on_hand(world, flame, list);
    }
}
