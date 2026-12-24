//! The dinosaur of Terrydactyland (`ch/dino/coaster.c`, overlay `chdinocoaster`, 5 functions): a
//! walker that tilts with the ground, lunges in its attack and talks to a player in the right form;
//! the end of its talk teaches the roar of the T-Rex.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdinocoaster_entrypoint_0` | [`info`] |
//! | `func_8080000C_chdinocoaster` | [`first_update`] |
//! | `func_80800064_chdinocoaster` | [`update`] |
//! | `func_808001C8_chdinocoaster` | [`on_message`] |
//! | `func_808002CC_chdinocoaster` | [`align_to_slope`] |
//!
//! - **\[D\] Two numbers of its own lie in [`Motion::velocity`]**, as in the original: the roll it
//!   turns to and the yaw it resumes after a talk. The walker's steps move by the speed and the yaw
//!   and leave the velocity alone.
//! - Nothing here enters [`FACE_PLAYER`]: the approach dialog's data names the
//!   animation, and with it the state, the dinosaur starts to talk with.

use super::ai::walker::{self, Walker, WalkerServices};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local_mut};
use bt_core::math::angle::{
    is_angle_within, slope_pitch_and_roll, turn_towards, turn_towards_damped,
};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::floor::floor_normal;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::talk::ApproachDialog;
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::player::AbilityId;
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;
use bt_game_core::subsystems::physics::steps::Motion;

/// The overlay `chdinocoaster`'s place in the overlay table.
pub const OVERLAY: u16 = 273;
/// The dinosaur's descriptor (`D_808004E0_chdinocoaster`).
pub const TDL_DINOSAUR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_04E0);
/// The dinosaur's actor id.
pub const TDL_DINOSAUR: ActorId = ActorId(0x39B);

/// The dinosaur's states besides the walker's.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    pub use super::walker::state::{ATTACK, STROLL};

    /// Turns to the player while it talks.
    pub const FACE_PLAYER: AnimationIndex = AnimationIndex(19);
    /// Turns back to where it was headed before the talk.
    pub const TURN_AWAY: AnimationIndex = AnimationIndex(20);
}
use state::{ATTACK, FACE_PLAYER, STROLL, TURN_AWAY};

/// How much larger than placed the dinosaur is.
const SCALE: f32 = 1.25;
/// The turn to the player: its factor, its dead zone and its largest step.
const FACE_FACTOR: f32 = 0.1;
const FACE_DEAD_ZONE: f32 = 1.5;
const FACE_MAX_STEP: f32 = 400.0;
/// The turn back: its factor, its dead zone and its largest step in a second, and how near to the
/// old yaw it ends.
const RESUME_FACTOR: f32 = 0.12;
const RESUME_DEAD_ZONE: f32 = 8.0;
const RESUME_MAX_STEP: f32 = 200.0;
const RESUME_TOLERANCE: f32 = 4.0;
/// The mark of the attack at which the dinosaur lunges, and the lunge's speed.
const LUNGE_MARK: f32 = 0.4;
const LUNGE_SPEED: f32 = 800.0;
/// The degrees in a second by which the dinosaur tilts.
const TILT_SPEED: f32 = 30.0;
/// The dialog after which the player knows the roar, and the roar.
const ROAR_TEXT: i16 = 0x17B8;
const ROAR: AbilityId = AbilityId(0x20);
/// The pieces of ice the dinosaur breaks into.
const ICE_CHUNK_COUNT: i32 = 10;

/// The dinosaur's ROM content.
#[derive(Clone, Debug, PartialEq)]
pub struct DinosaurData {
    /// `D_80800468_chdinocoaster`: the pieces of ice.
    pub ice_chunks: IceChunksRef,
    /// `D_80800528_chdinocoaster`: the dialog with a player near it.
    pub approach_dialog: ApproachDialog,
    /// `D_80800544_chdinocoaster`: the framing of the dialog's camera for a scale of 1.
    pub dialog_framing: [f32; 4],
}

