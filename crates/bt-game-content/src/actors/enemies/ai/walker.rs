//! The walker (`su/coaster.c`): the state machine the ground enemies share. A walker idles,
//! strolls and walks inside its territory, notices a player its kind does not ignore, chases and
//! attacks, flees from what it fears, is hurt, stunned, set on fire and beaten, and a controller
//! can drive it instead ([`input_control`]).
//!
//! The walker's **part** ([`Walker`]) is the first 0x1C bytes of data block 0; a member kind with
//! data of its own keeps a state that holds the part ([`WalkerHost`]). Every function that reads
//! the part is generic over the world and the host state and names the host by a turbofish:
//! `walker::update::<W, Hillbilly>`. The local block is the move steps' [`Motion`]; the
//! expression is in data block 1 ([`common::EXPRESSION_SLOT`]).
//!
//! A state change is asked for by a message to the actor itself ([`request_state`],
//! [`Message::STATE_REQUEST`]): the member's message hook decides, the library's default
//! ([`on_message`]) accepts. The states are [`state`]'s numbers; the actor's state number is the
//! one the animation code, the respawn and the members write.

pub mod common;
pub mod hit;
pub mod input_control;
pub mod params;

use bt_audio::sfx::SourceId;
use bt_core::math::angle::{is_angle_within, signed_angle_difference, yaw_of_xz_vector};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::scalar::{approach, max_f32};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{ShortVec3, Vec3, distance_squared, distance_squared_xz};
use bt_core::time::seconds_to_frames;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::kit::section::SectionOptions;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::{Message, ReplyRef, send_message};
use bt_game_core::actors::framework::respawn::{RespawnState, record_home};
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{Embeds, KindState, block, block_part, block_part_mut};
use bt_game_core::actors::player::{AttackKind, MovementClass, PlayerSlot, TransformationMask};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_input::controller::Button;
use bt_render::particles::manager::EmitterId;

use self::common::{AiServices, acquire_expression_with, answer_look_angles, hold_gaze};
use self::params::{WalkerCue, WalkerKind, WalkerKindRow};
use crate::handlers::WALKER_HIT;

/// The walker's states: constants of the actor's state number (O5: any number passes; a member's
/// own states start at [`FIRST_OF_MEMBER`](state::FIRST_OF_MEMBER)).
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// The first frame: idles or strolls.
    pub const START: AnimationIndex = AnimationIndex(1);
    /// Stands about.
    pub const IDLE: AnimationIndex = AnimationIndex(2);
    /// Strolls inside its territory.
    pub const STROLL: AnimationIndex = AnimationIndex(3);
    /// Walks inside its territory.
    pub const WALK: AnimationIndex = AnimationIndex(4);
    /// Turns towards a target it noticed.
    pub const NOTICE: AnimationIndex = AnimationIndex(5);
    /// Turns back from an obstacle.
    pub const TURN_BACK: AnimationIndex = AnimationIndex(6);
    /// Shows that it saw the target.
    pub const ALERT: AnimationIndex = AnimationIndex(7);
    /// Runs after the target.
    pub const CHASE: AnimationIndex = AnimationIndex(8);
    /// Attacks the target.
    pub const ATTACK: AnimationIndex = AnimationIndex(9);
    /// Runs away from what it fears.
    pub const FLEE: AnimationIndex = AnimationIndex(10);
    /// Flinches from a blow.
    pub const FLINCH: AnimationIndex = AnimationIndex(11);
    /// Dies.
    pub const DIE: AnimationIndex = AnimationIndex(12);
    /// Is dead.
    pub const DEAD: AnimationIndex = AnimationIndex(13);
    /// Leaves (fades out) when a controller lets go of it outside its territory.
    pub const LEAVE: AnimationIndex = AnimationIndex(14);
    /// Is stunned.
    pub const STUNNED: AnimationIndex = AnimationIndex(15);
    /// Is away (a row of two members' respawn tables; no code of the library enters it).
    pub const AWAY: AnimationIndex = AnimationIndex(16);
    /// Is frozen (no writer found).
    pub const FROZEN: AnimationIndex = AnimationIndex(17);
    /// Runs about burning.
    pub const BURNING: AnimationIndex = AnimationIndex(18);
    /// The first state number a member may use for states of its own.
    pub const FIRST_OF_MEMBER: AnimationIndex = AnimationIndex(19);
}

/// Why a state change is asked for (O2: a byte of the request's argument; the members' handlers
/// have a path for other values).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChangeReason(pub u8);

impl ChangeReason {
    /// The walker's own decision.
    pub const OWN: ChangeReason = ChangeReason(0);
    /// A step was blocked.
    pub const BLOCKED: ChangeReason = ChangeReason(1);
    /// The walker turned back.
    pub const TURNED_BACK: ChangeReason = ChangeReason(2);
    /// It was touched.
    pub const TOUCHED: ChangeReason = ChangeReason(3);
    /// It was struck.
    pub const STRUCK: ChangeReason = ChangeReason(4);
    /// It was beaten.
    pub const BEATEN: ChangeReason = ChangeReason(5);
    /// A controller drives it.
    pub const DRIVEN: ChangeReason = ChangeReason(6);
    /// A controller let go of it.
    pub const WOKEN: ChangeReason = ChangeReason(7);
    /// It respawned.
    pub const RESPAWNED: ChangeReason = ChangeReason(8);
    /// It recovered from a stun.
    pub const RECOVERED: ChangeReason = ChangeReason(9);
}

/// The argument of [`Message::STATE_REQUEST`]: the state and the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateRequest {
    /// The state asked for.
    pub state: AnimationIndex,
    /// Why.
    pub reason: ChangeReason,
}

impl StateRequest {
    /// The message's argument: the state's low 16 bits in the upper halfword, the reason in bits
    /// 15 to 8, the low byte 0.
    pub fn to_argument(self) -> i32 {
        ((self.state.0 & 0xFFFF) << 16 | u32::from(self.reason.0) << 8) as i32
    }

    /// The request a message's argument holds.
    pub fn from_argument(argument: i32) -> StateRequest {
        let bits = argument as u32;
        StateRequest {
            state: AnimationIndex(bits >> 16),
            reason: ChangeReason((bits >> 8) as u8),
        }
    }
}

/// What a look for the target led to (O2: the three values the function produces).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sighting {
    /// Nothing changed.
    Nothing = 0,
    /// The walker noticed the target.
    Noticed = 1,
    /// The walker flees from the target.
    Fled = 2,
}

/// The move of a walking step.
pub const WALK_STEPS: MoveSteps = MoveSteps(0x30_5425);
/// The move of a frame standing.
pub const STAND_STEPS: MoveSteps = MoveSteps(0x50_5410);
/// The bit of the walker's steering options that limits the steps to the anchor
/// ([`Motion::anchor`]): the kit takes it as the anchor's presence (Q-g3-13), so it is stripped
/// before the kit sees the options.
pub const LIMIT_TO_ANCHOR: SteerOptions = SteerOptions(0x1000);
/// The reach of a walker whose sight is limited.
pub const SIGHT_RANGE: f32 = 1800.0;
/// The square of the distance beyond which a cue is not played.
pub const CUE_RANGE_SQUARED: f32 = 6_250_000.0;
/// The distance up to which a cue plays at full volume.
pub const CUE_NEAR: f32 = 1250.0;
/// The distance at which a cue is silent.
pub const CUE_FAR: f32 = 2500.0;
/// The expression's limit of the head's yaw, in degrees.
const EXPRESSION_YAW_LIMIT: f32 = 60.0;
/// The expression's limit of the head's pitch, in degrees.
const EXPRESSION_PITCH_LIMIT: f32 = 40.0;
/// The expression's look-at range.
const EXPRESSION_RANGE: u32 = 2400;
/// The movement class a walker always flees from.
const FRIGHTENING_CLASS: MovementClass = MovementClass(3);
/// The leash of a walker as a length at scale 1 (unless the placement gives it).
const LEASH_LENGTH: i16 = 400;
/// The placement value that gives no leash.
const NO_PLACED_LEASH: u32 = 0x32;
/// The factor of the 8.8 fixed point of the part's scale.
const FIXED_POINT: f32 = 1.0 / 256.0;

/// The walker's flag word (+0x18; O1, O3: every bit stays in the word, the views name the bits
/// the code reads).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WalkerFlags(pub u32);

