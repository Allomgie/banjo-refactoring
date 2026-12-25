//! The biggafoot of Hailfire Peaks (`overlays/ch/biggafoot.c`, overlay `chbiggafoot`, 19
//! functions, 5 of them the [`projectile`]'s). It waits by its home, turns to the player, talks to
//! them and stomps at them when they come close. Once the player has done what the story asks and
//! stays near, it throws a [`projectile`]; hit by it, it counts down before the camera, says its
//! last dialog and runs off.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbiggafoot_entrypoint_0` | [`info`] |
//! | `func_80800018_chbiggafoot` | [`first_update`] |
//! | `func_80800100_chbiggafoot` | [`update`] |
//! | `func_808004B0_chbiggafoot` | [`on_remove`] |
//! | `func_808004D4_chbiggafoot` | [`on_message`] |
//! | `func_80800840_chbiggafoot` | [`on_dialog_ended`] |
//! | `func_808008D4_chbiggafoot` | [`approach_dialog`] |
//! | `func_808008FC_chbiggafoot` | [`in_stomp_reach`] |
//! | `func_80800980_chbiggafoot` | [`face_player`] |
//! | `func_808009EC_chbiggafoot` | [`triggered`] |
//! | `func_80800A9C_chbiggafoot` | [`animation_sounds`] |
//! | `func_80800BA4_chbiggafoot` | [`start_countdown`] |
//! | `func_80800C04_chbiggafoot` | [`countdown_tick`] |
//! | `func_80800CDC_chbiggafoot` | [`countdown_sound`] |
//!
//! The descriptor's other hooks are standard ones, which [`info`] leaves `None`: the alternate
//! update `func_80105834`, the draw `func_801018A4`, the handlers `func_80108ED0` and the
//! constructor `func_80107C2C`.
//!
//! - **\[D\] The services are one narrow trait.** [`BiggafootServices`] has the callees whose port
//!   items are bound by more than the framework, for the biggafoot and its projectile; everything
//!   else is called directly.
//! - **\[E\] The motion's words have names of their own** (`countdown_timer`, `trigger_timer`,
//!   the wobble in the velocity): the kind keeps its own state in the block its move steps take.
//! - **\[G\] A projectile that cannot be made panics** (the original writes through NULL). It is
//!   never reached: the projectile's descriptor has the standard constructor, which never fails.
//!   So does the pod's node without a projectile, and a home the map does not have (the original
//!   takes what is on its stack).

pub mod projectile;
#[cfg(test)]
mod test_world;
#[cfg(test)]
mod tests;

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use crate::state::ContentWorld;
use bt_audio::sfx::SourceId;
use bt_core::math::angle::yaw_between_points;
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::spheres_overlap;
use bt_core::math::scalar::{approach, clamp_f32, remap_clamped};
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, distance};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::marker::FoundProp;
use bt_game_core::actors::framework::kit::talk::ApproachDialog;
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{
    ActorWorld, AssetRef, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::camera::pod::{PodFlags, PodOwner};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::particles::manager::EmitterId;
use projectile::{Flight, PROJECTILE, ProjectileData};

/// The overlay `chbiggafoot`'s place in the overlay table.
pub const OVERLAY: u16 = 310;
/// The descriptor of the biggafoot (`D_80801094_chbiggafoot`).
pub const BIGGAFOOT_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_1094);
/// The biggafoot's actor id.
pub const BIGGAFOOT: ActorId = ActorId(0x3E6);

/// The biggafoot's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// On guard.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Only turning to the player; nothing in the overlay puts the biggafoot into this state.
    pub const LISTEN: AnimationIndex = AnimationIndex(2);
    /// Stomping at a player who came close.
    pub const STOMP: AnimationIndex = AnimationIndex(3);
    /// Turning to where it throws.
    pub const TURN: AnimationIndex = AnimationIndex(4);
    /// Hit by its own projectile.
    pub const REACT: AnimationIndex = AnimationIndex(5);
    /// Counting down, in the first animation and then in the second.
    pub const COUNTDOWN: AnimationIndex = AnimationIndex(6);
    pub const COUNTDOWN_ON: AnimationIndex = AnimationIndex(7);
    /// Saying its last dialog; the update has nothing of its own for it.
    pub const LAST_DIALOG: AnimationIndex = AnimationIndex(8);
    pub const RUN_OFF: AnimationIndex = AnimationIndex(9);
    /// In the game's ending.
    pub const CUTSCENE: AnimationIndex = AnimationIndex(10);
}
use state::{
    COUNTDOWN, COUNTDOWN_ON, CUTSCENE, LAST_DIALOG, LISTEN, REACT, RUN_OFF, STOMP, TURN, WAIT,
};

/// The message only the projectile sends.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// The projectile has landed.
    pub const PROJECTILE_LANDED: Message = Message(0x0A);
}

