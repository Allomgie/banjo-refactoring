//! Old King Coal, the boss in Chuffy's boiler (TU `ch/boiler/boss.c`, overlay `chboilerboss`, 49
//! functions; six of them, the pieces he throws, are in [`pieces`]).
//!
//! He drops into the boiler when the player has walked in, talks and fights. He walks along his
//! path, and whenever his attack time has run out he stokes the furnace, whose floor then burns.
//! A countdown runs beside the fight; once it has expired the furnace stays hot. Below three marks
//! of his health he throws a part of himself, first the left arm, then the right one, then the
//! head, and walks faster afterwards. When he is beaten he shakes, explodes and leaves a jiggy.
//! The kind's state is its animation entry ([`states`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chboilerboss_entrypoint_0` | [`old_king_coal_info`] (with the registration [`old_king_coal_kinds`]) |
//! | `chboilerboss_entrypoint_1` to `chboilerboss_entrypoint_3` | [`pieces::left_arm_info`], [`pieces::right_arm_info`], [`pieces::head_info`] |
//! | `func_80800030_chboilerboss` | [`first_update`] |
//! | `func_80800304_chboilerboss` | [`on_remove`] |
//! | `func_80800324_chboilerboss` | [`update`] |
//! | `func_808008B0_chboilerboss` | [`on_message`] |
//! | `func_80800B94_chboilerboss` | [`pre_draw`] |
//! | `func_80800D50_chboilerboss` | [`on_struck`] |
//! | `func_80800E64_chboilerboss` | [`show_health`] |
//! | `func_80800E90_chboilerboss` | [`on_shot`] |
//! | `func_80800F34_chboilerboss` | [`set_state`] |
//! | `func_808010F4_chboilerboss` | [`update_morph`] |
//! | `func_808012C8_chboilerboss` | [`check_health`] |
//! | `func_808013C4_chboilerboss` | [`check_attack_time`] |
//! | `func_80801464_chboilerboss`, `func_808014F4_chboilerboss` | [`left_socket_point`], [`right_socket_point`] |
//! | `func_80801584_chboilerboss` | [`throw_piece`] |
//! | `func_80801628_chboilerboss` | [`socket_smoke`] |
//! | `func_808017F0_chboilerboss` | [`landing_effects`] |
//! | `func_808019C8_chboilerboss` | [`smoke_puff`] |
//! | `func_80801A08_chboilerboss` | [`head_fire`] |
//! | `func_80801A74_chboilerboss` | [`dust_column`] |
//! | `func_80801B00_chboilerboss` | [`dust`] |
//! | `func_80801B44_chboilerboss` | [`stomp_dust`] |
//! | `func_80801B88_chboilerboss` | [`sparks`] |
//! | `func_80801C24_chboilerboss` | [`landing_sounds`] |
//! | `func_80801CE8_chboilerboss` | [`footsteps`] |
//! | `func_80801D80_chboilerboss` | [`on_dialog_ended`] |
//! | `func_80801EB4_chboilerboss` | [`match_walk_speed`] |
//! | `func_80801F10_chboilerboss` | [`pieces::first_update`] |
//! | `func_80801F44_chboilerboss` | [`pieces::update`] |
//! | `func_80802098_chboilerboss` | [`pieces::rattle`] |
//! | `func_80802114_chboilerboss` | [`update_timers`] |
//! | `func_8080221C_chboilerboss` | [`tend_furnace`] |
//! | `func_808022BC_chboilerboss` | [`on_exploded`] |
//! | `func_8080238C_chboilerboss` | [`say`] |
//! | `func_808023C8_chboilerboss` | [`check_start`] |
//! | `func_80802414_chboilerboss` | [`start_fight`] |
//! | `func_808024B8_chboilerboss` | [`start_music`] |
//! | `func_808024DC_chboilerboss` | [`follow_if_wanted`] |
//! | `func_80802538_chboilerboss` | [`start_following`] |
//! | `func_80802594_chboilerboss` | [`stop_following`] |
//! | `func_808025DC_chboilerboss` | [`update_follow_camera`] |
//! | `func_80802690_chboilerboss` | [`frame_dialog_shot`] |
//! | `func_808026F0_chboilerboss` | [`leave_pod`] |
//! | `func_80802730_chboilerboss` | [`show_dialog_shot`] |
//! | `func_808027E4_chboilerboss` | [`shot`] |
//!
//! Slots of the descriptors that are `None` here: the boss's update is the framework's empty hook
//! (`func_80102EC0`; his work is in the alternative update), his draw is the draw by message
//! (`func_801018A4`, `model_draw::draw_with_message_setup`), the pieces' draw is the standard draw
//! (`func_80101870`), and all four have the framework's constructor as their spawn
//! (`func_80107C2C`).
//!
//! # Equivalence decisions
//!
//! - **\[O6\] Results.** [`left_socket_point`] and [`right_socket_point`] return what the original
//!   writes through a pointer. [`stomp_dust`], [`start_following`] and [`pieces::first_update`] are
//!   declared to return an `int` and return nothing, [`check_start`] returns 0; no caller reads any
//!   of the four.
//! - **\[D\] Floats as words.** The rumble of the drop, the length in [`sparks`], the time of the
//!   first footstep, the point and the yaw of the bounced spawn and the heating time are floats that
//!   the original hands over as words. [`on_shot`] calls [`sparks`] without arguments in the
//!   original; the actor and the attacker are still in the argument registers.
//! - **The fourth walking speed.** A throw with no piece left would read the word behind the three
//!   speeds, the speed his walking animation is made for; [`OldKingCoalData::walk_speeds`] has it as
//!   its fourth. The game does not get there: a throw starts only while its piece is on him
//!   ([`check_health`]), and the thrown piece takes itself off when [`pieces::update`] first runs, after
//!   [`throw_piece`] has read the speed. So the throws read the first three.
//! - **\[A\] Guards that are never hit.** A piece that could not be spawned, a point of the arena
//!   without its prop, a hit without an attacker, and a drawing without a model stop the port; the
//!   original reads or writes through whatever pointer it has.

pub mod pieces;

use crate::actor_ids::OLD_KING_COAL;
use crate::interactables::old_king_coal_door::OLD_KING_COAL_DOOR;
use crate::interactables::{door, kind_data};
use crate::kind::{ActorInfo, KindBlock, KindDataRef, KindEntry, KindState};
use crate::kind::{block, block_mut, local, local_mut};
use crate::state::ContentWorld;
use bt_assets::model::Section;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::scalar::max_f32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{
    Vec3, add_assign, add_assign_xz_direction, set_direction_from_angles, short_to_float,
};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::components::BoneMatricesId;
use bt_game_core::actors::framework::deferred::{
    DeferredHook, SpawnAt, float_word, marker_word, word_float, word_marker,
};
use bt_game_core::actors::framework::handlers::set_handlers_enabled;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::nearest_to_point;
use bt_game_core::actors::framework::markers::{
    HandlersRef, MarkerId, prop_position_f32, set_collidable,
};
use bt_game_core::actors::framework::messages::{Message, ReplyRef, send_to_actor_id};
use bt_game_core::actors::framework::metrics::bone_matrices_of;
use bt_game_core::actors::framework::player_sense::forward_player_notice;
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::actors::framework::world::{
    ActorWorld, AssetRef, ModelSectionRef, ParticleScriptRef, SoundScriptRef, VertexBufferRef,
};
use bt_game_core::actors::player::state_machine::WalkPace;
use bt_game_core::actors::player::state_machine::drone::ArrivalHook;
use bt_game_core::actors::player::{ControlLock, PlayerSlot};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::dynamic::DynamicMode;
use bt_game_core::subsystems::camera::pod::{PodCameraKind, PodFlags, PodOwner};
use bt_game_core::subsystems::camera::shakes::ShakeAxis;
use bt_game_core::subsystems::collision::CollisionQuerier;
use bt_game_core::subsystems::dialog::camera::Shot;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::timers::TimerSlot;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_game_core::world::mesh_fx::furnace_fire::FURNACE_FIRE;
use bt_render::particles::manager::EmitterId;
use pieces::{Piece, piece_kinds};

/// The overlay `chboilerboss`' place in the overlay table.
pub const OVERLAY: u16 = 238;
/// Where his descriptor lies: `D_80802C0C_chboilerboss`.
pub const OLD_KING_COAL_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_2C0C);

/// His states: the entries of the kind's animations.
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// He is not there yet.
    pub const IDLE: AnimationIndex = AnimationIndex(1);
    /// He drops into the boiler.
    pub const DROPPING: AnimationIndex = AnimationIndex(2);
    /// He has landed.
    pub const LANDED: AnimationIndex = AnimationIndex(3);
    /// He talks, and later rejoices over the beaten party.
    pub const TALKING: AnimationIndex = AnimationIndex(4);
    /// He walks along his path.
    pub const WALKING: AnimationIndex = AnimationIndex(5);
    /// A hit makes him flinch as he walks.
    pub const FLINCHING: AnimationIndex = AnimationIndex(6);
    /// He throws his left arm.
    pub const THROWING_LEFT_ARM: AnimationIndex = AnimationIndex(7);
    /// He throws his right arm.
    pub const THROWING_RIGHT_ARM: AnimationIndex = AnimationIndex(8);
    /// He throws his head.
    pub const THROWING_HEAD: AnimationIndex = AnimationIndex(9);
    /// He stokes the furnace.
    pub const STOKING: AnimationIndex = AnimationIndex(10);
    /// He is beaten and shakes.
    pub const BEATEN: AnimationIndex = AnimationIndex(11);
    /// He has exploded.
    pub const GONE: AnimationIndex = AnimationIndex(12);
    /// The ending's cutscene: he only stands there.
    pub const CUTSCENE: AnimationIndex = AnimationIndex(17);
}

/// The progress flags of the fight.
pub mod flags {
    use bt_game_core::subsystems::progress::GameFlag;

    /// He is beaten.
    pub const DEFEATED: GameFlag = GameFlag(0x86);
    /// The player has fought him before: the talk is short.
    pub const RETRY: GameFlag = GameFlag(0x179);
    /// The countdown has expired and the furnace stays hot.
    pub const OVERHEATED: GameFlag = GameFlag(0x670);
}

