//! Terry the Terrydactyl, the boss of Terrydactyland (TU `ch/dino/boss.c`, overlay `chdinoboss`, the
//! 34 functions of Terry; the overlay's second kind is the scene of the [`aftermath`]). Her family:
//! the nest's doors and its breakable piece ([`arena_bits`]), the goo she spits ([`phlegm`]), and
//! Terry unseen on the way up to her nest ([`phlegm_spitter`]).
//!
//! Terry sits on her nest until Banjo and Kazooie come near, blames them for her lost eggs, takes
//! off and fights in rounds. She hovers over the nest's edge and spits volleys of goo balls at
//! the player; then she circles the nest, and there she can be struck. After three hits she spits
//! at places all over the nest, flies off, and comes back when the hatched goo is gone. Shot down,
//! she crashes onto the nest and asks for her eggs, and once all four are back she sits there in
//! peace. The kind's state is its animation entry ([`states`]).
//!
//! Terry flies on a sphere around the nest's middle, the map's origin: her place is a pitch, a yaw
//! and a distance ([`Orbit`]). The camera of every player follows her in the fight ([`Camera`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chdinoboss_entrypoint_0` | [`terry_info`] (with the registration [`terry_kinds`]) |
//! | `func_80800018_chdinoboss` | [`first_update`] |
//! | `func_80800220_chdinoboss` | [`update`] |
//! | `func_80800C50_chdinoboss` | [`on_message`] |
//! | `func_80800E2C_chdinoboss` | [`eggs_returned`] |
//! | `func_80800E88_chdinoboss` | [`struck`] |
//! | `func_80800F28_chdinoboss` | [`shot`] |
//! | `func_80800F70_chdinoboss` | [`set_state`] |
//! | `func_80801408_chdinoboss` | [`dialog_ended`] |
//! | `func_808015AC_chdinoboss` | [`start_orbit`] |
//! | `func_80801660_chdinoboss` | [`set_orbit_offset`] |
//! | `func_808016C0_chdinoboss` | [`landing_effects`] |
//! | `func_808017A0_chdinoboss` | [`take_off_sound`] |
//! | `func_808017D0_chdinoboss` | [`hover_sound`] |
//! | `func_80801800_chdinoboss` | [`circle_sound`] |
//! | `func_80801830_chdinoboss` | [`fall_sound`] |
//! | `func_80801860_chdinoboss` | [`lying_sounds`] |
//! | `func_808018D0_chdinoboss` | [`beaten_sound`] |
//! | `func_80801900_chdinoboss` | [`spit_goo_ball`] |
//! | `func_80801A44_chdinoboss` | [`aim_point`] |
//! | `func_80801AE4_chdinoboss` | [`shuffle_route`] |
//! | `func_80801C28_chdinoboss` | [`volley_size`] |
//! | `func_80801C84_chdinoboss` | [`pause_between_shots`] |
//! | `func_80801CDC_chdinoboss` | [`show_health`] |
//! | `func_80801D08_chdinoboss` | [`turn`] |
//! | `func_80801DC8_chdinoboss` | [`update_camera`] |
//! | `func_80801E90_chdinoboss` | [`main_camera_pose`] |
//! | `func_80801ECC_chdinoboss` | [`set_all_camera_poses`] |
//! | `func_80801F44_chdinoboss` | [`set_all_camera_modes`] |
//! | `func_80801FAC_chdinoboss` | [`set_camera_mode`] |
//! | `func_8080232C_chdinoboss` | [`blend_camera`] |
//! | `func_8080248C_chdinoboss` | [`pod_shot`] |
//! | `func_80802500_chdinoboss` | [`end_pod_shot`] |
//! | `func_80802540_chdinoboss` | [`push_player_out`] |
//!
//! # Equivalence decisions
//!
//! - **Terry's health** is the last of the actor's three health counters.
//! - **The cut to the beaten Terry.** The original sets the "no transition" flag in its own
//!   animation table, plays the entry and clears the flag again. The port's table is ROM content,
//!   so the entry is played with `play_animation_without_transition`.
//! - **\[O5\] Arguments nobody reads** are dropped: those of the messages `STRUCK` and `SHOT`.
//! - **\[O6\] Results.** [`aim_point`] and [`main_camera_pose`] return what the original writes
//!   through pointers. [`shot`] has no result (the original declares one and returns none).
//! - **\[A\] Guards that are never hit.** A goo ball that could not be spawned (the original writes
//!   through the null pointer) and a present player without a camera stop the port.

use crate::interactables::{door, kind_data};
use crate::kind::{ActorInfo, KindBlock, KindEntry, KindState, block, block_mut, local_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::{
    angle_difference_magnitude, pitch_and_yaw_between_points, pitch_and_yaw_of_vector,
    signed_angle_difference, turn_towards, yaw_between_points, yaw_of_xz_vector,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{remap_clamped, remap_cosine_eased};
use bt_core::math::spatial::look_rotation;
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::{
    Vec3, add_assign, distance_squared, length, rotate_y, set_direction, set_direction_from_angles,
    set_length, set_xz_direction, short_to_float, subtract,
};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::handlers::set_handlers_enabled;
use bt_game_core::actors::framework::kind::{ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::kit::talk::ApproachDialog;
use bt_game_core::actors::framework::markers::{HandlersRef, MarkerId};
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::props::NodePropRef;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{
    ControlLock, InterruptId, InterruptReply, PlayerSlot, TransformationId, TransformationMask,
};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::CameraRef;
use bt_game_core::subsystems::camera::controller::ControllerMode;
use bt_game_core::subsystems::camera::pod::{CameraStep, PodFlags};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use std::mem;

pub mod aftermath;
pub mod arena_bits;
pub mod phlegm;
pub mod phlegm_spitter;

/// The overlay `chdinoboss`' place in the overlay table.
pub const OVERLAY: u16 = 270;
/// Where the descriptor lies: `D_80802B40_chdinoboss`.
pub const TERRY_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_2B40);
/// The actor id Terry is registered under.
pub const TERRY: ActorId = ActorId(0x36F);
/// The goo ball she spits.
pub const GOO_BALL: ActorId = ActorId(0x398);
/// The goo that hatches where a ball lands.
pub const GOO_BLOB: ActorId = ActorId(0x399);
/// The nest's two doors: the one the player comes in by, and the one that is opened at the end.
pub const ENTRY_DOOR: ActorId = ActorId(0x461);
pub const EXIT_DOOR: ActorId = ActorId(0x469);

/// The messages of the family that the catalogue does not have.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// The last egg is back in the nest: Terry thanks the player.
    pub const TALK_REQUEST: Message = Message(0x31);
}

/// The states of Terry: the animation entries of her table.
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Sitting on the nest, until the player comes.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Shown to the player who comes for the first time.
    pub const ENTRANCE: AnimationIndex = AnimationIndex(2);
    /// Talking before the fight.
    pub const TALK: AnimationIndex = AnimationIndex(3);
    /// A moment after the talk.
    pub const GET_READY: AnimationIndex = AnimationIndex(4);
    pub const TAKE_OFF: AnimationIndex = AnimationIndex(5);
    /// In the air, before the first volley.
    pub const RISEN: AnimationIndex = AnimationIndex(6);
    /// Hovering before a shot at the player.
    pub const AIM: AnimationIndex = AnimationIndex(7);
    /// Spitting a goo ball at the player.
    pub const SPIT: AnimationIndex = AnimationIndex(8);
    /// Hovering after a volley, until its goo balls have landed.
    pub const VOLLEY_OVER: AnimationIndex = AnimationIndex(9);
    /// Circling the nest, where she can be struck.
    pub const CIRCLE: AnimationIndex = AnimationIndex(10);
    /// Hovering before the volley all over the nest.
    pub const AIM_AT_ROUTE: AnimationIndex = AnimationIndex(11);
    /// Spitting a goo ball at a place of the nest.
    pub const SPIT_AT_ROUTE: AnimationIndex = AnimationIndex(12);
    pub const FLY_OFF: AnimationIndex = AnimationIndex(13);
    /// Away, until the hatched goo is gone.
    pub const AWAY: AnimationIndex = AnimationIndex(14);
    pub const COME_BACK: AnimationIndex = AnimationIndex(15);
    /// Beaten: tumbling to where she took off.
    pub const TUMBLE: AnimationIndex = AnimationIndex(16);
    pub const CRASH: AnimationIndex = AnimationIndex(17);
    pub const LIE: AnimationIndex = AnimationIndex(18);
    /// Lying, while the screen goes dark.
    pub const FADE_OUT: AnimationIndex = AnimationIndex(19);
    /// Beaten, ready to talk.
    pub const BEATEN: AnimationIndex = AnimationIndex(20);
    /// Beaten, in the talk that ends the fight.
    pub const BEATEN_TALK: AnimationIndex = AnimationIndex(21);
    pub const STRUCK: AnimationIndex = AnimationIndex(22);
    /// The shot that beats her.
    pub const SHOT_DOWN: AnimationIndex = AnimationIndex(23);
    /// Sitting on the nest again, with all her eggs.
    pub const CONTENT: AnimationIndex = AnimationIndex(24);
    /// Hovering over the beaten party.
    pub const TRIUMPH: AnimationIndex = AnimationIndex(25);
    /// Shown by the ending cutscene.
    pub const CUTSCENE: AnimationIndex = AnimationIndex(26);
}

use states::*;

/// The animations of the sitting and lying Terry (states 1 to 4, 18 to 21, 24 and 26).
const GROUND_ANIMATIONS: [i32; 3] = [0x163, 0x1C1, 0x1F7];