/// The flags: the biggafoot is gone, the player is near it, and the two the story sets before it
/// throws (it talks with the second one, which a special sequence sets too).
const GONE: GameFlag = GameFlag(0x1CC);
const PLAYER_NEAR: GameFlag = GameFlag(0x6CD);
const READY: GameFlag = GameFlag(0x9FB);
const TALKED: GameFlag = GameFlag(0x1C7);

/// The dialogs, both with the same argument: struck for the first time, and the last one.
const STRUCK_DIALOG: u32 = 0x12B1;
const FAREWELL: u32 = 0x12B2;
const STRUCK_OPTIONS: u32 = 0xE;
const FAREWELL_OPTIONS: u32 = 6;
const DIALOG_ARGUMENT: i16 = 0xA8;

/// The prop at the biggafoot's home: its id and its selector.
const HOME_PROP: (i32, i32) = (0x320, 0x32);
/// How much larger the biggafoot is than its placement says.
const SCALE_FACTOR: f32 = 1.6;

/// How near the player must be for the throw, and for how many seconds.
const NEAR_DISTANCE: i32 = 800;
const TRIGGER_SECONDS: f32 = 3.0;
/// The reach of a stomp, and the seconds it rests after a dialog.
const STOMP_REACH: f32 = 180.0;
const REST_SECONDS: f32 = 1.5;
/// The biggafoot's turn: the share of the way, the dead zone and the largest step.
const TURN_FACTOR: f32 = 0.15;
const TURN_DEAD_ZONE: f32 = 5.0;
const TURN_MAX_STEP: f32 = 120.0;
/// Marks of the animations: from here on a stomp can be struck, and here the countdown starts.
const COLLIDABLE_MARK: f32 = 0.35;
const COUNTDOWN_MARK: f32 = 0.9;

/// The run-off: how far, how fast, its turn in degrees per second and its move steps.
const RUN_OFF_DISTANCE: f32 = 1000.0;
const RUN_OFF_SPEED: f32 = 400.0;
const RUN_OFF_TURN: f32 = 100.0;
const RUN_OFF_STEPS: MoveSteps = MoveSteps(0x1005);

/// The wobble of the struck biggafoot: its angle's degrees per second and the depth it swings by;
/// it grows to the whole in a second.
const WOBBLE_SPEED: f32 = 400.0;
const WOBBLE_DEPTH: f32 = -0.2;
/// The morph of the model the wobble drives.
const WOBBLE_MORPH: i32 = 1;

/// The sphere and, behind the biggafoot, the box that keep the players out (the sphere the eggs
/// too); a player the sphere catches is pushed off this way.
const SPHERE_HEIGHT: f32 = 140.0;
const SPHERE_RADIUS: f32 = 160.0;
const SPHERE_MASK: KeepOutMask = KeepOutMask(KeepOutMask::PLAYERS.0 | KeepOutMask::EGGS.0);
const PUSH_KIND: i32 = 9;
const BOX_BEHIND: f32 = -250.0;

/// The throw: how far off the facing, how far ahead and how high the projectile lands, and its
/// speed.
const THROW_ANGLE: f32 = 40.0;
const THROW_DISTANCE: f32 = 100.0;
const THROW_HEIGHT: f32 = 60.0;
const FLIGHT_SPEED: f32 = 1600.0;

/// The camera: who enters the pod, the shots after the projectile and of the run-off, and the fixed
/// one of the last dialog.
const POD_OWNER: PodOwner = PodOwner(0x23);
const THROW_SHOT: i32 = 0x5A;
const THROW_SHOT_FLAGS: PodFlags = PodFlags(PodFlags::FREEZE_PLAYER.0 | PodFlags::HOLD_AT_END.0);
const RUN_OFF_SHOT: i32 = 0x50;
const RUN_OFF_SHOT_FLAGS: PodFlags =
    PodFlags(PodFlags::FREEZE_PLAYER.0 | PodFlags::LETTERBOX_IN_AT_ONCE.0);
const FAREWELL_SHOT: i32 = 0x7F;
/// The replies to the pod: go on, and the shot's work is done.
const POD_GOES_ON: i32 = 3;
const POD_DONE: i32 = 4;

/// The steps of the countdown, a second each.
const COUNTDOWN_STEPS: usize = 4;
const COUNTDOWN_STEP_SECONDS: f32 = 1.0;

/// The animations with sounds, by their asset, and the marks of the sounds.
const WAIT_ANIMATION: i32 = 0x389;
const STOMP_ANIMATION: i32 = 0x38A;
const TURN_ANIMATION: i32 = 0x38B;
const WAIT_SOUND_MARK: f32 = 0.75;
const STOMP_SOUND_MARK: f32 = 0.35;
const TURN_SOUND_MARKS: [f32; 2] = [0.12, 0.62];
/// The sound channels of the projectile's flight and of a strike.
const FLIGHT_CHANNEL: usize = 4;
const STRUCK_CHANNEL: usize = 1;

