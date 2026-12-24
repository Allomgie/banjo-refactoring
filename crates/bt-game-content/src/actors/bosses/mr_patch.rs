//! Mr. Patch, the inflatable boss of Witchyworld's Big Top (TU `ch/inflatableboss.c`, overlay
//! `chinflatableboss`, 38 functions; two of them, the camera shot he holds, are in [`boss_shot`]).
//!
//! He waits in the dark tent until Banjo and Kazooie walk in, has the lights turned on, brags and
//! fights. He wanders between random places of two areas, and there he throws balloon bombs; after
//! the first hit he throws more often the fewer patches he has left. Every shot at one of his
//! twelve patches tears it open: air streams out, he shrinks, and after the first he sends for a
//! boxing glove and flight pads. With the last patch he deflates and leaves a jiggy. The kind's
//! state is its animation entry ([`states`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chinflatableboss_entrypoint_0` | [`mr_patch_info`] (with the registration [`mr_patch_kinds`]) |
//! | `func_8080000C_chinflatableboss` | [`first_update`] |
//! | `func_80800408_chinflatableboss` | [`on_remove`] |
//! | `func_808004A0_chinflatableboss` | [`update`] |
//! | `func_80800A98_chinflatableboss` | [`on_message`] |
//! | `func_80800F84_chinflatableboss` | [`set_state`] |
//! | `func_808010BC_chinflatableboss` | [`on_struck`] |
//! | `func_80801164_chinflatableboss` | [`on_shot`] |
//! | `func_808012EC_chinflatableboss` | [`burst_particles`] |
//! | `func_80801418_chinflatableboss` | [`pre_draw`] |
//! | `func_80801554_chinflatableboss` | [`draw`] |
//! | `func_8080183C_chinflatableboss` | [`pick_next_home`] |
//! | `func_80801904_chinflatableboss` | [`patch_anchor`] |
//! | `func_80801958_chinflatableboss` | [`on_dialog_ended`] |
//! | `func_80801AD8_chinflatableboss` | [`on_dialog_step`] |
//! | `func_80801B04_chinflatableboss` | [`wander`] |
//! | `func_80801C7C_chinflatableboss` | [`attack_phase`] |
//! | `func_80801CB4_chinflatableboss` | [`patches_left`] |
//! | `func_80801D38_chinflatableboss` | [`throw_balloon`] |
//! | `func_80801DE0_chinflatableboss` | [`call_helpers`] |
//! | `func_80801EA0_chinflatableboss` | [`spawn_arena_props`] |
//! | `func_80801F4C_chinflatableboss` | [`spawn_jiggy`] |
//! | `func_80801FC0_chinflatableboss`, `func_8080200C_chinflatableboss` | [`emit_stream`] |
//! | `func_80802058_chinflatableboss` | [`update_air`] |
//! | `func_80802264_chinflatableboss` | [`squeak`] |
//! | `func_808023B0_chinflatableboss` | [`full_scale`] |
//! | `func_80802450_chinflatableboss` | [`shrink`] |
//! | `func_808024BC_chinflatableboss` | [`next_attack`] |
//! | `func_80802590_chinflatableboss` | [`section_point`] |
//! | `func_8080267C_chinflatableboss` | [`update_body_radius`] |
//! | `func_8080272C_chinflatableboss` | [`update_intro`] |
//! | `func_80802910_chinflatableboss` | [`start_fight`] |
//! | `func_808029AC_chinflatableboss` | [`update_hud`] |
//! | `func_80802A00_chinflatableboss` | [`shot`] |
//! | `func_80802A2C_chinflatableboss` | [`boss_shot::start`] |
//! | `func_80802A9C_chinflatableboss` | [`boss_shot::release`] |
//! | `func_80802AD8_chinflatableboss` | [`set_patch_state`] |
//!
//! The descriptor's spawn slot is `None`: the original has the framework's constructor there
//! (`func_80107C2C`, `spawn::construct_actor`).
//!
//! # Equivalence decisions
//!
//! - **His radius** lives in the fifth word of the local block, the motion's `velocity.x`, which
//!   his steps leave alone ([`body_radius`]).
//! - **\[O5\] Arguments nobody reads** are dropped: those of the messages `STRUCK` and `SHOT`, and
//!   the choice of [`on_dialog_step`].
//! - **\[O6\] Results.** [`patch_anchor`] and [`section_point`] return what the original writes
//!   through pointers. The two streams are declared to return an `int` and return nothing; the
//!   callers store what the particle script left in the result register, the emitter, so
//!   [`emit_stream`] returns it. The original's `func_808029AC`, `func_8080272C` and
//!   `func_80801AD8` have no result either.
//! - **The air of a torn patch leaves by another valve than its first burst.** [`update_air`] asks
//!   for the anchor with the number of the hit section, three more than the patch's, which
//!   [`on_shot`] asks with. So the streams of the patches 0 to 2 turn to the upper anchor. Kept.
//! - **The table behind the flight times.** A balloon thrown after the last patch has burst reads
//!   one word past the six flight times; [`MrPatchData::flight_times`] has that word as its
//!   seventh. The other two tables by attack phase are never read there.
//! - **\[A\] Guards that are never hit.** A balloon that could not be spawned, a helper or a flight
//!   pad that could not (the original writes through the null pointer), an arena prop past the
//!   three records, and a list of more than twenty props stop the port.

pub mod boss_shot;

use crate::actor_ids::{BALLOON_BOMB, FLIGHT_PAD, MR_PATCH, MR_PATCH_ARENA_DOOR};
use crate::actors::enemies::boxing_glove::{BOXING_GLOVE, base::BASE as BOXING_GLOVE_BASE};
use crate::actors::npc::conga;
use crate::interactables::{door, kind_data};
use crate::kind::{ActorInfo, Embeds, KindBlock, KindDataRef, KindEntry, KindState};
use crate::kind::{block, block_mut, local, local_mut};
use crate::state::ContentWorld;
use boss_shot::{BossShotServices, HeldShot};
use bt_assets::model::Section;
use bt_audio::sfx::SourceId;
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::is_point_in_circle_xz;
use bt_core::math::scalar::{approach, remap_clamped};
use bt_core::math::vec3::{Vec3, add_assign, rotate_xyz, scale_assign, set_length, subtract};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::components::BoneMatricesId;
use bt_game_core::actors::framework::deferred::{marker_word, word_marker};
use bt_game_core::actors::framework::handlers::set_handlers_enabled;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::marker::FoundProp;
use bt_game_core::actors::framework::kit::util::GroundRect;
use bt_game_core::actors::framework::markers::{HandlersRef, MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::{Message, ReplyRef, send_to_actor_id};
use bt_game_core::actors::framework::metrics::bone_matrices_of;
use bt_game_core::actors::framework::player_sense::{forward_player_notice, yaw_to_player};
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{
    ActorWorld, AssetRef, ModelSectionRef, ParticleScriptRef, SoundScriptRef, VertexBufferRef,
};
use bt_game_core::actors::player::state_machine::WalkPace;
use bt_game_core::actors::player::state_machine::drone::ArrivalHook;
use bt_game_core::actors::player::{ControlLock, PlayerSlot, TransformationId, TransformationMask};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::collision::hit_volumes::VolumePose;
use bt_game_core::subsystems::effects::appear_fx::{AppearFlags, AppearKind};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::ModelPointsHandle;
use bt_render::model::vertex_instances::InstanceId;
use bt_render::particles::draw::Pass;
use bt_render::particles::manager::EmitterId;

/// The overlay `chinflatableboss`' place in the overlay table.
pub const OVERLAY: u16 = 213;
/// Where the descriptor lies: `D_80802E50_chinflatableboss`.
pub const MR_PATCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_2E50);

/// How many patches he has.
pub const PATCHES: usize = 12;
/// The hit section of the first patch; the patches' sections follow one another.
pub const FIRST_PATCH_SECTION: usize = 3;
/// The most props a list keeps.
pub const LISTED_PROPS: usize = 20;

/// His states: the entries of the kind's animations.
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// He blows himself up in the dark.
    pub const INFLATING: AnimationIndex = AnimationIndex(2);
    /// He speaks to the player who walked in.
    pub const GREETING: AnimationIndex = AnimationIndex(3);
    /// He has the lights turned on.
    pub const LIGHTS_ON: AnimationIndex = AnimationIndex(4);
    /// He brags, and later rejoices over the beaten party.
    pub const BRAGGING: AnimationIndex = AnimationIndex(5);
    /// He bounces to a place near the arena's middle, where he rests before he sets out for the other
    /// area.
    pub const BOUNCING_HOME: AnimationIndex = AnimationIndex(6);
    /// He rests at that place.
    pub const RESTING: AnimationIndex = AnimationIndex(7);
    /// He bounces to a place to attack from.
    pub const BOUNCING: AnimationIndex = AnimationIndex(8);
    /// Nobody has hit him yet: he watches the player.
    pub const WATCHING: AnimationIndex = AnimationIndex(9);
    /// He turns to the player.
    pub const AIMING: AnimationIndex = AnimationIndex(10);
    /// He throws balloon bombs.
    pub const THROWING: AnimationIndex = AnimationIndex(11);
    /// A shot has torn a patch.
    pub const HIT: AnimationIndex = AnimationIndex(12);
    /// He shrinks.
    pub const SHRINKING: AnimationIndex = AnimationIndex(13);
    /// The last patch is gone.
    pub const BEATEN: AnimationIndex = AnimationIndex(14);
    /// All the air leaves him.
    pub const DEFLATING: AnimationIndex = AnimationIndex(15);
    /// He is gone.
    pub const DEFLATED: AnimationIndex = AnimationIndex(16);
    /// The jiggy lies in the arena.
    pub const JIGGY_SHOWN: AnimationIndex = AnimationIndex(17);
    /// The ending's parade: he comes in.
    pub const PARADE_ENTRY: AnimationIndex = AnimationIndex(18);
    /// The ending's parade: he stays.
    pub const PARADE: AnimationIndex = AnimationIndex(19);
}

/// The progress flags of the fight.
pub mod flags {
    use bt_game_core::subsystems::progress::GameFlag;

    /// He is beaten and his jiggy has been shown.
    pub const BEATEN: GameFlag = GameFlag::MR_PATCH_BEATEN;
    /// The player has fought him before: the talk is short.
    pub const RETRY: GameFlag = GameFlag(0x17F);
    /// The arrival of the boxing glove has been shown.
    pub const HELPERS_SEEN: GameFlag = GameFlag(0x6AC);

