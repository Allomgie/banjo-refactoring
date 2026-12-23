//! The foot of the Stomping Plains (`overlays/ch/dino/foot.c`, overlay `chdinofoot`, 11 functions):
//! it follows the player along the plain and stomps, again and again. A player below is flattened
//! while the foot comes down and hurt by it afterwards. The first player to come near sees an intro;
//! in a cutscene the foot stomps on the spot.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdinofoot_entrypoint_0` | [`info`] |
//! | `func_8080000C_chdinofoot` | [`first_update`] |
//! | `func_80800084_chdinofoot` | [`update`] |
//! | `func_808002A8_chdinofoot` | [`on_message`] |
//! | `func_80800310_chdinofoot` | [`draw`] |
//! | `func_8080035C_chdinofoot` | [`struck`] |
//! | `func_80800408_chdinofoot` | [`player_in_lane`] |
//! | `func_80800480_chdinofoot` | [`run_intro`] |
//! | `func_8080055C_chdinofoot` | [`track`] |
//! | `func_808005C4_chdinofoot` | [`follow`] |
//! | `func_808006BC_chdinofoot` | [`stomp`] |
//!
//! The lifecycle's kind latch says that the intro runs.
//!
//! - **\[D\] The services are one narrow trait.** [`StompingPlainsFootServices`] has the callees whose
//!   port items are bound by more than the framework; everything else is called directly.
//! - **\[D\] [`stomp`] returns nothing.** The original returns whether the foot has landed in this
//!   frame; neither of its two callers reads it.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::lerp;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{Vec3, distance_squared, set_length, subtract};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::fade::set_tint_components;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::{InterruptId, InterruptReply, PlayerSlot};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

#[cfg(test)]
mod tests;

/// The overlay `chdinofoot`'s place in the overlay table.
pub const OVERLAY: u16 = 265;
/// The descriptor of the foot (`D_80800818_chdinofoot`).
pub const STOMPING_PLAINS_FOOT_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0818);
/// The foot's actor id.
pub const STOMPING_PLAINS_FOOT: ActorId = ActorId(0x362);

/// The foot's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Up, resting.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Up, while the camera shows the plain.
    pub const INTRO: AnimationIndex = AnimationIndex(2);
    /// Up, looking for the player.
    pub const TRACK: AnimationIndex = AnimationIndex(3);
    /// Stomping.
    pub const STOMP: AnimationIndex = AnimationIndex(4);
    /// The rest and the stomp in a cutscene.
    pub const CUTSCENE_WAIT: AnimationIndex = AnimationIndex(5);
    pub const CUTSCENE_STOMP: AnimationIndex = AnimationIndex(6);
}
use state::{CUTSCENE_STOMP, CUTSCENE_WAIT, INTRO, STOMP, TRACK, WAIT};

/// The game flag of the intro that has been shown.
const INTRO_FLAG: GameFlag = GameFlag(0xC5);
/// The z the player crosses to see the intro, its seconds, its node camera and its text.
const INTRO_LINE: f32 = 4500.0;
const INTRO_SECONDS: f32 = 21.5;
const INTRO_NODE: i32 = 1;
const INTRO_STRINGS: u16 = 0x18B9;
const INTRO_STRING: i16 = 7;
const INTRO_TIMING: u8 = 1;
/// The phases of the level's music: with the foot unseen or its intro over, and during the intro.
const PLAIN_MUSIC: u32 = 0;
const INTRO_MUSIC: u32 = 1;
/// The z range the foot tracks a player in.
const LANE_START: f32 = -4000.0;
const LANE_END: f32 = 3500.0;
/// How many seconds ahead of the player the foot aims (just below 0.8).
const LOOK_AHEAD: f32 = 0.799_987_8;
/// The seconds between two stomps: in play (just below 1.4) and in a cutscene.
const REST: f32 = 1.399_993_9;
const CUTSCENE_REST: f32 = 1.4;
/// The marks of the stomp: the foot is down, and it goes up again.
const LANDED_MARK: f32 = 0.4;
const LIFTED_MARK: f32 = 0.6;
/// The foot that comes down follows the player: to a point between its track point and the player at
/// this height, if that is farther away than this (squared), at this speed.
const FOLLOW_HEIGHT: f32 = -200.0;
const FOLLOW_SQUARED: f32 = 10_000.0;
const FOLLOW_SPEED: f32 = 500.0;
/// The kind of hit of a foot that is down.
const HIT_KIND: i32 = 0xA;
/// The kind of a player's marker.
const PLAYER_MARKER: u32 = 0;
/// The foot's tint, how much larger than placed it is, and the scale of its shadow.
const TINT: [i32; 3] = [0x60, 0x80, 0x60];
const GROWTH: f32 = 4.0;
const SHADOW_SCALE: f32 = 8.5;
const OPAQUE: u32 = 0xFF;
/// The landing: the clouds of dust, the shake and the rumble (its strength and its seconds).
const DUST_COUNT: i32 = 6;
const SHAKE: [f32; 2] = [40.0, 0.8];
const RUMBLE: [f32; 2] = [3.0, 0.25];

