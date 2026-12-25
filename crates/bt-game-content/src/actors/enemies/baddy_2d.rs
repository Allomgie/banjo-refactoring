//! The 2D baddy (`ch/2dbaddy.c`, overlay `ch2dbaddy`, 13 functions): a walker that waits invisible
//! at its hideout, emerges with one of three models when it sights the player, chases, and walks
//! back and sinks.
//!
//! | Original | Rust |
//! |---|---|
//! | `ch2dbaddy_entrypoint_0` | [`info`] |
//! | `func_8080000C_ch2dbaddy` | [`first_update`] |
//! | `func_808000A0_ch2dbaddy` | [`update`] |
//! | `func_808002A8_ch2dbaddy` | [`on_message`] |
//! | `func_808003C4_ch2dbaddy` | [`near_hideout`] |
//! | `func_8080041C_ch2dbaddy` | [`should_emerge`] |
//! | `func_80800468_ch2dbaddy` | [`driver_presses_action`] |
//! | `func_808004A8_ch2dbaddy` | [`on_activity_while_driven`] |
//! | `func_808004F4_ch2dbaddy` | [`retreat_or_leave`] |
//! | `func_80800564_ch2dbaddy` | [`on_state_request`] |
//! | `func_80800700_ch2dbaddy` | [`enter_own_state`] |
//! | `func_80800820_ch2dbaddy` | [`play_emerge_voice`] |
//! | `func_80800850_ch2dbaddy` | [`pick_model`] |
//!
//! - The descriptor's standard slots (the path follower, the spawn) are not named here.
//! - **\[D\]** The original of [`pick_model`] asks for the baddy's state without naming the actor,
//!   which is still in the argument register; the port passes it.

use super::ai::walker::common::hold_gaze;
use super::ai::walker::state::{
    ALERT, ATTACK, BURNING, CHASE, DIE, FROZEN, IDLE, NOTICE, STROLL, WALK,
};
use super::ai::walker::{
    self, CHASE_OPTIONS, ChangeReason, Sighting, StateRequest, Walker, member, member_mut,
    motion_mut, set_notice_delay, state_of, suspended,
};
use super::hillbilly::burrowing::{
    BurrowerServices, RETREAT, RETREAT_SPEED, driver_presses_action, is_near, retreat_or_leave,
};
use crate::handlers::BADDY_2D_HIT;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, Embeds, KindDataRef, KindEntry, KindState};
use bt_core::math::vec3::{ShortVec3, Vec3, float_to_short, short_to_float};
use bt_core::time::seconds_to_frames;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;

/// The overlay `ch2dbaddy`'s place in the overlay table.
pub const OVERLAY: u16 = 345;
/// The 2D baddy's descriptor (`D_80800A9C_ch2dbaddy`).
pub const BADDY_2D_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0A9C);
/// The 2D baddy's actor id.
pub const BADDY_2D: ActorId = ActorId(0x464);

/// Waits invisible.
pub const HIDDEN: AnimationIndex = AnimationIndex(19);
/// Comes out.
pub const EMERGE: AnimationIndex = AnimationIndex(20);
/// Sinks away.
pub const SINK: AnimationIndex = AnimationIndex(22);

/// The scale of the collision, and how much smaller than placed the 2D baddy is.
const COLLISION_SCALE: f32 = 0.55;
const SCALE: f32 = 0.6;
/// The time of the sinking after which nothing touches the 2D baddy any more.
const SINK_SAFE_TIME: f32 = 0.6;
/// The turn to the player while it emerges: its factor, its dead zone and its largest step.
const EMERGE_TURN_FACTOR: f32 = 0.2;
const EMERGE_TURN_DEAD_ZONE: f32 = 60.0;
const EMERGE_TURN_MAX_STEP: f32 = 300.0;
/// The time of the emerging's animation at which the voice plays.
const EMERGE_VOICE_TIME: f32 = 0.1;
/// The acceleration of the way back.
const RETREAT_ACCELERATION: f32 = 30.0;
/// The seconds a touched 2D baddy takes no notice of its target, and by how much it turns.
const TOUCHED_SECONDS: f32 = 2.0;
const TOUCHED_TURN: [f32; 2] = [70.0, 120.0];
/// The pieces of ice the 2D baddy breaks into.
const ICE_CHUNK_COUNT: i32 = 8;

/// The 2D baddy's data block 0 (0x26 bytes; the last two have no reader).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Baddy2d {
    /// +0x00: the walker's part.
    pub walker: Walker,
    /// +0x1C: where the 2D baddy was placed.
    pub hideout: ShortVec3,
    /// +0x22: the model it has.
    pub model: u16,
}