/// The map of the nest, and the cutscene after the fight.
const NEST: MapId = MapId(0x112);
const AFTERMATH_CUTSCENE: i32 = 0x33;
/// The cutscene mode the camera shows a fixed view in.
const FIXED_VIEW_CUTSCENE: i32 = 0x79;

/// Signals to the nest's other actors: Terry has flown off (set and cleared), and she fights.
const FLOWN_OFF: GameFlag = GameFlag(0);
const FIGHTING: GameFlag = GameFlag(1);
/// Terry is beaten.
const BEATEN_FLAG: GameFlag = GameFlag(0xE5);
/// The player has fought her before.
const MET: GameFlag = GameFlag(0x172);
/// The first of the four flags of the eggs that are back.
const EGGS_RETURNED: GameFlag = GameFlag(0x175);
const EGGS: i32 = 4;
/// Something keeps the risen Terry from starting the fight.
const FIGHT_HELD: GameFlag = GameFlag(0x6AD);
/// Her entry in the front end's replay menu.
const FRONTEND_ENTRY: i32 = 0x27;

/// The lines of the dialogs.
mod texts {
    /// The first talk, and the one of later visits.
    pub const GREETING: i32 = 0x17B3;
    pub const GREETING_AGAIN: i32 = 0x1801;
    /// The first time she circles, spits all over the nest, and comes back.
    pub const CIRCLING: i32 = 0x17FC;
    pub const SPITTING: i32 = 0x17B4;
    pub const COMING_BACK: i32 = 0x1802;
    pub const SHOT_DOWN: i32 = 0x17B5;
    /// The talk that ends the fight, and those with the beaten Terry.
    pub const DEFEAT: i32 = 0x17B6;
    pub const ABOUT_EGGS: i32 = 0x17B7;
    pub const ABOUT_EGGS_AGAIN: i32 = 0x120B;
    /// All eggs are back.
    pub const THANKS: i32 = 0x17DF;
    /// The replay is over (the replay's own text; an answer above 0 starts it again).
    pub const REPLAY_OVER: i32 = 0xCEB;
}

/// The options of her dialogs: before the fight, during it, after it, and of the replay's end.
const TALK_OPTIONS: u32 = 6;
const COMMENT_OPTIONS: u32 = 0x44;
const DEFEAT_OPTIONS: u32 = 0xE;
const REPLAY_OVER_OPTIONS: u32 = 0x4E;
/// Her portrait.
const SPEAKER: i16 = 0x57;

/// The string file of the intro texts and her name in it.
const INTRO_STRINGS: u16 = 0x18B9;
const NAME: i16 = 1;
const NAME_TIMING: u8 = 1;

/// The jiggies for beating her and for the eggs, and the mode they are spawned in.
const FIGHT_JIGGY: CollectibleRef = CollectibleRef::new(0x2C, CollectibleCategory::JIGGIES);
const EGGS_JIGGY: CollectibleRef = CollectibleRef::new(0x2F, CollectibleCategory::JIGGIES);
const JIGGY_MODE: u32 = 1;

const HEALTH_COUNTER: HudItem = HudItem(0xC8);
const FULL_HEALTH: u8 = 30;
/// The hits that end her circling.
const HITS_OF_ROUND: i16 = 3;

/// The phases of the music's theme.
const THEME_OFF: u32 = 0;
const THEME_TALK: u32 = 1;
const THEME_FIGHT: u32 = 6;

/// The transitions of the screen when the lying Terry is replaced by the beaten one.
const TO_DARK: i32 = 3;
const FROM_DARK: i32 = 4;

/// The hit sources Terry ignores: as long as she can be beaten, and afterwards.
const IGNORED_IN_FIGHT: u32 = 0x40;
const IGNORED_WHEN_BEATEN: u32 = 1;

/// The nodes that mark the places of the nest she spits at.
const ROUTE_PROP: i32 = 0x154;
const ROUTE_ROOM: usize = 20;
/// The most goo balls of a volley.
const VOLLEY_ROOM: usize = 8;

/// The points and the bones of her model: her body, her mouth, and the two bones that push the
/// player away.
const BODY_POINT: i32 = 4;
const MOUTH_POINT: i32 = 5;
const PUSHING_BONES: [i32; 2] = [6, 20];

/// The interrupt the main player gets when Terry takes the camera.
const CAMERA_TAKEN: InterruptId = InterruptId(0x93);

/// The middle of the nest.
const NEST_MIDDLE: Vec3 = Vec3::ZERO;

/// The first nodes of the shots of the nest's node camera, and their flags.
mod shots {
    use bt_game_core::subsystems::camera::pod::PodFlags;

    pub const GREETING: i32 = 1;
    pub const GET_READY: i32 = 4;
    pub const LIE: i32 = 0xA;
    /// The shot after the defeat; its end starts the aftermath.
    pub const FIGHT_JIGGY: i32 = 0xB;
    pub const GREETING_AGAIN: i32 = 0xD;
    pub const DEFEAT: i32 = 0x13;
    pub const THANKS: i32 = 0x1B;
    pub const EGGS_JIGGY: i32 = 0x22;
    pub const ABOUT_EGGS: i32 = 0x27;
    /// The first entrance; its end starts the greeting.
    pub const ENTRANCE: i32 = 0x28;
    pub const SHOT_DOWN: i32 = 0x2A;

    pub const FROZEN: PodFlags = PodFlags::FREEZE_PLAYER;
    pub const HELD: PodFlags = PodFlags::HOLD_AT_END;
    pub const FROZEN_AND_HELD: PodFlags = PodFlags(FROZEN.0 | HELD.0);
    /// The shot of the struck Terry goes along with her.
    pub const WITH_TERRY: PodFlags =
        PodFlags(FROZEN_AND_HELD.0 | PodFlags::RELATIVE_TO_TARGET.0 | PodFlags::SMOOTH_LOOK_AT.0);
}

/// Where Terry flies: on a sphere around the nest's middle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Orbit {
    pub pitch: f32,
    pub yaw: f32,
    pub distance: f32,
}

impl Orbit {
    /// Hovering over the nest's edge.
    const NEAR: (f32, f32) = (30.0, 2500.0);
    /// Circling, higher and farther away.
    const FAR: (f32, f32) = (40.0, 3500.0);

    fn set_height(&mut self, (pitch, distance): (f32, f32)) {
        self.pitch = pitch;
        self.distance = distance;
    }
}

/// How the players' cameras follow Terry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CameraMode(pub i16);

impl CameraMode {
    /// Not at all: the cameras are the players'.
    pub const FREE: Self = Self(0);
    /// Beside Terry, looking at the player.
    pub const BESIDE: Self = Self(1);
    /// From a fixed point beside her way, looking at her.
    pub const FLY_OFF: Self = Self(2);
    /// Still from the point of [`CameraMode::FLY_OFF`], as she comes back.
    pub const COME_BACK: Self = Self(3);
}

/// The camera of the fight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Camera {
    pub mode: CameraMode,
    /// Whether the main player's control is locked.
    pub player_locked: bool,
    /// Whether the view runs as a cutscene, with the letterbox.
    pub in_cutscene: bool,
    /// Whether the camera is still on its way from the pose it had when its mode changed.
    pub blending: bool,
    /// The seconds the way still takes, and those it takes in all.
    pub blend_timer: f32,
    pub blend_duration: f32,
    pub from_position: Vec3,
    pub from_rotation: Vec3,
    /// The yaw beside Terry, from her own: the side the camera was nearer to.
    pub side_yaw: f32,
    /// Whether the next view beside Terry begins without a way to it.
    pub cuts_in: bool,
    /// Cleared with the fixed view and never read.
    pub unused_168: f32,
    /// The point of the fixed view.
    pub fixed_position: Vec3,
}

/// Which of the comments of the fight Terry has made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub spitting: bool,
    pub coming_back: bool,
    pub circling: bool,
}

/// Terry's data block 0 (0x178 bytes). The fields stand in the original's order, except that the
/// bits and bytes of the comments are together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Terry {
    /// How many places of the route the nest has.
    pub route_len: i16,
    /// The goo balls of the volley all over the nest.
    pub route_shots: i16,
    /// The places Terry spits at.
    pub route: [Vec3; ROUTE_ROOM],
    /// The places of the volley all over the nest, by the number of shots that are left.
    pub order: [i16; VOLLEY_ROOM],
    /// Where she sits.
    pub home: Vec3,
    /// Where her body was drawn before she took off.
    pub start: Vec3,
    /// Her health when she began to circle; never read.
    pub round_health: i16,
    /// The hits since the last volley.
    pub hits: i16,
    pub shots_left: i32,
    /// The yaw of her flight at which she is where she took off.
    pub start_yaw: f32,
    /// Whether her orbit has begun.
    pub has_taken_off: bool,
    pub said: Said,
    /// Whether a shot of the node camera runs.
    pub shot_running: bool,
    pub orbit: Orbit,
    pub camera: Camera,
}

impl KindState for Terry {}

/// The ROM content of the family.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TerryContent {
    pub terry: TerryData,
    pub aftermath: aftermath::AftermathData,
    pub arena_bits: arena_bits::ArenaBitsData,
    pub phlegm: phlegm::PhlegmData,
    pub spitter: phlegm_spitter::SpitterData,
}

