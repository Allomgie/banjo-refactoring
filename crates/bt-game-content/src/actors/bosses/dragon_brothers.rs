//! The dragon brothers of Hailfire Peaks (TU `ch/dragonbrothers.c`, overlay `chdragonbrothers`, the
//! 31 functions of the dragon itself; its [pods](arena_pod), [fireballs](fireball),
//! [egg shots](egg_shot) and [`platform`] are the family's other modules). One kind (actor 0x377)
//! is both brothers: the map makes it Chilly Willy, the ice dragon, or Chilli Billi, the fire
//! dragon, and `Brother` holds what differs between them.
//!
//! The dragon waits until the player enters the arena, talks, and fights in rounds: it spits
//! volleys of fireballs while its pods throw the player's eggs back at it, and after three volleys,
//! or when it was hit often enough, it sweeps the arena with its breath. The second brother to be
//! fought is the harder one. The kind's state is its animation entry ([`states`]); what is being
//! said or shown meanwhile is the [`TalkStep`].
//!
//! | Original | Rust |
//! |---|---|
//! | `chdragonbrothers_entrypoint_0` | [`dragon_info`] (with the registration [`dragon_kinds`]) |
//! | `func_80800000_chdragonbrothers` | [`command_pods`] |
//! | `func_80800070_chdragonbrothers` | [`first_update`] |
//! | `func_808003D8_chdragonbrothers` | [`on_remove`] |
//! | `func_808003F8_chdragonbrothers` | [`pods_open`] |
//! | `func_80800438_chdragonbrothers` | [`leave_pod_camera`] |
//! | `func_808004A4_chdragonbrothers` | [`return_camera`] |
//! | `func_808005A4_chdragonbrothers` | [`camera_preset`] |
//! | `func_8080063C_chdragonbrothers` | [`camera_lead`] |
//! | `func_808006C8_chdragonbrothers` | [`update_pod_camera`] |
//! | `func_808008C8_chdragonbrothers` | [`start_pod_camera`] |
//! | `func_8080098C_chdragonbrothers` | [`speaker_shot`] |
//! | `func_80800A80_chdragonbrothers` | [`pod_shot`] |
//! | `func_80800B34_chdragonbrothers` | [`end_shot`] |
//! | `func_80800B9C_chdragonbrothers` | [`set_player_locked`] |
//! | `func_80800C08_chdragonbrothers` | [`breath_effects`] |
//! | `func_80800D20_chdragonbrothers` | [`say`] |
//! | `func_80800D98_chdragonbrothers` | [`start_talk_step`] |
//! | `func_8080110C_chdragonbrothers` | [`is_clear_yaw`] |
//! | `func_808011C0_chdragonbrothers` | [`aim_yaw`] |
//! | `func_808012B4_chdragonbrothers` | [`set_state`] |
//! | `func_8080183C_chdragonbrothers` | [`start_volley`] |
//! | `func_808018BC_chdragonbrothers` | [`start_sweep`] |
//! | `func_80801924_chdragonbrothers` | [`egg_hit`] |
//! | `func_80801A4C_chdragonbrothers` | [`turn_by`] |
//! | `func_80801C44_chdragonbrothers` | [`face_player`] |
//! | `func_80801CEC_chdragonbrothers` | [`sweep_turn`] |
//! | `func_80801D40_chdragonbrothers` | [`on_message`] |
//! | `func_80802534_chdragonbrothers` | [`player_can_talk`] |
//! | `func_80802574_chdragonbrothers` | [`update`] |
//! | `func_808034DC_chdragonbrothers` | [`draw`] |
//!
//! # Equivalence decisions
//!
//! - **The kind's words** are views of the actor's own fields: the harder fight is the lifecycle's
//!   bit 19 (`is_hard`), the brother the presentation's bit 8 ([`is_ice`]), the shots left in a
//!   volley the presentation's `kind_index`, the hits since the dragon was struck down the ids'
//!   `kind_value`, and the running pod camera the behaviour's bit 29. `target_pitch` (+0x50) is the
//!   speed of the turn and `target_yaw` (+0x54) the yaw the sweep turns to.
//! - **\[O5\] Arguments nobody reads** are dropped: the fourth of `is_clear_yaw` and the actor of
//!   `player_can_talk`. `update_pod_camera` does not fetch the player's position, which the
//!   original never uses.
//! - **\[O6\] Results.** `camera_preset` returns the preset the original writes through a pointer.
//! - **\[A\] Guards that are never hit.** A camera preset above 2, a pod above 3, a target player
//!   without a camera, and a fireball that could not be spawned (the original writes through the
//!   null pointer) stop the port.
//! - **\[A\] A bone that was not drawn** leaves the original's point unwritten. The breath then has
//!   no effects, and the roar sounds from the dragon's position; both ask only for a drawn dragon.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindBlock, KindEntry, KindState, block, block_mut, local_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::{
    angle_difference_magnitude, signed_angle_difference, yaw_between_points, yaw_of_xz_vector,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::spatial::look_rotation;
use bt_core::math::vec3::{
    Vec3, add_assign, add_assign_xz_direction, length_squared_xz, rotate_y, scale_assign,
    set_direction, set_xz_direction, set_xz_direction_keep_y,
};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::{HandlersRef, MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::actors::player::{
    AnchorId, ControlLock, InterruptId, InterruptReply, PlayerSlot, TransformationId,
    TransformationMask,
};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::CameraRef;
use bt_game_core::subsystems::camera::pod::{CameraStep, PodCameraKind, PodFlags, PodOwner};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::dialog::DialogHook;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_game_core::world::manager::MapId;
use bt_input::controller::Button;
use bt_render::gfx::display_list::DisplayList;

pub mod arena_pod;
pub mod egg_shot;
pub mod fireball;
pub mod platform;
pub mod shared;

/// The overlay `chdragonbrothers`' place in the overlay table.
pub const OVERLAY: u16 = 470;
/// Where the descriptor lies: `D_808056A8_chdragonbrothers`.
pub const DRAGON_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_56A8);
/// The actor id the dragon is registered under.
pub const DRAGON: ActorId = ActorId(0x377);
/// The actor id of the fireball it spits.
pub const FIREBALL: ActorId = ActorId(0x379);

/// The messages of the family that the catalogue does not have.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// An egg that a pod threw back has reached the dragon; the argument is the egg shot's marker.
    pub const EGG_HIT: Message = Message(0x54);
}

/// The states of the dragon: the animation entries of its table.
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Shown by the ending cutscene.
    pub const CUTSCENE: AnimationIndex = AnimationIndex(1);
    /// Gone, once it has flown away.
    pub const GONE: AnimationIndex = AnimationIndex(2);
    /// Hidden, until the player comes for the first time.
    pub const HIDDEN: AnimationIndex = AnimationIndex(3);
    /// Hidden, and the player has met it before.
    pub const HIDDEN_AGAIN: AnimationIndex = AnimationIndex(4);
    /// Rising out of the arena's middle.
    pub const RISE: AnimationIndex = AnimationIndex(5);
    /// Roaring, and talking.
    pub const ROAR: AnimationIndex = AnimationIndex(6);
    /// Turning to the player before a volley.
    pub const TURN: AnimationIndex = AnimationIndex(7);
    /// Spitting a fireball.
    pub const SPIT: AnimationIndex = AnimationIndex(8);
    /// Between two fireballs of a volley.
    pub const BETWEEN_SHOTS: AnimationIndex = AnimationIndex(9);
    /// Between two volleys.
    pub const BETWEEN_VOLLEYS: AnimationIndex = AnimationIndex(10);
    /// Struck by the first egg.
    pub const STRUCK: AnimationIndex = AnimationIndex(11);
    /// Struck again while it is dazed.
    pub const STRUCK_AGAIN: AnimationIndex = AnimationIndex(12);
    /// Dazed after a hit.
    pub const DAZED: AnimationIndex = AnimationIndex(13);
    /// Turning to where the sweep begins.
    pub const PREPARE_SWEEP: AnimationIndex = AnimationIndex(14);
    /// Talking before its first sweep.
    pub const THREATEN: AnimationIndex = AnimationIndex(15);
    /// Drawing breath.
    pub const INHALE: AnimationIndex = AnimationIndex(16);
    /// Sweeping the arena with its breath.
    pub const SWEEP: AnimationIndex = AnimationIndex(17);
    /// The end of the sweep.
    pub const SWEEP_END: AnimationIndex = AnimationIndex(18);
    /// Beaten: falling onto the arena's edge.
    pub const FALL: AnimationIndex = AnimationIndex(19);
    /// Lying down.
    pub const LIE_DOWN: AnimationIndex = AnimationIndex(20);
    /// Lying, and talking.
    pub const LIE: AnimationIndex = AnimationIndex(21);
    /// Taking off.
    pub const TAKE_OFF: AnimationIndex = AnimationIndex(22);
    /// Flying away.
    pub const FLY_AWAY: AnimationIndex = AnimationIndex(23);
}

use states::*;

/// The map of the fire dragon's arena.
const FIRE_ARENA: MapId = MapId(0x12B);

/// The flag that is set when the ice dragon was the last to be beaten: its arena has the jiggy.
const JIGGY_AT_ICE: GameFlag = GameFlag(0x1D2);
/// The flags of the beaten brothers.
const ICE_BEATEN: GameFlag = GameFlag(0x1D5);
const FIRE_BEATEN: GameFlag = GameFlag(0x1D6);
/// The flags of the brothers the player has met.
const ICE_MET: GameFlag = GameFlag(0x1D3);
const FIRE_MET: GameFlag = GameFlag(0x1D4);

/// What differs between the two brothers.
#[derive(Debug, PartialEq)]
struct Brother {
    /// Set when this brother is beaten.
    beaten: GameFlag,
    /// Set when the other one is.
    other_beaten: GameFlag,
    /// Set when the player has met this brother.
    met: GameFlag,
    /// Set when the player has met the other one.
    other_met: GameFlag,
    /// Set when the player has seen its sweep.
    sweep_seen: GameFlag,
    /// Set when the player has hit it.
    struck: GameFlag,
    /// Set when it has mocked an egg that does not hurt it.
    wrong_egg_mocked: GameFlag,
    /// The egg that hurts it: the other brother's element.
    weakness: u32,
    /// The dragon's expression and the portrait of its dialogs.
    speaker: i16,
    /// The dragon's entry in the front end's replay menu.
    frontend_entry: i32,
    /// The line of its name in the intro texts.
    name: i16,
    /// The counter that shows its health.
    counter: HudItem,
    /// The phase of the music's theme for its fight.
    fight_theme: u32,
    /// The greetings: the first one, the first one after the other brother was met or beaten, and
    /// the later ones.
    greeting: i32,
    greeting_after_other_met: i32,
    greeting_after_other_beaten: i32,
    greeting_again: i32,
    /// The words of the beaten dragon, when it is the first brother to fall and when it is the last.
    first_defeat: i32,
    last_defeat: i32,
    /// The words before the first sweep, after the first hit, for a wrong egg, and on leaving.
    sweep_threat: i32,
    struck_words: i32,
    wrong_egg_words: i32,
    farewell: i32,
}

