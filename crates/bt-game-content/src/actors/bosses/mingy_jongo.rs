//! Mingy Jongo, the Cloud Cuckooland boss disguised as Mumbo (`overlays/ch/evilmumbo.c`, overlay
//! `chevilmumbo`, the boss's 25 functions). The kinds he spawns are the TU's other three: his homing
//! [`spell`], the platform of his arena ([`arena_prop`]) and the [`flash`] at his hand.
//!
//! He waits in Mumbo's skull. A player who can talk to him face to face starts the intro: he
//! greets, his disguise peels off, he unmasks and turns into the robot, and the arena rises. In
//! the fight he turns to the sensed player and casts homing spells, pauses, vanishes and comes
//! back at another spawn point; each shot in a vulnerable state breaks off a part, and with fewer
//! than five parts he casts faster. With no part left he is beaten: he drops the jiggy (not in a
//! replay), explodes and leaves. A retry starts at the arena with a line.
//!
//! Two state machines call each other: the **state** (the territory word's kind state, 21
//! values: [`state`]) and the **scene step** ([`Scene`], the camera and dialog side, stored in
//! the data block). The camera helpers fall through their cases in the original; the port
//! writes each chain as explicit calls in the original's order.
//!
//! | Original | Rust |
//! |---|---|
//! | `chevilmumbo_entrypoint_0` | [`entry`] |
//! | `func_80800000_chevilmumbo` | [`track_forced_camera`] |
//! | `func_80800098_chevilmumbo` | [`leave_pod`] |
//! | `func_808000BC_chevilmumbo` | [`force_player_camera`] |
//! | `func_80800144_chevilmumbo` | [`frame_for_dialog`] |
//! | `func_808001F4_chevilmumbo` | [`start_node_shot`] |
//! | `func_80800290_chevilmumbo` | [`end_camera`] |
//! | `func_80800300_chevilmumbo` | [`walk_player_in`] |
//! | `func_80800354_chevilmumbo` | [`say`] |
//! | `func_808003DC_chevilmumbo` | [`set_scene`] |
//! | `func_80800670_chevilmumbo` | [`move_to_spawn_point`] |
//! | `func_80800774_chevilmumbo` | [`reveal`] |
//! | `func_808007C4_chevilmumbo` | [`enter_state`] |
//! | `func_80800C50_chevilmumbo` | [`lose_part`] |
//! | `func_80800E50_chevilmumbo` | [`turn_to_target`] |
//! | `func_80800ECC_chevilmumbo` | [`start_casting`] |
//! | `func_80800F60_chevilmumbo` | [`settle_on_floor`] |
//! | `func_80800FF8_chevilmumbo` | [`sparks`] |
//! | `func_808010C4_chevilmumbo` | [`scorch`] |
//! | `func_808011B8_chevilmumbo` | [`puff`] |
//! | `func_808011F4_chevilmumbo` | [`swirl`] |
//! | `func_8080129C_chevilmumbo` | [`update`] |
//! | `func_808023E8_chevilmumbo` | [`on_remove`] |
//! | `func_8080241C_chevilmumbo` | [`first_update`] |
//! | `func_80802618_chevilmumbo` | [`on_message`] |
//!
//! - **\[D\] The services are one narrow trait.** [`MingyServices`] holds every callee whose port
//!   item is bound by more than the framework (rule 19a), and the fetches of the data blocks the
//!   original makes where it uses them.
//! - **\[D\] The actor's bits keep their storage names on the flag words**; the module's private
//!   views give them their meaning here: `revealed` (lifecycle bit 20), `retry_flag` (19),
//!   `talking` (behaviour bit 30), `steps_sound` (29), `parts_lost` (presentation 23 to 20), the
//!   peel's direction and frame (13 to 12, 11 to 9), the spells left or the peel's frame count
//!   (the ids' nine-bit kind value, which wraps).
//! - **\[D\] Endless loop (O9):** with no spawn point that qualifies, the original's spawn-point
//!   draw never ends; the port panics with "mingy jongo: no spawn point qualifies" (a glitch
//!   candidate, DEVIATIONS).
//! - **\[D\] Spawns through NULL (P1-11):** the original writes through the result of the three
//!   spawns of [`Message::AFTER_LOOP`] unchecked; the port panics on `None` (a guard never hit).

use crate::actor_ids::{MINGY_JONGO, MINGY_JONGO_ARENA_PROP, MINGY_JONGO_FLASH, MINGY_JONGO_SPELL};
use crate::interactables::kind_data;
use crate::kind::{
    ActorInfo, KindBlock, KindDataRef, KindEntry, KindState, block, block_mut, local, local_mut,
};
use crate::state::ContentWorld;
use bt_core::math::angle::{signed_angle_difference, slope_pitch_and_roll, yaw_between_points};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{
    Vec3, add_assign, distance_squared, equal, set_xz_direction, short_to_float,
};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::{marker_word, word_marker};
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::talk::TalkClasses;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable, set_draw_layer};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::forward_player_notice;
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::actors::player::state_machine::WalkPace;
use bt_game_core::actors::player::state_machine::drone::ArrivalHook;
use bt_game_core::actors::player::{ControlLock, ControlMask, PlayerSlot, TransformationMask};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::pod::{PodCameraKind, PodFlags, PodOwner};
use bt_game_core::subsystems::cutscene::DelayedSound;
use bt_game_core::subsystems::dialog::DialogHook;
use bt_game_core::subsystems::dialog::camera::Shot;
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_game_core::world::scene::DrawLayer;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::emitter::VelocityCone;
use bt_render::particles::manager::EmitterId;

pub mod arena_prop;
pub mod flash;
pub mod shared;
pub mod spell;

#[cfg(test)]
mod tests;

/// The overlay `chevilmumbo`'s place in the overlay table.
pub const OVERLAY: u16 = 426;
/// Mingy Jongo's descriptor (`D_80804460_chevilmumbo`).
pub const DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_4460);

/// The states of the fight: the territory word's kind state, the animation the state plays.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// In Mumbo's skull, disguised, waiting for a player who can talk.
    pub const IDLE: AnimationIndex = AnimationIndex(1);
    /// The greeting: the drone walks the player in.
    pub const GREETING: AnimationIndex = AnimationIndex(2);
    /// The disguise peels off.
    pub const PEELING: AnimationIndex = AnimationIndex(3);
    /// Unmasked, with the reveal's line.
    pub const UNMASKED: AnimationIndex = AnimationIndex(4);
    /// He turns into the robot.
    pub const TRANSFORMING: AnimationIndex = AnimationIndex(5);
    /// The robot's intro at the arena.
    pub const ROBOT_INTRO: AnimationIndex = AnimationIndex(6);
    /// He turns to the player before a cast.
    pub const TURNING: AnimationIndex = AnimationIndex(7);
    /// He casts a spell.
    pub const CASTING: AnimationIndex = AnimationIndex(8);
    /// A pause between casts.
    pub const PAUSING: AnimationIndex = AnimationIndex(9);
    /// He fades out.
    pub const VANISHING: AnimationIndex = AnimationIndex(10);
    /// Gone for a second.
    pub const HIDDEN: AnimationIndex = AnimationIndex(11);
    /// He fades in at another spawn point.
    pub const APPEARING: AnimationIndex = AnimationIndex(12);
    /// A line of the fight is running.
    pub const IN_SCENE: AnimationIndex = AnimationIndex(13);
    /// A part broke off: he jumps and lands.
    pub const PART_LOST: AnimationIndex = AnimationIndex(14);
    /// The last part is gone.
    pub const BEATEN: AnimationIndex = AnimationIndex(15);
    /// He explodes.
    pub const EXPLODING: AnimationIndex = AnimationIndex(16);
    /// A retry: he waits at the arena for the player.
    pub const RETRY_WAIT: AnimationIndex = AnimationIndex(17);
    /// The arena's scene after the first lost part.
    pub const ARENA_SCENE: AnimationIndex = AnimationIndex(18);
    /// A longer pause when no spell is left.
    pub const RESTING: AnimationIndex = AnimationIndex(19);
    /// The party is beaten: he stops.
    pub const STOPPED: AnimationIndex = AnimationIndex(20);
    /// Placed for a cutscene, already revealed.
    pub const IN_CUTSCENE: AnimationIndex = AnimationIndex(21);
}

/// The scene step: what the camera and the dialog do (O2, the byte at +0x90).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scene(pub u8);

impl Scene {
    pub const NONE: Self = Self(0);
    pub const INTRO: Self = Self(1);
    pub const BATTLE_LINE: Self = Self(2);
    pub const CASTING_SHOT: Self = Self(3);
    pub const DEFEATED: Self = Self(4);
    pub const LEAVE: Self = Self(5);
    pub const ARENA_RAISED: Self = Self(6);
    pub const ARENA_LOWERED: Self = Self(7);
    pub const RETRY_LINE: Self = Self(8);
    pub const EXPLOSION: Self = Self(9);
    pub const REVEAL_LINE: Self = Self(10);
}

/// Who drives the camera (O2, the byte at +0x95).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CameraMode(pub u8);

impl CameraMode {
    /// The player's own camera.
    pub const PLAYER: Self = Self(0);
    /// A node camera of the pod.
    pub const NODE: Self = Self(1);
    /// The pod's dialog camera.
    pub const DIALOG: Self = Self(2);
    /// The player's camera, forced to follow him.
    pub const FORCED: Self = Self(3);
}

/// How a part of the robot is drawn: the value its part selector gets (O2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PartShown(pub u8);

impl PartShown {
    pub const HIDDEN: Self = Self(0);
    pub const SHOWN: Self = Self(1);
    pub const BROKEN: Self = Self(2);
    pub const STUMP: Self = Self(3);
}

/// The part lost last: which exploder set-up the break uses (O2: 0 to 8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LostPart(pub u8);

/// Data block 0 (0x97 bytes; R-block).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MingyJongo {
    /// +0x00: the points he comes back at (the props 0x226, at most ten).
    pub spawn_points: [Vec3; 10],
    /// +0x78: the hand's drawn point (where the spell starts).
    pub hand: Vec3,
    /// +0x84 to +0x8D: the robot's ten parts, passed on as part selectors.
    pub parts: [PartShown; 10],
    /// +0x8E: the disguise's staff glows (O1).
    pub staff_glow: bool,
    /// +0x8F: the disguise is drawn (O1).
    pub disguise_shown: bool,
    /// +0x90: the scene step.
    pub scene: Scene,
    /// +0x91: how many spawn points were found.
    pub spawn_count: u8,
    /// +0x92: the health counter is shown (O1).
    pub health_shown: bool,
    /// +0x93: the parts left (8 at the start).
    pub health: u8,
    /// +0x94: the part lost last.
    pub last_part: LostPart,
    /// +0x95: who drives the camera.
    pub camera: CameraMode,
    /// +0x96: the fight is a retry (O1).
    pub retry: bool,
}

impl KindState for MingyJongo {}

/// Block 0, made with the actor.
fn mingy_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(MingyJongo::default());
    block
}

/// The local block (R-local: he moves himself).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MingyLocal {
    /// +0x18: the point he turns and casts at (the sensed player).
    pub target: Vec3,
    /// +0x24: the drop's vertical speed; in the explosion the sparks' swing step.
    pub vertical_speed: f32,
    /// +0x28: where the drop lands (only its height is read).
    pub drop_to: Vec3,
}

impl KindState for MingyLocal {}