/// The foot's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FootLocal {
    /// Words 0 to 2: where the player is about to be, at the foot's height.
    pub track: Vec3,
}

impl KindState for FootLocal {}

/// The ROM content of the foot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StompingPlainsFootData {
    /// `D_80800860_chdinofoot`: the foot's opacity over the animation.
    pub opacity: [CurvePoint; 4],
    /// `D_80800880_chdinofoot`, `D_80800890_chdinofoot`: the start of a stomp and the landing.
    pub stomp_sound: SoundScriptRef,
    pub landing_sound: SoundScriptRef,
    /// `D_808008A0_chdinofoot`: the dust of the landing.
    pub dust_script: ParticleScriptRef,
}

/// What the foot reaches of the rest of the game: one method per callee that leaves the content,
/// with the port item and its bound.
pub trait StompingPlainsFootServices: ActorWorld {
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F6438`: whether a slot holds a player in play (`PlayerWorld::is_present`; bound
    /// `PlayerWorld`).
    fn is_present(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6478`: whether the actors may notice a player
    /// (`player::lifecycle::queries::is_noticeable`; bound `PlayersState + PlayerWorld +
    /// PlayerCollisionWorld + ManagerWorld`).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5A00`: where a player is (`PlayerWorld::player_position_of`; bound `PlayerWorld`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8010D09C`: where a player will be in some seconds
    /// (`player_sense::predicted_position`; bound `PlayerWorld + EngineWorld`).
    fn predicted_position(&mut self, slot: PlayerSlot, seconds: f32) -> Vec3;
    /// The frame's time, which the timer and the steps read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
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
    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; bound
    /// `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`; bound
    /// `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs
    /// (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `_chintrotext_entrypoint_1`: spawns an intro text (`ui::intro_text::show_intro_text`; bound
    /// `IntroTextBounds`).
    fn show_intro_text(&mut self, strings: u16, index: i16, timing: u8, placement: IntroPlacement);
    /// `_capod_entrypoint_13`: the camera shot of a node for the main player, held by a marker
    /// (`camera::pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound
    /// `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);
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
    /// `func_800E15CC`: starts a camera shake (`camera::shakes::start_shake`; bound `CameraState +
    /// EngineWorld`).
    fn start_shake(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32) -> ShakeRef;
    /// `func_80018820`: starts a constant rumble of a controller (`Rumble::request_constant`; bound
    /// `EngineWorld`).
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32);
    /// `func_800F7B9C`: sends a player an interrupt (`player::state_machine::send_interrupt`; bound
    /// `PlayersState + StateTableWorld`).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F79DC`: a hit of a kind on a player, from a marker
    /// (`state_machine::requests::hit_from_marker`; bound `SendBounds`).
    fn hit_from_marker(&mut self, player: PlayerSlot, kind: i32, marker: Option<MarkerId>) -> bool;
    /// `_chbadshad_entrypoint_1`: places the actor's shadow (`shadow::place_shadow`; bound
    /// `ShadowWorld`).
    fn place_shadow(&mut self, owner: ActorIndex, position: &Vec3, scale: f32);
    /// `func_80101870`: draws the actor the standard way (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the foot's functions need of the world.
pub trait StompingPlainsFootWorld: StompingPlainsFootServices + ContentWorld {}

impl<W: StompingPlainsFootServices + ContentWorld> StompingPlainsFootWorld for W {}

/// The kind of the module: the foot.
pub fn stomping_plains_foot_kinds<W: StompingPlainsFootWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(STOMPING_PLAINS_FOOT, entry())]
}

/// The foot's entry for the registry.
pub fn entry<W: StompingPlainsFootWorld>() -> KindEntry<W> {
    KindEntry {
        data: STOMPING_PLAINS_FOOT_DATA,
        info: info::<W>,
    }
}