/// Chilly Willy.
static ICE: Brother = Brother {
    beaten: ICE_BEATEN,
    other_beaten: FIRE_BEATEN,
    met: ICE_MET,
    other_met: FIRE_MET,
    sweep_seen: GameFlag(0x404),
    struck: GameFlag(0x406),
    wrong_egg_mocked: GameFlag(0x1D7),
    weakness: 2,
    speaker: 0x75,
    frontend_entry: 0x29,
    name: 9,
    counter: HudItem(0xF9),
    fight_theme: 8,
    greeting: 0x1296,
    greeting_after_other_met: 0x129A,
    greeting_after_other_beaten: 0x129C,
    greeting_again: 0x1298,
    first_defeat: 0x12A1,
    last_defeat: 0x12A3,
    sweep_threat: 0x12A5,
    struck_words: 0x12AE,
    wrong_egg_words: 0x129E,
    farewell: 0x12CA,
};

/// Chilli Billi.
static FIRE: Brother = Brother {
    beaten: FIRE_BEATEN,
    other_beaten: ICE_BEATEN,
    met: FIRE_MET,
    other_met: ICE_MET,
    sweep_seen: GameFlag(0x405),
    struck: GameFlag(0x407),
    wrong_egg_mocked: GameFlag(0x1D8),
    weakness: 3,
    speaker: 0x76,
    frontend_entry: 0x2A,
    name: 10,
    counter: HudItem(0xFA),
    fight_theme: 9,
    greeting: 0x1297,
    greeting_after_other_met: 0x129B,
    greeting_after_other_beaten: 0x129D,
    greeting_again: 0x1299,
    first_defeat: 0x12A2,
    last_defeat: 0x12A4,
    sweep_threat: 0x12A6,
    struck_words: 0x12AF,
    wrong_egg_words: 0x129F,
    farewell: 0x12CB,
};

/// The two brothers' replay is over (the replay's own text; its second answer starts it again).
const REPLAY_OVER_TEXT: i32 = 0xCEB;
/// The options of the dialogs the dragon speaks, and what each adds to its own.
const SPOKEN: u32 = 1;
const REPLAY_OVER_OPTIONS: u32 = 0x40;
const DIALOG_OPTIONS: u32 = 6;

/// The dragon's jiggy, and the modes it is spawned in.
const JIGGY: CollectibleRef = CollectibleRef::new(0x3D, CollectibleCategory::JIGGIES);
const JIGGY_AT_REST: u32 = 0;
const JIGGY_HELD: u32 = 1;

/// The model of the ice dragon (the actor's own is the fire dragon's).
const ICE_MODEL: u16 = 0x7FD;
/// The first placement value of the dragon.
const FIRST_PLACEMENT: u32 = 0x32;
/// The dragon's data block and the slot of its expression block.
const DRAGON_BLOCK: usize = 0;
const EXPRESSION: usize = 1;
/// The point of the drawn model at its mouth.
const MOUTH: i32 = 4;
/// The model parts that show the spread wings.
const WING_PARTS: [i32; 3] = [3, 4, 5];

/// The health of a fight and of the harder one.
const HEALTH: i32 = 6;
const HARD_HEALTH: i32 = 12;
/// The fireballs of a volley, and the volleys after which the dragon sweeps.
const VOLLEY_SHOTS: u32 = 3;
const VOLLEYS: i8 = 3;
/// The eggs that close a pod.
const POD_HITS: u8 = 3;
/// `last_egg_type` before an egg has hit, and once the dragon's words were cut short for one.
const NO_EGG: u8 = 8;
const EGG_NOTICED: u8 = 10;

/// The strings of the intro texts, and the timing of the dragon's name.
const INTRO_STRINGS: u16 = 0x18B9;
const NAME_TIMING: u8 = 1;
/// The phases of the music's theme: silence and the dragon's entrance.
const THEME_OFF: u32 = 0;
const THEME_ENTRANCE: u32 = 1;

/// The owner of the pod camera, and the flags the dragon enters it with to follow the player.
const POD_OWNER: PodOwner = PodOwner(3);
const FOLLOW_FLAGS: PodFlags = PodFlags(PodFlags::NO_SKIP.0 | PodFlags::NO_LETTERBOX.0);
/// The flags of the shots: plain, held at its end, and with the player frozen.
const PLAIN_SHOT: PodFlags = PodFlags::SMOOTH_LOOK_AT;
const HELD_SHOT: PodFlags = PodFlags(PLAIN_SHOT.0 | PodFlags::HOLD_AT_END.0);
const FROZEN_SHOT: PodFlags = PodFlags(HELD_SHOT.0 | PodFlags::FREEZE_PLAYER.0);

/// The first nodes of the shots of the arena's node camera.
mod shots {
    pub const RISE: i32 = 0;
    pub const PLATFORM_RISES: i32 = 2;
    pub const ROAR: i32 = 5;
    pub const FALL: i32 = 9;
    pub const THREATEN: i32 = 0xC;
    pub const PLATFORM_SINKS: i32 = 0x14;
    pub const JIGGY: i32 = 0x16;
    pub const TAKE_OFF: i32 = 0x18;
    pub const FLY_AWAY: i32 = 0x1A;
    pub const STRUCK: i32 = 0x1D;
}

/// The shot of the dialog camera on the speaking dragon and its variant.
const SPEAKER_SHOT: (i32, i32) = (2, 1);

/// The pod camera's presets.
const CAMERA_PRESETS: [CameraPreset; 3] = [
    CameraPreset {
        distance: 5500.0,
        pitch: -10.0,
        height: 1200.0,
    },
    CameraPreset {
        distance: 4750.0,
        pitch: -5.0,
        height: 650.0,
    },
    CameraPreset {
        distance: 4000.0,
        pitch: 0.0,
        height: 300.0,
    },
];
/// The sounds of the C button: a preset closer to the dragon, and back to the farthest.
const ZOOM_SOUND: i32 = 0x488;
const ZOOM_BACK_SOUND: i32 = 0x487;
const ZOOM_VOLUME: i32 = 12000;

/// The interrupt that throws back a player who touches the dragon.
const KNOCK_BACK: InterruptId = InterruptId(0x51);

/// The camera's shape on the pod camera's circle around the arena.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraPreset {
    /// How far from the arena's middle.
    pub distance: f32,
    /// How far it looks up, in degrees.
    pub pitch: f32,
    /// How high above the arena.
    pub height: f32,
}

impl CameraPreset {
    /// Moves every value by a part of its way to `target`'s; the part is `delta * rate`.
    fn ease_to(&mut self, target: &CameraPreset, delta: f32, rate: f32) {
        let ease = |value: &mut f32, target: f32| *value += (target - *value) * delta * rate;
        ease(&mut self.distance, target.distance);
        ease(&mut self.pitch, target.pitch);
        ease(&mut self.height, target.height);
    }
}

/// What the dragon tells one of its pods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PodCommand(pub u8);

impl PodCommand {
    pub const LOWERED: Self = Self(0);
    pub const RAISED: Self = Self(1);
    /// Closed for the rest of the fight.
    pub const HIDDEN: Self = Self(2);
}

/// What the dragon tells the platform, and what the platform answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformCommand(pub u8);

impl PlatformCommand {
    pub const LOWERED: Self = Self(0);
    pub const LOWER: Self = Self(1);
    pub const RAISED: Self = Self(2);
    pub const RAISE: Self = Self(3);
}

/// Which camera shows a scene of the dragon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CameraMode(pub u8);

impl CameraMode {
    /// None: the camera is the player's or follows the player on the pod camera.
    pub const FREE: Self = Self(0);
    /// A shot of the arena's node camera.
    pub const NODES: Self = Self(1);
    /// The dialog camera on the speaking dragon.
    pub const SPEAKER: Self = Self(2);
}

/// What the dragon says or shows beside its state. The steps from [`TalkStep::SWEEP_FORTH`] on
/// are the four quarters of a swing of the sweep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TalkStep(pub i32);

impl TalkStep {
    pub const NONE: Self = Self(0);
    pub const GREETING: Self = Self(1);
    /// No step of the dragon starts it.
    pub const UNUSED_2: Self = Self(2);
    pub const DEFEAT: Self = Self(3);
    /// Waiting for the player: the step before the first talk.
    pub const WAITING: Self = Self(4);
    pub const PLATFORM_RISES: Self = Self(5);
    pub const SWEEP_THREAT: Self = Self(6);
    pub const FAREWELL: Self = Self(7);
    pub const PLATFORM_SINKS: Self = Self(8);
    pub const PLATFORM_SUNK: Self = Self(9);
    pub const FALLING: Self = Self(10);
    /// A pause of three seconds; no step of the dragon starts it.
    pub const PAUSE: Self = Self(11);
    pub const STRUCK_SHOT: Self = Self(12);
    pub const STRUCK_WORDS: Self = Self(13);
    /// Speeding up while the yaw falls.
    pub const SWEEP_FORTH: Self = Self(14);
    /// Slowing down while the yaw falls.
    pub const SWEEP_FORTH_END: Self = Self(15);
    /// Speeding up while the yaw rises.
    pub const SWEEP_BACK: Self = Self(16);
    /// Slowing down while the yaw rises.
    pub const SWEEP_BACK_END: Self = Self(17);
}

/// The dragon's data block 0 (0x68 bytes); its pods, platform, fireballs and egg shots read and
/// write it too. The fields stand in the original's order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dragon {
    /// What each pod shall do.
    pub pod_commands: [PodCommand; 4],
    /// The eggs each pod has thrown at the dragon.
    pub pod_hits: [u8; 4],
    /// The egg shots on their way to the dragon from each pod.
    pub eggs_at_pod: [i8; 4],
    pub health: i32,
    pub talk_step: TalkStep,
    /// The hits since the last sweep.
    pub hits_this_round: i32,
    /// The direction the player stands in.
    pub player_yaw: f32,
    /// The direction the dragon turns to: ahead of a running player.
    pub aim_yaw: f32,
    /// The player it fights; no player's slot before the first talk.
    pub target_player: PlayerSlot,
    /// The pod camera, easing to its preset.
    pub camera: CameraPreset,
    pub camera_target: CameraPreset,
    pub previous_target_yaw: f32,
    pub camera_yaw: f32,
    pub camera_yaw_velocity: f32,
    /// Cleared with the pod camera and never read.
    pub unused_48: f32,
    /// Whether it draws or spits the breath of a sweep.
    pub is_sweeping: bool,
    /// The place of the pod camera's preset in the table.
    pub camera_preset: u8,
    pub platform_command: PlatformCommand,
    pub shows_health: bool,
    /// Whether the dragon itself speaks, so that its expression follows the dialog.
    pub is_speaking: bool,
    /// The turns of the current sweep.
    pub sweep_count: u8,
    /// The type of the egg that was shot last (`NO_EGG`, `EGG_NOTICED`).
    pub last_egg_type: u8,
    /// Whether it was struck in this fight.
    pub was_struck: bool,
    /// The volleys since the last sweep.
    pub volleys: i8,
    pub camera_mode: CameraMode,
    /// The player's eggs that are still flying.
    pub eggs_in_flight: i8,
    pub player_in_arena: bool,
    /// Whether the pod camera follows the player (it leaves the clockwork Kazooie alone).
    pub camera_follows: bool,
    pub player_died: bool,
    pub player_locked: bool,
}

impl KindState for Dragon {}

/// The dragon's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragonLocal {
    /// The direction the player stood in a frame ago.
    pub previous_player_yaw: f32,
    /// Cleared when a sweep begins and never read.
    pub unused_1: f32,
    pub player_yaw: f32,
    /// The speed of the sweep, and the one it swings up to, in degrees per second.
    pub sweep_speed: f32,
    pub unused_4: [f32; 3],
    pub top_sweep_speed: f32,
}