/// A view of one bit of [`WalkerFlags`] and its setter.
macro_rules! walker_bit {
    ($(#[$doc:meta])* $get:ident, $set:ident, $bit:expr) => {
        $(#[$doc])*
        pub fn $get(self) -> bool {
            self.0 & 1 << $bit != 0
        }

        #[doc = concat!("Sets or clears the bit [`", stringify!($get), "`](Self::", stringify!($get), ") reads.")]
        pub fn $set(&mut self, on: bool) {
            self.0 = (self.0 & !(1 << $bit)) | u32::from(on) << $bit;
        }
    };
}

impl WalkerFlags {
    /// Bits 31 to 28: the walker's kind.
    pub fn kind(self) -> WalkerKind {
        WalkerKind((self.0 >> 28) as u8)
    }

    /// Stores the low four bits of a kind in bits 31 to 28.
    pub fn set_kind(&mut self, kind: WalkerKind) {
        self.0 = (self.0 & 0x0FFF_FFFF) | u32::from(kind.0 & 0xF) << 28;
    }

    walker_bit!(
        /// Bit 27: a stun was renewed since the stunned state's last frame.
        stun_renewed,
        set_stun_renewed,
        27
    );
    walker_bit!(
        /// Bit 26: the walker leaves (written; no reader in the library).
        leaving,
        set_leaving,
        26
    );
    walker_bit!(
        /// Bit 25: the walker turned back from an obstacle.
        turned_back,
        set_turned_back,
        25
    );
    walker_bit!(
        /// Bit 24: a burning walker's panic turns go the positive way.
        panic_turns_positive,
        set_panic_turns_positive,
        24
    );
    walker_bit!(
        /// Bit 23: the next step steers, turn frame or not.
        steers_next_step,
        set_steers_next_step,
        23
    );
    walker_bit!(
        /// Bit 22: the walker sees only within [`SIGHT_RANGE`].
        sight_limited,
        set_sight_limited,
        22
    );
    walker_bit!(
        /// Bit 21: a hit cancelled the stomp of the attack.
        stomp_cancelled,
        set_stomp_cancelled,
        21
    );
    walker_bit!(
        /// Bit 20: the leash is the placement's value.
        leash_fixed,
        set_leash_fixed,
        20
    );
    walker_bit!(
        /// Bit 19: the target is always the main player.
        targets_main_player,
        set_targets_main_player,
        19
    );
}

/// T21. The walker's part: the first 0x1C bytes of data block 0. `Default` is the zeroed block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Walker {
    /// +0x00: what the last steering step left.
    pub steer: SteerResult,
    /// +0x0C: the actor's scale at the start, 8.8 fixed point.
    pub scale: i16,
    /// +0x0E: the speed the walker goes for.
    pub target_speed: i16,
    /// +0x10: the leash: the length of a steering step.
    pub leash: i16,
    /// +0x12: frames until the walker may chase again.
    pub chase_pause: u8,
    /// +0x13: frames to the next cry while it burns.
    pub cry_delay: u8,
    /// +0x14: the cursor of the stun ring's surface points.
    pub stun_cursor: u8,
    /// +0x15: the territory volume the target was last found in, plus one; 0 none.
    pub target_volume: u8,
    /// +0x16: the low byte of the last step's block bits (a copy the steps keep apart from
    /// `steer.block`).
    pub block: u8,
    /// +0x17: the map section the walker started in; -1 none (passed on as it is).
    pub section: i8,
    /// +0x18.
    pub flags: WalkerFlags,
}

impl KindState for Walker {}

/// A state that holds the walker's part (R-embed): [`Walker`] itself, or a member's state with
/// the member's own data behind the part.
pub trait WalkerHost: Embeds<Walker> + Default {}

impl<S: Embeds<Walker> + Default> WalkerHost for S {}

/// The data of the walker library (`Content::enemies.walker`).
pub use self::params::WalkerData;

/// What the walker reaches beyond the shared functions' services: one method per callee whose
/// item lies outside the actor array (rule 19a), with the original's name and the port item (and
/// its bound) in its documentation. A member's world extends it with a narrow trait of its own.
pub trait WalkerServices: AiServices {
    /// The section the actor stands in, -1 for none (`subaddiesect_entrypoint_1`;
    /// `kit::section::section_of`, `ActorWorld + SpatialWorld`).
    fn section_of(&mut self, actor: ActorIndex) -> i32;

    /// Keeps the actor in step with the loading of its section; whether it is loaded
    /// (`subaddiesect_entrypoint_0`; `kit::section::follow_section`, `ResourceWorld +
    /// SpatialWorld`).
    fn follow_section(&mut self, actor: ActorIndex, section: i32, options: SectionOptions) -> bool;

    /// Counts a timer down by the frame's time; whether it ran out (`func_800D9078`;
    /// `FrameTime::step_timer`, `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// The frame's time (`func_800D8FF8`; `FrameTime::delta`, `EngineWorld`).
    fn frame_delta(&mut self) -> f32;

    /// The frame counter under a mask (`func_8001210C`; `FrameCounter::masked`, `EngineWorld`).
    fn frame_masked(&mut self, mask: i32) -> i32;

    /// A draw that holds with a probability (`func_800DC298`; `Rng::chance`, `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;

    /// A random float between two bounds (`func_800DC178`; `Rng::next_float_in`,
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// Whether a cutscene runs (`func_800DB9B0`; `cutscene::in_cutscene`, `ProgressWorld`).
    fn in_cutscene(&mut self) -> bool;

    /// Starts the animation of a state and makes it the actor's state (`func_80102424`;
    /// `playback::play_animation`, `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Whether the actor's animation has passed a time (`func_80101E14`;
    /// `playback::has_passed`, `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;

    /// Whether the actor's animation has stopped (`func_80101DDC`; `playback::is_stopped`,
    /// `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;

    /// The duration of an animation entry of the actor (`func_8010203C`;
    /// `playback::entry_duration`, `AnimationWorld`).
    fn entry_duration(&mut self, actor: ActorIndex, index: AnimationIndex) -> f32;

    /// Sets the duration of the actor's animation (`func_80101CDC`; `playback::set_duration`,
    /// `AnimationWorld`).
    fn set_duration(&mut self, actor: ActorIndex, duration: f32);

    /// Whether the actor's kind has an animation entry (`func_801021BC`;
    /// `playback::has_animation_entry`, `AnimationWorld`).
    fn has_animation_entry(&mut self, actor: ActorIndex, index: AnimationIndex) -> bool;

    /// Moves the actor's respawn to a state; whether it did (`func_80107070`;
    /// `respawn::set_respawn_state`, `PhysicsWorld + AnimationWorld + …`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;

    /// Whether the actor steers in this frame (`subaddierouteDll_entrypoint_4`;
    /// `kit::route::is_turn_frame`, `ActorWorld + EngineWorld`).
    fn is_turn_frame(&mut self, actor: ActorIndex) -> bool;

    /// A steering step (`subaddierouteDll_entrypoint_7`; `kit::route::steer`, `SteerWorld`).
    fn steer(
        &mut self,
        actor: ActorIndex,
        result: &mut SteerResult,
        headings: Headings,
        distance: f32,
        options: SteerOptions,
        anchor: Option<&Vec3>,
    ) -> bool;

    /// Turns the actor after a step (`subaddierouteDll_entrypoint_5`;
    /// `kit::route::turn_after_step`, `ActorWorld + EngineWorld`).
    fn turn_after_step(
        &mut self,
        actor: ActorIndex,
        obstacle: &ShortVec3,
        block: SteerBlock,
        limit: f32,
        speed: f32,
        acceleration: f32,
    );

    /// Turns the actor by a random offset unless a block bit is set
    /// (`subaddierouteDll_entrypoint_6`; `kit::route::turn_randomly_unless_blocked`,
    /// `ActorWorld + EngineWorld`).
    fn turn_randomly_unless_blocked(
        &mut self,
        actor: ActorIndex,
        block: SteerBlock,
        mask: u32,
        chance: f32,
        min_offset: i32,
        max_offset: i32,
    ) -> bool;

    /// Gives the actor its route (`subaddierouteDll_entrypoint_1`; `kit::route::acquire_route`,
    /// `ActorWorld + SpatialWorld`).
    fn acquire_route(&mut self, actor: ActorIndex);

    /// Turns the actor's yaw towards its target yaw, damped (`func_80102BF8`;
    /// `rotation::turn_yaw`, `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);

    /// Moves the actor by the move steps (`func_8010B990`; `steps::move_actor`, `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;

    /// Moves the actor, and back where a result bit says (`func_8010BA80`;
    /// `steps::move_actor_or_stay`, `StepsEnv`).
    fn move_actor_or_stay(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        undo_on: MoveResult,
    ) -> MoveResult;

    /// The normal of the wall the last move hit (`func_8010AA54`; `steps::last_wall_normal`,
    /// `PhysicsState`).
    fn last_wall_normal(&mut self) -> Vec3;

    /// Pushes the players out of a sphere around the actor (`func_8010D6E0`;
    /// `push_out::push_players_out_of_sphere`, `PhysicsEnv`).
    fn push_players_out_of_sphere(
        &mut self,
        actor: ActorIndex,
        centre: &Vec3,
        lift: f32,
        radius: f32,
    );

    /// The actor's model radius times its scale (`func_80103EAC`;
    /// `metrics::scaled_model_radius`, `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;

    /// The centre of the actor's sphere, and its radius (`func_80103F38`;
    /// `metrics::sphere_centre`, `ActorWorld + ModelWorld`).
    fn sphere_centre(&mut self, actor: ActorIndex, centre: Option<&mut Vec3>) -> f32;

    /// Whether the actor may chase (`suchase_entrypoint_1`; `kit::chase::may_chase`,
    /// `ActorWorld + EngineWorld + SpatialWorld`).
    fn may_chase(&mut self, actor: ActorIndex) -> bool;

    /// The volume of a territory group that holds a point, trying one first; -1 for none
    /// (`func_800CC338`; `SpatialWorld::territory_volume_at`).
    fn territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32;

    /// Finds the actor's territory volume again; whether it has one
    /// (`subaddieDll_entrypoint_3`; `kit::util::refresh_territory_volume`, `ActorWorld +
    /// SpatialWorld`).
    fn refresh_territory_volume(&mut self, actor: ActorIndex) -> bool;

    /// Resets the radius the actor is active in (`subaddieDll_entrypoint_4`;
    /// `kit::util::reset_activity_radius`; a services method by D-W5-52).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);

    /// Whether enemies notice a player (`func_800F6478`; `lifecycle::queries::is_noticeable`,
    /// `PlayerWorld`).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;

    /// How a player moves (`func_800F5C94`; `lifecycle::queries::movement_class`,
    /// `PlayerWorld`).
    fn movement_class(&mut self, player: PlayerSlot) -> MovementClass;

    /// Whether a player is in one of the transformations (`func_800F64A4`;
    /// `api::queries::has_transformation_in`, `PlayersState`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;

    /// The attack a player makes on a marker (`func_800F52B8`; `abilities::attack_on`,
    /// `PlayersState + AbilityActionsWorld`).
    fn attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind;

    /// The yaw from the actor to a player (`func_8010CD50`; `player_sense::yaw_to_player_of`,
    /// `ActorWorld + PlayerWorld`).
    fn yaw_to_player_of(&mut self, actor: ActorIndex, player: PlayerSlot) -> f32;

    /// The first player outside the transformations (`func_8010D290`;
    /// `player_sense::first_player_outside_transformations`, `PlayerWorld + PartyWorld`).
    fn first_player_outside_transformations(&mut self, transformations: u32) -> Option<PlayerSlot>;

    /// The player's or the camera's position, whichever is in play (`func_8010D640`;
    /// `PlayersInRange::player_or_camera_position_in_play`, `PlayerWorld + CutsceneWorld +
    /// ViewWorld`).
    fn player_or_camera_position_in_play(&mut self) -> Vec3;

    /// A player's position (`func_800F5A00`; `Player::position`, `PlayerWorld`).
    fn player_position_of(&mut self, player: PlayerSlot) -> Vec3;

    /// A player's first hit sphere (`func_800F57F0`; `PlayerWorld::first_hit_sphere`).
    fn first_hit_sphere(&mut self, player: PlayerSlot) -> (Vec3, f32);

    /// A player's velocity (`func_800F5D70`; `PartyWorld::velocity_of`).
    fn velocity_of(&mut self, player: PlayerSlot) -> Vec3;

    /// Where an egg was a frame ago (`suegg_entrypoint_18`; `eggs::common::previous_position`,
    /// `EggActorBounds`).
    fn previous_position(&mut self, actor: ActorIndex) -> Vec3;

    /// An egg's last move (`suegg_entrypoint_19`; `eggs::common::last_move`, `EggActorBounds`).
    fn last_move(&mut self, actor: ActorIndex) -> Vec3;

    /// Plays a sound at a point, muffled under water (`func_800C4104`;
    /// `SoundWorld::play_positional_sound_muffled_underwater`).
    fn play_positional_sound_muffled_underwater(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );

    /// Runs a script on a source (a new one for `None`) (`func_800C4350`;
    /// `SoundWorld::run_sound_script`).
    fn run_sound_script(
        &mut self,
        source: Option<SourceId>,
        position: Option<&Vec3>,
        script: Option<SoundScriptRef>,
    ) -> Option<SourceId>;

    /// Sets a source's sound (`func_800C301C`; `SoundWorld::set_source_sound`).
    fn set_source_sound(&mut self, source: SourceId, sound: i32);

    /// Sets a source's volume (`func_800C3058`; `SoundWorld::set_source_volume`).
    fn set_source_volume(&mut self, source: SourceId, volume: u32);

    /// Sets a source's pitch (`func_800C31DC`; `SoundWorld::set_source_pitch`).
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);

    /// Plays a source (`func_800C3BDC`; `SoundWorld::play_source`).
    fn play_source(&mut self, source: Option<SourceId>);

    /// Finishes a source (`func_800C2FDC`; `SoundWorld::finish_source`).
    fn finish_source(&mut self, source: SourceId);

    /// The footsteps of the actor's animation, without a frame list (`func_80105230`;
    /// `bt_audio::sfx::footsteps::play_footsteps`; as `ChompasLunchServices::play_footsteps`).
    fn play_footsteps(&mut self, actor: ActorIndex);

    /// Starts a camera shake whose source is at a point (`func_800E1610`;
    /// `shakes::start_shake_at`, `CameraState + EngineWorld`).
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;

    /// A constant rumble of a controller channel (`func_80018820`; `Rumble::request_constant`,
    /// `EngineWorld`).
    fn request_constant(&mut self, channel: usize, intensity: f32, duration: f32);

    /// Frames a button of a pad has been held (`func_80016B30`; `InputState::hold_frames`,
    /// `EngineWorld`).
    fn hold_frames(&mut self, pad: usize, button: Button) -> i32;

    /// Frames a shoulder button of a pad has been held (`func_80016B54`;
    /// `InputState::shoulder_button_hold_frames`, `EngineWorld`).
    fn shoulder_button_hold_frames(&mut self, pad: usize, shoulder: usize) -> i32;

    /// The stick's strength, and its heading into `yaw` (`subaddiejoy_entrypoint_9`;
    /// `kit::joy::stick_strength_or_yaw`, `JoyWorld`).
    fn stick_strength_or_yaw(
        &mut self,
        actor: ActorIndex,
        yaw: &mut f32,
        options: StickYawOptions,
    ) -> f32;

    /// Points on the surface of the actor's hit volumes (`subaddievolume_entrypoint_0`;
    /// `kit::volume::surface_points`, `ActorWorld + EngineWorld + ModelWorld + …`).
    fn surface_points(
        &mut self,
        actor: ActorIndex,
        points: &mut [Vec3],
        per_volume: i32,
        cursor: &mut i32,
    ) -> i32;

    /// The emitter of a slot of the move group (`func_800B5BE4`; `ParticleWorld::slot_emitter`).
    fn slot_emitter(&mut self, slot: u32) -> EmitterId;

    /// Runs a particle script on an emitter (`func_800BABB8`;
    /// `ParticleWorld::run_particle_script`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// The custom sparks of a hit (`func_8010965C`; `effects::spawn_custom_hit_sparks`,
    /// `CustomHitsWorld + ParticleWorld + EffectTablesQuery`).
    fn spawn_custom_hit_sparks(&mut self, actor: ActorIndex);

    /// Sets the yaw of the next bounce (`chbounce_entrypoint_3`; `HitWorld::set_bounce_yaw`).
    fn set_bounce_yaw(&mut self, yaw: f32);

    /// Sets the angle of the next bounce (`chbounce_entrypoint_2`;
    /// `HitWorld::set_bounce_angle`).
    fn set_bounce_angle(&mut self, angle: f32);

    /// Starts a bounce of a row on the actor (`chbounce_entrypoint_5`;
    /// `HitWorld::start_bounce`).
    fn start_bounce(&mut self, row: usize, actor: ActorIndex);
}

