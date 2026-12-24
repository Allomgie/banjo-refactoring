//! The Eyeballus Jiggium plants of Cloud Cuckooland (`overlays/ch/fantasy/eyeball.c`, overlay
//! `chfantasyeyeball`, 20 functions): a plant sleeps until a player flies near, opens, follows the
//! player with its eye and spits a [`seed`] now and then. Struck, it wilts and bursts.
//!
//! One plant holds a jiggy, which it carries on its eye. When it is struck the camera watches, and
//! the plant hands the jiggy and the camera over to another one that is alive; the last plant
//! leaves the jiggy to the player.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfantasyeyeball_entrypoint_0` | [`info`] |
//! | `func_80800000_chfantasyeyeball` | [`first_update`] |
//! | `func_808000D8_chfantasyeyeball` | [`update`] |
//! | `func_80800950_chfantasyeyeball` | [`set_state`] |
//! | `func_80800B68_chfantasyeyeball` | [`on_message`] |
//! | `func_80800F78_chfantasyeyeball` | [`hand_over`] |
//! | `func_80800FEC_chfantasyeyeball` | [`find_successor`] |
//! | `func_808010B0_chfantasyeyeball` | [`pick_view`] |
//! | `func_808011D0_chfantasyeyeball` | [`view_camera`] |
//! | `func_80801290_chfantasyeyeball` | [`hold_camera`] |
//! | `func_80801314_chfantasyeyeball` | [`release_camera`] |
//! | `func_80801378_chfantasyeyeball` | [`carry_jiggy`] |
//! | `func_808013F8_chfantasyeyeball` | [`turn_eye`] |
//! | `func_808016B4_chfantasyeyeball` | [`spit_cooldown`] |
//! | `func_80801740_chfantasyeyeball` | [`eye_point`] |
//! | `func_808017B4_chfantasyeyeball` | [`in_spit_range`] |
//!
//! The actor's flag `kind_latch` says that the plant holds the jiggy, `kind_latch_2` that it holds
//! the camera; its placement value is its variant. Its timer is the camera's time, its target yaw
//! and pitch are the eye's.
//!
//! - **\[D\] The services are one narrow trait**, [`EyeballPlantServices`], for the plant and its
//!   seed; the lobbed shot's are [`LobServices`]. Everything else is called directly.
//! - **\[D\] [`hold_camera`] takes no time.** The original's second parameter is read nowhere: the
//!   camera's time is always [`CAMERA_TIME`].
//! - **\[G\] A jiggy that is not there panics** where the original writes through NULL: when it is
//!   faded, and when the last plant leaves it to the player.
//! - **\[G\] A seed or a jiggy that cannot be made panics** (the original writes through NULL).
//! - **Standard slots of the descriptors left `None`:** the alternative update (`func_80105834`),
//!   the draw (`func_801018A4`), the handlers (`func_80108ED0`) and the spawn (`func_80107C2C`),
//!   for the plant and the seed.

pub mod seed;

use super::gargoyle::lob::{self, LobArc, LobServices};
use crate::interactables::kind_data;
use crate::kind::{
    ActorInfo, KindBlock, KindDataRef, KindEntry, KindState, block, block_mut, local, local_mut,
};
use crate::state::ContentWorld;
use bt_core::math::angle::{pitch_and_yaw_between_points, turn_towards_damped};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::spatial::look_rotation;
use bt_core::math::trig::{normalize_degrees, sin_degrees};
use bt_core::math::vec3::{Vec3, add_assign, set_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::actors_of_id;
use bt_game_core::actors::framework::kit::link::TrackedActor;
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::player_sense::distance_to_player;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{
    ActorWorld, BoneOverridesRef, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::player::{ControlLock, InterruptId, InterruptReply, PlayerSlot};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::controller::ControllerMode;
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::model::bone_overrides::OverrideKind;
use bt_render::particles::manager::EmitterId;
use seed::SEED;

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;

/// The overlay `chfantasyeyeball`'s place in the overlay table.
const OVERLAY: u16 = 608;
/// The descriptor of the plant (`D_80801F28_chfantasyeyeball`).
pub const EYEBALL_PLANT_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_1F28);
/// The plant's actor id.
pub const EYEBALL_PLANT: ActorId = ActorId(0x482);

/// The plant's states, which are also the animations it plays. A plant that is struck goes through
/// the states from `WILT` on when it was closed, through those from `WILT_AWAKE` on when open.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    pub const SLEEP: AnimationIndex = AnimationIndex(1);
    pub const WAKE: AnimationIndex = AnimationIndex(2);
    pub const WATCH: AnimationIndex = AnimationIndex(3);
    pub const CLOSE: AnimationIndex = AnimationIndex(4);
    pub const SPIT: AnimationIndex = AnimationIndex(5);
    /// The jiggy appears on the plant's eye.
    pub const TAKE_OVER: AnimationIndex = AnimationIndex(6);
    pub const WILT: AnimationIndex = AnimationIndex(7);
    /// The jiggy vanishes from the plant's eye.
    pub const HAND_OVER: AnimationIndex = AnimationIndex(8);
    pub const DEAD: AnimationIndex = AnimationIndex(9);
    pub const WILT_AWAKE: AnimationIndex = AnimationIndex(10);
    pub const HAND_OVER_AWAKE: AnimationIndex = AnimationIndex(11);
    pub const DEAD_AWAKE: AnimationIndex = AnimationIndex(12);
}
use state::{
    CLOSE, DEAD, DEAD_AWAKE, HAND_OVER, HAND_OVER_AWAKE, SLEEP, SPIT, TAKE_OVER, WAKE, WATCH, WILT,
    WILT_AWAKE,
};

/// The jiggy of the plants, and the variant of the plant that holds it at first.
const JIGGY: CollectibleRef = CollectibleRef {
    index: 0x4C,
    category: CollectibleCategory::JIGGIES,
};
const HOLDER_VARIANT: u32 = 50;
const JIGGY_SPAWN_MODE: u32 = 3;
/// How far below the eye the jiggy hangs.
const JIGGY_DROP: f32 = 48.0;