impl KindState for DragonLocal {}

/// The ROM content of the family.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragonBrothersContent {
    pub dragon: DragonData,
    pub arena_pod: arena_pod::ArenaPodData,
    pub fireball: fireball::FireballData,
    pub egg_shot: egg_shot::EggShotData,
    pub platform: platform::PlatformData,
    /// The loop of a pod or the platform on its way (`D_808053A0`).
    pub move_sound: SoundDesc,
}

/// The dragon's ROM content (`D_808053B0_chdragonbrothers` to `D_80805694_chdragonbrothers`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragonData {
    /// The beaten dragon cries out (`D_808053B0`) and hits the ground (`D_80805410`).
    pub fall_sound: SoundDesc,
    pub impact_sound: SoundDesc,
    /// The roar (`D_808053C8`), and the fireball it spits (`D_808053E0`).
    pub roar_sound: SoundDesc,
    pub spit_sound: SoundDesc,
    /// The beat of its wings (`D_80805424`).
    pub wing_sound: SoundDesc,
    /// It is struck (`D_80805558`).
    pub struck_sound: SoundDesc,
    /// Where the jiggy lies when the arena is entered again (`D_80805570`).
    pub jiggy_at_rest: Vec3,
    /// Where the dragon leaves the jiggy (`D_80805614`).
    pub jiggy_point: Vec3,
    /// The middle of the pod camera's circle (`D_8080557C`).
    pub arena_middle: Vec3,
    /// The last breath of the fire dragon (`D_80805588`) with its loop (`D_808055C0`), and the ice
    /// dragon's (`D_808055DC`).
    pub fire_breath: ParticleScriptRef,
    pub fire_breath_sound: SoundDesc,
    pub ice_breath: ParticleScriptRef,
    /// The loop of the sweep's breath (`D_80805678`).
    pub sweep_sound: SoundDesc,
    /// Where a fireball starts, before the dragon's turn (`D_80805608`).
    pub fireball_offset: Vec3,
    /// The dialog camera's framings of the threatening (`D_80805620`), the falling (`D_80805630`)
    /// and the otherwise speaking dragon (`D_80805640`).
    pub threat_framing: [f32; 4],
    pub fall_framing: [f32; 4],
    pub framing: [f32; 4],
    /// Where the player is awaited, the first time (`D_80805650`) and later (`D_8080565C`).
    pub entrance: Vec3,
    pub entrance_again: Vec3,
    /// The animation times of the roars (`D_80805668`) and of the wings' beats (`D_80805694`).
    pub roar_times: [f32; 3],
    pub wing_times: [f32; 4],
}

/// What the dragon asks of the world besides the actors and the content: one method per original
/// callee whose port item's bound lies outside `ActorWorld` (rule 19a).
pub trait DragonBrothersServices: ActorWorld + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA9E4`: stores a progress flag; whether it was set (`Progress::replace`; bound
    /// `ProgressWorld`).
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
    /// `func_800EA05C`: the map the world is in (`Manager::current_map`; bound `ManagerWorld`).
    fn current_map(&mut self) -> MapId;
    /// `func_800D8FF8`: the frame's time in seconds (`FrameTime::delta`; bound `EngineWorld`).
    fn frame_delta(&mut self) -> f32;
    /// `func_8001210C`: the frame counter's bits under a mask (`FrameCounter::masked`; bound
    /// `EngineWorld`).
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_800DC298`: a random choice (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;
    /// `func_80016B30`: the frames a button has been held (`Controller::hold_frames`; bound
    /// `EngineWorld`).
    fn hold_frames(&mut self, pad: usize, button: Button) -> i32;
    /// `func_80016B54`: the frames a shoulder button has been held
    /// (`Controller::shoulder_button_hold_frames`; bound `EngineWorld`).
    fn shoulder_button_hold_frames(&mut self, pad: usize, shoulder: usize) -> i32;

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
    /// `func_800D0A9C`: whether a collectible is spawned (`registry::is_spawned`; bound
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

    /// `func_800C05B8`: starts a dialog without a choice (`dialog::start_dialog_without_choice`;
    /// bound `DialogState + DialogWorld`).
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
    /// `func_800C067C`: ends the dialog if it is the one running (`dialog::end_dialog_if`; bound
    /// `DialogState + DialogWorld`).
    fn end_dialog_if(&mut self, id: i32) -> bool;
    /// `_gcdialogcamera_entrypoint_3`: a shot from a framing (`dialog::camera::set_shot_scaled`;
    /// bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
    /// `_gcdialogcamera_entrypoint_4`: where the shot looks (`dialog::camera::set_shot_position`;
    /// bound `DialogCameraBounds`).
    fn set_shot_position(&mut self, position: &Vec3);
    /// `_gcdialogcamera_entrypoint_6`: turns the dialog camera to an actor
    /// (`dialog::camera::aim_at`; bound `DialogCameraBounds`).
    fn aim_dialog_camera_at(&mut self, actor: MarkerId);
    /// `_gcdialogcamera_entrypoint_8`: puts the dialog camera at the player
    /// (`dialog::camera::place_at_player`; bound `DialogCameraBounds`).
    fn place_dialog_camera_at_player(&mut self);

    /// `func_800F5EF8`: a player's camera (`player_control::player_camera`; bound `CameraState`).
    fn player_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `_ncpod_entrypoint_16`: the pod takes a camera for an actor (`pod::enter_pod`; bound
    /// `PodWorld`).
    fn enter_pod(
        &mut self,
        camera: CameraRef,
        target: Option<MarkerId>,
        owner: PodOwner,
        flags: PodFlags,
    ) -> bool;
    /// `_ncpod_entrypoint_17`: the pod lets a camera go (`pod::leave_pod`; bound `PodWorld`).
    fn leave_pod(&mut self, camera: CameraRef, keep_view: bool) -> CameraStep;
    /// `func_80110024` with `_ncpod_entrypoint_8`: sets the pose of a camera's pod
    /// (`Pod::set_pose` of `pod::pod_mut`; bound `CameraState`).
    fn set_pod_pose(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    /// `func_80110024` with `_ncpod_entrypoint_12`: sets the kind of a camera's pod
    /// (`pod::set_pod_camera_kind`; bound `PodWorld`).
    fn set_pod_camera_kind(&mut self, camera: CameraRef, kind: PodCameraKind);
    /// `_ncpod_entrypoint_20`: starts a shot of the node camera (`pod::start_node_camera`; bound
    /// `PodWorld`).
    fn start_node_camera(
        &mut self,
        camera: CameraRef,
        track: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> CameraStep;
    /// `_ncpod_entrypoint_21`: a shot of the dialog camera (`pod::set_dialog_shot`; bound
    /// `PodWorld`).
    fn set_dialog_shot(&mut self, camera: CameraRef, shot: i32, variant: i32);
    /// `func_80110024` with `_ncpod_entrypoint_25`: the side of the dialog camera
    /// (`pod::set_dialog_side`; bound `PodWorld`).
    fn set_dialog_side(&mut self, camera: CameraRef, side: i32);
    /// `func_800A5144`: updates the main camera at once (`facades::update_main_camera_now`; bound
    /// `CameraState + CameraWorld + ViewWorld + PlayerWorld + MovementWorld + PartyWorld +
    /// OcclusionWorld + EngineWorld + SceneWorld + GeometryWorld + UnderwaterWorld`).
    fn update_main_camera_now(&mut self);
    /// `func_800A51C0`: resets the main camera (`facades::reset_main_camera`; bound
    /// `CameraWorld + PlayerWorld + PartyWorld`).
    fn reset_main_camera(&mut self);
    /// `func_800A5240`: moves the main camera (`facades::set_main_dynamic_position`; bound
    /// `CameraWorld + PlayerWorld + PartyWorld`).
    fn set_main_dynamic_position(&mut self, position: &Vec3);
    /// `func_800A526C`: turns the main camera (`facades::set_main_dynamic_rotation`; bound
    /// `CameraWorld + PlayerWorld + PartyWorld`).
    fn set_main_dynamic_rotation(&mut self, rotation: &Vec3);
    /// `func_800E1610`: shakes the camera from a point (`shakes::start_shake_at`; bound
    /// `CameraState + EngineWorld`).
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;

    /// `_plsu_entrypoint_1`: the slot of a transformation's player (`Roster::slot_of`; bound
    /// `PartyWorld`).
    fn slot_of(&mut self, who: TransformationId) -> PlayerSlot;
    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5A00`: where a player is (`Player::position`; bound `PlayersState`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5A2C`: where a point of a player is (`queries::anchor_position`; bound
    /// `PlayersState + PlayerStatesWorld + AppearanceWorld`).
    fn anchor_position(&mut self, player: PlayerSlot, anchor: AnchorId) -> Vec3;
    /// `func_800F6438`: whether a player is present (`queries::is_present`; bound `PlayersState`).
    fn is_present(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F6AA4`: whether a player climbs (`state::in_climb_state`; bound `PlayersState`).
    fn in_climb_state(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6478`: whether enemies notice a player (`queries::is_noticeable`; bound
    /// `PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld`).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7B9C`: interrupts a player's state (`state_machine::send_interrupt`; bound
    /// `PlayersState + StateTableWorld`).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_8008FFBC`: the main player's velocity (`main_player_velocity`; bound `PlayersState`).
    fn main_player_velocity(&mut self) -> Vec3;
    /// `func_80090178`: whether the main player has one of the transformations
    /// (`main_player_has_transformation_in`; bound `PlayersState`).
    fn main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool;
    /// `func_80090248`: whether the main player stands firmly (`main_player_stable`; bound
    /// `PlayersState`).
    fn main_player_stable(&mut self) -> bool;
    /// `func_8008FA2C`: whether the main player can talk in one of the transformations
    /// (`main_player_can_talk`; bound `PartyWorld + PlayerWorld`).
    fn main_player_can_talk(&mut self, transformations: TransformationMask, classes: u32) -> bool;
    /// `func_80090708`: locks or frees the main player's control
    /// (`set_main_player_control_lock`; bound `PartyWorld + PlayerWorld`).
    fn set_main_player_control_lock(&mut self, lock: ControlLock);
    /// `func_80090734`: locks the main player's control, turned to a point
    /// (`main_player_set_control_lock_at`; bound `PartyWorld + PlayerWorld`).
    fn main_player_set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>);

    /// `func_801032B0`: gives an actor a model and keeps its animation
    /// (`model::set_model_keeping_animation`; bound `ResourceWorld`).
    fn set_model_keeping_animation(&mut self, actor: ActorIndex, model: u16, animation: u16)
    -> u16;
    /// `func_80102424`: plays an entry of the kind's animations, which becomes the actor's state
    /// (`playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101DDC`: whether the actor's animation has ended (`playback::is_stopped`; bound
    /// `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the animation has just passed a time (`playback::has_passed`;
    /// bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101E4C`: the first of the times the animation has just passed
    /// (`playback::first_passed`; bound `AnimationWorld`).
    fn first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>;
    /// `func_80101F24`: the animation's time, 0 to 1 (`playback::timer`; bound `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101EE4`: sets the animation's time (`playback::set_timer`; bound `AnimationWorld`).
    fn set_animation_timer(&mut self, actor: ActorIndex, timer: f32);
    /// `_subaddieskeleton_entrypoint_2`: a point of the drawn model (`kit::skeleton::drawn_point`;
    /// bound `ActorWorld + EngineWorld`).
    fn drawn_point(&mut self, marker: MarkerId, point: i32) -> Option<Vec3>;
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
    /// `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_800DF744`: selects what a part of the drawn model shows
    /// (`ModelSettings::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, index: i32, value: i32);
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    /// `func_800C3FC0`: plays a sound by its number (`Sfx::play_with_pitch_and_volume`; bound
    /// `SoundWorld`).
    fn play_with_pitch_and_volume(&mut self, sound: i32, pitch: f32, volume: i32);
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
    /// `_subaddieaudioloop_entrypoint_4`: keeps the actor's loop sound going at a point
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;
    /// `func_800BBCB8`: bursts the particles of a script at a point (`script::create_from_script`;
    /// bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
    /// `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound
    /// `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);
}

/// The kind of this module, with the actor id it is registered under.
pub fn dragon_kinds<W: DragonBrothersServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        DRAGON,
        KindEntry {
            data: DRAGON_DATA,
            info: dragon_info::<W>,
        },
    )]
}

/// The dragon's descriptor. Data block 1 is the expression's, which the first update acquires.
#[doc(alias = "chdragonbrothers_entrypoint_0")]
pub fn dragon_info<W: DragonBrothersServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: DRAGON,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(HandlersRef::CONTACT_ONLY),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(dragon_block), None],
        ..ActorInfo::default()
    }
}

