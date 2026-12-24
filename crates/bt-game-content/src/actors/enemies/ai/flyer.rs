//! The flyer: the state machine the flying enemies share (`su/coaster/fly.c`). It hovers and
//! patrols its territory at a height above the floor, notices the player, winds up and swoops at
//! the point it aimed at, pulls up and returns to where the swoop began. A hit makes it flinch; a
//! shot brings it down: it falls, dies on the ground and fades. A controller can drive it.
//!
//! A member kind embeds [`Flyer`] in the state of its data block 0 ([`FlyerHost`]) and calls the
//! hooks ([`start`], [`update`], [`on_message`], [`hit_handlers`]) with its host type; the remove
//! and draw hooks are the walker's ([`on_remove`](super::walker::common::on_remove),
//! [`draw`](super::walker::common::draw)). The local block is the physics' [`Motion`]: its anchor
//! is the point the flyer swoops at. The kinds' parameters are in [`params`].

pub mod params;

use bt_core::math::angle::{is_angle_within, signed_angle_difference, turn_towards_damped};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::spheres_overlap;
use bt_core::math::scalar::{approach, clamp_f32, max_f32, remap_clamped};
use bt_core::math::vec3::{
    ShortVec3, Vec3, add_assign, distance_squared, float_to_short, length, length_squared,
    length_xz, scale_assign, set_length, set_xz_direction, set_xz_direction_keep_y, short_to_float,
    subtract,
};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::floor::floor_height;
use bt_game_core::actors::framework::handlers::{HitMatch, MarkerHandlers};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::markers::{HandlersRef, MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::world::{ActorWorld, SoundScriptRef};
use bt_game_core::actors::framework::{
    Embeds, KindState, block, block_mut, block_part, block_part_mut,
};
use bt_game_core::actors::player::abilities::eggs::common::is_egg;
use bt_game_core::actors::player::{AnchorId, PlayerSlot};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::animation::controller::PlaybackType;

use self::params::{FlyerCue, FlyerKind, FlyerKindRow};
use super::walker::common::{
    self, AI_DRIVEN, AiServices, EXPRESSION_SLOT, acquire_expression_with, actor_of,
    answer_look_angles, drop_reward, hit_counts, hold_gaze, lower_health, marker_of,
    play_hit_sound, release_expression, settle_counters, show_hit,
};
use super::walker::{motion_mut, motion_of, set_alert, state_of, suspended};

/// The data of the flyer library (`Content::enemies.flyer`).
pub use self::params::FlyerData;

/// T8. The flyer's states: constants of the actor's state number (O5: any number passes).
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Hovers on the spot.
    pub const HOVER: AnimationIndex = AnimationIndex(1);
    /// Turns round after a wall or the end of its way.
    pub const TURN: AnimationIndex = AnimationIndex(2);
    /// Flies about in its territory.
    pub const PATROL: AnimationIndex = AnimationIndex(3);
    /// Turns to the player it noticed.
    pub const NOTICE: AnimationIndex = AnimationIndex(4);
    /// Winds up for the swoop.
    pub const WIND_UP: AnimationIndex = AnimationIndex(5);
    /// Swoops at the player.
    pub const SWOOP: AnimationIndex = AnimationIndex(6);
    /// Slows down after the swoop.
    pub const PULL_UP: AnimationIndex = AnimationIndex(7);
    /// Turns back to where the swoop began.
    pub const RETURN: AnimationIndex = AnimationIndex(8);
    /// Flies straight to where the swoop began.
    pub const HOME_IN: AnimationIndex = AnimationIndex(9);
    /// Flinches from an attack.
    pub const FLINCH: AnimationIndex = AnimationIndex(10);
    /// Falls, shot down.
    pub const FALL: AnimationIndex = AnimationIndex(11);
    /// Dies on the ground.
    pub const DIE: AnimationIndex = AnimationIndex(12);
    /// Dead, fades out.
    pub const DEAD: AnimationIndex = AnimationIndex(13);
    /// Vanishes.
    pub const VANISH: AnimationIndex = AnimationIndex(14);
    /// Leaves with a fade.
    pub const LEAVE: AnimationIndex = AnimationIndex(15);
    /// Away.
    pub const AWAY: AnimationIndex = AnimationIndex(16);
}

/// The move of the flight at the cruise height.
const CRUISE_STEPS: MoveSteps = MoveSteps(0x50_4327);
/// The same while a controller drives the flyer.
const DRIVEN_CRUISE_STEPS: MoveSteps = MoveSteps(0x40_4027);
/// The move of the swoop and the pull-up.
const SWOOP_STEPS: MoveSteps = MoveSteps(0x60_0307);
/// The same while a controller drives the flyer.
const DRIVEN_SWOOP_STEPS: MoveSteps = MoveSteps(0x60_4027);
/// The move of the straight way home.
const HOME_IN_STEPS: MoveSteps = MoveSteps(0x4027);
/// The move of the fall.
const FALL_STEPS: MoveSteps = MoveSteps(0x20_4007);
/// How the flyer steers on its way: around other actors, looking for an obstacle first.
const FLIGHT_STEERING: SteerOptions = SteerOptions(
    SteerOptions::AVOID_ACTORS.0 | SteerOptions::FIND_OBSTACLE.0 | SteerOptions::SWAP_HEADINGS.0,
);
/// The length of a steering step, at a delay factor of 1.
const STEER_DISTANCE: f32 = 300.0;
/// The share of the remaining turn taken per frame.
const TURN_FACTOR: f32 = 0.1;
/// The dead zone of a turn, in degrees.
const TURN_DEAD_ZONE: f32 = 4.0;
/// The largest turn, in degrees per second.
const TURN_STEP: f32 = 150.0;
/// The largest turn while the flyer is after the player.
const FAST_TURN_STEP: f32 = 180.0;
/// The chance per frame that a flyer whose timer ran out changes between hovering and patrol.
const CHANGE_CHANCE: f32 = 0.02;
/// The stick's deflection above which a hovering driven flyer flies off.
const FLY_OFF_DEFLECTION: f32 = 0.2;
/// The distance the flyer notices the player from.
const NOTICE_RADIUS: i32 = 1400;
/// The distance to the target from which the swoop's aim is final.
const SWOOP_REACH: f32 = 300.0;
/// How far off its yaw a driven flyer steers a swoop, in degrees.
const SWOOP_STEER_LIMIT: f32 = 30.0;
/// The swoop is past its target when that is this far off the yaw, in degrees.
const SWOOP_PASSED: f32 = 100.0;
/// The speed at which the pull-up is over.
const PULLED_UP_SPEED: f32 = 30.0;
/// The largest climb or descent of the cruise, per second.
const CRUISE_CLIMB: f32 = 300.0;
/// How high above the main player's head a driven flyer flies.
const DRIVEN_HEIGHT: f32 = 100.0;
/// How far above the flyer the ray for the floor starts.
const FLOOR_RAY_ABOVE: f32 = 50.0;
/// The clearance of a flyer that starts without a floor below it, and how much farther than its
/// clearance the ray for the floor reaches.
const FLOOR_REACH: f32 = 400.0;
/// How far below the flyer the ray for the floor ends at the start.
const START_FLOOR_REACH: f32 = 1500.0;
/// The gravity of the fall.
const FALL_GRAVITY: f32 = -9800.0;
/// The fall's top speed.
const FALL_SPEED: f32 = -1500.0;
/// The top speed an egg's move knocks the flyer away at.
const EGG_KNOCK_SPEED: f32 = 400.0;
/// Below this squared speed a player knocks the flyer away from where the player stands.
const STILL_PLAYER_SPEED_SQUARED: f32 = 100.0;
/// The speed a still player knocks the flyer away at.
const STILL_PLAYER_KNOCK_SPEED: f32 = 200.0;
/// What a still player's knock adds upwards.
const STILL_PLAYER_KNOCK_RISE: f32 = 150.0;
/// The turn, in degrees per second, at which the bank is largest.
const FULL_BANK_TURN: f32 = 60.0;
/// The largest bank, in degrees.
const FULL_BANK: f32 = 12.0;
/// The largest change of the bank, in degrees per second.
const BANK_STEP: f32 = 120.0;
/// The square of the distance from which a cue is not played.
const CUE_RANGE_SQUARED: f32 = 9_000_000.0;
/// The pad button that attacks.
const ATTACK_BUTTON: i32 = 1;
/// The expression's limit of the head's yaw, in degrees.
const EXPRESSION_YAW_LIMIT: f32 = 50.0;
/// The expression's limit of the head's pitch, in degrees.
const EXPRESSION_PITCH_LIMIT: f32 = 40.0;
/// The expression's look-at range.
const EXPRESSION_RANGE: u32 = 2000;
/// The factor of an 8.8 fixed-point number.
const FIXED_POINT: f32 = 1.0 / 256.0;