/// The foot's descriptor: the hooks of this module.
#[doc(alias = "chdinofoot_entrypoint_0")]
pub fn info<W: StompingPlainsFootWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The foot's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The first update: the foot takes its size and its tint, and its part in a cutscene.
#[doc(alias = "func_8080000C_chdinofoot")]
pub fn first_update<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) {
    if world.ending_cutscene_runs() {
        rest(world, actor, CUTSCENE_WAIT, CUTSCENE_REST);
    }
    let [r, g, b] = TINT;
    set_tint_components(world, actor, r, g, b);
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(this.scale * GROWTH);
}

/// Puts the foot into a state for some seconds.
fn rest<W: StompingPlainsFootWorld>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
    seconds: f32,
) {
    world.play_animation(actor, state);
    world.actors_mut().get_mut(actor).timer = seconds;
}

/// A frame: the foot aims ahead of the player, does what its state asks, fades with its height and
/// casts its shadow.
///
/// # Panics
///
/// If the actor has no marker when it stomps.
#[doc(alias = "func_80800084_chdinofoot")]
pub fn update<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    if world.is_present(player) {
        let player = world.main_player();
        let ahead = world.predicted_position(player, LOOK_AHEAD);
        let y = world.actors().get(actor).position.y;
        local_mut::<W, FootLocal>(world, actor).track = Vec3 { y, ..ahead };
    }
    match state_of(world, actor) {
        WAIT => {
            if !run_intro(world, actor) && !intro_runs(world, actor) && timer_ran_out(world, actor)
            {
                world.play_animation(actor, TRACK);
            }
        }
        INTRO if timer_ran_out(world, actor) => {
            world.show_intro_text(
                INTRO_STRINGS,
                INTRO_STRING,
                INTRO_TIMING,
                IntroPlacement::LowCentre,
            );
            start_stomp(world, actor);
        }
        TRACK if intro_runs(world, actor) || track(world, actor) => start_stomp(world, actor),
        STOMP => {
            stomp(world, actor);
            if world.has_passed(actor, LIFTED_MARK) {
                set_collidable(world, actor, false);
            }
            if world.is_stopped(actor) {
                rest(world, actor, WAIT, REST);
            }
        }
        CUTSCENE_WAIT => {
            let time = *world.frame_time();
            if time.step_timer(&mut world.actors_mut().get_mut(actor).timer) {
                world.play_animation(actor, CUTSCENE_STOMP);
            }
        }
        CUTSCENE_STOMP => {
            stomp(world, actor);
            if world.is_stopped(actor) {
                rest(world, actor, CUTSCENE_WAIT, CUTSCENE_REST);
            }
        }
        _ => {}
    }
    let progress = world.animation_timer(actor);
    let opacity = &world.content().enemies.stomping_plains_foot.opacity;
    let alpha = truncate_to_i32(evaluate(opacity, progress) * 255.0);
    let this = world.actors_mut().get_mut(actor);
    this.set_alpha_and_stop_fade(alpha as u32);
    let position = this.position;
    world.place_shadow(actor, &position, SHADOW_SCALE);
}

/// Whether the intro runs that this foot has started.
fn intro_runs<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

/// Counts the foot's timer down; whether it has run out.
fn timer_ran_out<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let time = *world.frame_time();
    time.step_timer_or_expire(&mut world.actors_mut().get_mut(actor).timer)
}

/// The foot comes down and can be touched.
fn start_stomp<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) {
    world.play_animation(actor, STOMP);
    set_collidable(world, actor, true);
}

/// The message hook: a touch, and the end of the intro's camera shot, whose answer is 3.
///
/// # Panics
///
/// If a touch names no marker, and as [`struck`].
#[doc(alias = "func_808002A8_chdinofoot")]
pub fn on_message<W: StompingPlainsFootWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => {
            let toucher = word_marker(argument as u32).expect("a touch names its marker");
            struck(world, actor, toucher);
            1
        }
        Message::SHOT_END => {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch(false);
            world.set_theme_phase(PLAIN_MUSIC);
            3
        }
        _ => 0,
    }
}

/// Draws the foot opaque: its alpha is its shadow's.
#[doc(alias = "func_80800310_chdinofoot")]
pub fn draw<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let this = world.actors_mut().get_mut(actor);
    let alpha = u32::from(this.alpha());
    this.set_alpha_and_stop_fade(OPAQUE);
    world.set_standard_draw(actor, list);
    let this = world.actors_mut().get_mut(actor);
    this.set_alpha_and_stop_fade(alpha);
}

