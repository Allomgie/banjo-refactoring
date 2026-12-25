//! Lord Woo Fak Fak, the anglerfish boss of Jolly Roger's Lagoon (TU `ch/anglerboss.c`, overlay
//! `changlerboss`; 33 of its 37 functions, the other four are the light at his lure).
//!
//! The player is walked into his cave; he wakes, glides to them, introduces himself and fights. In
//! the first phase he swims between two waypoints, turns to the player and spits flares, and one of
//! his six boils is exposed: a shot pops it, and the next one shows. Without boils he opens his eye,
//! which takes six hits; now he also blows bubbles that trap the player. Beaten he floats at the top
//! of the cave, leaves a jiggy and taunts whoever comes near. The kind's state is its animation
//! entry ([`states`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `changlerboss_entrypoint_0` | [`lord_woo_fak_fak_info`] (with the registration [`lord_woo_fak_fak_kinds`]) |
//! | `func_80800018_changlerboss` | [`first_update`] |
//! | `func_808002E0_changlerboss` | [`update`] |
//! | `func_80800B7C_changlerboss` | [`on_message`] |
//! | `func_80800F14_changlerboss` | [`pre_draw`] |
//! | `func_80800FEC_changlerboss` | [`draw`] |
//! | `func_80801070_changlerboss` | [`on_shot`] |
//! | `func_808012E0_changlerboss` | [`set_state`] |
//! | `func_808015F4_changlerboss` | [`set_boil_state`] |
//! | `func_808016A8_changlerboss` | [`expose_random_boil`] |
//! | `func_8080170C_changlerboss` | [`on_dialog_ended`] |
//! | `func_808018E8_changlerboss` | [`start_swim`] |
//! | `func_80801948_changlerboss` | [`swim`] |
//! | `func_80801A10_changlerboss` | [`turn_to_waypoint`] |
//! | `func_80801AF0_changlerboss` | [`turn_to_player`] |
//! | `func_80801BC8_changlerboss` | [`rise`] |
//! | `func_80801C50_changlerboss` | [`boils_left`] |
//! | `func_80801CD8_changlerboss` | [`pulse`] |
//! | `func_80801D0C_changlerboss` | [`spawn_mouth_actor`] |
//! | `func_80801DA0_changlerboss` | [`spawn_lure`] |
//! | `func_80801E3C_changlerboss` | [`spit_flare`] |
//! | `func_80801F54_changlerboss` | [`blow_bubbles`] |
//! | `func_80802108_changlerboss` | [`spawn_jiggy`] |
//! | `func_808021E4_changlerboss` | [`shot`] |
//! | `func_80802210_changlerboss` | [`boss_shot::start`] |
//! | `func_80802288_changlerboss` | [`boss_shot::release`] |
//! | `func_808022C4_changlerboss` | [`update_hud`] |
//! | `func_80802340_changlerboss` | [`idle_particles`] |
//! | `func_80802430_changlerboss` | [`idle_particle`] |
//! | `func_808025AC_changlerboss` | [`pick_target_player`] |
//! | `func_808025EC_changlerboss` | [`update_points`] |
//! | `func_80802680_changlerboss` | [`burst_particles`] |
//! | `func_808027F8_changlerboss` | [`face_forward`] |
//!
//! The descriptor's spawn slot is `None`: the original has the framework's constructor there
//! (`func_80107C2C`, `spawn::construct_actor`). Its remove slot is empty.
//!
//! # Equivalence decisions
//!
//! - **\[O5\] Arguments nobody reads** are dropped: that of the message `SHOT` and that of
//!   `PRE_DRAW`.
//! - **\[O6\] Results.** The original declares results for [`pulse`], [`spawn_lure`] and
//!   [`idle_particle`] that no caller reads; the port has none.
//! - **His mouth without a pose.** [`blow_bubbles`] and [`idle_particle`] do not look at whether the
//!   model's point was found; the original then works with what lies on the stack, which the port
//!   does not model. It leaves the bubbles out (he need only be off the screen), and with them their
//!   random draws. For the particle this cannot happen: a drawn one of his kind has its points.
//! - **\[A\] Guards that are never hit.** A mouth actor, a lure or a flare that could not be
//!   spawned (the original writes through the null pointer), and a lure or a mouth actor that is
//!   gone when he needs it, stop the port.

use crate::actor_ids::{
    LORD_WOO_FAK_FAK, LORD_WOO_FAK_FAK_BUBBLE, LORD_WOO_FAK_FAK_DOOR, LORD_WOO_FAK_FAK_FLARE,
    LORD_WOO_FAK_FAK_LURE,
};
use crate::actors::bosses::mr_patch::boss_shot::{self, BossShotServices, HeldShot};
use crate::collectibles::dummy_jiggy::DUMMY_JIGGY;
use crate::interactables::{door, kind_data};
use crate::kind::{ActorInfo, Embeds, KindBlock, KindDataRef, KindEntry, KindState};
use crate::kind::{block, block_mut, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::angle::{pitch_and_yaw_between_points, turn_towards_damped};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::{approach, remap_clamped, remap_cosine_eased};
use bt_core::math::vec3::{Vec3, add_assign_direction, distance_squared, set_length, subtract};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::{marker_word, word_marker, word_of};
use bt_game_core::actors::framework::handlers::set_handlers_enabled;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::kit::marker::FoundProp;
use bt_game_core::actors::framework::markers::{
    HandlersRef, MarkerId, set_collidable, set_draw_layer,
};
use bt_game_core::actors::framework::messages::{
    Message, ReplyRef, send_to_actor_id, send_to_marker,
};
use bt_game_core::actors::framework::player_sense::forward_player_notice;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::spawn::{spawn_at_actor, spawn_at_point};
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::actors::player::state_machine::WalkPace;
use bt_game_core::actors::player::state_machine::drone::ArrivalHook;
use bt_game_core::actors::player::{ControlLock, PlayerSlot};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::subsystems::ui::intro_text::{IntroPlacement, SHOWING_FLAG};
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::vertex_instances::InstanceId;
use bt_render::particles::emitter::VelocityCone;
use bt_render::particles::manager::EmitterId;

/// The overlay `changlerboss`' place in the overlay table.
pub const OVERLAY: u16 = 339;
/// Where the descriptor lies: `D_80802EB4_changlerboss`.
pub const LORD_WOO_FAK_FAK_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_2EB4);

/// How many boils he has.
pub const BOILS: usize = 6;
/// How many parts of his model have a selector: 1 to this.
pub const PARTS: usize = 26;

/// His states: the entries of the kind's animations.
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// He rests until the player has walked in and heard him.
    pub const WAITING_FOR_PLAYER: AnimationIndex = AnimationIndex(1);
    /// He wakes.
    pub const WAKING: AnimationIndex = AnimationIndex(2);
    /// He glides from his home to the place of the talk.
    pub const GLIDING: AnimationIndex = AnimationIndex(3);
    /// He introduces himself, or greets who comes back.
    pub const GREETING: AnimationIndex = AnimationIndex(4);

    /// First phase: he waits before he sets out.
    pub const WAITING: AnimationIndex = AnimationIndex(5);
    /// He swims to a waypoint.
    pub const SWIMMING: AnimationIndex = AnimationIndex(6);
    /// He slows down and turns to the player.
    pub const TURNING: AnimationIndex = AnimationIndex(7);
    /// He spits flares.
    pub const SPITTING: AnimationIndex = AnimationIndex(8);
    /// A boil has been popped.
    pub const BOIL_POPPED: AnimationIndex = AnimationIndex(9);
    /// He talks about his first popped boil.
    pub const FIRST_BOIL_TALK: AnimationIndex = AnimationIndex(10);
    /// The last boil is gone: his eye opens.
    pub const EYE_OPENING: AnimationIndex = AnimationIndex(11);
    /// He talks about his eye.
    pub const EYE_TALK: AnimationIndex = AnimationIndex(12);

    /// Second phase: he waits before he sets out.
    pub const EYE_WAITING: AnimationIndex = AnimationIndex(13);
    /// He swims to a waypoint.
    pub const EYE_SWIMMING: AnimationIndex = AnimationIndex(14);
    /// He slows down and turns to the player.
    pub const EYE_TURNING: AnimationIndex = AnimationIndex(15);
    /// He blows bubbles.
    pub const BLOWING: AnimationIndex = AnimationIndex(16);
    /// He watches his bubbles.
    pub const WATCHING_BUBBLES: AnimationIndex = AnimationIndex(17);
    /// He spits a flare between the bubbles.
    pub const SPITTING_AT_BUBBLES: AnimationIndex = AnimationIndex(18);
    /// He spits a flare before he goes on.
    pub const EYE_SPITTING: AnimationIndex = AnimationIndex(19);
    /// The third hit has left its mark: he waits.
    pub const ENRAGED: AnimationIndex = AnimationIndex(20);
    /// He spits three flares.
    pub const ENRAGED_SPITTING: AnimationIndex = AnimationIndex(21);
    /// His eye has been hit.
    pub const EYE_HIT: AnimationIndex = AnimationIndex(22);
    /// He talks about the first hit.
    pub const EYE_HIT_TALK: AnimationIndex = AnimationIndex(23);

    /// The last hit.
    pub const BEATEN: AnimationIndex = AnimationIndex(24);
    /// He gives up.
    pub const DEFEATED_TALK: AnimationIndex = AnimationIndex(25);
    /// Beaten, he floats at the top of the cave.
    pub const FLOATING: AnimationIndex = AnimationIndex(26);
    /// He taunts the player.
    pub const TAUNTING: AnimationIndex = AnimationIndex(27);
    /// He has beaten the party.
    pub const REJOICING: AnimationIndex = AnimationIndex(28);
    /// His part in the ending's parade: he comes in, and stays.
    pub const PARADE_ENTRY: AnimationIndex = AnimationIndex(29);
    pub const PARADE: AnimationIndex = AnimationIndex(30);
}

