//! The hillbilly (`ch/hillbilly.c`, overlay `chhillbilly`, 15 functions): a walker that waits
//! burrowed at its hideout, rises when it sights the player, chases, and walks back and ducks. Its
//! hand kicks up dust while it rises, and it bursts out of the ground when it is beaten.
//!
//! | Original | Rust |
//! |---|---|
//! | `chhillbilly_entrypoint_0` | [`info`] |
//! | `func_8080000C_chhillbilly` | [`first_update`] |
//! | `func_80800064_chhillbilly` | [`update`] |
//! | `func_80800298_chhillbilly` | [`draw`] |
//! | `func_808002F0_chhillbilly` | [`near_hideout`] |
//! | `func_80800348_chhillbilly` | [`emit_burst`] |
//! | `func_808003C8_chhillbilly` | [`should_rise`] |
//! | `func_8080042C_chhillbilly` | [`burrowing::driver_presses_action`] |
//! | `func_8080046C_chhillbilly` | [`on_activity_while_driven`] |
//! | `func_808004D0_chhillbilly` | [`burrowing::retreat_or_leave`] |
//! | `func_80800540_chhillbilly` | [`on_message`] |
//! | `func_808006B4_chhillbilly` | [`on_state_request`] |
//! | `func_80800894_chhillbilly` | [`enter_own_state`] |
//! | `func_80800944_chhillbilly` | [`emit_hand_dust`] |
//! | `func_808009D8_chhillbilly` | [`change_model`] |
//!
//! - The descriptor's standard slots (the path follower, the spawn) are not named here.
//! - **\[D\]** The original passes the burst's scale as its bits in an integer parameter; the port
//!   passes the number.

pub mod burrowing;