/// What he says.
pub mod texts {
    pub const INTRO: u32 = 0xF97;
    pub const BEATEN: u32 = 0xF98;
    pub const LEFT_ARM: u32 = 0xF99;
    pub const RIGHT_ARM: u32 = 0xF9A;
    pub const HEAD: u32 = 0xF9B;
    pub const FIRST_STOKING: u32 = 0xF9C;
    pub const OVERHEATED: u32 = 0xF9D;
    pub const RETRY: u32 = 0xF9E;
    pub const ARRIVAL: u32 = 0xFA8;
    pub const REPLAY_DIED: u32 = 0xCEB;
}

/// The nodes of his camera shots.
mod shots {
    pub const DROP: i32 = 0;
    pub const LEFT_ARM: i32 = 2;
    pub const RIGHT_ARM: i32 = 4;
    pub const HEAD: i32 = 6;
    pub const EXPLOSION: i32 = 8;
    pub const WALK_IN: i32 = 0x13;
    pub const DOOR: i32 = 0x14;
    pub const BEATEN: i32 = 0x1F;
}

/// A shot whose last view stays.
const HOLD: PodFlags = PodFlags::HOLD_AT_END;
/// The same, in which the player stands still.
const FREEZE_AND_HOLD: PodFlags = PodFlags(PodFlags::FREEZE_PLAYER.0 | PodFlags::HOLD_AT_END.0);
/// The shot of the beaten boss follows him softly.
const BEATEN_SHOT: PodFlags = PodFlags(FREEZE_AND_HOLD.0 | PodFlags::SMOOTH_LOOK_AT.0);

/// Who his pod belongs to.
const POD_OWNER: PodOwner = PodOwner(20);
/// The shot that shows him as he speaks.
const SPEAKER_SHOT: Shot = Shot {
    shot: 2,
    variant: 1,
};

/// Dialog options: those every line of his has, and each line's own.
const EVERY_LINE: u32 = 0x104;
const PLAIN: u32 = 0;
const TALK: u32 = 0x10E;
const RETRY_TALK: u32 = 0x10F;
const BEATEN_TALK: u32 = 2;
const SHORT_LINE: u32 = 0x40;
const REPLAY_TALK: u32 = 0x4A;
/// The speaker's picture, and the model whose face his expression moves.
const SPEAKER: i16 = 0x42;
/// The title shown as he drops in: the string file, the line and the timing.
const NAME_STRINGS: u16 = 0x18B9;
const NAME_LINE: i16 = 0;
const NAME_TIMING: u8 = 1;

/// The phases of the music's theme.
mod themes {
    pub const SILENT: u32 = 0;
    pub const TALK: u32 = 1;
    pub const FIGHT: u32 = 3;
}

/// The replies: handled, and what a shot's end and a dialog's shot tell the camera.
const HANDLED: i32 = 1;
const SHOT_OVER: i32 = 3;
const NEXT_SHOT: i32 = 4;
const DIALOG_SHOT_TAKEN: i32 = 2;

/// His data block that holds the expression.
const EXPRESSION: usize = 1;

/// His health at the start, and the marks below which he throws a piece.
const FULL_HEALTH: u8 = 50;
const LEFT_ARM_HEALTH: i32 = 41;
const RIGHT_ARM_HEALTH: i32 = 31;
const HEAD_HEALTH: i32 = 16;
/// The counter of his health.
const HEALTH_COUNTER: HudItem = HudItem(0xC7);

/// The node props of the arena: where the player comes in and where they stop before him, by their
/// selector.
const ARENA_PROP: i32 = 0x3DA;
const FIRST_ARENA_SELECTOR: u32 = 0x32;
const INSIDE: usize = 0;
const BEFORE_HIM: usize = 1;
/// How fast the player is walked in.
const WALK: WalkPace = WalkPace::Speed(300.0);
/// The way the player is brought into the state of standing.
const STAND: i32 = 1;
/// The mode byte of the player's drone while it walks in.
const PASS_THROUGH: u8 = 1;

/// The collision mode that asks for a hit he shrugs off for a while, that hit's source, and how
/// long he does.
const BLAST_QUERY: i16 = 7;
const BLAST_SOURCE: u32 = 0x40;
const IMMUNE_TIME: f32 = 1.5;

/// The countdown: its timer and how long it runs, in seconds.
const COUNTDOWN: TimerSlot = TimerSlot(0);
const COUNTDOWN_TIME: f32 = 150.0;
const COUNTDOWN_DISPLAY: i16 = 150;
/// How long the furnace burns, in seconds: once he has stoked it, and once the countdown has
/// expired.
const STOKE_TIME: f32 = 5.0;
const STOKE_FOREVER: f32 = 1e10;

/// How far in front of him the effects of his sockets begin: when he throws and when they smoke.
const THROW_REACH: f32 = 40.0;
const SMOKE_REACH: f32 = 75.0;

/// His debris and the prize that bounces out of it, by its row of the bounce's table.
const DEBRIS_MODEL: i32 = 0x795;
const DEBRIS_RADIUS: i32 = 0x4B;
const DEBRIS_OPTIONS: ExploderOptions =
    ExploderOptions(ExploderOptions::RUMBLE.0 | ExploderOptions::SHAKE.0);
const PRIZE: ActorId = ActorId(5);
const PRIZE_HEIGHT: f32 = 200.0;
/// The jiggy he leaves.
const JIGGY: CollectibleRef = CollectibleRef {
    category: CollectibleCategory::JIGGIES,
    index: 0xB,
};
/// The fight's entry in the replay menu.
const REPLAY_ENTRY: i32 = 0x24;

/// The camera that follows him in the fight: its mode, and how far above him it looks.
const FOLLOW_MODE: DynamicMode = DynamicMode::TARGET;
const FOLLOW_HEIGHT: f32 = 400.0;

/// Where the 150 seconds beside the fight stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Countdown(pub u8);

impl Countdown {
    /// It is not shown.
    pub const OFF: Self = Self(0);
    /// It starts in the next frame.
    pub const STARTING: Self = Self(1);
    /// It runs.
    pub const RUNNING: Self = Self(2);
    /// It has expired.
    pub const EXPIRED: Self = Self(3);
}

/// What he uses the camera's pod for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PodMode(pub u8);

impl PodMode {
    /// He does not hold it.
    pub const NONE: Self = Self(0);
    /// For his camera shots.
    pub const SHOTS: Self = Self(1);
    /// For the shots of a dialog.
    pub const DIALOG: Self = Self(2);
}

/// How far the scene has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stage(pub i32);

impl Stage {
    /// The player walks in.
    pub const ARRIVAL: Self = Self(0);
    /// He drops in and talks.
    pub const TALK: Self = Self(1);
    /// They fight.
    pub const FIGHT: Self = Self(2);
}

/// His data block 0 (0x80 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OldKingCoal {
    /// The points of the model drawn last: where the left arm (+0x00), the right arm (+0x0C) and
    /// the head (+0x18) sit, the left (+0x24) and the right foot (+0x30), and the body (+0x3C).
    pub left_socket: Vec3,
    pub right_socket: Vec3,
    pub head_socket: Vec3,
    pub left_foot: Vec3,
    pub right_foot: Vec3,
    pub body: Vec3,
    /// How long until he stokes the furnace again (+0x48).
    pub attack_timer: f32,
    /// How far the two morphs of his model are applied (+0x4C).
    pub morph: [f32; 2],
    /// How often he has said what the stoking is for (+0x54).
    pub taunts: u8,
    /// The countdown (+0x55).
    pub countdown: Countdown,
    /// The theme starts when he is activated (+0x56).
    pub music_pending: bool,
    /// The player's camera follows him (+0x57), or shall as soon as the pod is free (+0x58).
    pub follows: bool,
    pub wants_follow: bool,
    /// What he uses the pod for (+0x59).
    pub pod: PodMode,
    /// How long he still shrugs off blasts (+0x5C).
    pub immune_timer: f32,
    /// How far the scene has come (+0x60).
    pub stage: Stage,
    /// The player has arrived before him (+0x64).
    pub noticed: bool,
    /// The player has fought him before (+0x66); nobody reads it (Q-5b7-12).
    pub retry_mark: bool,
    /// Where the player walks in (+0x68): inside the door and before him.
    pub arena_points: [Vec3; 2],
}

impl KindState for OldKingCoal {}

/// His local words 4 and 5; the first four stay unused.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OldKingCoalLocal {
    /// The yaw he was placed with; nobody reads it.
    pub home_yaw: f32,
    /// His health when it was last looked at.
    pub last_health: i32,
}

impl KindState for OldKingCoalLocal {}

/// The furnace's local words 0 to 2: where the one who tends it stands. Nobody reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FurnaceTender(pub Vec3);

impl KindState for FurnaceTender {}