/// The ROM content of the boss.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MingyData {
    /// `D_8080427C_chevilmumbo`: the arena's centre.
    pub arena_centre: Vec3,
    /// `D_80804288_chevilmumbo`: his place in Mumbo's skull.
    pub home: Vec3,
    /// `D_80804294_chevilmumbo`: where the drone walks the player to.
    pub walk_target: Vec3,
    /// `D_808043E4_chevilmumbo`: the dialog camera's framing.
    pub dialog_framing: [f32; 4],
    /// `D_808043F4_chevilmumbo`: the dialog camera's position before the robot.
    pub dialog_position: Vec3,
    /// `D_80804400_chevilmumbo`: where the arena prop is spawned.
    pub arena_prop_point: Vec3,
    /// The one-shot sounds.
    pub sounds: MingySounds,
    /// The particle scripts.
    pub particles: MingyParticles,
    /// The animation times of the cues that come several times (the lists without their
    /// terminator -1.0).
    pub times: MingyTimes,
    /// `D_8080440C_chevilmumbo` to `D_80804440_chevilmumbo`: the bones whose pieces fly off
    /// for each lost part (the lists without their terminator -1).
    pub exploder_bones: [Vec<i16>; 9],
    /// The ROM content of his spell.
    pub spell: spell::SpellData,
    /// The ROM content of his arena's platform.
    pub arena_prop: arena_prop::ArenaPropData,
}

/// The sound scripts of the boss.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MingySounds {
    /// `D_80804140_chevilmumbo`: he vanishes or appears.
    pub vanish: SoundDesc,
    /// `D_8080414C_chevilmumbo`: a cast starts.
    pub cast: SoundDesc,
    /// `D_8080415C_chevilmumbo`: the robot's step while he turns.
    pub turn_step: SoundDesc,
    /// `D_8080416C_chevilmumbo`, `D_80804178_chevilmumbo`: the disguise's two cues.
    pub disguise: [SoundDesc; 2],
    /// `D_80804184_chevilmumbo`: the peel.
    pub peel: SoundDesc,
    /// `D_80804190_chevilmumbo`, `D_80804198_chevilmumbo`: the two jumps of a lost part.
    pub jump: [SoundDesc; 2],
    /// `D_808041A4_chevilmumbo`: the explosion's loop.
    pub explosion_loop: SoundDesc,
    /// `D_808041C0_chevilmumbo`: beaten.
    pub beaten: SoundDesc,
    /// `D_808041D0_chevilmumbo`, `D_808041DC_chevilmumbo`, `D_808041E8_chevilmumbo`: the
    /// transformation's cues.
    pub transform: [SoundDesc; 3],
    /// `D_808041F8_chevilmumbo`: the robot intro's step.
    pub intro_step: SoundDesc,
    /// `D_80804244_chevilmumbo`: the fade.
    pub fade: SoundDesc,
    /// `D_80804254_chevilmumbo`: a walk's step.
    pub walk_step: SoundDesc,
    /// `D_8080426C_chevilmumbo`: the turn's whirr.
    pub whirr: SoundDesc,
    /// `D_808042F4_chevilmumbo`: a scorch mark.
    pub scorch: SoundDesc,
}

/// The particle scripts of the boss.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MingyParticles {
    /// `D_808042A0_chevilmumbo`: the explosion's sparks.
    pub sparks: ParticleScriptRef,
    /// `D_808042D0_chevilmumbo`: a scorch mark.
    pub scorch: ParticleScriptRef,
    /// `D_80804304_chevilmumbo`: a puff.
    pub puff: ParticleScriptRef,
    /// `D_8080434C_chevilmumbo`: the swirl of a fade.
    pub swirl: ParticleScriptRef,
}

/// The animation times of the cues.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MingyTimes {
    /// `D_80804388_chevilmumbo`: the transformation's steps.
    pub transform_steps: Vec<f32>,
    /// `D_80804398_chevilmumbo`: the robot intro's steps.
    pub intro_steps: Vec<f32>,
    /// `D_808043A4_chevilmumbo`: the fade while beaten.
    pub beaten_fades: Vec<f32>,
    /// `D_808043B4_chevilmumbo`: the turn's steps.
    pub turn_steps: Vec<f32>,
    /// `D_808043C4_chevilmumbo`: the walk 0x480's steps.
    pub walk_steps: Vec<f32>,
    /// `D_808043D4_chevilmumbo`: the walk 0x36C's steps.
    pub stomp_steps: Vec<f32>,
}

/// The data block of the boss's state, and the slot of the expression's block.
const STATE_BLOCK: usize = 0;
const EXPRESSION_SLOT: usize = 1;
/// The expression's model.
const EXPRESSION_MODEL: i16 = 16;
/// The expression's presets once revealed.
const REVEALED_PRESETS: i16 = 0x77;
/// The robot's model (kept with the marker's animation).
const ROBOT_MODEL: u16 = 0x816;
/// His scale.
const SCALE: f32 = 0.5;
/// The parts left at the start, and below which he casts faster.
const FULL_HEALTH: u8 = 8;
const FAST_BELOW: u8 = 5;
/// The spells of a casting round.
const SPELLS: u32 = 4;
/// The props he comes back at, and how many he takes.
const SPAWN_PROP: i32 = 0x226;
const SPAWN_POINTS: usize = 10;
/// The least distance of a spawn point from the target (squared: 250).
const SPAWN_DISTANCE_SQUARED: f32 = 62500.0;
/// The jiggy he drops.
const JIGGY: CollectibleRef = CollectibleRef::new(0x47, CollectibleCategory::JIGGIES);
/// The flag of a fight after his intro (a retry), and the flags the scenes wait for.
const FOUGHT_ONCE: GameFlag = GameFlag(0x408);
const LINE_ENDED: GameFlag = GameFlag(0xA33);
const ARENA_DOWN: GameFlag = GameFlag(0xA32);
const BATTLE_LINE_HEARD: GameFlag = GameFlag(0x6AD);
const FIRST_PART_LOST: GameFlag = GameFlag(0x423);
/// The frontend's replay entry his fight unlocks.
const REPLAY_ENTRY: i32 = 0x2B;
/// The dialogs.
const DIALOG_REPLAY: i16 = 0xCEB;
const DIALOG_UNMASKED: i16 = 0x11DF;
const DIALOG_ARENA: i16 = 0x11E0;
const DIALOG_BEATEN: i16 = 0x11E1;
const DIALOG_RETRY: i16 = 0x11E2;
const DIALOG_RETRY_LINE: i16 = 0x11E3;
const DIALOG_ARENA_SCENE: i16 = 0x11E5;
/// The intro text of the robot (strings, index, timing).
const ROBOT_INTRO_TEXT: (u16, i16, u8) = (0x18B9, 8, 1);
/// The dialog options: the replay's and the others', and the portraits before and after the reveal.
const REPLAY_OPTIONS: u32 = 0x46;
const LINE_OPTIONS: u32 = 7;
const DISGUISED_PORTRAIT: u32 = 0x10;
const REVEALED_PORTRAIT: u32 = 0x77;
/// The pod's owner for his dialog camera.
const POD_OWNER: PodOwner = PodOwner(3);
/// The pod flags of his node shots.
const NODE_SHOT: PodFlags = PodFlags(0x20);
const ARENA_SHOT: PodFlags = PodFlags(0x30);
/// The forced camera's mode, and how far above him the forced camera looks.
const FORCED_CAMERA: u8 = 20;
const LOOK_RISE: f32 = 100.0;
const LOOK_BLEND: f32 = 0.25;
/// The music's theme phases.
const THEME_CALM: u32 = 0;
const THEME_BATTLE: u32 = 1;
const THEME_FIGHT: u32 = 10;
/// The health counter.
const HEALTH_COUNTER: HudItem = HudItem(0xFB);
/// The drone walk's pace and options.
const WALK_SPEED: f32 = 200.0;
const DRONE_OPTION: u8 = 1;
/// The control mask the intro holds the player with.
const INTRO_MASK: ControlMask = ControlMask(0x3F);
/// The talk test of the intro: the forms, the range, the angle, the classes.
const INTRO_FORMS: TransformationMask = TransformationMask(1);
const INTRO_RANGE: i32 = 500;
const INTRO_ANGLE: i32 = 90;
const INTRO_CLASSES: TalkClasses = TalkClasses(6);
/// The retry's talk test.
const RETRY_FORMS: TransformationMask = TransformationMask(1);
const RETRY_LOWEST: f32 = -70.0;
/// The draw modes of the disguise.
const DISGUISE_DRAW_MODE: i32 = 2;
const PEELED_DRAW_MODE: i32 = 1;
/// The transformation of the sensed player that he does not follow.
const IGNORED_FORM: i32 = 0x11;
/// The push-out cylinder (times the scale): top, bottom, radius.
const PUSH_OUT: (f32, f32, f32) = (300.0, -25.0, 150.0);
/// The drawn points of the hand (part 1 shown or not), and of the scorch and sparks.
const HAND_POINT: i32 = 11;
const HAND_POINT_BROKEN: i32 = 10;
const BODY_POINT: i32 = 12;
/// The drop of a lost part: the upward speed, the gravity.
const JUMP_SPEED: f32 = 500.0;
const GRAVITY: f32 = 2500.0;
/// The animations whose steps make sounds.
const TURN_ANIMATION: i32 = 0x36E;
const WALK_ANIMATION: i32 = 0x480;
const STOMP_ANIMATION: i32 = 0x36C;
/// The cast cue's packed sound words, and the far and near distances of its packed word.
const CAST_SOUND: i32 = 0x48F;
const CHARGE_SOUND: i32 = 0x5F9;
const CAST_DISTANCES: i32 = 0x1388_09C4;
/// The explosion's packed sounds and the delayed one.
const PART_SOUND: i32 = 0x7FF1_9413;
const BLAST_SOUND: i32 = 0x7FFF_4413;
const BLAST_DISTANCES: i32 = 0x1388_01F4;
const DELAYED_BLAST: (f32, u32, f32, u32, f32, f32) = (0.4, 0x5F3, 1.0, 0x7FFF, 250.0, 5400.0);
/// The replies of the shot-end message.
const SHOT_HANDLED: i32 = 4;
const SHOT_NOT_MINE: i32 = 3;