/// The bundle the walker's functions are bounded by.
pub trait WalkerWorld: WalkerServices {}

impl<W: WalkerServices> WalkerWorld for W {}

// ---- the part and the tables ----

/// The walker's part, to read.
fn part<W: ActorWorld, S: WalkerHost>(world: &W, actor: ActorIndex) -> &Walker {
    block_part::<W, S, Walker>(world, actor, 0)
}

/// The walker's part, to change it.
fn part_mut<W: ActorWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> &mut Walker {
    block_part_mut::<W, S, Walker>(world, actor, 0)
}

/// The walker's kind.
fn kind_of<W: ActorWorld, S: WalkerHost>(world: &W, actor: ActorIndex) -> WalkerKind {
    part::<W, S>(world, actor).flags.kind()
}

/// The row of the walker's kind.
fn row_of<W: WalkerWorld, S: WalkerHost>(world: &W, actor: ActorIndex) -> WalkerKindRow {
    *world
        .content()
        .enemies
        .walker
        .row(kind_of::<W, S>(world, actor))
}

/// The part's scale as a factor.
fn scale_of<W: ActorWorld, S: WalkerHost>(world: &W, actor: ActorIndex) -> f32 {
    f32::from(part::<W, S>(world, actor).scale) * FIXED_POINT
}

/// The actor's state number.
pub(crate) fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The local block's motion, as it stands (the zeroed block for a block not made yet).
pub(crate) fn motion_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Motion {
    world
        .actors()
        .get(actor)
        .local
        .get::<Motion>()
        .copied()
        .unwrap_or_default()
}

/// The local block's motion, to change it.
pub(crate) fn motion_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut Motion {
    world
        .actors_mut()
        .get_mut(actor)
        .local
        .or_default::<Motion>()
}

/// Whether the walker does nothing (presentation bit 2: probably held in an ice block).
pub(crate) fn suspended<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).presentation.presentation_bit_2()
}

/// Whether the actor burns.
fn burning<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.burning()
}

/// Sets lifecycle bit 24 (the walker is alert).
pub(crate) fn set_alert<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_lifecycle_bit_24(on);
}

/// Sets the frames until the walker may notice the target again (nine bits: wrap).
pub(in crate::actors) fn set_notice_delay<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    frames: i32,
) {
    world
        .actors_mut()
        .get_mut(actor)
        .ids
        .set_kind_value(frames as u32);
}

/// The frames of a time, as a byte (wrap).
fn frames_byte(seconds: f32) -> u8 {
    seconds_to_frames(seconds) as u8
}

/// The part's block byte as the kit's block bits.
fn block_bits<W: ActorWorld, S: WalkerHost>(world: &W, actor: ActorIndex) -> SteerBlock {
    SteerBlock(u16::from(part::<W, S>(world, actor).block))
}

/// A steering step of the part's result; the walker's [`LIMIT_TO_ANCHOR`] bit becomes the
/// anchor.
fn steer_part<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    headings: Headings,
    distance: f32,
    options: SteerOptions,
) -> bool {
    let anchor = motion_of(world, actor).anchor;
    let anchor = options.has(LIMIT_TO_ANCHOR).then_some(&anchor);
    let options = SteerOptions(options.0 & !LIMIT_TO_ANCHOR.0);
    let mut result = part::<W, S>(world, actor).steer;
    let steered = world.steer(actor, &mut result, headings, distance, options, anchor);
    part_mut::<W, S>(world, actor).steer = result;
    steered
}

// ---- the hooks ----