/// The ROM content of the module (the names are the symbols of `chboilerboss`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OldKingCoalData {
    /// The box the dialog's camera frames him with (`D_80802AA0`).
    pub dialog_box: [f32; 4],
    /// The burst as he throws an arm (`D_80802AB0`) and the head (`D_80802D38`).
    pub arm_burst: ParticleScriptRef,
    pub head_burst: ParticleScriptRef,
    /// The smoke of an empty socket (`D_80802ACC`) and the fire behind the head's
    /// (`D_80802D68`).
    pub smoke: ParticleScriptRef,
    pub fire: ParticleScriptRef,
    /// He strains before a throw (`D_80802B08`), and the piece breaks off (`D_80802B14`).
    pub strain_sound: SoundDesc,
    pub throw_sound: SoundDesc,
    /// His feet (`D_80802B20`).
    pub foot_sound: SoundDesc,
    /// The two cries of a hit (`D_80802B34`, `D_80802B40`).
    pub hit_sounds: [SoundScriptRef; 2],
    /// How fast he walks, by the pieces he has lost, and the word behind the table
    /// (`D_80802B4C`).
    pub walk_speeds: [f32; 4],
    /// The speed his walking animation is made for (`D_80802B58`).
    pub animation_speed: f32,
    /// The bounds of the time between two stokings, by the pieces he has lost (`D_80802B5C`).
    pub attack_times: [[f32; 2]; 4],
    /// He stokes the furnace (`D_80802D2C`).
    pub stoke_sound: SoundDesc,
    /// He shakes when he is beaten (`D_80802D60`).
    pub beaten_sound: SoundDesc,
    /// The column of dust of the drop (`D_80802D88`), narrow under the feet (`D_80802DA4`) or
    /// wide under him (`D_80802DB0`).
    pub column: ParticleScriptRef,
    pub narrow_column: ParticleScriptRef,
    pub wide_column: ParticleScriptRef,
    /// The dust he falls through (`D_80802DBC`) and stomps up (`D_80802E00`).
    pub dust: ParticleScriptRef,
    pub stomp_dust: ParticleScriptRef,
    /// The sparks of a hit (`D_80802E44`) and their smoke (`D_80802E6C`).
    pub sparks: ParticleScriptRef,
    pub spark_smoke: ParticleScriptRef,
    /// His cry as he drops (`D_80802EA4`).
    pub drop_sound: SoundDesc,
    /// The rattle of a flying piece (`D_80802EB0`) and its times: the arms' (`D_80802EC4`) and the
    /// head's (`D_80802ED0`), each ended by -1.
    pub rattle_sound: SoundDesc,
    pub arm_rattles: [f32; 3],
    pub head_rattles: [f32; 5],
    /// The alarm of the expired countdown (`D_80802EE4`).
    pub alarm_sound: SoundScriptRef,
    /// The explosion: its particles (`D_80802EF8`) and its sound (`D_80802F60`).
    pub explosion: ParticleScriptRef,
    pub explosion_sound: SoundDesc,
}

/// What Old King Coal and his pieces need of the world beyond the actor framework: one method per
/// original callee whose port item's bound lies outside `ActorWorld` (rule 19a).
pub trait OldKingCoalServices: ActorWorld + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800D9078`: counts a timer down by the frame's time; whether it ran out
    /// (`FrameTime::step_timer`; bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;
    /// `func_800187B4`: a rumble of a controller's channel that goes from one intensity to another
    /// (`Rumble::request`; bound `EngineWorld`).
    fn request_rumble(&mut self, channel: usize, start: f32, end: f32, duration: f32);
    /// `func_80018820`: a constant rumble (`Rumble::request_constant`; bound `EngineWorld`).
    fn request_constant(&mut self, channel: usize, intensity: f32, duration: f32);

    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs
    /// (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;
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
    /// `func_800D1000`: spawns a collectible once the actors have run
    /// (`registry::spawn_collectible`; bound `CollectibleServices`).
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    );
    /// `func_800CE8D8`: starts a game timer (`timers::start_timer`; bound `TimerState`).
    fn start_timer(&mut self, slot: TimerSlot, time: f32, display: i16);
    /// `func_800CE88C`: counts the enable count of a game timer up, or down
    /// (`timers::enable_timer`; bound `TimerState`).
    fn enable_timer(&mut self, slot: TimerSlot, enable: bool);
    /// `func_800CEAA8`: whether a game timer runs (`timers::timer_running`; bound `TimerState`).
    fn timer_running(&mut self, slot: TimerSlot) -> bool;
    /// `func_800CEAD0`: whether a game timer has run out (`timers::timer_expired`; bound
    /// `TimerState`).
    fn timer_expired(&mut self, slot: TimerSlot) -> bool;
    /// `func_800C0638`: whether a dialog runs (`Dialog::active`; `DialogWorld::dialog_active`).
    fn dialog_active(&mut self) -> bool;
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

    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F608C`: brings a player into a state (`requests::force_state`; bound `SendBounds`).
    fn force_state(&mut self, player: PlayerSlot, way: i32);
    /// `func_800F8294`: places a player (`lifecycle::place`; bound `PlayersState + LifecycleWorld +
    /// CameraWorld`).
    fn place(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F82D4`: locks or frees a player's control (`Player::set_control_lock`; bound
    /// `PlayersState`).
    fn set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock);
    /// `func_800F8300`: locks a player's control, turned to a point (`Player::set_control_lock_at`;
    /// bound `PlayersState`).
    fn set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>);
    /// `func_800F497C`: lets a player's drone walk start again (`Drone::reset_walk`; bound
    /// `PartyWorld`).
    fn reset_drone_walk(&mut self, player: PlayerSlot);
    /// `func_800F49A8`: a player's drone's pass-through byte (`Drone::set_pass_through`;
    /// `PlayerWorld::set_drone_byte_04`).
    fn set_drone_byte_04(&mut self, player: PlayerSlot, value: u8);
    /// `func_800F49D4`: the hook a player's drone calls on arrival, and its argument
    /// (`Drone::set_on_arrival`; `PlayerWorld::set_drone_on_arrival`).
    fn set_drone_on_arrival(
        &mut self,
        player: PlayerSlot,
        hook: Option<ArrivalHook<Self>>,
        argument: i32,
    );
    /// `func_800F4A58`: has a player's drone walk to a target (`drone::walk_to`; bound
    /// `DroneBounds + PlayerPositionWorld`).
    fn walk_to(&mut self, player: PlayerSlot, target: &Vec3, pace: WalkPace);
    /// `func_800F4EC8`: pushes a player out of a cylinder (`push_out_of_cylinder`; bound
    /// `PlayersState + BySlotServices`).
    fn push_out_of_cylinder(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;
    /// `func_800CB854`: who asks the collision now (`collision::querier`; bound
    /// `CollisionState`).
    fn querier(&mut self) -> CollisionQuerier;

    /// `func_800A51C0`: resets the main camera (`facades::reset_main_camera`; bound
    /// `CameraWorld + PlayerWorld + PartyWorld`).
    fn reset_main_camera(&mut self);
    /// `func_800F4AF4`: forces a player's camera into a mode (`player_control::force_camera`; bound
    /// `CameraState + CameraWorld + PlayerWorld`).
    fn force_camera(&mut self, player: PlayerSlot, mode: u8);
    /// `func_800F4B20`: lets a player's forced camera go (`player_control::clear_forced_camera`;
    /// bound `CameraState + CameraWorld + PlayerWorld`).
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `_plcamera_entrypoint_10`: the mode of a player's dynamic camera
    /// (`player_camera::player_dynamic_mode`; bound `PlayerCameraServices`).
    fn player_dynamic_mode(&mut self, player: PlayerSlot) -> DynamicMode;
    /// `_plcamera_entrypoint_9`: aims a player's camera at a point; false once it is there
    /// (`player_camera::set_player_camera_target`; bound `PlayerCameraServices`).
    fn set_player_camera_target(&mut self, player: PlayerSlot, target: &Vec3, blend: f32) -> bool;
    /// `func_800F5EF8`, `func_80110014` and `func_80116088`: the point a player's dynamic camera
    /// sways about (`player_control::player_camera`, `controller::dynamic` and
    /// `components::set_sway_reference`; bound `CameraState + PlayerWorld`).
    fn set_player_sway_reference(&mut self, player: PlayerSlot, point: &Vec3);
    /// `func_800E1610`: a camera shake that starts at a point (`shakes::start_shake_at`; bound
    /// `CameraWorld`). The shake's handle has no reader here.
    fn start_shake_at(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32, position: &Vec3);
    /// `_capod_entrypoint_2`: puts the main camera into a pod (`pod::main_enter_pod`; bound
    /// `PodWorld`).
    fn main_enter_pod(
        &mut self,
        target: Option<MarkerId>,
        owner: PodOwner,
        flags: PodFlags,
    ) -> bool;
    /// `_capod_entrypoint_3`: takes the main camera out of its pod (`pod::main_leave_pod`; bound
    /// `PodWorld`).
    fn main_leave_pod(&mut self, keep_view: bool) -> i32;
    /// `_capod_entrypoint_6`: starts the shot of a node in the pod (`pod::main_start_node_camera`;
    /// bound `PodWorld`).
    fn main_start_node_camera(
        &mut self,
        track: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> i32;
    /// `_capod_entrypoint_7`: a dialog's shot and its variant (`pod::main_set_dialog_shot`; bound
    /// `PodWorld`).
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `_capod_entrypoint_8`: which camera the pod has (`pod::main_set_pod_camera_kind`; bound
    /// `PodWorld`).
    fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `_gcdialogcamera_entrypoint_0`: whether the dialog's camera takes a shot
    /// (`dialog::camera::dialog_camera_takes`; bound `DialogCameraBounds`).
    fn dialog_camera_takes(&mut self, shot: Shot) -> bool;
    /// `_gcdialogcamera_entrypoint_3`: the box the dialog's camera frames the speaker with
    /// (`dialog::camera::set_shot_scaled`; bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
    /// `_gcdialogcamera_entrypoint_4`: where the speaker is (`dialog::camera::set_shot_position`;
    /// bound `DialogCameraBounds`).
    fn set_shot_position(&mut self, position: &Vec3);
    /// `_gcdialogcamera_entrypoint_5`: how the speaker is turned
    /// (`dialog::camera::set_shot_direction`; bound `DialogCameraBounds`).
    fn set_shot_direction(&mut self, direction: &Vec3);
    /// `_gcdialogcamera_entrypoint_8`: the player as the dialog's second participant
    /// (`dialog::camera::place_at_player`; bound `DialogCameraBounds`).
    fn place_at_player(&mut self);

    /// `_gccubesearch_entrypoint_9`: the props with an id, at most `max`
    /// (`prop_search::props_with_id`; bound `SpatialState + ActorWorld`).
    fn props_with_id(&mut self, id: i32, max: i32) -> Vec<NodePropRef>;
    /// `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `_chbaddiesetup_entrypoint_5`: queues a call of a hook with words after the actors have run
    /// (`DeferredCalls::push`; bound `DeferredWorld`).
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32]);
    /// `_chbaddiesetup_entrypoint_10`: spawns something that bounces off at an angle
    /// (`deferred::spawn_bouncing`; bound `PhysicsWorld`).
    fn spawn_bouncing(&mut self, spawn: &SpawnAt, angle: f32);
    /// `_chboilerid_entrypoint_5`: lets the furnace cool down (`furnace_fire::cool_furnace`; bound
    /// `FurnaceEnv`).
    fn cool_furnace(&mut self, furnace: ActorIndex);
    /// `_chboilerid_entrypoint_6`: heats the furnace for a time (`furnace_fire::heat_furnace`;
    /// bound `FurnaceEnv`).
    fn heat_furnace(&mut self, furnace: ActorIndex, duration: f32);
    /// `_chexploder_entrypoint_5`: has a model explode (`exploder::api::explode_model`; bound
    /// `ExploderBounds`).
    fn explode_model(
        &mut self,
        source: Option<ActorIndex>,
        model: i32,
        position: &Vec3,
        yaw: f32,
        scale: f32,
        options: ExploderOptions,
    );
    /// `_chexploder_entrypoint_12`: the radius of the debris' collision
    /// (`exploder::api::set_exploder_radius`; bound `ExploderBounds`).
    fn set_exploder_radius(&mut self, exploder: ActorIndex, radius: i32);

    /// `func_80102424`: plays an entry of the kind's animations, which becomes the actor's state
    /// (`playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101DDC`: whether the actor's animation has ended (`playback::is_stopped`; bound
    /// `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the animation has just passed a time (`playback::has_passed`;
    /// bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101F24`: the animation's time, 0 to 1 (`playback::timer`; bound `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101CDC`: how long the animation takes (`playback::set_duration`; bound
    /// `AnimationWorld`).
    fn set_duration(&mut self, actor: ActorIndex, duration: f32);
    /// `func_8010203C`: how long an entry of the kind's animations takes
    /// (`playback::entry_duration`; bound `AnimationWorld`).
    fn entry_duration(&mut self, actor: ActorIndex, index: AnimationIndex) -> f32;
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_80105A9C`: the speed on the path (`paths::follower::set_path_speed`; bound
    /// `ActorWorld + PathState`).
    fn set_path_speed(&mut self, actor: ActorIndex, speed: f32);
    /// `func_80105AC4`: the same, to read (`paths::follower::path_speed`; bound `ActorWorld +
    /// PathState`).
    fn path_speed(&mut self, actor: ActorIndex) -> f32;
    /// `func_80105BAC`: the path follower keeps the actor on the floor
    /// (`paths::follower::set_snap_to_floor`; bound `ActorWorld + PathState`).
    fn set_snap_to_floor(&mut self, actor: ActorIndex);
    /// `_subaddieDll_entrypoint_7`: shakes the actor (`kit::util::shake`; bound `ActorWorld +
    /// EngineWorld`).
    fn shake(&mut self, actor: ActorIndex, amount: i32);
    /// `_suexpression_entrypoint_7`: gives the actor an expression block for a model
    /// (`Actor::acquire_expression`, which needs the tables of `ExpressionWorld`).
    fn acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16);
    /// `_suexpression_entrypoint_8`: frees the actor's expression block
    /// (`Actor::release_expression`; D-W5-52: the original's block lies in the handle table).
    fn release_expression(&mut self, actor: ActorIndex, slot: usize);
    /// `func_80100094` with `_suexpression_entrypoint_9`: the expression does not follow the dialog
    /// in this frame (`ExpressionBlock::ignore_dialog_once` of `Actor::expression`; D-W5-52).
    fn ignore_dialog_once(&mut self, actor: ActorIndex);
    /// `func_80100094` with `_suexpression_entrypoint_10`: a frame of the expression
    /// (`expression::update_expression`; bound `ActorWorld + ExpressionWorld + ModelWorld +
    /// EngineWorld + DialogWorld + PlayerWorld`).
    fn update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>);

    /// `_subaddieaudioquick_entrypoint_2`: plays a sound once at a point
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);
    /// `_subaddieaudioquick_entrypoint_3`: plays a sound once when the animation passes a time
    /// (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        time: f32,
    ) -> bool;
    /// `_subaddieaudioquick_entrypoint_4`: the same for the first time of a list that ends with -1
    /// (`kit::audio::play_one_shot_at_any`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at_any(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        times: &[f32],
    ) -> bool;
    /// `_subaddieaudioloop_entrypoint_4`: keeps the actor's looping sound going or ends it
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;
    /// `func_800C4AF0`: plays a sound script at a point (`SoundWorld::play_sound_script`).
    fn play_sound_script(&mut self, position: Option<&Vec3>, script: Option<SoundScriptRef>);
    /// `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound
    /// `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);

    /// `func_800B53A4`: a new emitter with room for some particles (`EmitterManager::add`; bound
    /// `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BABB8`: runs a particle script on an emitter, on none to make one
    /// (`ParticleWorld::run_particle_script`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800BBCB8`: some particles of a script on an emitter of their own
    /// (`particles::script::create_from_script`; bound `ParticleWorld`). The emitter has no reader
    /// here.
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
    /// `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);

    /// `_subaddieskeleton_entrypoint_3`: a point of the model drawn last, or the actor's position
    /// and false (`kit::skeleton::drawn_point_or_position`; bound `ActorWorld + EngineWorld`).
    fn drawn_point_or_position(&mut self, marker: MarkerId, point: i32) -> (Vec3, bool);
    /// `func_801039E4`: the model of a marker, made ready to be drawn (`model::model_of`; bound
    /// `ResourceWorld`).
    fn model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;
    /// `func_800B2768`: a section of a model, the morphs here (`ModelWorld::model_section`; bound
    /// `ModelWorld`).
    fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef>;
    /// `func_800B2840`: the vertices of a model (`ModelWorld::model_vertices`; bound `ModelWorld`).
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef;
    /// `func_80103CB8`: the vertices the actor draws a model with, the model loaded
    /// (`vertices::vertices_with`; bound `ActorWorld + ModelWorld + ModelRenderWorld`).
    fn vertices_with(
        &mut self,
        actor: ActorIndex,
        model: Option<AssetRef>,
    ) -> Option<VertexBufferRef>;
    /// `func_80103CDC`: the same without loading it (`vertices::vertices_for`; bound `ActorWorld +
    /// ModelWorld + ModelRenderWorld`).
    fn vertices_for(
        &mut self,
        actor: ActorIndex,
        model: Option<AssetRef>,
    ) -> Option<VertexBufferRef>;
    /// `func_800AE0E8`: how many bone matrices a list has, 1 without one
    /// (`BoneMatrixList::count_or`; bound `ModelRenderWorld`).
    fn bone_matrix_count(&mut self, matrices: Option<BoneMatricesId>) -> i32;
    /// `_dbmorph_entrypoint_3`: applies morphs to an actor's vertices
    /// (`ModelRenderWorld::apply_morph_weights`; bound `ModelRenderWorld`).
    fn apply_morph_weights(
        &mut self,
        morphs: Option<ModelSectionRef>,
        vertices: VertexBufferRef,
        source: VertexBufferRef,
        enabled: u8,
        weights: &[f32],
    );
    /// `func_800AE080` with `_dbmorph_entrypoint_4`: moves the morphed vertices with the bones
    /// (`ModelRenderWorld::transform_morphed_vertices`; bound `ModelRenderWorld`).
    fn transform_morphed_vertices(
        &mut self,
        morphs: Option<ModelSectionRef>,
        vertices: VertexBufferRef,
        source: VertexBufferRef,
        enabled: u8,
        matrices: Option<BoneMatricesId>,
    );
    /// `func_801015D0`: the pre-draw step of the standard draw (`model_draw::standard_pre_draw`;
    /// bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DF5D8`: the environment colour of the next draw and its alpha
    /// (`ModelRenderWorld::set_env_colour`; bound `ModelRenderWorld`).
    fn set_env_colour(&mut self, red: u8, green: u8, blue: u8, alpha: i32);
    /// `func_800DF744`: selects what a part of the drawn model shows
    /// (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
}