    /// The last patch is gone (these six live as long as the map).
    pub const LAST_PATCH_BURST: GameFlag = GameFlag(0);
    /// The fight is on.
    pub const FIGHT_RUNNING: GameFlag = GameFlag(1);
    /// He has begun to talk.
    pub const INTRO_RUNNING: GameFlag = GameFlag(2);
    /// He is gone.
    pub const DEFLATED: GameFlag = GameFlag(3);
    /// The tent is lit.
    pub const LIGHTS_ON: GameFlag = GameFlag(4);
    /// The player knows what to shoot at.
    pub const HIT_HINT_SHOWN: GameFlag = GameFlag(5);
}

/// What he says.
pub mod texts {
    pub const INTRO: u32 = 0x1082;
    pub const FIGHT: u32 = 0x1083;
    pub const DEFEATED: u32 = 0x1084;
    pub const FIRST_BURST: u32 = 0x1085;
    pub const HIT_HINT: u32 = 0x1086;
    pub const RETRY: u32 = 0x1087;
    pub const ARRIVAL: u32 = 0x10CC;
    pub const REPLAY_DIED: u32 = 0xCEB;
}

/// The nodes of his camera shots.
mod shots {
    pub const INTRO: i32 = 1;
    pub const LIGHTS_ON: i32 = 3;
    pub const GLOVE: i32 = 8;
    pub const FLIGHT_PADS: i32 = 0xA;
    pub const DEFLATING: i32 = 0xB;
    pub const BRAGGING: i32 = 0xC;
    pub const JIGGY: i32 = 0x14;
    pub const ARRIVAL: i32 = 0x19;
    pub const RETRY: i32 = 0x22;
    pub const LAST_PATCH: i32 = 0x29;
    pub const BEATEN: i32 = 0x2B;
    pub const FIRST_BURST: i32 = 0x2D;
    pub const WALK_IN: i32 = 0x2F;
    pub const DOOR: i32 = 0x31;
}

/// A shot whose last view stays.
const HOLD: PodFlags = PodFlags::HOLD_AT_END;
/// A shot in which the player stands still.
const FREEZE: PodFlags = PodFlags::FREEZE_PLAYER;
/// Both.
const FREEZE_AND_HOLD: PodFlags = PodFlags(PodFlags::FREEZE_PLAYER.0 | PodFlags::HOLD_AT_END.0);
/// The shot of the deflating: the player stands still, and it stays relative to him.
const DEFLATING_SHOT: PodFlags = PodFlags(FREEZE_AND_HOLD.0 | PodFlags::RELATIVE_TO_TARGET.0);
/// The shot of the jiggy follows it softly.
const JIGGY_SHOT: PodFlags =
    PodFlags(FREEZE_AND_HOLD.0 | PodFlags::RELATIVE_TO_TARGET.0 | PodFlags::SMOOTH_LOOK_AT.0);

/// Dialog options and the speaker's picture.
const TALK: u32 = 0x106;
const RETRY_TALK: u32 = 0x107;
const BEATEN_TALK: u32 = 0x10C;
const SHORT_TALK: u32 = 0x10E;
const ARRIVAL_TALK: u32 = 0x44;
const REPLAY_TALK: u32 = 0x146;
const SPEAKER: i16 = 0x3A;
/// The title shown when he has introduced himself: the string file, the line and the timing.
const NAME_STRINGS: u16 = 0x18B9;
const NAME_LINE: i16 = 3;
const NAME_TIMING: u8 = 1;

/// The phases of the music's theme.
mod themes {
    pub const SILENT: u32 = 0;
    pub const TALK: u32 = 1;
    pub const FIGHT: u32 = 4;
}

/// What the actor asks itself to do once the actors have run (`AFTER_LOOP`).
mod later {
    pub const CALL_HELPERS: i32 = 0;
    pub const THROW_BALLOON: i32 = 1;
    pub const SPAWN_ARENA_PROPS: i32 = 2;
    pub const SPAWN_JIGGY: i32 = 3;
}

/// The replies: handled, and what a shot's end tells the camera.
const HANDLED: i32 = 1;
const SHOT_OVER: i32 = 3;
const NEXT_SHOT: i32 = 4;

/// The node props of the arena: the pairs that span his two areas, the glove's and the flight pads'
/// places with their selectors, and the three places the player walks to.
const FIRST_AREA_PROP: i32 = 0x154;
const SECOND_AREA_PROP: i32 = 0x320;
const SPAWN_PROP: i32 = 0x437;
const FLIGHT_PAD_SELECTOR: i32 = 0x32;
const GLOVE_SELECTOR: i32 = 0x35;
const WALK_PROP: i32 = 0x3DA;
const FIRST_WALK_SELECTOR: i32 = 0x32;

/// The points of [`MrPatch::arena_points`]: inside the door, before him, and where the talk ends.
const INSIDE: usize = 0;
const BEFORE_HIM: usize = 1;
const ASIDE: usize = 2;
/// How fast the player is walked there.
const WALK: WalkPace = WalkPace::Speed(300.0);
const WALK_ASIDE: WalkPace = WalkPace::Speed(400.0);

/// His size with all patches, and what a torn one leaves of it.
const FULL_SCALE: f32 = 1.4;
const SCALE_PER_BURST: f32 = 0.85;
/// His size with no patch left, where the pitch of his sounds ends.
const LAST_SCALE: f32 = 0.199_138_46;
/// How long the animations of his states take to blend.
const BLEND: f32 = 0.8;
/// The radius he starts with.
const FIRST_RADIUS: f32 = 0.35;

/// How far he may be from a place to have reached it.
const HOME_RADIUS: f32 = 400.0;
/// How much faster he gets in a second.
const ACCELERATION: f32 = 200.0;
/// The place near the arena's middle that he visits first has an x and a z from 0 to this.
const FIRST_PLACE_RANGE: f32 = 1000.0;
/// The seconds a round of his bouncing takes at the slowest speed.
const BOUNCE_DURATION: f32 = 5.0;

/// How he turns: the share of the difference, the angle he ignores and the most in a second.
const TURN: (f32, f32) = (0.1, 3.0);
const TURN_TO_PLAYER: f32 = 90.0;
const TURN_TO_HOME: f32 = 60.0;
/// The angle within which he aims at the player.
const AIMED: f32 = 8.0;

/// The bones and points of his model.
const RADIUS_BONE: usize = 3;
const VALVE_POINT: i32 = 7;
const HEAD_POINT: i32 = 4;
const LOW_ANCHOR_POINT: i32 = 5;
const HIGH_ANCHOR_POINT: i32 = 6;
/// The first of the model's part selectors that show the patches.
const FIRST_PART: i32 = 3;
/// The bones whose shadows are drawn besides the body's.
const SHADOW_BONES: [i32; 2] = [12, 26];
const SHADOW_MODEL: u16 = 0x637;
const SHADOW_SCALE: f32 = 9.0;
/// The render modes of his model and of the shadows, and the render callbacks of his model.
const MODEL_MODE: u32 = 1;
const SHADOW_MODE: u32 = 3;
const RENDER_CALLBACKS: i32 = 2;

/// His draw modes: in the fight, and while he talks.
const DRAWN_IN_FIGHT: i32 = 2;
const DRAWN_IN_TALK: i32 = 1;
/// The slot and the model of his expression.
const EXPRESSION: usize = 1;
const EXPRESSION_MODEL: i16 = 0x3A;

/// From this many particles on a stream is heard.
const HEARD_PARTICLES: usize = 8;
/// The jet of the deflating is heard until this time of the animation.
const JET_HEARD_UNTIL: f32 = 0.43;
/// The height the jiggy falls from.
const JIGGY_HEIGHT: f32 = 5000.0;
const JIGGY: CollectibleRef = CollectibleRef {
    category: CollectibleCategory::JIGGIES,
    index: 0x17,
};
/// The counter of his patches.
const PATCH_COUNTER: HudItem = HudItem(0xEC);
/// The fight's entry in the replay menu.
const REPLAY_ENTRY: i32 = 0x25;
/// The node of the parade in which he comes in.
const PARADE_ENTRY_NODE: i32 = 0x36;
/// The way the player is brought into the state of standing.
const STAND: i32 = 1;

/// Where he and the player are before the fight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntroPhase(pub u8);

impl IntroPhase {
    /// No Banjo-Kazooie, no fight.
    pub const NONE: Self = Self(0);
    /// He waits for the player.
    pub const WAITING: Self = Self(1);
    /// The player walks through the door.
    pub const WALKING_IN: Self = Self(2);
    /// The player walks up to him and listens.
    pub const ARRIVED: Self = Self(3);
    /// The lights are on; the player steps aside.
    pub const LIGHTS: Self = Self(4);
    /// The player comes back after a defeat and stands before him already.
    pub const RETRY: Self = Self(5);
    /// They fight.
    pub const FIGHT: Self = Self(6);
}

/// What a patch looks like: the value of its part selectors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PatchState(pub u8);

impl PatchState {
    pub const INTACT: Self = Self(1);
    pub const BURST: Self = Self(2);
}

/// His data block 0 (0x4A0 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MrPatch {
    /// The two areas he wanders in (+0x000).
    pub areas: [GroundRect; 2],
    /// Where he goes after the next place (+0x010).
    pub next_home: Vec3,
    /// The points of the model drawn last: his head (+0x01C), and the lower (+0x028) and the upper
    /// (+0x034) point that the air streams away from.
    pub head: Vec3,
    pub anchor_low: Vec3,
    pub anchor_high: Vec3,
    /// How fast he shall go (+0x040).
    pub walk_speed: f32,
    /// The size he shrinks from (+0x044).
    pub shrink_from: f32,
    /// Where the player walks before the fight (+0x048).
    pub arena_points: [Vec3; 3],
    /// Where flight pads appear (+0x06C), at most [`LISTED_PROPS`].
    pub prop_points: Vec<FoundProp>,
    /// Where the boxing glove appears: at the first of these (+0x250).
    pub helper_points: Vec<FoundProp>,
    /// The jet of the deflating (+0x434) and its sound (+0x438).
    pub jet: Option<EmitterId>,
    pub jet_sound: Option<SourceId>,
    /// The air streams of the torn patches (+0x43C) and their sounds (+0x46C).
    pub streams: [Option<EmitterId>; PATCHES],
    pub stream_sounds: [Option<SourceId>; PATCHES],
    /// The values of the model's part selectors 3 to 17 (+0x478).
    pub parts: [u8; 15],
    /// The patches (+0x487).
    pub patches: [PatchState; PATCHES],
    /// Somebody has hit him (+0x493).
    pub hit_once: bool,
    /// The area of the next place is the first (+0x494).
    pub in_first_area: bool,
    /// The balloon bombs he throws until he moves on (+0x495).
    pub throws_left: u8,
    /// The theme starts when he is activated (+0x496).
    pub music_pending: bool,
    /// [`next_home`](Self::next_home) is still to be visited (+0x497).
    pub go_home_next: bool,
    /// Where the scene before the fight is (+0x498).
    pub phase: IntroPhase,
    /// The player has arrived before him (+0x499).
    pub noticed: bool,
    /// The shot of the arrival is over (+0x49A).
    pub shot_ended: bool,
    /// He has begun to talk (+0x49B).
    pub started: bool,
    /// The player has fought him before (+0x49C).
    pub is_retry: bool,
    /// He holds a camera shot (+0x49D).
    pub shot: HeldShot,
}