/// The hooks the members' descriptors have in common: the walker's update, draw, remove and
/// message hooks and its table of contact handlers. A member puts its own hooks over them. The
/// descriptors' standard slots (the path follower, the spawn) are not named here.
pub fn member_info<W: WalkerWorld, S: WalkerHost>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W, S>),
        draw: Some(common::draw::<W>),
        on_remove: Some(common::on_remove::<W>),
        handlers: Some(WALKER_HIT),
        on_message: Some(on_message::<W, S>),
        ..ActorInfo::default()
    }
}

/// Makes the walker's block (the host's state, zeroed) and starts the walker: its kind by the
/// marker's kind, its section, a cleared steering result, its leash, the two flags of the first
/// steps and the scale; then the respawn's home. Always `true` (Q-5b1-3).
///
/// # Panics
///
/// If the actor has no marker, or the scale times 256 or times the leash's length does not fit
/// an `i32` (the console stops there).
#[doc(alias = "sucoaster_entrypoint_0")]
pub fn start<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    world.actors_mut().get_mut(actor).local_data[0].or_default::<S>();
    let marker = common::marker_of(world, actor);
    let actor_id = ActorId(world.framework().markers.get(marker).packed.kind() as u16);
    let kind = world.content().enemies.walker.kind_of(actor_id);
    part_mut::<W, S>(world, actor).flags.set_kind(kind);
    let section = world.section_of(actor);
    let walker = part_mut::<W, S>(world, actor);
    walker.section = section as i8;
    walker.steer.reset();
    set_leash::<W, S>(world, actor, LEASH_LENGTH);
    let flags = &mut part_mut::<W, S>(world, actor).flags;
    flags.set_steers_next_step(true);
    flags.set_sight_limited(true);
    let scale = truncate_to_i32(world.actors().get(actor).scale * 256.0);
    part_mut::<W, S>(world, actor).scale = scale as i16;
    record_home(world.framework_mut(), actor);
    true
}

/// The update hook: nothing while the walker's section is not loaded. Else the players are kept
/// out, and unless the walker is suspended: the timer runs, the chase pause counts down, a
/// burning walker cries now and then, the anchor follows the target, the state's frame runs (the
/// controller's while one drives the walker), and the expression follows.
#[doc(alias = "sucoaster_entrypoint_2")]
pub fn update<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let section = part::<W, S>(world, actor).section;
    if section != -1
        && !world.follow_section(actor, i32::from(section), SectionOptions::RELEASE_RESOURCES)
    {
        return;
    }
    keep_players_out::<W, S>(world, actor);
    if suspended(world, actor) {
        return;
    }
    let mut timer = world.actors().get(actor).timer;
    world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    let walker = part_mut::<W, S>(world, actor);
    walker.chase_pause = walker.chase_pause.saturating_sub(1);
    if burning(world, actor)
        && !matches!(
            state_of(world, actor),
            state::FLINCH | state::DIE | state::DEAD
        )
    {
        let walker = part_mut::<W, S>(world, actor);
        if walker.cry_delay > 0 {
            walker.cry_delay -= 1;
            if walker.cry_delay == 0 {
                play_cue::<W, S>(world, actor, WalkerCue::Cry);
                part_mut::<W, S>(world, actor).cry_delay = frames_byte(1.8);
            }
        }
    }
    if let Some(target) = target::<W, S>(world, actor) {
        let position = world.player_position_of(target);
        motion_mut(world, actor).anchor = position;
    }
    if world.actors().get(actor).lifecycle.player_driven() {
        input_control::update::<W, S>(world, actor);
    } else {
        update_state::<W, S>(world, actor);
    }
    if world
        .actors()
        .get(actor)
        .local_data(common::EXPRESSION_SLOT)
        .is_some()
    {
        world.update_expression(actor, None);
    }
}

/// The member's state (the original hands out the bytes behind the part).
///
/// # Panics
///
/// If block 0 does not hold `S`.
#[doc(alias = "sucoaster_entrypoint_3")]
pub fn member<W: WalkerWorld, S: WalkerHost>(world: &W, actor: ActorIndex) -> &S {
    block::<W, S>(world, actor, 0)
}

/// The member's state, to change it.
///
/// # Panics
///
/// As [`member`].
pub fn member_mut<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> &mut S {
    bt_game_core::actors::framework::block_mut::<W, S>(world, actor, 0)
}

/// Lets the walker see beyond [`SIGHT_RANGE`]; nothing without the walker's block.
#[doc(alias = "sucoaster_entrypoint_4")]
pub fn lift_sight_limit<W: ActorWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).local_data[0].is_empty() {
        part_mut::<W, S>(world, actor)
            .flags
            .set_sight_limited(false);
    }
}

/// Makes the main player the walker's target; nothing without the walker's block.
#[doc(alias = "sucoaster_entrypoint_5")]
pub fn target_main_player<W: ActorWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).local_data[0].is_empty() {
        part_mut::<W, S>(world, actor)
            .flags
            .set_targets_main_player(true);
    }
}

/// The speed towards the target speed: slowed down while it is above 0.6 of the target speed and
/// the walker faces more than 60 degrees off its target yaw; else approached by the acceleration
/// times the respawn's delay factor.
#[doc(alias = "func_80800C68_sucoaster")]
pub fn adjust_speed<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    acceleration: f32,
) {
    let target = f32::from(part::<W, S>(world, actor).target_speed);
    let speed = motion_of(world, actor).speed;
    let body = world.actors().get(actor);
    let speed = if 0.6 * target < speed && !is_angle_within(body.rotation.y, body.target_yaw, 60.0)
    {
        speed * 0.95
    } else {
        approach(
            speed,
            target,
            world.framework().respawns.delay_factor() * acceleration,
        )
    };
    motion_mut(world, actor).speed = speed;
}

/// Sets the speed the walker goes for: `speed` times the part's scale and the respawn's delay
/// factor, in 16 bits.
///
/// # Panics
///
/// If the product does not fit an `i32` (the console stops there; nothing is stored).
#[doc(alias = "sucoaster_entrypoint_6")]
pub fn set_target_speed<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    speed: f32,
) {
    let factor = world.framework().respawns.delay_factor();
    let target = truncate_to_i32(factor * scale_of::<W, S>(world, actor) * speed);
    part_mut::<W, S>(world, actor).target_speed = target as i16;
}

/// A walking step: on a turn frame (or when asked) the walker steers, and turns back where it
/// cannot; then it turns, adjusts its speed, plays its footsteps and moves. A wall turns it back
/// along the wall's normal; a blocked route sends it off at a random angle. The result is the
/// move's wall and route bits.
#[doc(alias = "sucoaster_entrypoint_7")]
pub fn step<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    options: SteerOptions,
    acceleration: f32,
) -> MoveResult {
    let row = row_of::<W, S>(world, actor);
    let mut options = options;
    if !part::<W, S>(world, actor).flags.targets_main_player()
        && let Some(target) = target::<W, S>(world, actor)
        && world.has_transformation_in(target, row.ignored_transformations)
    {
        options = SteerOptions(options.0 | SteerOptions::AVOID_PLAYER.0);
    }
    if part::<W, S>(world, actor).flags.steers_next_step() || world.is_turn_frame(actor) {
        let body = world.actors().get(actor);
        let headings = Headings {
            wanted: body.rotation.y,
            goal: body.target_yaw,
        };
        let distance = step_length::<W, S>(world, actor, options);
        if !steer_part::<W, S>(world, actor, headings, distance, options)
            && !part::<W, S>(world, actor).flags.turned_back()
            && request_state::<W, S>(world, actor, state::TURN_BACK, ChangeReason::BLOCKED)
        {
            let back = world.actors().get(actor).rotation.y + 180.0;
            steer_about::<W, S>(world, actor, back);
        }
        let walker = part_mut::<W, S>(world, actor);
        walker.block = walker.steer.block.0 as u8;
        walker.flags.set_steers_next_step(false);
    }
    let walker = *part::<W, S>(world, actor);
    world.turn_after_step(
        actor,
        &walker.steer.obstacle_position,
        SteerBlock(u16::from(walker.block)),
        row.turn.factor,
        f32::from(row.turn.dead_zone),
        f32::from(row.turn.max_step),
    );
    adjust_speed::<W, S>(world, actor, acceleration);
    play_footsteps(world, actor);
    let mut motion = motion_of(world, actor);
    let moved = world.move_actor_or_stay(actor, &mut motion, WALK_STEPS, MoveResult::HIT_WALL);
    *motion_mut(world, actor) = motion;
    if moved.0 & MoveResult::HIT_WALL.0 != 0 {
        let normal = world.last_wall_normal();
        if let Some(angle) = yaw_of_xz_vector(&normal)
            && request_state::<W, S>(world, actor, state::TURN_BACK, ChangeReason::BLOCKED)
        {
            steer_about::<W, S>(world, actor, angle);
        }
    } else if moved.0 & MoveResult::ROUTE_BLOCKED.0 != 0
        && request_state::<W, S>(world, actor, state::TURN_BACK, ChangeReason::BLOCKED)
    {
        let yaw = world.actors().get(actor).rotation.y + world.next_float_in(140.0, 220.0);
        world.actors_mut().get_mut(actor).target_yaw = normalize_degrees(yaw);
    }
    MoveResult(moved.0 & (MoveResult::HIT_WALL.0 | MoveResult::ROUTE_BLOCKED.0))
}

/// A frame standing: the move of [`STAND_STEPS`].
#[doc(alias = "sucoaster_entrypoint_8")]
pub fn stand<W: WalkerWorld>(world: &mut W, actor: ActorIndex) {
    let mut motion = motion_of(world, actor);
    world.move_actor_or_stay(actor, &mut motion, STAND_STEPS, MoveResult::HIT_WALL);
    *motion_mut(world, actor) = motion;
}