/// The ROM content of the biggafoot and its projectile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BiggafootData {
    /// `D_80801030_chbiggafoot`: the fixed shots of the countdown's steps.
    pub countdown_shots: [i16; COUNTDOWN_STEPS],
    /// `D_80801038_chbiggafoot`: the reverb of the steps' sound.
    pub countdown_reverbs: [u8; COUNTDOWN_STEPS],
    /// `D_80801224_chbiggafoot`: the sound of a step of the countdown.
    pub countdown_sound: SoundScriptRef,
    /// `D_80801124_chbiggafoot`: the factor of the run-off's speed by the animation's timer.
    pub run_off_curve: Vec<CurvePoint>,
    /// `D_8080113C_chbiggafoot`, `D_80801148_chbiggafoot`: the least and the largest corner of the
    /// box behind the biggafoot.
    pub box_corners: [Vec3; 2],
    /// `D_80801154_chbiggafoot`: the marks of the throw's shot at which the flight is heard.
    pub flight_times: [f32; 2],
    /// `D_8080115C_chbiggafoot`: the projectile's flight.
    pub flight_sound: SoundScriptRef,
    /// `D_80801170_chbiggafoot`: the biggafoot is struck.
    pub struck_sound: SoundScriptRef,
    /// `D_80801188_chbiggafoot`: the framing of the dialog's shot, for a scale of 1.
    pub dialog_shot: [f32; 4],
    /// `D_80801198_chbiggafoot`.
    pub approach: ApproachDialog,
    /// `D_808011B4_chbiggafoot`: a sound of the waiting animation.
    pub wait_sound: SoundScriptRef,
    /// `D_808011D4_`, `D_808011C4_chbiggafoot` and, their marks (the lists without their ends),
    /// `D_808011F4_`, `D_808011E4_chbiggafoot`: the others.
    pub wait_series: [(SoundScriptRef, Vec<f32>); 2],
    /// `D_80801218_chbiggafoot`: the sound of the stomping animation.
    pub stomp_sound: SoundScriptRef,
    /// `D_80801200_chbiggafoot`, `D_80801208_chbiggafoot`: the sounds of the turning animation.
    pub turn_sounds: [SoundScriptRef; 2],
    /// The projectile's content.
    pub projectile: ProjectileData,
}