impl KindState for MrPatch {}

impl Embeds<HeldShot> for MrPatch {
    fn part(&self) -> &HeldShot {
        &self.shot
    }

    fn part_mut(&mut self) -> &mut HeldShot {
        &mut self.shot
    }
}

/// The state of the module: its ROM content and the points he offers as targets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MrPatchContent {
    pub data: MrPatchData,
    /// `B_80803020_chinflatableboss`: the places of the patches that are left, as many as the
    /// reply to [`Message::TARGET_POINTS`] counts ([`ReplyRef::MrPatchTargets`]).
    pub target_points: [Vec3; PATCHES],
}

/// His ROM content (`D_80802D80_chinflatableboss` to `D_80803008_chinflatableboss`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MrPatchData {
    /// How fast he goes, by attack phase (`D_80802D80`).
    pub walk_speeds: [i16; 6],
    /// How many balloon bombs he throws, by attack phase (`D_80802D8C`).
    pub throws: [i16; 6],
    /// How long a balloon bomb flies, by attack phase, and the word behind the table
    /// (`D_80802D98`).
    pub flight_times: [f32; 7],
    /// When he squeaks: the two lists of the inflating (`D_80802E98`, `D_80802EA0`) and that of the
    /// lights and the parade (`D_80802EB4`).
    pub inflating_squeaks: [f32; 2],
    pub inflated_squeaks: [f32; 5],
    pub lights_squeaks: [f32; 4],
    /// He throws (`D_80802EC4`).
    pub throw_sound: SoundDesc,
    /// He is hit (`D_80802ED0`).
    pub hit_sound: SoundDesc,
    /// The deflating begins (`D_80802EDC`) and ends (`D_80802EE8`).
    pub deflate_sound: SoundDesc,
    pub deflated_sound: SoundDesc,
    /// A patch tears (`D_80802F08`).
    pub burst_sound: SoundDesc,
    /// The sprites of the shreds, by patch (`D_80802F08`, from its thirteenth byte).
    pub shred_sprites: [u16; PATCHES],
    /// The shreds of a torn patch (`D_80802F2C`).
    pub shreds: ParticleScriptRef,
    /// The share of his speed by the time of the bouncing (`D_80802F68`).
    pub bounce_curve: [CurvePoint; 5],
    /// The air that leaves a torn patch (`D_80802F90`) and the jet of the deflating (`D_80802FC4`).
    pub patch_stream: ParticleScriptRef,
    pub jet_stream: ParticleScriptRef,
    /// The hiss of the air (`D_80802FF8`).
    pub hiss: SoundDesc,
    /// The squeak (`D_80803008`).
    pub squeak: SoundScriptRef,
}

/// What Mr. Patch asks of the world besides the actors, the content and the camera shot: one method
/// per original callee whose port item's bound lies outside `ActorWorld` (rule 19a). Where the
/// original hands a pointer from one callee to the next (the controller of an animation, a list of
/// bone matrices), one method stands for the chain.
pub trait MrPatchServices: BossShotServices + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800D8FF8`: the frame's time in seconds (`FrameTime::delta`; bound `EngineWorld`).
    fn frame_delta(&mut self) -> f32;
    /// `func_800D9078`: counts a timer down by the frame's time; whether it ran out
    /// (`FrameTime::step_timer`; bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs
    /// (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `_chcredits_entrypoint_1`: the camera node of the ending's parade
    /// (`cutscene::credits::parade_camera_node`; bound `CreditsBounds`).
    fn parade_camera_node(&mut self) -> i32;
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
    /// `func_800F64A4`: whether a player has one of the transformations
    /// (`queries::has_transformation_in`; bound `PlayersState`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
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
    /// `_plcamera_entrypoint_8`: puts a player's camera behind the player
    /// (`player_camera::place_player_camera_behind`; bound `PlayerCameraServices`).
    fn place_player_camera_behind(&mut self, player: PlayerSlot);
    /// `func_800A51C0`: resets the main camera (`facades::reset_main_camera`; bound
    /// `CameraWorld + PlayerWorld + PartyWorld`).
    fn reset_main_camera(&mut self);

    /// `_subaddieDll_entrypoint_10`: the area two node props span (`GroundRect::between_props`;
    /// bound `ActorWorld + SpatialWorld`).
    fn between_props(&mut self, id: i32) -> GroundRect;
    /// `_subaddieDll_entrypoint_12`: a random place of an area (`GroundRect::random_point`, which
    /// needs the random numbers of `EngineWorld`).
    fn random_point(&mut self, area: &GroundRect) -> [i16; 2];
    /// `_subaddiemarker_entrypoint_0`: the node props with an id (`kit::marker::props_of_id`; bound
    /// `ActorWorld + SpatialWorld`).
    fn props_of_id(&mut self, id: i32) -> Vec<FoundProp>;
    /// `_subaddiemarker_entrypoint_1`: those with an id and a selector
    /// (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`).
    fn props_of_id_and_selector(&mut self, id: i32, selector: i32) -> Vec<FoundProp>;
    /// `_chappearfx_entrypoint_1`: the effect with which an actor appears
    /// (`appear_fx::appear_effect`; bound `AppearBounds`).
    fn appear_effect(
        &mut self,
        target: ActorIndex,
        flags: AppearFlags,
        kind: AppearKind,
        size_scale: f32,
    );
    /// `_chappearfx_entrypoint_2`: the same, not deferred (`appear_fx::appear_effect_now`; bound
    /// `AppearBounds`).
    fn appear_effect_now(
        &mut self,
        target: ActorIndex,
        flags: AppearFlags,
        kind: AppearKind,
        size_scale: f32,
    );
    /// `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);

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
    /// `func_801020DC`: whether the next animation blends in (`playback::set_smooth_transition`;
    /// bound `AnimationWorld`).
    fn set_smooth_transition(&mut self, actor: ActorIndex, smooth: bool);
    /// `func_80104248` with `func_8008B1C8`: how long the running blend takes
    /// (`AnimationController::set_transition_duration` of the actor's controller; bound
    /// `AnimationWorld`).
    fn set_transition_duration(&mut self, actor: ActorIndex, duration: f32);
    /// `func_80104248` with `func_8008B304`: poses the actor's animation
    /// (`AnimationController::evaluate`; bound `AnimationWorld + EngineWorld`).
    fn evaluate_animation(&mut self, actor: ActorIndex);
    /// `func_8008AEDC` with `func_8008C200`: the bone matrices of the pose
    /// (`AnimationInstance::build_bone_matrices_with_overrides` of the controller's animation; bound
    /// `AnimationWorld + EngineWorld`).
    fn build_bone_matrices(
        &mut self,
        actor: ActorIndex,
        matrices: Option<BoneMatricesId>,
        skeleton: Option<ModelSectionRef>,
    );
    /// `func_8008AEDC` with `func_8008C27C` and `func_800DFBE0`: the size of a bone in the pose
    /// (`BonePose::scale` of `AnimationInstance::current_pose`; bound `AnimationWorld +
    /// EngineWorld`).
    fn bone_scale(&mut self, actor: ActorIndex, bone: usize) -> Vec3;
    /// `func_80102BF8`: turns an actor towards its target yaw (`rotation::turn_yaw`; bound
    /// `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);
    /// `func_8010C3A8`: moves an actor, its speed scaled (`steps::move_actor_scaled`; bound
    /// `StepsEnv`).
    fn move_actor_scaled(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        speed_scale: f32,
    ) -> MoveResult;
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `_suexpression_entrypoint_7`: gives the actor an expression block for a model
    /// (`Actor::acquire_expression`, which needs the tables of `ExpressionWorld`).
    fn acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16);
    /// `_suexpression_entrypoint_8`: frees the actor's expression block
    /// (`Actor::release_expression`; D-W5-52: the original's block lies in the handle table).
    fn release_expression(&mut self, actor: ActorIndex, slot: usize);
    /// `func_80100094` with `_suexpression_entrypoint_10`: a frame of the expression
    /// (`expression::update_expression`; bound `ActorWorld + ExpressionWorld + ModelWorld +
    /// EngineWorld + DialogWorld + PlayerWorld`).
    fn update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>);
    /// `func_80100094` with `_suexpression_entrypoint_19`: turns the head in the next draw
    /// (`expression::apply_look_at`; bound `ActorWorld + ExpressionWorld + ModelRenderWorld`).
    fn apply_look_at(&mut self, actor: ActorIndex);

    /// `_subaddieaudioquick_entrypoint_1`: a source for a sound that plays once
    /// (`kit::audio::new_one_shot`; bound `ActorWorld + SoundWorld`).
    fn new_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>) -> Option<SourceId>;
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
    /// `_subaddieaudioloop_entrypoint_7`: keeps a looping sound going at a point or ends it
    /// (`kit::audio::update_source`; bound `SoundWorld`).
    fn update_source(
        &mut self,
        source: Option<SourceId>,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
        positional: bool,
    ) -> Option<SourceId>;
    /// `func_800C3868`: lets a source's pitch glide (`SoundSources::set_pitch_curve`; bound
    /// `SoundWorld`).
    fn set_pitch_curve(
        &mut self,
        source: SourceId,
        start_time: f32,
        end_time: f32,
        pitch: f32,
        end_pitch: f32,
    );
    /// `func_800C4350`: runs a sound script on a source (`SoundWorld::run_sound_script`).
    fn run_sound_script(
        &mut self,
        source: Option<SourceId>,
        position: Option<&Vec3>,
        script: Option<SoundScriptRef>,
    ) -> Option<SourceId>;
    /// `func_800C4AF0`: plays a sound script at a point (`SoundWorld::play_sound_script`).
    fn play_sound_script(&mut self, position: Option<&Vec3>, script: Option<SoundScriptRef>);
    /// `func_800C4B64`: the pitch of the next sound (`SoundWorld::set_default_pitch`).
    fn set_default_pitch(&mut self, pitch: f32);
    /// `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound
    /// `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);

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
    /// `func_800BBD18`: moves an emitter to a position and point and gives it a frame
    /// (`particles::script::run_script_then_update`; bound `ParticleWorld`).
    fn run_script_then_update(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: Option<ParticleScriptRef>,
    );
    /// `func_800BA714`: the shell around the position that particles start in
    /// (`EmitterSettings::set_sphere_radius_range`; bound `ParticleWorld`).
    fn set_sphere_radius_range(&mut self, emitter: EmitterId, min: i16, max: i16);
    /// `func_800BA670`: the asset an emitter's particles are drawn with, as its asset type only
    /// (`EmitterSettings::set_asset_type_from`; bound `ParticleWorld`).
    fn set_emitter_asset_type_from(&mut self, emitter: EmitterId, sprite: u16);
    /// `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800BA198`: how many particles of an emitter live (`Emitter::live_particle_count`;
    /// bound `ParticleWorld`).
    fn live_particle_count(&mut self, emitter: EmitterId) -> usize;
    /// `func_800BA28C`: whether an emitter has nothing left to show (`Emitter::is_finished`; bound
    /// `ParticleWorld`).
    fn emitter_is_finished(&mut self, emitter: EmitterId) -> bool;
    /// `func_800BA2C4`: frees an emitter, whose handle the original then clears (`Emitter::free`;
    /// bound `ParticleWorld`).
    fn free_emitter(&mut self, emitter: EmitterId);
    /// `func_800BC358`: draws an emitter's particles (`particles::draw::draw_emitter`; bound
    /// `ParticleWorld`).
    fn draw_emitter(&mut self, emitter: EmitterId, list: &mut DisplayList, pass: Pass);

    /// `func_801039E4`: the model of a marker, made ready to be drawn (`model::model_of`; bound
    /// `ResourceWorld`).
    fn model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;
    /// `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound
    /// `ModelWorld`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800B27E0`: a section of a model, the skeleton here (`ModelWorld::model_section`; bound
    /// `ModelWorld`).
    fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef>;
    /// `func_80103D48`, `func_80103D70`: keeps the actor's model in the cache or lets it go
    /// (`model::set_model_hold`; bound `ActorWorld + ModelWorld`).
    fn set_model_hold(&mut self, actor: ActorIndex, hold: bool);
    /// `func_80103CDC`: the vertices the actor draws a model with (`vertices::vertices_for`; bound
    /// `ActorWorld + ModelWorld + ModelRenderWorld`).
    fn vertices_for(
        &mut self,
        actor: ActorIndex,
        model: Option<AssetRef>,
    ) -> Option<VertexBufferRef>;
    /// `func_800AE080` with `func_800AE0B8`: how many bone matrices a list has, 1 without one
    /// (`BoneMatrixList::count_or`; bound `ModelRenderWorld`).
    fn bone_matrix_count(&mut self, matrices: Option<BoneMatricesId>) -> i32;
    /// `func_800AE080` with `func_800AE630`: where a bone is in the model
    /// (`BoneMatrixList::bone_position`; bound `ModelRenderWorld`).
    fn bone_position(
        &mut self,
        matrices: Option<BoneMatricesId>,
        skeleton: Option<ModelSectionRef>,
        bone: i32,
    ) -> Option<Vec3>;
    /// `func_800B2824` with `func_800AE080` and `func_800B0D80`: the centre and the radius of a hit
    /// sphere of a posed model (`hit_volumes::hit_sphere_place`; the volumes are `ModelWorld`'s,
    /// the matrices `ModelRenderWorld`'s).
    fn hit_sphere_place(
        &mut self,
        model: Option<AssetRef>,
        id: u8,
        pose: &VolumePose<'_>,
        matrices: Option<BoneMatricesId>,
    ) -> Option<(Vec3, f32)>;
    /// `_subaddieskeleton_entrypoint_3`: a point of the model drawn last, or the actor's position
    /// and false (`kit::skeleton::drawn_point_or_position`; bound `ActorWorld + EngineWorld`).
    fn drawn_point_or_position(&mut self, marker: MarkerId, point: i32) -> (Vec3, bool);
    /// `func_800DBEFC`: a point of the model drawn last (`ModelPoints::get`; `HitWorld::model_point`).
    fn model_point(&mut self, points: ModelPointsHandle, index: i32) -> Vec3;

    /// `func_80101808` with `func_801017D0`: draws the actor's model, which the kind prepares when
    /// it gets [`Message::PRE_DRAW`] (`model_draw::draw_with_hook` with
    /// `model_draw::pre_draw_by_message`; bound `DrawWorld`). The answer is what `func_800DE448`
    /// leaves in the result register, which nothing touches after it: the model it has drawn, or
    /// none if that was too far away, out of view or not loaded.
    fn draw_by_message(&mut self, actor: ActorIndex, list: &mut DisplayList) -> Option<AssetRef>;
    /// `func_800DE448`: draws a model; whether it was in view (`ModelRenderWorld::draw_model`; bound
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
    /// `func_800DF410`: the alpha of the next draw's environment colour
    /// (`ModelRenderWorld::set_env_alpha`; bound `ModelRenderWorld`).
    fn set_env_alpha(&mut self, alpha: i32);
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
    /// `func_800AE080` with `func_800DF72C`: the bone matrices of the next draw
    /// (`ModelRenderWorld::set_bone_matrices`; bound `ModelRenderWorld`).
    fn set_bone_matrices(&mut self, matrices: Option<BoneMatricesId>);
    /// `func_800DF738`: where the next draw leaves the model's points
    /// (`ModelRenderWorld::set_point_buffer`; bound `ModelRenderWorld`).
    fn set_point_buffer(&mut self, points: Option<ModelPointsHandle>);
    /// `func_800DF744`: selects what a part of the drawn model shows
    /// (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_800DF818`: the vertices of the next draw (`ModelRenderWorld::set_vertex_block`; bound
    /// `ModelRenderWorld`).
    fn set_vertex_block(&mut self, vertices: Option<VertexBufferRef>);
    /// `func_800DF830`: the render mode of the next draw (`ModelRenderWorld::set_render_mode`;
    /// bound `ModelRenderWorld`).
    fn set_render_mode(&mut self, mode: u32);
    /// `func_80101934`: what the actor's draw mode asks for (`model_draw::run_draw_mode`; bound
    /// `ActorWorld + EngineWorld + ModelRenderWorld`).
    fn run_draw_mode(&mut self, actor: ActorIndex);
}