/// The dragon's block 0, made when the actor is.
fn dragon_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(Dragon::default());
    block
}

/// The dragon's block, to read.
fn dragon<W: ActorWorld>(world: &W, actor: ActorIndex) -> &Dragon {
    block(world, actor, DRAGON_BLOCK)
}

/// The dragon's block, to change.
fn dragon_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut Dragon {
    block_mut(world, actor, DRAGON_BLOCK)
}

/// The dragon's local block, made from the zeroed one on first use.
fn dragon_local<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut DragonLocal {
    local_mut(world, actor)
}

/// Whether an actor of the family belongs to the ice dragon.
pub fn is_ice<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).presentation.presentation_bit_8()
}

/// Whether the fight is the harder one: against the second brother, or the ice dragon's replay.
fn is_hard<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch_2()
}

/// Which brother the dragon is.
fn brother<W: ActorWorld>(world: &W, actor: ActorIndex) -> &'static Brother {
    if is_ice(world, actor) { &ICE } else { &FIRE }
}

/// The dragon's state.
fn state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

fn position<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

fn yaw<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    world.actors().get(actor).rotation.y
}

fn marker<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    let marker = world.actors().get(actor).marker;
    marker.expect("a dragon brother has a marker")
}

/// Tells every pod that is not hidden for good what to do.
#[doc(alias = "func_80800000_chdragonbrothers")]
pub fn command_pods<W: ActorWorld>(world: &mut W, actor: ActorIndex, command: PodCommand) {
    for pod in &mut dragon_mut(world, actor).pod_commands {
        if *pod != PodCommand::HIDDEN {
            *pod = command;
        }
    }
}

/// The dragon's first update: which brother it is, whether it is still there and how hard its
/// fight is.
#[doc(alias = "func_80800070_chdragonbrothers")]
pub fn first_update<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let in_cutscene = world.ending_cutscene_runs();
    let is_ice = world.current_map() != FIRE_ARENA;
    let this = world.actors_mut().get_mut(actor);
    let placement = this.behaviour.placement_value();
    this.behaviour
        .set_placement_value(placement.wrapping_sub(FIRST_PLACEMENT));
    this.presentation.set_presentation_bit_8(is_ice);
    if is_ice {
        let marker = marker(world, actor);
        let animation = world.markers().get(marker).animation;
        world.set_model_keeping_animation(actor, ICE_MODEL, animation);
    }
    let dragon = dragon_mut(world, actor);
    dragon.target_player = PlayerSlot::NONE;
    dragon.pod_commands = [PodCommand::LOWERED; 4];
    dragon.pod_hits = [0; 4];
    dragon.eggs_at_pod = [0; 4];
    dragon.last_egg_type = NO_EGG;
    dragon.talk_step = TalkStep::WAITING;

    let brother = brother(world, actor);
    if !in_cutscene {
        if world.progress_flag(ICE_BEATEN)
            && world.progress_flag(FIRE_BEATEN)
            && world.progress_flag(JIGGY_AT_ICE) == is_ice
        {
            let point = world.content().bosses.dragon_brothers.dragon.jiggy_at_rest;
            let holder = marker(world, actor);
            world.spawn_collectible(JIGGY, Some(&point), JIGGY_AT_REST, Some(holder));
        }
        if world.progress_flag(brother.beaten) {
            world.show_map_intro_text(true);
            world.framework_mut().mark_for_deletion(actor);
            return;
        }
        let is_hard = if world.in_replay_mode() {
            is_ice
        } else {
            world.progress_flag(brother.other_beaten)
        };
        if is_hard {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch_2(true);
        }
    }

    let health = if is_hard(world, actor) {
        HARD_HEALTH
    } else {
        HEALTH
    };
    let dragon = dragon_mut(world, actor);
    dragon.health = health;
    dragon.platform_command = PlatformCommand::LOWERED;
    dragon.shows_health = false;
    dragon.was_struck = false;
    dragon.volleys = 0;
    dragon.eggs_in_flight = 0;
    dragon.camera_mode = CameraMode::FREE;
    dragon.camera_preset = 0;
    world.acquire_expression(actor, EXPRESSION, brother.speaker);
    if in_cutscene {
        set_state(world, actor, CUTSCENE);
        return;
    }
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_visible(false);
    if world.progress_flag(brother.met) {
        set_state(world, actor, HIDDEN_AGAIN);
    }
}

/// Frees the dragon's expression.
#[doc(alias = "func_808003D8_chdragonbrothers")]
pub fn on_remove<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    world.release_expression(actor, EXPRESSION);
}

/// Whether the dragon's state lets the pods throw eggs back.
#[doc(alias = "func_808003F8_chdragonbrothers")]
pub fn pods_open<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    (TURN..=DAZED).contains(&state(world, actor))
}

/// The camera of the player the dragon fights.
fn target_camera<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) -> CameraRef {
    let player = dragon(world, actor).target_player;
    let camera = world.player_camera(player);
    camera.expect("the player whom the dragon fights has a camera")
}

/// Whether the pod camera is entered to follow the player.
fn pod_camera_runs<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let behaviour = world.actors().get(actor).behaviour;
    behaviour.kind_behaviour_bit_29()
}

fn set_pod_camera_runs<W: ActorWorld>(world: &mut W, actor: ActorIndex, runs: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_kind_behaviour_bit_29(runs);
}

/// Leaves the pod camera; whether it ran.
#[doc(alias = "func_80800438_chdragonbrothers")]
pub fn leave_pod_camera<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) -> bool {
    let runs = pod_camera_runs(world, actor);
    if runs {
        let camera = target_camera(world, actor);
        world.leave_pod(camera, false);
        set_pod_camera_runs(world, actor, false);
    }
    runs
}

/// Hands the camera back to the player: in front of the player's face (`close`), or at the
/// arena's edge in the player's direction. The original places it before and after the reset.
#[doc(alias = "func_808004A4_chdragonbrothers")]
pub fn return_camera<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, close: bool) {
    let player = dragon(world, actor).target_player;
    let mut rotation = Vec3::default();
    let mut camera;
    if close {
        let head = world.anchor_position(player, AnchorId::HEAD);
        camera = head;
        scale_assign(&mut camera, 1.25);
        camera.y += 375.0;
        look_rotation(&mut rotation, &head, &camera);
    } else {
        camera = world.player_position(player);
        let yaw = yaw_of_xz_vector(&camera).unwrap_or(0.0);
        set_direction(&mut camera, 0.0, yaw, 4500.0);
        rotation.y = -yaw;
    }
    world.set_main_dynamic_position(&camera);
    world.set_main_dynamic_rotation(&rotation);
    world.reset_main_camera();
    world.set_main_dynamic_position(&camera);
    world.set_main_dynamic_rotation(&rotation);
}

/// A preset of the pod camera.
///
/// # Panics
///
/// For a preset above 2, for which the original writes nothing.
#[doc(alias = "func_808005A4_chdragonbrothers")]
pub fn camera_preset(preset: u8) -> CameraPreset {
    CAMERA_PRESETS[usize::from(preset)]
}

/// The yaw the pod camera strives for: the player's, and ahead of it when the player runs around
/// the arena.
#[doc(alias = "func_8080063C_chdragonbrothers")]
pub fn camera_lead<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) -> f32 {
    let yaw = dragon(world, actor).player_yaw;
    let previous = dragon_local(world, actor).previous_player_yaw;
    let lead = signed_angle_difference(yaw, previous) * 20.0;
    let speed_squared = length_squared_xz(&world.main_player_velocity());
    yaw + lead * remap_clamped(speed_squared, 0.0, 5000.0, 0.0, 1.0)
}

/// A frame of the pod camera: it swings around the arena after the player, and the C button
/// down changes its preset.
#[doc(alias = "func_808006C8_chdragonbrothers")]
pub fn update_pod_camera<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    if !pod_camera_runs(world, actor) {
        return;
    }
    let delta = world.frame_delta();
    let target_yaw = camera_lead(world, actor);
    let dragon = dragon_mut(world, actor);
    let turn = signed_angle_difference(target_yaw, dragon.previous_target_yaw);
    dragon.camera_yaw_velocity += (turn - dragon.camera_yaw_velocity) * 0.085;
    dragon.camera_yaw += dragon.camera_yaw_velocity;

    if world.shoulder_button_hold_frames(0, 0) == 0 && world.hold_frames(0, Button::CDown) == 1 {
        let (preset, sound) = match dragon_mut(world, actor).camera_preset {
            0 => (2, ZOOM_BACK_SOUND),
            preset => (preset - 1, ZOOM_SOUND),
        };
        world.play_with_pitch_and_volume(sound, 1.0, ZOOM_VOLUME);
        let dragon = dragon_mut(world, actor);
        dragon.camera_preset = preset;
        dragon.camera_target = camera_preset(preset);
    }

    let dragon = dragon_mut(world, actor);
    let target = dragon.camera_target;
    dragon.camera.ease_to(&target, delta, 5.0);
    dragon.previous_target_yaw = target_yaw;
    let CameraPreset {
        distance,
        pitch,
        height,
    } = dragon.camera;
    let camera_yaw = dragon.camera_yaw;
    let mut eye = Vec3::new(0.0, height, 0.0);
    set_xz_direction_keep_y(&mut eye, camera_yaw, distance);
    let camera = target_camera(world, actor);
    world.set_pod_pose(camera, &eye, &Vec3::new(pitch, camera_yaw, 0.0));
}