impl Default for DinosaurData {
    fn default() -> DinosaurData {
        DinosaurData {
            ice_chunks: IceChunksRef { list: 0, count: 0 },
            approach_dialog: ApproachDialog::default(),
            dialog_framing: [0.0; 4],
        }
    }
}

/// What the dinosaur reaches of the rest of the game besides the walker's services: one method per
/// callee, with the port item and its bound.
pub trait DinosaurServices: WalkerServices {
    /// `_subaddiedialog_entrypoint_7`: starts the dialog of a player who approaches, if there is
    /// one (`kit::talk::approach`; bound `ApproachWorld`).
    fn approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog)
    -> Option<u32>;
    /// `func_80101FDC`: starts an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_8009032C`: teaches the main player an ability
    /// (`player::api::main_player::main_player_learn_ability`; bound `PartyWorld +
    /// BySlotServices`).
    fn main_player_learn_ability(&mut self, ability: AbilityId);
    /// `_gcdialogcamera_entrypoint_3`: frames the dialog's camera by a framing at a scale
    /// (`dialog::camera::set_shot_scaled`; bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
    /// `_gcdialogcamera_entrypoint_5`: the rotation the dialog's camera looks from
    /// (`dialog::camera::set_shot_direction`; bound `DialogCameraBounds`).
    fn set_shot_direction(&mut self, direction: &Vec3);
}

/// What the dinosaur's functions need of the world.
pub trait DinosaurWorld: DinosaurServices {}

impl<W: DinosaurServices> DinosaurWorld for W {}

/// The kind of the module.
pub fn tdl_dinosaur_kinds<W: DinosaurWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: TDL_DINOSAUR_DATA,
        info: info::<W>,
    };
    vec![(TDL_DINOSAUR, entry)]
}

/// The dinosaur's descriptor: the walker's draw, remove and contact hooks, and the other hooks of
/// this module.
#[doc(alias = "chdinocoaster_entrypoint_0")]
pub fn info<W: DinosaurWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..walker::member_info::<W, Walker>()
    }
}

/// The roll the dinosaur tilts to (its [pitch](bt_game_core::actors::framework::array::Actor) has
/// a field of the actor).
fn target_roll(motion: &mut Motion) -> &mut f32 {
    &mut motion.velocity.x
}

/// The yaw the dinosaur turns back to after a talk.
fn resume_yaw(motion: &mut Motion) -> &mut f32 {
    &mut motion.velocity.y
}

/// The first update: starts the walker and makes the dinosaur larger; it tilts to nothing yet.
#[doc(alias = "func_8080000C_chdinocoaster")]
pub fn first_update<W: DinosaurWorld>(world: &mut W, actor: ActorIndex) {
    walker::start::<W, Walker>(world, actor);
    let body = world.actors_mut().get_mut(actor);
    body.set_scale(body.scale * SCALE);
    body.target_pitch = 0.0;
    *target_roll(local_mut(world, actor)) = 0.0;
}

/// A frame: the dinosaur faces the player it talks to, turns back afterwards, or walks (and starts
/// a talk with a player who approaches); then it tilts with the ground.
#[doc(alias = "func_80800064_chdinocoaster")]
pub fn update<W: DinosaurWorld>(world: &mut W, actor: ActorIndex) {
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        FACE_PLAYER => {
            let yaw = yaw_to_player(world.framework(), actor);
            world.actors_mut().get_mut(actor).target_yaw = yaw;
            world.turn_yaw(actor, FACE_FACTOR, FACE_DEAD_ZONE, FACE_MAX_STEP);
            walker::keep_players_out::<W, Walker>(world, actor);
        }
        TURN_AWAY => {
            turn_back(world, actor);
            walker::keep_players_out::<W, Walker>(world, actor);
        }
        ATTACK => {
            if world.has_passed(actor, LUNGE_MARK) {
                local_mut::<W, Motion>(world, actor).speed = LUNGE_SPEED;
            }
            walker::update::<W, Walker>(world, actor);
        }
        _ => {
            let position = world.actors().get(actor).position;
            let dialog = world.content().enemies.tdl_dinosaur.approach_dialog;
            if world.approach(actor, &position, &dialog).is_some() {
                let yaw = world.actors().get(actor).rotation.y;
                *resume_yaw(local_mut(world, actor)) = yaw;
                set_collidable(world, actor, false);
            } else {
                walker::update::<W, Walker>(world, actor);
            }
        }
    }
    align_to_slope(world, actor);
}