/// Set once the player has seen the camera's tour of the first plant.
const INTRO_SEEN: GameFlag = GameFlag(0x6EC);
/// The plants' dialogs, each with the flag that it has been said: the first plant opens, the first
/// holder is struck, the last plant dies.
const GREETING: (GameFlag, u32) = (GameFlag(0x6D4), 0x141A);
const FIRST_WILT: (GameFlag, u32) = (GameFlag(0x6D5), 0x141B);
const LAST_WORDS: (GameFlag, u32) = (GameFlag(0x6BD), 0x141C);
const DIALOG_OPTIONS: u32 = 0xF;
const DIALOG_ARGUMENT: i16 = 0x22;

/// The distance within which a plant opens, and those between which it spits.
const SIGHT_DISTANCE: i32 = 5000;
const NEAR: f32 = 500.0;
const FAR: f32 = 5000.0;
/// Where in the animation the seed leaves the eye, and the bounds of the sound's pitch.
const SPIT_MARK: f32 = 0.55;
const SPIT_PITCH_MIN: f32 = 1.15;
const SPIT_PITCH_MAX: f32 = 1.25;
/// The arc of the seed, and how far above the player's feet it aims.
const SEED_LOB: LobArc = LobArc {
    speed: 1200.0,
    near: NEAR,
    far: FAR,
    low: 100.0,
    high: 600.0,
};
const AIM_HEIGHT: f32 = 40.0;
/// The seconds between two shots for each plant alive, and how many plants count at most.
const REST_PER_PLANT: f32 = 0.5;
const COUNTED_PLANTS: usize = 10;
/// How many plants the search for the next holder looks at, and the variant from which on a plant
/// is none.
const SEARCHED_PLANTS: usize = 15;
const NO_VARIANT: u32 = 255;

/// The seconds the camera holds, and the seconds a plant or a jiggy fades.
pub const CAMERA_TIME: f32 = 2.708;
const FADE_TIME: f32 = 1.5;
/// The camera's distance at the end of its way, and how much farther it starts.
const VIEW_DISTANCE: f32 = 2000.0;
const VIEW_APPROACH: f32 = 500.0;
/// The camera's elevation is random between the lowest and so much more; its yaw is random too,
/// and moves on by the step until the map does not hide the plant.
const LOWEST_ELEVATION: f32 = 20.0;
const ELEVATION_RANGE: f32 = 20.0;
const YAW_STEP: f32 = 30.0;

/// The height of the eye, and the size of the sphere the plant keeps clear, for a scale of 1.
const EYE_HEIGHT: f32 = 224.0;
const CLEAR_OFFSET: f32 = 456.0;
const CLEAR_RADIUS: f32 = 224.0;
const CLEARED: KeepOutMask =
    KeepOutMask(KeepOutMask::PLAYERS.0 | KeepOutMask::CAMERA.0 | KeepOutMask::EGGS.0);
/// The share of the model's radius the players are pushed out of.
const BODY_RADIUS: f32 = 0.75;
/// The point of the model the eye is at.
const EYE_POINT: i32 = 4;
/// The bones the eye turns by, up and down and to the sides, and the room for overrides.
const PITCH_BONE: u8 = 0x2C;
const YAW_BONE: u8 = 1;
const EYE_OVERRIDES: u32 = 3;
/// A player below the eye by a pitch between these two counts as this far below.
const BELOW_MIN: f32 = 180.0;
const BELOW_MAX: f32 = 310.0;
const BELOW_PITCH: f32 = 320.0;
/// The eye's pitch looking straight ahead, of a closed and of an open plant.
const CLOSED_PITCH: f32 = 80.0;
const OPEN_PITCH: f32 = 45.0;
/// The eye's turn: the share of the way, and the dead zone and the largest step per second.
const EYE_TURN: f32 = 0.75;
const EYE_DEAD_ZONE: f32 = 2.0;
const EYE_SPEED: f32 = 90.0;
/// The seconds a plant wobbles after a shot, how far, and how fast along each axis.
const WOBBLE_TIME: f32 = 2.0;
const WOBBLE_SIZE: f32 = 0.25;
const WOBBLE_RATES: [f32; 3] = [1800.0, 2520.0, 1080.0];

/// The sounds, packed, and the distances they are heard at, packed.
const RUSTLE_SOUND: i32 = 0x8CBB_5C1E_u32 as i32;
const OPEN_SOUND: i32 = 0x7FFB_5C1D;
const SPIT_SOUND: u32 = 0x001B_5E3D;
const WILT_SOUND: i32 = 0xB31B_5DB8_u32 as i32;
const BURST_SOUND: i32 = 0xBFDB_5C13_u32 as i32;
const FAR_DISTANCES: i32 = 0x1B58_01F4;
const SHOT_SOUND: i32 = 0x3FEF_A49D;
const NEAR_DISTANCES: i32 = 0x04B0_00FA;
const HAND_OVER_SOUND: u32 = 0x4CBB_5CEE;
const TAKE_OVER_SOUND: u32 = 0x4CBB_5CED;
/// The place of the pitch in a packed sound, and the pitch 1.
const PITCH_SHIFT: u32 = 21;
const PITCH_ONE: f32 = 1023.0;
/// The jingles: a plant is struck, and the last one is gone.
const STRUCK_TRACK: i32 = 0xE;
const DEFEATED_TRACK: i32 = 0x18;

/// Where in the animation a struck plant bursts, and the particles: an emitter for each asset from
/// the first on.
const BURST_MARK: f32 = 0.35;
const BURST_SCALE: f32 = 3.0;
const DEBRIS_ASSETS: u16 = 8;
const FIRST_DEBRIS_ASSET: u16 = 0x9DF;
const DEBRIS_COUNT: i32 = 3;
/// What the pieces of an exploded skeleton show, and the set of their bounce sounds.
const PIECES_SECTION: (i32, i32) = (3, 2);
const PIECES_SOUND_SET: i32 = 6;
/// The part of the model that shows one of its variants, and the variant.
const DRAWN_PART: (i32, i32) = (3, 1);
/// How many rows the list of ice chunks has.
const ICE_CHUNKS_REPLY: i32 = 7;

/// The arguments of the messages the plant queues for itself: make the jiggy, a seed, the seed
/// that bursts.
const MAKE_JIGGY: u32 = 0;
const SPIT_SEED: u32 = 1;
const BURST_SEED: u32 = 2;

/// Where the camera looks at a plant from: the angles of its place seen from the plant.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewAngles {
    pub pitch: f32,
    pub yaw: f32,
}