/// Enters the pod camera to follow the player around the arena, unless it runs.
#[doc(alias = "func_808008C8_chdragonbrothers")]
pub fn start_pod_camera<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    if pod_camera_runs(world, actor) {
        return;
    }
    let player = dragon(world, actor).target_player;
    let position = world.player_position(player);
    let middle = world.content().bosses.dragon_brothers.dragon.arena_middle;
    let yaw = yaw_between_points(&middle, &position);
    let dragon = dragon_mut(world, actor);
    dragon.previous_target_yaw = yaw;
    dragon.camera_yaw = yaw;
    dragon.camera_yaw_velocity = 0.0;
    dragon.unused_48 = 0.0;
    dragon.camera = camera_preset(dragon.camera_preset);
    dragon.camera_target = dragon.camera;
    enter_pod(world, actor, FOLLOW_FLAGS);
    set_pod_camera_runs(world, actor, true);
    update_pod_camera(world, actor);
    world.update_main_camera_now();
}

/// The pod takes the player's camera for the dragon.
fn enter_pod<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, flags: PodFlags) {
    let camera = target_camera(world, actor);
    let marker = marker(world, actor);
    world.enter_pod(camera, Some(marker), POD_OWNER, flags);
}

/// Shows the speaking dragon with the dialog camera, taking the camera over from the pod camera
/// or from the node camera's shot.
#[doc(alias = "func_8080098C_chdragonbrothers")]
pub fn speaker_shot<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    shot: i32,
    variant: i32,
) {
    let mode = dragon(world, actor).camera_mode;
    if mode == CameraMode::FREE {
        leave_pod_camera(world, actor);
        enter_pod(world, actor, PodFlags(0));
    }
    let camera = target_camera(world, actor);
    if mode != CameraMode::SPEAKER {
        world.set_pod_camera_kind(camera, PodCameraKind::DIALOG);
        dragon_mut(world, actor).camera_mode = CameraMode::SPEAKER;
        let marker = marker(world, actor);
        world.aim_dialog_camera_at(marker);
        world.place_dialog_camera_at_player();
        world.set_dialog_side(camera, 0);
    }
    world.set_dialog_shot(camera, shot, variant);
}

/// Starts a shot of the arena's node camera, on a subject if there is one.
#[doc(alias = "func_80800A80_chdragonbrothers")]
pub fn pod_shot<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    shot: i32,
    flags: PodFlags,
    subject: Option<MarkerId>,
) {
    if dragon(world, actor).camera_mode == CameraMode::FREE {
        leave_pod_camera(world, actor);
        enter_pod(world, actor, PodFlags(0));
    }
    dragon_mut(world, actor).camera_mode = CameraMode::NODES;
    let camera = target_camera(world, actor);
    world.start_node_camera(camera, subject, shot, flags);
}

/// Ends the running shot; with `follow`, the pod camera follows the player again.
#[doc(alias = "func_80800B34_chdragonbrothers")]
pub fn end_shot<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, follow: bool) {
    if dragon(world, actor).camera_mode == CameraMode::FREE {
        return;
    }
    let camera = target_camera(world, actor);
    world.leave_pod(camera, false);
    dragon_mut(world, actor).camera_mode = CameraMode::FREE;
    if follow {
        start_pod_camera(world, actor);
    }
}

/// Locks the player's control, turned to the dragon, or frees it.
#[doc(alias = "func_80800B9C_chdragonbrothers")]
pub fn set_player_locked<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    locked: bool,
) {
    let was_locked = dragon(world, actor).player_locked;
    if locked && !was_locked {
        let position = position(world, actor);
        world.main_player_set_control_lock_at(ControlLock::LOCKED, Some(&position));
    } else if !locked && was_locked {
        world.set_main_player_control_lock(ControlLock::NONE);
    }
    dragon_mut(world, actor).player_locked = locked;
}

/// The breath that leaves the falling dragon's mouth in the middle of the animation, in seven of
/// eight frames.
#[doc(alias = "func_80800C08_chdragonbrothers")]
pub fn breath_effects<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let progress = world.animation_timer(actor);
    if !(0.1..=0.9).contains(&progress) {
        return;
    }
    if !world.actors().get(actor).activity.drawn_this_frame() || world.frame_masked(7) == 0 {
        return;
    }
    let marker = marker(world, actor);
    let Some(mut mouth) = world.drawn_point(marker, MOUTH) else {
        return;
    };
    let scale = world.actors().get(actor).scale;
    let data = &world.content().bosses.dragon_brothers.dragon;
    if is_ice(world, actor) {
        let breath = data.ice_breath;
        mouth.y += 200.0;
        world.create_from_script(&mouth, None, scale, 1, breath);
    } else {
        let (breath, sound) = (data.fire_breath, data.fire_breath_sound);
        mouth.y += 100.0;
        world.create_from_script(&mouth, None, scale, 1, breath);
        world.update_loop_sound(actor, &mouth, true, sound);
    }
}

/// The dragon says something.
#[doc(alias = "func_80800D20_chdragonbrothers")]
pub fn say<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, text: i32, options: u32) {
    let speaker = brother(world, actor).speaker;
    let position = position(world, actor);
    let marker = marker(world, actor);
    world.start_dialog_without_choice(
        text,
        options | DIALOG_OPTIONS,
        Some(&position),
        Some(marker),
        None,
        None,
        speaker,
    );
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_talk_latched(true);
}

/// Starts a step of what the dragon says or shows. Leaving the wait for the player fixes whom
/// the dragon fights.
#[doc(alias = "func_80800D98_chdragonbrothers")]
pub fn start_talk_step<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    step: TalkStep,
) {
    if dragon(world, actor).talk_step == TalkStep::WAITING {
        let player = world.slot_of(TransformationId::BANJO_KAZOOIE);
        dragon_mut(world, actor).target_player = player;
    }
    dragon_mut(world, actor).talk_step = step;
    let brother = brother(world, actor);
    match step {
        TalkStep::GREETING => {
            world.unlock_frontend_entry(brother.frontend_entry);
            let greeting = greeting(world, brother);
            say(world, actor, greeting, SPOKEN);
        }
        TalkStep::PLATFORM_RISES => {
            dragon_mut(world, actor).platform_command = PlatformCommand::RAISE;
            set_player_locked(world, actor, true);
            pod_shot(world, actor, shots::PLATFORM_RISES, HELD_SHOT, None);
        }
        TalkStep::SWEEP_THREAT => {
            say(world, actor, brother.sweep_threat, SPOKEN);
            speaker_shot(world, actor, SPEAKER_SHOT.0, SPEAKER_SHOT.1);
        }
        TalkStep::DEFEAT => {
            let words = defeat_words(world, brother);
            speaker_shot(world, actor, SPEAKER_SHOT.0, SPEAKER_SHOT.1);
            say(world, actor, words, SPOKEN);
        }
        TalkStep::PLATFORM_SINKS => {
            world.set_theme_phase(THEME_OFF);
            dragon_mut(world, actor).platform_command = PlatformCommand::LOWER;
            let flags = if world.in_replay_mode() {
                HELD_SHOT
            } else {
                PLAIN_SHOT
            };
            pod_shot(world, actor, shots::PLATFORM_SINKS, flags, None);
        }
        TalkStep::PAUSE => world.actors_mut().get_mut(actor).timer = 3.0,
        TalkStep::STRUCK_SHOT => pod_shot(world, actor, shots::STRUCK, FROZEN_SHOT, None),
        TalkStep::STRUCK_WORDS => {
            set_player_locked(world, actor, true);
            say(world, actor, brother.struck_words, SPOKEN);
        }
        TalkStep::SWEEP_FORTH | TalkStep::SWEEP_FORTH_END => {
            let dragon = dragon_mut(world, actor);
            dragon.sweep_count = dragon.sweep_count.wrapping_add(1);
            world.actors_mut().get_mut(actor).timer = 0.0;
        }
        TalkStep::SWEEP_BACK | TalkStep::SWEEP_BACK_END => {
            world.actors_mut().get_mut(actor).timer = 0.0;
        }
        _ => {}
    }
}

/// The words the dragon greets the player with; from now on the player has met it.
fn greeting<W: DragonBrothersServices>(world: &mut W, brother: &Brother) -> i32 {
    if world.replace_progress_flag(brother.met, true) {
        brother.greeting_again
    } else if world.progress_flag(brother.other_beaten) {
        brother.greeting_after_other_beaten
    } else if world.progress_flag(brother.other_met) {
        brother.greeting_after_other_met
    } else {
        brother.greeting
    }
}

/// The words of the beaten dragon; the last brother to fall keeps the jiggy in its arena.
fn defeat_words<W: DragonBrothersServices>(world: &mut W, brother: &Brother) -> i32 {
    if !world.progress_flag(brother.other_beaten) {
        return brother.first_defeat;
    }
    if brother.beaten == ICE_BEATEN {
        world.set_progress_flag(JIGGY_AT_ICE);
    } else {
        world.clear_progress_flag(JIGGY_AT_ICE);
    }
    brother.last_defeat
}

/// Whether a yaw keeps clear of the pods (every quarter turn) and of the player.
#[doc(alias = "func_8080110C_chdragonbrothers")]
pub fn is_clear_yaw(yaw: f32, player_yaw: f32) -> bool {
    let at_pod = [0.0, 90.0, 180.0, 270.0]
        .into_iter()
        .any(|pod| angle_difference_magnitude(pod, yaw) < 10.0);
    !at_pod && angle_difference_magnitude(player_yaw, yaw) >= 5.0
}

/// The clear yaw nearest to the dragon's own, searched to both sides in steps of a degree; or
/// (`at_player`) the first one below the player's.
#[doc(alias = "func_808011C0_chdragonbrothers")]
pub fn aim_yaw<W: ActorWorld>(world: &W, actor: ActorIndex, at_player: bool) -> f32 {
    let player_yaw = dragon(world, actor).player_yaw;
    let start = if at_player {
        player_yaw
    } else {
        yaw(world, actor)
    };
    let mut step = 1.0;
    loop {
        if !at_player && is_clear_yaw(start + step, player_yaw) {
            return start + step;
        }
        if is_clear_yaw(start - step, player_yaw) {
            return start - step;
        }
        step += 1.0;
    }
}

/// Puts the dragon into a state: ends the old one, plays the new one's animation and begins it.
#[doc(alias = "func_808012B4_chdragonbrothers")]
pub fn set_state<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    new_state: AnimationIndex,
) {
    leave_state(world, actor);
    world.play_animation(actor, new_state);
    match state(world, actor) {
        fight @ (RISE | ROAR | SPIT | BETWEEN_SHOTS | BETWEEN_VOLLEYS | STRUCK | STRUCK_AGAIN) => {
            enter_fight_state(world, actor, fight)
        }
        other => enter_other_state(world, actor, other),
    }
}

/// What ends with the dragon's present state.
fn leave_state<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    match state(world, actor) {
        HIDDEN | HIDDEN_AGAIN => {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_visible(true);
        }
        RISE => set_player_locked(world, actor, false),
        ROAR => {
            set_player_locked(world, actor, false);
            command_pods(world, actor, PodCommand::RAISED);
            let dragon = dragon_mut(world, actor);
            dragon.is_speaking = false;
            dragon.shows_health = true;
        }
        FLY_AWAY => {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch(false);
        }
        THREATEN | LIE_DOWN | LIE => dragon_mut(world, actor).is_speaking = false,
        INHALE | SWEEP => dragon_mut(world, actor).is_sweeping = false,
        _ => {}
    }
}