/// Terry's ROM content (`D_80802A20_chdinoboss` to `D_80802C98_chdinoboss`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TerryData {
    /// Where the player stands for the talk that ends the fight (`D_80802A20`).
    pub player_place: Vec3,
    /// Her weight hits the nest (`D_80802A2C`).
    pub impact_sound: SoundDesc,
    /// She spits (`D_80802A34`).
    pub spit_sound: SoundDesc,
    /// The beat of her wings (`D_80802A48`), sitting (`D_80802C14`), taking off (`D_80802C40`) and
    /// hovering (`D_80802C4C`).
    pub wing_sound: SoundDesc,
    pub sitting_wing_times: [f32; 4],
    pub take_off_times: [f32; 2],
    pub hover_times: [f32; 6],
    /// She is struck (`D_80802A58`).
    pub struck_sound: SoundDesc,
    /// The talk with the beaten Terry (`D_80802BD0`).
    pub beaten_dialog: ApproachDialog,
    /// What is heard of the sitting Terry: a rustle (`D_80802BEC`, `D_80802C28`), a call
    /// (`D_80802BF4`, `D_80802C34`) and a cry (`D_80802C04`).
    pub rustle_sound: SoundDesc,
    pub rustle_times: [f32; 2],
    pub call_sound: SoundDesc,
    pub call_times: [f32; 2],
    pub cry_sound: SoundDesc,
    /// Lying, she moans (`D_80802C68`) and pants (`D_80802C78`, `D_80802C88`).
    pub moan_sound: SoundDesc,
    pub pant_sound: SoundDesc,
    pub pant_times: [f32; 3],
    /// The beaten Terry sobs (`D_80802C98`).
    pub sob_sound: SoundDesc,
}

/// What Terry asks of the world besides the actors and the content: one method per original callee
/// whose port item's bound lies outside `ActorWorld` (rule 19a).
pub trait TerryServices: ActorWorld + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA564`: progress flags as a number (`ProgressWorld::progress_counter`).
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    /// `func_800EA05C`: the map the world is in (`Manager::current_map`; bound `ManagerWorld`).
    fn current_map(&mut self) -> MapId;
    /// `func_800D8FF8`: the frame's time in seconds (`FrameTime::delta`; bound `EngineWorld`).
    fn frame_delta(&mut self) -> f32;
    /// `func_800D9078`: counts a timer down; whether it has just run out (`FrameTime::step_timer`;
    /// bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_800D90A4`: counts a timer down; whether it has run out
    /// (`FrameTime::step_timer_or_expire`; bound `EngineWorld`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;
    /// `func_800DC298`: a random choice (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;
    /// `func_800DC128`: a random integer (`Rng::next_int_in`; bound `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC178`: a random number (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs
    /// (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `_glcutDll_entrypoint_6`: starts a cutscene (`cutscene::director::start_cutscene`; bound
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);
    /// `_glcutDll_entrypoint_17`: ends the cutscene (`cutscene::director::end_cutscene`; bound
    /// `DirectorBounds`).
    fn end_cutscene(&mut self);
    /// `func_800C9510`: whether the transition has covered the screen
    /// (`SceneServices::transition_covers_screen`).
    fn transition_covers_screen(&mut self) -> bool;
    /// `func_800C964C`: starts a listed transition of the screen
    /// (`SceneServices::start_listed_transition`).
    fn start_listed_transition(&mut self, index: i32);
    /// `func_800C52F4`: starts to open the letterbox of a view (`Letterbox::start_opening`; bound
    /// the view and its lenses).
    fn start_letterbox_opening(&mut self, view: i32, step: i32);
    /// `func_800C53EC`: starts to close the letterbox of a view (`Letterbox::start_closing`; bound
    /// the view and its lenses).
    fn start_letterbox_closing(&mut self, view: i32, step: i32);

    /// `func_800D395C`: whether the replay menu started the fight
    /// (`SessionWorld::in_replay_mode`).
    fn in_replay_mode(&mut self) -> bool;
    /// `_gcfrontend_entrypoint_9`: unlocks an entry of the replay menu
    /// (`SessionWorld::unlock_frontend_entry`).
    fn unlock_frontend_entry(&mut self, entry: i32);
    /// `_gcfrontend_entrypoint_10`: leaves the replay (`SessionWorld::leave_replay_entry`).
    fn leave_replay_entry(&mut self);
    /// `_gcfrontend_entrypoint_11`: starts the replay again (`SessionWorld::restart_replay_entry`).
    fn restart_replay_entry(&mut self);
    /// `_chintrotext_entrypoint_2`: shows the map's name (`intro_text::show_map_intro_text`; bound
    /// `IntroTextBounds`).
    fn show_map_intro_text(&mut self, even_excluded: bool) -> bool;
    /// `_chintrotext_entrypoint_1`: shows a line of a string file as an intro text
    /// (`intro_text::show_intro_text`; bound `IntroTextBounds`).
    fn show_intro_text(&mut self, strings: u16, index: i16, timing: u8, placement: IntroPlacement);
    /// `func_800D2498`: shows a counter of the HUD (`ui::show_counter`; bound `UiState + UiWorld`).
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
    /// `func_800D1000`: spawns a collectible (`registry::spawn_collectible`; bound
    /// `CollectibleServices`).
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    );

    /// `_subaddiedialog_entrypoint_11`: starts a dialog (`talk::start_dialog`; bound
    /// `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `_subaddiedialog_entrypoint_7`: the approach dialog of a kind with fixed texts
    /// (`talk::approach`; bound `ApproachWorld`).
    fn approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog)
    -> Option<u32>;
    /// `func_800C064C`: the dialog that runs (`Dialog::current`; bound `DialogState`).
    fn current_dialog(&mut self) -> i16;
    /// `func_800C067C`: ends the dialog if it is the one running (`dialog::end_dialog_if`; bound
    /// `DialogState + DialogWorld`).
    fn end_dialog_if(&mut self, id: i32) -> bool;

    /// `func_800F5EF8`: a player's camera (`player_control::player_camera`; bound `CameraState`).
    fn player_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_8010FFB0`: where a camera is, and its rotation (`controller::camera_pose`; bound
    /// `CameraState + ViewWorld`).
    fn camera_pose(&mut self, camera: CameraRef) -> (Vec3, Vec3);
    /// `func_8010FE14`: places a camera (`controller::set_camera_pose`; bound `CameraState +
    /// ViewWorld`).
    fn set_camera_pose(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    /// `func_8010F9C0`: sets what moves a camera (`controller::set_mode`; bound `CameraState +
    /// CameraWorld + PlayerWorld + StateMachineWorld + LifecycleWorld + AppearanceWorld +
    /// PartyWorld + ViewWorld + OcclusionWorld`).
    fn set_controller_mode(&mut self, camera: CameraRef, mode: ControllerMode);
    /// `_capod_entrypoint_13`: puts the main camera into a pod with a node camera
    /// (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `_capod_entrypoint_14`: releases the main camera's pod (`pod::main_release_pod`; bound
    /// `PodWorld`).
    fn main_release_pod(&mut self, keep_view: bool) -> i32;
    /// `func_800E15CC`: shakes the camera (`shakes::start_shake`; bound `CameraState +
    /// EngineWorld`).
    fn start_shake(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32) -> ShakeRef;
    /// `func_80018820`: a constant rumble of a controller (`Rumble::request_constant`; bound
    /// `EngineWorld`).
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32);

    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_8008FE68`: where the main player is (`main_player::player_position`; bound
    /// `PlayersState`).
    fn main_player_position(&mut self) -> Vec3;
    /// `func_8010D09C`: where a player will be after a time (`player_sense::predicted_position`;
    /// bound `PlayerWorld + EngineWorld`).
    fn predicted_position(&mut self, player: PlayerSlot, seconds: f32) -> Vec3;
    /// `func_800F6438`: whether a player is present (`queries::is_present`; bound `PlayersState`).
    fn is_present(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F64A4`: whether a player has one of the transformations
    /// (`queries::has_transformation_in`; bound `PlayersState`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
    /// `func_800F7B9C`: interrupts a player's state (`state_machine::send_interrupt`; bound
    /// `PlayersState + StateTableWorld`).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F4F34`: pushes a player out of a sphere on a column
    /// (`actions::push_out_of_sphere`; bound `PlayersState + BySlotServices`).
    fn push_out_of_sphere(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        height: f32,
        radius: f32,
    ) -> bool;
    /// `_subaddiemulti_entrypoint_6`: keeps every player within a circle
    /// (`kit::multi::keep_players_within`; bound `PlayerWorld`).
    fn keep_players_within(&mut self, centre: &Vec3, radius_squared: f32);
    /// `func_80090708`: locks or frees the main player's control
    /// (`set_main_player_control_lock`; bound `PartyWorld + PlayerWorld`).
    fn set_main_player_control_lock(&mut self, lock: ControlLock);
    /// `func_800907C0`: moves the main player to a point (`main_player_move_to`; bound
    /// `PartyWorld + PlayerWorld`).
    fn main_player_move_to(&mut self, position: &Vec3);
    /// `func_800906DC`: turns the main player (`main_player_set_rotation`; bound `PartyWorld +
    /// PlayerWorld`).
    fn main_player_set_rotation(&mut self, rotation: &Vec3);

    /// `func_800C6A7C`: the first triangle a segment hits; `to` ends at the hit
    /// (`collision::segment_hit`; bound `CollisionEnv`).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `_gccubesearch_entrypoint_9`: the node props with an id, at most `limit`
    /// (`SpatialState::props_with_id`).
    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>;

    /// `func_80102424`: plays an entry of the kind's animations, which becomes the actor's state
    /// (`playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80102424` with the flag `NO_TRANSITION` in the entry: plays it from one frame to the
    /// next (`playback::play_animation_without_transition`; bound `AnimationWorld + EngineWorld`).
    fn play_animation_without_transition(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101FDC`: starts an entry of the kind's animations without its flags
    /// (`playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101DDC`: whether the actor's animation has ended (`playback::is_stopped`; bound
    /// `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the animation has just passed a time (`playback::has_passed`;
    /// bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_801022E4`: the id of the animation the actor plays (`playback::animation_id`; bound
    /// `AnimationWorld`).
    fn animation_id(&mut self, actor: ActorIndex) -> i32;
    /// `_subaddieskeleton_entrypoint_0`: where a bone of the actor's model is
    /// (`kit::skeleton::bone_position`; bound `ResourceWorld`).
    fn bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>;
    /// `_subaddieskeleton_entrypoint_1`: a point of the actor's model as it was drawn last
    /// (`kit::skeleton::model_point`; bound `ActorWorld + EngineWorld`).
    fn model_point(&mut self, actor: ActorIndex, point: i32) -> Vec3;
    /// `_subaddieskeleton_entrypoint_2`: a point of the drawn model (`kit::skeleton::drawn_point`;
    /// bound `ActorWorld + EngineWorld`).
    fn drawn_point(&mut self, marker: MarkerId, point: i32) -> Option<Vec3>;
    /// `func_80102BF8`: turns the actor towards its target yaw (`rotation::turn_yaw`; bound
    /// `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);
    /// `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    /// `_subaddieaudioquick_entrypoint_3`: plays a sound once when the animation passes a time
    /// (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        time: f32,
    ) -> bool;
    /// `_subaddieaudioquick_entrypoint_4`: plays a sound once when the animation passes one of the
    /// times (`kit::audio::play_one_shot_at_any`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at_any(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        times: &[f32],
    ) -> bool;
    /// `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound
    /// `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);
}