/// The plant's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EyeballLocal {
    /// The camera's view while the plant takes the jiggy over (words 0 and 1).
    pub takeover: ViewAngles,
    /// The camera's view otherwise (words 2 and 4).
    pub intro: ViewAngles,
    /// The seconds to the next seed (word 3).
    pub spit_cooldown: f32,
    /// The seconds the dead plant is still seen (word 5).
    pub fade_timer: f32,
    /// The seconds the plant still wobbles (word 6).
    pub wobble_timer: f32,
    /// The plant that gets the jiggy when this one is dead (word 7).
    pub successor: Option<MarkerId>,
}

impl KindState for EyeballLocal {}

/// The plant's data block 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JiggyLink {
    /// The jiggy on the plant's eye.
    pub jiggy: TrackedActor,
}

impl KindState for JiggyLink {}

/// The ROM content of the plant and its seed.
#[derive(Clone, Debug, PartialEq)]
pub struct EyeballPlantData {
    /// `D_80801E98_chfantasyeyeball`: the reply to the request for the ice chunks.
    pub ice_chunks: IceChunksRef,
    /// `D_80801EEC_chfantasyeyeball`: the bits of a struck plant.
    pub burst_script: ParticleScriptRef,
    /// `D_80801F70_chfantasyeyeball`: the seed's trail.
    pub trail_script: ParticleScriptRef,
    /// `D_80801FB0_chfantasyeyeball`: the sound of a flying seed.
    pub hum: SoundScriptRef,
    /// `D_80801FC0_chfantasyeyeball`: the bits of a seed.
    pub debris_script: ParticleScriptRef,
}

impl Default for EyeballPlantData {
    fn default() -> Self {
        EyeballPlantData {
            ice_chunks: IceChunksRef { list: 0, count: 0 },
            burst_script: ParticleScriptRef::default(),
            trail_script: ParticleScriptRef::default(),
            hum: SoundScriptRef::default(),
            debris_script: ParticleScriptRef::default(),
        }
    }
}

/// What the plant and its seed reach of the rest of the game besides the lobbed shot's services:
/// one method per callee that leaves the content, with the port item and its bound.
pub trait EyeballPlantServices: LobServices {
    /// The frame's time, which the timers and the flight read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_800DC0C0`: a random number from 0 up to 1 (`Rng::next_unit`; bound `EngineWorld`).
    fn next_unit(&mut self) -> f32;
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC128`: a random integer from the first bound up to, not including, the second
    /// (`Rng::next_int_in`; bound `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time in this frame
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80102424`: plays an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_800F5A00`: where a player is (`PlayerWorld::player_position_of`; bound `PlayerWorld`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F6720`: whether the player flies (`player::api::state::in_first_person_family`;
    /// bound `PlayersState`).
    fn in_first_person_family(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7B9C`: sends a player an interrupt (`player::state_machine::send_interrupt`;
    /// bound `PlayersState + StateTableWorld`).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F82D4`: locks or frees a player's controls (`Player::set_control_lock`; bound
    /// `PlayersState`).
    fn set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock);
    /// `func_800A50B0`: the mode of the main camera's controller
    /// (`camera::facades::set_main_camera_mode`; bound `CameraState + CameraWorld + PlayerWorld +
    /// StateMachineWorld + LifecycleWorld + AppearanceWorld + PartyWorld + ViewWorld +
    /// OcclusionWorld`).
    fn set_main_camera_mode(&mut self, mode: ControllerMode);
    /// `func_800E39D8`: moves and turns the current view (`View::set_position_and_rotation`,
    /// `bt_render`'s).
    fn set_view_position_and_rotation(&mut self, position: &Vec3, rotation: &Vec3);
    /// `func_800DA298`: whether a game flag is set (`ProgressWorld::progress_flag`; bound
    /// `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a game flag (`ProgressWorld::set_progress_flag`; bound
    /// `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800D0B68`: 1 if an item is collected, 0 if not, -1 if it has no flag
    /// (`collectibles::registry::collected_state`; bound `CollectibleServices`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;
    /// `func_800D0A9C`: whether an item has been spawned (`collectibles::registry::is_spawned`;
    /// bound `CollectibleServices`).
    fn is_spawned(&mut self, item: CollectibleRef) -> bool;
    /// `func_800D10D4`: spawns an item at once unless it is spawned or collected; its marker
    /// (`collectibles::registry::spawn_collectible_now`; bound `CollectibleServices`).
    fn spawn_collectible_now(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    ) -> Option<MarkerId>;
    /// `_subaddiedialog_entrypoint_11`: starts a dialog (`kit::talk::start_dialog`; bound
    /// `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `func_80108B04`: queues the message `AFTER_LOOP` for an actor (`spawn::defer_message`;
    /// bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_800BEF00`: the surface of the map a segment meets; `to` and `normal` become the point
    /// and the normal of the hit (`spatial::map_query::map_segment_hit`; bound `MapQueryWorld`).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800BF340`: the surface of the map the way from `from` to `towards`, `length` longer,
    /// meets; `towards` and `normal` become the point and the normal of the hit
    /// (`spatial::map_query::map_ray_hit`; bound `MapQueryWorld`).
    fn map_ray_hit(
        &mut self,
        from: &Vec3,
        towards: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
        length: f32,
    ) -> Option<TriangleHit>;
    /// `_sudeflect_entrypoint_0`: pushes what the mask selects out of a sphere
    /// (`physics::deflect::keep_out_of_sphere`; bound `DeflectWorld`).
    fn keep_out_of_sphere(
        &mut self,
        centre: &Vec3,
        y_offset: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
    /// `func_8010C93C`: pushes the players out of the actor's column
    /// (`physics::push_out::push_players_out_of_actor`; bound `PhysicsEnv`).
    fn push_players_out_of_actor(&mut self, actor: ActorIndex, centre: &Vec3, radius_scale: f32);
    /// `func_8010C964`: pushes the main player out of the actor's sphere
    /// (`physics::push_out::push_main_player_out_of_actor_sphere`; bound `PhysicsEnv`).
    fn push_main_player_out_of_actor_sphere(&mut self, actor: ActorIndex);
    /// `_subaddieskeleton_entrypoint_1`: a point of the actor's model as it was drawn last
    /// (`kit::skeleton::model_point`; bound `ActorWorld + EngineWorld`).
    fn model_point(&mut self, actor: ActorIndex, point: i32) -> Vec3;
    /// `func_8010262C`: the bone overrides of a marker's bone matrices, cleared
    /// (`animation::posing::bone_overrides_of`; bound `ActorWorld + ModelRenderWorld`).
    fn bone_overrides_of(&mut self, marker: MarkerId, capacity: u32) -> Option<BoneOverridesRef>;
    /// `func_800E0ACC`: clears a list of bone overrides (`ModelRenderWorld::reset_bone_overrides`;
    /// bound `ModelRenderWorld`).
    fn reset_bone_overrides(&mut self, overrides: BoneOverridesRef);
    /// `func_800E0AF0`: the weight of a list of bone overrides
    /// (`ModelRenderWorld::set_bone_override_weight`; bound `ModelRenderWorld`).
    fn set_bone_override_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC` for a rotation, `func_800E0B8C` for a scale: adds an override of a bone
    /// (`ModelRenderWorld::add_bone_override`; bound `ModelRenderWorld`).
    fn add_bone_override(
        &mut self,
        overrides: Option<BoneOverridesRef>,
        kind: OverrideKind,
        bone: u8,
        weight: f32,
        value: Vec3,
    );
    /// `func_801015D0`: the pre-draw step of the standard draw (`model_draw::standard_pre_draw`;
    /// bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DF744`: chooses what a part of the next model drawn shows
    /// (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `_chskeletonexplode_entrypoint_7`: blows an actor up around a point
    /// (`exploder::skeleton::explode_skeleton_at`; bound `ExploderBounds`).
    fn explode_skeleton_at(&mut self, actor: ActorIndex, position: &Vec3);
    /// `_chskeletonexplode_entrypoint_3`: what a section of an exploder's pieces shows
    /// (`exploder::skeleton::set_skeleton_section`; bound `ExploderBounds`).
    fn set_skeleton_section(&mut self, exploder: ActorIndex, index: i32, value: i32);
    /// `_chskeletonexplode_entrypoint_4`: selects the bounce sounds of an exploder's pieces
    /// (`exploder::skeleton::set_skeleton_sound_set`; bound `ExploderBounds`).
    fn set_skeleton_sound_set(&mut self, exploder: ActorIndex, set: i32);
    /// `func_800C4140`: plays a packed sound at a position
    /// (`SoundWorld::play_packed_positional_sound`; bound `SoundWorld`).
    fn play_packed_positional_sound(
        &mut self,
        packed_sound: i32,
        position: &Vec3,
        packed_distances: i32,
    );
    /// `func_800C3F48`: plays a packed sound (`SoundWorld::play_packed_sound`; bound `SoundWorld`).
    fn play_packed_sound(&mut self, packed: u32);
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool;
    /// `func_800FC6B0`: starts a music track unless it plays (`MusicWorld::start_track_if_free`;
    /// bound `MusicWorld`).
    fn start_track_if_free(&mut self, track: i32);
    /// `func_800B53A4`: a new emitter with room for `capacity` particles
    /// (`ParticleWorld::add_emitter`; bound `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA3FC`: the asset of an emitter's particles (`Emitter::set_asset`, `bt_render`'s).
    fn set_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BABB8`: runs a particle script on an emitter, a new one for the default
    /// (`ParticleWorld::run_particle_script`; bound `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800BA22C`: spawns particles of an emitter (`ParticleWorld::spawn_particles`; bound
    /// `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
}

/// What the plant's and the seed's functions need of the world.
pub trait EyeballPlantWorld: EyeballPlantServices + ContentWorld {}

impl<W: EyeballPlantServices + ContentWorld> EyeballPlantWorld for W {}

/// The kinds of the module: the plant and its seed.
pub fn eyeball_plant_kinds<W: EyeballPlantWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(EYEBALL_PLANT, entry()), (SEED, seed::entry())]
}