/// Asks the actor's own message hook whether the state may change ([`Message::STATE_REQUEST`]),
/// and enters the state if the reply is above 0; whether it did.
#[doc(alias = "sucoaster_entrypoint_9")]
pub fn request_state<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
    reason: ChangeReason,
) -> bool {
    let argument = StateRequest { state, reason }.to_argument();
    if send_message(world, actor, Message::STATE_REQUEST, argument) > 0 {
        enter_state::<W, S>(world, actor, state);
        true
    } else {
        false
    }
}

/// Enters a state: its animation, a steering step next, and what the state sets up.
///
/// # Panics
///
/// Where [`set_target_speed`] does.
#[doc(alias = "sucoaster_entrypoint_10")]
pub fn enter_state<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    world.play_animation(actor, state);
    part_mut::<W, S>(world, actor)
        .flags
        .set_steers_next_step(true);
    let kind = kind_of::<W, S>(world, actor);
    match state {
        state::IDLE => {
            let turned_back = part::<W, S>(world, actor).flags.turned_back();
            let body = world.actors_mut().get_mut(actor);
            body.timer = 2.0;
            if turned_back {
                body.timer *= 0.7;
            }
            set_target_speed::<W, S>(world, actor, 0.0);
        }
        state::STROLL => {
            start_wandering::<W, S>(world, actor, kind.stroll_speed(), kind.walk_speed());
        }
        state::WALK => start_wandering::<W, S>(world, actor, kind.walk_speed(), kind.run_speed()),
        state::NOTICE => {
            set_target_speed::<W, S>(world, actor, 0.0);
            world.actors_mut().get_mut(actor).target_yaw = yaw_to_target::<W, S>(world, actor);
        }
        state::TURN_BACK => {
            set_notice_delay(world, actor, seconds_to_frames(2.0));
            motion_mut(world, actor).speed = 0.0;
            part_mut::<W, S>(world, actor).flags.set_turned_back(true);
            set_target_speed::<W, S>(world, actor, 0.0);
            part_mut::<W, S>(world, actor).block = 0;
        }
        state::ALERT => set_target_speed::<W, S>(world, actor, 0.0),
        state::CHASE => {
            start_running::<W, S>(world, actor, 1.0);
            if !world.actors().get(actor).lifecycle.player_driven() {
                world.actors_mut().get_mut(actor).target_yaw = yaw_to_target::<W, S>(world, actor);
            }
        }
        state::ATTACK => {
            part_mut::<W, S>(world, actor)
                .flags
                .set_stomp_cancelled(false);
            set_target_speed::<W, S>(world, actor, 0.0);
        }
        state::FLEE => {
            start_running::<W, S>(world, actor, 1.0);
            world.actors_mut().get_mut(actor).target_yaw = flee_yaw(world, actor);
        }
        state::FLINCH => motion_mut(world, actor).speed = 0.0,
        state::DIE => become_corpse(world, actor),
        state::LEAVE => {
            set_collidable(world, actor, false);
            set_target_speed::<W, S>(world, actor, 0.0);
            part_mut::<W, S>(world, actor).flags.set_leaving(true);
            set_alert(world, actor, false);
            motion_mut(world, actor).speed = 0.0;
            let body = world.actors_mut().get_mut(actor);
            body.timer = 3.0;
            body.start_fade_out();
        }
        state::STUNNED => {
            motion_mut(world, actor).speed = 0.0;
            world.actors_mut().get_mut(actor).timer = 0.7;
            part_mut::<W, S>(world, actor).stun_cursor = 0;
        }
        state::BURNING => {
            let positive = world.chance(0.5);
            part_mut::<W, S>(world, actor)
                .flags
                .set_panic_turns_positive(positive);
            motion_mut(world, actor).speed = 0.0;
            start_running::<W, S>(world, actor, 1.2);
        }
        _ => {}
    }
}

/// STROLL and WALK: a random target speed between two of the kind's speeds, four seconds on the
/// timer, the animation by the lower speed.
fn start_wandering<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    low: i32,
    high: i32,
) {
    let speed = world.next_float_in(low as f32, high as f32);
    set_target_speed::<W, S>(world, actor, speed);
    world.actors_mut().get_mut(actor).timer = 4.0;
    match_animation_to_speed::<W, S>(world, actor, low as f32);
}

/// CHASE, FLEE and BURNING: the run speed times a factor, the animation by the walk speed.
fn start_running<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex, factor: f32) {
    let kind = kind_of::<W, S>(world, actor);
    set_target_speed::<W, S>(world, actor, kind.run_speed() as f32 * factor);
    match_animation_to_speed::<W, S>(world, actor, kind.walk_speed() as f32);
}

/// Makes the animation as fast as the walker goes: the state's entry duration over the share of
/// `speed` (times the part's scale) in the target speed, the share at least 0.4; the duration
/// stays for a target speed of 0.
#[doc(alias = "sucoaster_entrypoint_11")]
pub fn match_animation_to_speed<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    speed: f32,
) {
    let state = state_of(world, actor);
    let base = world.entry_duration(actor, state);
    let speed = speed * scale_of::<W, S>(world, actor);
    let target = part::<W, S>(world, actor).target_speed;
    if target != 0 {
        let mut ratio = speed / f32::from(target);
        if ratio < 0.4 {
            ratio = 0.4;
        }
        world.set_duration(actor, base * ratio);
    }
}

/// A steering step straight ahead on a turn frame (or when asked); whether it found a way.
#[doc(alias = "sucoaster_entrypoint_12")]
pub fn steer_ahead<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    if !part::<W, S>(world, actor).flags.steers_next_step() && !world.is_turn_frame(actor) {
        return false;
    }
    let yaw = world.actors().get(actor).rotation.y;
    let leash = f32::from(part::<W, S>(world, actor).leash);
    let headings = Headings {
        wanted: yaw,
        goal: yaw,
    };
    let options = SteerOptions(SteerOptions::AVOID_ACTORS.0 | SteerOptions::IGNORE_VOLUMES.0);
    steer_part::<W, S>(world, actor, headings, leash, options)
}

/// Whether the target stands in a volume of the walker's territory group: the volume it was
/// last found in is tried first (the walker's own volume the first time), and remembered.
///
/// # Panics
///
/// Without a target (the original reads the position of player -1; its callers test first).
#[doc(alias = "func_808015F8_sucoaster")]
pub fn target_in_territory<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
) -> bool {
    let target = target::<W, S>(world, actor).expect("the walker has a target");
    let remembered = part::<W, S>(world, actor).target_volume;
    let territory = world.actors().get(actor).territory;
    let first_try = if remembered != 0 {
        i32::from(remembered) - 1
    } else {
        territory.territory_volume()
    };
    let position = world.player_position_of(target);
    let volume = world.territory_volume_at(&position, territory.territory_group(), first_try);
    let walker = part_mut::<W, S>(world, actor);
    walker.target_volume = volume.wrapping_add(1) as u8;
    walker.target_volume != 0
}

/// The walker looks for its target: nothing in a cutscene, during the respawn's cycle or
/// without a target. A target in sight that the walker fears makes it flee; else, once the
/// notice delay has run out, a target in the territory that the walker may chase is noticed (an
/// attacking walker chases on).
#[doc(alias = "sucoaster_entrypoint_13")]
pub fn look_for_target<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
) -> Sighting {
    let ids = &mut world.actors_mut().get_mut(actor).ids;
    let delay = ids.kind_value();
    if delay != 0 {
        ids.set_kind_value(delay - 1);
    }
    if world.in_cutscene() {
        return Sighting::Nothing;
    }
    if world
        .framework()
        .respawns
        .in_cycle(world.actors().get(actor))
    {
        return Sighting::Nothing;
    }
    if target::<W, S>(world, actor).is_none() || !target_in_sight::<W, S>(world, actor) {
        return Sighting::Nothing;
    }
    if fears_target::<W, S>(world, actor) {
        request_state::<W, S>(world, actor, state::FLEE, ChangeReason::OWN);
        return Sighting::Fled;
    }
    if world.actors().get(actor).ids.kind_value() != 0 {
        return Sighting::Nothing;
    }
    if target_in_territory::<W, S>(world, actor) && world.may_chase(actor) {
        if state_of(world, actor) != state::ATTACK
            || !request_state::<W, S>(world, actor, state::CHASE, ChangeReason::OWN)
        {
            request_state::<W, S>(world, actor, state::NOTICE, ChangeReason::OWN);
        }
        return Sighting::Noticed;
    }
    Sighting::Nothing
}

/// Whether the chase is over: the walker fears the target, or the target is out of sight, out
/// of the territory or not to be chased; then the chase pauses for five to eight seconds.
#[doc(alias = "sucoaster_entrypoint_14")]
pub fn chase_is_over<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    if !fears_target::<W, S>(world, actor)
        && target_in_sight::<W, S>(world, actor)
        && target_in_territory::<W, S>(world, actor)
        && world.may_chase(actor)
    {
        return false;
    }
    pause_chase::<W, S>(world, actor);
    true
}

/// Pauses the chase for five to eight seconds.
fn pause_chase<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let seconds = world.next_float_in(5.0, 8.0);
    part_mut::<W, S>(world, actor).chase_pause = frames_byte(seconds);
}