/// The foot has met something: a player is flattened by a foot that comes down and hurt by one that
/// is down, and the foot lets go.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8080035C_chdinofoot")]
pub fn struck<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    if world.markers().get(toucher).packed.kind() != PLAYER_MARKER {
        return;
    }
    let comes_down = state_of(world, actor) == STOMP && world.animation_timer(actor) < LANDED_MARK;
    let player = world.main_player();
    if comes_down {
        world.send_interrupt(player, InterruptId::SQUASHED_TO_LAST_HEALTH);
    } else {
        let marker = world.actors().get(actor).marker;
        world.hit_from_marker(player, HIT_KIND, marker);
    }
    set_collidable(world, actor, false);
}

/// Whether a player the foot may notice is on the plain.
#[doc(alias = "func_80800408_chdinofoot")]
pub fn player_in_lane<W: ActorWorld>(world: &W) -> bool {
    let sense = &world.framework().player_sense;
    sense.noticeable() != 0 && (LANE_START..=LANE_END).contains(&sense.position().z)
}

/// Starts the intro when the main player comes near for the first time; whether the foot has to
/// wait: there is no player to notice, or the intro has not been shown before this frame.
#[doc(alias = "func_80800480_chdinofoot")]
pub fn run_intro<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let player = world.main_player();
    if !world.is_present(player) || !world.is_noticeable(player) {
        return true;
    }
    if world.progress_flag(INTRO_FLAG) {
        return false;
    }
    if world.player_position(player).z < INTRO_LINE {
        world.set_progress_flag(INTRO_FLAG);
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_kind_latch(true);
        let marker = this.marker;
        rest(world, actor, INTRO, INTRO_SECONDS);
        world.enter_pod_with_node_camera(marker, None, INTRO_NODE, PodFlags::FREEZE_PLAYER);
        world.set_theme_phase(INTRO_MUSIC);
    }
    true
}

/// Puts the foot above its track point, turned away from the player, if a player is on the plain;
/// whether one is.
#[doc(alias = "func_8080055C_chdinofoot")]
pub fn track<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let on_plain = player_in_lane(world);
    if on_plain {
        let track = local::<W, FootLocal>(world, actor).track;
        let this = world.actors_mut().get_mut(actor);
        this.position.x = track.x;
        this.position.z = track.z;
        let yaw = normalize_degrees(yaw_to_player(world.framework(), actor) + 180.0);
        world.actors_mut().get_mut(actor).rotation.y = yaw;
    }
    on_plain
}

/// Moves the foot that comes down after the player, except during the intro and in a cutscene.
#[doc(alias = "func_808005C4_chdinofoot")]
pub fn follow<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) {
    if intro_runs(world, actor) || world.ending_cutscene_runs() {
        return;
    }
    let player = world.main_player();
    let mut goal = world.player_position(player);
    goal.y = FOLLOW_HEIGHT;
    let mut target = Vec3::ZERO;
    let track = local::<W, FootLocal>(world, actor).track;
    lerp(&mut target, &track, &goal, 0.5);
    let delta = world.frame_time().delta();
    let position = &mut world.actors_mut().get_mut(actor).position;
    if distance_squared(position, &target) > FOLLOW_SQUARED {
        let mut step = Vec3::ZERO;
        subtract(&mut step, &target, position);
        set_length(&mut step, delta * FOLLOW_SPEED);
        position.x += step.x;
        position.z += step.z;
    }
}

/// A frame of a stomp: the foot follows the player until it lands, with dust, a shake and a rumble.
#[doc(alias = "func_808006BC_chdinofoot")]
pub fn stomp<W: StompingPlainsFootWorld>(world: &mut W, actor: ActorIndex) {
    let data = &world.content().enemies.stomping_plains_foot;
    let (stomp_sound, landing_sound) = (data.stomp_sound, data.landing_sound);
    let dust_script = data.dust_script;
    let position = world.actors().get(actor).position;
    world.play_one_shot_at(actor, Some(&position), stomp_sound, 0.0);
    if world.animation_timer(actor) < LANDED_MARK {
        follow(world, actor);
    }
    if world.has_passed(actor, LANDED_MARK) {
        let position = world.actors().get(actor).position;
        world.play_one_shot(actor, &position, landing_sound);
        world.create_from_script(&position, Some(&position), 1.0, DUST_COUNT, dust_script);
        let [amplitude, decay] = SHAKE;
        world.start_shake(ShakeAxis::UP, amplitude, decay);
        let [intensity, duration] = RUMBLE;
        world.start_rumble(0, intensity, duration);
    }
}