/// The kind of this module, with the actor id it is registered under.
pub fn terry_kinds<W: TerryServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        TERRY,
        KindEntry {
            data: TERRY_DATA,
            info: terry_info::<W>,
        },
    )]
}

/// Terry's descriptor.
#[doc(alias = "chdinoboss_entrypoint_0")]
pub fn terry_info<W: TerryServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: TERRY,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(|world, actor, list| world.set_standard_draw(actor, list)),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(terry_block), None],
        ..ActorInfo::default()
    }
}

/// Terry's block 0, made when the actor is.
fn terry_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(Terry::default());
    block
}

/// Terry's block, to read.
fn terry<W: ActorWorld>(world: &W, actor: ActorIndex) -> &Terry {
    block(world, actor, 0)
}

/// Terry's block, to change.
fn terry_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut Terry {
    block_mut(world, actor, 0)
}

/// Terry's ROM content.
fn data<W: ContentWorld>(world: &W) -> &TerryData {
    &world.content().bosses.terry.terry
}

/// Terry's state.
fn state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Terry's health: the last of the actor's health counters.
fn health<W: ActorWorld>(world: &W, actor: ActorIndex) -> u8 {
    world.actors().get(actor).health[2]
}

fn set_health<W: ActorWorld>(world: &mut W, actor: ActorIndex, health: u8) {
    world.actors_mut().get_mut(actor).health[2] = health;
}

fn position<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

fn set_ignored_hit_sources<W: ActorWorld>(world: &mut W, actor: ActorIndex, sources: u32) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_ignored_hit_sources(sources);
}

fn set_vulnerable<W: ActorWorld>(world: &mut W, actor: ActorIndex, vulnerable: bool) {
    set_handlers_enabled(world.framework_mut(), actor, vulnerable);
}

fn set_timer<W: ActorWorld>(world: &mut W, actor: ActorIndex, seconds: f32) {
    world.actors_mut().get_mut(actor).timer = seconds;
}

/// Counts Terry's timer down; whether it has just run out.
fn step_timer<W: TerryServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let has_run_out = world.step_timer(&mut timer);
    set_timer(world, actor, timer);
    has_run_out
}

/// Terry says something.
fn say<W: TerryServices>(world: &mut W, actor: ActorIndex, text: i32, options: u32) {
    let this = world.actors().get(actor);
    let (marker, position) = (this.marker, this.position);
    world.start_dialog(marker, text as u32, options, &position, SPEAKER);
}

/// Terry's first update: whether she still is to be fought, and the places of the nest.
#[doc(alias = "func_80800018_chdinoboss")]
pub fn first_update<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(this.scale * 1.25);
    let home = this.position;
    let terry = terry_mut(world, actor);
    terry.home = home;
    terry.camera.mode = CameraMode::FREE;
    terry.camera.cuts_in = true;
    terry.round_health = FULL_HEALTH.into();
    world.clear_progress_flag(FIGHTING);
    set_health(world, actor, FULL_HEALTH);
    set_ignored_hit_sources(world, actor, IGNORED_IN_FIGHT);
    set_vulnerable(world, actor, false);

    if world.ending_cutscene_runs() {
        world.play_animation(actor, CUTSCENE);
    } else if world.in_replay_mode() {
        if world.progress_flag(MET) {
            pod_shot(world, actor, shots::GREETING_AGAIN, shots::FROZEN_AND_HELD);
            set_state(world, actor, TALK);
            say(world, actor, texts::GREETING_AGAIN, TALK_OPTIONS);
        } else {
            show_entrance(world, actor);
        }
    } else if world.progress_flag(BEATEN_FLAG) {
        world.start_animation(actor, BEATEN);
        set_ignored_hit_sources(world, actor, IGNORED_WHEN_BEATEN);
        if eggs_returned(world) == EGGS {
            world.start_animation(actor, CONTENT);
        }
    }
    if !world.in_replay_mode() && !world.ending_cutscene_runs() {
        world.show_map_intro_text(true);
    }

    let places = world.props_with_id(ROUTE_PROP, ROUTE_ROOM);
    terry_mut(world, actor).route_len = places.len() as i16;
    for (i, place) in places.into_iter().enumerate() {
        let place = world.framework().props.node(place).position;
        short_to_float(&mut terry_mut(world, actor).route[i], &place);
    }
}

/// Terry sees a player she does not know yet.
fn show_entrance<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    pod_shot(world, actor, shots::ENTRANCE, shots::FROZEN_AND_HELD);
    set_state(world, actor, ENTRANCE);
}

/// A frame of Terry.
#[doc(alias = "func_80800220_chdinoboss")]
pub fn update<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(FIGHTING) {
        show_health(world, actor);
    }
    match state(world, actor) {
        nesting @ (WAIT | ENTRANCE | TALK | GET_READY | TAKE_OFF | RISEN) => {
            update_entrance(world, actor, nesting)
        }
        attacking @ (AIM | SPIT | VOLLEY_OVER | AIM_AT_ROUTE | SPIT_AT_ROUTE) => {
            update_attack(world, actor, attacking)
        }
        flying @ (CIRCLE | FLY_OFF | AWAY | COME_BACK | STRUCK | TRIUMPH) => {
            update_flight(world, actor, flying)
        }
        beaten => update_defeat(world, actor, beaten),
    }
    update_camera(world, actor);

    let is_on_ground = GROUND_ANIMATIONS.contains(&world.animation_id(actor));
    if !is_on_ground || world.in_replay_mode() {
        world.keep_players_within(&NEST_MIDDLE, 1750.0 * 1750.0);
    }
}

/// Terry waits for the player, talks and takes off.
fn update_entrance<W: TerryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        WAIT | ENTRANCE | TALK => {
            watch_start(world, actor);
            if state == WAIT && player_comes_near(world, actor) {
                meet_player(world, actor);
            }
            landing_effects(world, actor);
        }
        GET_READY => {
            landing_effects(world, actor);
            if step_timer(world, actor) {
                world.set_theme_phase(THEME_FIGHT);
                set_state(world, actor, TAKE_OFF);
            }
        }
        TAKE_OFF => {
            take_off_sound(world, actor);
            if world.is_stopped(actor) {
                set_state(world, actor, RISEN);
            }
        }
        RISEN => {
            if !world.progress_flag(FIGHT_HELD) {
                end_pod_shot(world, actor);
                start_volley(world, actor);
                world.set_progress_flag(MET);
                world.unlock_frontend_entry(FRONTEND_ENTRY);
            }
            set_orbit_offset(world, actor, 0.0, 0.0);
            turn(world, actor, Facing::Player);
            hover_sound(world, actor);
        }
        _ => {}
    }
}

/// Keeps in mind where Terry's body is drawn: from there her flight begins.
fn watch_start<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let marker = world.actors().get(actor).marker;
    let marker = marker.expect("Terry has a marker");
    if let Some(body) = world.drawn_point(marker, BODY_POINT) {
        terry_mut(world, actor).start = body;
    }
}

/// Whether Banjo and Kazooie have come through the door into the nest.
fn player_comes_near<W: TerryServices>(world: &mut W, actor: ActorIndex) -> bool {
    let middle = Vec3::new(0.0, position(world, actor).y, 0.0);
    if !world
        .framework()
        .player_sense
        .noticeable_player_within(&middle, 1750)
    {
        return false;
    }
    let player = world.main_player();
    world.has_transformation_in(player, TransformationId::BANJO_KAZOOIE.mask())
        && world.framework().player_sense.position().z < 1000.0
}

/// The player is in the nest: Terry greets it, and the door closes behind it.
fn meet_player<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(MET) {
        pod_shot(world, actor, shots::GREETING_AGAIN, shots::FROZEN_AND_HELD);
        say(world, actor, texts::GREETING_AGAIN, TALK_OPTIONS);
        set_state(world, actor, TALK);
    } else {
        show_entrance(world, actor);
    }
    tell_door(world, ENTRY_DOOR, door::messages::CLOSE);
}