/// The walker gives up the chase: it flees from what it fears, walks on from a chase (for two
/// to four seconds) and strolls otherwise; the chase pauses, the target is not noticed for two
/// seconds, and the walker turns by a random angle.
#[doc(alias = "sucoaster_entrypoint_15")]
pub fn give_up_chase<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if fears_target::<W, S>(world, actor) {
        request_state::<W, S>(world, actor, state::FLEE, ChangeReason::OWN);
    } else if state_of(world, actor) == state::CHASE {
        request_state::<W, S>(world, actor, state::WALK, ChangeReason::OWN);
        let timer = world.next_float_in(2.0, 4.0);
        world.actors_mut().get_mut(actor).timer = timer;
    } else {
        request_state::<W, S>(world, actor, state::STROLL, ChangeReason::OWN);
    }
    pause_chase::<W, S>(world, actor);
    set_notice_delay(world, actor, seconds_to_frames(2.0));
    let block = block_bits::<W, S>(world, actor);
    world.turn_randomly_unless_blocked(actor, block, 0, 1.0, 40, 60);
}

/// Plays a cue once the animation has passed the cue's time; whether it passed (also when the
/// cue was out of range). Nothing for a cue the kind has no sound for.
#[doc(alias = "sucoaster_entrypoint_16")]
pub fn play_cue_on_time<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    cue: WalkerCue,
) -> bool {
    let sound = *row_of::<W, S>(world, actor).cue(cue);
    if sound.sound == 0 {
        return false;
    }
    if world.has_passed(actor, f32::from(sound.time) * FIXED_POINT) {
        play_cue::<W, S>(world, actor, cue);
        return true;
    }
    false
}

/// Plays a cue's sound at the walker, its pitch varied a little, when the player (or the
/// camera) is near enough; whether it played.
#[doc(alias = "sucoaster_entrypoint_17")]
pub fn play_cue<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    cue: WalkerCue,
) -> bool {
    let sound = *row_of::<W, S>(world, actor).cue(cue);
    if sound.sound == 0 {
        return false;
    }
    let reference = world.player_or_camera_position_in_play();
    let position = world.actors().get(actor).position;
    if distance_squared(&reference, &position) >= CUE_RANGE_SQUARED {
        return false;
    }
    let pitch = f32::from(sound.pitch) * FIXED_POINT + world.next_float_in(-0.05, 0.05);
    world.play_positional_sound_muffled_underwater(
        i32::from(sound.sound),
        pitch,
        i32::from(sound.volume),
        &position,
        CUE_NEAR,
        CUE_FAR,
    );
    true
}

/// The footsteps of the walker's animation.
#[doc(alias = "sucoaster_entrypoint_18")]
pub fn play_footsteps<W: WalkerWorld>(world: &mut W, actor: ActorIndex) {
    world.play_footsteps(actor);
}

/// The message hook of the walker, and what the members forward to: 1 unless a message says
/// otherwise, 0 for a message the walker does not take.
#[doc(alias = "sucoaster_entrypoint_21")]
pub fn on_message<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::POSSESSED | Message::RELEASED => {
            if !suspended(world, actor) {
                input_control::on_activity_message::<W, S>(world, actor);
            }
        }
        Message::STAND_DOWN => set_chasing(world, actor, false),
        Message::STAND_TO => set_chasing(world, actor, true),
        Message::BURNING => {
            set_chasing(world, actor, argument == 0);
            if argument != 0 {
                part_mut::<W, S>(world, actor).cry_delay = frames_byte(1.8);
            }
        }
        Message::HIT_REPLY => return answer_hit_reply::<W, S>(world, actor, argument),
        Message::FELL_OUT => {
            if !world.set_respawn_state(actor, RespawnState::WAITING) {
                return 0;
            }
        }
        Message::RESPAWN_STATE => match argument {
            0 => {
                set_collidable(world, actor, true);
                request_state::<W, S>(world, actor, state::IDLE, ChangeReason::RESPAWNED);
                world.actors_mut().get_mut(actor).behaviour.set_draw_mode(1);
            }
            4 => world.actors_mut().get_mut(actor).behaviour.set_draw_mode(1),
            _ => {}
        },
        Message::RESOURCES_ACQUIRED => acquire_expression::<W, S>(world, actor),
        Message::RESOURCES_RELEASED => common::release_expression(world, actor),
        Message::LOOK_ANGLES => return answer_look_angles(world, actor),
        Message::ACTIVATED => world.acquire_route(actor),
        Message::ICE_CHUNKS => return answer_ice_chunks::<W, S>(world, actor),
        Message::BEAT => {
            if state_of(world, actor) != state::DIE {
                enter_state::<W, S>(world, actor, state::DIE);
                world.reset_activity_radius(actor, true);
            }
        }
        Message::STATE_REQUEST => {}
        _ => return 0,
    }
    1
}

/// Sets both the chase bit and the alert bit of the lifecycle word.
fn set_chasing<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
    lifecycle.set_chases(on);
    lifecycle.set_lifecycle_bit_24(on);
}

/// [`Message::HIT_REPLY`]: 0 unless the walker attacks and a hit cancelled its stomp; then the
/// kind's base plus the argument's upper halfword plus one.
fn answer_hit_reply<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    argument: i32,
) -> i32 {
    if state_of(world, actor) == state::ATTACK && part::<W, S>(world, actor).flags.stomp_cancelled()
    {
        let base = row_of::<W, S>(world, actor).attack_query_base;
        return i32::from(base) + ((argument >> 16) & 0xFFFF) + 1;
    }
    0
}

/// [`Message::ICE_CHUNKS`]: the kind's list of ice chunks in the pointer register, its count as
/// the reply (none and 0 for a kind without a list).
fn answer_ice_chunks<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> i32 {
    let kind = kind_of::<W, S>(world, actor);
    let actor_id = world.actors().get(actor).ids.actor_id();
    let chunks = world.content().enemies.walker.ice_chunks_of(kind, actor_id);
    world
        .framework_mut()
        .replies
        .set_pointer(chunks.map(ReplyRef::IceChunks));
    chunks.map_or(0, |chunks| chunks.count)
}

/// Pushes the players out of the walker's sphere (the kind's radius and height times the scale)
/// unless the respawn's cycle runs and the walker does not return.
#[doc(alias = "sucoaster_entrypoint_22")]
pub fn keep_players_out<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let records = &world.framework().respawns;
    let body = world.actors().get(actor);
    if records.in_cycle(body) && !records.is_returning(body) {
        return;
    }
    let row = row_of::<W, S>(world, actor);
    let scale = scale_of::<W, S>(world, actor);
    let radius = f32::from(row.push_radius) * scale;
    let height = f32::from(row.push_height) * scale;
    let position = world.actors().get(actor).position;
    world.push_players_out_of_sphere(actor, &position, height, radius);
}

// ---- the state machine ----

/// The frame of the walker's state.
#[doc(alias = "func_8080027C_sucoaster")]
pub fn update_state<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        state::START => {
            let first = if world.chance(0.5) {
                state::IDLE
            } else {
                state::STROLL
            };
            if !request_state::<W, S>(world, actor, first, ChangeReason::OWN) {
                request_state::<W, S>(world, actor, state::STROLL, ChangeReason::OWN);
            }
        }
        state::IDLE => update_idle::<W, S>(world, actor),
        state::STROLL => update_stroll::<W, S>(world, actor),
        state::WALK => update_walk::<W, S>(world, actor),
        state::NOTICE => update_notice::<W, S>(world, actor),
        state::TURN_BACK => update_turn_back::<W, S>(world, actor),
        state::ALERT => update_alert::<W, S>(world, actor),
        state::CHASE => update_chase::<W, S>(world, actor),
        state::ATTACK => update_attack::<W, S>(world, actor),
        state::FLEE => update_flee::<W, S>(world, actor),
        state::FLINCH => {
            play_cue_on_time::<W, S>(world, actor, WalkerCue::Cry);
            if world.is_stopped(actor) && !world.actors().get(actor).presentation.bounces() {
                let next = if burning(world, actor) {
                    state::BURNING
                } else {
                    state::STROLL
                };
                request_state::<W, S>(world, actor, next, ChangeReason::OWN);
            }
            stand(world, actor);
        }
        state::DIE => update_die::<W, S>(world, actor),
        state::DEAD | state::LEAVE | state::FROZEN => hold_gaze(world, actor),
        state::STUNNED => {
            hit::update_stunned::<W, S>(world, actor);
        }
        state::BURNING => update_burning::<W, S>(world, actor),
        _ => {}
    }
}

/// IDLE: once the timer has run out the walker now and then strolls off (turning first unless
/// it turned back); it looks for its target and stands.
fn update_idle<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    if world.actors().get(actor).timer <= 0.0 && world.chance(0.03) {
        if part::<W, S>(world, actor).flags.turned_back() {
            request_state::<W, S>(world, actor, state::STROLL, ChangeReason::TURNED_BACK);
            part_mut::<W, S>(world, actor).flags.set_turned_back(false);
        } else if request_state::<W, S>(world, actor, state::STROLL, ChangeReason::OWN) {
            let block = block_bits::<W, S>(world, actor);
            world.turn_randomly_unless_blocked(actor, block, 0, 1.0, 10, 45);
        }
    }
    look_for_target::<W, S>(world, actor);
    stand(world, actor);
}

/// The option word of the wandering steps.
const WANDER_OPTIONS: SteerOptions =
    SteerOptions(SteerOptions::AVOID_ACTORS.0 | SteerOptions::FIND_OBSTACLE.0);
/// The option word of the chase and the attack, and of the members' ways back.
pub(in crate::actors) const CHASE_OPTIONS: SteerOptions = SteerOptions(
    SteerOptions::SWAP_HEADINGS.0
        | LIMIT_TO_ANCHOR.0
        | SteerOptions::FIND_OBSTACLE.0
        | SteerOptions::AVOID_ACTORS.0,
);
/// The option word of the flight.
const FLEE_OPTIONS: SteerOptions = SteerOptions(
    SteerOptions::SWAP_HEADINGS.0 | SteerOptions::FIND_OBSTACLE.0 | SteerOptions::AVOID_ACTORS.0,
);