/// What the biggafoot and its projectile reach of the rest of the game: one method per callee that
/// leaves the content, with the port item and its bound.
pub trait BiggafootServices: ActorWorld {
    /// The frame's time, which the timers and the wobble read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F6438`: whether a player is present, 0 if not (`player::api::queries::is_present`;
    /// bound `PlayersState`).
    fn is_present(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F6478`: whether the actors may notice a player
    /// (`player::lifecycle::queries::is_noticeable`; bound `PlayersState + PlayerWorld +
    /// PlayerCollisionWorld + ManagerWorld`).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5A00`: where a player is (`PlayerWorld::player_position_of`; bound `PlayerWorld`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5BF0`: the centre of a player's model, into `point`, and its radius
    /// (`player::api::queries::add_aim_offset`; bound `PlayersState`).
    fn add_aim_offset(&mut self, player: PlayerSlot, point: &mut Vec3) -> f32;
    /// `func_800F7F98`: freezes a player's input or frees it
    /// (`player::api::actions::set_input_frozen_of`; bound `PlayersState`).
    fn set_input_frozen_of(&mut self, player: PlayerSlot, frozen: bool);
    /// `func_800A9C98`: whether a special sequence runs (`SessionWorld::in_special_sequence`; bound
    /// `SessionWorld`).
    fn in_special_sequence(&mut self) -> bool;
    /// `_glcutDll_entrypoint_20`: whether the ending's cutscene runs
    /// (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `func_800DA298`: a game flag (`ProgressWorld::progress_flag`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a game flag (`ProgressWorld::set_progress_flag`; bound
    /// `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a game flag (`ProgressWorld::clear_progress_flag`; bound
    /// `ProgressWorld`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA3B8`: stores a game flag (`ProgressWorld::store_progress_flag`; bound
    /// `ProgressWorld`).
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `_subaddiemarker_entrypoint_1`: the node props with an id and a selector
    /// (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`).
    fn props_of_id_and_selector(&mut self, id: i32, selector: i32) -> Vec<FoundProp>;
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time in this frame
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101F24`: how far the actor's animation has run, 0 to 1
    /// (`animation::playback::timer`; bound `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_801022E4`: the asset of the animation the actor plays
    /// (`animation::playback::animation_id`; bound `AnimationWorld`).
    fn animation_id(&mut self, actor: ActorIndex) -> i32;
    /// `func_80101FDC`: starts an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80102424`: plays an animation of the kind's table with its flags and makes it the
    /// actor's state (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80102BF8`: turns the actor towards its target yaw (`rotation::turn_yaw`; bound
    /// `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);
    /// `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_80108B04`: queues the message `AFTER_LOOP` for an actor (`spawn::defer_message`;
    /// bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `_sudeflect_entrypoint_0`: keeps the players and the eggs out of a sphere; what it kept out
    /// (`physics::deflect::keep_out_of_sphere`; bound `DeflectWorld`).
    fn keep_out_of_sphere(
        &mut self,
        centre: &Vec3,
        y_offset: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
    /// `_sudeflect_entrypoint_3`: keeps the players out of a turned box
    /// (`physics::deflect::keep_out_of_turned_box`; bound `DeflectWorld`).
    fn keep_out_of_turned_box(
        &mut self,
        position: &Vec3,
        rotation: &Vec3,
        min: &Vec3,
        max: &Vec3,
        mask: KeepOutMask,
    ) -> KeepOutMask;
    /// `_sudeflect_entrypoint_4`: pushes the players the last sphere caught away from a point
    /// (`physics::deflect::push_caught_players`; bound `DeflectWorld`).
    fn push_caught_players(&mut self, kind: i32, from: &Vec3);
    /// `_subaddiedialog_entrypoint_7`: the dialogs of a player who comes near
    /// (`kit::talk::approach`; bound `ApproachWorld`).
    fn approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog)
    -> Option<u32>;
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
    /// `_gcdialogcamera_entrypoint_3`: frames the dialog's shot (`dialog::camera::set_shot_scaled`;
    /// bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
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
    /// `_capod_entrypoint_17`: whether the main camera's node camera has passed a mark
    /// (`pod::main_node_camera_passed`; bound `PodWorld`).
    fn main_node_camera_passed(&mut self, mark: f32) -> bool;
    /// `_capod_entrypoint_20`: starts a fixed camera on the main camera's pod
    /// (`pod::main_start_fixed_camera`; bound `PodWorld`).
    fn main_start_fixed_camera(
        &mut self,
        track: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> i32;
    /// `_dbmorph_entrypoint_3` with `func_800B2768`, `func_80103CB8` and `func_800B2840`: morphs
    /// the vertices the actor is drawn from by the model's morph of an id
    /// (`MorphSection::apply_weights` on `vertices::vertices_with`; bound `ActorWorld + ModelWorld +
    /// ModelRenderWorld`).
    fn morph_model(
        &mut self,
        actor: ActorIndex,
        model: Option<AssetRef>,
        morph: i32,
        weights: &[f32],
    );
    /// `func_801015D0`: the pre-draw step of the standard draw (`model_draw::standard_pre_draw`;
    /// bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_8010D930`: plays a script in a category's channel (`HitWorld::play_in_channel`; bound
    /// `HitWorld`).
    fn play_in_channel(
        &mut self,
        category: usize,
        pan_mode: i32,
        position: &Vec3,
        script: SoundScriptRef,
    );
    /// `_subaddieaudioquick_entrypoint_2`: plays a sound of the actor once at a position
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundScriptRef);
    /// `_subaddieaudioquick_entrypoint_3`: plays a sound once when the actor's animation has passed
    /// a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        time: f32,
    ) -> bool;
    /// `_subaddieaudioquick_entrypoint_4`: plays a sound once when the actor's animation has passed
    /// one of some times (`kit::audio::play_one_shot_at_any`; bound `AnimationWorld +
    /// SoundWorld`).
    fn play_one_shot_at_any(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        times: &[f32],
    ) -> bool;
    /// `func_800C4350`: runs a sound script on a source, a new one for `None`
    /// (`SoundWorld::run_sound_script`; bound `SoundWorld`).
    fn run_sound_script(
        &mut self,
        source: Option<SourceId>,
        position: Option<&Vec3>,
        script: Option<SoundScriptRef>,
    ) -> Option<SourceId>;
    /// `func_800C32C4`: a source's reverb (`SoundWorld::set_source_reverb`; bound `SoundWorld`).
    fn set_source_reverb(&mut self, source: Option<SourceId>, reverb: i32);
    /// `func_800C3BDC`: plays a source (`SoundWorld::play_source`; bound `SoundWorld`).
    fn play_source(&mut self, source: Option<SourceId>);
    /// `func_800BBCB8`: makes an emitter from a script at a position and spawns `count` particles
    /// (`ParticleWorld::create_from_script`; bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `_chexploder_entrypoint_3`: blows an actor up at a position (`exploder::explode`; bound
    /// `ExploderBounds`).
    fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);
    /// `_chexploder_entrypoint_6`: the speed of an exploder's pieces
    /// (`exploder::set_exploder_speed`; bound `ExploderBounds`).
    fn set_exploder_speed(&mut self, exploder: ActorIndex, min: f32, max: f32);
    /// `_chexploder_entrypoint_9`: what an exploder shows of a section of its model
    /// (`exploder::set_exploder_section`; bound `ExploderBounds`).
    fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);
}