fn tell_door<W: ActorWorld>(world: &mut W, door: ActorId, message: Message) {
    send_to_actor_id(world, door.0.into(), message, 0);
}

/// Begins a volley at the player.
fn start_volley<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    set_state(world, actor, AIM);
    let shots = volley_size(world, actor);
    terry_mut(world, actor).shots_left = shots.into();
}

/// The volleys of goo balls: at the player, and at the places of the nest.
fn update_attack<W: TerryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        AIM => {
            turn(world, actor, Facing::Player);
            hover_sound(world, actor);
            if step_timer(world, actor) {
                set_state(world, actor, SPIT);
            }
        }
        SPIT => {
            turn(world, actor, Facing::Player);
            if spit_is_over(world, actor) {
                if terry(world, actor).shots_left > 0 {
                    set_state(world, actor, AIM);
                    let pause = pause_between_shots(world, actor);
                    set_timer(world, actor, pause);
                } else {
                    set_state(world, actor, VOLLEY_OVER);
                }
            }
        }
        VOLLEY_OVER => {
            turn(world, actor, Facing::Player);
            hover_sound(world, actor);
            if !is_there(world, GOO_BALL) && step_timer(world, actor) {
                set_state(world, actor, CIRCLE);
                set_timer(world, actor, 12.0);
            }
        }
        AIM_AT_ROUTE => {
            turn(world, actor, Facing::Middle);
            hover_sound(world, actor);
            if step_timer(world, actor) {
                set_state(world, actor, SPIT_AT_ROUTE);
            }
        }
        SPIT_AT_ROUTE => {
            turn(world, actor, Facing::Middle);
            if spit_is_over(world, actor) {
                if terry(world, actor).shots_left > 0 {
                    set_state(world, actor, SPIT_AT_ROUTE);
                    let pause = world.next_float_in(0.5, 1.0);
                    set_timer(world, actor, pause);
                } else {
                    set_state(world, actor, FLY_OFF);
                }
            }
        }
        _ => {}
    }
}

/// A frame of spitting: the sound, and the goo ball itself once the actors have run. Whether the
/// animation has ended.
fn spit_is_over<W: TerryServices>(world: &mut W, actor: ActorIndex) -> bool {
    let sound = data(world).spit_sound;
    sound_at(world, actor, sound, 0.65);
    if world.has_passed(actor, 0.7) {
        world.defer_message(actor, 1);
    }
    world.is_stopped(actor)
}

/// Whether there is an actor of a kind.
fn is_there<W: ActorWorld>(world: &W, id: ActorId) -> bool {
    first_of_id(world.framework(), id.0.into()).is_some()
}

/// How far Terry is from her orbit, in pitch and in distance: on it, and when she is away.
const ON_ORBIT: (f32, f32) = (0.0, 0.0);
const FAR_AWAY: (f32, f32) = (-70.0, 6500.0);
/// The seconds she takes to fly off, and to come back.
const FLIGHT_TIME: f32 = 4.0;

/// Terry circles the nest, is struck, flies off and comes back.
fn update_flight<W: TerryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        CIRCLE => {
            let delta = world.frame_delta();
            let orbit = &mut terry_mut(world, actor).orbit;
            orbit.yaw = normalize_degrees(orbit.yaw + delta * 16.0);
            set_orbit_offset(world, actor, 0.0, 0.0);
            turn(world, actor, Facing::Ahead);
            circle_sound(world, actor);
            if step_timer(world, actor) {
                if terry(world, actor).hits == 0 {
                    start_volley(world, actor);
                } else {
                    set_state(world, actor, AIM_AT_ROUTE);
                }
            }
        }
        FLY_OFF => {
            if fly(world, actor, ON_ORBIT, FAR_AWAY) {
                set_state(world, actor, AWAY);
                world.set_progress_flag(FLOWN_OFF);
            }
        }
        AWAY => {
            turn(world, actor, Facing::Middle);
            if !is_there(world, GOO_BLOB) {
                let mut timer = world.actors().get(actor).timer;
                let has_run_out = world.step_timer_or_expire(&mut timer);
                set_timer(world, actor, timer);
                if has_run_out {
                    set_state(world, actor, COME_BACK);
                    world.clear_progress_flag(FLOWN_OFF);
                }
            }
        }
        COME_BACK => {
            if fly(world, actor, FAR_AWAY, ON_ORBIT) {
                start_volley(world, actor);
            }
        }
        STRUCK => {
            let sound = data(world).struck_sound;
            sound_at(world, actor, sound, 0.45);
            if world.is_stopped(actor) {
                let next = if terry(world, actor).hits == HITS_OF_ROUND {
                    AIM_AT_ROUTE
                } else {
                    CIRCLE
                };
                set_state(world, actor, next);
            }
        }
        TRIUMPH => {
            turn(world, actor, Facing::Middle);
            hover_sound(world, actor);
        }
        _ => {}
    }
}

/// Flies Terry from one offset of her orbit to another in the time her timer still has; whether
/// she has arrived.
fn fly<W: TerryServices>(
    world: &mut W,
    actor: ActorIndex,
    from: (f32, f32),
    to: (f32, f32),
) -> bool {
    let has_arrived = step_timer(world, actor);
    let time_left = world.actors().get(actor).timer;
    let pitch = remap_clamped(time_left, 0.0, FLIGHT_TIME, to.0, from.0);
    let distance = remap_clamped(time_left, 0.0, FLIGHT_TIME, to.1, from.1);
    set_orbit_offset(world, actor, pitch, distance);
    turn(world, actor, Facing::Middle);
    hover_sound(world, actor);
    has_arrived
}

/// Terry falls, lies on the nest, and sits there beaten, without her eggs or with them.
fn update_defeat<W: TerryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        SHOT_DOWN => {
            let sound = data(world).struck_sound;
            sound_at(world, actor, sound, 0.45);
            if world.is_stopped(actor) {
                set_state(world, actor, TUMBLE);
            }
        }
        TUMBLE => {
            if tumble(world, actor) {
                let this = world.actors_mut().get_mut(actor);
                this.rotation.y = this.target_yaw;
                set_state(world, actor, CRASH);
                pod_shot(world, actor, shots::LIE, shots::FROZEN_AND_HELD);
            }
        }
        CRASH => {
            let sound = data(world).impact_sound;
            if sound_at(world, actor, sound, 0.35) {
                shake(world, 2.0, 0.45);
            }
            if world.is_stopped(actor) {
                set_state(world, actor, LIE);
            }
        }
        LIE => {
            if step_timer(world, actor) {
                if world.in_replay_mode() {
                    end_pod_shot(world, actor);
                    world.leave_replay_entry();
                } else {
                    set_state(world, actor, FADE_OUT);
                }
            }
            lying_sounds(world, actor);
        }
        FADE_OUT => {
            lying_sounds(world, actor);
            if !world.transition_covers_screen() {
                start_beaten_talk(world, actor);
            }
        }
        BEATEN => {
            let place = position(world, actor);
            let dialog = data(world).beaten_dialog;
            if world.approach(actor, &place, &dialog).is_some() {
                let marker = world.actors().get(actor).marker;
                world.main_enter_pod_with_node_camera(marker, None, shots::ABOUT_EGGS, shots::HELD);
            }
            beaten_sound(world, actor);
            push_player_out(world, actor);
        }
        BEATEN_TALK => {
            beaten_sound(world, actor);
            push_player_out(world, actor);
        }
        CONTENT => {
            push_player_out(world, actor);
            landing_effects(world, actor);
        }
        CUTSCENE => landing_effects(world, actor),
        _ => {}
    }
}

/// Terry tumbles around the nest to where she took off; whether she is there and looks at its
/// middle.
fn tumble<W: TerryServices>(world: &mut W, actor: ActorIndex) -> bool {
    let delta = world.frame_delta();
    let Terry {
        orbit, start_yaw, ..
    } = *terry(world, actor);
    let yaw = turn_towards(orbit.yaw, start_yaw, 25.0 * delta);
    terry_mut(world, actor).orbit.yaw = yaw;
    set_orbit_offset(world, actor, 0.0, 0.0);
    turn(world, actor, Facing::Middle);
    fall_sound(world, actor);
    angle_difference_magnitude(yaw, start_yaw) < 1.5 && world.actors().get(actor).facing_target(4.0)
}

/// Behind the dark screen, the lying Terry becomes the beaten one, and the player is put in front
/// of her for the talk that ends the fight.
fn start_beaten_talk<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    world.play_animation_without_transition(actor, BEATEN_TALK);
    set_camera_mode(world, actor, CameraMode::FREE, false);
    pod_shot(world, actor, shots::DEFEAT, shots::HELD);
    say(world, actor, texts::DEFEAT, DEFEAT_OPTIONS);

    let place = data(world).player_place;
    let yaw = yaw_between_points(&place, &position(world, actor));
    world.main_player_move_to(&place);
    world.main_player_set_rotation(&Vec3::new(0.0, yaw, 0.0));
    world.start_listed_transition(FROM_DARK);
}

/// The replies of Terry's message hook.
const UNKNOWN: i32 = 0;
const HANDLED: i32 = 1;