/// Begins a state of the entrance or of the volleys.
fn enter_fight_state<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    let brother = brother(world, actor);
    let is_hard = is_hard(world, actor);
    let this = world.actors_mut().get_mut(actor);
    match state {
        RISE => {
            pod_shot(world, actor, shots::RISE, HELD_SHOT, None);
            world.set_theme_phase(THEME_ENTRANCE);
            if !world.progress_flag(brother.met) {
                world.show_intro_text(
                    INTRO_STRINGS,
                    brother.name,
                    NAME_TIMING,
                    IntroPlacement::LowCentre,
                );
            }
        }
        ROAR => {
            pod_shot(world, actor, shots::ROAR, HELD_SHOT, None);
            set_player_locked(world, actor, true);
            world.set_animation_timer(actor, 0.5);
            dragon_mut(world, actor).is_speaking = true;
        }
        SPIT => {
            let shots_left = this.presentation.kind_index();
            this.presentation.set_kind_index(shots_left.wrapping_sub(1));
        }
        BETWEEN_SHOTS => this.timer = if is_hard { 0.0 } else { 0.5 },
        BETWEEN_VOLLEYS => this.timer = if is_hard { 1.0 } else { 2.0 },
        STRUCK => {
            this.ids.set_kind_value(1);
            this.timer = if is_hard { 1.5 } else { 3.0 };
            dragon_mut(world, actor).was_struck = true;
            if !world.replace_progress_flag(brother.struck, true) {
                start_talk_step(world, actor, TalkStep::STRUCK_SHOT);
            }
            sound_struck(world, actor);
        }
        STRUCK_AGAIN => sound_struck(world, actor),
        _ => {}
    }
}

/// The struck dragon cries out.
fn sound_struck<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let sound = world.content().bosses.dragon_brothers.dragon.struck_sound;
    sound_here(world, actor, sound);
}

/// Plays a sound once at the dragon.
fn sound_here<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, sound: SoundDesc) {
    let position = position(world, actor);
    world.play_one_shot(actor, Some(&position), sound);
}

/// Begins a state of the sweep, of the defeat or of the time after it.
fn enter_other_state<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    let brother = brother(world, actor);
    match state {
        GONE => {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_visible(false);
        }
        PREPARE_SWEEP => {
            set_collidable(world, actor, false);
            command_pods(world, actor, PodCommand::LOWERED);
            if !world.progress_flag(brother.sweep_seen) {
                set_player_locked(world, actor, true);
                pod_shot(world, actor, shots::THREATEN, HELD_SHOT, None);
            }
            let aim = aim_yaw(world, actor, true);
            world.actors_mut().get_mut(actor).target_yaw = aim;
            dragon_mut(world, actor).volleys = 0;
        }
        INHALE => {
            let this = world.actors_mut().get_mut(actor);
            this.ids.set_kind_value(0);
            set_collidable(world, actor, true);
            dragon_local(world, actor).sweep_speed = 0.0;
            dragon_mut(world, actor).is_sweeping = true;
        }
        SWEEP => {
            let top_speed = if is_hard(world, actor) { 45.0 } else { 30.0 };
            let local = dragon_local(world, actor);
            local.top_sweep_speed = top_speed;
            local.unused_1 = 0.0;
            let player_yaw = dragon(world, actor).player_yaw;
            let towards_player = signed_angle_difference(yaw(world, actor), player_yaw);
            let step = if towards_player < 0.0 {
                TalkStep::SWEEP_BACK
            } else {
                TalkStep::SWEEP_FORTH
            };
            start_talk_step(world, actor, step);
            let dragon = dragon_mut(world, actor);
            dragon.sweep_count = 0;
            dragon.is_sweeping = true;
        }
        FALL => {
            set_collidable(world, actor, false);
            let sound = world.content().bosses.dragon_brothers.dragon.fall_sound;
            sound_here(world, actor, sound);
            set_player_locked(world, actor, true);
            pod_shot(world, actor, shots::FALL, HELD_SHOT, None);
            world.set_progress_flag(brother.beaten);
            command_pods(world, actor, PodCommand::HIDDEN);
            let aim = aim_yaw(world, actor, true);
            world.actors_mut().get_mut(actor).target_yaw = aim;
            start_talk_step(world, actor, TalkStep::FALLING);
        }
        LIE_DOWN => {
            let dragon = dragon_mut(world, actor);
            dragon.shows_health = false;
            dragon.is_speaking = true;
        }
        THREATEN | LIE => dragon_mut(world, actor).is_speaking = true,
        TAKE_OFF => {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch(true);
            this.rotation.y = 0.0;
            pod_shot(world, actor, shots::TAKE_OFF, HELD_SHOT, None);
        }
        FLY_AWAY => {
            say(world, actor, brother.farewell, SPOKEN);
            let this = world.actors_mut().get_mut(actor);
            let mut start = Vec3::new(0.0, 1500.0, 0.0);
            set_xz_direction_keep_y(&mut start, this.rotation.y, -600.0);
            add_assign(&mut this.position, &start);
            start_talk_step(world, actor, TalkStep::FAREWELL);
        }
        _ => {}
    }
}

/// Starts a volley of fireballs.
#[doc(alias = "func_8080183C_chdragonbrothers")]
pub fn start_volley<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_kind_index(VOLLEY_SHOTS);
    let dragon = dragon_mut(world, actor);
    dragon.volleys = dragon.volleys.wrapping_add(1);
    set_collidable(world, actor, true);
    set_state(world, actor, SPIT);
}

/// Ends the round: the dragon prepares its sweep.
#[doc(alias = "func_808018BC_chdragonbrothers")]
pub fn start_sweep<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    dragon_mut(world, actor).hits_this_round = 0;
    let shots = if is_hard(world, actor) { 4 } else { 2 };
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_kind_index(shots);
    set_state(world, actor, PREPARE_SWEEP);
}

/// The hits after which the dragon goes over to its sweep, and up to which it can be hurt.
fn hits_of_round<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    if is_hard(world, actor) { 3 } else { 2 }
}

/// An egg that hurts the dragon hits it.
///
/// # Panics
///
/// If the egg's placement value is not one of the four pods.
#[doc(alias = "func_80801924_chdragonbrothers")]
pub fn egg_hit<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, egg: ActorIndex) {
    let hits = world.actors().get(actor).ids.kind_value();
    if hits >= hits_of_round(world, actor) {
        return;
    }
    let pod = pod_of_egg(world, egg);
    let dragon = dragon_mut(world, actor);
    dragon.health -= 1;
    dragon.hits_this_round += 1;
    if dragon.health <= 0 {
        set_state(world, actor, FALL);
        return;
    }
    dragon.pod_hits[pod] = dragon.pod_hits[pod].wrapping_add(1);
    if dragon.pod_hits[pod] >= POD_HITS {
        dragon.pod_commands[pod] = PodCommand::HIDDEN;
    }
    match state(world, actor) {
        SPIT | BETWEEN_SHOTS | BETWEEN_VOLLEYS => set_state(world, actor, STRUCK),
        STRUCK | STRUCK_AGAIN | DAZED => {
            let this = world.actors_mut().get_mut(actor);
            this.ids.set_kind_value(hits + 1);
            set_state(world, actor, STRUCK_AGAIN);
        }
        _ => {}
    }
}

/// The pod that threw an egg shot: the egg shot's placement value.
fn pod_of_egg<W: ActorWorld>(world: &W, egg: ActorIndex) -> usize {
    world.actors().get(egg).behaviour.placement_value() as usize
}

/// Turns the dragon for a frame towards a yaw that is `turn` degrees away: the speed of the turn
/// grows up to a limit that shrinks with the way that is left.
#[doc(alias = "func_80801A4C_chdragonbrothers")]
pub fn turn_by<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, turn: f32) {
    let delta = world.frame_delta();
    let this = world.actors_mut().get_mut(actor);
    let speed = &mut this.target_pitch;
    if turn.abs() > 2.0 {
        let limit = turn * 15.5;
        let is_beyond = |speed: f32| {
            if turn > 0.0 {
                limit < speed
            } else {
                speed < limit
            }
        };
        if is_beyond(*speed) {
            *speed -= ((*speed - turn) * 0.006) * 60.0;
        } else {
            *speed += (turn * 0.015) * 60.0;
            if is_beyond(*speed) {
                *speed = limit;
            }
        }
    } else {
        *speed *= 0.9;
    }
    *speed = speed.clamp(-75.0, 75.0);
    this.rotation.y += *speed * delta;
}

/// Turns the dragon to the player, `offset` degrees beside; without an offset it leads a running
/// player.
#[doc(alias = "func_80801C44_chdragonbrothers")]
pub fn face_player<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, offset: i32) {
    let target = dragon(world, actor).player_yaw + offset as f32;
    let lead = if offset == 0 {
        let previous = dragon_local(world, actor).previous_player_yaw;
        signed_angle_difference(target, previous) * 10.0
    } else {
        0.0
    };
    let aim = target + lead;
    dragon_mut(world, actor).aim_yaw = aim;
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = target;
    let turn = signed_angle_difference(aim, this.rotation.y);
    turn_by(world, actor, turn);
}

/// Turns the dragon to its target yaw, at twice the pace of [`turn_by`].
#[doc(alias = "func_80801CEC_chdragonbrothers")]
pub fn sweep_turn<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    for _ in 0..2 {
        let this = world.actors().get(actor);
        let turn = signed_angle_difference(this.target_yaw, this.rotation.y);
        turn_by(world, actor, turn);
    }
}

/// The replies of the dragon's message hook.
const UNKNOWN: i32 = 0;
const HANDLED: i32 = 1;

/// The dragon's message hook.
#[doc(alias = "func_80801D40_chdragonbrothers")]
pub fn on_message<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::PLAYER_DIED => {
            dragon_mut(world, actor).player_died = true;
            if !world.in_replay_mode() {
                return UNKNOWN;
            }
            say(world, actor, REPLAY_OVER_TEXT, REPLAY_OVER_OPTIONS);
        }
        Message::PARTY_DEFEATED => {
            world.set_theme_phase(THEME_OFF);
            dragon_mut(world, actor).shows_health = false;
            if leave_pod_camera(world, actor) {
                return_camera(world, actor, true);
            }
        }
        Message::AFTER_LOOP => spit_fireball(world, actor),
        messages::EGG_HIT => {
            let egg = argument_marker(argument);
            on_egg_hit(world, actor, egg);
        }
        Message::TOUCHED => on_touched(world, actor, argument),
        Message::DIALOG_ENDED => {
            let [text, answer] = dialog_words(argument);
            on_dialog_ended(world, actor, text, answer);
        }
        Message::DIALOG_STEP => {
            let [_, step] = dialog_words(argument);
            if step == 1 {
                leave_jiggy(world, actor);
            }
        }
        Message::RELEASE_HELD => {
            let jiggy = match world.framework().replies.pointer() {
                Some(ReplyRef::Marker(marker)) => Some(marker),
                _ => None,
            };
            pod_shot(world, actor, shots::JIGGY, PLAIN_SHOT, jiggy);
        }
        Message::SHOT_END => return on_shot_ended(world, actor, argument).0,
        Message::DIALOG_AIM_YOURSELF => frame_dialog_camera(world, actor),
        _ => return UNKNOWN,
    }
    HANDLED
}

/// The marker a message's argument names.
fn argument_marker(argument: i32) -> MarkerId {
    word_marker(argument as u32).expect("the message names a marker")
}

/// The two halves of a dialog message's argument: the text, and the answer or the step.
fn dialog_words(argument: i32) -> [i32; 2] {
    [argument >> 16, i32::from(argument as i16)]
}