/// The kind of this module, with the actor id it is registered under.
pub fn mr_patch_kinds<W: MrPatchServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        MR_PATCH,
        KindEntry {
            data: MR_PATCH_DATA,
            info: mr_patch_info::<W>,
        },
    )]
}

/// Mr. Patch's descriptor.
#[doc(alias = "chinflatableboss_entrypoint_0")]
pub fn mr_patch_info<W: MrPatchServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: MR_PATCH,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(mr_patch_block), None],
        ..ActorInfo::default()
    }
}

/// His block 0, made when the actor is.
fn mr_patch_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(MrPatch::default());
    block
}

/// His block, to read.
fn patch_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> &MrPatch {
    block(world, actor, 0)
}

/// His block, to change.
fn patch_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut MrPatch {
    block_mut(world, actor, 0)
}

/// His ROM content.
fn data<W: ContentWorld>(world: &W) -> &MrPatchData {
    &world.content().bosses.mr_patch.data
}

/// His state.
fn state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

fn position<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    let marker = world.actors().get(actor).marker;
    marker.expect("mr patch has a marker")
}

fn set_visible<W: ActorWorld>(world: &mut W, actor: ActorIndex, visible: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_visible(visible);
}

/// Whether a hint of his is on the screen, for which he stops.
fn set_talk_latched<W: ActorWorld>(world: &mut W, actor: ActorIndex, talks: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_talk_latched(talks);
}

fn set_draw_mode<W: ActorWorld>(world: &mut W, actor: ActorIndex, mode: i32) {
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_draw_mode(mode);
}

/// How wide he is now: the word that the motion's `velocity.x` is for him.
pub fn body_radius<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    local::<W, Motion>(world, actor).velocity.x
}

fn set_body_radius<W: ActorWorld>(world: &mut W, actor: ActorIndex, radius: f32) {
    local_mut::<W, Motion>(world, actor).velocity.x = radius;
}

/// Counts his timer down; whether it has just run out.
fn step_timer<W: MrPatchServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let has_run_out = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    has_run_out
}

/// Sets his timer to a random time.
fn set_random_timer<W: MrPatchServices>(world: &mut W, actor: ActorIndex, low: f32, high: f32) {
    let seconds = world.next_float_in(low, high);
    world.actors_mut().get_mut(actor).timer = seconds;
}

/// He says something.
fn say<W: MrPatchServices>(world: &mut W, actor: ActorIndex, text: u32, options: u32) {
    let this = world.actors().get(actor);
    let (marker, position) = (this.marker, this.position);
    world.start_dialog(marker, text, options, &position, SPEAKER);
}

/// Has the main player walk to a point; he is told of the arrival ([`Message::PLAYER_NOTICE`]).
fn walk_player_to<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    point: usize,
    pace: WalkPace,
) {
    let player = world.main_player();
    world.reset_drone_walk(player);
    tell_of_arrival(world, actor);
    let target = patch_of(world, actor).arena_points[point];
    let player = world.main_player();
    world.walk_to(player, &target, pace);
}

/// Has the main player's drone tell him when it arrives.
fn tell_of_arrival<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let marker = marker_word(marker_of(world, actor)) as i32;
    world.set_drone_on_arrival(player, Some(player_arrived::<W>), marker);
}

/// The hook of the player's walk: the notice goes to the marker the walk was given.
fn player_arrived<W: MrPatchServices>(world: &mut W, marker: i32, player: PlayerSlot) {
    let marker = word_marker(marker as u32).expect("the walk was given mr patch's marker");
    forward_player_notice(world, marker, player.0);
}