use self::burrowing::{
    BurrowerServices, RETREAT, RETREAT_SPEED, driver_presses_action, is_near, retreat_or_leave,
};
use super::ai::walker::common::{self, hold_gaze, marker_of};
use super::ai::walker::state::{
    ALERT, ATTACK, AWAY, BURNING, CHASE, DIE, FROZEN, IDLE, NOTICE, STROLL, WALK,
};
use super::ai::walker::{
    self, CHASE_OPTIONS, ChangeReason, Sighting, StateRequest, Walker, member, member_mut,
    motion_mut, set_notice_delay, state_of, suspended,
};
use crate::handlers::HILLBILLY_HIT;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, Embeds, KindDataRef, KindEntry, KindState};
use bt_core::math::vec3::{ShortVec3, Vec3, float_to_short, short_to_float};
use bt_core::time::seconds_to_frames;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chhillbilly`'s place in the overlay table.
pub const OVERLAY: u16 = 218;
/// The hillbilly's descriptor (`D_80800C60_chhillbilly`).
pub const HILLBILLY_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0C60);
/// The hillbilly's actor id.
pub const HILLBILLY: ActorId = ActorId(0x150);

/// Comes out of the ground.
pub const RISE: AnimationIndex = AnimationIndex(19);
/// Ducks into the ground.
pub const DUCK: AnimationIndex = AnimationIndex(20);
/// Waits burrowed.
pub const HIDDEN: AnimationIndex = AnimationIndex(22);

/// The model of the hillbilly out of the ground, and that of the burrowed one.
pub const STANDING_MODEL: u16 = 0x789;
pub const BURROWED_MODEL: u16 = 0x78A;
/// The scale of the collision with each model.
const STANDING_COLLISION_SCALE: f32 = 0.75;
const BURROWED_COLLISION_SCALE: f32 = 1.0;
/// The bone of the hand.
const HAND_BONE: i32 = 4;
/// The part of the model a beaten hillbilly drops: its selector.
const DROPPED_PART: i32 = 3;
/// The turn to the player while it rises: its factor, its dead zone and its largest step.
const RISE_TURN_FACTOR: f32 = 0.2;
const RISE_TURN_DEAD_ZONE: f32 = 60.0;
const RISE_TURN_MAX_STEP: f32 = 300.0;
/// The time of the rise's animation at which its sound plays.
const RISE_SOUND_TIME: f32 = 0.2;
/// The acceleration of the way back.
const RETREAT_ACCELERATION: f32 = 30.0;
/// How far below the hand the dust's second point lies.
const DUST_DEPTH: f32 = 20.0;
/// The particles of the dust in a frame, and those of the burst.
const DUST_COUNT: i32 = 3;
const BURST_COUNT: i32 = 1;
/// The seconds a touched hillbilly takes no notice of its target, and by how much it turns.
const TOUCHED_SECONDS: f32 = 2.0;
const TOUCHED_TURN: [f32; 2] = [70.0, 120.0];
/// The pieces of ice the hillbilly breaks into.
const ICE_CHUNK_COUNT: i32 = 7;

/// The hillbilly's data block 0 (0x28 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hillbilly {
    /// +0x00: the walker's part.
    pub walker: Walker,
    /// +0x1C: where the hand was last drawn.
    pub hand: ShortVec3,
    /// +0x22: where the hillbilly was placed.
    pub hideout: ShortVec3,
}

impl KindState for Hillbilly {}

impl Embeds<Walker> for Hillbilly {
    fn part(&self) -> &Walker {
        &self.walker
    }

    fn part_mut(&mut self) -> &mut Walker {
        &mut self.walker
    }
}

/// The hillbilly's ROM content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HillbillyData {
    /// `D_80800B54_chhillbilly`: the pieces of ice.
    pub ice_chunks: IceChunksRef,
    /// `D_80800CA8_chhillbilly`: the sound of the rise.
    pub rise_sound: SoundDesc,
    /// `D_80800CB4_chhillbilly`: the burst out of the ground.
    pub burst_particle: ParticleScriptRef,
    /// `D_80800CF0_chhillbilly`: the dust at the hand.
    pub dust_particle: ParticleScriptRef,
}

impl Default for HillbillyData {
    fn default() -> Self {
        Self {
            ice_chunks: IceChunksRef { list: 0, count: 0 },
            rise_sound: Default::default(),
            burst_particle: Default::default(),
            dust_particle: Default::default(),
        }
    }
}

/// What the hillbilly reaches of the rest of the game besides the services it shares with the 2D
/// baddy: one method per callee, with the port item and its bound.
pub trait HillbillyServices: BurrowerServices {
    /// `func_80103140`: gives the actor a model and an animation asset (`model::set_model`; bound
    /// `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;
    /// `_subaddieskeleton_entrypoint_3`: where a point of the model was drawn, or the actor's
    /// position; whether it was drawn (`kit::skeleton::drawn_point_or_position`; bound
    /// `ActorWorld + EngineWorld`).
    fn drawn_point_or_position(&mut self, marker: MarkerId, point: i32) -> (Vec3, bool);
    /// `func_800BBCB8`: bursts the particles of a script at a position
    /// (`particles::script::create_from_script`; needs the emitter manager).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
    /// `func_800DF744`: selects the shown state of a part of the model being drawn
    /// (`ModelSettings::set_part_selector`; needs the model renderer).
    fn set_part_selector(&mut self, index: i32, value: i32);
}

/// What the hillbilly's functions need of the world.
pub trait HillbillyWorld: HillbillyServices {}

impl<W: HillbillyServices> HillbillyWorld for W {}

/// The kind of the module.
pub fn hillbilly_kinds<W: HillbillyWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: HILLBILLY_DATA,
        info: info::<W>,
    };
    vec![(HILLBILLY, entry)]
}

/// The hillbilly's descriptor: the walker's remove hook, its contact handlers over the hillbilly's
/// block, and the other hooks of this module.
#[doc(alias = "chhillbilly_entrypoint_0")]
pub fn info<W: HillbillyWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        handlers: Some(HILLBILLY_HIT),
        ..walker::member_info::<W, Hillbilly>()
    }
}

/// Whether a controller drives the hillbilly.
fn driven<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.player_driven()
}

/// The model the hillbilly has.
fn model_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> u16 {
    world.markers().get(marker_of(world, actor)).model
}