/// Spits a fireball, which belongs to the dragon and to its kind of fight.
///
/// # Panics
///
/// If the fireball could not be spawned (the original writes through the null pointer).
fn spit_fireball<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let yaw = yaw(world, actor);
    let offset = world
        .content()
        .bosses
        .dragon_brothers
        .dragon
        .fireball_offset;
    let mut start = Vec3::default();
    rotate_y(&mut start, &offset, yaw);
    let fireball = spawn_at_point(world, FIREBALL, &start, truncate_to_i32(yaw))
        .expect("the dragon's fireball is spawned");
    let is_hard = is_hard(world, actor);
    let marker = world.actors().get(actor).marker;
    let fireball = world.actors_mut().get_mut(fireball);
    fireball.lifecycle.set_kind_latch_2(is_hard);
    fireball.partner = marker;
}

/// An egg shot reaches the dragon: the other brother's element hurts it, another egg is mocked,
/// once in the game.
fn on_egg_hit<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, egg: MarkerId) {
    if dragon(world, actor).health <= 0 {
        return;
    }
    let egg = world.actors().of_marker(world.markers(), egg);
    let pod = pod_of_egg(world, egg);
    let eggs = &mut dragon_mut(world, actor).eggs_at_pod[pod];
    *eggs = eggs.wrapping_sub(1);
    let brother = brother(world, actor);
    let egg_type = world.actors().get(egg).presentation.kind_index();
    if egg_type == brother.weakness {
        egg_hit(world, actor, egg);
    } else if matches!(
        state(world, actor),
        SPIT | BETWEEN_SHOTS | BETWEEN_VOLLEYS | DAZED
    ) && !world.replace_progress_flag(brother.wrong_egg_mocked, true)
    {
        say(world, actor, brother.wrong_egg_words, SPOKEN);
    }
}

/// The dragon throws a player back who touches it in the fight.
fn on_touched<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, toucher: i32) {
    if !world.actors().get(actor).lifecycle.visible() {
        return;
    }
    let toucher = argument_marker(toucher);
    let is_player = world.markers().get(toucher).packed.kind() == 0;
    if !is_player || !(SPIT..=SWEEP_END).contains(&state(world, actor)) {
        return;
    }
    let player = world.main_player();
    if world.is_present(player) != 0 && !world.in_climb_state(player) && world.is_noticeable(player)
    {
        world.send_interrupt(player, KNOCK_BACK);
    }
}

/// A dialog has ended: the scene it belongs to goes on.
fn on_dialog_ended<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    text: i32,
    answer: i32,
) {
    if text == REPLAY_OVER_TEXT {
        if answer == 1 {
            world.restart_replay_entry();
        } else {
            world.leave_replay_entry();
        }
        return;
    }
    match (dragon(world, actor).talk_step, text) {
        (TalkStep::GREETING, 0x1296..=0x129D) => {
            let theme = brother(world, actor).fight_theme;
            world.set_theme_phase(theme);
            end_shot(world, actor, true);
            set_state(world, actor, BETWEEN_VOLLEYS);
        }
        (TalkStep::DEFEAT, 0x12A1 | 0x12A2) => set_state(world, actor, TAKE_OFF),
        (TalkStep::DEFEAT, 0x12A3 | 0x12A4) => {}
        (TalkStep::SWEEP_THREAT, 0x12A5 | 0x12A6) => {
            set_state(world, actor, INHALE);
            end_shot(world, actor, true);
            set_player_locked(world, actor, false);
        }
        (TalkStep::SWEEP_THREAT, _) => {}
        (TalkStep::STRUCK_SHOT | TalkStep::STRUCK_WORDS, 0x12AE | 0x12AF) => {
            end_shot(world, actor, true);
            set_player_locked(world, actor, false);
        }
        _ => return,
    }
    start_talk_step(world, actor, TalkStep::NONE);
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_talk_latched(false);
}

/// The beaten dragon leaves its jiggy where it faces; beside it, to a random side, when the
/// player stands right there.
fn leave_jiggy<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    if world.in_replay_mode() || world.is_spawned(JIGGY) {
        return;
    }
    let mut point = world.content().bosses.dragon_brothers.dragon.jiggy_point;
    let player_yaw = dragon(world, actor).player_yaw;
    if angle_difference_magnitude(0.0, player_yaw) < 10.0 {
        let side = if world.chance(0.5) { 4.0 } else { -4.0 };
        set_xz_direction(&mut point, side + player_yaw, 3100.0);
    }
    let holder = marker(world, actor);
    world.spawn_collectible(JIGGY, Some(&point), JIGGY_HELD, Some(holder));
}

/// A shot of the node camera has come to its end.
fn on_shot_ended<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    shot: i32,
) -> CameraStep {
    match shot {
        shots::FLY_AWAY => start_talk_step(world, actor, TalkStep::PLATFORM_SINKS),
        shots::PLATFORM_SINKS => {
            if world.in_replay_mode() {
                world.leave_replay_entry();
            } else {
                end_shot(world, actor, false);
                set_player_locked(world, actor, false);
                return_camera(world, actor, true);
            }
        }
        shots::JIGGY => set_state(world, actor, TAKE_OFF),
        _ => return CameraStep::RUNNING,
    }
    CameraStep::POD_LEFT
}

/// Frames the speaking dragon for the dialog camera: in the sweep's threat and in the fall from
/// a point before it.
fn frame_dialog_camera<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (mut point, yaw, scale) = (this.position, this.rotation.y, this.scale);
    let data = &world.content().bosses.dragon_brothers.dragon;
    let (framing, ahead) = match state(world, actor) {
        THREATEN => (data.threat_framing, Some(650.0)),
        FALL => (data.fall_framing, Some(600.0)),
        _ => (data.framing, None),
    };
    world.set_shot_scaled(&framing, scale);
    if let Some(ahead) = ahead {
        add_assign_xz_direction(&mut point, yaw, scale * ahead);
        world.set_shot_position(&point);
    }
}

/// Whether the player can be talked to: stands firmly, in any form.
#[doc(alias = "func_80802534_chdragonbrothers")]
pub fn player_can_talk<W: DragonBrothersServices>(world: &mut W) -> bool {
    world.main_player_stable() && world.main_player_can_talk(TransformationMask(u32::MAX), 0)
}

/// A frame of the dragon.
#[doc(alias = "func_80802574_chdragonbrothers")]
pub fn update<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    if state(world, actor) >= RISE && !dragon(world, actor).player_died {
        watch_player(world, actor);
    }
    place(world, actor, delta);
    notice_egg(world, actor);
    match state(world, actor) {
        appearing @ (HIDDEN | HIDDEN_AGAIN | RISE | ROAR) => {
            update_entrance(world, actor, appearing)
        }
        fighting @ (TURN | SPIT | BETWEEN_SHOTS | BETWEEN_VOLLEYS | STRUCK | STRUCK_AGAIN
        | DAZED) => update_fight(world, actor, fighting, delta),
        sweeping @ (PREPARE_SWEEP | THREATEN | INHALE | SWEEP | SWEEP_END) => {
            update_sweep(world, actor, sweeping, delta)
        }
        beaten => update_defeat(world, actor, beaten, delta),
    }

    if !dragon(world, actor).is_speaking {
        world.ignore_dialog_once(actor);
    }
    world.update_expression(actor, None);
    update_pod_camera(world, actor);
    let Dragon {
        shows_health,
        health,
        ..
    } = *dragon(world, actor);
    if shows_health {
        let counter = brother(world, actor).counter;
        world.show_counter(counter, health as u32, 0);
    }
}

/// Follows the player with the eyes and with the pod camera.
fn watch_player<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let player = dragon(world, actor).target_player;
    let player = world.player_position(player);
    let player_yaw = yaw_of_xz_vector(&player).unwrap_or(0.0);
    dragon_mut(world, actor).player_yaw = player_yaw;
    let local = dragon_local(world, actor);
    local.previous_player_yaw = local.player_yaw;
    local.player_yaw = player_yaw;

    if dragon(world, actor).player_in_arena {
        let is_clockwork =
            world.main_player_has_transformation_in(TransformationMask::CLOCKWORK_KAZOOIE);
        let follows = !is_clockwork;
        if follows != dragon(world, actor).camera_follows {
            dragon_mut(world, actor).camera_follows = follows;
            if follows {
                start_pod_camera(world, actor);
            } else {
                leave_pod_camera(world, actor);
            }
        }
    }

    let state = state(world, actor);
    if !(TURN..=SWEEP_END).contains(&state) || state == THREATEN {
        return;
    }
    let in_arena = !has_left_arena(&player);
    if in_arena != dragon(world, actor).player_in_arena {
        dragon_mut(world, actor).player_in_arena = in_arena;
        if in_arena {
            start_pod_camera(world, actor);
        } else {
            leave_pod_camera(world, actor);
            return_camera(world, actor, false);
        }
    }
}

/// Whether a player has fallen off the arena or jumped down at its edge.
fn has_left_arena(player: &Vec3) -> bool {
    /// The square of the arena's radius, 3290.
    const RADIUS_SQUARED: f32 = 10_824_100.0;
    player.y < -200.0 || (player.y < -10.0 && length_squared_xz(player) > RADIUS_SQUARED)
}

/// Flies the leaving dragon on; otherwise it stands in the arena's middle, a little towards
/// where it looks.
fn place<W: ActorWorld>(world: &mut W, actor: ActorIndex, delta: f32) {
    let flies = state(world, actor) == FLY_AWAY;
    let this = world.actors_mut().get_mut(actor);
    let yaw = this.rotation.y;
    if flies {
        let mut step = Vec3::new(0.0, 800.0 * delta, 0.0);
        set_xz_direction_keep_y(&mut step, yaw, 1000.0 * delta);
        add_assign(&mut this.position, &step);
    } else {
        set_xz_direction(&mut this.position, yaw, 250.0);
        this.position.y = -200.0;
    }
}

/// Cuts the dragon's words for a wrong egg short, when the first right one is on its way.
fn notice_egg<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    let brother = brother(world, actor);
    if u32::from(dragon(world, actor).last_egg_type) == brother.weakness
        && !world.progress_flag(brother.struck)
    {
        set_player_locked(world, actor, true);
        dragon_mut(world, actor).last_egg_type = EGG_NOTICED;
        world.end_dialog_if(brother.wrong_egg_words);
    }
}

/// The dragon waits for the player, rises and roars.
fn update_entrance<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    let Dragon {
        talk_step,
        platform_command,
        ..
    } = *dragon(world, actor);
    let data = &world.content().bosses.dragon_brothers.dragon;
    match (state, talk_step) {
        (HIDDEN, TalkStep::WAITING) => {
            let entrance = data.entrance;
            if player_enters(world, &entrance) {
                start_talk_step(world, actor, TalkStep::PLATFORM_RISES);
            }
        }
        (HIDDEN, TalkStep::PLATFORM_RISES) => {
            if platform_command == PlatformCommand::RAISED {
                start_talk_step(world, actor, TalkStep::NONE);
                set_state(world, actor, RISE);
            }
        }
        (HIDDEN_AGAIN, TalkStep::WAITING) => {
            let entrance = data.entrance_again;
            if player_enters(world, &entrance) {
                dragon_mut(world, actor).platform_command = PlatformCommand::RAISE;
                start_talk_step(world, actor, TalkStep::GREETING);
                set_state(world, actor, ROAR);
            }
        }
        (RISE, _) => {
            if world.is_stopped(actor) {
                start_talk_step(world, actor, TalkStep::GREETING);
                set_state(world, actor, ROAR);
            }
            face_player(world, actor, 0);
        }
        (ROAR, _) => {
            let (times, sound) = (data.roar_times, data.roar_sound);
            if world.first_passed(actor, &times).is_some() {
                let mouth = mouth_or_position(world, actor);
                world.play_one_shot(actor, Some(&mouth), sound);
            }
        }
        _ => {}
    }
}