/// Mr. Patch's first update: whether he is still to be fought, his places, and the scene the map
/// starts with.
#[doc(alias = "func_8080000C_chinflatableboss")]
pub fn first_update<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    for flag in [
        flags::FIGHT_RUNNING,
        flags::INTRO_RUNNING,
        flags::LIGHTS_ON,
        flags::DEFLATED,
        flags::HIT_HINT_SHOWN,
    ] {
        world.clear_progress_flag(flag);
    }
    if world.progress_flag(flags::BEATEN) && !world.ending_cutscene_runs() {
        world.set_progress_flag(flags::DEFLATED);
        world.show_map_intro_text(true);
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    set_up(world, actor);
    set_up_points(world, actor);

    let phase = if world.progress_flag(flags::RETRY) {
        IntroPhase::RETRY
    } else {
        IntroPhase::WAITING
    };
    patch_mut(world, actor).phase = phase;
    let player = world.main_player();
    if !world.has_transformation_in(player, TransformationId::BANJO_KAZOOIE.mask()) {
        patch_mut(world, actor).phase = IntroPhase::NONE;
    }
    if world.ending_cutscene_runs() {
        set_draw_mode(world, actor, DRAWN_IN_TALK);
        let entry = if world.parade_camera_node() == PARADE_ENTRY_NODE {
            states::PARADE_ENTRY
        } else {
            states::PARADE
        };
        set_state(world, actor, entry);
    } else if patch_of(world, actor).phase == IntroPhase::RETRY {
        start_retry(world, actor);
    } else if world.in_replay_mode() {
        set_visible(world, actor, true);
        patch_mut(world, actor).phase = IntroPhase::WALKING_IN;
        walk_player_to(world, actor, INSIDE, WALK);
        shot(world, actor, shots::WALK_IN, HOLD);
    } else {
        set_visible(world, actor, false);
        world.show_map_intro_text(true);
    }
}

/// His size, his patches and his expression, before he has been drawn.
fn set_up<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let throws = data(world).throws[0] as u8;
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(FULL_SCALE);
    let position = this.position;
    let patch = patch_mut(world, actor);
    patch.in_first_area = true;
    patch.throws_left = throws;
    patch.head = position;
    patch.anchor_low = position;
    patch.anchor_high = position;
    set_body_radius(world, actor, FIRST_RADIUS);
    set_handlers_enabled(world.framework_mut(), actor, false);
    for index in 0..PATCHES {
        set_patch_state(world, actor, index, PatchState::INTACT);
    }
    for (area, id) in [FIRST_AREA_PROP, SECOND_AREA_PROP].into_iter().enumerate() {
        patch_mut(world, actor).areas[area] = world.between_props(id);
    }
    pick_next_home(world, actor);
    set_draw_mode(world, actor, DRAWN_IN_FIGHT);
    world.acquire_expression(actor, EXPRESSION, EXPRESSION_MODEL);
}

/// The places of the flight pads, of the boxing glove and of the player's walks.
fn set_up_points<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let prop_points = listed_props(world, FLIGHT_PAD_SELECTOR);
    patch_mut(world, actor).prop_points = prop_points;
    let helper_points = listed_props(world, GLOVE_SELECTOR);
    patch_mut(world, actor).helper_points = helper_points;

    let walks = world.props_of_id(WALK_PROP);
    assert!(
        walks.len() <= patch_of(world, actor).arena_points.len(),
        "mr patch: arena prop past the three records"
    );
    for (point, selector) in (0..walks.len()).zip(FIRST_WALK_SELECTOR..) {
        let walk = walks.iter().find(|walk| walk.selector == selector);
        let walk = walk.expect("mr patch: arena prop past the three records");
        patch_mut(world, actor).arena_points[point] = walk.position;
    }
}

/// The places something appears at, by their selector.
fn listed_props<W: MrPatchServices>(world: &mut W, selector: i32) -> Vec<FoundProp> {
    let props = world.props_of_id_and_selector(SPAWN_PROP, selector);
    assert!(
        props.len() <= LISTED_PROPS,
        "mr patch: prop list past twenty records"
    );
    props
}

/// The player comes back after a defeat: they stand before him at once, and the talk is short.
fn start_retry<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let patch = patch_mut(world, actor);
    patch.is_retry = true;
    patch.music_pending = true;
    let place = patch.arena_points[BEFORE_HIM];
    let position = position(world, actor);
    world.force_state(player, STAND);
    world.place(player, &place);
    world.set_control_lock_at(player, ControlLock::LISTENING, Some(&position));
    world.reset_drone_walk(player);
    world.place_player_camera_behind(player);
    world.set_progress_flag(flags::INTRO_RUNNING);
    shot(world, actor, shots::RETRY, HOLD);
    say(world, actor, texts::RETRY, RETRY_TALK);
    set_state(world, actor, states::GREETING);
    set_draw_mode(world, actor, DRAWN_IN_TALK);
}

/// He leaves: his expression and all air streams go.
#[doc(alias = "func_80800408_chinflatableboss")]
pub fn on_remove<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    world.release_expression(actor, EXPRESSION);
    for index in 0..PATCHES {
        if let Some(stream) = patch_mut(world, actor).streams[index].take() {
            world.free_emitter(stream);
        }
    }
    if let Some(jet) = patch_mut(world, actor).jet.take() {
        world.free_emitter(jet);
    }
}

/// Mr. Patch's update.
#[doc(alias = "func_808004A0_chinflatableboss")]
pub fn update<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    update_air(world, actor);
    world.update_expression(actor, None);
    update_intro(world, actor);
    update_hud(world, actor);
    update_state(world, actor);
    update_body_radius(world, actor);
}

/// The step of his state.
fn update_state<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    match state(world, actor) {
        states::INFLATING => {
            let data = data(world);
            let (first, then) = (data.inflating_squeaks, data.inflated_squeaks);
            squeak(world, actor, 0.3, 0.3, &first);
            squeak(world, actor, 0.3, 0.5, &then);
            if world.is_stopped(actor) {
                say(world, actor, texts::INTRO, TALK);
                blend_to_state(world, actor, states::GREETING);
            }
        }
        states::LIGHTS_ON => {
            let squeaks = data(world).lights_squeaks;
            squeak(world, actor, 0.5, 0.8, &squeaks);
            if world.has_passed(actor, 0.5) {
                world.set_progress_flag(flags::LIGHTS_ON);
            }
            if world.is_stopped(actor) {
                if patch_of(world, actor).is_retry {
                    start_fight(world, actor);
                } else {
                    say(world, actor, texts::FIGHT, TALK);
                    blend_to_state(world, actor, states::BRAGGING);
                }
            }
        }
        states::BOUNCING_HOME | states::BOUNCING => {
            if !world.actors().get(actor).behaviour.talk_latched() {
                wander(world, actor);
            }
        }
        states::RESTING => {
            if step_timer(world, actor) {
                next_attack(world, actor);
            }
        }
        states::WATCHING => {
            face_player(world, actor);
            if step_timer(world, actor) {
                move_on(world, actor);
            }
        }
        states::AIMING => {
            face_player(world, actor);
            if world.actors().get(actor).facing_target(AIMED) {
                set_state(world, actor, states::THROWING);
            }
        }
        states::THROWING => update_throwing(world, actor),
        states::HIT => {
            if world.has_passed(actor, 0.25) {
                let pitch = pitch_of_size(world, actor, 1.0, 1.4) * 0.8;
                world.set_default_pitch(pitch);
                let sound = data(world).hit_sound;
                play_at_head(world, actor, sound);
            }
            if world.is_stopped(actor) {
                set_state(world, actor, states::SHRINKING);
            }
        }
        states::SHRINKING => {
            shrink(world, actor);
            if world.is_stopped(actor) {
                if patches_left(world, actor) == 0 {
                    set_state(world, actor, states::BEATEN);
                } else {
                    next_attack(world, actor);
                }
            }
        }
        states::DEFLATING => update_deflating(world, actor),
        states::PARADE_ENTRY => {
            let squeaks = data(world).lights_squeaks;
            squeak(world, actor, 0.5, 0.8, &squeaks);
            if world.is_stopped(actor) {
                set_state(world, actor, states::PARADE);
            }
        }
        _ => {}
    }
}

/// He throws: his sound, the balloon bomb, and after the last one he moves on.
fn update_throwing<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    face_player(world, actor);
    if world.has_passed(actor, 0.3) {
        let pitch = pitch_of_size(world, actor, 0.9, 1.2);
        world.set_default_pitch(pitch);
        let sound = data(world).throw_sound;
        play_at_head(world, actor, sound);
    } else if world.has_passed(actor, 0.45) {
        world.defer_message(actor, later::THROW_BALLOON as u32);
        world.actors_mut().get_mut(actor).timer = 1.0;
        let patch = patch_mut(world, actor);
        patch.throws_left = patch.throws_left.wrapping_sub(1);
    } else if world.has_passed(actor, 0.999) && patch_of(world, actor).throws_left == 0 {
        move_on(world, actor);
    }
}

/// The air leaves him: the jet, and at the end the jiggy or the way back to the replay menu.
fn update_deflating<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let position = position(world, actor);
    let sound = data(world).deflate_sound;
    world.play_one_shot_at(actor, Some(&position), sound, 0.03);
    if world.has_passed(actor, 0.06) {
        let marker = marker_of(world, actor);
        let (valve, _) = world.drawn_point_or_position(marker, VALVE_POINT);
        let anchor = patch_of(world, actor).anchor_low;
        let script = data(world).jet_stream;
        let jet = emit_stream(world, actor, &valve, &anchor, script);
        patch_mut(world, actor).jet = jet;
    }
    if world.has_passed(actor, 0.43) {
        let anchor = patch_of(world, actor).anchor_high;
        let sound = data(world).deflated_sound;
        world.play_sound_script(Some(&anchor), Some(sound));
    }
    if world.is_stopped(actor) {
        world.set_theme_phase(themes::SILENT);
        world.set_progress_flag(flags::DEFLATED);
        if world.in_replay_mode() {
            set_state(world, actor, states::DEFLATED);
            release_shot(world, actor);
            world.leave_replay_entry();
        } else {
            world.set_progress_flag(flags::BEATEN);
            world.defer_message(actor, later::SPAWN_JIGGY as u32);
            set_state(world, actor, states::DEFLATED);
        }
    }
}

/// He turns to the player.
fn face_player<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let yaw = yaw_to_player(world.framework(), actor);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    world.turn_yaw(actor, TURN.0, TURN.1, TURN_TO_PLAYER);
}

/// He picks new places and sets out for the first.
fn move_on<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    pick_next_home(world, actor);
    next_attack(world, actor);
    face_destination(world, actor);
}

/// The yaw he turns to is that to his destination.
fn face_destination<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let destination = local::<W, Motion>(world, actor).anchor;
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = yaw_towards(this, &destination);
}

/// The pitch of a sound of his: the smaller he is, the higher.
fn pitch_of_size<W: ActorWorld>(world: &W, actor: ActorIndex, low: f32, high: f32) -> f32 {
    let scale = world.actors().get(actor).scale;
    remap_clamped(scale, FULL_SCALE, LAST_SCALE, low, high)
}

fn play_at_head<W: MrPatchServices>(world: &mut W, actor: ActorIndex, sound: SoundDesc) {
    let head = patch_of(world, actor).head;
    world.play_one_shot(actor, Some(&head), sound);
}