/// Terry's message hook.
#[doc(alias = "func_80800C50_chdinoboss")]
pub fn on_message<W: TerryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => struck(world, actor),
        Message::SHOT => shot(world, actor),
        Message::SHOT_END => return on_shot_ended(world, actor, argument).0,
        Message::DIALOG_ENDED => {
            dialog_ended(world, actor, argument >> 16, i32::from(argument as i16));
        }
        messages::TALK_REQUEST => {
            pod_shot(world, actor, shots::THANKS, shots::FROZEN_AND_HELD);
            say(world, actor, texts::THANKS, TALK_OPTIONS);
        }
        Message::AFTER_LOOP => spit_goo_ball(world, actor),
        Message::PLAYER_DIED => {
            if !world.in_replay_mode() {
                return UNKNOWN;
            }
            say(world, actor, texts::REPLAY_OVER, REPLAY_OVER_OPTIONS);
        }
        Message::PARTY_DEFEATED => {
            world.set_theme_phase(THEME_OFF);
            set_state(world, actor, TRIUMPH);
        }
        _ => return UNKNOWN,
    }
    HANDLED
}

/// A shot of the node camera has come to its end.
fn on_shot_ended<W: TerryServices>(world: &mut W, actor: ActorIndex, shot: i32) -> CameraStep {
    match shot {
        shots::FIGHT_JIGGY => {
            end_pod_shot(world, actor);
            world.start_cutscene(NEST, AFTERMATH_CUTSCENE);
        }
        shots::ENTRANCE => {
            pod_shot(world, actor, shots::GREETING, shots::FROZEN_AND_HELD);
            say(world, actor, texts::GREETING, TALK_OPTIONS);
            set_state(world, actor, TALK);
        }
        _ => return CameraStep::RUNNING,
    }
    CameraStep::POD_LEFT
}

/// How many of Terry's eggs are back in the nest.
#[doc(alias = "func_80800E2C_chdinoboss")]
pub fn eggs_returned<W: TerryServices>(world: &mut W) -> i32 {
    let flags = world.progress_counter(EGGS_RETURNED, EGGS);
    let all = (1 << EGGS) - 1;
    (flags & all).count_ones() as i32
}

/// Terry is struck: it counts only while she circles. The third hit of a round is the last one.
#[doc(alias = "func_80800E88_chdinoboss")]
pub fn struck<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(BEATEN_FLAG) || state(world, actor) != CIRCLE {
        return;
    }
    let hits = &mut terry_mut(world, actor).hits;
    *hits = hits.wrapping_add(1);
    if *hits == HITS_OF_ROUND {
        set_vulnerable(world, actor, false);
    }
    set_state(world, actor, STRUCK);
}

/// Terry is shot down: her health is used up.
#[doc(alias = "func_80800F28_chdinoboss")]
pub fn shot<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    if !world.progress_flag(BEATEN_FLAG) {
        set_state(world, actor, SHOT_DOWN);
        pod_shot(world, actor, shots::SHOT_DOWN, shots::WITH_TERRY);
    }
}

/// Puts Terry into a state: its animation, what it begins with, and the camera it is seen by.
#[doc(alias = "func_80800F70_chdinoboss")]
pub fn set_state<W: TerryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    world.play_animation(actor, state);
    match state {
        AIM | SPIT | VOLLEY_OVER | CIRCLE | AIM_AT_ROUTE | SPIT_AT_ROUTE | FLY_OFF | AWAY
        | COME_BACK => begin_flight(world, actor, state),
        SHOT_DOWN => begin_fall(world, actor),
        _ => begin_on_ground(world, actor, state),
    }
    let (camera, locks_player) = match state {
        AIM | SPIT | VOLLEY_OVER => (CameraMode::BESIDE, false),
        AIM_AT_ROUTE | SPIT_AT_ROUTE => (CameraMode::BESIDE, true),
        FLY_OFF => (CameraMode::FLY_OFF, true),
        COME_BACK => (CameraMode::COME_BACK, true),
        TUMBLE => (CameraMode::FREE, true),
        _ => (CameraMode::FREE, false),
    };
    set_camera_mode(world, actor, camera, locks_player);
}

/// What the states before the fight and after it begin with.
fn begin_on_ground<W: TerryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        TALK => world.set_theme_phase(THEME_TALK),
        GET_READY => pod_shot(world, actor, shots::GET_READY, shots::FROZEN_AND_HELD),
        TAKE_OFF => world.set_progress_flag(FIGHTING),
        RISEN => {
            if !world.progress_flag(MET) {
                world.show_intro_text(INTRO_STRINGS, NAME, NAME_TIMING, IntroPlacement::LowCentre);
            }
            start_orbit(world, actor);
        }
        CRASH => {
            let home = terry(world, actor).home;
            world.actors_mut().get_mut(actor).position = home;
        }
        LIE => set_timer(world, actor, 10.0),
        FADE_OUT => world.start_listed_transition(TO_DARK),
        _ => {}
    }
}

/// What the states of the fight begin with.
fn begin_flight<W: TerryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        AIM => {
            enter_orbit(world, actor, Orbit::NEAR);
            let pause = world.next_float_in(2.0, 4.0);
            set_timer(world, actor, pause);
        }
        SPIT => use_shot(world, actor),
        VOLLEY_OVER => {
            set_timer(world, actor, 0.7);
            terry_mut(world, actor).hits = 0;
        }
        CIRCLE => {
            enter_orbit(world, actor, Orbit::FAR);
            if !mem::replace(&mut terry_mut(world, actor).said.circling, true) {
                say(world, actor, texts::CIRCLING, COMMENT_OPTIONS);
            }
            set_vulnerable(world, actor, true);
            terry_mut(world, actor).round_health = health(world, actor).into();
        }
        AIM_AT_ROUTE => {
            enter_orbit(world, actor, Orbit::NEAR);
            set_vulnerable(world, actor, false);
            let pause = world.next_float_in(1.0, 2.0);
            set_timer(world, actor, pause);
            let shots = volley_size(world, actor);
            let terry = terry_mut(world, actor);
            terry.route_shots = shots.into();
            terry.shots_left = shots.into();
            shuffle_route(world, actor);
        }
        SPIT_AT_ROUTE => {
            if !mem::replace(&mut terry_mut(world, actor).said.spitting, true) {
                if i32::from(world.current_dialog()) == texts::CIRCLING {
                    world.end_dialog_if(texts::CIRCLING);
                }
                say(world, actor, texts::SPITTING, COMMENT_OPTIONS);
            }
            use_shot(world, actor);
        }
        FLY_OFF => {
            enter_orbit(world, actor, Orbit::FAR);
            set_timer(world, actor, FLIGHT_TIME);
        }
        AWAY => {
            set_visible(world, actor, false);
            set_timer(world, actor, 2.0);
        }
        COME_BACK => {
            if !mem::replace(&mut terry_mut(world, actor).said.coming_back, true) {
                say(world, actor, texts::COMING_BACK, COMMENT_OPTIONS);
            }
            set_visible(world, actor, true);
            set_timer(world, actor, FLIGHT_TIME);
        }
        _ => {}
    }
}

/// Terry is beaten: she falls from where she took off.
fn begin_fall<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let terry = terry_mut(world, actor);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&terry.start, &NEST_MIDDLE, &mut angles);
    terry.orbit.pitch = normalize_degrees(-angles.x);
    terry.orbit.distance = length(&terry.start);
    terry.start_yaw = normalize_degrees_signed(terry.start_yaw);
    set_orbit_offset(world, actor, 0.0, 0.0);
    set_ignored_hit_sources(world, actor, IGNORED_WHEN_BEATEN);
    set_vulnerable(world, actor, false);
    say(world, actor, texts::SHOT_DOWN, COMMENT_OPTIONS);
    world.set_progress_flag(BEATEN_FLAG);
    world.clear_progress_flag(FIGHTING);
    world.set_theme_phase(THEME_OFF);
    set_health(world, actor, 0);
    show_health(world, actor);
}

/// Puts Terry at a height of her flight.
fn enter_orbit<W: TerryServices>(world: &mut W, actor: ActorIndex, height: (f32, f32)) {
    terry_mut(world, actor).orbit.set_height(height);
    set_orbit_offset(world, actor, 0.0, 0.0);
}

fn use_shot<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let shots_left = &mut terry_mut(world, actor).shots_left;
    *shots_left = shots_left.wrapping_sub(1);
}

fn set_visible<W: ActorWorld>(world: &mut W, actor: ActorIndex, visible: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_visible(visible);
}

/// Terry goes on after a dialog has ended.
#[doc(alias = "func_80801408_chdinoboss")]
pub fn dialog_ended<W: TerryServices>(world: &mut W, actor: ActorIndex, text: i32, answer: i32) {
    match text {
        texts::GREETING | texts::GREETING_AGAIN => {
            set_state(world, actor, GET_READY);
            set_timer(world, actor, 0.75);
        }
        texts::CIRCLING | texts::SPITTING | texts::SHOT_DOWN => {}
        texts::DEFEAT => {
            world.spawn_collectible(FIGHT_JIGGY, None, JIGGY_MODE, None);
            pod_shot(world, actor, shots::FIGHT_JIGGY, shots::FROZEN);
            set_state(world, actor, BEATEN);
            tell_door(world, ENTRY_DOOR, door::messages::OPEN);
            tell_door(world, EXIT_DOOR, door::messages::OPEN);
        }
        texts::ABOUT_EGGS | texts::ABOUT_EGGS_AGAIN => {
            set_state(world, actor, BEATEN);
            world.main_release_pod(false);
        }
        texts::THANKS => {
            world.spawn_collectible(EGGS_JIGGY, None, JIGGY_MODE, None);
            pod_shot(world, actor, shots::EGGS_JIGGY, shots::FROZEN);
            world.play_animation(actor, CONTENT);
        }
        texts::REPLAY_OVER => {
            if answer > 0 {
                world.restart_replay_entry();
            } else {
                world.leave_replay_entry();
            }
        }
        _ => {
            if world.progress_flag(BEATEN_FLAG) {
                set_state(world, actor, BEATEN);
            }
        }
    }
}