/// The kinds of this module, with the actor ids they are registered under.
pub fn old_king_coal_kinds<W: OldKingCoalServices>() -> Vec<(ActorId, KindEntry<W>)> {
    let mut kinds = vec![(
        OLD_KING_COAL,
        KindEntry {
            data: OLD_KING_COAL_DATA,
            info: old_king_coal_info::<W>,
        },
    )];
    kinds.extend(piece_kinds::<W>());
    kinds
}

/// Old King Coal's descriptor.
#[doc(alias = "chboilerboss_entrypoint_0")]
pub fn old_king_coal_info<W: OldKingCoalServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: OLD_KING_COAL,
        alternative_update: Some(update::<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(old_king_coal_block), None],
        ..ActorInfo::default()
    }
}

/// His block 0, made when the actor is.
fn old_king_coal_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(OldKingCoal::default());
    block
}

/// His block, to read.
fn boss_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> &OldKingCoal {
    block(world, actor, 0)
}

/// His block, to change.
fn boss_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut OldKingCoal {
    block_mut(world, actor, 0)
}

/// The module's ROM content.
fn data<W: ContentWorld>(world: &W) -> &OldKingCoalData {
    &world.content().bosses.old_king_coal
}

/// His state.
fn state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

fn position<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

fn yaw<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    world.actors().get(actor).rotation.y
}

fn scale<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    world.actors().get(actor).scale
}

fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    let marker = world.actors().get(actor).marker;
    marker.expect("old king coal has a marker")
}

/// Whether he still has a piece.
fn has<W: ActorWorld>(world: &W, actor: ActorIndex, piece: Piece) -> bool {
    piece.is_on(world.markers().get(marker_of(world, actor)).packed)
}

/// How many pieces he has lost.
fn pieces_lost<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    Piece::ALL
        .into_iter()
        .filter(|&piece| !has(world, actor, piece))
        .count()
}

/// His health: the last of the actor's three counters.
fn health<W: ActorWorld>(world: &W, actor: ActorIndex) -> u8 {
    world.actors().get(actor).health[2]
}

fn set_health<W: ActorWorld>(world: &mut W, actor: ActorIndex, health: u8) {
    world.actors_mut().get_mut(actor).health[2] = health;
}

fn add_height(point: Vec3, height: f32) -> Vec3 {
    Vec3 {
        y: point.y + height,
        ..point
    }
}

/// Old King Coal's first update: whether he is still to be fought, his places, and the scene the
/// map starts with.
#[doc(alias = "func_80800030_chboilerboss")]
pub fn first_update<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    world.clear_progress_flag(flags::OVERHEATED);
    if world.progress_flag(flags::DEFEATED) && !world.ending_cutscene_runs() {
        world.show_map_intro_text(true);
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    set_up(world, actor);

    let player = world.main_player();
    if world.ending_cutscene_runs() {
        world.play_animation(actor, states::CUTSCENE);
    } else if world.progress_flag(flags::RETRY) {
        start_retry(world, actor, player);
    } else {
        start_arrival(world, actor, player);
    }
}