/// Mr. Patch's messages.
#[doc(alias = "func_80800A98_chinflatableboss")]
pub fn on_message<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT_END => return on_shot_end(world, actor, argument),
        Message::DIALOG_ENDED => {
            on_dialog_ended(world, actor, argument >> 16, i32::from(argument as i16));
        }
        Message::DIALOG_STEP => on_dialog_step(world, actor, argument >> 16),
        Message::AFTER_LOOP => match argument {
            later::CALL_HELPERS => call_helpers(world, actor),
            later::THROW_BALLOON => throw_balloon(world, actor),
            later::SPAWN_ARENA_PROPS => spawn_arena_props(world, actor),
            later::SPAWN_JIGGY => spawn_jiggy(world, actor),
            _ => {}
        },
        Message::PLAYER_NOTICE => on_player_arrived(world, actor),
        Message::STRUCK => on_struck(world, actor),
        Message::SHOT => on_shot(world, actor),
        Message::TARGET_STAND_POINT => {
            let head = patch_of(world, actor).head;
            world.replies_mut().set_vector(&head);
        }
        conga::messages::WALK_IN => on_walk_in(world, actor),
        Message::ACTIVATED => {
            if patch_of(world, actor).music_pending {
                patch_mut(world, actor).music_pending = false;
                world.set_theme_phase(themes::TALK);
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
            set_state(world, actor, states::BRAGGING);
        }
        Message::PRE_DRAW => {
            let model = (argument != 0).then_some(AssetRef(argument as u32));
            pre_draw(world, actor, model);
        }
        Message::TARGET_POINTS => return answer_target_points(world, actor),
        _ => return 0,
    }
    HANDLED
}

/// A camera shot has come to its end: what follows it.
fn on_shot_end<W: MrPatchServices>(world: &mut W, actor: ActorIndex, node: i32) -> i32 {
    match node {
        shots::JIGGY => {
            set_state(world, actor, states::JIGGY_SHOWN);
            shot(world, actor, shots::DOOR, FREEZE);
            send_to_actor_id(world, MR_PATCH_ARENA_DOOR.0 as i32, door::messages::OPEN, 0);
            return NEXT_SHOT;
        }
        shots::DOOR => {
            patch_mut(world, actor).shot = HeldShot(false);
            world.framework_mut().mark_for_deletion(actor);
        }
        shots::LIGHTS_ON if !patch_of(world, actor).is_retry => {
            shot(world, actor, shots::BRAGGING, HOLD);
            return NEXT_SHOT;
        }
        shots::FLIGHT_PADS => patch_mut(world, actor).shot = HeldShot(false),
        shots::BRAGGING | shots::ARRIVAL | shots::RETRY => {
            patch_mut(world, actor).shot_ended = true;
        }
        shots::GLOVE => {
            world.defer_message(actor, later::SPAWN_ARENA_PROPS as u32);
            shot(world, actor, shots::FLIGHT_PADS, FREEZE);
            return NEXT_SHOT;
        }
        _ => {}
    }
    SHOT_OVER
}

/// The player has arrived: inside the door, from where they walk on, or before him.
fn on_player_arrived<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let patch = patch_mut(world, actor);
    if patch.phase == IntroPhase::WALKING_IN {
        patch.phase = IntroPhase::ARRIVED;
        patch.shot_ended = false;
        walk_player_to(world, actor, BEFORE_HIM, WALK);
        shot(world, actor, shots::ARRIVAL, HOLD);
        say(world, actor, texts::ARRIVAL, ARRIVAL_TALK);
        send_to_actor_id(
            world,
            MR_PATCH_ARENA_DOOR.0 as i32,
            door::messages::CLOSE,
            0,
        );
    } else {
        patch.noticed = true;
        let player = world.main_player();
        let position = position(world, actor);
        world.set_control_lock_at(player, ControlLock::LISTENING, Some(&position));
    }
}

/// Conga lets the player in.
fn on_walk_in<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    set_visible(world, actor, true);
    patch_mut(world, actor).phase = IntroPhase::WALKING_IN;
    world.reset_drone_walk(player);
    world.set_drone_byte_04(player, 1);
    let marker = marker_word(marker_of(world, actor)) as i32;
    world.set_drone_on_arrival(player, Some(player_arrived::<W>), marker);
    let target = patch_of(world, actor).arena_points[INSIDE];
    world.walk_to(player, &target, WALK);
    shot(world, actor, shots::WALK_IN, HOLD);
}

/// The places of the patches that are left, for who aims at him; none before he has been drawn.
fn answer_target_points<W: MrPatchServices>(world: &mut W, actor: ActorIndex) -> i32 {
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return 0;
    }
    let mut count = 0;
    for patch in 0..PATCHES {
        if patch_of(world, actor).patches[patch] == PatchState::INTACT {
            let (point, _) = section_point(world, actor, patch + FIRST_PATCH_SECTION);
            world.content_mut().bosses.mr_patch.target_points[count] = point;
            count += 1;
        }
    }
    let targets = Some(ReplyRef::MrPatchTargets);
    world.replies_mut().set_pointer(targets);
    count as i32
}

/// Starts the animation of a state and does what the state begins with.
#[doc(alias = "func_80800F84_chinflatableboss")]
pub fn set_state<W: MrPatchServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    world.play_animation(actor, state);
    match state {
        states::THROWING => {
            world.set_transition_duration(actor, BLEND);
            let throws = data(world).throws[attack_phase(world, actor)];
            patch_mut(world, actor).throws_left = throws as u8;
        }
        states::SHRINKING => {
            world.set_transition_duration(actor, BLEND);
            patch_mut(world, actor).shrink_from = world.actors().get(actor).scale;
        }
        states::BEATEN => {
            shot(world, actor, shots::BEATEN, FREEZE_AND_HOLD);
            say(world, actor, texts::DEFEATED, BEATEN_TALK);
            set_collidable(world, actor, false);
            world.set_transition_duration(actor, BLEND);
        }
        states::DEFLATED => set_visible(world, actor, false),
        _ => {}
    }
}

/// [`set_state`], blended in as the states of the talk are.
fn blend_to_state<W: MrPatchServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    set_state(world, actor, state);
    world.set_transition_duration(actor, BLEND);
}

/// The patch the last contact was with, unless it was another part of him or a torn one.
fn touched_patch<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<usize> {
    let section = world.markers().get(marker_of(world, actor)).contact_kind() as usize;
    let patch = section.checked_sub(FIRST_PATCH_SECTION)?;
    let state = patch_of(world, actor).patches.get(patch)?;
    (*state != PatchState::BURST).then_some(patch)
}

/// The player has struck a patch instead of shooting at it: once he gives them a hint.
#[doc(alias = "func_808010BC_chinflatableboss")]
pub fn on_struck<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    if !world.progress_flag(flags::HIT_HINT_SHOWN) && touched_patch(world, actor).is_some() {
        say(world, actor, texts::HIT_HINT, SHORT_TALK);
        world.set_progress_flag(flags::HIT_HINT_SHOWN);
        set_talk_latched(world, actor, true);
    }
}

/// A shot has hit him: a patch that is left tears.
#[doc(alias = "func_80801164_chinflatableboss")]
pub fn on_shot<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let Some(patch) = touched_patch(world, actor) else {
        return;
    };
    let (point, radius) = section_point(world, actor, patch + FIRST_PATCH_SECTION);
    let sound = data(world).burst_sound;
    world.play_one_shot(actor, Some(&point), sound);
    burst_particles(world, actor, &point, radius);
    let anchor = patch_anchor(world, actor, patch);
    let script = data(world).patch_stream;
    let stream = emit_stream(world, actor, &point, &anchor, script);
    patch_mut(world, actor).streams[patch] = stream;
    set_patch_state(world, actor, patch, PatchState::BURST);
    blend_to_state(world, actor, states::HIT);
    patch_mut(world, actor).hit_once = true;
    match patches_left(world, actor) {
        0 => {
            world.set_progress_flag(flags::LAST_PATCH_BURST);
            shot(world, actor, shots::LAST_PATCH, FREEZE_AND_HOLD);
        }
        11 => {
            world.set_progress_flag(flags::HIT_HINT_SHOWN);
            say(world, actor, texts::FIRST_BURST, SHORT_TALK);
            shot(world, actor, shots::FIRST_BURST, HOLD);
            set_talk_latched(world, actor, true);
        }
        _ => {}
    }
}

/// The shreds of the patch that was hit fly away from the air's anchor.
#[doc(alias = "func_808012EC_chinflatableboss")]
pub fn burst_particles<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    position: &Vec3,
    radius: i32,
) {
    let section = world.markers().get(marker_of(world, actor)).contact_kind() as usize;
    let patch = section - FIRST_PATCH_SECTION;
    let anchor = patch_anchor(world, actor, patch);
    let radius = radius as f32;
    let mut target = Vec3::ZERO;
    subtract(&mut target, position, &anchor);
    set_length(&mut target, radius * 0.5);
    add_assign(&mut target, position);
    let scale = world.actors().get(actor).scale;
    let script = data(world).shreds;
    let shreds = world.run_particle_script(
        EmitterId::default(),
        Some(position),
        Some(&target),
        scale,
        script,
    );
    let inner = truncate_to_i32(radius * 0.4);
    let outer = truncate_to_i32(radius * 0.6);
    world.set_sphere_radius_range(shreds, inner as i16, outer as i16);
    let sprite = data(world).shred_sprites[patch];
    world.set_emitter_asset_type_from(shreds, sprite);
    world.spawn_particles(shreds, 8);
}

/// Prepares the draw of his model: the pose, the look, and which patches are torn.
#[doc(alias = "func_80801418_chinflatableboss")]
pub fn pre_draw<W: MrPatchServices>(world: &mut W, actor: ActorIndex, model: Option<AssetRef>) {
    world.set_model_hold(actor, true);
    world.apply_look_at(actor);
    if !world.actors().get(actor).lifecycle.kind_latch() {
        update_body_radius(world, actor);
    }
    let matrices = bone_matrices_of(world.framework(), actor);
    world.set_bone_matrices(matrices);
    world.set_render_mode(MODEL_MODE);
    let points = world.framework().body.shared_points;
    world.set_point_buffer(Some(points));
    let vertices = world.vertices_for(actor, model);
    world.set_vertex_block(vertices);
    let this = world.actors().get(actor);
    let (light_mode, alpha) = (this.presentation.light_mode(), this.alpha());
    let instance = this.vertex_instance;
    world.set_render_callbacks(RENDER_CALLBACKS, light_mode as i32, 0, alpha.into());
    world.set_packed_vertices_of(instance);
    world.run_draw_mode(actor);
    world.set_model_hold(actor, false);
    let parts = patch_of(world, actor).parts;
    for (part, value) in (FIRST_PART..).zip(parts) {
        world.set_part_selector(part, value.into());
    }
    let this = world.actors_mut().get_mut(actor);
    this.activity.set_drawn_this_frame(true);
    this.lifecycle.set_kind_latch(false);
}