/// T2. The flyer's flag byte (+0x11; O1, O3: the low three bits have no reader and stay).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlyerFlags(pub u8);

impl FlyerFlags {
    /// Bits 7 to 4: the flyer's kind.
    pub fn kind(self) -> FlyerKind {
        FlyerKind(self.0 >> 4)
    }

    /// Stores the low four bits of a kind in bits 7 to 4.
    pub fn set_kind(&mut self, kind: FlyerKind) {
        self.0 = (self.0 & 0x0F) | kind.0 << 4;
    }

    /// Bit 3: a swoop took the flyer away from its way.
    pub fn away_from_home(self) -> bool {
        self.0 & 1 << 3 != 0
    }

    /// Sets or clears the bit [`away_from_home`](Self::away_from_home) reads.
    pub fn set_away_from_home(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 3)) | u8::from(on) << 3;
    }
}

/// T1. The flyer's part: the first 0x1C bytes of data block 0. `Default` is the zeroed block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flyer {
    /// +0x00: what the last steering step left.
    pub steer: SteerResult,
    /// +0x0C: the speed the flyer goes for.
    pub target_speed: f32,
    /// +0x10: the low byte of the last step's block bits (a copy the steps keep apart from
    /// `steer.block`).
    pub block: u8,
    /// +0x11.
    pub flags: FlyerFlags,
    /// +0x12: where the last swoop began, in whole units.
    pub return_point: ShortVec3,
    /// +0x18: the height above the floor the flyer keeps. The two bytes behind it have no reader.
    pub clearance: i16,
}

impl KindState for Flyer {}

/// T3. A state that holds the flyer's part (R-embed): [`Flyer`] itself, or a member's state with
/// the member's own data behind the part.
pub trait FlyerHost: Embeds<Flyer> + Default {}

impl<S: Embeds<Flyer> + Default> FlyerHost for S {}

/// What the flyer reaches beyond the services it shares with the walker: one method per callee
/// whose item needs more than the actor world (rule 19a), with the original's name and the port
/// item (and its bound) in its documentation. The methods the walker has too carry the names and
/// signatures of [`WalkerServices`](super::walker::WalkerServices).
pub trait FlyerServices: AiServices {
    /// The frame's time (`func_800D8FF8`; `FrameTime::delta`, `EngineWorld`).
    fn frame_delta(&mut self) -> f32;

    /// Counts a timer down by the frame's time; whether it ran out (`func_800D9078`;
    /// `FrameTime::step_timer`, `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// A draw that holds with a probability (`func_800DC298`; `Rng::chance`, `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;

    /// A random float between two bounds (`func_800DC178`; `Rng::next_float_in`,
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// Starts the animation of a state and makes it the actor's state (`func_80102424`;
    /// `playback::play_animation`, `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Whether the actor's animation has passed a time (`func_80101E14`;
    /// `playback::has_passed`, `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;

    /// Whether the actor's animation has stopped (`func_80101DDC`; `playback::is_stopped`,
    /// `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;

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

    /// The player's or the camera's position, whichever is in play (`func_8010D640`;
    /// `PlayersInRange::player_or_camera_position_in_play`, `PlayerWorld + CutsceneWorld +
    /// ViewWorld`).
    fn player_or_camera_position_in_play(&mut self) -> Vec3;

    /// A player's position (`func_800F5A00`; `Player::position`, `PlayerWorld`).
    fn player_position_of(&mut self, player: PlayerSlot) -> Vec3;

    /// A player's velocity (`func_800F5D70`; `PartyWorld::velocity_of`).
    fn velocity_of(&mut self, player: PlayerSlot) -> Vec3;

    /// An egg's last move (`suegg_entrypoint_19`; `eggs::common::last_move`, `EggActorBounds`).
    fn last_move(&mut self, actor: ActorIndex) -> Vec3;

    /// The stick's strength, and its heading into `yaw` (`subaddiejoy_entrypoint_9`;
    /// `kit::joy::stick_strength_or_yaw`, `JoyWorld`).
    fn stick_strength_or_yaw(
        &mut self,
        actor: ActorIndex,
        yaw: &mut f32,
        options: StickYawOptions,
    ) -> f32;

    /// A random whole number from `low` up to `high` (`func_800DC128`; `Rng::next_int_in`,
    /// `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;

    /// Now and then turns the actor's target yaw by a random offset (`func_80102D98`;
    /// `rotation::turn_randomly`, `ActorWorld + EngineWorld`).
    fn turn_randomly(
        &mut self,
        actor: ActorIndex,
        mask: u32,
        value: u32,
        chance: f32,
        min_offset: f32,
        max_offset: f32,
    ) -> bool;

    /// Sets how the actor's animation plays on (`func_80101D7C` for a loop;
    /// `playback::set_playback_type`, `AnimationWorld`).
    fn set_playback_type(&mut self, actor: ActorIndex, playback: PlaybackType);

    /// Whether the main player is in the actor's territory (`func_8010C500`;
    /// `player_sense::player_in_territory`, `ActorWorld + SpatialWorld`).
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;

    /// The first triangle of the map between two points; `to` becomes the hit point
    /// (`func_800BEF00`; `SpatialWorld::map_segment_hit`).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;