/// The plant's entry for the registry.
pub fn entry<W: EyeballPlantWorld>() -> KindEntry<W> {
    KindEntry {
        data: EYEBALL_PLANT_DATA,
        info: info::<W>,
    }
}

/// The plant's descriptor: the hooks of this module and its data block.
#[doc(alias = "chfantasyeyeball_entrypoint_0")]
pub fn info<W: EyeballPlantWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        data_blocks: [Some(jiggy_link), None],
        ..ActorInfo::default()
    }
}

/// The plant's data block as the constructor makes it.
fn jiggy_link() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(JiggyLink::default());
    block
}

/// Whether the plant holds the jiggy.
fn holds_jiggy<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

fn set_holds_jiggy<W: ActorWorld>(world: &mut W, actor: ActorIndex, holds: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(holds);
}

/// Whether the plant holds the camera.
fn holds_camera<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch_2()
}

fn set_holds_camera<W: ActorWorld>(world: &mut W, actor: ActorIndex, holds: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch_2(holds);
}

fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Whether a plant has not been struck yet.
fn is_alive<W: ActorWorld>(world: &W, plant: ActorIndex) -> bool {
    state_of(world, plant).0 < WILT.0
}

fn position_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

/// Counts the camera's time down; whether it has run out.
fn step_camera_time<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) -> bool {
    let time = *world.frame_time();
    time.step_timer_or_expire(&mut world.actors_mut().get_mut(actor).timer)
}

/// Counts one of the local block's timers down; whether it has run out.
fn step_local_timer<W: EyeballPlantServices>(
    world: &mut W,
    actor: ActorIndex,
    timer: fn(&mut EyeballLocal) -> &mut f32,
) -> bool {
    let time = *world.frame_time();
    time.step_timer_or_expire(timer(local_mut(world, actor)))
}

/// The jiggy on the plant's eye, if there is one.
fn linked_jiggy<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> Option<ActorIndex> {
    let mut link = block::<W, JiggyLink>(world, actor, 0).jiggy;
    let jiggy = link.actor(world.framework());
    block_mut::<W, JiggyLink>(world, actor, 0).jiggy = link;
    jiggy
}

/// Sets the alpha of the jiggy on the plant's eye.
fn fade_jiggy<W: ActorWorld>(world: &mut W, jiggy: Option<ActorIndex>, alpha: f32) {
    let jiggy = jiggy.expect("eyeball plant: there is no jiggy to fade");
    world
        .actors_mut()
        .get_mut(jiggy)
        .set_alpha_and_stop_fade(truncate_to_i32(alpha) as u32);
}