/// Whether the beaten hillbilly has dropped the part of its model (a bit of its marker).
fn part_dropped<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let marker = world.markers().get(marker_of(world, actor));
    marker.packed.marker_bit_13()
}

/// Stores what [`part_dropped`] reads.
fn set_part_dropped<W: ActorWorld>(world: &mut W, actor: ActorIndex, dropped: bool) {
    let marker = marker_of(world, actor);
    let marker = world.markers_mut().get_mut(marker);
    marker.packed.set_marker_bit_13(dropped);
}

/// The first update: starts the walker; the hillbilly's place is its hideout, and its hand is there
/// too.
///
/// # Panics
///
/// If a coordinate does not fit an `i32` (the console stops there; the coordinates before it are
/// stored).
#[doc(alias = "func_8080000C_chhillbilly")]
pub fn first_update<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    if walker::start::<W, Hillbilly>(world, actor) {
        let position = world.actors().get(actor).position;
        let hillbilly = member_mut::<W, Hillbilly>(world, actor);
        float_to_short(&mut hillbilly.hideout, &position);
        float_to_short(&mut hillbilly.hand, &position);
    }
}

/// A frame: the walker's, then (unless the hillbilly is suspended) the place of the hand and the
/// frame of the hillbilly's own states; in the walker's idle, stroll and chase a driver can have it
/// duck.
///
/// # Panics
///
/// As [`first_update`], for the place of the hand.
#[doc(alias = "func_80800064_chhillbilly")]
pub fn update<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    walker::update::<W, Hillbilly>(world, actor);
    if suspended(world, actor) {
        return;
    }
    let marker = marker_of(world, actor);
    let (hand, _) = world.drawn_point_or_position(marker, HAND_BONE);
    float_to_short(&mut member_mut::<W, Hillbilly>(world, actor).hand, &hand);
    match state_of(world, actor) {
        IDLE | STROLL | CHASE if driver_presses_action(world, actor) => duck(world, actor),
        RISE => update_rise(world, actor),
        DUCK => {
            hold_gaze(world, actor);
            if world.is_stopped(actor) {
                change_model(world, actor, BURROWED_MODEL, false);
                walker::enter_state::<W, Hillbilly>(world, actor, HIDDEN);
            }
        }
        RETREAT => update_retreat(world, actor),
        HIDDEN if should_rise(world, actor) => rise(world, actor),
        _ => {}
    }
}

/// Stops the hillbilly and has it duck.
fn duck<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    walker::enter_state::<W, Hillbilly>(world, actor, DUCK);
    motion_mut(world, actor).speed = 0.0;
}

/// Has the burrowed hillbilly come out of the ground.
fn rise<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    change_model(world, actor, STANDING_MODEL, false);
    walker::enter_state::<W, Hillbilly>(world, actor, RISE);
}

/// RISE: dust at the hand, the turn to the player and the sound; then the hillbilly burns, idles
/// for its driver, or chases.
fn update_rise<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    emit_hand_dust(world, actor);
    let yaw = yaw_to_player(world.framework(), actor);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    world.turn_yaw(
        actor,
        RISE_TURN_FACTOR,
        RISE_TURN_DEAD_ZONE,
        RISE_TURN_MAX_STEP,
    );
    let position = world.actors().get(actor).position;
    let sound = world.content().enemies.hillbilly.rise_sound;
    world.play_one_shot_at(actor, Some(&position), sound, RISE_SOUND_TIME);
    if world.is_stopped(actor) {
        let next = if world.actors().get(actor).behaviour.burning() {
            BURNING
        } else if driven(world, actor) {
            IDLE
        } else {
            CHASE
        };
        walker::enter_state::<W, Hillbilly>(world, actor, next);
    }
}