    /// Stores the point enemies aim at on a player in `point`; the result is the reach around it
    /// (`func_800F5BF0`; `api::queries::add_aim_offset`, `PlayersState`).
    fn add_aim_offset(&mut self, player: PlayerSlot, point: &mut Vec3) -> f32;

    /// One of the main player's anchors (`func_8008FE94`; `api::main_player::main_player_anchor`,
    /// `PartyWorld + PlayerWorld`).
    fn main_player_anchor(&mut self, anchor: AnchorId) -> Vec3;

    /// Turns the actor's target yaw to the heading of a moved stick; the result is the stick's
    /// strength (`subaddiejoy_entrypoint_3`; `kit::joy::steer_by_stick`, `JoyWorld`).
    fn steer_by_stick(&mut self, actor: ActorIndex) -> f32;

    /// The frames a button of the actor's pad has been held (`subaddiejoy_entrypoint_6`;
    /// `kit::joy::button_frames`, `JoyWorld`).
    fn button_frames(&mut self, actor: ActorIndex, button: i32) -> i32;

    /// Pushes the players out of the actor's own sphere (`func_8010D690`;
    /// `push_out::push_players_out_of_actor_sphere`, `PhysicsEnv`).
    fn push_players_out_of_actor_sphere(&mut self, actor: ActorIndex);

    /// Sets the pitch the next script plays at (`func_800C4B64`;
    /// `SoundWorld::set_default_pitch`).
    fn set_default_pitch(&mut self, pitch: f32);

    /// Sets the sound the next script plays (`func_800C4B7C`; `SoundWorld::set_default_sound`).
    fn set_default_sound(&mut self, sound: u32);

    /// Sets the volume the next script plays at (`func_800C4B70`;
    /// `SoundWorld::set_default_volume`).
    fn set_default_volume(&mut self, volume: i32);

    /// Plays a one-shot sound of the actor at a point (`subaddieaudioquick_entrypoint_2`;
    /// `kit::audio::play_one_shot`, `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);
}

/// The bundle the flyer's functions are bounded by.
pub trait FlyerWorld: FlyerServices {}

impl<W: FlyerServices> FlyerWorld for W {}

// ---- the part and the tables ----

/// The flyer's part, to read.
fn part<W: ActorWorld, S: FlyerHost>(world: &W, actor: ActorIndex) -> &Flyer {
    block_part::<W, S, Flyer>(world, actor, 0)
}

/// The flyer's part, to change it.
fn part_mut<W: ActorWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> &mut Flyer {
    block_part_mut::<W, S, Flyer>(world, actor, 0)
}

/// The flyer's kind.
fn kind_of<W: ActorWorld, S: FlyerHost>(world: &W, actor: ActorIndex) -> FlyerKind {
    part::<W, S>(world, actor).flags.kind()
}

/// The row of the flyer's kind.
fn row_of<W: FlyerWorld, S: FlyerHost>(world: &W, actor: ActorIndex) -> FlyerKindRow {
    *world
        .content()
        .enemies
        .flyer
        .row(kind_of::<W, S>(world, actor))
}

/// Whether a controller drives the flyer.
fn driven<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.player_driven()
}

/// Sets lifecycle bit 25 (the flyer is in the air: set as it respawns, cleared as it is shot
/// down; the library does not read it).
fn set_flying<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_lifecycle_bit_25(on);
}

/// The point the flyer returns to.
fn return_point<W: ActorWorld, S: FlyerHost>(world: &W, actor: ActorIndex) -> Vec3 {
    let mut point = Vec3::ZERO;
    short_to_float(&mut point, &part::<W, S>(world, actor).return_point);
    point
}

/// Makes the flyer's position the point it returns to.
///
/// # Panics
///
/// If a component does not fit an `i32` (the console stops there; the ones before it are stored).
fn remember_position<W: ActorWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    float_to_short(&mut part_mut::<W, S>(world, actor).return_point, &position);
}

// ---- the hooks ----

/// The flyer's table of contact handlers: an attack, a shot and a hit; a touch only counts as the
/// reaction to a hit.
#[doc(alias = "sucoasterfly_entrypoint_0")]
#[doc(alias = "D_80802280_sucoasterfly")]
pub fn hit_handlers<W: FlyerWorld, S: FlyerHost>() -> MarkerHandlers<W> {
    MarkerHandlers {
        contact: [None, Some(on_struck::<W, S>), Some(on_shot::<W, S>)],
        hit: Some(on_hit::<W, S>),
        accepts_hit: None,
    }
}

/// The hooks the members' descriptors have in common: the flyer's update, draw, remove and message
/// hooks, and the place of its table of contact handlers over the member's block. A member puts its
/// own hooks over them. The descriptors' standard slots (the path follower, the spawn) are not
/// named here.
pub fn member_info<W: FlyerWorld, S: FlyerHost>(handlers: HandlersRef) -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W, S>),
        draw: Some(common::draw::<W>),
        on_remove: Some(common::on_remove::<W>),
        handlers: Some(handlers),
        on_message: Some(on_message::<W, S>),
        ..ActorInfo::default()
    }
}

/// Makes the flyer's block (the host's state, zeroed; a block that is there stays) and starts the flyer: its kind by the
/// marker's kind, a cleared steering result, no target speed, and as its clearance the height
/// above the floor (400 without a floor below). Always `true` (Q-5b1-3).
///
/// # Panics
///
/// If the actor has no marker, or the height does not fit an `i32` (the console stops there).
#[doc(alias = "sucoasterfly_entrypoint_1")]
pub fn start<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> bool {
    world.actors_mut().get_mut(actor).local_data[0].or_default::<S>();
    let marker = marker_of(world, actor);
    let actor_id = ActorId(world.framework().markers.get(marker).packed.kind() as u16);
    let kind = world.content().enemies.flyer.kind_of(actor_id);
    let flyer = part_mut::<W, S>(world, actor);
    flyer.flags.set_kind(kind);
    flyer.steer.reset();
    flyer.target_speed = 0.0;
    let height = world.actors().get(actor).position.y;
    let floor = floor_below(world, actor, FLOOR_RAY_ABOVE, START_FLOOR_REACH)
        .unwrap_or(height - FLOOR_REACH);
    part_mut::<W, S>(world, actor).clearance = truncate_to_i32(height - floor) as i16;
    true
}

/// The update hook: nothing while the flyer is suspended. Else the timer runs, the expression
/// follows, the state's frame runs and the flyer banks into its turn; the players are pushed out
/// of it unless the respawn's cycle runs and the flyer does not return.
#[doc(alias = "sucoasterfly_entrypoint_3")]
pub fn update<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    if suspended(world, actor) {
        return;
    }
    let mut timer = world.actors().get(actor).timer;
    world.step_timer(&mut timer);
    let body = world.actors_mut().get_mut(actor);
    body.timer = timer;
    let previous_yaw = body.rotation.y;
    if body.local_data(EXPRESSION_SLOT).is_some() {
        world.update_expression(actor, None);
    }
    update_state::<W, S>(world, actor);
    bank_into_turn(world, actor, previous_yaw, delta);
    let records = &world.framework().respawns;
    let body = world.actors().get(actor);
    if !records.in_cycle(body) || records.is_returning(body) {
        world.push_players_out_of_actor_sphere(actor);
    }
}