/// His health, his pieces, his path and his expression, and the arena's points.
fn set_up<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    set_health(world, actor, FULL_HEALTH);
    let home_yaw = yaw(world, actor);
    *local_mut(world, actor) = OldKingCoalLocal {
        home_yaw,
        last_health: i32::from(FULL_HEALTH),
    };
    let marker = marker_of(world, actor);
    for piece in Piece::ALL {
        piece.set_on(&mut world.markers_mut().get_mut(marker).packed, true);
    }
    let speed = data(world).walk_speeds[0];
    world.set_path_speed(actor, speed);
    world.set_snap_to_floor(actor);
    set_handlers_enabled(world.framework_mut(), actor, false);
    world.acquire_expression(actor, EXPRESSION, SPEAKER);

    let points = boss_of(world, actor).arena_points.len();
    let props = world.props_with_id(ARENA_PROP, points as i32);
    for (point, selector) in (0..props.len()).zip(FIRST_ARENA_SELECTOR..) {
        let nodes = &world.framework().props;
        let mut found = props.iter().map(|&prop| nodes.node(prop));
        let node = found.find(|node| node.radius() == selector);
        let node = node.expect("old king coal: a point of the arena has its prop");
        short_to_float(
            &mut boss_mut(world, actor).arena_points[point],
            &node.position,
        );
    }
}

/// The player comes back after a defeat: they stand before him at once, and the talk is short.
fn start_retry<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let boss = boss_mut(world, actor);
    boss.stage = Stage::TALK;
    boss.retry_mark = true;
    boss.music_pending = true;
    let place = boss.arena_points[BEFORE_HIM];
    world.force_state(player, STAND);
    world.place(player, &place);
    world.reset_drone_walk(player);
    say(world, actor, texts::RETRY, RETRY_TALK);
    set_state(world, actor, states::TALKING);
    start_music(world);
    show_dialog_shot(world, actor, SPEAKER_SHOT);
}

/// The player walks in; he is told of the arrival ([`Message::PLAYER_NOTICE`]).
fn start_arrival<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let boss = boss_mut(world, actor);
    boss.stage = Stage::ARRIVAL;
    let arena_points = boss.arena_points;
    world.force_state(player, STAND);
    world.place(player, &arena_points[INSIDE]);
    world.reset_drone_walk(player);
    world.set_drone_byte_04(player, PASS_THROUGH);
    let marker = marker_word(marker_of(world, actor)) as i32;
    world.set_drone_on_arrival(player, Some(player_arrived::<W>), marker);
    world.walk_to(player, &arena_points[BEFORE_HIM], WALK);
    world.show_map_intro_text(true);
    say(world, actor, texts::ARRIVAL, SHORT_LINE);
    shot(world, actor, shots::WALK_IN, HOLD, None);
}

/// The hook of the player's walk: the notice goes to the marker the walk was given.
fn player_arrived<W: OldKingCoalServices>(world: &mut W, marker: i32, player: PlayerSlot) {
    let marker = word_marker(marker as u32).expect("the walk was given old king coal's marker");
    forward_player_notice(world, marker, player.0);
}

/// He leaves: his expression goes.
#[doc(alias = "func_80800304_chboilerboss")]
pub fn on_remove<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    world.release_expression(actor, EXPRESSION);
}

/// Old King Coal's update.
#[doc(alias = "func_80800324_chboilerboss")]
pub fn update<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    world.update_expression(actor, None);
    update_points(world, actor);
    check_health(world, actor);
    socket_smoke(world, actor);
    update_timers(world, actor);
    check_start(world, actor);
    match state(world, actor) {
        states::DROPPING => {
            landing_effects(world, actor);
            if world.is_stopped(actor) {
                set_state(world, actor, states::LANDED);
            }
            landing_sounds(world, actor);
        }
        states::LANDED => {
            if world.is_stopped(actor) {
                let player = world.main_player();
                world.set_control_lock(player, ControlLock::NONE);
                say(world, actor, texts::INTRO, TALK);
                set_state(world, actor, states::TALKING);
            }
        }
        states::WALKING => {
            world.follow_path(actor);
            check_attack_time(world, actor);
            footsteps(world, actor);
        }
        states::FLINCHING => flinch(world, actor),
        states::THROWING_LEFT_ARM => {
            throw(world, actor, Piece::LeftArm);
        }
        states::THROWING_RIGHT_ARM => {
            throw(world, actor, Piece::RightArm);
        }
        states::THROWING_HEAD => throw(world, actor, Piece::Head),
        states::STOKING => stoke(world, actor),
        states::BEATEN => {
            let player = world.main_player();
            let centre = position(world, actor);
            world.push_out_of_cylinder(player, &centre, 340.0, 0.0, 300.0);
            world.shake(actor, 8);
            let position = position(world, actor);
            let sound = data(world).beaten_sound;
            world.update_loop_sound(actor, &position, true, sound);
        }
        _ => {}
    }
    update_follow_camera(world, actor);
}

/// Where his sockets, his feet and his body were drawn last.
fn update_points<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    let [
        left_socket,
        right_socket,
        head_socket,
        body,
        right_foot,
        left_foot,
    ] = [4, 5, 6, 7, 8, 9].map(|point| world.drawn_point_or_position(marker, point).0);
    let boss = boss_mut(world, actor);
    boss.left_socket = left_socket;
    boss.right_socket = right_socket;
    boss.head_socket = head_socket;
    boss.body = body;
    boss.right_foot = right_foot;
    boss.left_foot = left_foot;
}

/// He flinches as he walks on, and cries out.
fn flinch<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
    footsteps(world, actor);
    if world.has_passed(actor, 0.2) {
        let cry = pick_cry(world);
        let body = boss_of(world, actor).body;
        world.play_one_shot(actor, Some(&body), cry);
    }
    if world.is_stopped(actor) {
        set_state(world, actor, states::WALKING);
    }
}

/// One of the two cries of a hit.
fn pick_cry<W: OldKingCoalServices>(world: &mut W) -> SoundScriptRef {
    let first = world.chance(0.5);
    let [cry, other] = data(world).hit_sounds;
    if first { cry } else { other }
}

/// He stokes the furnace: for a while, or for good once the countdown has expired.
fn stoke<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if world.is_stopped(actor) {
        set_state(world, actor, states::WALKING);
    }
    if world.has_passed(actor, 0.8) {
        let lost = pieces_lost(world, actor);
        if world.timer_expired(COUNTDOWN) {
            world.set_progress_flag(flags::OVERHEATED);
            tend_furnace(world, actor, Some(STOKE_FOREVER));
        } else {
            tend_furnace(world, actor, Some(STOKE_TIME));
        }
        let [low, high] = data(world).attack_times[lost];
        let time = world.next_float_in(low, high);
        boss_mut(world, actor).attack_timer = time;
    }
    let body = boss_of(world, actor).body;
    let sound = data(world).stoke_sound;
    world.play_one_shot_at(actor, Some(&body), sound, 0.2);
}

/// He strains and throws a piece, which appears once the actors have run
/// ([`Message::AFTER_LOOP`], [`throw_piece`]). An arm's burst goes towards the head, the head's
/// downwards.
fn throw<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, piece: Piece) {
    world.ignore_dialog_once(actor);
    let is_head = piece == Piece::Head;
    if world.has_passed(actor, if is_head { 0.3 } else { 0.5 }) {
        let head = boss_of(world, actor).head_socket;
        let content = data(world);
        let sound = content.throw_sound;
        let (start, end, count, burst) = match piece {
            Piece::LeftArm => {
                let start = left_socket_point(world, actor, THROW_REACH);
                (start, head, 8, content.arm_burst)
            }
            Piece::RightArm => {
                let start = right_socket_point(world, actor, THROW_REACH);
                (start, head, 8, content.arm_burst)
            }
            Piece::Head => (head, add_height(head, -120.0), 0x10, content.head_burst),
        };
        let scale = scale(world, actor);
        world.create_from_script(&start, Some(&end), scale, count, burst);
        world.play_one_shot(actor, Some(&start), sound);
        world.defer_message(actor, u32::from(piece.actor_id().0));
    }
    if world.is_stopped(actor) {
        set_state(world, actor, states::WALKING);
    }
    let body = boss_of(world, actor).body;
    let sound = data(world).strain_sound;
    let time = if is_head { 0.0 } else { 0.2 };
    world.play_one_shot_at(actor, Some(&body), sound, time);
}

/// Old King Coal's messages.
///
/// # Panics
///
/// If a hit has no attacker, or [`Message::AFTER_LOOP`] names no piece's kind.
#[doc(alias = "func_808008B0_chboilerboss")]
pub fn on_message<W: OldKingCoalServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => on_struck(world, actor, attacker(argument)),
        Message::SHOT => on_shot(world, actor, attacker(argument)),
        Message::DIALOG_ENDED => {
            on_dialog_ended(world, actor, argument >> 16, i32::from(argument as i16));
        }
        Message::AFTER_LOOP => throw_piece(world, actor, ActorId(argument as u16)),
        Message::EXPLODED => on_exploded(world, actor),
        Message::PLAYER_NOTICE => {
            boss_mut(world, actor).noticed = true;
            let player = world.main_player();
            let position = position(world, actor);
            world.set_control_lock_at(player, ControlLock::LISTENING, Some(&position));
        }
        Message::PRE_DRAW => pre_draw(world, actor, AssetRef(argument as u32)),
        Message::SHOT_END => return on_shot_end(world, actor, argument),
        Message::DIALOG_AIM_YOURSELF => {
            let framing = data(world).dialog_box;
            let scale = scale(world, actor);
            world.set_shot_scaled(&framing, scale);
        }
        Message::DIALOG_FRAME_SHOT => {
            let shot = Shot {
                shot: argument & 0xFFFF,
                variant: (argument as u32 >> 16) as i32,
            };
            return frame_dialog_shot(world, actor, shot);
        }
        Message::ACTIVATED => {
            if boss_of(world, actor).music_pending {
                world.set_theme_phase(themes::TALK);
                boss_mut(world, actor).music_pending = false;
            }
        }
        Message::PLAYER_DIED => {
            if !world.in_replay_mode() {
                return 0;
            }
            say(world, actor, texts::REPLAY_DIED, REPLAY_TALK);
        }
        Message::PARTY_DEFEATED => {
            world.set_theme_phase(themes::SILENT);
            set_state(world, actor, states::TALKING);
            tend_furnace(world, actor, None);
            boss_mut(world, actor).countdown = Countdown::OFF;
        }
        _ => return 0,
    }
    HANDLED
}