/// A step of the turn back to the yaw from before the talk; the dinosaur strolls on once it is
/// there.
fn turn_back<W: DinosaurWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let target = *resume_yaw(local_mut(world, actor));
    let yaw = &mut world.actors_mut().get_mut(actor).rotation.y;
    *yaw = turn_towards_damped(
        *yaw,
        target,
        RESUME_FACTOR,
        delta * RESUME_DEAD_ZONE,
        delta * RESUME_MAX_STEP,
    );
    if is_angle_within(*yaw, target, RESUME_TOLERANCE) {
        walker::enter_state::<W, Walker>(world, actor, STROLL);
    }
}

/// The message hook: the end of the talk, the request for the ice chunks and the dialog camera are
/// the dinosaur's own; everything else is the walker's.
#[doc(alias = "func_808001C8_chdinocoaster")]
pub fn on_message<W: DinosaurWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => {
            world.start_animation(actor, TURN_AWAY);
            set_collidable(world, actor, true);
            let dialog = (argument >> 16) as i16;
            if dialog == ROAR_TEXT {
                world.main_player_learn_ability(ROAR);
            }
            1
        }
        Message::ICE_CHUNKS => {
            let chunks = IceChunksRef {
                count: ICE_CHUNK_COUNT,
                ..world.content().enemies.tdl_dinosaur.ice_chunks
            };
            world
                .replies_mut()
                .set_pointer(Some(ReplyRef::IceChunks(chunks)));
            chunks.count
        }
        Message::DIALOG_AIM_YOURSELF => {
            let direction = Vec3::new(0.0, yaw_to_player(world.framework(), actor), 0.0);
            let framing = world.content().enemies.tdl_dinosaur.dialog_framing;
            let scale = world.actors().get(actor).scale;
            world.set_shot_scaled(&framing, scale);
            world.set_shot_direction(&direction);
            1
        }
        _ => {
            if message == Message::ACTIVATED {
                // The first tilt after this is at once.
                let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
                lifecycle.set_kind_latch(false);
            }
            walker::on_message::<W, Walker>(world, actor, message, argument)
        }
    }
}

/// Tilts the dinosaur with the floor below it: at once the first time (the kind's latch is clear),
/// then by a limited step in each frame. Without a floor, or on a level one, it stands upright.
#[doc(alias = "func_808002CC_chdinocoaster")]
pub fn align_to_slope<W: DinosaurWorld>(world: &mut W, actor: ActorIndex) {
    let up = Vec3::new(0.0, 1.0, 0.0);
    let normal = floor_normal(world.framework(), actor).unwrap_or(up);
    let yaw = world.actors().get(actor).rotation.y;
    // The angles stay 0 on a level floor.
    let mut slope = Vec3::default();
    slope_pitch_and_roll(&mut slope, &normal, yaw, 1.0);
    *target_roll(local_mut(world, actor)) = slope.z;
    let body = world.actors_mut().get_mut(actor);
    body.target_pitch = slope.x;
    if body.lifecycle.kind_latch() {
        let step = world.frame_delta() * TILT_SPEED;
        let rotation = &mut world.actors_mut().get_mut(actor).rotation;
        rotation.x = turn_towards(rotation.x, slope.x, step);
        rotation.z = turn_towards(rotation.z, slope.z, step);
    } else {
        body.lifecycle.set_kind_latch(true);
        body.rotation.x = slope.x;
        body.rotation.z = slope.z;
    }
}