/// Says one of the plants' dialogs unless it has been said.
fn say_once<W: EyeballPlantServices>(
    world: &mut W,
    actor: ActorIndex,
    (said, dialog): (GameFlag, u32),
) {
    if world.progress_flag(said) {
        return;
    }
    world.set_progress_flag(said);
    let this = world.actors().get(actor);
    let (marker, position) = (this.marker, this.position);
    world.start_dialog(marker, dialog, DIALOG_OPTIONS, &position, DIALOG_ARGUMENT);
}

/// The first update: a plant whose jiggy is collected goes; any other picks the camera's views of
/// it, and the one of the holder's variant holds the jiggy.
#[doc(alias = "func_80800000_chfantasyeyeball")]
pub fn first_update<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    if world.collected_state(JIGGY) != 0 {
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    let variant = world.actors().get(actor).behaviour.placement_value();
    let holds = variant == HOLDER_VARIANT && world.collected_state(JIGGY) == 0;
    set_holds_jiggy(world, actor, holds);
    let intro = pick_view(world, actor);
    let takeover = pick_view(world, actor);
    let this = local_mut::<W, EyeballLocal>(world, actor);
    this.intro = intro;
    this.takeover = takeover;
    this.wobble_timer = 0.0;
    set_holds_camera(world, actor, false);
    block_mut::<W, JiggyLink>(world, actor, 0).jiggy.clear();
}

/// A frame of the plant's state.
///
/// # Panics
///
/// If a plant that fades the jiggy, or the last holder that has wilted, has none, and as
/// [`turn_eye`].
#[doc(alias = "func_808000D8_chfantasyeyeball")]
pub fn update<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let suspended = this.presentation.presentation_bit_2();
    world.keep_out_of_sphere(
        &position,
        scale * CLEAR_OFFSET,
        scale * CLEAR_RADIUS,
        CLEARED,
    );
    if suspended {
        return;
    }
    match state_of(world, actor) {
        SLEEP => {
            if notices_player(world, actor) && player_flies(world) {
                set_state(world, actor, WAKE);
            }
        }
        WAKE => wake(world, actor),
        WATCH => watch(world, actor),
        CLOSE => {
            if world.is_stopped(actor) {
                set_state(world, actor, SLEEP);
            }
        }
        SPIT => {
            if world.has_passed(actor, SPIT_MARK) {
                let pitch = world.next_float_in(SPIT_PITCH_MIN, SPIT_PITCH_MAX) * PITCH_ONE;
                let pitch = truncate_to_i32(pitch) as u32;
                let sound = (pitch << PITCH_SHIFT).wrapping_add(SPIT_SOUND) as i32;
                world.play_packed_positional_sound(sound, &position, FAR_DISTANCES);
                world.defer_message(actor, SPIT_SEED);
            } else if world.is_stopped(actor) {
                set_state(world, actor, WATCH);
            }
        }
        WILT => wilt(world, actor, HAND_OVER, DEAD),
        WILT_AWAKE => wilt(world, actor, HAND_OVER_AWAKE, DEAD_AWAKE),
        HAND_OVER => fade_jiggy_out(world, actor, DEAD),
        HAND_OVER_AWAKE => fade_jiggy_out(world, actor, DEAD_AWAKE),
        TAKE_OVER => fade_jiggy_in(world, actor),
        DEAD | DEAD_AWAKE => {
            let remains = fade_away(world, actor);
            if !remains {
                return;
            }
        }
        _ => {}
    }

    turn_eye(world, actor);
    world.push_players_out_of_actor(actor, &position_of(world, actor), BODY_RADIUS);
    if !matches!(state_of(world, actor), DEAD | DEAD_AWAKE) && holds_jiggy(world, actor) {
        carry_jiggy(world, actor);
    }
}

/// Whether the main player can be noticed near the plant.
fn notices_player<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let position = position_of(world, actor);
    world
        .framework()
        .player_sense
        .noticeable_player_within(&position, SIGHT_DISTANCE)
}

/// Whether the main player flies.
fn player_flies<W: EyeballPlantServices>(world: &mut W) -> bool {
    let player = world.main_player();
    world.in_first_person_family(player)
}

/// The plant opens, the first one with the camera moving in.
fn wake<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    if world.is_stopped(actor) {
        set_state(world, actor, WATCH);
    }
    if !world.progress_flag(INTRO_SEEN) {
        step_camera_time(world, actor);
        show_plant(world, actor);
    }
    let sound = if world.has_passed(actor, 0.4) {
        RUSTLE_SOUND
    } else if world.has_passed(actor, 0.0) {
        OPEN_SOUND
    } else {
        return;
    };
    let position = position_of(world, actor);
    world.play_packed_positional_sound(sound, &position, FAR_DISTANCES);
}

/// The open plant: the first one waits for the camera, any other closes when the player lands and
/// spits when it has rested.
fn watch<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    if !world.progress_flag(INTRO_SEEN) {
        if !step_camera_time(world, actor) || holds_camera(world, actor) {
            show_plant(world, actor);
        } else {
            release_camera(world, actor);
            world.set_progress_flag(INTRO_SEEN);
        }
    } else if notices_player(world, actor) {
        if !player_flies(world) {
            set_state(world, actor, CLOSE);
        } else if step_local_timer(world, actor, |local| &mut local.spit_cooldown)
            && in_spit_range(world, actor)
        {
            set_state(world, actor, SPIT);
        }
    }
}

/// A struck plant bursts and dies, the holder after it has handed the jiggy over if there is a
/// plant to take it.
fn wilt<W: EyeballPlantWorld>(
    world: &mut W,
    actor: ActorIndex,
    hand_over: AnimationIndex,
    dead: AnimationIndex,
) {
    if world.is_stopped(actor) {
        let next = if !holds_jiggy(world, actor) {
            dead
        } else if local::<W, EyeballLocal>(world, actor).successor.is_some() {
            hand_over
        } else {
            let jiggy = linked_jiggy(world, actor);
            let jiggy = jiggy.expect("eyeball plant: the last plant has no jiggy");
            set_collidable(world, jiggy, true);
            dead
        };
        set_state(world, actor, next);
    }
    if holds_jiggy(world, actor) {
        step_camera_time(world, actor);
        show_plant(world, actor);
    }
    if world.has_passed(actor, BURST_MARK) {
        let eye = eye_point(world, actor);
        let script = world.content().enemies.eyeball_plant.burst_script;
        for n in 0..DEBRIS_ASSETS {
            let emitter = world.add_emitter(DEBRIS_COUNT);
            world.set_asset(emitter, FIRST_DEBRIS_ASSET + n);
            world.run_particle_script(emitter, Some(&eye), Some(&eye), BURST_SCALE, script);
        }
        let position = position_of(world, actor);
        world.play_packed_positional_sound(BURST_SOUND, &position, FAR_DISTANCES);
        world.defer_message(actor, BURST_SEED);
    }
}