/// Begins Terry's flight where her body was drawn when she took off.
#[doc(alias = "func_808015AC_chdinoboss")]
pub fn start_orbit<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let yaw = normalize_degrees(this.rotation.y + 180.0);
    let terry = terry_mut(world, actor);
    if mem::replace(&mut terry.has_taken_off, true) {
        return;
    }
    let start = terry.start;
    world.actors_mut().get_mut(actor).position = start;
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&start, &NEST_MIDDLE, &mut angles);
    let terry = terry_mut(world, actor);
    terry.start_yaw = yaw;
    terry.orbit = Orbit {
        pitch: normalize_degrees_signed(-angles.x),
        yaw,
        distance: length(&start),
    };
}

/// Puts Terry at her place in the flight, off by a pitch and a distance.
#[doc(alias = "func_80801660_chdinoboss")]
pub fn set_orbit_offset<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    pitch: f32,
    distance: f32,
) {
    let orbit = terry(world, actor).orbit;
    set_direction(
        &mut world.actors_mut().get_mut(actor).position,
        orbit.pitch + pitch,
        orbit.yaw,
        orbit.distance + distance,
    );
}

/// Plays one of Terry's sounds where she is, when her animation passes a time.
fn sound_at<W: TerryServices>(
    world: &mut W,
    actor: ActorIndex,
    sound: SoundDesc,
    time: f32,
) -> bool {
    let position = position(world, actor);
    world.play_one_shot_at(actor, Some(&position), sound, time)
}

/// Plays one of Terry's sounds where she is, when her animation passes one of the times.
fn sound_at_any<W: TerryServices>(
    world: &mut W,
    actor: ActorIndex,
    sound: SoundDesc,
    times: &[f32],
) {
    let position = position(world, actor);
    world.play_one_shot_at_any(actor, Some(&position), sound, times);
}

/// Terry's weight shakes the nest and the first controller.
fn shake<W: TerryServices>(world: &mut W, intensity: f32, duration: f32) {
    world.start_shake(ShakeAxis::UP, 30.0, 0.9);
    world.start_rumble(0, intensity, duration);
}

/// What is heard and felt of the Terry who sits and stamps on her nest.
#[doc(alias = "func_808016C0_chdinoboss")]
pub fn landing_effects<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let TerryData {
        impact_sound,
        rustle_sound,
        rustle_times,
        wing_sound,
        sitting_wing_times,
        call_sound,
        call_times,
        cry_sound,
        ..
    } = *data(world);
    if sound_at(world, actor, impact_sound, 0.94) {
        shake(world, 1.0, 0.3);
    }
    sound_at_any(world, actor, rustle_sound, &rustle_times);
    sound_at_any(world, actor, wing_sound, &sitting_wing_times);
    sound_at_any(world, actor, call_sound, &call_times);
    sound_at(world, actor, cry_sound, 0.07);
}

/// Her wings beat as she takes off.
#[doc(alias = "func_808017A0_chdinoboss")]
pub fn take_off_sound<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let TerryData {
        wing_sound,
        take_off_times,
        ..
    } = *data(world);
    sound_at_any(world, actor, wing_sound, &take_off_times);
}

/// Her wings beat as she hovers.
#[doc(alias = "func_808017D0_chdinoboss")]
pub fn hover_sound<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let TerryData {
        wing_sound,
        hover_times,
        ..
    } = *data(world);
    sound_at_any(world, actor, wing_sound, &hover_times);
}

/// Her wings beat as she circles.
#[doc(alias = "func_80801800_chdinoboss")]
pub fn circle_sound<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let sound = data(world).wing_sound;
    sound_at(world, actor, sound, 0.23);
}

/// Her wings flap as she tumbles.
#[doc(alias = "func_80801830_chdinoboss")]
pub fn fall_sound<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let sound = data(world).wing_sound;
    sound_at(world, actor, sound, 0.28);
}

/// What is heard of the lying Terry.
#[doc(alias = "func_80801860_chdinoboss")]
pub fn lying_sounds<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let TerryData {
        impact_sound,
        moan_sound,
        pant_sound,
        pant_times,
        ..
    } = *data(world);
    sound_at(world, actor, impact_sound, 0.8);
    sound_at(world, actor, moan_sound, 0.65);
    sound_at_any(world, actor, pant_sound, &pant_times);
}

/// The beaten Terry sobs.
#[doc(alias = "func_808018D0_chdinoboss")]
pub fn beaten_sound<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let sound = data(world).sob_sound;
    sound_at(world, actor, sound, 0.1);
}

/// Spits a goo ball from Terry's mouth: at the player, or in the volley all over the nest at the
/// next place of the route. Only a ball of that volley hatches.
///
/// # Panics
///
/// If the ball could not be spawned (the original writes through the null pointer).
#[doc(alias = "func_80801900_chdinoboss")]
pub fn spit_goo_ball<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let at_player = state(world, actor) == SPIT;
    let target = if at_player {
        aim_point(world, actor)
    } else {
        let terry = terry(world, actor);
        terry.route[terry.order[terry.shots_left as usize] as usize]
    };
    let mouth = world.model_point(actor, MOUTH_POINT);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&mouth, &target, &mut angles);
    let ball = spawn_at_point(world, GOO_BALL, &mouth, truncate_to_i32(angles.y))
        .expect("Terry's goo ball is spawned");
    let scale = world.next_float_in(2.0, 4.0);

    let velocity = &mut local_mut::<W, Motion>(world, ball).velocity;
    subtract(velocity, &target, &mouth);
    set_length(velocity, 3500.0);
    let ball = world.actors_mut().get_mut(ball);
    ball.set_scale(scale);
    ball.lifecycle.set_kind_latch(!at_player);
}

/// The place on the ground where the player will be in a second, or where it is when there is no
/// ground.
#[doc(alias = "func_80801A44_chdinoboss")]
pub fn aim_point<W: TerryServices>(world: &mut W, actor: ActorIndex) -> Vec3 {
    let player = world.main_player();
    let mut ground = world.predicted_position(player, 1.0);
    let mut above = ground;
    above.y += 400.0;
    ground.y -= 350.0;
    let skip = SurfaceFlags(world.actors().get(actor).collision_filter);
    let hit = world.segment_hit(&above, &mut ground, &mut Vec3::default(), skip);
    if hit.is_some() {
        ground
    } else {
        world.framework().player_sense.position()
    }
}

/// Draws the places of the volley all over the nest: each one once, and none near the player.
#[doc(alias = "func_80801AE4_chdinoboss")]
pub fn shuffle_route<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    /// The square of the distance the player is safe in, 400.
    const SAFE_DISTANCE_SQUARED: f32 = 160_000.0;
    let player = world.framework().player_sense.position();
    let places = terry(world, actor).route_len.into();
    let shots = terry(world, actor).route_shots.max(0) as usize;
    for i in 0..shots {
        let place = loop {
            let place = world.next_int_in(0, places) as i16;
            let Terry { route, order, .. } = terry(world, actor);
            if !order[..i].contains(&place)
                && distance_squared(&player, &route[place as usize]) > SAFE_DISTANCE_SQUARED
            {
                break place;
            }
        };
        terry_mut(world, actor).order[i] = place;
    }
}

/// The goo balls of a volley: the weaker Terry is, the more.
#[doc(alias = "func_80801C28_chdinoboss")]
pub fn volley_size<W: ActorWorld>(world: &W, actor: ActorIndex) -> u8 {
    match health(world, actor) {
        0..=6 => 6,
        7..=12 => 5,
        13..=18 => 4,
        19..=24 => 3,
        _ => 2,
    }
}

/// The seconds between two shots at the player: the weaker Terry is, the fewer.
#[doc(alias = "func_80801C84_chdinoboss")]
pub fn pause_between_shots<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    let health = health(world, actor).into();
    remap_clamped(health, 0.0, FULL_HEALTH.into(), 0.3, 1.8)
}

/// Shows Terry's health in the HUD.
#[doc(alias = "func_80801CDC_chdinoboss")]
pub fn show_health<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let health = health(world, actor).into();
    world.show_counter(HEALTH_COUNTER, health, 0);
}

/// Where the flying Terry looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    /// At the nest's middle.
    Middle,
    /// Along her way around the nest.
    Ahead,
    /// At the player.
    Player,
}

/// Turns Terry a step towards where she is to look.
#[doc(alias = "func_80801D08_chdinoboss")]
pub fn turn<W: TerryServices>(world: &mut W, actor: ActorIndex, facing: Facing) {
    let player = world.framework().player_sense.position();
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = match facing {
        Facing::Middle => yaw_towards(this, &NEST_MIDDLE),
        Facing::Ahead => yaw_towards(this, &NEST_MIDDLE) - 90.0,
        Facing::Player => yaw_towards(this, &player),
    };
    world.turn_yaw(actor, 0.1, 0.05, 120.0);
}

/// Lets the players' cameras follow Terry, as the camera's mode has it.
#[doc(alias = "func_80801DC8_chdinoboss")]
pub fn update_camera<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let camera = terry(world, actor).camera;
    match camera.mode {
        CameraMode::BESIDE => {
            let player = world.main_player_position();
            let this = world.actors().get(actor);
            let mut offset = Vec3::ZERO;
            set_direction(&mut offset, 60.0, camera.side_yaw, 2800.0);
            let mut place = Vec3::ZERO;
            rotate_y(&mut place, &offset, this.rotation.y);
            add_assign(&mut place, &this.position);
            blend_camera(world, actor, &place, &player);
        }
        CameraMode::FLY_OFF | CameraMode::COME_BACK => {
            let target = position(world, actor);
            blend_camera(world, actor, &camera.fixed_position, &target);
        }
        _ => {}
    }
}