impl KindState for Baddy2d {}

impl Embeds<Walker> for Baddy2d {
    fn part(&self) -> &Walker {
        &self.walker
    }

    fn part_mut(&mut self) -> &mut Walker {
        &mut self.walker
    }
}

/// The 2D baddy's ROM content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Baddy2dData {
    /// `D_80800A3C_ch2dbaddy`: the pieces of ice.
    pub ice_chunks: IceChunksRef,
    /// `D_80800AE4_ch2dbaddy`: the sound of the emerging.
    pub emerge_sound: SoundDesc,
    /// `D_80800AF4_ch2dbaddy`: the voice of the emerging.
    pub emerge_voice: SoundDesc,
    /// `D_80800B00_ch2dbaddy`: the models it takes turns with.
    pub models: [u16; 3],
}

impl Default for Baddy2dData {
    fn default() -> Self {
        Self {
            ice_chunks: IceChunksRef { list: 0, count: 0 },
            emerge_sound: Default::default(),
            emerge_voice: Default::default(),
            models: Default::default(),
        }
    }
}

/// What the 2D baddy reaches of the rest of the game besides the services it shares with the
/// hillbilly: one method per callee, with the port item and its bound.
pub trait Baddy2dServices: BurrowerServices {
    /// `_subaddieaudioquick_entrypoint_2`: plays a sound of the actor once at a position
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);
    /// `func_80101F24`: the time of the actor's animation (`animation::playback::timer`; bound
    /// `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_800DC128`: a random number from `low` up to below `high` (`Rng::next_int_in`; needs the
    /// engine's random numbers).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
}

/// What the 2D baddy's functions need of the world.
pub trait Baddy2dWorld: Baddy2dServices {}

impl<W: Baddy2dServices> Baddy2dWorld for W {}

/// The kind of the module.
pub fn baddy_2d_kinds<W: Baddy2dWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: BADDY_2D_DATA,
        info: info::<W>,
    };
    vec![(BADDY_2D, entry)]
}

/// The 2D baddy's descriptor: the walker's draw and remove hooks, its contact handlers over the
/// 2D baddy's block, and the other hooks of this module.
#[doc(alias = "ch2dbaddy_entrypoint_0")]
pub fn info<W: Baddy2dWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        handlers: Some(BADDY_2D_HIT),
        ..walker::member_info::<W, Baddy2d>()
    }
}

/// Whether a controller drives the 2D baddy.
fn driven<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.player_driven()
}

/// Shows or hides the 2D baddy.
fn set_visible<W: ActorWorld>(world: &mut W, actor: ActorIndex, visible: bool) {
    let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
    lifecycle.set_visible(visible);
}

/// Stores what an emerging 2D baddy's collision is set to in its next frame (the kind's latch): off
/// in the state's first frame, on from the second.
fn set_touchable_next_frame<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
    lifecycle.set_kind_latch(on);
}

/// The first update: starts the walker, makes the 2D baddy smaller and picks its model; its place is
/// its hideout, and it is neither seen nor touched.
///
/// # Panics
///
/// If a coordinate does not fit an `i32` (the console stops there; the coordinates before it and the
/// model are stored).
#[doc(alias = "func_8080000C_ch2dbaddy")]
pub fn first_update<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    if !walker::start::<W, Baddy2d>(world, actor) {
        return;
    }
    let body = world.actors_mut().get_mut(actor);
    body.set_collision_scale(COLLISION_SCALE);
    body.set_scale(body.scale * SCALE);
    let position = body.position;
    pick_model(world, actor);
    let hideout = &mut member_mut::<W, Baddy2d>(world, actor).hideout;
    float_to_short(hideout, &position);
    set_visible(world, actor, false);
    set_collidable(world, actor, false);
}

/// A frame: the walker's, then (unless the 2D baddy is suspended) that of its own states; in the
/// walker's idle, stroll and chase a driver can have it sink.
#[doc(alias = "func_808000A0_ch2dbaddy")]
pub fn update<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    walker::update::<W, Baddy2d>(world, actor);
    if suspended(world, actor) {
        return;
    }
    match state_of(world, actor) {
        IDLE | STROLL | CHASE => {
            if driver_presses_action(world, actor) {
                sink(world, actor);
            }
        }
        HIDDEN => {
            hold_gaze(world, actor);
            if should_emerge(world, actor) {
                enter_own_state(world, actor, EMERGE);
            }
        }
        EMERGE => update_emerge(world, actor),
        SINK => {
            hold_gaze(world, actor);
            if world.animation_timer(actor) > SINK_SAFE_TIME {
                set_collidable(world, actor, false);
            }
            if world.is_stopped(actor) {
                enter_own_state(world, actor, HIDDEN);
            }
        }
        RETREAT => update_retreat(world, actor),
        _ => {}
    }
}