/// RETREAT: the way back to the hideout, where the hillbilly ducks (without a step in that frame),
/// unless it sights its target again.
fn update_retreat<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    if walker::look_for_target::<W, Hillbilly>(world, actor) == Sighting::Nothing {
        if near_hideout(world, actor) {
            duck(world, actor);
            return;
        }
        if world.is_turn_frame(actor) {
            let mut hideout = Vec3::default();
            short_to_float(&mut hideout, &member::<W, Hillbilly>(world, actor).hideout);
            let body = world.actors_mut().get_mut(actor);
            body.target_yaw = yaw_towards(body, &hideout);
        }
    }
    walker::step::<W, Hillbilly>(world, actor, CHASE_OPTIONS, RETREAT_ACCELERATION);
}

/// The draw hook: the walker's, without the part of the model a beaten hillbilly has dropped.
#[doc(alias = "func_80800298_chhillbilly")]
pub fn draw<W: HillbillyWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let shown = !part_dropped(world, actor);
    world.set_part_selector(DROPPED_PART, i32::from(shown));
    common::draw(world, actor, list);
}

/// Whether the hillbilly is at its hideout.
#[doc(alias = "func_808002F0_chhillbilly")]
pub fn near_hideout<W: HillbillyWorld>(world: &W, actor: ActorIndex) -> bool {
    let position = &world.actors().get(actor).position;
    is_near(position, &member::<W, Hillbilly>(world, actor).hideout)
}

/// The burst of a beaten hillbilly: at its place while it is burrowed, else at its hand.
#[doc(alias = "func_80800348_chhillbilly")]
pub fn emit_burst<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    let mut point = world.actors().get(actor).position;
    if state_of(world, actor) != HIDDEN {
        short_to_float(&mut point, &member::<W, Hillbilly>(world, actor).hand);
    }
    let scale = world.actors().get(actor).scale;
    let burst = world.content().enemies.hillbilly.burst_particle;
    world.create_from_script(&point, None, scale, BURST_COUNT, burst);
}

/// Whether the burrowed hillbilly comes out: when its driver asks for it; without one when it burns
/// or notices its target.
#[doc(alias = "func_808003C8_chhillbilly")]
pub fn should_rise<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if driven(world, actor) {
        return driver_presses_action(world, actor);
    }
    world.actors().get(actor).behaviour.burning()
        || walker::look_for_target::<W, Hillbilly>(world, actor) == Sighting::Noticed
}

/// What a controller that takes over or lets go changes in a driven hillbilly: on its way back it
/// strolls, burrowed it comes out.
#[doc(alias = "func_8080046C_chhillbilly")]
pub fn on_activity_while_driven<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        RETREAT => walker::enter_state::<W, Hillbilly>(world, actor, STROLL),
        HIDDEN => rise(world, actor),
        _ => {}
    }
}

/// The message hook: a controller that takes over or lets go, the walker's requests for a state,
/// the respawn, the model of an activated hillbilly and the ice chunks are the hillbilly's own;
/// everything else is the walker's.
#[doc(alias = "func_80800540_chhillbilly")]
pub fn on_message<W: HillbillyWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::POSSESSED | Message::RELEASED => {
            let reply = walker::on_message::<W, Hillbilly>(world, actor, message, argument);
            if suspended(world, actor) {
                return reply;
            }
            if driven(world, actor) {
                on_activity_while_driven(world, actor);
            } else {
                retreat_or_leave::<W, Hillbilly>(world, actor);
            }
            1
        }
        Message::STATE_REQUEST => {
            let request = StateRequest::from_argument(argument);
            i32::from(on_state_request(world, actor, request))
        }
        Message::RESPAWN_STATE => {
            if matches!(argument, 0 | 4) {
                change_model(world, actor, BURROWED_MODEL, false);
                set_part_dropped(world, actor, false);
            }
            1
        }
        Message::ACTIVATED => {
            let model = match state_of(world, actor) {
                HIDDEN | AWAY => BURROWED_MODEL,
                _ => STANDING_MODEL,
            };
            change_model(world, actor, model, true);
            walker::on_message::<W, Hillbilly>(world, actor, message, argument)
        }
        Message::ICE_CHUNKS => {
            let chunks = IceChunksRef {
                count: ICE_CHUNK_COUNT,
                ..world.content().enemies.hillbilly.ice_chunks
            };
            world
                .replies_mut()
                .set_pointer(Some(ReplyRef::IceChunks(chunks)));
            chunks.count
        }
        _ => walker::on_message::<W, Hillbilly>(world, actor, message, argument),
    }
}