/// The jiggy fades out on the eye of a wilted plant.
fn fade_jiggy_out<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex, dead: AnimationIndex) {
    let jiggy = linked_jiggy(world, actor);
    if step_camera_time(world, actor) {
        set_state(world, actor, dead);
    } else {
        show_plant(world, actor);
    }
    let time = world.actors().get(actor).timer;
    let alpha = remap_clamped(time, FADE_TIME, 0.0, 255.0, 0.0);
    fade_jiggy(world, jiggy, alpha);
}

/// The jiggy fades in on the eye of the next holder, while the camera moves out.
fn fade_jiggy_in<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    let jiggy = linked_jiggy(world, actor);
    if step_camera_time(world, actor) {
        release_camera(world, actor);
        set_state(world, actor, SLEEP);
    }
    let time = world.actors().get(actor).timer;
    let blend = remap_clamped(time, FADE_TIME, 0.0, 0.0, 1.0);
    fade_jiggy(world, jiggy, blend * 255.0);
    let view = local::<W, EyeballLocal>(world, actor).takeover;
    view_camera(world, actor, view, blend);
}

/// A dead plant fades and goes, the last holder once its words are said; false when it is gone
/// and its frame ends.
fn fade_away<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if holds_jiggy(world, actor) {
        step_camera_time(world, actor);
        step_local_timer(world, actor, |local| &mut local.fade_timer);
        if !holds_camera(world, actor) {
            release_camera(world, actor);
            world.start_track_if_free(DEFEATED_TRACK);
            mark_marker_for_deletion(world, actor);
            return false;
        }
        show_plant(world, actor);
    } else if step_local_timer(world, actor, |local| &mut local.fade_timer) {
        mark_marker_for_deletion(world, actor);
    }
    let time = local::<W, EyeballLocal>(world, actor).fade_timer;
    let alpha = remap_clamped(time, FADE_TIME, 0.0, 255.0, 0.0);
    world.actors_mut().get_mut(actor).alpha = truncate_to_i32(alpha) as u8;
    true
}

/// Marks the actor of the plant's or the seed's marker for deletion.
fn mark_marker_for_deletion<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let marker = world.actors().get(actor).marker;
    let marker = marker.expect("eyeball plant: the actor has a marker");
    world.framework_mut().mark_marker_for_deletion(marker);
}

/// Enters a state: what goes with it, then its animation.
///
/// # Panics
///
/// As [`hand_over`].
#[doc(alias = "func_80800950_chfantasyeyeball")]
pub fn set_state<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    match state {
        WAKE => {
            if !world.progress_flag(INTRO_SEEN) {
                hold_camera(world, actor, false);
            }
            say_once(world, actor, GREETING);
        }
        WATCH => {
            let cooldown = spit_cooldown(world);
            local_mut::<W, EyeballLocal>(world, actor).spit_cooldown = cooldown;
        }
        WILT | WILT_AWAKE => {
            if holds_jiggy(world, actor) {
                say_once(world, actor, FIRST_WILT);
            }
            let position = position_of(world, actor);
            world.play_packed_positional_sound(WILT_SOUND, &position, FAR_DISTANCES);
            if holds_jiggy(world, actor) {
                find_successor(world, actor);
                hold_camera(world, actor, false);
            }
        }
        HAND_OVER | HAND_OVER_AWAKE => world.play_packed_sound(HAND_OVER_SOUND),
        TAKE_OVER => {
            world.play_packed_sound(TAKE_OVER_SOUND);
            reset_activity_radius(world, actor, true);
            hold_camera(world, actor, true);
        }
        DEAD | DEAD_AWAKE => {
            if holds_jiggy(world, actor) {
                if let Some(marker) = local::<W, EyeballLocal>(world, actor).successor {
                    let successor = world.actors().of_marker(world.markers(), marker);
                    hand_over(world, actor, successor);
                } else {
                    say_once(world, actor, LAST_WORDS);
                }
            }
            set_holds_camera(world, actor, false);
            local_mut::<W, EyeballLocal>(world, actor).fade_timer = FADE_TIME;
        }
        _ => {}
    }
    world.play_animation(actor, state);
}

/// The message hook; 1 for a message the plant handles.
///
/// # Panics
///
/// If a jiggy or a seed cannot be made, and if the message of its pieces names no exploder.
#[doc(alias = "func_80800B68_chfantasyeyeball")]
pub fn on_message<W: EyeballPlantWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => {
            match state_of(world, actor) {
                SLEEP | WAKE | CLOSE | TAKE_OVER => set_state(world, actor, WILT),
                WATCH | SPIT => set_state(world, actor, WILT_AWAKE),
                _ => {}
            }
            if world.collected_state(JIGGY) == 0 {
                world.start_track_if_free(STRUCK_TRACK);
            }
        }
        Message::SHOT => {
            let this = world.actors().get(actor);
            let (position, suspended) = (this.position, this.presentation.presentation_bit_2());
            if local::<W, EyeballLocal>(world, actor).wobble_timer <= 0.0 && !suspended {
                world.play_packed_positional_sound(SHOT_SOUND, &position, NEAR_DISTANCES);
            }
            local_mut::<W, EyeballLocal>(world, actor).wobble_timer = WOBBLE_TIME;
        }
        Message::ICE_CHUNKS => {
            let chunks = world.content().enemies.eyeball_plant.ice_chunks;
            world
                .replies_mut()
                .set_pointer(Some(ReplyRef::IceChunks(chunks)));
            return ICE_CHUNKS_REPLY;
        }
        Message::AFTER_LOOP => match argument as u32 {
            MAKE_JIGGY => make_jiggy(world, actor),
            SPIT_SEED => spit_seed(world, actor),
            BURST_SEED => burst_seed(world, actor),
            _ => return 0,
        },
        Message::SKELETON_EXPLODED => dress_pieces(world),
        Message::PRE_DRAW => prepare_draw(world, actor),
        Message::DIALOG_ENDED => {
            let dialog = (argument >> 16) as u32;
            if [GREETING.1, FIRST_WILT.1, LAST_WORDS.1].contains(&dialog) {
                set_holds_camera(world, actor, false);
            }
        }
        Message::ACTIVATED => {
            let mut link = block::<W, JiggyLink>(world, actor, 0).jiggy;
            let found = link.rebind(world.framework());
            block_mut::<W, JiggyLink>(world, actor, 0).jiggy = link;
            if !found && world.collected_state(JIGGY) == 0 && holds_jiggy(world, actor) {
                world.defer_message(actor, MAKE_JIGGY);
            }
        }
        _ => return 0,
    }
    1
}