/// Where the main player's camera is, and its rotation.
///
/// # Panics
///
/// If the main player has no camera.
#[doc(alias = "func_80801E90_chdinoboss")]
pub fn main_camera_pose<W: TerryServices>(world: &mut W) -> (Vec3, Vec3) {
    let player = world.main_player();
    let camera = camera_of(world, player);
    world.camera_pose(camera)
}

fn camera_of<W: TerryServices>(world: &mut W, player: PlayerSlot) -> CameraRef {
    let camera = world.player_camera(player);
    camera.expect("a present player has a camera")
}

/// Places the camera of every present player.
///
/// # Panics
///
/// If a present player has no camera.
#[doc(alias = "func_80801ECC_chdinoboss")]
pub fn set_all_camera_poses<W: TerryServices>(world: &mut W, position: &Vec3, rotation: &Vec3) {
    for player in PlayerSlot::all() {
        if world.is_present(player) != 0 {
            let camera = camera_of(world, player);
            world.set_camera_pose(camera, position, rotation);
        }
    }
}

/// Sets what moves the camera of every present player.
///
/// # Panics
///
/// If a present player has no camera.
#[doc(alias = "func_80801F44_chdinoboss")]
pub fn set_all_camera_modes<W: TerryServices>(world: &mut W, mode: ControllerMode) {
    for player in PlayerSlot::all() {
        if world.is_present(player) != 0 {
            let camera = camera_of(world, player);
            world.set_controller_mode(camera, mode);
        }
    }
}

/// Changes how the cameras follow Terry, and whether the main player can move meanwhile.
#[doc(alias = "func_80801FAC_chdinoboss")]
pub fn set_camera_mode<W: TerryServices>(
    world: &mut W,
    actor: ActorIndex,
    mode: CameraMode,
    locks_player: bool,
) {
    let camera = terry(world, actor).camera;
    if locks_player != camera.player_locked {
        world.set_main_player_control_lock(if locks_player {
            ControlLock::LISTENING
        } else {
            ControlLock::NONE
        });
        terry_mut(world, actor).camera.player_locked = locks_player;
    }
    if mode == camera.mode {
        return;
    }

    let (from_position, from_rotation) = main_camera_pose(world);
    let camera = &mut terry_mut(world, actor).camera;
    camera.from_position = from_position;
    camera.from_rotation = from_rotation;
    if camera.mode == CameraMode::FREE {
        let player = world.main_player();
        world.send_interrupt(player, CAMERA_TAKEN);
    }
    let blends = match mode {
        CameraMode::FREE => {
            return_cameras(world);
            false
        }
        CameraMode::BESIDE => {
            set_all_camera_modes(world, ControllerMode::TERRY);
            look_from_side(world, actor, &from_position)
        }
        CameraMode::FLY_OFF => {
            set_all_camera_modes(world, ControllerMode::TERRY);
            fix_camera(world, actor);
            false
        }
        CameraMode::COME_BACK => {
            set_all_camera_modes(world, ControllerMode::TERRY);
            false
        }
        _ => true,
    };
    let is_scene = match mode {
        CameraMode::BESIDE => matches!(state(world, actor), AIM_AT_ROUTE | SPIT_AT_ROUTE),
        _ => matches!(mode, CameraMode::FLY_OFF | CameraMode::COME_BACK),
    };
    show_as_cutscene(world, actor, is_scene);

    let camera = &mut terry_mut(world, actor).camera;
    camera.mode = mode;
    camera.blending = blends;
    if blends {
        camera.blend_timer = 1.0;
        camera.blend_duration = 1.0;
    }
}

/// Gives the cameras back to the players, near the main player and in the direction they were.
fn return_cameras<W: TerryServices>(world: &mut W) {
    let player = world.main_player_position();
    let (position, rotation) = main_camera_pose(world);
    let mut offset = Vec3::ZERO;
    subtract(&mut offset, &position, &player);
    set_length(&mut offset, 600.0);
    let mut place = player;
    add_assign(&mut place, &offset);
    set_all_camera_poses(world, &place, &rotation);
    set_all_camera_modes(world, ControllerMode::DYNAMIC);
}

/// Chooses the side of Terry the camera looks from: the one it is nearer to. Whether it is to go
/// there on a way; the first time it cuts.
fn look_from_side<W: ActorWorld>(world: &mut W, actor: ActorIndex, camera_position: &Vec3) -> bool {
    let this = world.actors().get(actor);
    let camera_yaw = yaw_towards(this, camera_position);
    let own_yaw = yaw_of_xz_vector(&this.position).unwrap_or(this.rotation.y);
    let camera = &mut terry_mut(world, actor).camera;
    camera.side_yaw = if signed_angle_difference(camera_yaw, own_yaw) > 0.0 {
        -100.0
    } else {
        100.0
    };
    !mem::take(&mut camera.cuts_in)
}

/// Fixes the camera beside Terry's way, on either side of it.
fn fix_camera<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let side = if world.chance(0.5) { -35.0 } else { 35.0 };
    let this = world.actors().get(actor);
    let mut place = Vec3::ZERO;
    set_xz_direction(
        &mut place,
        normalize_degrees(side + this.rotation.y),
        6000.0,
    );
    add_assign(&mut place, &this.position);
    let camera = &mut terry_mut(world, actor).camera;
    camera.unused_168 = 0.0;
    camera.fixed_position = place;
}

/// Starts or ends the cutscene, with its letterbox, that the cameras' view runs as.
fn show_as_cutscene<W: TerryServices>(world: &mut W, actor: ActorIndex, is_scene: bool) {
    let in_cutscene = &mut terry_mut(world, actor).camera.in_cutscene;
    if mem::replace(in_cutscene, is_scene) == is_scene {
        return;
    }
    if is_scene {
        let map = world.current_map();
        world.start_cutscene(map, FIXED_VIEW_CUTSCENE);
        world.start_letterbox_opening(0, 2);
    } else {
        world.end_cutscene();
        world.start_letterbox_closing(0, 2);
    }
}

/// Places the cameras where they are to look at a target from. While they are on the way there,
/// they go around the nest's middle from the pose they had.
#[doc(alias = "func_8080232C_chdinoboss")]
pub fn blend_camera<W: TerryServices>(
    world: &mut W,
    actor: ActorIndex,
    position: &Vec3,
    target: &Vec3,
) {
    let mut place = *position;
    let mut camera = terry(world, actor).camera;
    let mut has_arrived = false;
    if camera.blending {
        has_arrived = world.step_timer(&mut camera.blend_timer);
        terry_mut(world, actor).camera.blend_timer = camera.blend_timer;
        let way = remap_cosine_eased(camera.blend_timer, 0.0, camera.blend_duration, 1.0, 0.0);
        place = point_around_middle(&camera.from_position, position, way);
    }
    let mut rotation = Vec3::ZERO;
    look_rotation(&mut rotation, target, &place);
    set_all_camera_poses(world, &place, &rotation);
    if has_arrived {
        terry_mut(world, actor).camera.blending = false;
    }
}

/// The point at a part of the way between two points, by their directions and distances from the
/// nest's middle.
fn point_around_middle(from: &Vec3, to: &Vec3, way: f32) -> Vec3 {
    let mut from_angles = Vec3::ZERO;
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(from, &mut from_angles);
    pitch_and_yaw_of_vector(to, &mut angles);
    let from_distance = length(from);
    let distance = (length(to) - from_distance) * way + from_distance;
    angles.x = from_angles.x + signed_angle_difference(angles.x, from_angles.x) * way;
    angles.y = from_angles.y + signed_angle_difference(angles.y, from_angles.y) * way;
    let mut point = Vec3::ZERO;
    set_direction_from_angles(&mut point, &angles, distance);
    point
}

/// Starts a shot of the nest's node camera; it takes the place of the one that runs.
#[doc(alias = "func_8080248C_chdinoboss")]
pub fn pod_shot<W: TerryServices>(world: &mut W, actor: ActorIndex, node: i32, flags: PodFlags) {
    let mut flags = flags;
    if terry(world, actor).shot_running {
        world.main_release_pod(false);
        flags.0 |= PodFlags::LETTERBOX_IN_AT_ONCE.0;
    }
    let marker = world.actors().get(actor).marker;
    world.main_enter_pod_with_node_camera(marker, None, node, flags);
    terry_mut(world, actor).shot_running = true;
}

/// Ends the shot of the node camera, if one runs.
#[doc(alias = "func_80802500_chdinoboss")]
pub fn end_pod_shot<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    if mem::take(&mut terry_mut(world, actor).shot_running) {
        world.main_release_pod(false);
    }
}

/// Pushes the main player out of the sitting Terry: out of her body, and away from two of her
/// bones.
#[doc(alias = "func_80802540_chdinoboss")]
pub fn push_player_out<W: TerryServices>(world: &mut W, actor: ActorIndex) {
    let body = position(world, actor);
    let player = world.main_player();
    world.push_out_of_sphere(player, &body, 500.0, 500.0);
    for bone in PUSHING_BONES {
        if let Some(bone) = world.bone_position(actor, bone) {
            let player = world.main_player();
            world.push_out_of_sphere(player, &bone, 0.0, 300.0);
        }
    }
}

#[cfg(test)]
mod tests;