/// The member's state (the original hands out the bytes behind the part).
///
/// # Panics
///
/// If block 0 does not hold `S`.
#[doc(alias = "sucoasterfly_entrypoint_5")]
pub fn member<W: FlyerWorld, S: FlyerHost>(world: &W, actor: ActorIndex) -> &S {
    block::<W, S>(world, actor, 0)
}

/// The member's state, to change it.
///
/// # Panics
///
/// As [`member`].
pub fn member_mut<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> &mut S {
    block_mut::<W, S>(world, actor, 0)
}

/// The message hook: 1 for a message the flyer handles, 0 for another. A flyer left behind fades
/// out unless it finds its territory again or may relocate; one that fell out of the map answers
/// 0 when its respawn cannot wait. The queries answer with the reply registers.
#[doc(alias = "sucoasterfly_entrypoint_4")]
pub fn on_message<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::POSSESSED => enter_state::<W, S>(world, actor, state::HOVER),
        Message::RELEASED => {
            if state_of(world, actor) != state::FALL
                && !world.refresh_territory_volume(actor)
                && !world.set_respawn_state(actor, RespawnState::RELOCATING)
            {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .start_fade_out_and_delete();
                enter_state::<W, S>(world, actor, state::LEAVE);
                set_alert(world, actor, false);
            }
        }
        Message::RESPAWN_STATE => {
            if argument == 0 {
                set_flying(world, actor, true);
                world.actors_mut().get_mut(actor).behaviour.set_draw_mode(1);
                enter_state::<W, S>(world, actor, state::PATROL);
            }
        }
        Message::RESOURCES_ACQUIRED => acquire_expression::<W, S>(world, actor),
        Message::RESOURCES_RELEASED => release_expression(world, actor),
        Message::FELL_OUT => {
            world.reset_activity_radius(actor, false);
            if !world.set_respawn_state(actor, RespawnState::WAITING) {
                return 0;
            }
        }
        Message::LOOK_ANGLES => return answer_look_angles(world, actor),
        Message::ACTIVATED => world.acquire_route(actor),
        Message::ICE_CHUNKS => return answer_ice_chunks::<W, S>(world, actor),
        _ => return 0,
    }
    1
}

/// [`Message::ICE_CHUNKS`]: the kind's list of ice chunks in the pointer register, its count as
/// the reply (none and 0 for a kind outside the table).
fn answer_ice_chunks<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> i32 {
    let kind = kind_of::<W, S>(world, actor);
    let chunks = world.content().enemies.flyer.ice_chunks_of(kind);
    world
        .framework_mut()
        .replies
        .set_pointer(chunks.map(ReplyRef::IceChunks));
    chunks.map_or(0, |chunks| chunks.count)
}

// ---- the contact handlers ----

/// The reaction to a hit on the first counter: a player's touch ends the swoop.
#[doc(alias = "func_80800EF0_sucoasterfly")]
pub fn on_touched<W: FlyerWorld, S: FlyerHost>(world: &mut W, marker: MarkerId, other: MarkerId) {
    let actor = actor_of(world, marker);
    if world.framework().markers.get(other).packed.kind() == 0
        && state_of(world, actor) == state::SWOOP
    {
        enter_state::<W, S>(world, actor, state::PULL_UP);
    }
}

/// An attack: the flyer flinches if its kind can, unless it flinches already or is suspended.
/// Always 0 (the original declares no result).
#[doc(alias = "func_80800F44_sucoasterfly")]
pub fn on_struck<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    marker: MarkerId,
    _other: Option<MarkerId>,
) -> i32 {
    let actor = actor_of(world, marker);
    if state_of(world, actor) != state::FLINCH
        && !suspended(world, actor)
        && world.has_animation_entry(actor, state::FLINCH)
    {
        enter_state::<W, S>(world, actor, state::FLINCH);
    }
    0
}

/// A shot brings the flyer down, knocked away by the shooter. Always 0 (the original declares no
/// result).
///
/// # Panics
///
/// Without an other marker (the original reads through the pointer; Q-5b1-14).
#[doc(alias = "func_80800FA8_sucoasterfly")]
pub fn on_shot<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    marker: MarkerId,
    other: Option<MarkerId>,
) -> i32 {
    let actor = actor_of(world, marker);
    let shooter = other.expect("a contact has another marker");
    let knock = knock_from(world, actor, shooter);
    enter_state::<W, S>(world, actor, state::FALL);
    add_assign(&mut motion_mut(world, actor).velocity, &knock);
    0
}

/// The velocity a shot gives the flyer: an egg's last move per second, up to
/// [`EGG_KNOCK_SPEED`]; a player's velocity, or for a still player away from the player and up;
/// none from anything else.
fn knock_from<W: FlyerWorld>(world: &mut W, actor: ActorIndex, shooter: MarkerId) -> Vec3 {
    if is_egg(world, shooter) {
        let egg = actor_of(world, shooter);
        let mut velocity = world.last_move(egg);
        let per_second = 1.0 / world.frame_delta();
        scale_assign(&mut velocity, per_second);
        if length(&velocity) > EGG_KNOCK_SPEED {
            set_length(&mut velocity, EGG_KNOCK_SPEED);
        }
        return velocity;
    }
    let shooter = world.framework().markers.get(shooter);
    if shooter.packed.kind() != 0 {
        return Vec3::ZERO;
    }
    let player = shooter.player();
    let mut velocity = world.velocity_of(player);
    if length_squared(&velocity) < STILL_PLAYER_SPEED_SQUARED {
        let source = world.player_position_of(player);
        subtract(&mut velocity, &world.actors().get(actor).position, &source);
        set_length(&mut velocity, STILL_PLAYER_KNOCK_SPEED);
        velocity.y += STILL_PLAYER_KNOCK_RISE;
    }
    velocity
}