/// What the biggafoot's and the projectile's functions need of the world.
pub trait BiggafootWorld: BiggafootServices + ContentWorld {}

impl<W: BiggafootServices + ContentWorld> BiggafootWorld for W {}

/// The kinds of the module: the biggafoot and its projectile.
pub fn biggafoot_kinds<W: BiggafootWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(BIGGAFOOT, entry()), (PROJECTILE, projectile::entry())]
}

/// The biggafoot's entry for the registry.
pub fn entry<W: BiggafootWorld>() -> KindEntry<W> {
    KindEntry {
        data: BIGGAFOOT_DATA,
        info: info::<W>,
    }
}

/// The biggafoot's descriptor: the hooks of this module.
#[doc(alias = "chbiggafoot_entrypoint_0")]
pub fn info<W: BiggafootWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        on_remove: Some(on_remove::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The seconds the current step of the countdown still takes. The run-off keeps its speed in the
/// same word.
fn countdown_timer(motion: &mut Motion) -> &mut f32 {
    &mut motion.speed
}

/// The seconds the player must still stay near before the throw.
fn trigger_timer(motion: &mut Motion) -> &mut f32 {
    &mut motion.vertical
}

/// The biggafoot's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

fn position_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    world.actors().get(actor).position
}

/// Whether the biggafoot has been struck since its last stomp began.
fn is_struck<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

fn set_struck<W: ActorWorld>(world: &mut W, actor: ActorIndex, struck: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(struck);
}

/// The first update: the biggafoot takes its size and finds its home; one that is gone goes. A
/// special sequence starts its story again.
///
/// # Panics
///
/// If the map has no prop for its home.
#[doc(alias = "func_80800018_chbiggafoot")]
pub fn first_update<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(this.scale * SCALE_FACTOR);
    this.target_pitch = this.rotation.y;
    local_mut::<W, Motion>(world, actor).velocity = Vec3::ZERO;
    if world.in_special_sequence() {
        world.set_progress_flag(TALKED);
        world.clear_progress_flag(GONE);
    }
    if world.ending_cutscene_runs() {
        world.play_animation(actor, CUTSCENE);
    } else if world.progress_flag(GONE) {
        world.framework_mut().mark_for_deletion(actor);
        return;
    } else {
        let (id, selector) = HOME_PROP;
        let found = world.props_of_id_and_selector(id, selector);
        let home = found.first().expect("biggafoot: no home prop");
        local_mut::<W, Motion>(world, actor).anchor = home.position;
    }
    *trigger_timer(local_mut(world, actor)) = TRIGGER_SECONDS;
}

/// A frame: what the state asks, the wobble from the hit to the run-off, the players and the eggs
/// kept out, and the sounds of the animation.
#[doc(alias = "func_80800100_chbiggafoot")]
pub fn update<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    time.step_timer(&mut world.actors_mut().get_mut(actor).timer);
    match state_of(world, actor) {
        WAIT => wait(world, actor),
        LISTEN => face_player(world, actor),
        STOMP => stomp(world, actor),
        TURN => {
            let this = world.actors_mut().get_mut(actor);
            this.target_yaw = this.target_pitch;
            world.turn_yaw(actor, TURN_FACTOR, TURN_DEAD_ZONE, TURN_MAX_STEP);
        }
        REACT if world.has_passed(actor, COUNTDOWN_MARK) => start_countdown(world, actor),
        COUNTDOWN => {
            if world.is_stopped(actor) {
                world.play_animation(actor, COUNTDOWN_ON);
            }
            countdown_tick(world, actor);
        }
        COUNTDOWN_ON => countdown_tick(world, actor),
        RUN_OFF => run_off(world, actor),
        _ => {}
    }
    if (REACT.0..CUTSCENE.0).contains(&state_of(world, actor).0) {
        wobble(local_mut(world, actor), time.delta());
    }
    keep_out(world, actor);
    animation_sounds(world, actor);
}

/// On guard: the biggafoot turns to the player. Triggered, it freezes them and turns to throw;
/// else it stomps at them when it can reach them, or talks.
fn wait<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    face_player(world, actor);
    if triggered(world, actor) {
        let main = world.main_player();
        world.set_input_frozen_of(main, true);
        world.play_animation(actor, TURN);
        world.defer_message(actor, 0);
        reset_activity_radius(world, actor, true);
    } else if in_stomp_reach(world, actor) {
        set_struck(world, actor, false);
        world.play_animation(actor, STOMP);
    } else {
        approach_dialog(world, actor);
    }
}