/// Who hit him, from a message's argument.
fn attacker(argument: i32) -> MarkerId {
    word_marker(argument as u32).expect("a hit on old king coal has an attacker")
}

/// A camera shot of his has ended.
fn on_shot_end<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, node: i32) -> i32 {
    match node {
        shots::EXPLOSION => {
            if world.in_replay_mode() {
                leave_pod(world, actor);
                world.leave_replay_entry();
            } else {
                shot(world, actor, shots::DOOR, FREEZE_AND_HOLD, None);
                let door = i32::from(OLD_KING_COAL_DOOR.0);
                send_to_actor_id(world, door, door::messages::OPEN, 0);
            }
        }
        shots::DOOR => {
            leave_pod(world, actor);
            world.framework_mut().mark_for_deletion(actor);
        }
        shots::WALK_IN => {
            leave_pod(world, actor);
            follow_if_wanted(world, actor);
        }
        _ => return SHOT_OVER,
    }
    NEXT_SHOT
}

/// Before his model is drawn: the morphs, the pieces he still has, and his tint while he has his
/// head.
///
/// # Panics
///
/// If his model has no vertices.
#[doc(alias = "func_80800B94_chboilerboss")]
pub fn pre_draw<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, model: AssetRef) {
    let [left, right, head] = Piece::ALL.map(|piece| has(world, actor, piece));
    world.standard_pre_draw(actor);
    update_morph(world, actor);
    for (part, shown) in [
        (3, head && !left),
        (4, left),
        (5, left),
        (6, head && !right),
        (7, right),
        (8, right),
        (9, !head),
        (10, head),
        (11, head),
    ] {
        world.set_part_selector(part, i32::from(shown));
    }
    if has(world, actor, Piece::Head) {
        let morphs = world.model_section(model, Section::AtOffset40);
        let vertices = world.vertices_for(actor, Some(model));
        let source = world.model_vertices(model);
        let matrices = bone_matrices_of(world.framework(), actor);
        if world.bone_matrix_count(matrices) != 0 {
            let vertices = vertices.expect("old king coal's model has vertices");
            world.transform_morphed_vertices(morphs, vertices, source, 1, matrices);
        }
        let tint = world.actors().get(actor).tint;
        world.set_env_colour(tint.r, tint.g, tint.b, 255);
    }
}

/// Something hits him: sparks, and if he walks he flinches, or without his head only cries out. A
/// blast does nothing more to him for a while.
#[doc(alias = "func_80800D50_chboilerboss")]
pub fn on_struck<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, attacker: MarkerId) {
    sparks(world, actor, attacker);
    let now = state(world, actor);
    if now.0 < states::WALKING.0 || now.0 >= states::BEATEN.0 {
        return;
    }
    if world.querier().mode == BLAST_QUERY {
        boss_mut(world, actor).immune_timer = IMMUNE_TIME;
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_ignored_hit_sources(BLAST_SOURCE);
    }
    if now != states::WALKING {
        return;
    }
    if has(world, actor, Piece::Head) {
        set_state(world, actor, states::FLINCHING);
    } else {
        let cry = pick_cry(world);
        let body = boss_of(world, actor).body;
        world.play_sound_script(Some(&body), Some(cry));
    }
}

/// Shows his health.
#[doc(alias = "func_80800E64_chboilerboss")]
pub fn show_health<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let health = u32::from(health(world, actor));
    world.show_counter(HEALTH_COUNTER, health, 0);
}

/// The last hit: he is beaten.
#[doc(alias = "func_80800E90_chboilerboss")]
pub fn on_shot<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, attacker: MarkerId) {
    sparks(world, actor, attacker);
    if world.timer_running(COUNTDOWN) {
        world.enable_timer(COUNTDOWN, false);
    }
    boss_mut(world, actor).countdown = Countdown::OFF;
    say(world, actor, texts::BEATEN, BEATEN_TALK);
    shot(world, actor, shots::BEATEN, BEATEN_SHOT, None);
    set_state(world, actor, states::BEATEN);
    set_collidable(world, actor, false);
    set_health(world, actor, 0);
    show_health(world, actor);
    tend_furnace(world, actor, None);
}

/// Brings him into a state: its animation, what he says and shows as he enters it, and whether the
/// player's camera shall follow him.
#[doc(alias = "func_80800F34_chboilerboss")]
pub fn set_state<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, entry: AnimationIndex) {
    world.play_animation(actor, entry);
    stop_following(world, actor);
    let mut wants_follow = false;
    match entry {
        states::THROWING_LEFT_ARM => {
            announce_throw(world, actor, shots::LEFT_ARM, texts::LEFT_ARM);
        }
        states::THROWING_RIGHT_ARM => {
            announce_throw(world, actor, shots::RIGHT_ARM, texts::RIGHT_ARM);
        }
        states::THROWING_HEAD => announce_throw(world, actor, shots::HEAD, texts::HEAD),
        states::WALKING => {
            match_walk_speed(world, actor);
            wants_follow = true;
        }
        states::STOKING | states::FLINCHING => wants_follow = true,
        states::DROPPING => {
            world.request_rumble(0, 1.6, 0.25, 2.0);
            start_music(world);
            shot(world, actor, shots::DROP, HOLD, None);
            world.show_intro_text(
                NAME_STRINGS,
                NAME_LINE,
                NAME_TIMING,
                IntroPlacement::LowCentre,
            );
            boss_mut(world, actor).stage = Stage::TALK;
        }
        states::GONE => {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_visible(false);
        }
        _ => {}
    }
    boss_mut(world, actor).wants_follow = wants_follow;
    follow_if_wanted(world, actor);
}

/// The shot and the line with which he throws a piece; nothing hits him meanwhile.
fn announce_throw<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, node: i32, text: u32) {
    shot(world, actor, node, FREEZE_AND_HOLD, None);
    say(world, actor, text, SHORT_LINE);
    set_handlers_enabled(world.framework_mut(), actor, false);
}

/// The two morphs of his model while he has his head and is shown: they swell as he drops, flinches
/// or throws, and fade otherwise.
///
/// # Panics
///
/// If his model is not loaded or has no vertices.
#[doc(alias = "func_808010F4_chboilerboss")]
pub fn update_morph<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let visible = world.actors().get(actor).lifecycle.visible();
    if !has(world, actor, Piece::Head) || !visible {
        return;
    }
    let model = world.model_of(marker_of(world, actor));
    let time = world.animation_timer(actor);
    let weight = match state(world, actor) {
        states::DROPPING
        | states::THROWING_LEFT_ARM
        | states::THROWING_RIGHT_ARM
        | states::THROWING_HEAD => {
            if time < 0.15 {
                6.666_666_5 * time
            } else {
                1.0
            }
        }
        states::FLINCHING => {
            if time < 0.5 {
                time + time
            } else {
                (1.0 - time) + (1.0 - time)
            }
        }
        _ => max_f32(boss_of(world, actor).morph[0] - 0.2, 0.0),
    };
    let weights = [weight; 2];
    boss_mut(world, actor).morph = weights;

    let model = model.expect("old king coal is drawn with his model");
    let morphs = world.model_section(model, Section::AtOffset40);
    let vertices = world.vertices_with(actor, Some(model));
    let vertices = vertices.expect("old king coal's model has vertices");
    let source = world.model_vertices(model);
    world.apply_morph_weights(morphs, vertices, source, 1, &weights);
}

/// Shows his health in the fight and has him throw a piece when it has fallen below the piece's
/// mark.
#[doc(alias = "func_808012C8_chboilerboss")]
pub fn check_health<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if state(world, actor).0 >= states::BEATEN.0 {
        return;
    }
    if state(world, actor).0 >= states::WALKING.0 {
        show_health(world, actor);
    }
    if matches!(
        state(world, actor),
        states::THROWING_LEFT_ARM | states::THROWING_RIGHT_ARM | states::THROWING_HEAD
    ) {
        return;
    }
    let now = i32::from(health(world, actor));
    if now >= local::<W, OldKingCoalLocal>(world, actor).last_health {
        return;
    }
    local_mut::<W, OldKingCoalLocal>(world, actor).last_health = now;
    let throw = [
        (Piece::LeftArm, LEFT_ARM_HEALTH, states::THROWING_LEFT_ARM),
        (
            Piece::RightArm,
            RIGHT_ARM_HEALTH,
            states::THROWING_RIGHT_ARM,
        ),
        (Piece::Head, HEAD_HEALTH, states::THROWING_HEAD),
    ]
    .into_iter()
    .find(|&(piece, mark, _)| has(world, actor, piece) && now < mark);
    if let Some((_, _, entry)) = throw {
        set_state(world, actor, entry);
    }
}

/// Has him stoke the furnace when his attack time is over and nobody talks; the first time he says
/// what it is for.
#[doc(alias = "func_808013C4_chboilerboss")]
pub fn check_attack_time<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let boss = boss_of(world, actor);
    if boss.countdown == Countdown::EXPIRED || boss.attack_timer != 0.0 || world.dialog_active() {
        return;
    }
    set_state(world, actor, states::STOKING);
    if boss_of(world, actor).taunts == 0 {
        say(world, actor, texts::FIRST_STOKING, PLAIN);
        boss_mut(world, actor).taunts += 1;
    }
}

/// The point before the socket of his left arm.
#[doc(alias = "func_80801464_chboilerboss")]
pub fn left_socket_point<W: ActorWorld>(world: &W, actor: ActorIndex, reach: f32) -> Vec3 {
    let socket = boss_of(world, actor).left_socket;
    socket_point(socket, yaw(world, actor), 90.0, reach)
}