/// The states of the light at his lure that he starts.
mod lure_states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    pub const LIT: AnimationIndex = AnimationIndex(2);
    pub const LIT_AT_ONCE: AnimationIndex = AnimationIndex(3);
}

/// The progress flags he reads and sets.
pub mod flags {
    use bt_game_core::subsystems::progress::GameFlag;

    /// The fight has begun once: next time the talk is short.
    pub const RETRY: GameFlag = GameFlag(0x1AF);
    /// He has been beaten.
    pub const DEFEATED: GameFlag = GameFlag(0x377);
}

/// The messages of his own, besides the catalogue's.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// A bubble has held the player until its end.
    pub const BUBBLE_TIMED_OUT: Message = Message(0x0A);
}

/// His texts.
mod texts {
    pub const START: u32 = 0x1027;
    pub const RETRY: u32 = 0x1028;
    pub const DEFEATED: u32 = 0x1029;
    pub const FIRST_BOIL: u32 = 0x102A;
    pub const EYE_SHOWN: u32 = 0x102B;
    pub const FIRST_EYE_HIT: u32 = 0x1036;
    /// Four taunts for who comes near, then three for who shoots at him once he is beaten.
    pub const IDLE_TAUNTS: u32 = 0x1037;
    pub const STRUCK_TAUNTS: u32 = 0x103B;
    pub const LAST_TAUNT: u32 = 0x103D;
    /// The line he is heard with while the player walks in.
    pub const INTRO: u32 = 0x103E;
    /// Whether to try the replay again.
    pub const REPLAY_DIED: u32 = 0xCEB;
}

/// The camera nodes of his shots.
mod shots {
    pub const WAKING: i32 = 0;
    pub const START: i32 = 0xA;
    pub const DOOR: i32 = 0xE;
    pub const RETRY: i32 = 0x12;
    pub const BEATEN: i32 = 0x16;
    pub const JIGGY: i32 = 0x19;
    pub const EYE_OPENING: i32 = 0x1C;
    pub const FIRST_HIT: i32 = 0x1E;
    pub const WALK_IN: i32 = 0x22;
}

/// A shot whose last view stays.
const HOLD: PodFlags = PodFlags::HOLD_AT_END;
/// A shot in which the player stands still.
const FREEZE: PodFlags = PodFlags::FREEZE_PLAYER;
/// Both.
const FREEZE_AND_HOLD: PodFlags = PodFlags(PodFlags::FREEZE_PLAYER.0 | PodFlags::HOLD_AT_END.0);
/// The shot of the last hit: the player stands still, and it stays relative to him.
const BEATEN_SHOT: PodFlags = PodFlags(FREEZE_AND_HOLD.0 | PodFlags::RELATIVE_TO_TARGET.0);
/// The shot of the jiggy follows it softly.
const JIGGY_SHOT: PodFlags = PodFlags(BEATEN_SHOT.0 | PodFlags::SMOOTH_LOOK_AT.0);

/// Dialog options and the speaker's picture.
const TALK: u32 = 0x106;
const TAUNT: u32 = 0x144;
const REPLAY_TALK: u32 = 0x146;
const SPEAKER: i16 = 0xB4;
/// The title shown when he glides in: the string file, the line and the timing.
const NAME_STRINGS: u16 = 0x18B9;
const NAME_LINE: i16 = 5;
const NAME_TIMING: u8 = 1;

/// The phases of the music's theme.
mod themes {
    pub const SILENT: u32 = 0;
    pub const TALK: u32 = 1;
    pub const FIGHT: u32 = 5;
}

/// What the actor asks itself to do once the actors have run (`AFTER_LOOP`).
mod later {
    pub const SPAWN_MOUTH_ACTOR: i32 = 0;
    pub const SPIT_FLARE: i32 = 1;
    pub const BLOW_BUBBLES: i32 = 2;
    pub const SPAWN_JIGGY: i32 = 3;
}

/// The replies: handled, and what a shot's end tells the camera.
const HANDLED: i32 = 1;
const SHOT_OVER: i32 = 3;
const NEXT_SHOT: i32 = 4;

/// The node props of his waypoints: their id and the first of their selectors.
const WAYPOINT_PROP: i32 = 0x154;
const FIRST_WAYPOINT_SELECTOR: i32 = 0x32;
/// The points of [`WooFakFak::waypoints`] besides the two he swims between: where the player
/// stands, where he floats once he is beaten, and where he talks.
const PLAYER_PLACE: usize = 2;
const FLOATING_PLACE: usize = 3;
const TALK_PLACE: usize = 4;

/// How fast the player is walked in.
const WALK_IN_PACE: WalkPace = WalkPace::SpeedAsDuration(300.0);
/// The way the player is brought into the state of standing.
const STAND: i32 = 1;
/// The weapons that do nothing to him.
const IGNORED_HIT_SOURCES: u32 = 0x40;
/// The hits his eye takes.
const EYE_HITS: i16 = 6;
/// The hit sections of the first boil (the others follow) and of the eye.
const FIRST_BOIL_SECTION: usize = 1;
const EYE_SECTION: usize = 8;

/// How long he glides to the place of the talk.
const GLIDE_TIME: f32 = 4.0;
/// How he turns: the share of the difference, and the angles in a second that he ignores and that
/// he turns at most.
const TURN_SHARE: f32 = 0.1;
const TURN_DEAD_ZONE: f32 = 2.0;
const TURN_SPEED: f32 = 60.0;
/// The angle within which he faces the player.
const AIMED: f32 = 8.0;
/// The speed he sets out with, that he swims with, and that after a hit in the eye.
const FIRST_SPEED: f32 = 10.0;
const SWIM_SPEED: f32 = 400.0;
const HURRIED_SPEED: f32 = 900.0;
const ACCELERATION: f32 = 600.0;
/// The squares of the distances within which he has reached a waypoint, sets out for the other one,
/// and taunts the player.
const REACHED_SQUARED: f32 = 160_000.0;
const TOO_NEAR_SQUARED: f32 = 640_000.0;
const TAUNT_RANGE_SQUARED: f32 = 1_960_000.0;
/// How fast he rises once he is beaten.
const RISE_SPEED: f32 = 120.0;
/// Below this many boils he spits two flares at a time.
const DOUBLE_FLARE_BOILS: usize = 4;

/// The points of his model: where the bubbles leave him, his lure, where the jiggy appears, and
/// his eye.
const MOUTH_POINT: i32 = 10;
const LURE_POINT: i32 = 0xB;
const EYE_POINT: i32 = 0xC;
/// The times of the animations at which a flare leaves him, and at which they are over.
const SPIT_TIME: f32 = 0.7;
const END_TIME: f32 = 0.999;
/// When he draws in water, and when the bubbles have left him.
const INHALE_TIME: f32 = 0.4;
const BLOWN_TIME: f32 = 0.75;
/// He blows on the frames whose number has none of these bits.
const BLOW_MASK: i32 = 3;

/// The render callbacks of his model, and what marks their light's handle.
const RENDER_CALLBACKS: i32 = 4;
const LIGHT_MARK: i32 = 0x3_0000;
/// His draw modes: before and in the first phase, and with an open eye.
const DRAWN_WITH_BOILS: i32 = 2;
const DRAWN_WITH_EYE: i32 = 1;
/// The mode his model is lit in.
const LIGHT_MODE: u32 = 3;
/// The mouth actor is drawn by him: the layer of what the cube grid does not draw.
const MOUTH_ACTOR_LAYER: DrawLayer = DrawLayer(2);

/// The animations in which bubbles rise from him.
const REST_ANIMATION: i32 = 0x3EC;
const SWIM_ANIMATION: i32 = 0x330;
const SPIT_ANIMATION: i32 = 0x33F;

/// How long a popped boil bleeds.
const BLEED_TIME: f32 = 2.0;
/// The transformations he does not aim at: this one bit.
const IGNORED_TRANSFORMATIONS: u32 = 0x400;
const JIGGY: CollectibleRef = CollectibleRef {
    category: CollectibleCategory::JIGGIES,
    index: 0x25,
};
/// The counter of his boils, then of his eye's hits.
const HITS_COUNTER: HudItem = HudItem(0xFE);
/// The fight's entry in the replay menu.
const REPLAY_ENTRY: i32 = 0x26;

/// What a boil looks like and whether a shot pops it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoilState(pub u8);

impl BoilState {
    pub const EXPOSED: Self = Self(0);
    pub const HIDDEN: Self = Self(1);
    pub const POPPED: Self = Self(2);
}

/// What the player has to hit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WooFakFakPhase(pub i16);

impl WooFakFakPhase {
    pub const BOILS: Self = Self(0);
    pub const EYE: Self = Self(1);
}