/// A hit: the hit table's reward, damage and counter; nothing for a hit that does not count, or
/// for a harmless one of an actor on the first counter, where a damage is at least 1 otherwise.
/// The counter loses 100 over the damage, and a hit that shows sparks (and burns or freezes for
/// the eggs). When a counter is spent the reaction follows (with the reward of a beaten flyer);
/// the hit that beats the flyer plays its sound.
///
/// # Panics
///
/// Without an attacker (Q-5b1-14), for a damage of 0 on the second or third counter (the console
/// stops at the division), and for a counter outside 0 to 2 (the original writes beside the
/// counters).
#[doc(alias = "func_80801108_sucoasterfly")]
pub fn on_hit<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    marker: MarkerId,
    attacker: Option<MarkerId>,
    hit: HitMatch,
) {
    let actor = actor_of(world, marker);
    let reward = world.hit_reward(hit);
    let mut damage = world.hit_damage(hit);
    let counter = world.hit_health_counter(hit);
    let attacker = attacker.expect("a hit has an attacker");
    if !hit_counts(world, attacker, hit) {
        return;
    }
    if counter == 0 {
        if damage == 0 && world.framework().markers.get(attacker).packed.kind() != 0 {
            return;
        }
        damage = damage.max(1);
    }
    lower_health(world, actor, counter, 100 / damage);
    let beaten = counter == 2 && world.actors().get(actor).health[2] == 0;
    show_hit(world, actor, attacker, counter);
    match settle_counters(world, actor, counter) {
        Some(0) => on_touched::<W, S>(world, marker, attacker),
        Some(1) => {
            on_struck::<W, S>(world, marker, Some(attacker));
        }
        Some(2) => {
            if reward != 0 && world.drops_reward(actor) {
                drop_reward(world, actor, marker, reward);
            }
            on_shot::<W, S>(world, marker, Some(attacker));
        }
        _ => {}
    }
    if beaten {
        let sound = world.content().enemies.flyer.hit_sound;
        play_hit_sound(world, actor, sound);
    }
}

// ---- the states ----

/// Enters a state: its animation, then what the state starts with.
///
/// # Panics
///
/// Where a swoop begins, if the position does not fit an `i32` (the console stops there).
#[doc(alias = "func_808014AC_sucoasterfly")]
pub fn enter_state<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    let row = row_of::<W, S>(world, actor);
    let kind = kind_of::<W, S>(world, actor);
    let previous = state_of(world, actor);
    world.play_animation(actor, state);
    let factor = world.framework().respawns.delay_factor();
    match state {
        state::HOVER => {
            world.actors_mut().get_mut(actor).timer = f32::from(row.hover_seconds);
            part_mut::<W, S>(world, actor).target_speed = 0.0;
        }
        state::TURN => set_speeds::<W, S>(world, actor, 0.0, 0.0),
        state::PATROL => {
            world.actors_mut().get_mut(actor).timer = f32::from(row.patrol_seconds);
            let speed = world.next_int_in(kind.patrol_speed(), kind.chase_speed());
            part_mut::<W, S>(world, actor).target_speed = factor * speed as f32;
        }
        state::NOTICE => {
            let yaw = yaw_to_player(world.framework(), actor);
            world.actors_mut().get_mut(actor).target_yaw = yaw;
            set_speeds::<W, S>(world, actor, 0.0, factor * kind.patrol_speed() as f32);
        }
        state::WIND_UP => remember_position::<W, S>(world, actor),
        state::SWOOP => {
            if previous != state::WIND_UP {
                remember_position::<W, S>(world, actor);
            }
            aim_at_main_player(world, actor);
            let anchor = motion_of(world, actor).anchor;
            face_point(world, actor, &anchor);
            part_mut::<W, S>(world, actor)
                .flags
                .set_away_from_home(true);
            let speed = factor * kind.swoop_speed() as f32;
            set_speeds::<W, S>(world, actor, speed, speed);
        }
        state::PULL_UP => part_mut::<W, S>(world, actor).target_speed = 0.0,
        state::RETURN => {
            let point = return_point::<W, S>(world, actor);
            face_point(world, actor, &point);
            part_mut::<W, S>(world, actor)
                .flags
                .set_away_from_home(false);
            set_speeds::<W, S>(world, actor, 0.0, factor * kind.patrol_speed() as f32);
        }
        state::HOME_IN => {
            part_mut::<W, S>(world, actor).target_speed = factor * 1.2 * kind.chase_speed() as f32;
        }
        state::FALL => become_wreck::<W, S>(world, actor),
        state::DIE => {
            let position = world.actors().get(actor).position;
            let sound = world.content().enemies.flyer.crash_sound;
            world.play_one_shot(actor, &position, sound);
        }
        _ => {}
    }
}

/// Sets the speed and the speed the flyer goes for.
fn set_speeds<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    actor: ActorIndex,
    speed: f32,
    target_speed: f32,
) {
    motion_mut(world, actor).speed = speed;
    part_mut::<W, S>(world, actor).target_speed = target_speed;
}

/// Makes the yaw to a point the target yaw.
fn face_point<W: ActorWorld>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    let body = world.actors_mut().get_mut(actor);
    body.target_yaw = yaw_towards(body, point);
}

/// What a flyer that is shot down starts its fall with: no vertical speed, active everywhere, not
/// flying, not alert, no territory, not chasing, not blocking routes, not driven by an AI, its
/// eyes shut, not collidable, and its cry.
fn become_wreck<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    motion_mut(world, actor).vertical = 0.0;
    world.reset_activity_radius(actor, true);
    set_flying(world, actor, false);
    set_alert(world, actor, false);
    let body = world.actors_mut().get_mut(actor);
    body.territory.set_territory_volume(-1);
    body.territory.set_territory_group(-1);
    body.lifecycle.set_chases(false);
    body.lifecycle.set_blocks_routes(false);
    body.collision_filter &= !AI_DRIVEN;
    body.behaviour.set_draw_mode(2);
    set_collidable(world, actor, false);
    play_cue::<W, S>(world, actor, FlyerCue::Cry);
}

/// The frame of the flyer's state; nothing for a state that is not the library's.
fn update_state<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        state::HOVER => update_hover::<W, S>(world, actor),
        state::TURN => {
            play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
            turn(world, actor, TURN_STEP);
            if world.actors().get(actor).facing_target(6.0) {
                enter_state::<W, S>(world, actor, state::PATROL);
            }
        }
        state::PATROL => update_patrol::<W, S>(world, actor),
        state::NOTICE => update_notice::<W, S>(world, actor),
        state::WIND_UP => update_wind_up::<W, S>(world, actor),
        state::SWOOP => update_swoop::<W, S>(world, actor),
        state::PULL_UP => update_pull_up::<W, S>(world, actor),
        state::RETURN => update_return::<W, S>(world, actor),
        state::HOME_IN => update_home_in::<W, S>(world, actor),
        state::FLINCH => update_flinch::<W, S>(world, actor),
        state::FALL => update_fall::<W, S>(world, actor),
        state::DIE => update_die::<W, S>(world, actor),
        state::DEAD | state::VANISH | state::LEAVE | state::AWAY => hold_gaze(world, actor),
        _ => {}
    }
}

/// HOVER: driven, a moved stick flies the flyer off, and the button attacks. Else the flyer looks
/// for the player, patrols again some time after its timer ran out, and turns now and then.
fn update_hover<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
    if driven(world, actor) {
        if stick_heading(world, actor) > FLY_OFF_DEFLECTION {
            enter_state::<W, S>(world, actor, state::PATROL);
        }
        attack_on_button::<W, S>(world, actor);
    } else {
        if wants_a_change::<W, S>(world, actor) {
            enter_state::<W, S>(world, actor, state::PATROL);
        }
        world.turn_randomly(actor, 0x3F, 0, 0.3, 20.0, 40.0);
    }
    turn(world, actor, TURN_STEP);
    cruise::<W, S>(world, actor);
}