/// The stomp: the biggafoot can be struck from its mark to its end, once.
fn stomp<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    if !is_struck(world, actor) && world.animation_timer(actor) > COLLIDABLE_MARK {
        set_collidable(world, actor, true);
    }
    face_player(world, actor);
    if world.is_stopped(actor) {
        set_collidable(world, actor, false);
        world.start_animation(actor, WAIT);
    }
}

/// The run-off: to the point ahead, with the speed the animation's timer gives.
fn run_off<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let mut motion = *local::<W, Motion>(world, actor);
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = yaw_towards(this, &motion.anchor);
    let progress = world.animation_timer(actor);
    let curve = &world.content().enemies.biggafoot.run_off_curve;
    motion.speed = evaluate(curve, progress) * RUN_OFF_SPEED;
    let max_step = world.frame_time().delta() * RUN_OFF_TURN;
    world.actors_mut().get_mut(actor).turn_yaw_by(max_step);
    world.move_actor(actor, &mut motion, RUN_OFF_STEPS);
    *local_mut(world, actor) = motion;
}

/// One step of the wobble, in the motion's velocity: the angle in z, its swing in y, and in x the
/// level both start from.
fn wobble(motion: &mut Motion, delta: f32) {
    let wobble = &mut motion.velocity;
    wobble.z += delta * WOBBLE_SPEED;
    wobble.y = remap_clamped(sin_degrees(wobble.z), -1.0, 1.0, WOBBLE_DEPTH, 0.0);
    wobble.x = approach(wobble.x, 1.0, delta);
}

/// Keeps the players and the eggs out of the biggafoot, and the players out of the box behind it.
fn keep_out<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let position = position_of(world, actor);
    let caught = world.keep_out_of_sphere(&position, SPHERE_HEIGHT, SPHERE_RADIUS, SPHERE_MASK);
    if caught.has(KeepOutMask::PLAYERS) {
        world.push_caught_players(PUSH_KIND, &position);
    }
    let facing = world.actors().get(actor).target_pitch;
    let mut behind = position;
    add_assign_xz_direction(&mut behind, facing, BOX_BEHIND);
    let rotation = Vec3::new(0.0, facing, 0.0);
    let [min, max] = world.content().enemies.biggafoot.box_corners;
    world.keep_out_of_turned_box(&behind, &rotation, &min, &max, KeepOutMask::PLAYERS);
}

/// The biggafoot goes: no player is near it.
#[doc(alias = "func_808004B0_chbiggafoot")]
pub fn on_remove<W: BiggafootWorld>(world: &mut W, _: ActorIndex) {
    world.clear_progress_flag(PLAYER_NEAR);
}

/// The message hook; 1 for a message the biggafoot handles, the pod's replies for the pod's.
///
/// # Panics
///
/// If the projectile cannot be made, or the throw's shot reports a node without one.
#[doc(alias = "func_808004D4_chbiggafoot")]
pub fn on_message<W: BiggafootWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => on_dialog_ended(world, actor, argument >> 16),
        Message::SHOT_END => {
            if argument != RUN_OFF_SHOT {
                return POD_GOES_ON;
            }
            world.set_progress_flag(GONE);
            world.framework_mut().mark_for_deletion(actor);
            world.main_leave_pod(false);
            return POD_DONE;
        }
        Message::POD_NODE_REACHED => {
            if argument == THROW_SHOT {
                flight_sound(world, actor);
            }
            return POD_GOES_ON;
        }
        Message::STRUCK => on_struck(world, actor),
        Message::PRE_DRAW => {
            let level = local::<W, Motion>(world, actor).velocity;
            let weight = clamp_f32(level.x + level.y, 0.0, 1.0);
            let model = (argument != 0).then_some(AssetRef(argument as u32));
            world.morph_model(actor, model, WOBBLE_MORPH, &[weight; 2]);
            world.standard_pre_draw(actor);
        }
        Message::DIALOG_AIM_YOURSELF => {
            let shot = world.content().enemies.biggafoot.dialog_shot;
            let scale = world.actors().get(actor).scale;
            world.set_shot_scaled(&shot, scale);
        }
        Message::AFTER_LOOP => throw_projectile(world, actor),
        messages::PROJECTILE_LANDED => world.play_animation(actor, REACT),
        _ => return 0,
    }
    1
}

/// The projectile's flight is heard at the marks of its shot.
fn flight_sound<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let projectile = world.actors().get(actor).partner;
    let projectile = projectile.expect("biggafoot: no projectile in the throw's shot");
    let data = &world.content().enemies.biggafoot;
    let (times, sound) = (data.flight_times, data.flight_sound);
    if times
        .into_iter()
        .any(|time| world.main_node_camera_passed(time))
    {
        let projectile = world.actors().of_marker(world.markers(), projectile);
        play_in_channel(world, projectile, FLIGHT_CHANNEL, sound);
    }
}