/// Makes the jiggy on the holder's eye, out of the player's reach, unless it is out already.
fn make_jiggy<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    if world.collected_state(JIGGY) != 0 || world.is_spawned(JIGGY) {
        return;
    }
    let position = position_of(world, actor);
    let marker = world
        .spawn_collectible_now(JIGGY, Some(&position), JIGGY_SPAWN_MODE, None)
        .expect("eyeball plant: jiggy spawn failed");
    let jiggy = world.actors().of_marker(world.markers(), marker);
    let mut link = TrackedActor::default();
    link.track(world.framework(), world.actors().get(jiggy).marker);
    block_mut::<W, JiggyLink>(world, actor, 0).jiggy = link;
    let this = world.actors_mut().get_mut(jiggy);
    this.behaviour.set_marker_fixed(false);
    set_collidable(world, jiggy, false);
}

/// Makes a seed at the eye and lobs it at the main player.
fn spit_seed<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    let eye = eye_point(world, actor);
    let seed = spawn_at_point(world, SEED, &eye, 0).expect("eyeball plant: seed spawn failed");
    let player = world.main_player();
    let mut target = world.player_position(player);
    target.y += AIM_HEIGHT;
    lob::launch(world, seed, &target, &SEED_LOB);
}

/// A struck plant's eye bursts as a large seed.
fn burst_seed<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    let eye = eye_point(world, actor);
    let seed =
        spawn_at_point(world, SEED, &eye, 0).expect("eyeball plant: burst seed spawn failed");
    let this = world.actors_mut().get_mut(seed);
    this.scale = BURST_SCALE;
    let position = this.position;
    world.explode_skeleton_at(seed, &position);
}

/// The pieces of an exploded skeleton get their looks and their bounce sounds.
fn dress_pieces<W: EyeballPlantWorld>(world: &mut W) {
    let Some(ReplyRef::Marker(exploder)) = world.replies().pointer() else {
        panic!("eyeball plant: the pieces come from no exploder");
    };
    let exploder = world.actors().of_marker(world.markers(), exploder);
    let (section, shown) = PIECES_SECTION;
    world.set_skeleton_section(exploder, section, shown);
    world.set_skeleton_sound_set(exploder, PIECES_SOUND_SET);
}

/// What comes before the draw of a plant or a seed.
fn prepare_draw<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) {
    world.standard_pre_draw(actor);
    let (part, variant) = DRAWN_PART;
    world.set_part_selector(part, variant);
}

/// Hands the jiggy over to another plant.
///
/// # Panics
///
/// If one of the plants has no data block.
#[doc(alias = "func_80800F78_chfantasyeyeball")]
pub fn hand_over<W: EyeballPlantWorld>(world: &mut W, from: ActorIndex, to: ActorIndex) {
    set_holds_jiggy(world, from, false);
    set_holds_jiggy(world, to, true);
    set_state(world, to, TAKE_OVER);
    let link = *block::<W, JiggyLink>(world, from, 0);
    *block_mut::<W, JiggyLink>(world, to, 0) = link;
}

/// Finds the plant that takes the jiggy after this one: of the others alive, the one of the lowest
/// variant. Whether there is one.
#[doc(alias = "func_80800FEC_chfantasyeyeball")]
pub fn find_successor<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let plants = actors_of_id(
        world.framework(),
        i32::from(EYEBALL_PLANT.0),
        SEARCHED_PLANTS,
    );
    let variant = |plant: ActorIndex| world.actors().get(plant).behaviour.placement_value();
    let successor = plants
        .into_iter()
        .filter(|&plant| plant != actor && is_alive(world, plant) && variant(plant) < NO_VARIANT)
        .min_by_key(|&plant| variant(plant));
    let marker = successor.and_then(|plant| world.actors().get(plant).marker);
    local_mut::<W, EyeballLocal>(world, actor).successor = marker;
    successor.is_some()
}

/// Picks a view of the plant for the camera at random: the first one, turning about the plant,
/// that the map does not hide, or after a full turn the one it began with.
#[doc(alias = "func_808010B0_chfantasyeyeball")]
pub fn pick_view<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) -> ViewAngles {
    let position = position_of(world, actor);
    let mut yaw = world.next_unit() * 360.0;
    let pitch = world.next_unit() * ELEVATION_RANGE + LOWEST_ELEVATION;
    let end = yaw + 360.0;
    while yaw < end {
        let mut camera = Vec3::ZERO;
        set_direction(&mut camera, pitch, yaw, VIEW_DISTANCE + VIEW_APPROACH);
        add_assign(&mut camera, &position);
        let hit = world.map_segment_hit(
            &position,
            &mut camera,
            &mut Vec3::default(),
            SurfaceFlags::default(),
        );
        if hit.is_none() {
            break;
        }
        yaw += YAW_STEP;
    }
    ViewAngles { pitch, yaw }
}

/// Puts the camera at a view of the plant, looking at its eye: far away for a `blend` of 1, near
/// for 0.
#[doc(alias = "func_808011D0_chfantasyeyeball")]
pub fn view_camera<W: EyeballPlantServices>(
    world: &mut W,
    actor: ActorIndex,
    view: ViewAngles,
    blend: f32,
) {
    let this = world.actors().get(actor);
    let mut camera = Vec3::ZERO;
    let distance = VIEW_APPROACH * blend + VIEW_DISTANCE;
    set_direction(&mut camera, view.pitch, view.yaw, distance);
    add_assign(&mut camera, &this.position);
    let Vec3 { x, y, z } = this.position;
    let eye = Vec3::new(x, y + this.scale * EYE_HEIGHT, z);
    let mut rotation = Vec3::ZERO;
    look_rotation(&mut rotation, &eye, &camera);
    world.set_view_position_and_rotation(&camera, &rotation);
}