/// The point before the socket of his right arm.
#[doc(alias = "func_808014F4_chboilerboss")]
pub fn right_socket_point<W: ActorWorld>(world: &W, actor: ActorIndex, reach: f32) -> Vec3 {
    let socket = boss_of(world, actor).right_socket;
    socket_point(socket, yaw(world, actor), -90.0, reach)
}

/// A point a little outwards of a socket, in front of him and lower.
fn socket_point(socket: Vec3, yaw: f32, outwards: f32, reach: f32) -> Vec3 {
    let mut point = socket;
    add_assign_xz_direction(&mut point, normalize_degrees(yaw + outwards), 15.0);
    add_assign_xz_direction(&mut point, yaw, reach);
    add_height(point, -10.0)
}

/// The piece he has thrown appears at him, and he walks faster from now on.
///
/// # Panics
///
/// If the piece cannot be spawned; the original writes through the null pointer (DEVIATIONS §9).
#[doc(alias = "func_80801584_chboilerboss")]
pub fn throw_piece<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, piece: ActorId) {
    let piece = spawn_at_actor(world, piece, actor).expect("old king coal: piece spawn failed");
    let (marker, scale) = (world.actors().get(actor).marker, scale(world, actor));
    world.actors_mut().get_mut(piece).partner = marker;
    let entry = state(world, piece);
    world.play_animation(piece, entry);
    world.actors_mut().get_mut(piece).set_scale(scale);
    let speed = data(world).walk_speeds[pieces_lost(world, actor)];
    world.set_path_speed(actor, speed);
}

/// Smoke from the sockets of the arms he has thrown, denser while he walks; without the head there
/// is fire from its socket instead.
#[doc(alias = "func_80801628_chboilerboss")]
pub fn socket_smoke<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let [left, right, head] = Piece::ALL.map(|piece| has(world, actor, piece));
    let now = state(world, actor);
    if now.0 >= states::BEATEN.0 {
        return;
    }
    let smoke_chance = if now == states::WALKING { 0.5 } else { 0.15 };
    if head && !left && world.chance(smoke_chance) {
        let point = left_socket_point(world, actor, SMOKE_REACH);
        smoke_puff(world, &point);
    }
    if head && !right && world.chance(smoke_chance) {
        let point = right_socket_point(world, actor, SMOKE_REACH);
        smoke_puff(world, &point);
    }
    if !head && now != states::THROWING_HEAD && world.chance(0.4) {
        let mut point = boss_of(world, actor).head_socket;
        add_assign_xz_direction(&mut point, yaw(world, actor), SMOKE_REACH);
        head_fire(world, &point);
    }
}

/// The dust of his drop: around him as he falls, in a column under him, under each foot as it
/// lands, and at the last stomp.
#[doc(alias = "func_808017F0_chboilerboss")]
pub fn landing_effects<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if world.animation_timer(actor) < 0.7 && world.chance(0.4) {
        let point = add_height(position(world, actor), 30.0);
        dust(world, actor, &point);
    }
    if world.has_passed(actor, 0.0) {
        let start = position(world, actor);
        dust_column(world, actor, &start, &add_height(start, -250.0), true);
    }
    if world.has_passed(actor, 0.45) {
        let foot = boss_of(world, actor).left_foot;
        foot_column(world, actor, foot);
    }
    if world.has_passed(actor, 0.65) {
        let foot = boss_of(world, actor).right_foot;
        foot_column(world, actor, foot);
    }
    if world.has_passed(actor, 0.85) {
        let floor = position(world, actor).y;
        let point = Vec3 {
            y: floor + 25.0,
            ..boss_of(world, actor).right_foot
        };
        stomp_dust(world, actor, &point);
    }
}

/// The column of dust under a foot, from the height he stands at.
fn foot_column<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, foot: Vec3) {
    let start = Vec3 {
        y: position(world, actor).y,
        ..foot
    };
    dust_column(world, actor, &start, &add_height(start, -100.0), false);
}

/// A puff of smoke.
#[doc(alias = "func_808019C8_chboilerboss")]
pub fn smoke_puff<W: OldKingCoalServices>(world: &mut W, point: &Vec3) {
    let smoke = data(world).smoke;
    world.create_from_script(point, None, 1.0, 1, smoke);
}

/// The smoke with the settings of the fire: an emitter for one particle that spawns none itself.
#[doc(alias = "func_80801A08_chboilerboss")]
pub fn head_fire<W: OldKingCoalServices>(world: &mut W, point: &Vec3) {
    let emitter = world.add_emitter(1);
    let (smoke, fire) = (data(world).smoke, data(world).fire);
    world.run_particle_script(emitter, Some(point), None, 1.0, smoke);
    world.run_particle_script(emitter, Some(point), None, 1.0, fire);
}

/// A column of dust between two points, wide under him or narrow under a foot.
#[doc(alias = "func_80801A74_chboilerboss")]
pub fn dust_column<W: OldKingCoalServices>(
    world: &mut W,
    actor: ActorIndex,
    start: &Vec3,
    end: &Vec3,
    wide: bool,
) {
    let content = data(world);
    let column = content.column;
    let width = if wide {
        content.wide_column
    } else {
        content.narrow_column
    };
    let scale = scale(world, actor);
    let none = EmitterId::default();
    let emitter = world.run_particle_script(none, Some(start), Some(end), scale, column);
    world.run_particle_script(emitter, Some(start), Some(end), scale, width);
    world.spawn_particles(emitter, 16);
}

/// The dust he falls through.
#[doc(alias = "func_80801B00_chboilerboss")]
pub fn dust<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    let (scale, dust) = (scale(world, actor), data(world).dust);
    world.create_from_script(point, None, scale, 4, dust);
}

/// The dust of his stomp.
#[doc(alias = "func_80801B44_chboilerboss")]
pub fn stomp_dust<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    let (scale, dust) = (scale(world, actor), data(world).stomp_dust);
    world.create_from_script(point, None, scale, 8, dust);
}

/// Sparks where something hits him, away from the attacker.
#[doc(alias = "func_80801B88_chboilerboss")]
pub fn sparks<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, attacker: MarkerId) {
    let start = prop_position_f32(world, attacker);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&start, &position(world, actor), &mut angles);
    let mut end = Vec3::ZERO;
    set_direction_from_angles(&mut end, &angles, 40.0);
    add_assign(&mut end, &start);
    let (sparks, smoke) = (data(world).sparks, data(world).spark_smoke);
    world.create_from_script(&start, Some(&end), 0.7, 6, sparks);
    world.create_from_script(&start, Some(&end), 1.0, 3, smoke);
}

/// The sounds of his drop: his cry, and each foot, which shakes the camera.
#[doc(alias = "func_80801C24_chboilerboss")]
pub fn landing_sounds<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let boss = boss_of(world, actor);
    let (body, left_foot, right_foot) = (boss.body, boss.left_foot, boss.right_foot);
    let (cry, step) = (data(world).drop_sound, data(world).foot_sound);
    if world.play_one_shot_at(actor, Some(&body), cry, 0.1) {
        return;
    }
    if world.play_one_shot_at(actor, Some(&left_foot), step, 0.65)
        || world.play_one_shot_at(actor, Some(&right_foot), step, 0.88)
    {
        shake_ground(world, actor, (10.0, 0.9), (1.0, 0.3));
    }
}

/// The sounds of his steps, each of which shakes the camera.
#[doc(alias = "func_80801CE8_chboilerboss")]
pub fn footsteps<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let boss = boss_of(world, actor);
    let (left_foot, right_foot) = (boss.left_foot, boss.right_foot);
    let step = data(world).foot_sound;
    if world.play_one_shot_at(actor, Some(&left_foot), step, 0.0)
        || world.play_one_shot_at(actor, Some(&right_foot), step, 0.5)
    {
        shake_ground(world, actor, (15.0, 0.6), (0.5, 0.2));
    }
}

/// His weight shakes the camera (amplitude and decay) and the controller (intensity and duration).
fn shake_ground<W: OldKingCoalServices>(
    world: &mut W,
    actor: ActorIndex,
    (amplitude, decay): (f32, f32),
    (intensity, duration): (f32, f32),
) {
    let position = position(world, actor);
    world.start_shake_at(ShakeAxis::UP, amplitude, decay, &position);
    world.request_constant(0, intensity, duration);
}

/// He has finished saying something: the fight starts or goes on, he explodes, or the replay is
/// over.
#[doc(alias = "func_80801D80_chboilerboss")]
pub fn on_dialog_ended<W: OldKingCoalServices>(
    world: &mut W,
    actor: ActorIndex,
    text: i32,
    choice: i32,
) {
    match text as u32 {
        texts::INTRO | texts::RETRY => start_fight(world, actor),
        texts::LEFT_ARM | texts::RIGHT_ARM | texts::HEAD => {
            set_handlers_enabled(world.framework_mut(), actor, true);
            leave_pod(world, actor);
            follow_if_wanted(world, actor);
        }
        texts::BEATEN => explode(world, actor),
        texts::REPLAY_DIED => {
            if choice > 0 {
                world.restart_replay_entry();
            } else {
                world.leave_replay_entry();
            }
        }
        _ => {}
    }
}

/// He explodes; the prize bounces out of his debris.
fn explode<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let (position, yaw, scale) = (
        position(world, actor),
        yaw(world, actor),
        scale(world, actor),
    );
    world.defer_call(
        spawn_bouncing_call::<W>,
        &[
            u32::from(PRIZE.0),
            float_word(position.x),
            float_word(position.y + PRIZE_HEIGHT),
            float_word(position.z),
            float_word(yaw),
        ],
    );
    world.explode_model(
        Some(actor),
        DEBRIS_MODEL,
        &position,
        yaw,
        scale,
        DEBRIS_OPTIONS,
    );
    world.set_theme_phase(themes::SILENT);
    set_state(world, actor, states::GONE);
}

/// The deferred call of the prize's spawn: its five words are the row, the point and the angle.
fn spawn_bouncing_call<W: OldKingCoalServices>(world: &mut W, words: &[u32]) {
    let spawn = SpawnAt {
        actor_id: ActorId(words[0] as u16),
        position: Vec3 {
            x: word_float(words[1]),
            y: word_float(words[2]),
            z: word_float(words[3]),
        },
    };
    world.spawn_bouncing(&spawn, word_float(words[4]));
}