/// Draws him, his shadows and the air that leaves him, and notes where his head and the anchors of
/// the air are.
#[doc(alias = "func_80801554_chinflatableboss")]
pub fn draw<W: MrPatchServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let model = world.draw_by_message(actor, list);
    if world.actors().get(actor).activity.drawn_this_frame() {
        let points = world.framework().body.shared_points;
        patch_mut(world, actor).head = world.model_point(points, HEAD_POINT);
        patch_mut(world, actor).anchor_low = world.model_point(points, LOW_ANCHOR_POINT);
        patch_mut(world, actor).anchor_high = world.model_point(points, HIGH_ANCHOR_POINT);
    }
    if let Some(model) = model
        && state(world, actor).0 < states::DEFLATED.0
    {
        draw_shadows(world, actor, list, model);
    }
    for index in 0..PATCHES {
        if let Some(stream) = patch_of(world, actor).streams[index] {
            world.draw_emitter(stream, list, Pass::First);
        }
    }
    if let Some(jet) = patch_of(world, actor).jet {
        world.draw_emitter(jet, list, Pass::First);
    }
}

/// The shadows of two bones and of his body, on the ground he stands on.
fn draw_shadows<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
    model: AssetRef,
) {
    let skeleton = world.model_section(model, Section::Skeleton);
    let shadow = world.cached_asset(SHADOW_MODEL);
    let radius = body_radius(world, actor);
    let this = world.actors().get(actor);
    let (position, rotation) = (this.position, this.rotation);
    for bone in SHADOW_BONES {
        let matrices = bone_matrices_of(world.framework(), actor);
        let Some(mut place) = world.bone_position(matrices, skeleton, bone) else {
            continue;
        };
        scale_assign(&mut place, radius);
        let Vec3 { x, y, z } = place;
        rotate_xyz(&mut place, &rotation, x, y, z);
        add_assign(&mut place, &position);
        place.y = position.y;
        draw_shadow(world, actor, list, &place, radius * SHADOW_SCALE, shadow);
    }
    let scale = radius * FULL_SCALE * SHADOW_SCALE;
    draw_shadow(world, actor, list, &position, scale, shadow);
}

fn draw_shadow<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
    place: &Vec3,
    scale: f32,
    shadow: Option<AssetRef>,
) {
    let alpha = world.actors().get(actor).alpha();
    world.set_env_alpha(alpha.into());
    world.set_render_mode(SHADOW_MODE);
    world.draw_model(list, Some(place), Some(&Vec3::ZERO), scale, None, shadow);
}

/// Picks a random place in the other area, and one near the arena's middle to visit before it.
#[doc(alias = "func_8080183C_chinflatableboss")]
pub fn pick_next_home<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let height = position(world, actor).y;
    let patch = patch_mut(world, actor);
    patch.in_first_area = !patch.in_first_area;
    let area = patch.areas[usize::from(!patch.in_first_area)];
    let [x, z] = world.random_point(&area);
    patch_mut(world, actor).next_home = Vec3::new(x.into(), height, z.into());
    let x = world.next_float_in(0.0, FIRST_PLACE_RANGE);
    let z = world.next_float_in(0.0, FIRST_PLACE_RANGE);
    local_mut::<W, Motion>(world, actor).anchor = Vec3::new(x, height, z);
    patch_mut(world, actor).go_home_next = true;
}

/// The point the air of a patch streams away from: the upper one for the patches 3 to 5.
#[doc(alias = "func_80801904_chinflatableboss")]
pub fn patch_anchor<W: ActorWorld>(world: &W, actor: ActorIndex, patch: usize) -> Vec3 {
    let this = patch_of(world, actor);
    if (3..6).contains(&patch) {
        this.anchor_high
    } else {
        this.anchor_low
    }
}

/// A text of his is over.
#[doc(alias = "func_80801958_chinflatableboss")]
pub fn on_dialog_ended<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    text: i32,
    choice: i32,
) {
    match text as u32 {
        texts::ARRIVAL => return,
        texts::INTRO | texts::RETRY => {
            if text as u32 == texts::INTRO {
                let placement = IntroPlacement::LowCentre;
                world.show_intro_text(NAME_STRINGS, NAME_LINE, NAME_TIMING, placement);
            }
            blend_to_state(world, actor, states::LIGHTS_ON);
            shot(world, actor, shots::LIGHTS_ON, HOLD);
        }
        texts::FIGHT => start_fight(world, actor),
        texts::FIRST_BURST | texts::HIT_HINT => set_talk_latched(world, actor, false),
        texts::DEFEATED => {
            world.set_smooth_transition(actor, false);
            let this = world.actors_mut().get_mut(actor);
            this.set_scale(this.scale * 4.0);
            set_state(world, actor, states::DEFLATING);
            update_body_radius(world, actor);
            shot(world, actor, shots::DEFLATING, DEFLATING_SHOT);
        }
        texts::REPLAY_DIED => {
            if choice > 0 {
                world.restart_replay_entry();
            } else {
                world.leave_replay_entry();
            }
        }
        _ => {}
    }
    world.set_transition_duration(actor, BLEND);
}

/// A text of his asks for something: the one after the first hit sends for the boxing glove.
#[doc(alias = "func_80801AD8_chinflatableboss")]
pub fn on_dialog_step<W: MrPatchServices>(world: &mut W, actor: ActorIndex, text: i32) {
    if text as u32 == texts::FIRST_BURST {
        world.defer_message(actor, later::CALL_HELPERS as u32);
    }
}

/// He bounces towards his destination. There he goes on to the next place, watches the player, or
/// attacks once somebody has hit him.
#[doc(alias = "func_80801B04_chinflatableboss")]
pub fn wander<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    face_destination(world, actor);
    let step = world.frame_delta() * ACCELERATION;
    let walk_speed = patch_of(world, actor).walk_speed;
    let motion = local_mut::<W, Motion>(world, actor);
    motion.speed = approach(motion.speed, walk_speed, step);
    world.turn_yaw(actor, TURN.0, TURN.1, TURN_TO_HOME);
    let time = world.animation_timer(actor);
    let share = evaluate(&data(world).bounce_curve, time);
    let mut motion = *local::<W, Motion>(world, actor);
    world.move_actor_scaled(actor, &mut motion, MoveSteps(5), share);
    *local_mut(world, actor) = motion;

    if !is_point_in_circle_xz(&motion.anchor, HOME_RADIUS, &position(world, actor)) {
        return;
    }
    let patch = patch_of(world, actor);
    if patch.go_home_next {
        set_state(world, actor, states::RESTING);
        let patch = patch_mut(world, actor);
        patch.go_home_next = false;
        let home = patch.next_home;
        local_mut::<W, Motion>(world, actor).anchor = home;
        set_random_timer(world, actor, 4.0, 6.0);
    } else if !patch.hit_once {
        set_state(world, actor, states::WATCHING);
        set_random_timer(world, actor, 6.0, 8.0);
    } else {
        set_state(world, actor, states::AIMING);
    }
    world.set_transition_duration(actor, BLEND);
}

/// How far the fight is, 0 to 6: one more for every two torn patches.
#[doc(alias = "func_80801C7C_chinflatableboss")]
pub fn attack_phase<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    (PATCHES - patches_left(world, actor)) / 2
}

/// How many patches are not torn.
#[doc(alias = "func_80801CB4_chinflatableboss")]
pub fn patches_left<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    let patches = &patch_of(world, actor).patches;
    patches.iter().filter(|&&p| p != PatchState::BURST).count()
}

/// He throws a balloon bomb from his head; it is as large as he is.
///
/// # Panics
///
/// "mr patch: balloon spawn failed" if there is none (the original writes through NULL).
#[doc(alias = "func_80801D38_chinflatableboss")]
pub fn throw_balloon<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let phase = attack_phase(world, actor);
    let head = patch_of(world, actor).head;
    let balloon = spawn_at_point(world, BALLOON_BOMB, &head, 0);
    let balloon = balloon.expect("mr patch: balloon spawn failed");
    let this = world.actors().get(actor);
    let (scale, marker) = (this.scale, this.marker);
    let left = patches_left(world, actor);
    let flight_time = data(world).flight_times[phase];
    let bomb = world.actors_mut().get_mut(balloon);
    bomb.set_scale(scale);
    bomb.partner = marker;
    bomb.ids.set_kind_value(left as u32);
    bomb.timer = flight_time;
}

/// A boxing glove and its base appear. The first time that is shown; later the flight pads follow
/// at once.
#[doc(alias = "func_80801DE0_chinflatableboss")]
pub fn call_helpers<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let place = patch_of(world, actor).helper_points.first().copied();
    let place = place.expect("mr patch: the arena has a place for the boxing glove");
    let yaw = truncate_to_i32(place.yaw);
    let glove = spawn_at_point(world, BOXING_GLOVE, &place.position, yaw);
    let glove = glove.expect("mr patch: boxing glove spawn failed");
    let flags = AppearFlags(AppearFlags::SOUND | AppearFlags::FADE_TARGET);
    world.appear_effect(glove, flags, AppearKind(0), 1.0);
    spawn_at_point(world, BOXING_GLOVE_BASE, &place.position, yaw);
    if world.progress_flag(flags::HELPERS_SEEN) {
        release_shot(world, actor);
        spawn_arena_props(world, actor);
    } else {
        world.set_progress_flag(flags::HELPERS_SEEN);
        shot(world, actor, shots::GLOVE, FREEZE_AND_HOLD);
    }
}

/// The flight pads appear.
#[doc(alias = "func_80801EA0_chinflatableboss")]
pub fn spawn_arena_props<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    for index in 0..patch_of(world, actor).prop_points.len() {
        let place = patch_of(world, actor).prop_points[index];
        let yaw = truncate_to_i32(place.yaw);
        let pad = spawn_at_point(world, FLIGHT_PAD, &place.position, yaw);
        let pad = pad.expect("mr patch: flight pad spawn failed");
        let flags = AppearFlags(AppearFlags::FADE_TARGET);
        world.appear_effect_now(pad, flags, AppearKind(2), 1.0);
    }
}