/// Shows the plant in its view, the camera moving in as its time runs out.
fn show_plant<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) {
    let time = world.actors().get(actor).timer;
    let blend = remap_clamped(time, CAMERA_TIME, 0.0, 1.0, 0.0);
    let view = local::<W, EyeballLocal>(world, actor).intro;
    view_camera(world, actor, view, blend);
}

/// The plant takes the camera, and the main player waits, unless another plant has seen to that.
#[doc(alias = "func_80801290_chfantasyeyeball")]
pub fn hold_camera<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex, player_waits: bool) {
    reset_activity_radius(world, actor, true);
    world.actors_mut().get_mut(actor).timer = CAMERA_TIME;
    set_holds_camera(world, actor, true);
    if !player_waits {
        let player = world.main_player();
        world.send_interrupt(player, InterruptId::FIRST_PERSON_FORBIDDEN);
        world.set_main_camera_mode(ControllerMode::NONE);
        let player = world.main_player();
        world.set_control_lock(player, ControlLock::LISTENING);
    }
}

/// The plant gives the camera and the main player's controls back.
///
/// # Panics
///
/// If the actor has no kind.
#[doc(alias = "func_80801314_chfantasyeyeball")]
pub fn release_camera<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    world.set_control_lock(player, ControlLock::NONE);
    reset_activity_radius(world, actor, false);
    let player = world.main_player();
    world.send_interrupt(player, InterruptId::FIRST_PERSON_ALLOWED);
    world.set_main_camera_mode(ControllerMode::DYNAMIC);
    set_holds_camera(world, actor, false);
}

/// Keeps the jiggy at the eye of a plant that has been drawn, and the main player out of it.
#[doc(alias = "func_80801378_chfantasyeyeball")]
pub fn carry_jiggy<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) {
    if world.collected_state(JIGGY) != 0 || !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    if let Some(jiggy) = linked_jiggy(world, actor) {
        let mut place = eye_point(world, actor);
        place.y -= JIGGY_DROP;
        world.actors_mut().get_mut(jiggy).position = place;
        world.push_main_player_out_of_actor_sphere(jiggy);
    }
}

/// Turns the eye of a plant that is alive to the main player, and lets it wobble after a shot.
///
/// # Panics
///
/// If the actor has no marker, and as [`pitch_and_yaw_between_points`]: a player exactly above or
/// below the eye but for a hair stops the original too.
#[doc(alias = "func_808013F8_chfantasyeyeball")]
pub fn turn_eye<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) {
    let marker = world.actors().get(actor).marker;
    let marker = marker.expect("eyeball plant: the actor has a marker");
    let Some(overrides) = world.bone_overrides_of(marker, EYE_OVERRIDES) else {
        return;
    };
    if !is_alive(world, actor) {
        return;
    }
    let dt = world.frame_time().delta();
    let player = world.main_player();
    let target = world.player_position(player);
    let eye = eye_point(world, actor);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&eye, &target, &mut angles);
    let below = angles.x < BELOW_MAX && angles.x > BELOW_MIN;
    let pitch = if below { BELOW_PITCH } else { angles.x };
    let ahead = match state_of(world, actor) {
        SLEEP | CLOSE => CLOSED_PITCH,
        _ => OPEN_PITCH,
    };
    let this = world.actors_mut().get_mut(actor);
    let pitch = normalize_degrees(ahead - pitch);
    let yaw = normalize_degrees(angles.y - this.rotation.y);
    let turn = |angle, target| {
        turn_towards_damped(angle, target, EYE_TURN, dt * EYE_DEAD_ZONE, EYE_SPEED * dt)
    };
    this.target_yaw = turn(this.target_yaw, yaw);
    this.target_pitch = turn(this.target_pitch, pitch);
    let (yaw, pitch) = (this.target_yaw, this.target_pitch);

    world.reset_bone_overrides(overrides);
    world.set_bone_override_weight(overrides, 1.0);
    let mut override_bone = |kind, bone, value| {
        world.add_bone_override(Some(overrides), kind, bone, -1.0, value);
    };
    override_bone(
        OverrideKind::Rotation,
        PITCH_BONE,
        Vec3::new(pitch, 0.0, 0.0),
    );
    override_bone(OverrideKind::Rotation, YAW_BONE, Vec3::new(0.0, yaw, 0.0));
    if !step_local_timer(world, actor, |local| &mut local.wobble_timer) {
        let time = local::<W, EyeballLocal>(world, actor).wobble_timer;
        let share = remap_clamped(time, WOBBLE_TIME, 0.0, 1.0, 0.0);
        let [x, y, z] =
            WOBBLE_RATES.map(|rate| sin_degrees(rate * share) * WOBBLE_SIZE * share + 1.0);
        let scale = Vec3::new(x, y, z);
        world.add_bone_override(Some(overrides), OverrideKind::Scale, YAW_BONE, -1.0, scale);
    }
}

/// The seconds a plant rests before it spits: the more plants are alive, the longer.
#[doc(alias = "func_808016B4_chfantasyeyeball")]
pub fn spit_cooldown<W: ActorWorld>(world: &W) -> f32 {
    let plants = actors_of_id(
        world.framework(),
        i32::from(EYEBALL_PLANT.0),
        COUNTED_PLANTS,
    );
    let alive = plants.into_iter().filter(|&plant| is_alive(world, plant));
    alive.count() as f32 * REST_PER_PLANT
}

/// Where the plant's eye is: the point of its model when it has been drawn, else above its place.
#[doc(alias = "func_80801740_chfantasyeyeball")]
pub fn eye_point<W: EyeballPlantServices>(world: &mut W, actor: ActorIndex) -> Vec3 {
    let this = world.actors().get(actor);
    if this.activity.drawn_this_frame() {
        return world.model_point(actor, EYE_POINT);
    }
    let Vec3 { x, y, z } = this.position;
    Vec3::new(x, y + this.scale * EYE_HEIGHT, z)
}

/// Whether the main player is one to spit at: neither too near nor too far, and noticeable.
#[doc(alias = "func_808017B4_chfantasyeyeball")]
pub fn in_spit_range<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let framework = world.framework();
    let distance = distance_to_player(framework, actor) as f32;
    (NEAR..=FAR).contains(&distance) && framework.player_sense.noticeable() != 0
}