/// Whether the walker may enter the state it asks for. Where the hillbilly goes another way, this
/// enters that state and answers `false`.
#[doc(alias = "func_808006B4_chhillbilly")]
pub fn on_state_request<W: HillbillyWorld>(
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
                IDLE | STROLL => {
                    let own = if model_of(world, actor) == BURROWED_MODEL {
                        HIDDEN
                    } else {
                        RETREAT
                    };
                    enter_own_state(world, actor, own);
                    false
                }
                WALK => {
                    enter_own_state(world, actor, RETREAT);
                    false
                }
                ALERT => {
                    walker::enter_state::<W, Hillbilly>(world, actor, CHASE);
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
        ChangeReason::STRUCK => model_of(world, actor) == STANDING_MODEL,
        ChangeReason::BLOCKED | ChangeReason::DRIVEN => true,
        ChangeReason::BEATEN => {
            enter_own_state(world, actor, DIE);
            false
        }
        ChangeReason::RESPAWNED => {
            if request.state == FROZEN {
                change_model(world, actor, BURROWED_MODEL, false);
                world.set_smooth_transition(actor, false);
            }
            set_part_dropped(world, actor, false);
            true
        }
        ChangeReason::RECOVERED => {
            if driven(world, actor) {
                walker::enter_state::<W, Hillbilly>(world, actor, IDLE);
                return false;
            }
            true
        }
        _ => false,
    }
}

/// Enters one of the three states the hillbilly sets up itself: it dies (it bursts out of the
/// ground and drops a part), it walks back to its hideout, or it waits burrowed. Nothing for another
/// state.
#[doc(alias = "func_80800894_chhillbilly")]
pub fn enter_own_state<W: HillbillyWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        DIE => {
            emit_burst(world, actor);
            change_model(world, actor, STANDING_MODEL, false);
            set_collidable(world, actor, false);
            walker::enter_state::<W, Hillbilly>(world, actor, DIE);
            set_part_dropped(world, actor, true);
        }
        RETREAT => {
            walker::enter_state::<W, Hillbilly>(world, actor, RETREAT);
            walker::set_target_speed::<W, Hillbilly>(world, actor, RETREAT_SPEED);
        }
        HIDDEN => walker::enter_state::<W, Hillbilly>(world, actor, HIDDEN),
        _ => {}
    }
}

/// Dust at the hand, in every other frame of a hillbilly that was drawn.
#[doc(alias = "func_80800944_chhillbilly")]
pub fn emit_hand_dust<W: HillbillyWorld>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).activity.drawn_this_frame() || world.frame_masked(1) != 0 {
        return;
    }
    let mut hand = Vec3::default();
    short_to_float(&mut hand, &member::<W, Hillbilly>(world, actor).hand);
    let below = Vec3::new(hand.x, hand.y - DUST_DEPTH, hand.z);
    let dust = world.content().enemies.hillbilly.dust_particle;
    world.create_from_script(&hand, Some(&below), 1.0, DUST_COUNT, dust);
}

/// Gives the hillbilly a model with its animation asset, and the scale of the collision that goes
/// with the model; `keep_animation` keeps the running animation.
#[doc(alias = "func_808009D8_chhillbilly")]
pub fn change_model<W: HillbillyWorld>(
    world: &mut W,
    actor: ActorIndex,
    model: u16,
    keep_animation: bool,
) {
    let animation = world.markers().get(marker_of(world, actor)).animation;
    if keep_animation {
        world.set_model_keeping_animation(actor, model, animation);
    } else {
        world.set_model(actor, model, animation);
    }
    let scale = match model {
        STANDING_MODEL => STANDING_COLLISION_SCALE,
        BURROWED_MODEL => BURROWED_COLLISION_SCALE,
        _ => return,
    };
    world.actors_mut().get_mut(actor).set_collision_scale(scale);
}