/// The jiggy falls into the arena, and the camera follows it.
#[doc(alias = "func_80801F4C_chinflatableboss")]
pub fn spawn_jiggy<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let mut place = position(world, actor);
    place.y = JIGGY_HEIGHT;
    let jiggy = world.spawn_collectible_now(JIGGY, Some(&place), 0, None);
    let marker = world.actors().get(actor).marker;
    boss_shot::start::<W, MrPatch>(world, actor, jiggy, marker, shots::JIGGY, JIGGY_SHOT);
}

/// Air streams from a point away from another; the emitter.
#[doc(alias = "func_80801FC0_chinflatableboss")]
#[doc(alias = "func_8080200C_chinflatableboss")]
pub fn emit_stream<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    from: &Vec3,
    anchor: &Vec3,
    script: ParticleScriptRef,
) -> Option<EmitterId> {
    let scale = world.actors().get(actor).scale * 0.75;
    let none = EmitterId::default();
    let stream = world.run_particle_script(none, Some(from), Some(anchor), scale, script);
    (stream != none).then_some(stream)
}

/// Keeps the air streams and their hiss at the torn patches, and those of the deflating at the
/// valve, until they are spent.
#[doc(alias = "func_80802058_chinflatableboss")]
pub fn update_air<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let positional = this.territory.sounds_are_positional();
    let hiss = data(world).hiss;
    for index in 0..PATCHES {
        let patch = patch_of(world, actor);
        let (stream, sound) = (patch.streams[index], patch.stream_sounds[index]);
        if stream.is_none() && sound.is_none() {
            continue;
        }
        let section = index + FIRST_PATCH_SECTION;
        // The original passes the section here, not the patch (see the module's documentation).
        let anchor = patch_anchor(world, actor, section);
        let (point, _) = section_point(world, actor, section);
        let heard = stream.is_some_and(|s| world.live_particle_count(s) >= HEARD_PARTICLES);
        let sound = world.update_source(sound, &point, heard, hiss, positional);
        patch_mut(world, actor).stream_sounds[index] = sound;
        if let Some(stream) = stream
            && !stream_goes_on(world, actor, stream, &point, &anchor)
        {
            patch_mut(world, actor).streams[index] = None;
        }
    }

    let patch = patch_of(world, actor);
    let (jet, sound) = (patch.jet, patch.jet_sound);
    if jet.is_none() && sound.is_none() {
        return;
    }
    let marker = marker_of(world, actor);
    let (valve, _) = world.drawn_point_or_position(marker, VALVE_POINT);
    let heard = jet.is_some() && world.animation_timer(actor) < JET_HEARD_UNTIL;
    let sound = world.update_source(sound, &valve, heard, hiss, positional);
    patch_mut(world, actor).jet_sound = sound;
    let anchor = patch_of(world, actor).anchor_low;
    if let Some(jet) = jet
        && !stream_goes_on(world, actor, jet, &valve, &anchor)
    {
        patch_mut(world, actor).jet = None;
    }
}

/// Gives an air stream a frame; one that is spent is freed, and the answer is no.
fn stream_goes_on<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    stream: EmitterId,
    from: &Vec3,
    anchor: &Vec3,
) -> bool {
    let scale = world.actors().get(actor).scale;
    world.run_script_then_update(stream, Some(from), Some(anchor), scale, None);
    let is_spent = world.emitter_is_finished(stream);
    if is_spent {
        world.free_emitter(stream);
    }
    !is_spent
}

/// He squeaks at each of the times, one after the other higher.
#[doc(alias = "func_80802264_chinflatableboss")]
pub fn squeak<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    low: f32,
    high: f32,
    times: &[f32],
) {
    let script = data(world).squeak;
    for (index, &time) in times.iter().enumerate() {
        if world.has_passed(actor, time) {
            let pitch = remap_clamped(index as f32, 0.0, times.len() as f32, low, high);
            let position = position(world, actor);
            let source = world.new_one_shot(actor, Some(&position));
            let id = source.unwrap_or(SourceId::NONE);
            world.set_pitch_curve(id, 0.15, 0.25, pitch, pitch + 0.12);
            world.run_sound_script(source, Some(&position), Some(script));
        }
    }
}

/// How large he is with the patches he has left.
#[doc(alias = "func_808023B0_chinflatableboss")]
pub fn full_scale<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    let burst = PATCHES - patches_left(world, actor);
    (0..burst).fold(FULL_SCALE, |scale, _| scale * SCALE_PER_BURST)
}

/// He shrinks to the size of the patches he has left, with the time of the animation.
#[doc(alias = "func_80802450_chinflatableboss")]
pub fn shrink<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let from = patch_of(world, actor).shrink_from;
    let loss = from - full_scale(world, actor);
    let scale = from - loss * world.animation_timer(actor);
    world.actors_mut().get_mut(actor).set_scale(scale);
}

/// He sets out for his destination, faster the more patches are torn.
#[doc(alias = "func_808024BC_chinflatableboss")]
pub fn next_attack<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let speeds = data(world).walk_speeds;
    let speed = f32::from(speeds[attack_phase(world, actor)]);
    patch_mut(world, actor).walk_speed = speed;
    local_mut::<W, Motion>(world, actor).speed = 0.0;
    let state = if patch_of(world, actor).go_home_next {
        states::BOUNCING_HOME
    } else {
        states::BOUNCING
    };
    set_state(world, actor, state);
    world.set_duration(actor, f32::from(speeds[0]) / speed * BOUNCE_DURATION);
    world.set_transition_duration(actor, BLEND);
}

/// Where a hit section of his is, and its radius in whole units; his position and 0 while he has no
/// pose or the model no such section.
#[doc(alias = "func_80802590_chinflatableboss")]
pub fn section_point<W: MrPatchServices>(
    world: &mut W,
    actor: ActorIndex,
    section: usize,
) -> (Vec3, i32) {
    let matrices = bone_matrices_of(world.framework(), actor);
    let position = position(world, actor);
    if world.bone_matrix_count(matrices) == 0 {
        return (position, 0);
    }
    let marker = marker_of(world, actor);
    let model = world.model_of(marker);
    let this = world.actors().get(actor);
    let rotation = Vec3::new(0.0, this.rotation.y, 0.0);
    let pose = VolumePose {
        position: &position,
        rotation: &rotation,
        scale: this.scale,
    };
    match world.hit_sphere_place(model, section as u8, &pose, matrices) {
        Some((centre, radius)) => (centre, truncate_to_i32(radius)),
        None => (position, 0),
    }
}

/// Poses him and takes his radius from the size of a bone, once a frame.
#[doc(alias = "func_8080267C_chinflatableboss")]
pub fn update_body_radius<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).lifecycle.visible() {
        return;
    }
    let marker = marker_of(world, actor);
    let model = world.model_of(marker);
    let skeleton = model.and_then(|model| world.model_section(model, Section::Skeleton));
    world.evaluate_animation(actor);
    let matrices = bone_matrices_of(world.framework(), actor);
    world.build_bone_matrices(actor, matrices, skeleton);
    let bone = world.bone_scale(actor, RADIUS_BONE);
    let radius = bone.x * world.actors().get(actor).scale;
    set_body_radius(world, actor, radius);
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(true);
}

/// The scene before the fight: he begins to talk once the player stands before him, and has them
/// step aside once the lights go on.
#[doc(alias = "func_8080272C_chinflatableboss")]
pub fn update_intro<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    let patch = patch_of(world, actor);
    match patch.phase {
        IntroPhase::ARRIVED if patch.shot_ended && patch.noticed => {
            if !patch.started {
                world.set_progress_flag(flags::INTRO_RUNNING);
                blend_to_state(world, actor, states::INFLATING);
                set_draw_mode(world, actor, DRAWN_IN_TALK);
                shot(world, actor, shots::INTRO, HOLD);
                patch_mut(world, actor).started = true;
                world.set_theme_phase(themes::TALK);
            }
            step_aside_in_the_light(world, actor, false);
        }
        IntroPhase::RETRY => step_aside_in_the_light(world, actor, true),
        _ => {}
    }
}

/// Once the lights go on, the player steps aside; `noticed` is whether he then takes them for
/// arrived.
fn step_aside_in_the_light<W: MrPatchServices>(world: &mut W, actor: ActorIndex, noticed: bool) {
    if state(world, actor) != states::LIGHTS_ON {
        return;
    }
    let patch = patch_mut(world, actor);
    patch.shot_ended = false;
    patch.noticed = noticed;
    let player = world.main_player();
    world.set_control_lock(player, ControlLock::NONE);
    walk_player_to(world, actor, ASIDE, WALK_ASIDE);
    patch_mut(world, actor).phase = IntroPhase::LIGHTS;
}

/// The talk is over: he can be hit and sets out.
#[doc(alias = "func_80802910_chinflatableboss")]
pub fn start_fight<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    world.set_theme_phase(themes::FIGHT);
    release_shot(world, actor);
    world.reset_main_camera();
    next_attack(world, actor);
    world.set_progress_flag(flags::FIGHT_RUNNING);
    world.set_progress_flag(flags::RETRY);
    world.unlock_frontend_entry(REPLAY_ENTRY);
    let player = world.main_player();
    world.set_control_lock(player, ControlLock::NONE);
    patch_mut(world, actor).phase = IntroPhase::FIGHT;
    set_collidable(world, actor, true);
    set_handlers_enabled(world.framework_mut(), actor, true);
}

/// Shows how many patches are left while the fight is on.
#[doc(alias = "func_808029AC_chinflatableboss")]
pub fn update_hud<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(flags::FIGHT_RUNNING) && !world.progress_flag(flags::DEFLATED) {
        let left = patches_left(world, actor);
        world.show_counter(PATCH_COUNTER, left as u32, 0);
    }
}

/// Starts a camera shot that tracks him.
#[doc(alias = "func_80802A00_chinflatableboss")]
pub fn shot<W: MrPatchServices>(world: &mut W, actor: ActorIndex, node: i32, flags: PodFlags) {
    let marker = world.actors().get(actor).marker;
    boss_shot::start::<W, MrPatch>(world, actor, marker, marker, node, flags);
}

fn release_shot<W: MrPatchServices>(world: &mut W, actor: ActorIndex) {
    boss_shot::release::<W, MrPatch>(world, actor);
}

/// Sets a patch's state and the parts of the model that show it: one for each of the first nine,
/// two for each of the last three.
#[doc(alias = "func_80802AD8_chinflatableboss")]
pub fn set_patch_state<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    patch: usize,
    state: PatchState,
) {
    let this = patch_mut(world, actor);
    this.patches[patch] = state;
    if patch >= 9 {
        let part = 2 * patch - 9;
        this.parts[part] = state.0;
        this.parts[part + 1] = state.0;
    } else {
        this.parts[patch] = state.0;
    }
}

#[cfg(test)]
mod tests;