/// PATROL: driven, the flyer turns by the stick, hovers when it rests, and the button attacks.
/// Else the flyer steers along its way, looks for the player, and hovers some time after its
/// timer ran out.
fn update_patrol<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
    if driven(world, actor) {
        let strength = stick_heading(world, actor);
        turn(world, actor, TURN_STEP);
        if strength == 0.0 {
            enter_state::<W, S>(world, actor, state::HOVER);
        }
        attack_on_button::<W, S>(world, actor);
    } else {
        if world.is_turn_frame(actor) {
            steer_step::<W, S>(world, actor);
        }
        if wants_a_change::<W, S>(world, actor) {
            enter_state::<W, S>(world, actor, state::HOVER);
        }
        turn_on_way::<W, S>(world, actor, TURN_STEP);
    }
    cruise::<W, S>(world, actor);
}

/// NOTICE: turns to the player; attacks when it faces the player, unless the player is lost. A
/// driven flyer hovers at once.
fn update_notice<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
    follow_player::<W, S>(world, actor);
    if driven(world, actor) {
        enter_state::<W, S>(world, actor, state::HOVER);
    } else if !target_lost::<W, S>(world, actor) && world.actors().get(actor).facing_target(20.0) {
        attack::<W, S>(world, actor);
    }
}

/// WIND_UP: turns to the player, and swoops at the end of the animation unless the player is
/// lost.
fn update_wind_up<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    play_cue_on_time::<W, S>(world, actor, FlyerCue::WindUp);
    follow_player::<W, S>(world, actor);
    if !target_lost::<W, S>(world, actor) && world.is_stopped(actor) {
        enter_state::<W, S>(world, actor, state::SWOOP);
    }
}

/// SWOOP: aims at the main player until it is near, and flies straight at the point it aimed at
/// (driven, by the stick within [`SWOOP_STEER_LIMIT`]). An obstacle turns it back; past the point
/// it pulls up.
fn update_swoop<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let main = world.main_player();
    let mut target = Vec3::ZERO;
    let reach = world.add_aim_offset(main, &mut target);
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
    let position = world.actors().get(actor).position;
    if !spheres_overlap(&position, SWOOP_REACH, &target, reach) {
        aim_at_main_player(world, actor);
    }
    if driven(world, actor) {
        if world.steer_by_stick(actor) > 0.0 {
            let body = world.actors_mut().get_mut(actor);
            let yaw = body.rotation.y;
            let off = signed_angle_difference(body.target_yaw, yaw);
            if off < -SWOOP_STEER_LIMIT {
                body.target_yaw = yaw - SWOOP_STEER_LIMIT;
            } else if off > SWOOP_STEER_LIMIT {
                body.target_yaw = yaw + SWOOP_STEER_LIMIT;
            }
        }
    } else {
        let anchor = motion_of(world, actor).anchor;
        face_point(world, actor, &anchor);
    }
    turn(world, actor, FAST_TURN_STEP);
    if target_lost::<W, S>(world, actor) {
        return;
    }
    let steps = swoop_steps(world, actor);
    adjust_speed::<W, S>(world, actor);
    let body = world.actors().get(actor);
    let (position, yaw) = (body.position, body.rotation.y);
    let motion = motion_mut(world, actor);
    let mut way = Vec3::ZERO;
    subtract(&mut way, &motion.anchor, &position);
    set_length(&mut way, motion.speed);
    set_xz_direction_keep_y(&mut motion.velocity, yaw, length_xz(&way));
    motion.velocity.y = way.y;
    if blocked(move_by(world, actor, steps)) {
        enter_state::<W, S>(world, actor, state::RETURN);
        return;
    }
    let body = world.actors().get(actor);
    let towards = yaw_towards(body, &motion_of(world, actor).anchor);
    if !is_angle_within(body.rotation.y, towards, SWOOP_PASSED) {
        enter_state::<W, S>(world, actor, state::PULL_UP);
    }
}

/// PULL_UP: slows down along the swoop's line; an obstacle or a dead stop turns the flyer back.
/// Slow enough, an alert flyer patrols and another returns.
fn update_pull_up<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let steps = swoop_steps(world, actor);
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
    turn(world, actor, TURN_STEP);
    adjust_speed::<W, S>(world, actor);
    let motion = motion_mut(world, actor);
    if motion.speed > PULLED_UP_SPEED {
        set_length(&mut motion.velocity, motion.speed);
        if blocked(move_by(world, actor, steps)) || motion_of(world, actor).speed == 0.0 {
            enter_state::<W, S>(world, actor, state::RETURN);
        }
    } else if world.actors().get(actor).lifecycle.lifecycle_bit_24() {
        enter_state::<W, S>(world, actor, state::PATROL);
    } else {
        enter_state::<W, S>(world, actor, state::RETURN);
    }
}

/// RETURN: steers to where the swoop began; once it faces the point or is there, the flyer flies
/// straight.
fn update_return<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let arrival = arrival_distance::<W, S>(world, actor);
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
    let point = return_point::<W, S>(world, actor);
    if world.is_turn_frame(actor) {
        face_point(world, actor, &point);
        steer_step::<W, S>(world, actor);
    }
    turn_on_way::<W, S>(world, actor, TURN_STEP);
    cruise::<W, S>(world, actor);
    let point = return_point::<W, S>(world, actor);
    let body = world.actors().get(actor);
    if body.facing_target(6.0) || distance_squared(&body.position, &point) < arrival * arrival {
        enter_state::<W, S>(world, actor, state::HOME_IN);
    }
}

/// HOME_IN: flies straight to where the swoop began; there the flyer is alert and patrols.
fn update_home_in<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let arrival = arrival_distance::<W, S>(world, actor);
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Flap);
    turn(world, actor, TURN_STEP);
    let point = return_point::<W, S>(world, actor);
    let position = world.actors().get(actor).position;
    if distance_squared(&position, &point) < arrival * arrival {
        set_alert(world, actor, true);
        enter_state::<W, S>(world, actor, state::PATROL);
    } else {
        adjust_speed::<W, S>(world, actor);
        let motion = motion_mut(world, actor);
        subtract(&mut motion.velocity, &point, &position);
        set_length(&mut motion.velocity, motion.speed);
        move_by(world, actor, HOME_IN_STEPS);
    }
}

/// FLINCH: after its animation the flyer returns if a swoop took it away, else it patrols.
fn update_flinch<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Cry);
    if world.is_stopped(actor) {
        let next = if part::<W, S>(world, actor).flags.away_from_home() {
            state::RETURN
        } else {
            state::PATROL
        };
        enter_state::<W, S>(world, actor, next);
        world.set_playback_type(actor, PlaybackType::Loop);
    }
}

/// FALL: falls with gravity, up to a top speed, until it lands or hits a wall.
fn update_fall<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    hold_gaze(world, actor);
    let motion = motion_mut(world, actor);
    motion.vertical += delta * FALL_GRAVITY;
    motion.velocity.y += delta * motion.vertical;
    if motion.velocity.y < FALL_SPEED {
        motion.velocity.y = FALL_SPEED;
    }
    let moved = move_by(world, actor, FALL_STEPS);
    if moved.0 & (MoveResult::LANDED.0 | MoveResult::HIT_WALL.0) != 0 {
        enter_state::<W, S>(world, actor, state::DIE);
    }
}