/// Stops the 2D baddy and has it sink.
fn sink<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    walker::enter_state::<W, Baddy2d>(world, actor, SINK);
    motion_mut(world, actor).speed = 0.0;
}

/// EMERGE: the voice and the turn to the player; it can be touched from the second frame on. Then
/// it idles for its driver, or chases.
fn update_emerge<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    play_emerge_voice(world, actor);
    let yaw = yaw_to_player(world.framework(), actor);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    world.turn_yaw(
        actor,
        EMERGE_TURN_FACTOR,
        EMERGE_TURN_DEAD_ZONE,
        EMERGE_TURN_MAX_STEP,
    );
    let touchable = world.actors().get(actor).lifecycle.kind_latch();
    set_collidable(world, actor, touchable);
    set_touchable_next_frame(world, actor, true);
    if world.is_stopped(actor) {
        let next = if driven(world, actor) { IDLE } else { CHASE };
        walker::enter_state::<W, Baddy2d>(world, actor, next);
    }
}

/// RETREAT: the way back to the hideout, where the 2D baddy sinks (without a step in that frame),
/// unless it sights its target again.
fn update_retreat<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    if walker::look_for_target::<W, Baddy2d>(world, actor) == Sighting::Nothing {
        if near_hideout(world, actor) {
            sink(world, actor);
            return;
        }
        if world.is_turn_frame(actor) {
            let mut hideout = Vec3::default();
            short_to_float(&mut hideout, &member::<W, Baddy2d>(world, actor).hideout);
            let body = world.actors_mut().get_mut(actor);
            body.target_yaw = yaw_towards(body, &hideout);
        }
    }
    walker::step::<W, Baddy2d>(world, actor, CHASE_OPTIONS, RETREAT_ACCELERATION);
}

/// The message hook: a controller that takes over or lets go, the walker's requests for a state,
/// the model of an activated 2D baddy and the ice chunks are the 2D baddy's own; everything else is
/// the walker's.
#[doc(alias = "func_808002A8_ch2dbaddy")]
pub fn on_message<W: Baddy2dWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::POSSESSED | Message::RELEASED => {
            let reply = walker::on_message::<W, Baddy2d>(world, actor, message, argument);
            if suspended(world, actor) {
                return reply;
            }
            if driven(world, actor) {
                on_activity_while_driven(world, actor);
            } else {
                retreat_or_leave::<W, Baddy2d>(world, actor);
            }
            1
        }
        Message::STATE_REQUEST => {
            let request = StateRequest::from_argument(argument);
            i32::from(on_state_request(world, actor, request))
        }
        Message::ACTIVATED => {
            let model = member::<W, Baddy2d>(world, actor).model;
            world.set_model_keeping_animation(actor, model, 0);
            walker::on_message::<W, Baddy2d>(world, actor, message, argument)
        }
        Message::ICE_CHUNKS => {
            let chunks = IceChunksRef {
                count: ICE_CHUNK_COUNT,
                ..world.content().enemies.baddy_2d.ice_chunks
            };
            world
                .replies_mut()
                .set_pointer(Some(ReplyRef::IceChunks(chunks)));
            chunks.count
        }
        _ => walker::on_message::<W, Baddy2d>(world, actor, message, argument),
    }
}

/// Whether the 2D baddy is at its hideout.
#[doc(alias = "func_808003C4_ch2dbaddy")]
pub fn near_hideout<W: Baddy2dWorld>(world: &W, actor: ActorIndex) -> bool {
    let position = &world.actors().get(actor).position;
    is_near(position, &member::<W, Baddy2d>(world, actor).hideout)
}

/// Whether the hidden 2D baddy comes out: when its driver asks for it; without one when it notices
/// its target.
#[doc(alias = "func_8080041C_ch2dbaddy")]
pub fn should_emerge<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if driven(world, actor) {
        return driver_presses_action(world, actor);
    }
    walker::look_for_target::<W, Baddy2d>(world, actor) == Sighting::Noticed
}