/// STROLL: random turns unless blocked; unblocked and with the timer run out the walker now and
/// then walks or idles; it steps, and looks for its target when the step met nothing.
fn update_stroll<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let block = block_bits::<W, S>(world, actor);
    world.turn_randomly_unless_blocked(actor, block, 7, 0.6, 4, 8);
    if part::<W, S>(world, actor).block & 7 == 0
        && world.actors().get(actor).timer <= 0.0
        && world.chance(0.01)
    {
        let next = if world.chance(0.3) {
            state::WALK
        } else {
            state::IDLE
        };
        request_state::<W, S>(world, actor, next, ChangeReason::OWN);
    }
    if step::<W, S>(world, actor, WANDER_OPTIONS, 30.0).0 == 0 {
        look_for_target::<W, S>(world, actor);
    }
}

/// WALK: random turns unless blocked; with the timer run out the walker now and then strolls; it
/// steps, and looks for its target when the step met nothing.
fn update_walk<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let block = block_bits::<W, S>(world, actor);
    world.turn_randomly_unless_blocked(actor, block, 7, 0.6, 4, 8);
    if world.actors().get(actor).timer <= 0.0 && world.chance(0.02) {
        request_state::<W, S>(world, actor, state::STROLL, ChangeReason::OWN);
    }
    if step::<W, S>(world, actor, WANDER_OPTIONS, 30.0).0 == 0 {
        look_for_target::<W, S>(world, actor);
    }
}

/// Idles, and the target is not noticed for two seconds.
fn idle_unnoticing<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if request_state::<W, S>(world, actor, state::IDLE, ChangeReason::OWN) {
        set_notice_delay(world, actor, seconds_to_frames(2.0));
    }
}

/// NOTICE: the walker turns towards its target, and chases (or shows it is alert) once it faces
/// it; it idles when the chase is over or no way leads there; it stands.
fn update_notice<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if chase_is_over::<W, S>(world, actor) {
        idle_unnoticing::<W, S>(world, actor);
    } else {
        let goal = yaw_to_target::<W, S>(world, actor);
        let headings = Headings {
            wanted: world.actors().get(actor).target_yaw,
            goal,
        };
        let leash = f32::from(part::<W, S>(world, actor).leash);
        if !steer_part::<W, S>(world, actor, headings, leash, CHASE_OPTIONS) {
            idle_unnoticing::<W, S>(world, actor);
        } else {
            turn_at_rate::<W, S>(world, actor, 1.0);
            if world.actors().get(actor).facing_target(15.0) {
                let next = if part::<W, S>(world, actor).chase_pause != 0 {
                    state::CHASE
                } else {
                    state::ALERT
                };
                request_state::<W, S>(world, actor, next, ChangeReason::OWN);
            }
        }
    }
    stand(world, actor);
}

/// TURN_BACK: the walker turns; facing the new way it burns on or strolls; it stands.
fn update_turn_back<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let turn = row_of::<W, S>(world, actor).turn;
    world.turn_yaw(
        actor,
        turn.factor,
        f32::from(turn.dead_zone),
        f32::from(turn.max_step),
    );
    if world.actors().get(actor).facing_target(20.0) {
        if burning(world, actor) {
            request_state::<W, S>(world, actor, state::BURNING, ChangeReason::OWN);
        } else {
            request_state::<W, S>(world, actor, state::STROLL, ChangeReason::TURNED_BACK);
        }
        part_mut::<W, S>(world, actor).flags.set_turned_back(false);
    }
    stand(world, actor);
}

/// ALERT: the cue on time, the walker turns towards its target; when the animation has stopped
/// it chases, or strolls off when the chase is over; it stands.
fn update_alert<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    play_cue_on_time::<W, S>(world, actor, WalkerCue::Alert);
    world.actors_mut().get_mut(actor).target_yaw = yaw_to_target::<W, S>(world, actor);
    turn_at_rate::<W, S>(world, actor, 1.0);
    if world.is_stopped(actor) {
        if chase_is_over::<W, S>(world, actor) {
            if request_state::<W, S>(world, actor, state::STROLL, ChangeReason::OWN) {
                let block = block_bits::<W, S>(world, actor);
                world.turn_randomly_unless_blocked(actor, block, 0, 1.0, 40, 70);
                set_notice_delay(world, actor, seconds_to_frames(2.0));
            }
        } else {
            request_state::<W, S>(world, actor, state::CHASE, ChangeReason::OWN);
        }
    }
    stand(world, actor);
}

/// The target yaw follows the target on a turn frame (or when a step is asked for).
fn track_target_on_turn_frame<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if part::<W, S>(world, actor).flags.steers_next_step() || world.is_turn_frame(actor) {
        world.actors_mut().get_mut(actor).target_yaw = yaw_to_target::<W, S>(world, actor);
    }
}

/// CHASE: the animation by the walk speed; the walker gives up when the chase is over, else it
/// follows the target and attacks a target in range ahead; it steps.
fn update_chase<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let walk = kind_of::<W, S>(world, actor).walk_speed();
    match_animation_to_speed::<W, S>(world, actor, walk as f32);
    if chase_is_over::<W, S>(world, actor) {
        give_up_chase::<W, S>(world, actor);
    } else {
        track_target_on_turn_frame::<W, S>(world, actor);
        if row_of::<W, S>(world, actor).attack_range != 0
            && world.actors().get(actor).facing_target(80.0)
            && target_in_attack_range::<W, S>(world, actor)
        {
            request_state::<W, S>(world, actor, state::ATTACK, ChangeReason::OWN);
        }
    }
    step::<W, S>(world, actor, CHASE_OPTIONS, 30.0);
}

/// ATTACK: the walker follows the target and steps; the attack's cues on time, the stomp unless
/// a hit cancelled it; when the animation has stopped it looks for its target, or strolls.
fn update_attack<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    track_target_on_turn_frame::<W, S>(world, actor);
    step::<W, S>(world, actor, CHASE_OPTIONS, 30.0);
    play_cue_on_time::<W, S>(world, actor, WalkerCue::Attack);
    play_cue_on_time::<W, S>(world, actor, WalkerCue::AttackEnd);
    if !part::<W, S>(world, actor).flags.stomp_cancelled()
        && play_cue_on_time::<W, S>(world, actor, WalkerCue::Stomp)
    {
        hit::stomp::<W, S>(world, actor);
    }
    if world.is_stopped(actor) && look_for_target::<W, S>(world, actor) == Sighting::Nothing {
        request_state::<W, S>(world, actor, state::STROLL, ChangeReason::OWN);
    }
}

/// FLEE: the animation by the walk speed; the walker gives up when the flight is over, else it
/// turns away from the anchor on a turn frame; it steps.
fn update_flee<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let walk = kind_of::<W, S>(world, actor).walk_speed();
    match_animation_to_speed::<W, S>(world, actor, walk as f32);
    if flight_is_over::<W, S>(world, actor) {
        give_up_chase::<W, S>(world, actor);
    } else if part::<W, S>(world, actor).flags.steers_next_step() || world.is_turn_frame(actor) {
        world.actors_mut().get_mut(actor).target_yaw = flee_yaw(world, actor);
    }
    step::<W, S>(world, actor, FLEE_OPTIONS, 30.0);
}

/// DIE: when the animation has stopped (and the walker does not bounce) it vanishes, or, where
/// the respawn does not take it, is dead and fades out; the death's cue on time.
fn update_die<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    if world.is_stopped(actor)
        && !world.actors().get(actor).presentation.bounces()
        && !world.set_respawn_state(actor, RespawnState::VANISHING)
    {
        enter_state::<W, S>(world, actor, state::DEAD);
        world
            .actors_mut()
            .get_mut(actor)
            .start_fade_out_and_delete();
    }
    play_cue_on_time::<W, S>(world, actor, WalkerCue::Death);
}

/// BURNING: the animation by the walk speed; an unblocked walker turns in panic every eighth
/// frame; it strolls once the fire is out, and steps while it burns.
///
/// The original tests `!block & 0x1B`: the logical not binds first, so the test holds only for a
/// block byte of 0 (kept as written; Q-5b1-11).
fn update_burning<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let walk = kind_of::<W, S>(world, actor).walk_speed();
    match_animation_to_speed::<W, S>(world, actor, walk as f32);
    if part::<W, S>(world, actor).block == 0 && world.frame_masked(7) == 0 {
        let sign = if part::<W, S>(world, actor).flags.panic_turns_positive() {
            1.0
        } else {
            -1.0
        };
        let turn = world.next_float_in(30.0, 40.0) * sign;
        let body = world.actors_mut().get_mut(actor);
        body.set_target_yaw(body.target_yaw + turn);
    }
    if !burning(world, actor) {
        request_state::<W, S>(world, actor, state::STROLL, ChangeReason::OWN);
    } else {
        step::<W, S>(world, actor, SteerOptions::SWAP_HEADINGS, 30.0);
    }
}

// ---- the senses and the movement helpers ----

/// Whether the target is in sight: a target others notice, within [`SIGHT_RANGE`] if the
/// walker's sight is limited.
#[doc(alias = "func_8080202C_sucoaster")]
pub fn target_in_sight<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    let Some(target) = target::<W, S>(world, actor) else {
        return false;
    };
    if !world.is_noticeable(target) {
        return false;
    }
    if !part::<W, S>(world, actor).flags.sight_limited() {
        return true;
    }
    let position = world.player_position_of(target);
    is_point_in_sphere(&world.actors().get(actor).position, SIGHT_RANGE, &position)
}