/// DIE: after its animation the flyer vanishes for its respawn, or fades out for good.
fn update_die<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    play_cue_on_time::<W, S>(world, actor, FlyerCue::Death);
    if world.is_stopped(actor) {
        world.reset_activity_radius(actor, false);
        if !world.set_respawn_state(actor, RespawnState::VANISHING) {
            enter_state::<W, S>(world, actor, state::DEAD);
            world
                .actors_mut()
                .get_mut(actor)
                .start_fade_out_and_delete();
        }
    }
}

/// Banks the flyer into the turn it made in this frame.
fn bank_into_turn<W: ActorWorld>(world: &mut W, actor: ActorIndex, previous_yaw: f32, delta: f32) {
    let body = world.actors_mut().get_mut(actor);
    let turned = signed_angle_difference(previous_yaw, body.rotation.y);
    let per_second = 1.0 / delta;
    let bank = remap_clamped(
        turned * per_second,
        -FULL_BANK_TURN,
        FULL_BANK_TURN,
        -FULL_BANK,
        FULL_BANK,
    );
    body.rotation.z = turn_towards_damped(
        body.rotation.z,
        bank,
        TURN_FACTOR,
        TURN_DEAD_ZONE * delta,
        BANK_STEP * delta,
    );
}

// ---- the flight ----

/// The stick's strength; its heading becomes the target yaw, and the flyer's own yaw while the
/// stick rests.
fn stick_heading<W: FlyerWorld>(world: &mut W, actor: ActorIndex) -> f32 {
    let mut yaw = world.actors().get(actor).target_yaw;
    let options = StickYawOptions(StickYawOptions::HEADING.0 | StickYawOptions::OWN_YAW_AT_REST.0);
    let strength = world.stick_strength_or_yaw(actor, &mut yaw, options);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    strength
}

/// Turns towards the target yaw.
fn turn<W: FlyerWorld>(world: &mut W, actor: ActorIndex, max_step: f32) {
    world.turn_yaw(actor, TURN_FACTOR, TURN_DEAD_ZONE, max_step);
}

/// A steering step from the yaw to the target yaw.
fn steer_step<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let distance = world.framework().respawns.delay_factor() * STEER_DISTANCE;
    let body = world.actors().get(actor);
    let headings = Headings {
        wanted: body.rotation.y,
        goal: body.target_yaw,
    };
    let mut result = part::<W, S>(world, actor).steer;
    world.steer(
        actor,
        &mut result,
        headings,
        distance,
        FLIGHT_STEERING,
        None,
    );
    let flyer = part_mut::<W, S>(world, actor);
    flyer.steer = result;
    flyer.block = result.block.0 as u8;
}

/// Turns as the last steering step found the way.
fn turn_on_way<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex, max_step: f32) {
    let flyer = *part::<W, S>(world, actor);
    world.turn_after_step(
        actor,
        &flyer.steer.obstacle_position,
        SteerBlock(u16::from(flyer.block)),
        TURN_FACTOR,
        TURN_DEAD_ZONE,
        max_step,
    );
}

/// The flight of a flyer that is after the player: steers to the player on its turn frames, turns
/// fast and cruises.
fn follow_player<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    if world.is_turn_frame(actor) {
        let yaw = yaw_to_player(world.framework(), actor);
        world.actors_mut().get_mut(actor).target_yaw = yaw;
        steer_step::<W, S>(world, actor);
    }
    turn_on_way::<W, S>(world, actor, FAST_TURN_STEP);
    cruise::<W, S>(world, actor);
}

/// The distance at which the flyer has arrived: ten frames at the target speed.
fn arrival_distance<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> f32 {
    world.frame_delta() * (10.0 * part::<W, S>(world, actor).target_speed)
}

/// The move of the swoop and the pull-up.
fn swoop_steps<W: ActorWorld>(world: &W, actor: ActorIndex) -> MoveSteps {
    if driven(world, actor) {
        DRIVEN_SWOOP_STEPS
    } else {
        SWOOP_STEPS
    }
}

/// Moves the flyer by its motion.
fn move_by<W: FlyerWorld>(world: &mut W, actor: ActorIndex, steps: MoveSteps) -> MoveResult {
    let mut motion = motion_of(world, actor);
    let moved = world.move_actor(actor, &mut motion, steps);
    *motion_mut(world, actor) = motion;
    moved
}

/// Whether a move met a wall or the end of the route.
fn blocked(moved: MoveResult) -> bool {
    moved.0 & (MoveResult::ROUTE_BLOCKED.0 | MoveResult::HIT_WALL.0) != 0
}

/// The speed towards the target speed.
#[doc(alias = "func_8080181C_sucoasterfly")]
pub fn adjust_speed<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    approach_target_speed::<W, S>(world, actor, 1.0);
}

/// The speed towards the target speed; driven, towards its share by the stick's strength.
#[doc(alias = "func_808018BC_sucoasterfly")]
pub fn adjust_speed_by_stick<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let strength = if driven(world, actor) {
        // Without an option the yaw is not written.
        world.stick_strength_or_yaw(actor, &mut 0.0, StickYawOptions(0))
    } else {
        1.0
    };
    approach_target_speed::<W, S>(world, actor, strength);
}

/// The speed towards a share of the target speed: by a tenth of the target speed, or of the speed
/// (at least 10) while that is higher, times the respawn's delay factor.
fn approach_target_speed<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    actor: ActorIndex,
    share: f32,
) {
    let target = part::<W, S>(world, actor).target_speed;
    let factor = world.framework().respawns.delay_factor();
    let motion = motion_mut(world, actor);
    let base = if target < motion.speed {
        max_f32(motion.speed, 10.0)
    } else {
        target
    };
    motion.speed = approach(motion.speed, target * share, factor * (base * 0.1));
}

/// The flight along the yaw at the cruise height; an obstacle turns an undriven flyer round.
#[doc(alias = "func_808019A0_sucoasterfly")]
pub fn cruise<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let height = cruise_height::<W, S>(world, actor);
    let steps = if driven(world, actor) {
        DRIVEN_CRUISE_STEPS
    } else {
        CRUISE_STEPS
    };
    adjust_speed_by_stick::<W, S>(world, actor);
    let body = world.actors().get(actor);
    let (yaw, climb) = (body.rotation.y, height - body.position.y);
    let motion = motion_mut(world, actor);
    set_xz_direction(&mut motion.velocity, yaw, motion.speed);
    motion.velocity.y = clamp_f32(climb, -CRUISE_CLIMB, CRUISE_CLIMB);
    if blocked(move_by(world, actor, steps)) && !driven(world, actor) {
        let body = world.actors_mut().get_mut(actor);
        body.set_target_yaw(body.rotation.y + 180.0);
        enter_state::<W, S>(world, actor, state::TURN);
    }
}