/// Plays a sound of an actor in a channel, panned when the actor's sounds are positional.
fn play_in_channel<W: BiggafootWorld>(
    world: &mut W,
    actor: ActorIndex,
    channel: usize,
    sound: SoundScriptRef,
) {
    let this = world.actors().get(actor);
    let pan_mode = i32::from(this.territory.sounds_are_positional());
    let position = this.position;
    world.play_in_channel(channel, pan_mode, &position, sound);
}

/// The stomping biggafoot is struck; the first time it says something about it.
fn on_struck<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    set_collidable(world, actor, false);
    set_struck(world, actor, true);
    let sound = world.content().enemies.biggafoot.struck_sound;
    play_in_channel(world, actor, STRUCK_CHANNEL, sound);
    let this = world.actors_mut().get_mut(actor);
    let complained = this.lifecycle.kind_latch_2();
    if !complained {
        this.lifecycle.set_kind_latch_2(true);
        let (marker, position) = (this.marker, this.position);
        world.start_dialog(
            marker,
            STRUCK_DIALOG,
            STRUCK_OPTIONS,
            &position,
            DIALOG_ARGUMENT,
        );
    }
}

/// The throw: the projectile flies from the biggafoot's home to a point before it, the camera goes
/// with it, and the player is free again.
///
/// # Panics
///
/// If the projectile cannot be made.
fn throw_projectile<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let main = world.main_player();
    world.set_input_frozen_of(main, false);
    let this = world.actors().get(actor);
    let marker = this.marker;
    let mut target = this.position;
    add_assign_xz_direction(&mut target, this.target_pitch - THROW_ANGLE, THROW_DISTANCE);
    target.y += THROW_HEIGHT;
    let start = local::<W, Motion>(world, actor).anchor;
    let yaw = truncate_to_i32(yaw_between_points(&start, &target));
    let thrown =
        spawn_at_point(world, PROJECTILE, &start, yaw).expect("biggafoot: projectile spawn failed");
    let seconds = distance(&start, &target) / FLIGHT_SPEED;
    *local_mut(world, thrown) = Flight {
        target,
        seconds,
        start,
    };
    let projectile = world.actors_mut().get_mut(thrown);
    projectile.partner = marker;
    projectile.timer = seconds;
    let projectile = projectile.marker;
    world.actors_mut().get_mut(actor).partner = projectile;
    world.main_enter_pod(marker, POD_OWNER, PodFlags(0));
    world.main_start_node_camera(projectile, THROW_SHOT, THROW_SHOT_FLAGS);
}

/// A dialog is over: the biggafoot rests before its next stomp. After its last one it runs off,
/// after an approach's it waits again.
#[doc(alias = "func_80800840_chbiggafoot")]
pub fn on_dialog_ended<W: BiggafootWorld>(world: &mut W, actor: ActorIndex, dialog: i32) {
    let this = world.actors_mut().get_mut(actor);
    this.timer = REST_SECONDS;
    let marker = this.marker;
    if dialog == FAREWELL as i32 {
        let mut ahead = this.position;
        add_assign_xz_direction(&mut ahead, this.target_pitch, RUN_OFF_DISTANCE);
        local_mut::<W, Motion>(world, actor).anchor = ahead;
        world.play_animation(actor, RUN_OFF);
        world.main_start_node_camera(marker, RUN_OFF_SHOT, RUN_OFF_SHOT_FLAGS);
    } else if dialog != STRUCK_DIALOG as i32 {
        world.play_animation(actor, WAIT);
    }
}

/// The dialogs of a player who comes near.
#[doc(alias = "func_808008D4_chbiggafoot")]
pub fn approach_dialog<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let position = position_of(world, actor);
    let dialog = world.content().enemies.biggafoot.approach;
    world.approach(actor, &position, &dialog);
}

/// Whether the rested biggafoot reaches the player with a stomp.
#[doc(alias = "func_808008FC_chbiggafoot")]
pub fn in_stomp_reach<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if world.actors().get(actor).timer > 0.0 {
        return false;
    }
    let main = world.main_player();
    if !world.is_noticeable(main) {
        return false;
    }
    let mut centre = Vec3::default();
    let radius = world.add_aim_offset(main, &mut centre);
    spheres_overlap(&centre, radius, &position_of(world, actor), STOMP_REACH)
}

/// Turns the biggafoot to the player, if one is present.
#[doc(alias = "func_80800980_chbiggafoot")]
pub fn face_player<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let main = world.main_player();
    if world.is_present(main) != 0 {
        let target = world.player_position(main);
        let this = world.actors_mut().get_mut(actor);
        this.target_yaw = yaw_towards(this, &target);
        world.turn_yaw(actor, TURN_FACTOR, TURN_DEAD_ZONE, TURN_MAX_STEP);
    }
}