/// Turns the yaw by the kind's rate, each number times `scale`.
#[doc(alias = "func_808020B8_sucoaster")]
pub fn turn_at_rate<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex, scale: f32) {
    let turn = row_of::<W, S>(world, actor).turn;
    world.turn_yaw(
        actor,
        turn.factor * scale,
        f32::from(turn.dead_zone) * scale,
        f32::from(turn.max_step) * scale,
    );
}

/// Sets the leash: the placement's value where the actor has one, else `length` times the
/// actor's scale.
///
/// # Panics
///
/// If the scale times the length does not fit an `i32` (the console stops there).
#[doc(alias = "func_80802130_sucoaster")]
pub fn set_leash<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex, length: i16) {
    let body = world.actors().get(actor);
    let placed = body.behaviour.placement_value();
    let leash_from_placement = body.presentation.overlay_resident();
    let scale = body.scale;
    let (leash, fixed) = if leash_from_placement && placed != NO_PLACED_LEASH {
        (placed as i16, true)
    } else {
        let scaled = truncate_to_i32(scale * f32::from(length));
        (scaled as i16, false)
    };
    let walker = part_mut::<W, S>(world, actor);
    walker.leash = leash;
    walker.flags.set_leash_fixed(fixed);
}

/// The length of a steering step: the leash with the anchor's option or a fixed leash; else the
/// leash times the scale and the share of the target speed in the run speed, but not below the
/// model's radius plus 50.
#[doc(alias = "func_808021A8_sucoaster")]
pub fn step_length<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    options: SteerOptions,
) -> f32 {
    let walker = *part::<W, S>(world, actor);
    if options.has(LIMIT_TO_ANCHOR) || walker.flags.leash_fixed() {
        return f32::from(walker.leash);
    }
    let share = f32::from(walker.target_speed) / walker.flags.kind().run_speed() as f32;
    let reach = share * (f32::from(walker.scale) * FIXED_POINT) * f32::from(walker.leash);
    max_f32(world.scaled_model_radius(actor) + 50.0, reach)
}

/// What a dying walker leaves: not collidable, not alert, no territory, not chasing, not
/// blocking routes, not driven by an AI, its eyes shut.
#[doc(alias = "func_80802260_sucoaster")]
pub fn become_corpse<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    set_collidable(world, actor, false);
    let body = world.actors_mut().get_mut(actor);
    body.lifecycle.set_lifecycle_bit_24(false);
    body.territory.set_territory_volume(-1);
    body.territory.set_territory_group(-1);
    body.lifecycle.set_chases(false);
    body.lifecycle.set_blocks_routes(false);
    body.collision_filter &= !common::AI_DRIVEN;
    body.behaviour.set_draw_mode(2);
}

/// The yaw away from the anchor: 110 degrees off the yaw towards it, to the side the walker
/// faces.
#[doc(alias = "func_8080230C_sucoaster")]
pub fn flee_yaw<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    let body = world.actors().get(actor);
    let towards = yaw_towards(body, &motion_of(world, actor).anchor);
    let side = if signed_angle_difference(body.rotation.y, towards) > 0.0 {
        110.0
    } else {
        -110.0
    };
    normalize_degrees(side + towards)
}

/// A steering step about a yaw, give or take 20 degrees; whether it found a way.
#[doc(alias = "func_80802384_sucoaster")]
pub fn steer_about<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
    yaw: f32,
) -> bool {
    let yaw = normalize_degrees(world.next_float_in(-20.0, 20.0) + yaw);
    let headings = Headings {
        wanted: yaw,
        goal: yaw,
    };
    let leash = f32::from(part::<W, S>(world, actor).leash);
    steer_part::<W, S>(world, actor, headings, leash, SteerOptions::AVOID_ACTORS)
}

/// Whether the target is in the attack's range: the kind's range times the scale, plus the way
/// the walker still goes while it brakes, plus the target's hit sphere, on the ground plane.
///
/// # Panics
///
/// Without a target (its caller tests first). The braking loop does not end for a delay factor
/// of 0 or less (as the original's).
#[doc(alias = "func_80802400_sucoaster")]
pub fn target_in_attack_range<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
) -> bool {
    let row = row_of::<W, S>(world, actor);
    let target = target::<W, S>(world, actor).expect("the walker has a target");
    let (position, reach) = world.first_hit_sphere(target);
    let mut range = f32::from(row.attack_range) * scale_of::<W, S>(world, actor);
    let mut speed = motion_of(world, actor).speed;
    let delta = world.frame_delta();
    while speed > 0.0 {
        range += delta * speed;
        speed = approach(speed, 0.0, world.framework().respawns.delay_factor() * 30.0);
    }
    range += reach;
    distance_squared_xz(&world.actors().get(actor).position, &position) < range * range
}

/// Whether the flight is over: the target is out of sight, or no longer feared.
#[doc(alias = "func_80802550_sucoaster")]
pub fn flight_is_over<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    if target_in_sight::<W, S>(world, actor) {
        return !fears_target::<W, S>(world, actor);
    }
    true
}

/// Whether the walker fears its target: a feared transformation, the frightening movement
/// class, or an attack of Mumbo's or of the flamethrower on the walker.
#[doc(alias = "func_80802594_sucoaster")]
pub fn fears_target<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    let row = row_of::<W, S>(world, actor);
    let Some(target) = target::<W, S>(world, actor) else {
        return false;
    };
    if world.has_transformation_in(target, row.feared_transformations) {
        return true;
    }
    if world.movement_class(target) == FRIGHTENING_CLASS {
        return true;
    }
    let marker = world.actors().get(actor).marker;
    let attack = world.attack_on(target, marker);
    attack == AttackKind::MUMBO || attack == AttackKind::FLAMETHROWER
}

/// The yaw to the target; the walker's own yaw without one.
#[doc(alias = "func_8080264C_sucoaster")]
pub fn yaw_to_target<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> f32 {
    match target::<W, S>(world, actor) {
        Some(target) => world.yaw_to_player_of(actor, target),
        None => world.actors().get(actor).rotation.y,
    }
}

/// Makes the kind's expression, unless the actor has one or the model has no overrides.
#[doc(alias = "func_80802690_sucoaster")]
pub fn acquire_expression<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let model = row_of::<W, S>(world, actor).expression_model;
    if world
        .actors()
        .get(actor)
        .local_data(common::EXPRESSION_SLOT)
        .is_none()
        && world.override_capacity(model as u8) != 0
    {
        acquire_expression_with(
            world,
            actor,
            model,
            EXPRESSION_YAW_LIMIT,
            EXPRESSION_PITCH_LIMIT,
            EXPRESSION_RANGE,
        );
    }
}

/// The player the walker is after: the main player if it targets the main player, else the
/// first player outside the kind's ignored transformations; `None` for none.
#[doc(alias = "func_80802760_sucoaster")]
pub fn target<W: WalkerWorld, S: WalkerHost>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<PlayerSlot> {
    if part::<W, S>(world, actor).flags.targets_main_player() {
        return Some(world.main_player()).filter(|player| *player != PlayerSlot::NONE);
    }
    let ignored = row_of::<W, S>(world, actor).ignored_transformations;
    world.first_player_outside_transformations(ignored.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_request_packs_into_the_argument_and_back() {
        let request = StateRequest {
            state: state::BURNING,
            reason: ChangeReason::RECOVERED,
        };
        assert_eq!(request.to_argument(), 0x0012_0900);
        assert_eq!(StateRequest::from_argument(0x0012_0900), request);
        let wide = StateRequest {
            state: AnimationIndex(0x1_003F),
            reason: ChangeReason(0xFF),
        };
        assert_eq!(wide.to_argument(), 0x003F_FF00, "the state's low 16 bits");
        assert_eq!(
            StateRequest::from_argument(0x003F_FF7A),
            StateRequest {
                state: AnimationIndex(0x3F),
                reason: ChangeReason(0xFF)
            },
            "the low byte is not read"
        );
    }

    #[test]
    fn the_flag_views_read_and_write_their_bits() {
        let mut flags = WalkerFlags(0);
        flags.set_kind(WalkerKind(0x1A));
        assert_eq!(flags.0, 0xA000_0000, "the kind's low four bits");
        assert_eq!(flags.kind(), WalkerKind(0xA));
        let mut flags = WalkerFlags(!0);
        flags.set_kind(WalkerKind(3));
        assert_eq!(flags.0, 0x3FFF_FFFF, "the other bits stay");
        for (bit, set) in [
            (
                27,
                WalkerFlags::set_stun_renewed as fn(&mut WalkerFlags, bool),
            ),
            (26, WalkerFlags::set_leaving),
            (25, WalkerFlags::set_turned_back),
            (24, WalkerFlags::set_panic_turns_positive),
            (23, WalkerFlags::set_steers_next_step),
            (22, WalkerFlags::set_sight_limited),
            (21, WalkerFlags::set_stomp_cancelled),
            (20, WalkerFlags::set_leash_fixed),
            (19, WalkerFlags::set_targets_main_player),
        ] {
            let mut flags = WalkerFlags(!0);
            set(&mut flags, false);
            assert_eq!(flags.0, !(1 << bit));
            set(&mut flags, true);
            assert_eq!(flags.0, !0);
        }
        let all = WalkerFlags(0x0FF8_0000);
        assert!(all.stun_renewed() && all.leaving() && all.turned_back());
        assert!(all.panic_turns_positive() && all.steers_next_step() && all.sight_limited());
        assert!(all.stomp_cancelled() && all.leash_fixed() && all.targets_main_player());
        assert!(!WalkerFlags(!0x0FF8_0000).targets_main_player());
    }
}