/// What Mingy Jongo reaches of the rest of the game: one method per original callee whose port
/// item is bound by more than the framework (rule 19a), named as the port item; each names the
/// original, the port item and its bound.
pub trait MingyServices: ActorWorld + ContentWorld {
    /// `func_80100094`: fetches the actor's data block `slot`; the typed block is then read from
    /// the actor (the original asks for it where it uses it).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);
    /// `func_80100094`: whether the actor has a block in the expression's slot.
    fn has_expression_block(&mut self, actor: ActorIndex) -> bool;
    /// `func_800D8FF8`: the time of the last frame (`FrameTime::delta`; bound `EngineWorld`).
    fn frame_delta(&mut self) -> f32;
    /// `func_8001210C`: the frame counter masked (`FrameCounter::masked`; bound `EngineWorld`).
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_800DC0C0`: a float in 0 to 1 (`Rng::next_unit`; bound `EngineWorld`).
    fn next_unit(&mut self) -> f32;
    /// `func_800DC128`: an integer from `low` up to `high` (`Rng::next_int_in`; bound
    /// `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA9E4`: sets or clears a progress flag and returns what it was
    /// (`Progress::replace`; bound `ProgressWorld`).
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
    /// `func_800D0A9C`: whether a collectible has spawned (`registry::is_spawned`; bound
    /// `CollectibleServices`).
    fn is_spawned(&mut self, item: CollectibleRef) -> bool;
    /// `func_800D1000`: spawns a collectible (`registry::spawn_collectible`; bound
    /// `CollectibleServices`).
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    );
    /// `func_800D395C`: whether the game replays a finished fight (`SessionWorld::in_replay_mode`;
    /// bound `SessionWorld`).
    fn in_replay_mode(&mut self) -> bool;
    /// `_gcfrontend_entrypoint_9`: unlocks an entry of the frontend's replays
    /// (`SessionWorld::unlock_frontend_entry`; bound `SessionWorld`).
    fn unlock_frontend_entry(&mut self, entry: i32);
    /// `_gcfrontend_entrypoint_10`: leaves the replay entry (`SessionWorld::leave_replay_entry`;
    /// bound `SessionWorld`).
    fn leave_replay_entry(&mut self);
    /// `_gcfrontend_entrypoint_11`: restarts the replay entry
    /// (`SessionWorld::restart_replay_entry`; bound `SessionWorld`).
    fn restart_replay_entry(&mut self);
    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs
    /// (`director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `_chintrotext_entrypoint_1`: shows an intro text (`intro_text::show_intro_text`; bound
    /// `IntroTextBounds`).
    fn show_intro_text(&mut self, strings: u16, index: i16, timing: u8, placement: IntroPlacement);
    /// `_chintrotext_entrypoint_2`: shows the map's intro text; whether it did
    /// (`intro_text::show_map_intro_text`; bound `IntroTextBounds`).
    fn show_map_intro_text(&mut self, even_excluded: bool) -> bool;
    /// `func_800D2498`: shows a HUD counter (`ui::show_counter`; bound `UiState + UiWorld`).
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
    /// `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound
    /// `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);
    /// `func_800C05B8`: starts a dialog without a choice hook; the dialog's number
    /// (`dialog::start_dialog_without_choice`; bound `DialogState + DialogWorld`).
    #[allow(clippy::too_many_arguments)]
    fn start_dialog_without_choice(
        &mut self,
        dialog: i32,
        options: u32,
        camera_target: Option<&Vec3>,
        owner: Option<MarkerId>,
        on_close: Option<DialogHook<Self>>,
        on_page: Option<DialogHook<Self>>,
        argument: i16,
    ) -> i32;
    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F6C88`: whether a player's state is of class 2 (`api::state::in_class_2`; bound
    /// `PlayersState`).
    fn in_class_2(&mut self, player: PlayerSlot) -> bool;
    /// `_plcamera_entrypoint_9`: aims a player's camera at a point; false once it is there
    /// (`player_camera::set_player_camera_target`; bound `PlayerCameraServices`).
    fn set_player_camera_target(&mut self, player: PlayerSlot, target: &Vec3, blend: f32) -> bool;
    /// `func_800F4AF4`: forces a player's camera into a mode (`player_control::force_camera`;
    /// bound `CameraState + CameraWorld + PlayerWorld`).
    fn force_camera(&mut self, player: PlayerSlot, mode: u8);
    /// `func_800F4B20`: lets a player's forced camera go (`player_control::clear_forced_camera`;
    /// bound `CameraState + CameraWorld + PlayerWorld`).
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_800A51C0`: resets the main camera (`facades::reset_main_camera`; bound
    /// `CameraWorld + PlayerWorld + PartyWorld`).
    fn reset_main_camera(&mut self);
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
    /// `_capod_entrypoint_6`: starts a node camera on the main camera's pod
    /// (`pod::main_start_node_camera`; bound `PodWorld`).
    fn main_start_node_camera(
        &mut self,
        track: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> i32;
    /// `_capod_entrypoint_7`: the pod's dialog shot (`pod::main_set_dialog_shot`; bound
    /// `PodWorld`).
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `_capod_entrypoint_8`: the pod's camera kind (`pod::main_set_pod_camera_kind`; bound
    /// `PodWorld`).
    fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `_gcdialogcamera_entrypoint_0`: whether the pod's dialog camera does not take a shot
    /// (`dialog::camera::dialog_camera_takes`; bound `DialogCameraBounds`).
    fn dialog_camera_takes(&mut self, shot: Shot) -> bool;
    /// `_gcdialogcamera_entrypoint_3`: the dialog camera's framing, scaled
    /// (`dialog::camera::set_shot_scaled`; bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
    /// `_gcdialogcamera_entrypoint_4`: the dialog camera's position
    /// (`dialog::camera::set_shot_position`; bound `DialogCameraBounds`).
    fn set_shot_position(&mut self, position: &Vec3);
    /// `_gcdialogcamera_entrypoint_6`: aims the pod at a marker's actor
    /// (`dialog::camera::aim_at`; bound `DialogCameraBounds`).
    fn aim_at(&mut self, actor: MarkerId);
    /// `_gcdialogcamera_entrypoint_8`: puts the dialog camera at the player
    /// (`dialog::camera::place_at_player`; bound `DialogCameraBounds`).
    fn place_at_player(&mut self);
    /// `func_8008F8B0`: lets the main player's drone walk start again
    /// (`main_player_reset_drone_walk`; bound `PartyWorld + BySlotWorld`).
    fn main_player_reset_drone_walk(&mut self);
    /// `func_8008F8D8`: the main player's drone's first option byte
    /// (`main_player_set_drone_byte_04`; bound `PartyWorld + PlayerWorld`).
    fn main_player_set_drone_byte_04(&mut self, value: u8);
    /// `func_8008F904`: the hook the main player's drone calls on arrival, and its argument
    /// (`main_player_set_drone_on_arrival`; bound `PartyWorld + PlayerWorld`).
    fn main_player_set_drone_on_arrival(&mut self, hook: Option<ArrivalHook<Self>>, argument: i32);
    /// `func_8008F938`: the main player's drone's second option byte
    /// (`main_player_set_drone_byte_05`; bound `PartyWorld + PlayerWorld`).
    fn main_player_set_drone_byte_05(&mut self, value: u8);
    /// `func_8008F990`: makes the main player walk to a target (`main_player_walk_to`; bound
    /// `PartyWorld + StateMachineWorld`).
    fn main_player_walk_to(&mut self, target: &Vec3, pace: WalkPace);
    /// `func_8008FA60`: whether the main player may talk on the button
    /// (`main_player_can_talk_on_button`; bound `PartyWorld + PlayerWorld`).
    fn main_player_can_talk_on_button(
        &mut self,
        transformations: TransformationMask,
        classes: u32,
    ) -> bool;
    /// `func_8008FB10`: pushes the main player out of a cylinder
    /// (`main_player_push_out_of_cylinder`; bound `PartyWorld + PlayerWorld`).
    fn main_player_push_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;
    /// `func_80090178`: whether the main player is one of the forms of a mask
    /// (`main_player_has_transformation_in`; bound `PlayersState`).
    fn main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool;
    /// `func_80090248`: whether the main player stands still in a stable state
    /// (`main_player_stable`; bound `PlayersState`).
    fn main_player_stable(&mut self) -> bool;
    /// `func_80090708`: sets the main player's control lock (`set_main_player_control_lock`;
    /// bound `PartyWorld + PlayerWorld`).
    fn set_main_player_control_lock(&mut self, lock: ControlLock);
    /// `func_80090734`: locks the main player's control, facing a target
    /// (`main_player_set_control_lock_at`; bound `PartyWorld + PlayerWorld`).
    fn main_player_set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>);
    /// `func_800F4CEC`: pushes a control mask of a player (`ControlMaskStack::push` of the
    /// player's state; bound `PlayersState`).
    fn push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask);
    /// `func_800F4CC0`: pops a player's control mask (`ControlMaskStack::pop`; bound
    /// `PlayersState`).
    fn pop_control_mask(&mut self, player: PlayerSlot);
    /// `_subaddiedialog_entrypoint_3`: whether the player may talk and the actor and the player
    /// face each other (`kit::talk::can_talk_face_to_face`; bound `ActorWorld + PlayerWorld +
    /// PartyWorld`).
    fn can_talk_face_to_face(
        &mut self,
        point: &Vec3,
        yaw: i32,
        range: i32,
        angle: i32,
        classes: TalkClasses,
    ) -> bool;
    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);
    /// `_subaddieaudioquick_entrypoint_3`: plays a one-shot sound once the actor's animation has
    /// passed a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        time: f32,
    ) -> bool;
    /// `_subaddieaudioquick_entrypoint_4`: plays a one-shot sound for the first time of a list
    /// the actor's animation has passed (`kit::audio::play_one_shot_at_any`; bound
    /// `AnimationWorld + SoundWorld`).
    fn play_one_shot_at_any(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        times: &[f32],
    ) -> bool;
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;
    /// `func_800C4140`: plays a packed sound at a position
    /// (`SoundWorld::play_packed_positional_sound`; bound `SoundWorld`).
    fn play_packed_positional_sound(
        &mut self,
        packed_sound: i32,
        position: &Vec3,
        packed_distances: i32,
    );
    /// `func_800C9C70`: plays a sound at a position after a delay
    /// (`cutscene::play_positional_sound_later`; bound `EngineWorld + SoundWorld`).
    fn play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound);
    /// `func_80102424`: plays an entry of the kind's animation table, which is also the state
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101E14`: whether the actor's animation has passed a time
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E4C`: the first of the times the actor's animation has passed
    /// (`animation::playback::first_passed`; bound `AnimationWorld`).
    fn first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>;
    /// `func_80101F24`: the animation's time (`animation::playback::timer`; bound
    /// `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101EE4`: sets the time of the actor's animation
    /// (`animation::playback::set_timer`; bound `AnimationWorld`).
    fn set_animation_timer(&mut self, actor: ActorIndex, time: f32);
    /// `func_80101CDC`: sets the duration of the actor's animation
    /// (`animation::playback::set_duration`; bound `AnimationWorld`).
    fn set_duration(&mut self, actor: ActorIndex, duration: f32);
    /// `func_801022E4`: the id of the animation the actor plays
    /// (`animation::playback::animation_id`; bound `AnimationWorld`).
    fn animation_id(&mut self, actor: ActorIndex) -> i32;
    /// `func_801032B0`: sets the actor's model, keeping its animation
    /// (`model::set_model_keeping_animation`; bound `ResourceWorld`).
    fn set_model_keeping_animation(&mut self, actor: ActorIndex, model: u16, animation: u16)
    -> u16;
    /// `_suexpression_entrypoint_7`: makes the actor's expression block in a slot for a model
    /// (`Actor::acquire_expression`, which needs the tables of `ExpressionWorld`).
    fn acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16);
    /// `func_80100094` and `_suexpression_entrypoint_4`: the presets of the actor's expression
    /// block (`ExpressionBlock::set_presets`, which needs the tables of `ExpressionWorld`).
    fn set_expression_presets(&mut self, actor: ActorIndex, id: i16);
    /// `func_80100094` and `_suexpression_entrypoint_12`: the limits of the look of the actor's
    /// expression block (`ExpressionBlock::set_look_limits`; D-W5-52: the block is the handle
    /// table's).
    fn set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32);
    /// `func_80100094` and `_suexpression_entrypoint_10`: one frame of the actor's expression
    /// (`expression::update_expression`; bound `ActorWorld + ExpressionWorld + ModelWorld +
    /// EngineWorld + DialogWorld + PlayerWorld`).
    fn update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>);
    /// `_suexpression_entrypoint_8`: releases the actor's expression block of a slot
    /// (`Actor::release_expression`; D-W5-52: the original frees the block of the handle table).
    fn release_expression(&mut self, actor: ActorIndex, slot: usize);
    /// `func_801018A4`: the draw of an actor whose kind sets itself up by message
    /// (`model_draw::draw_with_message_setup`; bound `DrawWorld + ManagerWorld`).
    fn draw_with_message_setup(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_801015D0`: the standard pre-draw of the actor's model
    /// (`model_draw::standard_pre_draw`; bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DF3E0`: sets every part selector of the model to 0
    /// (`ModelSettings::clear_part_selectors`; bound `ModelRenderWorld`).
    fn clear_part_selectors(&mut self);
    /// `func_800DF744`: sets a part selector of the model (`ModelSettings::set_part_selector`;
    /// bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, index: i32, value: i32);
    /// `_subaddieskeleton_entrypoint_2`: a point of the drawn model, `None` when the actor was
    /// not drawn in this frame (`kit::skeleton::drawn_point`; bound `ActorWorld + EngineWorld`).
    fn drawn_point(&mut self, actor: ActorIndex, point: i32) -> Option<Vec3>;
    /// `func_800BEF00`: the first surface the segment `from` to `to` meets; `to` becomes the
    /// point of the hit and `normal` its normal (`map_query::map_segment_hit`; bound
    /// `MapQueryWorld`).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `_gccubesearch_entrypoint_9`: the node props with an id, at most `limit`
    /// (`prop_search::props_with_id`; bound `SpatialState + ActorWorld`).
    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>;
    /// `func_800B53A4`: a new emitter with room for `capacity` particles
    /// (`EmitterManager::add`; bound `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BABB8`: runs a particle script (`particles::script::run_script`; bound
    /// `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800BBCB8`: runs a particle script at a position with a count
    /// (`particles::script::create_from_script`; bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
    /// `func_800BA994`: makes an emitter's velocity a cone (`Emitter::set_velocity_cone`; bound
    /// `ParticleWorld`).
    fn set_velocity_cone(&mut self, emitter: EmitterId, cone: VelocityCone);
    /// `func_800BA77C`: the rotation an emitter's particles start with
    /// (`Emitter::set_initial_rotation`; bound `ParticleWorld`).
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);
    /// `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound
    /// `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_80108B04`: queues the message `AFTER_LOOP` to an actor
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_80101080` and `func_80106790`: the exploder the message in flight came from
    /// (`MessageRegisters::pointer` and `Actors::of_marker`; as the breakables').
    fn exploder_of_message(&mut self) -> ActorIndex;
    /// `_chexploder_entrypoint_3`: starts an explosion of an actor
    /// (`exploder::explode`; bound `ExploderBounds`).
    fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);
    /// `_chexploder_entrypoint_6`: the speeds the pieces are thrown with
    /// (`exploder::set_exploder_speed`; bound `ExploderBounds`).
    fn set_exploder_speed(&mut self, exploder: ActorIndex, min: f32, max: f32);
    /// `_chexploder_entrypoint_9`: the shown state of a section of the exploded model
    /// (`exploder::set_exploder_section`; bound `ExploderBounds`).
    fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);
    /// `_chexploder_entrypoint_10`: keeps the pieces of the listed bones moving
    /// (`exploder::keep_exploder_bones`; bound `ExploderBounds`).
    fn keep_exploder_bones(&mut self, exploder: ActorIndex, bones: &[i16]);
    /// `_chexploder_entrypoint_12`: the radius of the pieces' collision sphere
    /// (`exploder::set_exploder_radius`; bound `ExploderBounds`).
    fn set_exploder_radius(&mut self, exploder: ActorIndex, radius: i32);
    /// `_chexploder_entrypoint_13`: the pieces' impact sound
    /// (`exploder::set_exploder_impact_sound`; bound `ExploderBounds`).
    fn set_exploder_impact_sound(&mut self, exploder: ActorIndex, sound: i32);
    /// `_chexploder_entrypoint_14`: how often a piece may bounce
    /// (`exploder::set_exploder_max_bounces`; bound `ExploderBounds`).
    fn set_exploder_max_bounces(&mut self, exploder: ActorIndex, bounces: i32);
    /// `_chexploder_entrypoint_15`: the dust of an impact and its scale
    /// (`exploder::set_exploder_dust`; bound `ExploderBounds`).
    fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);
    /// `_chexploder_entrypoint_16`: the model of the pieces (`exploder::set_exploder_model`;
    /// bound `ExploderBounds`).
    fn set_exploder_model(&mut self, exploder: ActorIndex, model: i32);
}

/// The bundle the boss's kind is generic over (5-0 §3.5): the services, with a blanket impl.
pub trait MingyWorld: MingyServices {}

impl<W: MingyServices> MingyWorld for W {}

// ------------------------------------------------------------------ views of the actor's words

/// The boss's data block, fetched (the original fetches it where it uses it).
fn fetch<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, STATE_BLOCK);
}

fn mingy<W: MingyServices>(world: &W, actor: ActorIndex) -> &MingyJongo {
    block::<W, MingyJongo>(world, actor, STATE_BLOCK)
}

fn mingy_mut<W: MingyServices>(world: &mut W, actor: ActorIndex) -> &mut MingyJongo {
    block_mut::<W, MingyJongo>(world, actor, STATE_BLOCK)
}

fn data<W: MingyServices>(world: &W) -> &MingyData {
    &world.content().bosses.mingy_jongo
}

fn position_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<MarkerId> {
    world.actors().get(actor).marker
}

/// The state: the territory word's kind state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// Lifecycle bit 20 (`kind_latch`): the robot is revealed.
fn revealed<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

/// Lifecycle bit 19 (`kind_latch_2`): the fight is a retry.
fn retry_flag<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch_2()
}

fn set_retry_flag<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch_2(on);
}

/// Behaviour bit 30 (`talk_latched`): one of his lines is running.
fn talking<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.talk_latched()
}

fn set_talking<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_talk_latched(on);
}

/// Behaviour bit 29 (`kind_behaviour_bit_29`): the turn's steps make sounds.
fn steps_sound<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.kind_behaviour_bit_29()
}

fn set_steps_sound<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_kind_behaviour_bit_29(on);
}

/// The ids' nine-bit kind value: the peel's frame count, then the spells left (it wraps).
fn counter<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).ids.kind_value()
}

fn set_counter<W: ActorWorld>(world: &mut W, actor: ActorIndex, value: u32) {
    world.actors_mut().get_mut(actor).ids.set_kind_value(value);
}

/// The peel's frame (presentation bits 11 to 9, `blink_step`).
fn peel_frame<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).presentation.blink_step()
}

fn set_peel_frame<W: ActorWorld>(world: &mut W, actor: ActorIndex, frame: u32) {
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_blink_step(frame);
}

/// The peel's direction (presentation bits 13 and 12, `blink_state`).
fn set_peel_direction<W: ActorWorld>(world: &mut W, actor: ActorIndex, direction: u32) {
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_blink_state(direction);
}

fn set_draw_mode<W: ActorWorld>(world: &mut W, actor: ActorIndex, mode: i32) {
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_draw_mode(mode);
}

fn drawn_this_frame<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).activity.drawn_this_frame()
}

fn set_visible<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    world.actors_mut().get_mut(actor).lifecycle.set_visible(on);
}

fn timer_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    world.actors().get(actor).timer
}

fn set_timer<W: ActorWorld>(world: &mut W, actor: ActorIndex, timer: f32) {
    world.actors_mut().get_mut(actor).timer = timer;
}

fn set_alpha<W: ActorWorld>(world: &mut W, actor: ActorIndex, alpha: f32) {
    world
        .actors_mut()
        .get_mut(actor)
        .set_alpha_and_stop_fade(truncate_to_i32(alpha).cast_unsigned());
}

// ------------------------------------------------------------------ the camera helpers

/// The forced camera follows him: once the player's camera looks at the point above him, the
/// camera is the player's own again and forced once more.
#[doc(alias = "func_80800000_chevilmumbo")]
pub fn track_forced_camera<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    fetch(world, actor);
    if mingy(world, actor).camera != CameraMode::FORCED {
        return;
    }
    let main = world.main_player();
    if world.in_class_2(main) {
        return;
    }
    let mut target = position_of(world, actor);
    target.y += LOOK_RISE;
    let main = world.main_player();
    if !world.set_player_camera_target(main, &target, LOOK_BLEND) {
        mingy_mut(world, actor).camera = CameraMode::PLAYER;
        force_player_camera(world, actor);
    }
}

/// Takes the main camera out of the pod (**\[D\]**: the original calls the pod's leave without
/// its argument, read as `false`, and returns nothing).
#[doc(alias = "func_80800098_chevilmumbo")]
pub fn leave_pod<W: MingyServices>(world: &mut W) {
    world.main_leave_pod(false);
}

/// Forces the player's camera to follow him (out of the pod first), then tracks it.
#[doc(alias = "func_808000BC_chevilmumbo")]
pub fn force_player_camera<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    fetch(world, actor);
    let mode = mingy(world, actor).camera;
    if matches!(mode, CameraMode::NODE | CameraMode::DIALOG) {
        leave_pod(world);
    }
    if mode.0 <= CameraMode::FORCED.0 {
        mingy_mut(world, actor).camera = CameraMode::FORCED;
        let main = world.main_player();
        world.force_camera(main, FORCED_CAMERA);
    }
    track_forced_camera(world, actor);
}

/// Frames him with the pod's dialog camera in a shot: from the forced camera it is let go, from
/// the player's camera the pod is entered, from a node camera the pod's camera becomes the
/// dialog camera aimed at him; then the shot.
#[doc(alias = "func_80800144_chevilmumbo")]
pub fn frame_for_dialog<W: MingyServices>(world: &mut W, actor: ActorIndex, shot: Shot) {
    fetch(world, actor);
    let mode = mingy(world, actor).camera;
    if mode.0 > CameraMode::FORCED.0 {
        return;
    }
    let marker = marker_of(world, actor);
    if mode == CameraMode::FORCED {
        let main = world.main_player();
        world.clear_forced_camera(main);
    }
    if matches!(mode, CameraMode::FORCED | CameraMode::PLAYER) {
        world.main_enter_pod(marker, POD_OWNER, PodFlags(0));
    }
    if mode != CameraMode::DIALOG {
        world.main_set_pod_camera_kind(PodCameraKind::DIALOG);
        mingy_mut(world, actor).camera = CameraMode::DIALOG;
        world.aim_at(marker.expect("mingy jongo has a marker"));
        world.place_at_player();
    }
    world.main_set_dialog_shot(shot.shot, shot.variant);
}

/// Starts a node camera of the pod at `node`: from the forced camera it is let go, from it or
/// the player's camera the pod is entered with `flags`, and the camera is a node camera.
/// **The original passes its fourth argument as the camera's track** (every caller: none).
#[doc(alias = "func_808001F4_chevilmumbo")]
pub fn start_node_shot<W: MingyServices>(
    world: &mut W,
    actor: ActorIndex,
    node: i32,
    flags: PodFlags,
    track: Option<MarkerId>,
) {
    fetch(world, actor);
    let mode = mingy(world, actor).camera;
    if mode.0 > CameraMode::FORCED.0 {
        return;
    }
    if mode == CameraMode::FORCED {
        let main = world.main_player();
        world.clear_forced_camera(main);
    }
    if matches!(mode, CameraMode::FORCED | CameraMode::PLAYER) {
        let marker = marker_of(world, actor);
        world.main_enter_pod(marker, POD_OWNER, flags);
    }
    if mode != CameraMode::NODE {
        mingy_mut(world, actor).camera = CameraMode::NODE;
    }
    world.main_start_node_camera(track, node, flags);
}

/// Gives the camera back to the player: the forced camera is let go, the pod left.
#[doc(alias = "func_80800290_chevilmumbo")]
pub fn end_camera<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    fetch(world, actor);
    match mingy(world, actor).camera {
        CameraMode::FORCED => {
            let main = world.main_player();
            world.clear_forced_camera(main);
        }
        CameraMode::NODE | CameraMode::DIALOG => leave_pod(world),
        _ => {}
    }
    mingy_mut(world, actor).camera = CameraMode::PLAYER;
}

/// The drone's arrival hook: tells him (the marker word is the hook's argument) that the player
/// has come.
fn player_arrived<W: MingyServices>(world: &mut W, marker_argument: i32, player: PlayerSlot) {
    let marker = word_marker(marker_argument as u32).expect("mingy jongo's marker was stored");
    forward_player_notice(world, marker, player.0);
}

/// The drone walks the main player to him, and tells him on arrival.
#[doc(alias = "func_80800300_chevilmumbo")]
pub fn walk_player_in<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor).map_or(0, marker_word);
    let target = data(world).walk_target;
    world.main_player_reset_drone_walk();
    world.main_player_set_drone_byte_04(DRONE_OPTION);
    world.main_player_set_drone_byte_05(DRONE_OPTION);
    world.main_player_set_drone_on_arrival(
        Some(player_arrived::<W> as ArrivalHook<W>),
        marker as i32,
    );
    world.main_player_walk_to(&target, WalkPace::Speed(WALK_SPEED));
}

/// Says a line: the portrait is the revealed one once he is revealed, unless `portrait` names
/// one; the replay's question has its own options. One of his lines is running then.
#[doc(alias = "func_80800354_chevilmumbo")]
pub fn say<W: MingyServices>(world: &mut W, actor: ActorIndex, text: i16, portrait: u32) {
    let portrait = if portrait != 0 {
        portrait
    } else if revealed(world, actor) {
        REVEALED_PORTRAIT
    } else {
        DISGUISED_PORTRAIT
    };
    let options = if text == DIALOG_REPLAY {
        REPLAY_OPTIONS
    } else {
        LINE_OPTIONS
    };
    let position = position_of(world, actor);
    let marker = marker_of(world, actor);
    world.start_dialog_without_choice(
        i32::from(text),
        options,
        Some(&position),
        marker,
        None,
        None,
        portrait as i16,
    );
    set_talking(world, actor, true);
}

// ------------------------------------------------------------------ the scene step

/// Moves the scene step to `scene`: what the old step held is let go, then the new step starts.
#[doc(alias = "func_808003DC_chevilmumbo")]
pub fn set_scene<W: MingyServices>(world: &mut W, actor: ActorIndex, scene: Scene) {
    fetch(world, actor);
    let old = mingy(world, actor).scene;
    leave_scene(world, actor, old);
    mingy_mut(world, actor).scene = scene;
    match scene {
        Scene::INTRO => {
            let position = position_of(world, actor);
            world.main_player_set_control_lock_at(ControlLock::LISTENING, Some(&position));
            let main = world.main_player();
            world.push_control_mask(main, INTRO_MASK);
            start_node_shot(world, actor, 7, NODE_SHOT, None);
        }
        Scene::REVEAL_LINE => say(world, actor, DIALOG_ARENA, 0),
        Scene::ARENA_RAISED => {
            world.set_progress_flag(LINE_ENDED);
            if !mingy(world, actor).retry {
                start_node_shot(world, actor, 1, NODE_SHOT, None);
            }
        }
        Scene::RETRY_LINE => say(world, actor, DIALOG_RETRY_LINE, 0),
        Scene::DEFEATED => {
            set_collidable(world, actor, false);
            if world.in_replay_mode() {
                set_scene(world, actor, Scene::EXPLOSION);
            } else {
                let marker = marker_of(world, actor);
                world.spawn_collectible(JIGGY, None, 1, marker);
                start_node_shot(world, actor, 15, NODE_SHOT, None);
                set_timer(world, actor, 2.0);
            }
        }
        Scene::EXPLOSION => {
            start_node_shot(world, actor, 9, NODE_SHOT, None);
            let mut below = position_of(world, actor);
            below.y -= LOOK_RISE;
            world.explode(actor, Some(&below), ExploderOptions(3));
        }
        Scene::LEAVE => {
            if world.in_replay_mode() {
                world.leave_replay_entry();
            } else {
                end_camera(world, actor);
                world.set_main_player_control_lock(ControlLock::NONE);
            }
            world.framework_mut().mark_for_deletion(actor);
        }
        Scene::ARENA_LOWERED => {
            world.set_progress_flag(ARENA_DOWN);
            start_node_shot(world, actor, 3, NODE_SHOT, None);
        }
        _ => {}
    }
}

/// What the old scene step held is let go: the intro's lock, the reveal's look, the retry's mask.
fn leave_scene<W: MingyServices>(world: &mut W, actor: ActorIndex, old: Scene) {
    match old {
        Scene::INTRO => world.set_main_player_control_lock(ControlLock::NONE),
        Scene::DEFEATED => world.set_expression_limits(actor, 60.0, 0.0),
        Scene::RETRY_LINE => {
            let main = world.main_player();
            world.pop_control_mask(main);
            world.set_theme_phase(THEME_FIGHT);
            start_casting(world, actor, true);
        }
        _ => {}
    }
}

// ------------------------------------------------------------------ the fight

/// Draws spawn points until one is not where he is and lies at least 250 from the target, and
/// moves him there.
///
/// # Panics
///
/// "mingy jongo: no spawn point qualifies" when none of the points does: the original draws
/// for ever (O9, a glitch candidate). The test runs over the points without drawing, so the
/// draws stay the original's whenever one qualifies.
#[doc(alias = "func_80800670_chevilmumbo")]
pub fn move_to_spawn_point<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    fetch(world, actor);
    let position = position_of(world, actor);
    let target = local::<W, MingyLocal>(world, actor).target;
    let state = mingy(world, actor);
    let count = state.spawn_count;
    let qualifies = |point: &Vec3| {
        !equal(point, &position) && distance_squared(point, &target) >= SPAWN_DISTANCE_SQUARED
    };
    let candidates = &state.spawn_points[..usize::from(count).clamp(1, SPAWN_POINTS)];
    assert!(
        candidates.iter().any(qualifies),
        "mingy jongo: no spawn point qualifies"
    );
    let mut point = position;
    while !qualifies(&point) {
        let index = world.next_int_in(0, i32::from(count));
        point = mingy(world, actor).spawn_points[index as usize];
    }
    world.actors_mut().get_mut(actor).position = point;
}

/// Reveals the robot: its model with the marker's animation, the revealed flag and the
/// expression's presets.
#[doc(alias = "func_80800774_chevilmumbo")]
pub fn reveal<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor).expect("mingy jongo has a marker");
    let animation = world.markers().get(marker).animation;
    world.set_model_keeping_animation(actor, ROBOT_MODEL, animation);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(true);
    world.set_expression_presets(actor, REVEALED_PRESETS);
}

/// Enters a state: what the old state held is let go, the state's animation plays, and the new
/// state starts (by the state the animation stored).
#[doc(alias = "func_808007C4_chevilmumbo")]
pub fn enter_state<W: MingyServices>(world: &mut W, actor: ActorIndex, new: AnimationIndex) {
    fetch(world, actor);
    let old = state_of(world, actor);
    leave_state(world, actor, old);
    world.play_animation(actor, new);
    let position = position_of(world, actor);
    let sounds = data(world).sounds;
    match AnimationIndex(state_of(world, actor)) {
        state::IN_CUTSCENE => {
            mingy_mut(world, actor).parts = [2, 1, 2, 1, 2, 2, 1, 2, 2, 2].map(PartShown);
            world.actors_mut().get_mut(actor).position = data(world).arena_centre;
            reveal(world, actor);
            set_steps_sound(world, actor, true);
        }
        state::GREETING => walk_player_in(world, actor),
        state::IDLE => world.set_expression_limits(actor, 0.0, 0.0),
        state::TRANSFORMING => start_node_shot(world, actor, 5, NODE_SHOT, None),
        state::UNMASKED | state::TURNING | state::IN_SCENE => set_steps_sound(world, actor, true),
        state::CASTING => {
            world.play_one_shot(actor, Some(&position), sounds.cast);
            let left = counter(world, actor);
            set_counter(world, actor, left.wrapping_sub(1));
        }
        state::VANISHING => {
            set_draw_layer(world.framework_mut(), actor, DrawLayer(2));
            world.set_animation_timer(actor, 0.677);
            world.set_duration(actor, 0.75);
            world.play_one_shot(actor, Some(&position), sounds.vanish);
        }
        state::PAUSING => {
            let pause = if mingy(world, actor).health < FAST_BELOW {
                0.0
            } else {
                0.5
            };
            set_timer(world, actor, pause);
        }
        state::RESTING => {
            let rest = if mingy(world, actor).health < FAST_BELOW {
                2.0
            } else {
                3.0
            };
            set_timer(world, actor, rest);
            set_steps_sound(world, actor, false);
        }
        state::PART_LOST => {
            let jump = local_mut::<W, MingyLocal>(world, actor);
            jump.drop_to = position;
            jump.vertical_speed = JUMP_SPEED;
            let sound = if world.chance(0.5) {
                sounds.jump[0]
            } else {
                sounds.jump[1]
            };
            world.play_one_shot(actor, Some(&position), sound);
        }
        state::ARENA_SCENE => {
            start_node_shot(world, actor, 0xD, ARENA_SHOT, None);
            say(world, actor, DIALOG_ARENA_SCENE, 0);
        }
        state::APPEARING => {
            world.play_one_shot(actor, Some(&position), sounds.vanish);
            move_to_spawn_point(world, actor);
            let (position, target) = (
                position_of(world, actor),
                local::<W, MingyLocal>(world, actor).target,
            );
            world.actors_mut().get_mut(actor).rotation.y = yaw_between_points(&position, &target);
            world.set_duration(actor, 0.75);
        }
        state::HIDDEN => {
            set_timer(world, actor, 0.0);
            set_collidable(world, actor, false);
            set_visible(world, actor, false);
        }
        state::BEATEN => {
            world.play_one_shot(actor, Some(&position), sounds.beaten);
            world.main_player_set_control_lock_at(ControlLock::LISTENING, Some(&position));
            mingy_mut(world, actor).health_shown = false;
            frame_for_dialog(
                world,
                actor,
                Shot {
                    shot: 3,
                    variant: 1,
                },
            );
            say(world, actor, DIALOG_BEATEN, 0);
            let this = world.actors_mut().get_mut(actor);
            this.target_pitch = this.rotation.y;
            local_mut::<W, MingyLocal>(world, actor).vertical_speed = 4.5;
        }
        state::EXPLODING => {
            world.play_one_shot(actor, Some(&position), sounds.beaten);
            set_timer(world, actor, 7.0);
        }
        state::STOPPED => {
            if mingy(world, actor).camera != CameraMode::PLAYER {
                end_camera(world, actor);
            }
            world.set_theme_phase(THEME_CALM);
        }
        _ => {}
    }
}

/// What the old state held is let go.
fn leave_state<W: MingyServices>(world: &mut W, actor: ActorIndex, old: u32) {
    match AnimationIndex(old) {
        state::ROBOT_INTRO => {
            reveal(world, actor);
            set_counter(world, actor, 0);
            let (strings, index, timing) = ROBOT_INTRO_TEXT;
            world.show_intro_text(strings, index, timing, IntroPlacement::LowCentre);
            world.set_theme_phase(THEME_BATTLE);
        }
        state::UNMASKED | state::PAUSING | state::RESTING => set_steps_sound(world, actor, false),
        state::APPEARING => set_draw_layer(world.framework_mut(), actor, DrawLayer(1)),
        state::HIDDEN => {
            set_collidable(world, actor, true);
            set_visible(world, actor, true);
        }
        _ => {}
    }
}

/// Which parts a lost part breaks, and which exploder set-up it uses: by the parts lost so far,
/// with a coin (`next_unit() != 0`) for the first two and the state of a part for the third and
/// sixth.
fn break_part<W: MingyServices>(world: &mut W, actor: ActorIndex, lost: u32) {
    let coin = |world: &mut W| world.next_unit() != 0.0;
    let (broken, last): (&[(usize, u8)], u8) = match lost {
        1 if coin(world) => (&[(3, 2)], 0),
        1 => (&[(4, 2), (1, 1)], 1),
        2 if coin(world) => (&[(5, 2)], 2),
        2 => (&[(6, 2)], 3),
        3 if mingy(world, actor).parts[4] == PartShown::BROKEN => (&[(3, 2)], 0),
        3 => (&[(4, 2), (1, 1)], 1),
        4 => (&[(2, 2)], 5),
        5 => (&[(7, 2), (8, 2)], 6),
        6 if mingy(world, actor).parts[6] == PartShown::BROKEN => (&[(5, 2)], 2),
        6 => (&[(6, 2)], 3),
        7 => (&[(2, 3)], 4),
        8 => (&[], 7),
        _ => return,
    };
    let state = mingy_mut(world, actor);
    for &(part, shown) in broken {
        state.parts[part] = PartShown(shown);
    }
    state.last_part = LostPart(last);
}

/// A part breaks off: one more lost, one less left; with parts left he jumps and explodes a
/// little, else he is beaten.
#[doc(alias = "func_80800C50_chevilmumbo")]
pub fn lose_part<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    fetch(world, actor);
    let presentation = &mut world.actors_mut().get_mut(actor).presentation;
    let lost = presentation.kind_index() + 1;
    presentation.set_kind_index(lost);
    let lost = presentation.kind_index();
    let state = mingy_mut(world, actor);
    state.health = state.health.wrapping_sub(1);
    break_part(world, actor, lost);
    if mingy(world, actor).health > 0 {
        enter_state(world, actor, state::PART_LOST);
        let position = position_of(world, actor);
        world.explode(actor, Some(&position), ExploderOptions(3));
    } else {
        enter_state(world, actor, state::BEATEN);
    }
}

/// Turns a tenth of the way to the target's yaw; whether he faces it (within 3 degrees).
#[doc(alias = "func_80800E50_chevilmumbo")]
pub fn turn_to_target<W: MingyServices>(world: &mut W, actor: ActorIndex) -> bool {
    let this = world.actors_mut().get_mut(actor);
    let difference = signed_angle_difference(this.target_yaw, this.rotation.y);
    if !(-3.0..=3.0).contains(&difference) {
        this.rotation.y += difference * 0.1;
        return false;
    }
    true
}

/// Starts a casting round: four spells (with fewer than five parts the round goes on with the
/// spells left), turning first or not.
#[doc(alias = "func_80800ECC_chevilmumbo")]
pub fn start_casting<W: MingyServices>(world: &mut W, actor: ActorIndex, turn_first: bool) {
    fetch(world, actor);
    if mingy(world, actor).health >= FAST_BELOW || counter(world, actor) == 0 {
        set_counter(world, actor, SPELLS);
    }
    let next = if turn_first {
        state::TURNING
    } else {
        state::CASTING
    };
    enter_state(world, actor, next);
}

/// The floor within 50 of `point`: its height into `point` (the end the hit left), its slope
/// into `rotation`.
#[doc(alias = "func_80800F60_chevilmumbo")]
pub fn settle_on_floor<W: MingyServices>(
    world: &mut W,
    actor: ActorIndex,
    point: &mut Vec3,
    rotation: &mut Vec3,
) {
    let mut top = *point;
    let mut bottom = *point;
    top.y += 50.0;
    bottom.y -= 50.0;
    let mut normal = Vec3::default();
    let this = world.actors().get(actor);
    let (skip, yaw) = (SurfaceFlags(this.collision_filter), this.rotation.y);
    if world
        .map_segment_hit(&top, &mut bottom, &mut normal, skip)
        .is_some()
    {
        point.y = bottom.y;
        slope_pitch_and_roll(rotation, &normal, yaw, 1.0);
    }
}

/// The explosion's sparks at his body: a cone swinging with the target pitch, which turns back
/// now and then.
#[doc(alias = "func_80800FF8_chevilmumbo")]
pub fn sparks<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let point = world
        .drawn_point(actor, BODY_POINT)
        .expect("mingy jongo is drawn in this frame");
    let scale = world.actors().get(actor).scale;
    let script = data(world).particles.sparks;
    let emitter =
        world.run_particle_script(EmitterId::default(), Some(&point), None, scale, script);
    let degrees = truncate_to_i32(world.actors().get(actor).target_pitch);
    let swing = degrees as i16;
    let cone = VelocityCone {
        pitch: [-75, -75],
        yaw: [swing, swing],
        speed: [150, 250],
    };
    world.set_velocity_cone(emitter, cone);
    world.spawn_particles(emitter, 8);
    let step = local::<W, MingyLocal>(world, actor).vertical_speed;
    world.actors_mut().get_mut(actor).target_pitch += step;
    if world.chance(0.2) {
        let swing = &mut local_mut::<W, MingyLocal>(world, actor).vertical_speed;
        *swing = -*swing;
    }
}

/// A scorch mark on the floor under his body, with its sound.
#[doc(alias = "func_808010C4_chevilmumbo")]
pub fn scorch<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let mut point = world
        .drawn_point(actor, BODY_POINT)
        .expect("mingy jongo is drawn in this frame");
    let this = world.actors().get(actor);
    let (yaw, scale) = (this.rotation.y, this.scale);
    let mut rotation = Vec3::new(0.0, yaw, 0.0);
    settle_on_floor(world, actor, &mut point, &mut rotation);
    let data = data(world);
    let (script, sound) = (data.particles.scorch, data.sounds.scorch);
    let emitter = world.run_particle_script(
        EmitterId::default(),
        Some(&point),
        None,
        scale * 0.25,
        script,
    );
    let angle = |value: f32| {
        let degrees = truncate_to_i32(value);
        degrees as i16
    };
    world.set_initial_rotation(
        emitter,
        angle(rotation.x),
        angle(rotation.y),
        angle(rotation.z),
    );
    world.spawn_particles(emitter, 1);
    world.play_one_shot(actor, Some(&point), sound);
}

/// A puff at his position (**\[D\]**: the original takes the actor as an integer).
#[doc(alias = "func_808011B8_chevilmumbo")]
pub fn puff<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let position = position_of(world, actor);
    let script = data(world).particles.puff;
    world.create_from_script(&position, Some(&position), 1.0, 1, script);
}

/// The swirl of a fade: four particles on a circle of 30 that turns with the timer, now and then
/// a puff.
#[doc(alias = "func_808011F4_chevilmumbo")]
pub fn swirl<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let emitter = world.add_emitter(4);
    let angle = timer_of(world, actor) * 720.0;
    let mut point = Vec3::default();
    set_xz_direction(&mut point, angle, 30.0);
    add_assign(&mut point, &position_of(world, actor));
    let script = data(world).particles.swirl;
    world.run_particle_script(emitter, Some(&point), None, 1.0, script);
    world.spawn_particles(emitter, 4);
    if world.chance(0.4) {
        puff(world, actor);
    }
}

// ------------------------------------------------------------------ the update

/// One frame: the hand's point, the sensed player as the target, the push-out and the
/// expression; then the state's part, the walk's sounds, the parts drawn, the health counter
/// and the forced camera.
#[doc(alias = "func_8080129C_chevilmumbo")]
pub fn update<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    fetch(world, actor);
    if drawn_this_frame(world, actor) {
        let point = if mingy(world, actor).parts[1] == PartShown::SHOWN {
            HAND_POINT
        } else {
            HAND_POINT_BROKEN
        };
        if let Some(hand) = world.drawn_point(actor, point) {
            mingy_mut(world, actor).hand = hand;
        }
    }
    let sense = &world.framework().player_sense;
    if sense.present() != 0 && sense.transformation() != IGNORED_FORM {
        let target = sense.position();
        local_mut::<W, MingyLocal>(world, actor).target = target;
    }
    let (position, scale) = (position_of(world, actor), world.actors().get(actor).scale);
    let target = local::<W, MingyLocal>(world, actor).target;
    world.actors_mut().get_mut(actor).target_yaw = yaw_between_points(&position, &target);
    let (top, bottom, radius) = PUSH_OUT;
    world.main_player_push_out_of_cylinder(&position, scale * top, scale * bottom, scale * radius);
    world.update_expression(actor, None);
    match AnimationIndex(state_of(world, actor)) {
        state::IDLE
        | state::GREETING
        | state::PEELING
        | state::TRANSFORMING
        | state::ROBOT_INTRO
        | state::RETRY_WAIT => update_disguise(world, actor),
        state::TURNING
        | state::CASTING
        | state::PAUSING
        | state::VANISHING
        | state::HIDDEN
        | state::APPEARING
        | state::IN_SCENE
        | state::PART_LOST
        | state::RESTING => update_battle(world, actor, delta),
        state::BEATEN | state::EXPLODING | state::ARENA_SCENE => update_defeat(world, actor),
        _ => {}
    }
    walk_sounds(world, actor);
    if state_of(world, actor) >= 7 && peel_frame(world, actor) == 3 {
        mingy_mut(world, actor).parts[9] = PartShown::BROKEN;
    }
    let state = mingy(world, actor);
    if state.health_shown {
        let health = u32::from(state.health);
        world.show_counter(HEALTH_COUNTER, health, 0);
    }
    track_forced_camera(world, actor);
}

/// Plays the first cue whose time the animation has passed.
fn cue_at<W: MingyServices>(world: &mut W, actor: ActorIndex, cues: &[(f32, SoundDesc)]) {
    let position = position_of(world, actor);
    for &(time, sound) in cues {
        if world.has_passed(actor, time) {
            world.play_one_shot(actor, Some(&position), sound);
            return;
        }
    }
}

/// The states of the disguise, the reveal and the retry's wait.
fn update_disguise<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let position = position_of(world, actor);
    let sounds = data(world).sounds;
    let state = AnimationIndex(state_of(world, actor));
    match state {
        state::IDLE | state::GREETING => {
            set_draw_mode(world, actor, DISGUISE_DRAW_MODE);
            let block = mingy_mut(world, actor);
            block.disguise_shown = true;
            block.staff_glow = false;
            cue_at(
                world,
                actor,
                &[(0.3, sounds.disguise[0]), (0.7, sounds.disguise[1])],
            );
            let scene = mingy(world, actor).scene;
            if state == state::IDLE {
                if scene == Scene::NONE && world.main_player_has_transformation_in(INTRO_FORMS) {
                    let yaw = truncate_to_i32(world.actors().get(actor).rotation.y);
                    if world.can_talk_face_to_face(
                        &position,
                        yaw,
                        INTRO_RANGE,
                        INTRO_ANGLE,
                        INTRO_CLASSES,
                    ) {
                        enter_state(world, actor, state::GREETING);
                    }
                }
            } else if scene == Scene::INTRO && world.has_passed(actor, 0.999) {
                set_scene(world, actor, Scene::NONE);
                set_draw_mode(world, actor, PEELED_DRAW_MODE);
                set_peel_frame(world, actor, 3);
                set_peel_direction(world, actor, 3);
                set_counter(world, actor, 0);
                world
                    .actors_mut()
                    .get_mut(actor)
                    .territory
                    .set_territory_bit_22(true);
                enter_state(world, actor, state::PEELING);
            }
        }
        state::PEELING => {
            cue_at(world, actor, &[(0.2, sounds.peel)]);
            peel(world, actor);
            if world.has_passed(actor, 0.999) {
                set_draw_mode(world, actor, PEELED_DRAW_MODE);
                say(world, actor, DIALOG_UNMASKED, 0);
                frame_for_dialog(
                    world,
                    actor,
                    Shot {
                        shot: 3,
                        variant: 1,
                    },
                );
                enter_state(world, actor, state::UNMASKED);
            }
        }
        state::TRANSFORMING => {
            if world.is_stopped(actor) {
                mingy_mut(world, actor).disguise_shown = false;
                enter_state(world, actor, state::ROBOT_INTRO);
                world.actors_mut().get_mut(actor).position = data(world).arena_centre;
            } else if world.has_passed(actor, 0.87) {
                world.play_one_shot(actor, Some(&position), sounds.transform[0]);
            } else if world.has_passed(actor, 0.76) {
                world.play_one_shot(actor, Some(&position), sounds.transform[1]);
            } else {
                let steps = data(world).times.transform_steps.clone();
                if world.first_passed(actor, &steps).is_some() {
                    world.play_one_shot(actor, Some(&position), sounds.transform[2]);
                }
            }
        }
        state::RETRY_WAIT => {
            if !talking(world, actor) {
                let player = world.framework().player_sense.position();
                if player.y >= RETRY_LOWEST
                    && world.main_player_can_talk_on_button(RETRY_FORMS, 0)
                    && world.main_player_stable()
                {
                    world.set_theme_phase(THEME_BATTLE);
                    world.main_player_set_control_lock_at(ControlLock::LOCKED, Some(&position));
                    start_node_shot(world, actor, 0xB, NODE_SHOT, None);
                    say(world, actor, DIALOG_RETRY, 0);
                    world.set_progress_flag(LINE_ENDED);
                }
            }
        }
        state::ROBOT_INTRO => {
            if world.has_passed(actor, 0.79) {
                mingy_mut(world, actor).staff_glow = true;
            }
            if world.chance(0.2) {
                let part = &mut mingy_mut(world, actor).parts[9];
                *part = if *part == PartShown::SHOWN {
                    PartShown::BROKEN
                } else {
                    PartShown::SHOWN
                };
            }
            if world.is_stopped(actor) {
                world.unlock_frontend_entry(REPLAY_ENTRY);
                world.set_progress_flag(FOUGHT_ONCE);
                enter_state(world, actor, state::CASTING);
            } else {
                let steps = data(world).times.intro_steps.clone();
                if world.first_passed(actor, &steps).is_some() {
                    world.play_one_shot(actor, Some(&position), sounds.intro_step);
                }
            }
        }
        _ => {}
    }
}

/// The peel's frames: counted up to 100, the frame steps down every 20 frames and then turns
/// back; afterwards the direction changes at random.
fn peel<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let count = counter(world, actor);
    if count < 100 {
        let count = count + 1;
        set_counter(world, actor, count);
        match count {
            0..20 => set_peel_frame(world, actor, 3),
            20..40 => set_peel_frame(world, actor, 2),
            40..60 => set_peel_frame(world, actor, 1),
            _ => {
                set_peel_frame(world, actor, 0);
                set_peel_direction(world, actor, 1);
            }
        }
    } else if world.chance(0.3) && peel_frame(world, actor) < 3 {
        set_peel_direction(world, actor, 1);
    } else if world.chance(0.05) && peel_frame(world, actor) > 0 {
        set_peel_direction(world, actor, 2);
    }
}

/// The packed word of a casting cue: a random pitch (bits 31 to 21) and volume (bits 20 to 11)
/// over the sound.
fn cast_cue<W: MingyServices>(world: &mut W, actor: ActorIndex, sound: i32) {
    let volume = ((truncate_to_i32(world.next_float_in(18000.0, 24000.0)) >> 5) & 0x3FF) << 11;
    let pitch = truncate_to_u32(world.next_float_in(0.95, 1.05) * 1023.0) << 21;
    let packed = volume.wrapping_add(pitch.cast_signed()).wrapping_add(sound);
    let position = position_of(world, actor);
    world.play_packed_positional_sound(packed, &position, CAST_DISTANCES);
}

/// The states of the fight.
fn update_battle<W: MingyServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let scene = mingy(world, actor).scene;
    match AnimationIndex(state_of(world, actor)) {
        state::TURNING => {
            turn_to_target(world, actor);
            if scene == Scene::CASTING_SHOT {
                set_steps_sound(world, actor, false);
                if turn_to_target(world, actor) {
                    set_scene(world, actor, Scene::NONE);
                    enter_state(world, actor, state::CASTING);
                }
            } else {
                set_steps_sound(world, actor, true);
                if world.has_passed(actor, 0.999) {
                    set_scene(world, actor, Scene::CASTING_SHOT);
                }
            }
        }
        state::CASTING => {
            if world.has_passed(actor, 0.25) {
                world.defer_message(actor, 2);
            } else if world.has_passed(actor, 0.52) {
                world.defer_message(actor, 1);
                cast_cue(world, actor, CAST_SOUND);
            } else if world.has_passed(actor, 0.3) {
                cast_cue(world, actor, CHARGE_SOUND);
            } else if world.is_stopped(actor) {
                if !retry_flag(world, actor) {
                    set_scene(world, actor, Scene::BATTLE_LINE);
                    enter_state(world, actor, state::IN_SCENE);
                } else if counter(world, actor) != 0 {
                    enter_state(world, actor, state::PAUSING);
                } else {
                    enter_state(world, actor, state::RESTING);
                }
            }
            turn_to_target(world, actor);
        }
        state::IN_SCENE => match scene {
            Scene::BATTLE_LINE if !world.progress_flag(BATTLE_LINE_HEARD) => {
                set_scene(world, actor, Scene::REVEAL_LINE);
            }
            Scene::ARENA_RAISED if world.progress_flag(LINE_ENDED) => {
                set_scene(world, actor, Scene::RETRY_LINE);
            }
            _ => {}
        },
        state::PAUSING => {
            if scene == Scene::NONE && count_down(world, actor, delta) {
                let next = if mingy(world, actor).health >= FAST_BELOW {
                    state::CASTING
                } else {
                    state::VANISHING
                };
                enter_state(world, actor, next);
            }
            turn_to_target(world, actor);
        }
        state::RESTING => {
            // Both of the original's branches go to the vanishing.
            if scene == Scene::NONE && count_down(world, actor, delta) {
                enter_state(world, actor, state::VANISHING);
            }
            turn_to_target(world, actor);
        }
        state::VANISHING => {
            set_timer(world, actor, timer_of(world, actor) + delta);
            if world.is_stopped(actor) {
                enter_state(world, actor, state::HIDDEN);
                set_alpha(world, actor, 0.0);
            } else {
                let time = world.animation_timer(actor);
                set_alpha(world, actor, remap_clamped(time, 0.66, 0.95, 255.0, 0.0));
                let (position, sound) = (position_of(world, actor), data(world).sounds.fade);
                world.play_one_shot_at(actor, Some(&position), sound, 0.19);
            }
            if world.animation_timer(actor) < 0.95 {
                swirl(world, actor);
            }
        }
        state::HIDDEN => {
            let timer = timer_of(world, actor) + delta;
            set_timer(world, actor, timer);
            if timer >= 1.0 {
                enter_state(world, actor, state::APPEARING);
            }
        }
        state::APPEARING => {
            set_timer(world, actor, timer_of(world, actor) + delta);
            if world.is_stopped(actor) {
                world.actors_mut().get_mut(actor).set_alpha_clamped(255);
                start_casting(world, actor, false);
            } else {
                let time = world.animation_timer(actor);
                set_alpha(world, actor, remap_clamped(time, 0.0, 0.8, 0.0, 255.0));
                if world.animation_timer(actor) < 0.75 {
                    swirl(world, actor);
                }
            }
        }
        state::PART_LOST => drop(world, actor, delta),
        _ => {}
    }
}

/// Counts the timer down; whether it had run out (below zero) instead.
fn count_down<W: MingyServices>(world: &mut W, actor: ActorIndex, delta: f32) -> bool {
    let timer = timer_of(world, actor);
    if timer >= 0.0 {
        set_timer(world, actor, timer - delta);
        return false;
    }
    true
}

/// The jump of a lost part: up and down to where it started; landed and stopped, the arena's
/// scene the first time, else the vanishing.
fn drop<W: MingyServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let jump = *local::<W, MingyLocal>(world, actor);
    let floor = jump.drop_to.y;
    if jump.vertical_speed > 0.0 || floor < position_of(world, actor).y {
        world.actors_mut().get_mut(actor).position.y += jump.vertical_speed * delta;
        local_mut::<W, MingyLocal>(world, actor).vertical_speed -= GRAVITY * delta;
    }
    let position = &mut world.actors_mut().get_mut(actor).position;
    if position.y < floor {
        position.y = floor;
    }
    if position.y == floor && world.is_stopped(actor) {
        let next = if world.replace_progress_flag(FIRST_PART_LOST, true) {
            state::VANISHING
        } else {
            state::ARENA_SCENE
        };
        enter_state(world, actor, next);
    }
}

/// The states of the defeat.
fn update_defeat<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let position = position_of(world, actor);
    let data = data(world);
    let (fade, explosion_loop, beaten_fades) = (
        data.sounds.fade,
        data.sounds.explosion_loop,
        data.times.beaten_fades.clone(),
    );
    match AnimationIndex(state_of(world, actor)) {
        state::ARENA_SCENE => {
            world.play_one_shot_at(actor, Some(&position), fade, 0.19);
        }
        state::BEATEN => {
            world.play_one_shot_at_any(actor, Some(&position), fade, &beaten_fades);
        }
        state::EXPLODING => {
            let scene = mingy(world, actor).scene;
            match scene {
                Scene::NONE => explode_away(world, actor, explosion_loop),
                Scene::ARENA_LOWERED if !world.progress_flag(ARENA_DOWN) => {
                    set_scene(world, actor, Scene::LEAVE);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// The explosion: a loop sound for a while, the blast at 0.6, sparks and a scorch while drawn,
/// the calm theme at 0.8, then the defeat once the animation and the timer are over.
fn explode_away<W: MingyServices>(world: &mut W, actor: ActorIndex, explosion_loop: SoundDesc) {
    let position = position_of(world, actor);
    let time = world.animation_timer(actor);
    if time > 0.25 && time < 0.6 {
        world.update_loop_sound(actor, &position, true, explosion_loop);
    }
    if world.has_passed(actor, 0.6) {
        world.explode(actor, Some(&position), ExploderOptions(0));
    }
    if drawn_this_frame(world, actor) {
        if world.animation_timer(actor) > 0.38 && world.frame_masked(1) != 0 {
            sparks(world, actor);
        }
        if world.has_passed(actor, 0.9) {
            scorch(world, actor);
        }
    }
    if world.has_passed(actor, 0.8) {
        world.set_theme_phase(THEME_CALM);
    }
    let delta = world.frame_delta();
    let timer = timer_of(world, actor) - delta;
    set_timer(world, actor, timer);
    if world.is_stopped(actor) && timer <= 0.0 {
        set_scene(world, actor, Scene::DEFEATED);
    }
}

/// The step sounds of the walking animations.
fn walk_sounds<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let position = position_of(world, actor);
    let data = data(world);
    let sounds = data.sounds;
    let times = data.times.clone();
    match world.animation_id(actor) {
        TURN_ANIMATION => {
            if steps_sound(world, actor) {
                world.play_one_shot_at_any(
                    actor,
                    Some(&position),
                    sounds.turn_step,
                    &times.turn_steps,
                );
            }
            world.play_one_shot_at(actor, Some(&position), sounds.whirr, 0.78);
        }
        WALK_ANIMATION => {
            world.play_one_shot_at_any(actor, Some(&position), sounds.walk_step, &times.walk_steps);
        }
        STOMP_ANIMATION if world.first_passed(actor, &times.stomp_steps).is_some() => {
            world.play_one_shot_at_any(
                actor,
                Some(&position),
                sounds.walk_step,
                &times.stomp_steps,
            );
        }
        _ => {}
    }
}

/// Releases the expression's block, if it has one.
#[doc(alias = "func_808023E8_chevilmumbo")]
pub fn on_remove<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    if world.has_expression_block(actor) {
        world.release_expression(actor, EXPRESSION_SLOT);
    }
}

/// The first update: at home; with the jiggy out (outside the cutscene and a replay) only the
/// map's intro text, and he is deleted. Else the spawn points, the scale, the parts, the
/// expression, the fight's flags and health, and the first state: the cutscene's, the retry's
/// at the arena, or the idle one.
#[doc(alias = "func_8080241C_chevilmumbo")]
pub fn first_update<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    fetch(world, actor);
    let cutscene = world.ending_cutscene_runs();
    world.actors_mut().get_mut(actor).position = data(world).home;
    if world.is_spawned(JIGGY) && !cutscene && !world.in_replay_mode() {
        world.show_map_intro_text(true);
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    let props = world.props_with_id(SPAWN_PROP, SPAWN_POINTS);
    let places: Vec<_> = props
        .iter()
        .map(|&prop| world.framework().props.node(prop).position)
        .collect();
    let state = mingy_mut(world, actor);
    state.spawn_count = places.len() as u8;
    for (point, place) in state.spawn_points.iter_mut().zip(&places) {
        short_to_float(point, place);
    }
    world.actors_mut().get_mut(actor).scale = SCALE;
    let parts = &mut mingy_mut(world, actor).parts;
    *parts = [PartShown::SHOWN; 10];
    parts[1] = PartShown::HIDDEN;
    world.acquire_expression(actor, EXPRESSION_SLOT, EXPRESSION_MODEL);
    if !cutscene {
        world.defer_message(actor, 0);
    }
    world.clear_progress_flag(ARENA_DOWN);
    world.clear_progress_flag(LINE_ENDED);
    let state = mingy_mut(world, actor);
    state.health = FULL_HEALTH;
    state.health_shown = false;
    let fought = world.progress_flag(FOUGHT_ONCE);
    set_retry_flag(world, actor, fought);
    if cutscene {
        enter_state(world, actor, state::IN_CUTSCENE);
        return;
    }
    if world.progress_flag(FOUGHT_ONCE) {
        reveal(world, actor);
        enter_state(world, actor, state::RETRY_WAIT);
        mingy_mut(world, actor).retry = true;
        world.actors_mut().get_mut(actor).position = data(world).arena_centre;
        return;
    }
    enter_state(world, actor, state::IDLE);
}

// ------------------------------------------------------------------ the messages

/// The messages: the player's arrival, a death in a replay, the party's defeat, the end of his
/// lines, the camera's shots, the shots that hit him, the spawns after the loop, the exploder's
/// set-up and the pre-draw. 0 for the others, 1 for these (the shot ends: 4 or 3).
#[doc(alias = "func_80802618_chevilmumbo")]
pub fn on_message<W: MingyServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    fetch(world, actor);
    match message {
        Message::PLAYER_NOTICE => set_scene(world, actor, Scene::INTRO),
        Message::PLAYER_DIED => {
            if !world.in_replay_mode() {
                return 0;
            }
            say(world, actor, DIALOG_REPLAY, 0);
        }
        Message::PARTY_DEFEATED => enter_state(world, actor, state::STOPPED),
        Message::DIALOG_ENDED => {
            dialog_ended(world, actor, (argument >> 16) as i16, argument as i16);
            set_talking(world, actor, false);
        }
        Message::SHOT_END => {
            return match argument {
                1 => {
                    frame_for_dialog(
                        world,
                        actor,
                        Shot {
                            shot: 3,
                            variant: 1,
                        },
                    );
                    SHOT_HANDLED
                }
                3 => {
                    end_camera(world, actor);
                    SHOT_HANDLED
                }
                0xF => {
                    set_scene(world, actor, Scene::EXPLOSION);
                    SHOT_HANDLED
                }
                9 => {
                    set_scene(world, actor, Scene::ARENA_LOWERED);
                    SHOT_HANDLED
                }
                _ => SHOT_NOT_MINE,
            };
        }
        Message::DIALOG_AIM_YOURSELF => {
            let (framing, position) = (data(world).dialog_framing, data(world).dialog_position);
            let scale = world.actors().get(actor).scale;
            world.set_shot_scaled(&framing, scale);
            if state_of(world, actor) < 5 {
                world.set_shot_position(&position);
            }
        }
        Message::DIALOG_FRAME_SHOT => {
            let shot = Shot {
                shot: argument & 0xFFFF,
                variant: (argument.cast_unsigned() >> 16).cast_signed(),
            };
            if world.dialog_camera_takes(shot) {
                frame_for_dialog(world, actor, shot);
            }
        }
        Message::SHOT => {
            let vulnerable = match AnimationIndex(state_of(world, actor)) {
                state::TURNING | state::CASTING | state::PAUSING | state::RESTING => true,
                state::VANISHING => world.animation_timer(actor) < 0.75,
                state::APPEARING => world.animation_timer(actor) > 0.25,
                _ => false,
            };
            if vulnerable {
                lose_part(world, actor);
            }
        }
        Message::AFTER_LOOP => spawn_helper(world, actor, argument),
        Message::EXPLODED => configure_exploder(world, actor),
        Message::PRE_DRAW => prepare_draw(world, actor),
        _ => return 0,
    }
    1
}

/// The end of one of his lines (`dialog`, with the player's `answer`).
fn dialog_ended<W: MingyServices>(world: &mut W, actor: ActorIndex, dialog: i16, answer: i16) {
    match dialog {
        DIALOG_UNMASKED => enter_state(world, actor, state::TRANSFORMING),
        DIALOG_RETRY => {
            mingy_mut(world, actor).health_shown = true;
            start_casting(world, actor, true);
            world.set_main_player_control_lock(ControlLock::NONE);
            world.set_theme_phase(THEME_FIGHT);
            force_player_camera(world, actor);
        }
        DIALOG_ARENA => {
            set_retry_flag(world, actor, true);
            mingy_mut(world, actor).health_shown = true;
            set_scene(world, actor, Scene::ARENA_RAISED);
        }
        DIALOG_BEATEN => {
            frame_for_dialog(
                world,
                actor,
                Shot {
                    shot: 2,
                    variant: 1,
                },
            );
            set_scene(world, actor, Scene::NONE);
            enter_state(world, actor, state::EXPLODING);
            start_node_shot(world, actor, 0x11, NODE_SHOT, None);
        }
        DIALOG_RETRY_LINE => {
            world.reset_main_camera();
            set_scene(world, actor, Scene::NONE);
            force_player_camera(world, actor);
        }
        DIALOG_ARENA_SCENE => {
            force_player_camera(world, actor);
            enter_state(world, actor, state::VANISHING);
        }
        DIALOG_REPLAY => {
            if answer == 1 {
                world.restart_replay_entry();
            } else {
                world.leave_replay_entry();
            }
        }
        _ => {}
    }
}

/// The spawns after the actor loop: the flash at him (while drawn), the spell at his hand (or
/// above him), the arena prop; each is his partner.
///
/// # Panics
///
/// "mingy jongo: flash spawn failed", "… spell spawn failed" or "… arena prop spawn failed"
/// when a spawn gives no actor: the original writes through the NULL (P1-11; a guard never hit
/// while the descriptors have the standard constructor).
fn spawn_helper<W: MingyServices>(world: &mut W, actor: ActorIndex, what: i32) {
    let marker = marker_of(world, actor);
    let spawned = match what {
        2 => {
            if !drawn_this_frame(world, actor) {
                return;
            }
            spawn_at_actor(world, MINGY_JONGO_FLASH, actor)
                .expect("mingy jongo: flash spawn failed")
        }
        1 => {
            let point = if drawn_this_frame(world, actor) {
                mingy(world, actor).hand
            } else {
                let mut above = position_of(world, actor);
                above.y += LOOK_RISE;
                above
            };
            spawn_at_point(world, MINGY_JONGO_SPELL, &point, 0)
                .expect("mingy jongo: spell spawn failed")
        }
        0 => {
            let point = data(world).arena_prop_point;
            spawn_at_point(world, MINGY_JONGO_ARENA_PROP, &point, 0)
                .expect("mingy jongo: arena prop spawn failed")
        }
        _ => return,
    };
    world.actors_mut().get_mut(spawned).partner = marker;
}

/// The exploder's set-up for the part lost last: which sections and bones fly, how, and the
/// sounds; the last part's blast hides him.
fn configure_exploder<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    let exploder = world.exploder_of_message();
    set_visible(world, actor, true);
    world.set_exploder_section(exploder, 0x15, 0);
    let last = mingy(world, actor).last_part.0;
    let bones = data(world).exploder_bones.get(usize::from(last)).cloned();
    let position = position_of(world, actor);
    match last {
        0..=6 => {
            let (section, shown, scale) = [
                (0xA, 3, 0.25),
                (0xB, 3, 0.25),
                (0xD, 3, 0.25),
                (0xC, 3, 0.25),
                (8, 5, 0.5),
                (8, 4, 0.5),
                (0xE, 3, 0.4),
            ][usize::from(last)];
            world.keep_exploder_bones(exploder, &bones.unwrap_or_default());
            world.set_exploder_section(exploder, section, shown);
            world.set_exploder_dust(exploder, DustKind(3), scale);
        }
        7 => {
            world.set_exploder_model(exploder, 0x697);
            world.keep_exploder_bones(exploder, &bones.unwrap_or_default());
            world.set_exploder_dust(exploder, DustKind(2), 0.4);
            world.set_exploder_speed(exploder, 600.0, 800.0);
            world.set_exploder_impact_sound(exploder, 7);
            world.set_exploder_max_bounces(exploder, 4);
            world.set_exploder_radius(exploder, 0x3C);
            world.play_packed_positional_sound(PART_SOUND, &position, BLAST_DISTANCES);
            mingy_mut(world, actor).last_part = LostPart(8);
        }
        8 => {
            world.play_packed_positional_sound(BLAST_SOUND, &position, BLAST_DISTANCES);
            for (section, shown) in [(0xA, 4), (0xB, 4), (0xD, 4), (0xC, 4), (8, 0), (0xE, 4)] {
                world.set_exploder_section(exploder, section, shown);
            }
            world.set_exploder_dust(exploder, DustKind(2), 0.35);
            world.keep_exploder_bones(exploder, &bones.unwrap_or_default());
            world.set_exploder_speed(exploder, 600.0, 800.0);
            let (delay, sound, pitch, volume, near, far) = DELAYED_BLAST;
            world.play_positional_sound_later(
                delay,
                DelayedSound {
                    sound,
                    pitch,
                    volume,
                    position,
                    near,
                    far,
                },
            );
            set_visible(world, actor, false);
        }
        _ => {}
    }
}

/// The pre-draw: the part selectors cleared and the standard pre-draw; the robot's peel frame
/// and ten parts, or the disguise's parts and staff.
fn prepare_draw<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    world.clear_part_selectors();
    world.standard_pre_draw(actor);
    let state = mingy(world, actor).clone();
    if revealed(world, actor) {
        let frame = peel_frame(world, actor) as i32;
        world.set_part_selector(0x21, frame + 1);
        for (selector, part) in [4, 0x14, 8, 0xA, 0xB, 0xD, 0xC, 0xE, 0x15, 0x11]
            .into_iter()
            .zip(state.parts)
        {
            world.set_part_selector(selector, i32::from(part.0));
        }
        world.set_part_selector(0x16, 1);
    } else {
        let disguise = i32::from(state.disguise_shown);
        world.set_part_selector(5, disguise);
        world.set_part_selector(6, disguise);
        world.set_part_selector(4, i32::from(state.staff_glow));
    }
}

// ------------------------------------------------------------------ the descriptor

fn spawn_at_actor<W: ActorWorld>(
    world: &mut W,
    id: bt_game_core::actors::framework::kind::ActorId,
    actor: ActorIndex,
) -> Option<ActorIndex> {
    bt_game_core::actors::framework::spawn::spawn_at_actor(world, id, actor)
}

fn spawn_at_point<W: ActorWorld>(
    world: &mut W,
    id: bt_game_core::actors::framework::kind::ActorId,
    point: &Vec3,
    yaw: i32,
) -> Option<ActorIndex> {
    bt_game_core::actors::framework::spawn::spawn_at_point(world, id, point, yaw)
}

/// The descriptor's draw: the draw that sets itself up by message (`func_801018A4`).
fn draw_hook<W: MingyServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.draw_with_message_setup(actor, list);
}

/// The descriptor's second update: the path follower (`func_80105834`).
fn follow_path_hook<W: MingyServices>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The descriptor's hooks: the update, the path follower, the draw by message, the removal, the
/// damageable handlers, the first update and the message hook; block 0 is the boss's state.
pub fn info<W: MingyWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: MINGY_JONGO,
        update: Some(update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(draw_hook::<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(bt_game_core::actors::framework::markers::HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        data_blocks: [Some(mingy_block), None],
        ..ActorInfo::default()
    }
}

/// The registry's entry of the boss: the descriptor and the hooks.
#[doc(alias = "chevilmumbo_entrypoint_0")]
pub fn entry<W: MingyWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}