/// The height the flyer cruises at: driven, above the main player's head. Else its clearance
/// above the floor (of its floor record, or of the map below it), as long as that point is in its
/// territory; else the height it has.
#[doc(alias = "func_80801E5C_sucoasterfly")]
pub fn cruise_height<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> f32 {
    if driven(world, actor) {
        return world.main_player_anchor(AnchorId::HEAD).y + DRIVEN_HEIGHT;
    }
    let clearance = f32::from(part::<W, S>(world, actor).clearance);
    let framework = world.framework();
    let floor = if framework.floors.has_valid(framework.actors.get(actor)) {
        Some(floor_height(framework, actor))
    } else {
        floor_below(world, actor, FLOOR_RAY_ABOVE, clearance + FLOOR_REACH)
    };
    let body = world.actors().get(actor);
    let (position, territory) = (body.position, body.territory);
    if let Some(floor) = floor {
        let point = Vec3::new(position.x, floor + clearance, position.z);
        let (group, volume) = (territory.territory_group(), territory.territory_volume());
        if world.territory_volume_at(&point, group, volume) != -1 {
            return point.y;
        }
    }
    position.y
}

/// The height of the map's floor on the vertical from `above` over the actor to `below` under it.
#[doc(alias = "func_80801FE4_sucoasterfly")]
pub fn floor_below<W: FlyerWorld>(
    world: &mut W,
    actor: ActorIndex,
    above: f32,
    below: f32,
) -> Option<f32> {
    let body = world.actors().get(actor);
    let skip = SurfaceFlags(body.collision_filter);
    let (mut from, mut to) = (body.position, body.position);
    from.y += above;
    to.y -= below;
    let mut normal = Vec3::ZERO;
    world
        .map_segment_hit(&from, &mut to, &mut normal, skip)
        .map(|_| to.y)
}

// ---- the senses and the attack ----

/// Aims the swoop at the main player.
#[doc(alias = "func_80801A80_sucoasterfly")]
pub fn aim_at_main_player<W: FlyerWorld>(world: &mut W, actor: ActorIndex) {
    let main = world.main_player();
    let mut anchor = motion_of(world, actor).anchor;
    world.add_aim_offset(main, &mut anchor);
    motion_mut(world, actor).anchor = anchor;
}

/// Whether a flyer that is not driven changes between hovering and patrol: not when it found the
/// player, and by chance once its timer ran out.
fn wants_a_change<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> bool {
    !look_for_target::<W, S>(world, actor)
        && world.actors().get(actor).timer <= 0.0
        && world.chance(CHANGE_CHANCE)
}

/// Whether the flyer is after the player: a driven one that chases always is; another looks on
/// its turn frames for a player near it in its territory it may chase, and turns to the player.
#[doc(alias = "func_80801AB0_sucoasterfly")]
pub fn look_for_target<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> bool {
    let framework = world.framework();
    let body = framework.actors.get(actor);
    if !body.lifecycle.chases() {
        return false;
    }
    if body.lifecycle.player_driven() {
        return true;
    }
    if framework.respawns.in_cycle(body) || body.presentation.bounces() {
        return false;
    }
    let found = world.is_turn_frame(actor)
        && {
            let framework = world.framework();
            let position = &framework.actors.get(actor).position;
            framework
                .player_sense
                .noticeable_player_within(position, NOTICE_RADIUS)
        }
        && world.player_in_territory(actor)
        && world.may_chase(actor);
    if found {
        enter_state::<W, S>(world, actor, state::NOTICE);
    }
    found
}

/// Whether the player is lost: out of the territory, or not to be chased. A flyer that lost the
/// player pulls up from its swoop, or hovers. A driven one never loses the player.
#[doc(alias = "func_80801B90_sucoasterfly")]
pub fn target_lost<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> bool {
    if driven(world, actor) {
        return false;
    }
    let lost = !world.player_in_territory(actor) || !world.may_chase(actor);
    if lost {
        let next = if part::<W, S>(world, actor).flags.away_from_home() {
            state::PULL_UP
        } else {
            state::HOVER
        };
        enter_state::<W, S>(world, actor, next);
    }
    lost
}

/// Attacks: winds up first if the kind has the animation, else swoops at once.
fn attack<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let next = if world.has_animation_entry(actor, state::WIND_UP) {
        state::WIND_UP
    } else {
        state::SWOOP
    };
    enter_state::<W, S>(world, actor, next);
}

/// Attacks when the button was just pressed and the driven flyer faces the player; whether it
/// did.
#[doc(alias = "func_80801DD0_sucoasterfly")]
pub fn attack_on_button<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) -> bool {
    let yaw = world.actors().get(actor).rotation.y;
    let towards = yaw_to_player(world.framework(), actor);
    let attacks =
        is_angle_within(yaw, towards, 20.0) && world.button_frames(actor, ATTACK_BUTTON) == 1;
    if attacks {
        attack::<W, S>(world, actor);
    }
    attacks
}

// ---- the sounds and the expression ----

/// Plays a cue when the animation passes the cue's time; nothing for a cue the kind has no sound
/// for.
#[doc(alias = "func_80801C44_sucoasterfly")]
pub fn play_cue_on_time<W: FlyerWorld, S: FlyerHost>(
    world: &mut W,
    actor: ActorIndex,
    cue: FlyerCue,
) {
    let sound = *row_of::<W, S>(world, actor).cue(cue);
    if sound.sound != 0 && world.has_passed(actor, f32::from(sound.time) * FIXED_POINT) {
        play_cue::<W, S>(world, actor, cue);
    }
}

/// Plays a cue with its pitch varied a little, unless the player (or the camera) is too far;
/// nothing for a cue the kind has no sound for.
#[doc(alias = "func_80801CD0_sucoasterfly")]
pub fn play_cue<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex, cue: FlyerCue) {
    let sound = *row_of::<W, S>(world, actor).cue(cue);
    if sound.sound == 0 {
        return;
    }
    let listener = world.player_or_camera_position_in_play();
    let position = world.actors().get(actor).position;
    if distance_squared(&listener, &position) >= CUE_RANGE_SQUARED {
        return;
    }
    let pitch = world.next_float_in(-0.05, 0.05) + f32::from(sound.pitch) * FIXED_POINT;
    world.set_default_pitch(pitch);
    world.set_default_sound(i32::from(sound.sound) as u32);
    world.set_default_volume(i32::from(sound.volume));
    let script = world.content().enemies.flyer.cue_sound;
    world.play_one_shot(actor, &position, script);
}

/// Makes the kind's expression, unless the actor has one or the model has no overrides.
#[doc(alias = "func_80802080_sucoasterfly")]
pub fn acquire_expression<W: FlyerWorld, S: FlyerHost>(world: &mut W, actor: ActorIndex) {
    let model = row_of::<W, S>(world, actor).expression_model;
    if world
        .actors()
        .get(actor)
        .local_data(EXPRESSION_SLOT)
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

#[cfg(test)]
mod tests;