/// His data block 0 (0x130 bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct WooFakFak {
    /// Whether the parts 1 to 26 of his model are shown (+0x01).
    pub parts: [bool; PARTS],
    /// The boils (+0x1B).
    pub boils: [BoilState; BOILS],
    /// How long the popped boils still bleed (+0x24).
    pub burst_timers: [f32; BOILS],
    /// Where the boils (+0x3C) and the eye (+0x84) of the model drawn last are.
    pub boil_points: [Vec3; BOILS],
    pub eye_point: Vec3,
    /// The waypoint he swims to: 0 or 1 (+0x90).
    pub goal: usize,
    /// What the player has to hit (+0x92).
    pub phase: WooFakFakPhase,
    /// How many flares he still spits (+0x94).
    pub flares_left: i16,
    /// The hits his eye still takes (+0x96).
    pub eye_hits: i16,
    /// How fast he shall swim (+0x98).
    pub target_speed: f32,
    /// The light at his lure (+0x9C).
    pub lure: Option<MarkerId>,
    /// The jiggy he carries at his lure's end (+0xA0).
    pub mouth_actor: Option<MarkerId>,
    /// The two places he swims between, the player's, that of his defeat, and that of the talk
    /// (+0xA4).
    pub waypoints: [FoundProp; 5],
    /// Where he rests before the fight (+0x11C).
    pub home: Vec3,
    /// The player he aims at (+0x128).
    pub target_player: PlayerSlot,
    /// The theme starts when he is activated (+0x12A).
    pub music_pending: bool,
    /// He holds a camera shot (+0x12B).
    pub shot: HeldShot,
    /// The player has arrived (+0x12C).
    pub noticed: bool,
    /// His first line is over (+0x12D), and has begun (+0x12E).
    pub intro_ended: bool,
    pub intro_begun: bool,
    /// He swims away from a hit in the eye (+0x12F).
    pub hurried: bool,
}

impl Default for WooFakFak {
    /// The zeroed block.
    fn default() -> Self {
        let nowhere = FoundProp {
            position: Vec3::ZERO,
            selector: 0,
            yaw: 0.0,
            scale: 0.0,
        };
        WooFakFak {
            parts: [false; PARTS],
            boils: [BoilState::EXPOSED; BOILS],
            burst_timers: [0.0; BOILS],
            boil_points: [Vec3::ZERO; BOILS],
            eye_point: Vec3::ZERO,
            goal: 0,
            phase: WooFakFakPhase::BOILS,
            flares_left: 0,
            eye_hits: 0,
            target_speed: 0.0,
            lure: None,
            mouth_actor: None,
            waypoints: [nowhere; 5],
            home: Vec3::ZERO,
            target_player: PlayerSlot(0),
            music_pending: false,
            shot: HeldShot(false),
            noticed: false,
            intro_ended: false,
            intro_begun: false,
            hurried: false,
        }
    }
}

impl KindState for WooFakFak {}

impl Embeds<HeldShot> for WooFakFak {
    fn part(&self) -> &HeldShot {
        &self.shot
    }

    fn part_mut(&mut self) -> &mut HeldShot {
        &mut self.shot
    }
}

/// The state of the module: its ROM content and the point he offers as a target.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LordWooFakFakContent {
    pub data: LordWooFakFakData,
    /// `B_808030B0_changlerboss`: the exposed boil or the eye, the reply to
    /// [`Message::TARGET_POINTS`] ([`ReplyRef::WooFakFakTarget`]).
    pub target_point: Vec3,
}

/// His ROM content (`D_80802DA0_changlerboss` to `D_80803060_changlerboss`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LordWooFakFakData {
    /// He wakes, and comes in with the parade (`D_80802DA0`).
    pub waking_sound: SoundDesc,
    /// He is hit (`D_80802DAC`).
    pub hurt_sound: SoundDesc,
    /// His eye opens (`D_80802F44`).
    pub eye_sound: SoundDesc,
    /// The bubbles leave him (`D_80802F50`).
    pub blow_sound: SoundDesc,
    /// He draws in water (`D_80802F60`).
    pub inhale_sound: SoundDesc,
    /// A boil pops (`D_80802F70`).
    pub pop_sound: SoundDesc,
    /// The last hit (`D_80802F80`).
    pub beaten_sound: SoundDesc,
    /// The parts of the model that show a boil, by boil and [`BoilState`]; each list ends with -1
    /// (`D_80802F8C`).
    pub boil_parts: [[[i16; 3]; 3]; BOILS],
    /// He swims (`D_80802FF8`).
    pub swim_sound: SoundDesc,
    /// The bubbles that rise from his mouth (`D_80803008`).
    pub mouth_bubbles: ParticleScriptRef,
    /// The points of the model where the boils are (`D_80803054`).
    pub boil_points: [i16; BOILS],
    /// A popped boil bleeds (`D_80803060`).
    pub bleeding: ParticleScriptRef,
}