/// Whether Banjo and Kazooie stand at the arena's entrance and can be talked to.
fn player_enters<W: DragonBrothersServices>(world: &mut W, entrance: &Vec3) -> bool {
    let sense = &world.framework().player_sense;
    sense.player_within_cylinder(entrance, 0x8FC, 10, -10)
        && world.main_player_can_talk(TransformationId::BANJO_KAZOOIE.mask(), 0)
}

/// Where the dragon's mouth was drawn, or its position when it was not.
fn mouth_or_position<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) -> Vec3 {
    let was_drawn = world.actors().get(actor).activity.drawn_this_frame();
    let marker = marker(world, actor);
    let mouth = was_drawn.then(|| world.drawn_point(marker, MOUTH));
    mouth.flatten().unwrap_or(position(world, actor))
}

/// Counts the dragon's timer down; whether it still ran.
fn still_waits<W: ActorWorld>(world: &mut W, actor: ActorIndex, delta: f32) -> bool {
    let timer = &mut world.actors_mut().get_mut(actor).timer;
    let runs = *timer > 0.0;
    if runs {
        *timer -= delta;
    }
    runs
}

/// The volleys of fireballs and the hits the dragon takes between them.
fn update_fight<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
    delta: f32,
) {
    match state {
        TURN => {
            let player_yaw = dragon(world, actor).player_yaw;
            if angle_difference_magnitude(yaw(world, actor), player_yaw) < 10.0 {
                start_volley(world, actor);
            }
            face_player(world, actor, 0);
        }
        SPIT => {
            face_player(world, actor, 0);
            update_spit(world, actor);
        }
        BETWEEN_SHOTS | BETWEEN_VOLLEYS => {
            if !still_waits(world, actor, delta) && player_can_be_shot(world, actor) {
                if state == BETWEEN_SHOTS {
                    set_state(world, actor, SPIT);
                } else {
                    start_volley(world, actor);
                }
            }
            face_player(world, actor, 0);
        }
        STRUCK | STRUCK_AGAIN => {
            if world.is_stopped(actor) {
                if dragon(world, actor).talk_step == TalkStep::STRUCK_SHOT {
                    start_talk_step(world, actor, TalkStep::STRUCK_WORDS);
                }
                set_state(world, actor, DAZED);
            }
            if dragon(world, actor).talk_step == TalkStep::NONE {
                still_waits(world, actor, delta);
            }
            face_player(world, actor, 0);
        }
        DAZED => {
            face_player(world, actor, 0);
            if dragon(world, actor).talk_step == TalkStep::NONE {
                update_dazed(world, actor, delta);
            }
        }
        _ => {}
    }
}

/// Whether the player is alive and in the arena.
fn player_can_be_shot<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let dragon = dragon(world, actor);
    dragon.player_in_arena && !dragon.player_died
}

/// Spits the fireball, and goes on to the next one, to the next volley or, once it was hit in
/// this fight, after three volleys to the sweep.
fn update_spit<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    if world.has_passed(actor, 0.1) {
        let sound = world.content().bosses.dragon_brothers.dragon.spit_sound;
        sound_here(world, actor, sound);
    } else if world.has_passed(actor, 0.25) {
        world.defer_message(actor, 0);
    } else if world.is_stopped(actor) {
        let shots_left = world.actors().get(actor).presentation.kind_index();
        let dragon = dragon(world, actor);
        if shots_left > 0 {
            set_state(world, actor, BETWEEN_SHOTS);
        } else if dragon.was_struck && dragon.volleys == VOLLEYS && dragon.player_in_arena {
            start_sweep(world, actor);
        } else {
            set_state(world, actor, BETWEEN_VOLLEYS);
        }
    }
}

/// The dazed dragon can be struck again; it recovers into its sweep after enough hits, or when
/// its time is over and no egg is flying any more.
fn update_dazed<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let needed = hits_of_round(world, actor);
    let was_hit_enough = world.actors().get(actor).ids.kind_value() >= needed
        || dragon(world, actor).hits_this_round >= needed as i32;
    if was_hit_enough && can_sweep(world, actor) {
        start_sweep(world, actor);
        return;
    }
    if still_waits(world, actor, delta) {
        return;
    }
    if dragon(world, actor).eggs_in_flight > 0 {
        command_pods(world, actor, PodCommand::LOWERED);
    } else if can_sweep(world, actor) {
        start_sweep(world, actor);
    }
}

/// Whether the sweep can begin: the first one starts with a talk.
fn can_sweep<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) -> bool {
    let sweep_seen = brother(world, actor).sweep_seen;
    player_can_talk(world) || world.progress_flag(sweep_seen)
}

/// The dragon sweeps the arena with its breath.
fn update_sweep<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
    delta: f32,
) {
    match state {
        PREPARE_SWEEP => {
            if world.is_stopped(actor) {
                let sweep_seen = brother(world, actor).sweep_seen;
                if world.replace_progress_flag(sweep_seen, true) {
                    set_state(world, actor, INHALE);
                } else {
                    set_state(world, actor, THREATEN);
                    start_talk_step(world, actor, TalkStep::SWEEP_THREAT);
                }
            }
            sweep_turn(world, actor);
        }
        THREATEN => sweep_turn(world, actor),
        INHALE => {
            if world.is_stopped(actor) {
                set_state(world, actor, SWEEP);
            }
            sweep_turn(world, actor);
        }
        SWEEP => {
            swing(world, actor, delta);
            let turns = if is_hard(world, actor) { 4 } else { 2 };
            let dragon = dragon(world, actor);
            if dragon.sweep_count > turns || dragon.player_died {
                start_talk_step(world, actor, TalkStep::NONE);
                set_state(world, actor, SWEEP_END);
            }
        }
        SWEEP_END => {
            face_player(world, actor, 0);
            if world.has_passed(actor, 0.999) {
                set_state(world, actor, TURN);
                command_pods(world, actor, PodCommand::RAISED);
            }
        }
        _ => {}
    }
}

/// A frame of the swing: the dragon speeds up until it has turned past the player, slows down,
/// and turns the other way.
fn swing<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let mut breath = Vec3::default();
    set_xz_direction(&mut breath, yaw(world, actor), 2300.0);
    let sound = world.content().bosses.dragon_brothers.dragon.sweep_sound;
    world.update_loop_sound(actor, &breath, true, sound);

    // The seconds of speeding up, of slowing down and before the dragon may slow down.
    let (speed_up, slow_down, least) = if is_hard(world, actor) {
        (0.649_993_9, 0.449_996_95, 1.0)
    } else {
        (1.299_987_8, 0.849_990_84, 1.5)
    };
    let Dragon {
        player_yaw,
        talk_step,
        ..
    } = *dragon(world, actor);
    let this = world.actors_mut().get_mut(actor);
    this.timer += delta;
    this.target_yaw = player_yaw;
    let time = this.timer;
    let past_player = signed_angle_difference(this.rotation.y, player_yaw);
    let local = dragon_local(world, actor);
    let top = local.top_sweep_speed;
    let next = match talk_step {
        TalkStep::SWEEP_FORTH => {
            local.sweep_speed = remap_clamped(time, 0.0, speed_up, 0.0, top);
            (least < time && past_player <= 0.0).then_some(TalkStep::SWEEP_FORTH_END)
        }
        TalkStep::SWEEP_FORTH_END => {
            local.sweep_speed = remap_clamped(time, 0.0, slow_down, top, 0.0);
            (slow_down < time).then_some(TalkStep::SWEEP_BACK)
        }
        TalkStep::SWEEP_BACK => {
            local.sweep_speed = remap_clamped(time, 0.0, speed_up, 0.0, -top);
            (least < time && past_player >= 0.0).then_some(TalkStep::SWEEP_BACK_END)
        }
        TalkStep::SWEEP_BACK_END => {
            local.sweep_speed = remap_clamped(time, 0.0, slow_down, -top, 0.0);
            (slow_down < time).then_some(TalkStep::SWEEP_FORTH)
        }
        _ => None,
    };
    let speed = local.sweep_speed;
    if let Some(next) = next {
        start_talk_step(world, actor, next);
    }
    world.actors_mut().get_mut(actor).rotation.y -= speed * delta;
}

/// The beaten dragon falls, talks and flies away.
fn update_defeat<W: DragonBrothersServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
    delta: f32,
) {
    match state {
        FALL => {
            breath_effects(world, actor);
            sweep_turn(world, actor);
            let talk_step = dragon(world, actor).talk_step;
            match talk_step {
                TalkStep::FALLING => update_fall(world, actor),
                TalkStep::DEFEAT if !still_waits(world, actor, delta) => {
                    set_state(world, actor, LIE_DOWN);
                }
                _ => {}
            }
        }
        LIE_DOWN => {
            if world.is_stopped(actor) {
                set_state(world, actor, LIE);
            }
        }
        TAKE_OFF => {
            let data = &world.content().bosses.dragon_brothers.dragon;
            let (times, sound) = (data.wing_times, data.wing_sound);
            if world.first_passed(actor, &times).is_some() {
                sound_here(world, actor, sound);
            }
            if world.is_stopped(actor) {
                set_state(world, actor, FLY_AWAY);
                pod_shot(world, actor, shots::FLY_AWAY, HELD_SHOT, None);
            }
        }
        FLY_AWAY => {
            let position = position(world, actor);
            let sound = world.content().bosses.dragon_brothers.dragon.wing_sound;
            world.play_one_shot_at(actor, Some(&position), sound, 0.1);
            let Dragon {
                talk_step,
                platform_command,
                ..
            } = *dragon(world, actor);
            match talk_step {
                TalkStep::PLATFORM_SINKS if platform_command == PlatformCommand::LOWERED => {
                    start_talk_step(world, actor, TalkStep::PLATFORM_SUNK);
                }
                TalkStep::PLATFORM_SUNK => {
                    set_state(world, actor, GONE);
                    start_talk_step(world, actor, TalkStep::NONE);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// The falling dragon hits the arena's edge, which shakes; then it speaks.
fn update_fall<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex) {
    if world.has_passed(actor, 0.92) {
        let mut edge = Vec3::default();
        set_xz_direction(&mut edge, yaw(world, actor), 3100.0);
        world.start_shake_at(ShakeAxis::FORWARDS, 150.0, 0.85, &edge);
        let sound = world.content().bosses.dragon_brothers.dragon.impact_sound;
        world.play_one_shot(actor, Some(&edge), sound);
    } else if world.is_stopped(actor) {
        start_talk_step(world, actor, TalkStep::DEFEAT);
    }
}

/// Draws the dragon, with its wings spread when it flies.
#[doc(alias = "func_808034DC_chdragonbrothers")]
pub fn draw<W: DragonBrothersServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let flies = world.actors().get(actor).lifecycle.kind_latch();
    for part in WING_PARTS {
        world.set_part_selector(part, i32::from(flies));
    }
    world.set_standard_draw(actor, list);
}

#[cfg(test)]
mod tests;