/// Whether the biggafoot throws now: the player has stayed near long enough, with the story ready
/// for it. Keeps the flag that says whether the player is near.
#[doc(alias = "func_808009EC_chbiggafoot")]
pub fn triggered<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let position = position_of(world, actor);
    let sense = &world.framework().player_sense;
    let near = sense.noticeable_player_within(&position, NEAR_DISTANCE);
    world.store_progress_flag(PLAYER_NEAR, i32::from(near));
    if !near {
        *trigger_timer(local_mut(world, actor)) = TRIGGER_SECONDS;
        return false;
    }
    let main = world.main_player();
    if !(world.is_noticeable(main) && world.progress_flag(READY) && world.progress_flag(TALKED)) {
        return false;
    }
    let time = *world.frame_time();
    time.step_timer(trigger_timer(local_mut(world, actor)))
}

/// The sounds of the animation the biggafoot plays.
#[doc(alias = "func_80800A9C_chbiggafoot")]
pub fn animation_sounds<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let animation = world.animation_id(actor);
    let position = position_of(world, actor);
    let data = &world.content().enemies.biggafoot;
    match animation {
        WAIT_ANIMATION => {
            let (sound, series) = (data.wait_sound, data.wait_series.clone());
            world.play_one_shot_at(actor, Some(&position), sound, WAIT_SOUND_MARK);
            for (sound, times) in &series {
                world.play_one_shot_at_any(actor, Some(&position), *sound, times);
            }
        }
        TURN_ANIMATION => {
            for (sound, mark) in data.turn_sounds.into_iter().zip(TURN_SOUND_MARKS) {
                world.play_one_shot_at(actor, Some(&position), sound, mark);
            }
        }
        STOMP_ANIMATION => {
            let sound = data.stomp_sound;
            world.play_one_shot_at(actor, Some(&position), sound, STOMP_SOUND_MARK);
        }
        _ => {}
    }
}

/// Shows a fixed shot and freezes the player.
fn show_shot<W: BiggafootWorld>(world: &mut W, actor: ActorIndex, shot: i32) {
    let marker = world.actors().get(actor).marker;
    world.main_start_fixed_camera(marker, shot, PodFlags::FREEZE_PLAYER);
}

/// The first step of the countdown.
#[doc(alias = "func_80800BA4_chbiggafoot")]
pub fn start_countdown<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    world.play_animation(actor, COUNTDOWN);
    let this = world.actors_mut().get_mut(actor);
    this.ids.set_kind_value(0);
    this.partner = None;
    *countdown_timer(local_mut(world, actor)) = COUNTDOWN_STEP_SECONDS;
    let shot = world.content().enemies.biggafoot.countdown_shots[0];
    show_shot(world, actor, i32::from(shot));
    countdown_sound(world, actor);
}

/// A frame of the countdown: each step has its shot and its sound; after the last one the biggafoot
/// says its last dialog.
///
/// # Panics
///
/// If the countdown goes on after its last step (the original reads behind its tables; the state
/// after the last step has no countdown).
#[doc(alias = "func_80800C04_chbiggafoot")]
pub fn countdown_tick<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    if !time.step_timer(countdown_timer(local_mut(world, actor))) {
        return;
    }
    let this = world.actors_mut().get_mut(actor);
    this.ids.set_kind_value(this.ids.kind_value() + 1);
    let step = this.ids.kind_value() as usize;
    if step == COUNTDOWN_STEPS {
        let (marker, position) = (this.marker, this.position);
        show_shot(world, actor, FAREWELL_SHOT);
        world.start_dialog(
            marker,
            FAREWELL,
            FAREWELL_OPTIONS,
            &position,
            DIALOG_ARGUMENT,
        );
        world.play_animation(actor, LAST_DIALOG);
    } else {
        let shot = world.content().enemies.biggafoot.countdown_shots[step];
        show_shot(world, actor, i32::from(shot));
        countdown_sound(world, actor);
        *countdown_timer(local_mut(world, actor)) = COUNTDOWN_STEP_SECONDS;
    }
}

/// The sound of a step of the countdown, with the step's reverb.
///
/// # Panics
///
/// If the step is not one of the countdown's.
#[doc(alias = "func_80800CDC_chbiggafoot")]
pub fn countdown_sound<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let step = world.actors().get(actor).ids.kind_value() as usize;
    let data = &world.content().enemies.biggafoot;
    let (script, reverb) = (data.countdown_sound, data.countdown_reverbs[step]);
    let source = world.run_sound_script(None, None, Some(script));
    world.set_source_reverb(source, i32::from(reverb));
    world.play_source(source);
}