/// Fits the length of his walking animation to the speed on his path.
#[doc(alias = "func_80801EB4_chboilerboss")]
pub fn match_walk_speed<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let entry = state(world, actor);
    let duration = world.entry_duration(actor, entry);
    let ratio = data(world).animation_speed / world.path_speed(actor);
    world.set_duration(actor, duration * ratio);
}

/// His timers: how long he shrugs off a blast, his attack time and the countdown.
#[doc(alias = "func_80802114_chboilerboss")]
pub fn update_timers<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let mut immune_timer = boss_of(world, actor).immune_timer;
    let is_over = world.step_timer(&mut immune_timer);
    boss_mut(world, actor).immune_timer = immune_timer;
    if is_over {
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.heed_hit_sources(BLAST_SOURCE);
    }
    let mut attack_timer = boss_of(world, actor).attack_timer;
    world.step_timer(&mut attack_timer);
    boss_mut(world, actor).attack_timer = attack_timer;

    let countdown = boss_of(world, actor).countdown;
    match countdown {
        Countdown::OFF => {
            if world.timer_running(COUNTDOWN) {
                world.enable_timer(COUNTDOWN, false);
            }
        }
        Countdown::STARTING => {
            world.start_timer(COUNTDOWN, COUNTDOWN_TIME, COUNTDOWN_DISPLAY);
            world.enable_timer(COUNTDOWN, true);
            boss_mut(world, actor).countdown = Countdown::RUNNING;
        }
        Countdown::RUNNING if world.timer_expired(COUNTDOWN) => {
            boss_mut(world, actor).countdown = Countdown::EXPIRED;
            let alarm = data(world).alarm_sound;
            world.play_sound_script(None, Some(alarm));
            set_state(world, actor, states::STOKING);
            say(world, actor, texts::OVERHEATED, PLAIN);
        }
        _ => {}
    }
}

/// Heats the furnace for a time, or lets it cool down (`None`). The furnace becomes his partner the
/// first time; without one nothing happens.
#[doc(alias = "func_8080221C_chboilerboss")]
pub fn tend_furnace<W: OldKingCoalServices>(
    world: &mut W,
    actor: ActorIndex,
    heat_time: Option<f32>,
) {
    let position = position(world, actor);
    if world.actors().get(actor).partner.is_none() {
        let nearest = nearest_to_point(world.framework(), &position, Some(FURNACE_FIRE), None);
        let Some(furnace) = nearest.actor else {
            return;
        };
        let marker = world.actors().get(furnace).marker;
        world.actors_mut().get_mut(actor).partner = marker;
    }
    let partner = world.actors().get(actor).partner;
    let partner = partner.expect("the furnace has a marker");
    let furnace = world.actors().of_marker(world.markers(), partner);
    match heat_time {
        Some(duration) => world.heat_furnace(furnace, duration),
        None => world.cool_furnace(furnace),
    }
    *local_mut(world, furnace) = FurnaceTender(position);
}

/// His debris has burst: he is beaten for good and leaves his jiggy.
///
/// # Panics
///
/// If the debris has not answered with its marker.
#[doc(alias = "func_808022BC_chboilerboss")]
pub fn on_exploded<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let Some(ReplyRef::Marker(debris)) = world.replies().pointer() else {
        panic!("old king coal: the debris has answered with its marker");
    };
    let exploder = world.actors().of_marker(world.markers(), debris);
    world.set_exploder_radius(exploder, DEBRIS_RADIUS);
    let target = world.actors().get(exploder).marker;
    shot(world, actor, shots::EXPLOSION, FREEZE_AND_HOLD, target);
    let (position, scale) = (position(world, actor), scale(world, actor));
    let (sound, explosion) = (data(world).explosion_sound, data(world).explosion);
    world.play_one_shot(actor, Some(&position), sound);
    world.run_particle_script(
        EmitterId::default(),
        Some(&position),
        Some(&position),
        scale,
        explosion,
    );
    if !world.in_replay_mode() {
        world.spawn_collectible(JIGGY, Some(&position), 1, None);
    }
    world.set_progress_flag(flags::DEFEATED);
    world.clear_progress_flag(flags::OVERHEATED);
}

/// He says something.
#[doc(alias = "func_8080238C_chboilerboss")]
pub fn say<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, text: u32, options: u32) {
    let this = world.actors().get(actor);
    let (marker, position) = (this.marker, this.position);
    world.start_dialog(marker, text, options | EVERY_LINE, &position, SPEAKER);
}

/// He drops in as soon as the player has arrived before him.
#[doc(alias = "func_808023C8_chboilerboss")]
pub fn check_start<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let boss = boss_of(world, actor);
    if boss.stage == Stage::ARRIVAL && boss.noticed {
        set_state(world, actor, states::DROPPING);
    }
}

/// The talk is over: they fight.
#[doc(alias = "func_80802414_chboilerboss")]
pub fn start_fight<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    leave_pod(world, actor);
    world.reset_main_camera();
    set_state(world, actor, states::WALKING);
    set_handlers_enabled(world.framework_mut(), actor, true);
    let [shortest, _] = data(world).attack_times[0];
    let boss = boss_mut(world, actor);
    boss.countdown = Countdown::STARTING;
    boss.attack_timer = shortest * 0.5;
    boss.stage = Stage::FIGHT;
    world.set_progress_flag(flags::RETRY);
    world.unlock_frontend_entry(REPLAY_ENTRY);
    set_collidable(world, actor, true);
    world.set_theme_phase(themes::FIGHT);
}

/// His theme starts.
#[doc(alias = "func_808024B8_chboilerboss")]
pub fn start_music<W: OldKingCoalServices>(world: &mut W) {
    world.set_theme_phase(themes::TALK);
}

/// Has the player's camera follow him if it shall and no shot of his is on.
#[doc(alias = "func_808024DC_chboilerboss")]
pub fn follow_if_wanted<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    let boss = boss_of(world, actor);
    if !boss.follows && boss.wants_follow && boss.pod == PodMode::NONE {
        start_following(world, actor);
        boss_mut(world, actor).wants_follow = false;
    }
}

/// The player's camera follows him from now on.
#[doc(alias = "func_80802538_chboilerboss")]
pub fn start_following<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if !boss_of(world, actor).follows {
        let player = world.main_player();
        world.force_camera(player, FOLLOW_MODE.0 as u8);
        boss_mut(world, actor).follows = true;
    }
    update_follow_camera(world, actor);
}

/// The player's camera no longer follows him.
#[doc(alias = "func_80802594_chboilerboss")]
pub fn stop_following<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if boss_of(world, actor).follows {
        let player = world.main_player();
        world.clear_forced_camera(player);
        boss_mut(world, actor).follows = false;
    }
}

/// Aims the camera that follows him at the point above him, unless something else has taken it
/// over.
#[doc(alias = "func_808025DC_chboilerboss")]
pub fn update_follow_camera<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if !boss_of(world, actor).follows {
        return;
    }
    let player = world.main_player();
    if world.player_dynamic_mode(player) != FOLLOW_MODE {
        boss_mut(world, actor).follows = false;
        return;
    }
    let target = add_height(position(world, actor), FOLLOW_HEIGHT);
    let player = world.main_player();
    world.set_player_camera_target(player, &target, 0.0);
    let player = world.main_player();
    world.set_player_sway_reference(player, &target);
}

/// The dialog asks for a shot: he shows himself if its camera takes the shot and he does not yet.
#[doc(alias = "func_80802690_chboilerboss")]
pub fn frame_dialog_shot<W: OldKingCoalServices>(
    world: &mut W,
    actor: ActorIndex,
    shot: Shot,
) -> i32 {
    if !world.dialog_camera_takes(shot) {
        return HANDLED;
    }
    if boss_of(world, actor).pod != PodMode::DIALOG {
        show_dialog_shot(world, actor, SPEAKER_SHOT);
    }
    DIALOG_SHOT_TAKEN
}

/// Gives the camera back if he holds it.
#[doc(alias = "func_808026F0_chboilerboss")]
pub fn leave_pod<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex) {
    if boss_of(world, actor).pod != PodMode::NONE {
        world.main_leave_pod(false);
        boss_mut(world, actor).pod = PodMode::NONE;
    }
}

/// Takes the camera for a dialog, unless he has it for one already, and shows a dialog's shot.
#[doc(alias = "func_80802730_chboilerboss")]
pub fn show_dialog_shot<W: OldKingCoalServices>(world: &mut W, actor: ActorIndex, shot: Shot) {
    let mode = boss_of(world, actor).pod;
    if mode == PodMode::NONE {
        let marker = world.actors().get(actor).marker;
        world.main_enter_pod(marker, POD_OWNER, PodFlags::default());
    }
    if mode == PodMode::NONE || mode == PodMode::SHOTS {
        world.main_set_pod_camera_kind(PodCameraKind::DIALOG);
        boss_mut(world, actor).pod = PodMode::DIALOG;
        let framing = data(world).dialog_box;
        let this = world.actors().get(actor);
        let (position, rotation, scale) = (this.position, this.rotation, this.scale);
        world.set_shot_scaled(&framing, scale);
        world.set_shot_position(&position);
        world.set_shot_direction(&rotation);
        world.place_at_player();
    }
    if mode.0 <= PodMode::DIALOG.0 {
        world.main_set_dialog_shot(shot.shot, shot.variant);
    }
}

/// Takes the camera if he does not have it and starts the shot of a node, at a target or at
/// himself.
#[doc(alias = "func_808027E4_chboilerboss")]
pub fn shot<W: OldKingCoalServices>(
    world: &mut W,
    actor: ActorIndex,
    node: i32,
    flags: PodFlags,
    target: Option<MarkerId>,
) {
    let marker = world.actors().get(actor).marker;
    let mode = boss_of(world, actor).pod;
    if mode == PodMode::NONE {
        world.main_enter_pod(marker, POD_OWNER, flags);
    }
    if mode.0 <= PodMode::DIALOG.0 {
        boss_mut(world, actor).pod = PodMode::SHOTS;
        world.main_start_node_camera(target.or(marker), node, flags);
    }
}

#[cfg(test)]
mod tests;