/// What a controller that takes over or lets go changes in a driven 2D baddy: hidden it comes out,
/// on its way back it strolls.
#[doc(alias = "func_808004A8_ch2dbaddy")]
pub fn on_activity_while_driven<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        HIDDEN => enter_own_state(world, actor, EMERGE),
        RETREAT => walker::enter_state::<W, Baddy2d>(world, actor, STROLL),
        _ => {}
    }
}

/// Whether the walker may enter the state it asks for. Where the 2D baddy goes another way, this
/// enters that state and answers `false`.
#[doc(alias = "func_80800564_ch2dbaddy")]
pub fn on_state_request<W: Baddy2dWorld>(
    world: &mut W,
    actor: ActorIndex,
    request: StateRequest,
) -> bool {
    match request.reason {
        ChangeReason::OWN => {
            if state_of(world, actor) == HIDDEN {
                return false;
            }
            match request.state {
                IDLE | STROLL | WALK => {
                    enter_own_state(world, actor, RETREAT);
                    false
                }
                ALERT => {
                    walker::enter_state::<W, Baddy2d>(world, actor, CHASE);
                    false
                }
                NOTICE | CHASE | ATTACK | BURNING => true,
                _ => false,
            }
        }
        ChangeReason::TURNED_BACK | ChangeReason::WOKEN => {
            enter_own_state(world, actor, RETREAT);
            false
        }
        ChangeReason::TOUCHED => {
            set_notice_delay(world, actor, seconds_to_frames(TOUCHED_SECONDS));
            let yaw = world.actors().get(actor).target_yaw;
            world.set_target_yaw_randomly(actor, yaw, TOUCHED_TURN[0], TOUCHED_TURN[1]);
            if state_of(world, actor) == CHASE {
                enter_own_state(world, actor, RETREAT);
            }
            false
        }
        ChangeReason::STRUCK => state_of(world, actor) != HIDDEN,
        ChangeReason::BLOCKED | ChangeReason::DRIVEN => true,
        ChangeReason::BEATEN => {
            enter_own_state(world, actor, DIE);
            false
        }
        ChangeReason::RESPAWNED => {
            if request.state == FROZEN {
                world.set_smooth_transition(actor, false);
            }
            true
        }
        ChangeReason::RECOVERED => {
            if driven(world, actor) {
                walker::enter_state::<W, Baddy2d>(world, actor, IDLE);
                return false;
            }
            true
        }
        _ => false,
    }
}

/// Enters one of the four states the 2D baddy sets up itself: it dies, it walks back to its hideout,
/// it hides (with a new model unless it is driven), or it emerges. Nothing for another state.
#[doc(alias = "func_80800700_ch2dbaddy")]
pub fn enter_own_state<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        DIE => {
            set_collidable(world, actor, false);
            walker::enter_state::<W, Baddy2d>(world, actor, DIE);
        }
        RETREAT => {
            walker::enter_state::<W, Baddy2d>(world, actor, RETREAT);
            walker::set_target_speed::<W, Baddy2d>(world, actor, RETREAT_SPEED);
        }
        HIDDEN => {
            walker::enter_state::<W, Baddy2d>(world, actor, HIDDEN);
            set_collidable(world, actor, false);
            if !driven(world, actor) {
                pick_model(world, actor);
                let model = member::<W, Baddy2d>(world, actor).model;
                world.set_model_keeping_animation(actor, model, 0);
            }
            set_visible(world, actor, false);
        }
        EMERGE => {
            walker::enter_state::<W, Baddy2d>(world, actor, EMERGE);
            set_visible(world, actor, true);
            set_touchable_next_frame(world, actor, false);
            set_collidable(world, actor, false);
            let position = world.actors().get(actor).position;
            let sound = world.content().enemies.baddy_2d.emerge_sound;
            world.play_one_shot(actor, Some(&position), sound);
        }
        _ => {}
    }
}

/// The voice of the emerging, once at its time.
#[doc(alias = "func_80800820_ch2dbaddy")]
pub fn play_emerge_voice<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let voice = world.content().enemies.baddy_2d.emerge_voice;
    world.play_one_shot_at(actor, Some(&position), voice, EMERGE_VOICE_TIME);
}

/// Picks one of the three models at random.
#[doc(alias = "func_80800850_ch2dbaddy")]
pub fn pick_model<W: Baddy2dWorld>(world: &mut W, actor: ActorIndex) {
    let models = world.content().enemies.baddy_2d.models;
    let index = world.next_int_in(0, models.len() as i32);
    member_mut::<W, Baddy2d>(world, actor).model = models[index as usize];
}