/// What Lord Woo Fak Fak asks of the world besides the actors, the content and the camera shot: one
/// method per original callee whose port item's bound lies outside `ActorWorld` (rule 19a).
pub trait LordWooFakFakServices: BossShotServices + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800D8FF8`: the frame's time in seconds (`FrameTime::delta`; bound `EngineWorld`).
    fn frame_delta(&mut self) -> f32;
    /// `func_800D9078`: counts a timer down by the frame's time; whether it ran out
    /// (`FrameTime::step_timer`; bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_800D90A4`: as [`step_timer`](Self::step_timer), but a timer that has run out before
    /// counts too (`FrameTime::step_timer_or_expire`; bound `EngineWorld`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;
    /// `func_8001210C`: the bits of a mask in the frame's number (`FrameCounter::masked`; bound
    /// `EngineWorld`).
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC128`: a whole number from the lower bound up to, but not including, the upper one
    /// (`Rng::next_int_in`; bound `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;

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
    /// `func_800D2770`: sets a counter of the HUD, its display too, at once (`Counters::set_now`;
    /// bound `UiState`).
    fn set_counter_now(&mut self, item: HudItem, value: i32);
    /// `func_800D10D4`: spawns a collectible at once (`registry::spawn_collectible_now`; bound
    /// `CollectibleServices`).
    fn spawn_collectible_now(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    ) -> Option<MarkerId>;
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
    /// `func_8010D290`: the first player in play without one of the transformations
    /// (`player_sense::first_player_outside_transformations`; bound `PlayerWorld + PartyWorld`).
    fn first_player_outside_transformations(&mut self, transformations: u32) -> Option<PlayerSlot>;
    /// `func_800F6438`: whether a player is in play (`queries::is_present`; bound `PlayersState`).
    fn is_present(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F5A00`: where a player is (`Player::position`; `PlayerWorld::player_position_of`).
    fn player_position_of(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8010D640`: where the main player is, or the camera without one or in a cutscene
    /// (`player_sense::player_or_camera_position_in_play`; bound `ActorWorld + PlayerWorld +
    /// CutsceneWorld + ViewWorld`).
    fn player_or_camera_position_in_play(&mut self) -> Vec3;
    /// `func_800F608C`: brings a player into a state (`requests::force_state`; bound `SendBounds`).
    fn force_state(&mut self, player: PlayerSlot, way: i32);
    /// `func_800F8294`: places a player (`lifecycle::place`; bound `PlayersState + LifecycleWorld +
    /// CameraWorld`).
    fn place(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F82D4`: locks or frees a player's control (`Player::set_control_lock`; bound
    /// `PlayersState`).
    fn set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock);
    /// `func_800F497C`: lets a player's drone walk start again (`Drone::reset_walk`; bound
    /// `PartyWorld`).
    fn reset_drone_walk(&mut self, player: PlayerSlot);
    /// `func_800F49D4`: the hook a player's drone calls on arrival, and its argument
    /// (`Drone::set_on_arrival`; `PlayerWorld::set_drone_on_arrival`).
    fn set_drone_on_arrival(
        &mut self,
        player: PlayerSlot,
        hook: Option<ArrivalHook<Self>>,
        argument: i32,
    );
    /// `func_800F4AC0`: has a player's drone walk to a target (`drone::walk_to`; bound
    /// `DroneBounds + PlayerPositionWorld`).
    fn walk_to(&mut self, player: PlayerSlot, target: &Vec3, pace: WalkPace);
    /// `_plcamera_entrypoint_8`: puts a player's camera behind the player
    /// (`player_camera::place_player_camera_behind`; bound `PlayerCameraServices`).
    fn place_player_camera_behind(&mut self, player: PlayerSlot);

    /// `_subaddiemarker_entrypoint_1`: the node props with an id and a selector
    /// (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`).
    fn props_of_id_and_selector(&mut self, id: i32, selector: i32) -> Vec<FoundProp>;
    /// `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `_subaddieDll_entrypoint_0`: takes an actor out of the cube grid
    /// (`kit::util::leave_cube_grid`; bound `ActorWorld + PhysicsWorld + SpatialWorld +
    /// TriggerWorld + EngineWorld`).
    fn leave_cube_grid(&mut self, actor: ActorIndex);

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
    /// `func_80102320`: whether the animation's time lies between two (`playback::timer_within`;
    /// bound `AnimationWorld`).
    fn timer_within(&mut self, actor: ActorIndex, start: f32, end: f32) -> bool;
    /// `func_801022E4`: the animation that plays (`playback::animation_id`; bound
    /// `AnimationWorld`).
    fn animation_id(&mut self, actor: ActorIndex) -> i32;
    /// `func_8010B990`: moves an actor (`steps::move_actor`; bound `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);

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
    /// `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound
    /// `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);

    /// `func_800B53A4`: a new emitter for so many particles (`EmitterManager::add`;
    /// `ParticleWorld::add_emitter`).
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
    /// `func_800BA568`: the height above which an emitter's particles end
    /// (`EmitterSettings::set_max_y`; bound `ParticleWorld`).
    fn set_max_y(&mut self, emitter: EmitterId, max_y: i16);
    /// `func_800BA7C4`: the sizes an emitter's particles start with
    /// (`EmitterSettings::set_start_size_range`; bound `ParticleWorld`).
    fn set_start_size_range(&mut self, emitter: EmitterId, min: f32, max: f32);
    /// `func_800BA7FC`: the sizes they end with (`EmitterSettings::set_end_size_range`; bound
    /// `ParticleWorld`).
    fn set_end_size_range(&mut self, emitter: EmitterId, min: f32, max: f32);
    /// `func_800BA994`: the cone an emitter's particles fly into
    /// (`EmitterSettings::set_velocity_cone`; bound `ParticleWorld`).
    fn set_velocity_cone(&mut self, emitter: EmitterId, cone: VelocityCone);
    /// `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);

    /// `_subaddieskeleton_entrypoint_2`: a point of the model drawn in this frame
    /// (`kit::skeleton::drawn_point`; bound `ActorWorld + EngineWorld`).
    fn drawn_point(&mut self, marker: MarkerId, point: i32) -> Option<Vec3>;
    /// `func_80103DFC`: the middle of an actor's model (`metrics::model_centre`; bound `ActorWorld +
    /// ModelWorld`).
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_801015D0`: prepares the draw of an actor's model as for any kind
    /// (`model_draw::standard_pre_draw`; bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_80101870`: draws an actor as any kind (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_801018A4`: draws an actor's model, which the kind prepares when it gets
    /// [`Message::PRE_DRAW`] (`model_draw::draw_with_message_setup`; bound `DrawWorld +
    /// ManagerWorld`).
    fn draw_with_message_setup(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_800DF660`: the callbacks of the next draw and their arguments
    /// (`DrawSettings::set_render_callbacks`; bound `ModelRenderWorld`).
    fn set_render_callbacks(
        &mut self,
        callback_set: i32,
        argument_1: i32,
        argument_2: i32,
        env_alpha: i32,
    );
    /// `func_80100AC4` with `func_800DF720`: the packed vertices of the next draw
    /// (`ModelRenderWorld::set_packed_vertices_of`; bound `ModelRenderWorld`).
    fn set_packed_vertices_of(&mut self, instance: Option<InstanceId>);
    /// `func_800DF744`: selects what a part of the drawn model shows
    /// (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
}

/// The kind of this module, with the actor id it is registered under.
pub fn lord_woo_fak_fak_kinds<W: LordWooFakFakServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        LORD_WOO_FAK_FAK,
        KindEntry {
            data: LORD_WOO_FAK_FAK_DATA,
            info: lord_woo_fak_fak_info::<W>,
        },
    )]
}

/// Lord Woo Fak Fak's descriptor.
#[doc(alias = "changlerboss_entrypoint_0")]
pub fn lord_woo_fak_fak_info<W: LordWooFakFakServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: LORD_WOO_FAK_FAK,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(woo_fak_fak_block), None],
        ..ActorInfo::default()
    }
}

/// His block 0, made when the actor is.
fn woo_fak_fak_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(WooFakFak::default());
    block
}

/// His block, to read.
fn boss<W: ActorWorld>(world: &W, actor: ActorIndex) -> &WooFakFak {
    block(world, actor, 0)
}

/// His block, to change.
fn boss_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut WooFakFak {
    block_mut(world, actor, 0)
}

/// His ROM content.
fn data<W: ContentWorld>(world: &W) -> &LordWooFakFakData {
    &world.content().bosses.lord_woo_fak_fak.data
}

/// His state.
fn state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

fn position<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

fn set_position<W: ActorWorld>(world: &mut W, actor: ActorIndex, position: Vec3) {
    world.actors_mut().get_mut(actor).position = position;
}

fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    let marker = world.actors().get(actor).marker;
    marker.expect("lord woo fak fak has a marker")
}

/// The actor of a marker he keeps.
fn actor_of<W: ActorWorld>(world: &W, marker: MarkerId) -> ActorIndex {
    world.actors().of_marker(world.markers(), marker)
}

fn drawn_this_frame<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).activity.drawn_this_frame()
}

fn set_draw_mode<W: ActorWorld>(world: &mut W, actor: ActorIndex, mode: i32) {
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_draw_mode(mode);
}

/// Whether hits reach him.
fn set_hittable<W: ActorWorld>(world: &mut W, actor: ActorIndex, hittable: bool) {
    set_handlers_enabled(world.framework_mut(), actor, hittable);
}

fn set_timer<W: ActorWorld>(world: &mut W, actor: ActorIndex, seconds: f32) {
    world.actors_mut().get_mut(actor).timer = seconds;
}

/// Sets his timer to a random time.
fn set_random_timer<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    low: f32,
    high: f32,
) {
    let seconds = world.next_float_in(low, high);
    set_timer(world, actor, seconds);
}

/// Counts his timer down; whether it has just run out.
fn step_timer<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let has_run_out = world.step_timer(&mut timer);
    set_timer(world, actor, timer);
    has_run_out
}

/// He says something.
fn say<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, text: u32, options: u32) {
    let this = world.actors().get(actor);
    let (marker, position) = (this.marker, this.position);
    world.start_dialog(marker, text, options, &position, SPEAKER);
}

/// A sound of his, from where he is.
fn play<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, sound: SoundDesc) {
    let position = position(world, actor);
    world.play_one_shot(actor, Some(&position), sound);
}

/// As [`play`], when his animation passes a time.
fn play_at<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    sound: SoundDesc,
    time: f32,
) {
    let position = position(world, actor);
    world.play_one_shot_at(actor, Some(&position), sound, time);
}

/// The hook of the player's walk: the notice goes to the marker the walk was given.
fn player_arrived<W: LordWooFakFakServices>(world: &mut W, marker: i32, player: PlayerSlot) {
    let marker = word_marker(marker as u32).expect("the walk was given lord woo fak fak's marker");
    forward_player_notice(world, marker, player.0);
}

/// Lord Woo Fak Fak's first update: his places, and the scene the map starts with. That is the
/// ending's parade, the cave of the beaten boss, the short talk of a retry, or the walk in.
#[doc(alias = "func_80800018_changlerboss")]
pub fn first_update<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.territory.set_sounds_are_positional(true);
    this.presentation.set_light_mode(LIGHT_MODE);
    boss_mut(world, actor).home = position(world, actor);
    for (point, selector) in (0..5).zip(FIRST_WAYPOINT_SELECTOR..) {
        let props = world.props_of_id_and_selector(WAYPOINT_PROP, selector);
        if let Some(prop) = props.first() {
            boss_mut(world, actor).waypoints[point] = *prop;
        }
    }
    let this = boss_mut(world, actor);
    this.goal = 1;
    this.lure = None;
    this.mouth_actor = None;
    this.phase = WooFakFakPhase::BOILS;
    this.eye_hits = EYE_HITS;
    for boil in 0..BOILS {
        set_boil_state(world, actor, boil, BoilState::HIDDEN);
    }
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.ignore_hit_sources(IGNORED_HIT_SOURCES);

    let player = world.main_player();
    if world.ending_cutscene_runs() {
        let place = boss(world, actor).waypoints[TALK_PLACE].position;
        set_position(world, actor, place);
        world.play_animation(actor, states::PARADE_ENTRY);
        set_draw_mode(world, actor, DRAWN_WITH_EYE);
        let sound = data(world).waking_sound;
        play(world, actor, sound);
    } else if world.progress_flag(flags::DEFEATED) {
        set_draw_mode(world, actor, DRAWN_WITH_EYE);
        set_collidable(world, actor, true);
        set_state(world, actor, states::FLOATING);
        let place = boss(world, actor).waypoints[FLOATING_PLACE];
        let this = world.actors_mut().get_mut(actor);
        this.position = place.position;
        this.rotation.y = place.yaw;
        world.show_map_intro_text(true);
    } else {
        set_draw_mode(world, actor, DRAWN_WITH_BOILS);
        set_timer(world, actor, 2.0);
        if world.progress_flag(flags::RETRY) {
            start_retry(world, actor, player);
        } else {
            walk_player_in(world, actor, player);
        }
    }
}

/// The player comes back after a defeat: they stand before him at once, and the talk is short.
fn start_retry<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let waypoints = boss(world, actor).waypoints;
    set_position(world, actor, waypoints[TALK_PLACE].position);
    set_state(world, actor, states::GREETING);
    world.force_state(player, STAND);
    world.place(player, &waypoints[PLAYER_PLACE].position);
    say(world, actor, texts::RETRY, TALK);
    shot(world, actor, shots::RETRY, FREEZE_AND_HOLD);
    boss_mut(world, actor).music_pending = true;
}

/// The player swims in; he is told of the arrival ([`Message::PLAYER_NOTICE`]).
fn walk_player_in<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    world.force_state(player, STAND);
    world.reset_drone_walk(player);
    let marker = marker_word(marker_of(world, actor)) as i32;
    world.set_drone_on_arrival(player, Some(player_arrived::<W>), marker);
    let place = boss(world, actor).waypoints[PLAYER_PLACE].position;
    world.walk_to(player, &place, WALK_IN_PACE);
    shot(world, actor, shots::WALK_IN, HOLD);
    world.show_map_intro_text(true);
}

/// Lord Woo Fak Fak's update.
#[doc(alias = "func_808002E0_changlerboss")]
pub fn update<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let target = pick_target_player(world);
    boss_mut(world, actor).target_player = target;
    let player_position = if world.is_present(target) != 0 {
        world.player_position_of(target)
    } else {
        world.player_or_camera_position_in_play()
    };
    update_points(world, actor);
    burst_particles(world, actor);
    update_hud(world, actor);
    idle_particles(world, actor);
    if drawn_this_frame(world, actor)
        && let Some(mouth_actor) = boss(world, actor).mouth_actor
    {
        hang_on_lure(world, actor, mouth_actor);
    }

    match state(world, actor) {
        states::WAITING_FOR_PLAYER => update_waiting_for_player(world, actor),
        states::WAKING => {
            if world.is_stopped(actor) {
                set_state(world, actor, states::GLIDING);
            }
        }
        states::GLIDING => {
            let arrives = step_timer(world, actor);
            let timer = world.actors().get(actor).timer;
            let way = remap_cosine_eased(timer, 0.0, GLIDE_TIME, 1.0, 0.0);
            let this = boss(world, actor);
            let (home, place) = (this.home, this.waypoints[TALK_PLACE].position);
            let this = world.actors_mut().get_mut(actor);
            lerp(&mut this.position, &home, &place, way);
            if arrives {
                set_state(world, actor, states::GREETING);
                say(world, actor, texts::START, TALK);
                shot(world, actor, shots::START, FREEZE_AND_HOLD);
            }
        }
        states::GREETING => {
            let drawn = drawn_this_frame(world, actor);
            set_collidable(world, actor, drawn);
        }
        state if state.0 < states::EYE_WAITING.0 => update_boil_fight(world, actor, state),
        state if state.0 < states::BEATEN.0 => update_eye_fight(world, actor, state),
        states::BEATEN => {
            if world.is_stopped(actor) {
                set_state(world, actor, states::DEFEATED_TALK);
            }
        }
        states::DEFEATED_TALK => rise(world, actor),
        states::FLOATING => {
            rise(world, actor);
            taunt_who_is_near(world, actor, &player_position);
        }
        states::PARADE_ENTRY if world.is_stopped(actor) => {
            world.play_animation(actor, states::PARADE);
        }
        _ => {}
    }
}

/// He rests until the player has arrived and his first line is over.
fn update_waiting_for_player<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let drawn = drawn_this_frame(world, actor);
    set_collidable(world, actor, drawn);
    if step_timer(world, actor) {
        let door = LORD_WOO_FAK_FAK_DOOR.0.into();
        send_to_actor_id(world, door, door::messages::CLOSE, 0);
    }
    if !world.progress_flag(SHOWING_FLAG) && !boss(world, actor).intro_begun {
        boss_mut(world, actor).intro_begun = true;
        say(world, actor, texts::INTRO, TAUNT);
    }
    let this = boss(world, actor);
    if this.noticed && this.intro_ended {
        let player = world.main_player();
        world.set_control_lock(player, ControlLock::NONE);
        set_state(world, actor, states::WAKING);
    }
}

/// The first phase, in which the player shoots at his boils.
fn update_boil_fight<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    match state {
        states::WAITING => {
            turn_to_waypoint(world, actor);
            if step_timer(world, actor) {
                set_state(world, actor, states::SWIMMING);
            }
        }
        states::SWIMMING => {
            turn_to_waypoint(world, actor);
            if swim(world, actor) {
                set_state(world, actor, states::TURNING);
            }
        }
        states::TURNING => {
            swim(world, actor);
            if turn_to_player(world, actor) {
                set_state(world, actor, states::SPITTING);
            }
        }
        states::SPITTING => update_spitting(world, actor, states::WAITING),
        states::BOIL_POPPED => {
            if world.is_stopped(actor) {
                match boils_left(world, actor) {
                    0 => set_state(world, actor, states::EYE_OPENING),
                    5 => {
                        say(world, actor, texts::FIRST_BOIL, TALK);
                        set_state(world, actor, states::FIRST_BOIL_TALK);
                    }
                    _ => {
                        expose_random_boil(world, actor);
                        set_state(world, actor, states::SWIMMING);
                    }
                }
            }
        }
        states::EYE_OPENING if step_timer(world, actor) => {
            let sound = data(world).eye_sound;
            play(world, actor, sound);
            set_draw_mode(world, actor, DRAWN_WITH_EYE);
            let this = world.actors_mut().get_mut(actor);
            this.presentation.set_blink_state(1);
            this.presentation.set_blink_step(3);
            set_state(world, actor, states::EYE_TALK);
        }
        _ => {}
    }
}

/// The second phase, in which the player shoots at his eye.
fn update_eye_fight<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    match state {
        states::EYE_WAITING => {
            if step_timer(world, actor) {
                set_state(world, actor, states::EYE_SWIMMING);
            }
        }
        states::EYE_SWIMMING => {
            turn_to_waypoint(world, actor);
            if swim(world, actor) {
                set_state(world, actor, states::EYE_TURNING);
            }
        }
        states::EYE_TURNING => {
            swim(world, actor);
            if turn_to_player(world, actor) {
                set_state(world, actor, states::BLOWING);
            }
        }
        states::BLOWING => {
            let time = world.animation_timer(actor);
            let data = data(world);
            let (inhale, blow) = (data.inhale_sound, data.blow_sound);
            play_at(world, actor, inhale, INHALE_TIME);
            play_at(world, actor, blow, BLOWN_TIME);
            if (INHALE_TIME..=BLOWN_TIME).contains(&time) {
                pulse(world, actor);
            }
            turn_to_player(world, actor);
            if world.is_stopped(actor) {
                set_state(world, actor, states::SPITTING_AT_BUBBLES);
                boss_mut(world, actor).flares_left = 2;
            }
        }
        states::WATCHING_BUBBLES => {
            turn_to_player(world, actor);
            if boss(world, actor).flares_left == 0 && !has_bubbles(world) {
                set_state(world, actor, states::EYE_WAITING);
            }
            if step_timer(world, actor) && boss(world, actor).flares_left > 0 {
                set_state(world, actor, states::SPITTING_AT_BUBBLES);
            }
        }
        states::SPITTING_AT_BUBBLES => {
            turn_to_player(world, actor);
            if world.has_passed(actor, SPIT_TIME) {
                world.defer_message(actor, later::SPIT_FLARE as u32);
            }
            if world.is_stopped(actor) {
                let next = if was_last_flare(world, actor) && !has_bubbles(world) {
                    states::EYE_WAITING
                } else {
                    states::WATCHING_BUBBLES
                };
                set_state(world, actor, next);
            }
        }
        states::EYE_SPITTING | states::ENRAGED_SPITTING => {
            update_spitting(world, actor, states::EYE_WAITING);
        }
        states::ENRAGED => {
            turn_to_player(world, actor);
            if step_timer(world, actor) {
                set_state(world, actor, states::ENRAGED_SPITTING);
            }
        }
        states::EYE_HIT if world.is_stopped(actor) => {
            let this = boss_mut(world, actor);
            this.hurried = true;
            if this.eye_hits == EYE_HITS - 1 {
                say(world, actor, texts::FIRST_EYE_HIT, TALK);
                set_state(world, actor, states::EYE_HIT_TALK);
            } else {
                set_hittable(world, actor, false);
                set_state(world, actor, states::EYE_SPITTING);
            }
        }
        _ => {}
    }
}

/// He spits a flare at the player each time the animation comes round; after the last one he goes
/// on.
fn update_spitting<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    next: AnimationIndex,
) {
    turn_to_player(world, actor);
    if world.has_passed(actor, SPIT_TIME) {
        world.defer_message(actor, later::SPIT_FLARE as u32);
    }
    if world.has_passed(actor, END_TIME) && was_last_flare(world, actor) {
        set_state(world, actor, next);
    }
}

/// Counts a flare; whether it was the last one.
fn was_last_flare<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let this = boss_mut(world, actor);
    this.flares_left = this.flares_left.wrapping_sub(1);
    this.flares_left == 0
}

/// Whether a bubble of his is still there.
fn has_bubbles<W: ActorWorld>(world: &W) -> bool {
    first_of_id(world.framework(), LORD_WOO_FAK_FAK_BUBBLE.0.into()).is_some()
}

/// Beaten, he taunts the player who comes near, once in a while.
fn taunt_who_is_near<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    player_position: &Vec3,
) {
    if boss(world, actor).shot.0 {
        return;
    }
    let mut timer = world.actors().get(actor).timer;
    let is_time = world.step_timer_or_expire(&mut timer);
    set_timer(world, actor, timer);
    let distance = distance_squared(&position(world, actor), player_position);
    if is_time && distance < TAUNT_RANGE_SQUARED {
        let line = world.next_int_in(0, 4) as u32;
        say(world, actor, texts::IDLE_TAUNTS + line, TAUNT);
        set_state(world, actor, states::TAUNTING);
    }
}

/// Lord Woo Fak Fak's messages.
#[doc(alias = "func_80800B7C_changlerboss")]
pub fn on_message<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => match argument {
            later::SPAWN_MOUTH_ACTOR => spawn_mouth_actor(world, actor),
            later::SPIT_FLARE => spit_flare(world, actor),
            later::BLOW_BUBBLES => blow_bubbles(world, actor),
            later::SPAWN_JIGGY => spawn_jiggy(world, actor),
            _ => {}
        },
        Message::DIALOG_ENDED => {
            on_dialog_ended(world, actor, argument >> 16, i32::from(argument as i16));
        }
        Message::SHOT_END => return on_shot_end(world, actor, argument),
        Message::SHOT => on_shot(world, actor),
        messages::BUBBLE_TIMED_OUT => {
            if state(world, actor) == states::WATCHING_BUBBLES {
                set_state(world, actor, states::EYE_SPITTING);
            }
        }
        Message::MAP_LOADED => {
            if !world.progress_flag(flags::DEFEATED) || world.ending_cutscene_runs() {
                spawn_lure(world, actor);
            }
        }
        Message::PLAYER_NOTICE => {
            boss_mut(world, actor).noticed = true;
            let player = world.main_player();
            world.set_control_lock(player, ControlLock::LISTENING);
        }
        Message::ACTIVATED => {
            if !world.progress_flag(flags::DEFEATED) {
                world.defer_message(actor, later::SPAWN_MOUTH_ACTOR as u32);
            }
            if boss(world, actor).music_pending {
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
            set_state(world, actor, states::REJOICING);
        }
        Message::TARGET_POINTS => return answer_target_points(world, actor),
        Message::PRE_DRAW => pre_draw(world, actor),
        _ => return 0,
    }
    HANDLED
}

/// A camera shot has come to its end: after the jiggy the door opens before the camera.
fn on_shot_end<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, node: i32) -> i32 {
    match node {
        shots::JIGGY => {
            let door = LORD_WOO_FAK_FAK_DOOR.0.into();
            send_to_actor_id(world, door, door::messages::OPEN, 0);
            shot(world, actor, shots::DOOR, FREEZE);
            return NEXT_SHOT;
        }
        shots::DOOR => boss_mut(world, actor).shot = HeldShot(false),
        _ => {}
    }
    SHOT_OVER
}

/// Where he can be hit, for who aims at him: the exposed boil or the eye. Nowhere before he has
/// been drawn, and once he is beaten.
fn answer_target_points<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) -> i32 {
    if !drawn_this_frame(world, actor) || world.progress_flag(flags::DEFEATED) {
        return 0;
    }
    let this = boss(world, actor);
    let point = if this.phase == WooFakFakPhase::BOILS {
        let exposed = this.boils.iter().position(|&b| b == BoilState::EXPOSED);
        match exposed {
            Some(boil) => this.boil_points[boil],
            None => return 0,
        }
    } else {
        this.eye_point
    };
    world.content_mut().bosses.lord_woo_fak_fak.target_point = point;
    let target = Some(ReplyRef::WooFakFakTarget);
    world.replies_mut().set_pointer(target);
    1
}

/// Prepares the draw of his model: the parts that show his boils, and the light of his lure, whose
/// handle the lure's actor keeps in the word of its target yaw.
#[doc(alias = "func_80800F14_changlerboss")]
pub fn pre_draw<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let parts = boss(world, actor).parts;
    for (part, shown) in (1..).zip(parts) {
        world.set_part_selector(part, shown.into());
    }
    world.standard_pre_draw(actor);
    let mut light = 0;
    if let Some(lure) = boss(world, actor).lure {
        let lure = world.actors().get(actor_of(world, lure));
        if lure.lifecycle.visible() {
            light = word_of(lure.target_yaw);
        }
    }
    let this = world.actors().get(actor);
    let (alpha, instance) = (this.alpha(), this.vertex_instance);
    let light = (light & 0xFFFF) | LIGHT_MARK;
    world.set_render_callbacks(RENDER_CALLBACKS, light, 0, alpha.into());
    world.set_packed_vertices_of(instance);
}

/// Draws the jiggy at his lure's end, then him, and moves the light to where his lure now is.
#[doc(alias = "func_80800FEC_changlerboss")]
pub fn draw<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if let Some(mouth_actor) = boss(world, actor).mouth_actor {
        let mouth_actor = actor_of(world, mouth_actor);
        world.set_standard_draw(mouth_actor, list);
    }
    world.draw_with_message_setup(actor, list);
    if let Some(lure) = boss(world, actor).lure {
        hang_on_lure(world, actor, lure);
    }
}

/// Moves an actor to the end of his lure, if he has a pose.
fn hang_on_lure<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, hung: MarkerId) {
    let marker = marker_of(world, actor);
    if let Some(point) = world.drawn_point(marker, LURE_POINT) {
        let hung = actor_of(world, hung);
        set_position(world, hung, point);
    }
}

/// A shot has hit him: an exposed boil pops, or his eye takes a hit. Beaten, he only taunts.
#[doc(alias = "func_80801070_changlerboss")]
pub fn on_shot<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let section = world.markers().get(marker_of(world, actor)).contact_kind() as usize;
    if world.progress_flag(flags::DEFEATED) {
        if state(world, actor) == states::FLOATING {
            let line = world.next_int_in(0, 3) as u32;
            say(world, actor, texts::STRUCK_TAUNTS + line, TAUNT);
            set_state(world, actor, states::TAUNTING);
        }
    } else if boss(world, actor).phase == WooFakFakPhase::BOILS {
        if let Some(boil) = section.checked_sub(FIRST_BOIL_SECTION)
            && boss(world, actor).boils.get(boil) == Some(&BoilState::EXPOSED)
        {
            pop_boil(world, actor, boil);
        }
    } else if section == EYE_SECTION {
        hit_eye(world, actor);
    }
}

/// A boil pops; the first one is shown.
fn pop_boil<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex, boil: usize) {
    set_boil_state(world, actor, boil, BoilState::POPPED);
    set_state(world, actor, states::BOIL_POPPED);
    boss_mut(world, actor).burst_timers[boil] = BLEED_TIME;
    let data = data(world);
    let (hurt, pop) = (data.hurt_sound, data.pop_sound);
    play(world, actor, hurt);
    let point = boss(world, actor).boil_points[boil];
    world.play_one_shot(actor, Some(&point), pop);
    if boils_left(world, actor) == BOILS - 1 {
        show_first_hit(world, actor);
    }
}

/// His eye takes a hit: the first is shown, the third enrages him, the last one beats him.
fn hit_eye<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let this = boss_mut(world, actor);
    this.eye_hits = this.eye_hits.wrapping_sub(1);
    match this.eye_hits {
        0 => {
            set_hittable(world, actor, false);
            set_state(world, actor, states::BEATEN);
            return;
        }
        3 => {
            set_state(world, actor, states::ENRAGED);
            boss_mut(world, actor).flares_left = 3;
            return;
        }
        5 => show_first_hit(world, actor),
        _ => {}
    }
    set_state(world, actor, states::EYE_HIT);
    let sound = data(world).hurt_sound;
    play(world, actor, sound);
}

/// The first hit of a phase: he faces forward for the camera and nothing hits him.
fn show_first_hit<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    set_hittable(world, actor, false);
    face_forward(world, actor);
    shot(world, actor, shots::FIRST_HIT, FREEZE_AND_HOLD);
}

/// Starts the animation of a state and does what the state begins with.
///
/// # Panics
///
/// "lord woo fak fak: no lure to light" if he wakes without one (the original reads through the
/// null pointer).
#[doc(alias = "func_808012E0_changlerboss")]
pub fn set_state<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    world.play_animation(actor, state);
    match state {
        states::WAKING => {
            let sound = data(world).waking_sound;
            play(world, actor, sound);
            world.set_theme_phase(themes::TALK);
            shot(world, actor, shots::WAKING, FREEZE_AND_HOLD);
            let lure = boss(world, actor).lure;
            let lure = lure.expect("lord woo fak fak: no lure to light");
            let lure = actor_of(world, lure);
            world.play_animation(lure, lure_states::LIT);
        }
        states::GLIDING => {
            let placement = IntroPlacement::LowCentre;
            world.show_intro_text(NAME_STRINGS, NAME_LINE, NAME_TIMING, placement);
            set_timer(world, actor, GLIDE_TIME);
        }
        states::WAITING => set_random_timer(world, actor, 4.0, 6.0),
        states::SWIMMING | states::EYE_SWIMMING => {
            let position = position(world, actor);
            let this = boss_mut(world, actor);
            let goal = this.waypoints[this.goal].position;
            if distance_squared(&position, &goal) < TOO_NEAR_SQUARED {
                this.goal ^= 1;
            }
            set_hittable(world, actor, true);
            start_swim(world, actor);
        }
        states::TURNING | states::EYE_TURNING => {
            let this = boss_mut(world, actor);
            this.goal ^= 1;
            this.target_speed = 0.0;
        }
        states::EYE_WAITING => set_random_timer(world, actor, 2.0, 3.0),
        states::SPITTING => {
            let is_hurt = boils_left(world, actor) < DOUBLE_FLARE_BOILS;
            boss_mut(world, actor).flares_left = if is_hurt { 2 } else { 1 };
        }
        states::EYE_OPENING => {
            set_timer(world, actor, 2.0);
            face_forward(world, actor);
            shot(world, actor, shots::EYE_OPENING, FREEZE_AND_HOLD);
            world.set_counter_now(HITS_COUNTER, 0);
        }
        states::EYE_TALK => say(world, actor, texts::EYE_SHOWN, TALK),
        states::WATCHING_BUBBLES => set_timer(world, actor, 2.0),
        states::EYE_SPITTING => boss_mut(world, actor).flares_left = 1,
        states::ENRAGED => set_random_timer(world, actor, 1.5, 2.5),
        states::BEATEN => {
            world.set_theme_phase(themes::SILENT);
            let sound = data(world).beaten_sound;
            play(world, actor, sound);
            face_forward(world, actor);
            shot(world, actor, shots::BEATEN, BEATEN_SHOT);
        }
        states::DEFEATED_TALK => say(world, actor, texts::DEFEATED, TALK),
        states::FLOATING => {
            set_hittable(world, actor, true);
            set_random_timer(world, actor, 5.0, 8.0);
        }
        states::EYE_HIT | states::TAUNTING | states::REJOICING => {
            set_hittable(world, actor, false);
        }
        _ => {}
    }
}

/// Exposes, hides or pops a boil, and shows the parts of his model that belong to that.
#[doc(alias = "func_808015F4_changlerboss")]
pub fn set_boil_state<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    boil: usize,
    state: BoilState,
) {
    let lists = data(world).boil_parts[boil];
    let this = boss_mut(world, actor);
    this.boils[boil] = state;
    for (list_state, list) in (0..).zip(lists) {
        for part in list.into_iter().take_while(|&part| part != -1) {
            this.parts[part as usize - 1] = BoilState(list_state) == state;
        }
    }
}

/// Exposes one of the hidden boils. The caller sees to it that there is one: the search has no
/// other end.
#[doc(alias = "func_808016A8_changlerboss")]
pub fn expose_random_boil<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let boil = loop {
        let boil = world.next_int_in(0, BOILS as i32) as usize;
        if boss(world, actor).boils[boil] == BoilState::HIDDEN {
            break boil;
        }
    };
    set_boil_state(world, actor, boil, BoilState::EXPOSED);
}

/// A text of his is over.
#[doc(alias = "func_8080170C_changlerboss")]
pub fn on_dialog_ended<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    text: i32,
    choice: i32,
) {
    match text as u32 {
        texts::START | texts::RETRY => {
            world.set_theme_phase(themes::FIGHT);
            release_shot(world, actor);
            let player = world.main_player();
            world.place_player_camera_behind(player);
            world.set_progress_flag(flags::RETRY);
            world.unlock_frontend_entry(REPLAY_ENTRY);
            expose_random_boil(world, actor);
            set_state(world, actor, states::SWIMMING);
        }
        texts::DEFEATED => {
            set_state(world, actor, states::FLOATING);
            if world.in_replay_mode() {
                release_shot(world, actor);
                world.leave_replay_entry();
            } else {
                world.defer_message(actor, later::SPAWN_JIGGY as u32);
                world.set_progress_flag(flags::DEFEATED);
            }
        }
        texts::EYE_SHOWN => {
            release_shot(world, actor);
            boss_mut(world, actor).phase = WooFakFakPhase::EYE;
            set_state(world, actor, states::EYE_SWIMMING);
        }
        texts::FIRST_BOIL => {
            release_shot(world, actor);
            expose_random_boil(world, actor);
            set_state(world, actor, states::SWIMMING);
            set_hittable(world, actor, true);
        }
        texts::FIRST_EYE_HIT => {
            release_shot(world, actor);
            set_state(world, actor, states::EYE_SPITTING);
            set_hittable(world, actor, true);
        }
        texts::IDLE_TAUNTS..=texts::LAST_TAUNT => set_state(world, actor, states::FLOATING),
        texts::INTRO => boss_mut(world, actor).intro_ended = true,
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

/// He sets out, faster after a hit in the eye.
#[doc(alias = "func_808018E8_changlerboss")]
pub fn start_swim<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    local_mut::<W, Motion>(world, actor).speed = FIRST_SPEED;
    let this = boss_mut(world, actor);
    this.target_speed = if this.hurried {
        HURRIED_SPEED
    } else {
        SWIM_SPEED
    };
}

/// He swims ahead; whether he has reached his waypoint, where his hurry ends.
#[doc(alias = "func_80801948_changlerboss")]
pub fn swim<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) -> bool {
    let step = world.frame_delta() * ACCELERATION;
    let target_speed = boss(world, actor).target_speed;
    let mut motion = *local::<W, Motion>(world, actor);
    motion.speed = approach(motion.speed, target_speed, step);
    world.move_actor(actor, &mut motion, MoveSteps(6));
    *local_mut(world, actor) = motion;

    let position = position(world, actor);
    let this = boss_mut(world, actor);
    let goal = this.waypoints[this.goal].position;
    let has_arrived = distance_squared(&position, &goal) < REACHED_SQUARED;
    if has_arrived && this.hurried {
        this.hurried = false;
        this.target_speed = SWIM_SPEED;
    }
    has_arrived
}

/// He turns towards a point.
fn turn_towards<W: ActorWorld>(world: &mut W, actor: ActorIndex, point: &Vec3, delta: f32) {
    let this = world.actors_mut().get_mut(actor);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&this.position, point, &mut angles);
    this.target_pitch = angles.x;
    this.target_yaw = angles.y;
    let turn = |angle, target| {
        let dead_zone = delta * TURN_DEAD_ZONE;
        turn_towards_damped(angle, target, TURN_SHARE, dead_zone, delta * TURN_SPEED)
    };
    this.rotation.y = turn(this.rotation.y, this.target_yaw);
    this.rotation.x = turn(this.rotation.x, this.target_pitch);
}

/// He turns to his waypoint.
#[doc(alias = "func_80801A10_changlerboss")]
pub fn turn_to_waypoint<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let this = boss(world, actor);
    let goal = this.waypoints[this.goal].position;
    turn_towards(world, actor, &goal, delta);
}

/// He turns to the player he aims at; whether he faces them.
#[doc(alias = "func_80801AF0_changlerboss")]
pub fn turn_to_player<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) -> bool {
    let target = boss(world, actor).target_player;
    let delta = world.frame_delta();
    let player_position = world.player_position_of(target);
    turn_towards(world, actor, &player_position, delta);
    world.actors().get(actor).facing_target(AIMED)
}

/// Beaten, he rises to the top of the cave.
#[doc(alias = "func_80801BC8_changlerboss")]
pub fn rise<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let top = boss(world, actor).waypoints[FLOATING_PLACE].position.y;
    if position(world, actor).y < top {
        let step = world.frame_delta() * RISE_SPEED;
        let y = &mut world.actors_mut().get_mut(actor).position.y;
        *y += step;
        if *y > top {
            *y = top;
        }
    }
}

/// How many boils are not popped.
#[doc(alias = "func_80801C50_changlerboss")]
pub fn boils_left<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    let boils = &boss(world, actor).boils;
    boils.iter().filter(|&&b| b != BoilState::POPPED).count()
}

/// He blows bubbles on every fourth frame.
#[doc(alias = "func_80801CD8_changlerboss")]
pub fn pulse<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    if world.frame_masked(BLOW_MASK) == 0 {
        world.defer_message(actor, later::BLOW_BUBBLES as u32);
    }
}

/// The jiggy that hangs at the end of his lure: a model without a place in the cube grid, which he
/// draws himself.
///
/// # Panics
///
/// "lord woo fak fak: mouth actor spawn failed" if there is none (the original writes through the
/// null pointer).
#[doc(alias = "func_80801D0C_changlerboss")]
pub fn spawn_mouth_actor<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let mouth_actor = spawn_at_actor(world, DUMMY_JIGGY, actor);
    let mouth_actor = mouth_actor.expect("lord woo fak fak: mouth actor spawn failed");
    let marker = marker_of(world, actor);
    let this = world.actors_mut().get_mut(mouth_actor);
    this.partner = Some(marker);
    let mouth_marker = this.marker;
    boss_mut(world, actor).mouth_actor = mouth_marker;
    world.leave_cube_grid(mouth_actor);
    set_draw_layer(world.framework_mut(), mouth_actor, MOUTH_ACTOR_LAYER);
    set_collidable(world, mouth_actor, false);
    let this = world.actors_mut().get_mut(mouth_actor);
    this.lifecycle.set_visible(false);
    if let Some(point) = world.drawn_point(marker, LURE_POINT) {
        set_position(world, mouth_actor, point);
    }
}

/// The light at his lure; in the parade and in a retry it burns already.
///
/// # Panics
///
/// "lord woo fak fak: lure spawn failed" if there is none (the original writes through the null
/// pointer).
#[doc(alias = "func_80801DA0_changlerboss")]
pub fn spawn_lure<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let lure = spawn_at_actor(world, LORD_WOO_FAK_FAK_LURE, actor);
    let lure = lure.expect("lord woo fak fak: lure spawn failed");
    let this = world.actors().get(actor);
    let (scale, marker) = (this.scale, this.marker);
    let light = world.actors_mut().get_mut(lure);
    light.set_scale(scale);
    light.partner = marker;
    let lure_marker = light.marker;
    boss_mut(world, actor).lure = lure_marker;
    if world.ending_cutscene_runs() {
        world.play_animation(lure, lure_states::LIT);
    } else if world.progress_flag(flags::RETRY) {
        world.play_animation(lure, lure_states::LIT_AT_ONCE);
    }
}

/// He spits a flare from his lure at the player he aims at. In the second phase it is faster, the
/// more so the fewer hits he can take, and it homes.
///
/// # Panics
///
/// "lord woo fak fak: flare spawn failed" if there is none (the original writes through the null
/// pointer).
#[doc(alias = "func_80801E3C_changlerboss")]
pub fn spit_flare<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let target = boss(world, actor).target_player;
    let player_position = world.player_position_of(target);
    let marker = marker_of(world, actor);
    let Some(mouth) = world.drawn_point(marker, LURE_POINT) else {
        return;
    };
    let flare = spawn_at_point(world, LORD_WOO_FAK_FAK_FLARE, &mouth, 0);
    let flare = flare.expect("lord woo fak fak: flare spawn failed");
    let this = boss(world, actor);
    let homes = this.phase != WooFakFakPhase::BOILS;
    let speed = if homes {
        remap_clamped(this.eye_hits.into(), 1.0, 3.0, 2000.0, 1500.0)
    } else {
        1000.0
    };
    let mut velocity = Vec3::ZERO;
    subtract(&mut velocity, &player_position, &position(world, flare));
    set_length(&mut velocity, speed);
    local_mut::<W, Motion>(world, flare).velocity = velocity;
    let shell = world.actors_mut().get_mut(flare);
    shell.ids.set_kind_value(target.0 as u32);
    if homes {
        shell.lifecycle.set_kind_latch(true);
    }
    shell.partner = Some(marker);
}

/// He blows three bubbles from his mouth, each with an aim and a speed of its own.
#[doc(alias = "func_80801F54_changlerboss")]
pub fn blow_bubbles<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    let Some(mouth) = world.drawn_point(marker, MOUTH_POINT) else {
        return;
    };
    for _ in 0..3 {
        let rotation = world.actors().get(actor).rotation;
        let pitch = rotation.x + world.next_float_in(-10.0, 10.0);
        let yaw = rotation.y + world.next_float_in(-10.0, 10.0);
        let distance = world.next_float_in(200.0, 300.0);
        let mut place = mouth;
        add_assign_direction(&mut place, pitch, yaw, distance);
        let Some(bubble) = spawn_at_point(world, LORD_WOO_FAK_FAK_BUBBLE, &place, 0) else {
            continue;
        };
        let mut velocity = Vec3::ZERO;
        subtract(&mut velocity, &position(world, bubble), &mouth);
        let speed = world.next_float_in(1000.0, 1400.0);
        set_length(&mut velocity, speed);
        local_mut::<W, Motion>(world, bubble).velocity = velocity;
        world.actors_mut().get_mut(bubble).partner = Some(marker);
        let scale = world.next_float_in(0.8, 1.2);
        world.actors_mut().get_mut(bubble).set_scale(scale);
    }
}

/// He is beaten: the light and the jiggy at his lure go, the real jiggy appears there, and the
/// camera follows it.
///
/// # Panics
///
/// "lord woo fak fak: no jiggy at the lure" or "... no lure" if one of them is gone (the original
/// uses the null pointer).
#[doc(alias = "func_80802108_changlerboss")]
pub fn spawn_jiggy<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    let mouth_actor = boss_mut(world, actor).mouth_actor.take();
    let mouth_actor = mouth_actor.expect("lord woo fak fak: no jiggy at the lure");
    world.framework_mut().mark_marker_for_deletion(mouth_actor);
    let lure = boss(world, actor).lure;
    let lure = lure.expect("lord woo fak fak: no lure");
    send_to_marker(world, lure, Message::OWNER_GONE, 0);
    boss_mut(world, actor).lure = None;
    let point = world.drawn_point(marker, LURE_POINT);
    let jiggy = world.spawn_collectible_now(JIGGY, point.as_ref(), 0, None);
    if let Some(jiggy) = jiggy {
        let spawned = actor_of(world, jiggy);
        let spawned = world.actors_mut().get_mut(spawned);
        spawned.territory.set_sounds_are_positional(true);
        let (track, target) = (Some(jiggy), Some(marker));
        boss_shot::start::<W, WooFakFak>(world, actor, track, target, shots::JIGGY, JIGGY_SHOT);
    }
}

/// Starts a camera shot at himself.
#[doc(alias = "func_808021E4_changlerboss")]
pub fn shot<W: LordWooFakFakServices>(
    world: &mut W,
    actor: ActorIndex,
    node: i32,
    flags: PodFlags,
) {
    let marker = world.actors().get(actor).marker;
    boss_shot::start::<W, WooFakFak>(world, actor, marker, marker, node, flags);
}

/// Gives the held camera shot back.
fn release_shot<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    boss_shot::release::<W, WooFakFak>(world, actor);
}

/// Shows how many boils he has left, or how many hits his eye takes, while he fights.
#[doc(alias = "func_808022C4_changlerboss")]
pub fn update_hud<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let state = state(world, actor);
    let fights = (states::WAITING.0..=states::BEATEN.0).contains(&state.0);
    if !fights || matches!(state, states::EYE_OPENING | states::EYE_TALK) {
        return;
    }
    let this = boss(world, actor);
    let count = if this.phase == WooFakFakPhase::BOILS {
        boils_left(world, actor) as u32
    } else {
        i32::from(this.eye_hits) as u32
    };
    world.show_counter(HITS_COUNTER, count, 0);
}

/// Bubbles rise from him now and then, by the animation that plays.
#[doc(alias = "func_80802340_changlerboss")]
pub fn idle_particles<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    match world.animation_id(actor) {
        REST_ANIMATION => {
            if world.timer_within(actor, 0.25, 0.8) && world.chance(0.15) {
                idle_particle(world, actor);
            }
        }
        SWIM_ANIMATION => {
            if world.timer_within(actor, 0.25, 0.75) && world.chance(0.1) {
                idle_particle(world, actor);
            }
            let sound = data(world).swim_sound;
            play_at(world, actor, sound, 0.4);
        }
        SPIT_ANIMATION if world.has_passed(actor, 0.85) => {
            idle_particle(world, actor);
        }
        _ => {}
    }
}

/// One or two bubbles rise from his mouth.
#[doc(alias = "func_80802430_changlerboss")]
pub fn idle_particle<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    if !drawn_this_frame(world, actor) {
        return;
    }
    let marker = marker_of(world, actor);
    let Some(mouth) = world.drawn_point(marker, MOUTH_POINT) else {
        return;
    };
    let count = world.next_int_in(1, 3);
    let emitter = world.add_emitter(count);
    let this = world.actors().get(actor);
    let (scale, yaw) = (this.scale * 1.3, this.rotation.y);
    let script = data(world).mouth_bubbles;
    world.run_particle_script(emitter, Some(&mouth), None, 1.0, script);
    let max_y = truncate_to_i32(mouth.y + 1000.0);
    world.set_max_y(emitter, max_y as i16);
    world.set_start_size_range(emitter, 0.16 * scale, 0.3 * scale);
    world.set_end_size_range(emitter, 0.45 * scale, 0.6 * scale);
    let yaws = [yaw - 75.0, yaw + 75.0].map(truncate_to_i32);
    let cone = VelocityCone {
        pitch: [-75, -35],
        yaw: yaws.map(|yaw| yaw as i16),
        speed: [800, 1000],
    };
    world.set_velocity_cone(emitter, cone);
    world.spawn_particles(emitter, count);
}

/// The player he aims at: the first who is not in the ignored transformation, or the main player.
#[doc(alias = "func_808025AC_changlerboss")]
pub fn pick_target_player<W: LordWooFakFakServices>(world: &mut W) -> PlayerSlot {
    let found = world.first_player_outside_transformations(IGNORED_TRANSFORMATIONS);
    found.unwrap_or_else(|| world.main_player())
}

/// Notes where his boils and his eye are, if he has a pose.
#[doc(alias = "func_808025EC_changlerboss")]
pub fn update_points<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    let points = data(world).boil_points;
    for (boil, point) in points.into_iter().enumerate() {
        if let Some(place) = world.drawn_point(marker, point.into()) {
            boss_mut(world, actor).boil_points[boil] = place;
        }
    }
    if let Some(place) = world.drawn_point(marker, EYE_POINT) {
        boss_mut(world, actor).eye_point = place;
    }
}

/// The popped boils bleed for a while, away from a point below him.
#[doc(alias = "func_80802680_changlerboss")]
pub fn burst_particles<W: LordWooFakFakServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let mut below = world.model_centre(actor);
    below.y -= 600.0;
    for boil in 0..BOILS {
        let this = boss_mut(world, actor);
        let timer = this.burst_timers[boil];
        if timer > 0.0 {
            let scale = remap_clamped(timer, 0.0, BLEED_TIME, 0.75, 1.0);
            this.burst_timers[boil] = timer - delta;
            let point = this.boil_points[boil];
            let emitter = world.add_emitter(1);
            let script = data(world).bleeding;
            world.run_particle_script(emitter, Some(&point), Some(&below), scale, script);
            world.spawn_particles(emitter, 1);
        }
    }
}

/// He faces the middle of the cave at once.
#[doc(alias = "func_808027F8_changlerboss")]
pub fn face_forward<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let yaw = yaw_towards(this, &Vec3::ZERO);
    this.target_yaw = yaw;
    this.rotation.y = yaw;
    this.target_pitch = 0.0;
    this.rotation.x = 0.0;
}

#[cfg(test)]
mod tests;
