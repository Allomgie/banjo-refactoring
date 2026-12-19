//! `subsystems::paths::script` (TUs `gl/spline/cs.c` and `gl/spline/funcs.c`): the path scripts. A
//! leaf of the root's `paths` module: the root's [`step_follower`] reaches [`run_script`] through
//! [`PathLeafWorld::run_script`], once per step of a follower that has a script.
//!
//! A path script is a program of timed commands in the level's scripts asset: a timing word, then
//! commands of a time word and an opcode word (the opcode in bits 31 to 16, its argument in bits
//! 15 to 0), some with one or two words more, and the end marker (the opcode word 2). The
//! loader decodes the asset once into [`PathScripts`] (a [`PathScriptCommand`] at every word, see
//! [`PathScriptCommand::decode`]); a script runs from the follower's command index, every command
//! that is due and while no hold stops it.
//!
//! | Original | Rust |
//! |---|---|
//! | `_glsplinecs_entrypoint_0`, `_glsplinenode_entrypoint_0` | [`jiggy_count_hook`] (one body) |
//! | `func_8080002C_glsplinecs` | `set_window_angles` |
//! | `func_80800228_glsplinecs` | `set_window` |
//! | `func_80800310_glsplinecs` | `set_window_speeds` |
//! | `func_808003A8_glsplinecs` | `animation_controller` |
//! | `_glsplinecs_entrypoint_1` | [`run_script`] (with the helpers `run_command`, `script_target`, `focus_on`, `save_elapsed` and one function per long command) |
//! | `_glsplinefuncs_entrypoint_0` | [`find_node`] |
//! | `_glsplinefuncs_entrypoint_1` | [`spawn_path_follower`] |
//!
//! # Equivalence decisions
//!
//! - **The program is decoded at load** (R-4.8): the original reads the asset's words at every
//!   run; the port reads [`PathScripts::command`]. The original still asks the asset cache for
//!   the asset at each run (its age is observable), so [`run_script`] calls
//!   [`PathScriptServices::cached_asset`] and ignores the answer.
//! - **A command index is any word.** Command 42 on the actor itself sets the index to 0 and the
//!   loop then adds 2, so the old program goes on at its word 2; the program of a running loop
//!   stays the one it started with.
//! - **The calls out of the paths** (the animation controller, the dialogs, the camera, the player,
//!   the actors' lookups, the spawn) are the methods of [`PathScriptServices`], which the paths'
//!   unit declares (R-up); the oracle makes each a stub. The root's functions and `bt_core` run.
//! - **Outputs.** [`find_node`] returns an `Option<NodeTarget>` instead of writing five pointers.
//! - **Bit fields.** A store into a bit field keeps the low bits of the value: the argument is
//!   narrowed by the setter.
//!
//! # Glitch candidates (DEVIATIONS rows, reachability unknown)
//!
//! Each stops with a message of its own; the original reads or writes beside a table or through
//! NULL there.
//!
//! - **G3** a script beyond the recorded programs.
//! - **G7** command 21 names a node no path has.
//! - **G9** command 36 names a node on no path ([`spawn_path_follower`]).
//! - **G10** command 36's spawn gives no actor, or the new actor has no follower.
//! - **G11** a follow-target slot beyond the table of 33; an actor without a follower.
//! - **G12** a barrier of 0x80 or more.
//! - **G13** command 11 with the id 0 on a follower without a focus slot.
//! - **G14** commands 10, 42, 43 and 44 on an actor without a follower.
//! - **G15** commands 34 and 35 (and 10, 42, 43, 44) on an empty follow-target slot.
//! - **G16** a program without an end marker, or a command whose words lie behind the asset.
//! - **G17** a script that restarts itself (command 42) at the time 0 again and again: the original
//!   never leaves the loop (the game hangs); the port stops after four runs of every word.
//!
//! Reproduced defined behaviour (DEVIATIONS rows): **R1** command 43 saves the paused actor's
//! elapsed time from the *running* actor's start time; **R2** command 36's spawn takes -9999 as the
//! yaw and the target pitch when the node has no angles; **R4** command 11 with no actor and no
//! prop of the id sets the follower's focus slot without taking it.
//!
//! [`step_follower`]: super::follower::step_follower
//! [`PathLeafWorld::run_script`]: super::registry::PathLeafWorld::run_script

use super::follower::{
    FollowerAngles, FollowerBlend, FollowerHead, FollowerHolds, FollowerOptions,
};
use super::follower::{
    PathFollower, bit_field, follower_mut, set_orientation_mode, with_field, with_flag,
};
use super::registry::{
    PathLeafWorld, PathNode, follow_target, path, set_follow_target, speed_to_end, untested_nodes,
    untested_path_mut,
};
use super::timed_spline::BRANCH_FLAG;
use super::{PathId, PathState};
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::components::AnimationId;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::flags::{FadeState, LifecycleFlags};
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::CubePropRef;
use crate::actors::framework::world::{ActorWorld, AssetRef};
use crate::actors::player::ControlLock;
use crate::subsystems::camera::controller::ControllerMode;
use crate::subsystems::dialog::ScriptDialogHook;
use crate::subsystems::progress::GameFlag;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::spline_path::{arc_length_between, position, set_subtype};
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_render::animation::controller::{Direction, PlaybackType};

/// The unit of a scripted time given in the asset: 4,000,000 per second or per parameter.
const SCRIPT_UNITS: f32 = 4_000_000.0;
/// What a paused actor waits (command 43), in seconds.
const PAUSE_SECONDS: f32 = 1_700_000.0;
/// The yaw or pitch a node target carries when the node has none.
pub(crate) const NO_ANGLE: f32 = -9999.0;
/// The slots of the follow-target table that a script's actor slot can name.
const FOCUS_SLOTS: usize = 7;
/// The intro text's strings the script's command 51 shows.
const SCRIPT_INTRO_STRINGS: u16 = 0x18BC;
/// The intro text's timing row of command 51.
const SCRIPT_INTRO_TIMING: u8 = 2;
/// The intro text's placement of command 51 (the third style of the intro text).
const SCRIPT_INTRO_PLACEMENT: u8 = 2;

/// A program's first word: how its command times count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptTiming(pub i32);

impl ScriptTiming {
    /// Times in ticks of the path clock since the script's start.
    pub const CLOCK: ScriptTiming = ScriptTiming(0x10005);
    /// Times in 4,000,000ths of the follower's parameter.
    pub const PARAMETER: ScriptTiming = ScriptTiming(0x10006);
}

/// A decoded command: the opcode (the opcode word's bits 31 to 16) with its argument (bits 15 to
/// 0) and the extra words it takes. The loader decodes the scripts asset once ([`PathScripts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptOp {
    /// The opcode word 2: the program's end.
    End,
    /// 7: the target yaw.
    TargetYaw(u16),
    /// 8: the target pitch.
    TargetPitch(u16),
    /// 9: the orientation mode.
    OrientationMode(u16),
    /// 10: the follow slot (bits 11 to 6) of the actor in the slot (bits 5 to 0).
    Follow(u16),
    /// 11: a focus slot for the actor or prop of the placement id; 0 gives it back.
    Focus(u16),
    /// 12: the speed class.
    SpeedClass(u16),
    /// 13: lifecycle bit 18.
    LifecycleBit18(u16),
    /// 14: one extra word, the duration in 4,000,000ths of a second.
    PlayAnimation { animation: u16, duration: i32 },
    /// 15: one extra word, the transition's duration in 4,000,000ths of a second.
    AnimationTransition { duration: i32 },
    /// 16: the animation plays once.
    AnimationOnce,
    /// 17: the animation loops.
    AnimationLoop,
    /// 18: the speed that reaches the path's end in the time (quarters of a second).
    SpeedToEnd(u16),
    /// 19: the wait in quarters of a second.
    Wait(u16),
    /// 20: the wait mode (plus 0x69).
    WaitMode(u16),
    /// 21: the actor jumps to the node with the id.
    JumpToNode(u16),
    /// 27: the game flag of the sequence (bits 13 to 0), set with bit 14.
    StoreSequenceFlag(u16),
    /// 28: waits for the sequence's game flag.
    WaitForSequence(u16),
    /// 29: the same, and the flag is cleared when the wait ends.
    WaitForSequenceAndReset(u16),
    /// 30: sets the timed spline's branch flag.
    OpenBranch,
    /// 31: the camera pod's time the follower waits for.
    WaitForPod(u16),
    /// 32: the barrier: decremented unless 0, and waited on.
    Barrier(u16),
    /// 33: the barrier back to its start value.
    ResetBarrier(u16),
    /// 34: marks the marker (the actor's own, or the slot's) for deletion.
    Delete(u16),
    /// 35: the same, and the main camera's mode 2.
    DeleteAndResetCamera(u16),
    /// 36: one extra word (the node id in bits 11 to 0, the follow slot in bits 17 to 12): a
    /// deferred spawn of the actor.
    SpawnFollower { actor: u16, placement: i32 },
    /// 37: the slot names this actor.
    NameActor(u16),
    /// 38: two extra words, the angles' word, then the window's end time.
    AngleWindow { angles: i32, end_time: i32 },
    /// 39: two extra words, the time in quarters of a second, then the window's end time.
    SpeedWindow { quarters: i32, end_time: i32 },
    /// 40: the fade (the argument as a signed halfword: below 0 out, above 0 in).
    Fade(u16),
    /// 41: one extra word, the dialog's packed fields.
    Dialog { dialog: u16, fields: i32 },
    /// 42: starts the script (bits 11 to 0) on the actor of the slot (bits 15 to 12).
    StartScript(u16),
    /// 43: the actor of the slot waits.
    PauseScript(u16),
    /// 44: the actor of the slot stops waiting.
    ResumeScript(u16),
    /// 45: the path's subtype.
    BSpline(u16),
    /// 46: the main player's model byte.
    PlayerModelByte(u16),
    /// 47: the main player's control lock.
    PlayerControl(u16),
    /// 48: lifecycle bit 19.
    LifecycleBit19(u16),
    /// 49: the alpha (the fade stopped).
    Alpha(u16),
    /// 51: an intro text.
    IntroText(u16),
    /// 52: sets game flag 0.
    SetFlagZero,
    /// 53: the main camera's near override.
    CameraNear(u16),
    /// 54: presentation bits 11 to 9.
    PresentationBits(u16),
    /// 55: behaviour bits 3 to 0.
    BehaviourBits(u16),
    /// 56: the actor is deleted at the path's end.
    DeleteAtEnd(u16),
    /// Any other opcode: no effect (the original's `switch` has no default).
    Other { opcode: u16 },
    /// A command whose extra words lie behind the asset's end: running it stops (G16).
    Truncated { opcode: u16 },
}

/// The command that starts at a word: its time word and what its opcode word says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathScriptCommand {
    pub time: i32,
    pub op: ScriptOp,
}

impl PathScriptCommand {
    /// The command that starts at word `index` of the asset's words, or `None` where its time
    /// word or its opcode word lies behind the end. The loader calls it at every word: a
    /// follower's command index is any word.
    pub fn decode(words: &[i32], index: usize) -> Option<PathScriptCommand> {
        let time = *words.get(index)?;
        let opcode_word = *words.get(index + 1)?;
        let extra = |at: usize| words.get(index + at).copied();
        let argument = (opcode_word & 0xFFFF) as u16;
        let opcode = opcode_word >> 16;
        let truncated = ScriptOp::Truncated {
            opcode: opcode as u16,
        };
        let op = match opcode {
            _ if opcode_word == 2 => ScriptOp::End,
            7 => ScriptOp::TargetYaw(argument),
            8 => ScriptOp::TargetPitch(argument),
            9 => ScriptOp::OrientationMode(argument),
            10 => ScriptOp::Follow(argument),
            11 => ScriptOp::Focus(argument),
            12 => ScriptOp::SpeedClass(argument),
            13 => ScriptOp::LifecycleBit18(argument),
            14 => extra(2).map_or(truncated, |duration| ScriptOp::PlayAnimation {
                animation: argument,
                duration,
            }),
            15 => extra(2).map_or(truncated, |duration| ScriptOp::AnimationTransition {
                duration,
            }),
            16 => ScriptOp::AnimationOnce,
            17 => ScriptOp::AnimationLoop,
            18 => ScriptOp::SpeedToEnd(argument),
            19 => ScriptOp::Wait(argument),
            20 => ScriptOp::WaitMode(argument),
            21 => ScriptOp::JumpToNode(argument),
            27 => ScriptOp::StoreSequenceFlag(argument),
            28 => ScriptOp::WaitForSequence(argument),
            29 => ScriptOp::WaitForSequenceAndReset(argument),
            30 => ScriptOp::OpenBranch,
            31 => ScriptOp::WaitForPod(argument),
            32 => ScriptOp::Barrier(argument),
            33 => ScriptOp::ResetBarrier(argument),
            34 => ScriptOp::Delete(argument),
            35 => ScriptOp::DeleteAndResetCamera(argument),
            36 => extra(2).map_or(truncated, |placement| ScriptOp::SpawnFollower {
                actor: argument,
                placement,
            }),
            37 => ScriptOp::NameActor(argument),
            38 => match (extra(2), extra(3)) {
                (Some(angles), Some(end_time)) => ScriptOp::AngleWindow { angles, end_time },
                _ => truncated,
            },
            39 => match (extra(2), extra(3)) {
                (Some(quarters), Some(end_time)) => ScriptOp::SpeedWindow { quarters, end_time },
                _ => truncated,
            },
            40 => ScriptOp::Fade(argument),
            41 => extra(2).map_or(truncated, |fields| ScriptOp::Dialog {
                dialog: argument,
                fields,
            }),
            42 => ScriptOp::StartScript(argument),
            43 => ScriptOp::PauseScript(argument),
            44 => ScriptOp::ResumeScript(argument),
            45 => ScriptOp::BSpline(argument),
            46 => ScriptOp::PlayerModelByte(argument),
            47 => ScriptOp::PlayerControl(argument),
            48 => ScriptOp::LifecycleBit19(argument),
            49 => ScriptOp::Alpha(argument),
            51 => ScriptOp::IntroText(argument),
            52 => ScriptOp::SetFlagZero,
            53 => ScriptOp::CameraNear(argument),
            54 => ScriptOp::PresentationBits(argument),
            55 => ScriptOp::BehaviourBits(argument),
            56 => ScriptOp::DeleteAtEnd(argument),
            _ => ScriptOp::Other {
                opcode: opcode as u16,
            },
        };
        Some(PathScriptCommand { time, op })
    }

    /// The words the command takes beyond its time word and its opcode word.
    pub fn extra_words(&self) -> u32 {
        match self.op {
            ScriptOp::PlayAnimation { .. }
            | ScriptOp::AnimationTransition { .. }
            | ScriptOp::SpawnFollower { .. }
            | ScriptOp::Dialog { .. } => 1,
            ScriptOp::AngleWindow { .. } | ScriptOp::SpeedWindow { .. } => 2,
            _ => 0,
        }
    }
}

/// A program: where it starts in the asset (its timing word) and how its times count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptProgram {
    /// The word index of the timing word.
    pub start: usize,
    pub timing: ScriptTiming,
    /// The program's first command is the timed spline's branch command (the loader's test).
    pub starts_b_spline: bool,
}

/// The level's path scripts, decoded once at load: the command that starts at every word of the
/// asset, and the programs. The root's `PathRegistry` holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathScripts {
    pub commands: Vec<Option<PathScriptCommand>>,
    pub programs: Vec<ScriptProgram>,
}

impl PathScripts {
    /// The program of a follower's script number (from 1).
    ///
    /// # Panics
    ///
    /// For a script the level does not have (G3: the original reads beside the table of
    /// offsets).
    fn program(&self, script: i32) -> &ScriptProgram {
        usize::try_from(script - 1)
            .ok()
            .and_then(|index| self.programs.get(index))
            .unwrap_or_else(|| panic!("paths: script {script} is beyond the recorded programs"))
    }

    /// The command at word `index` of the program `script` (from 1).
    ///
    /// # Panics
    ///
    /// For a script the level does not have (G3) and for a word behind the asset's end (G16).
    pub fn command(&self, script: i32, index: usize) -> &PathScriptCommand {
        let word = self.program(script).start + index;
        self.commands
            .get(word)
            .and_then(Option::as_ref)
            .unwrap_or_else(|| {
                panic!("paths: script {script} has no command at word {index}: it lies behind the asset")
            })
    }

    /// The timing of the program `script` (from 1).
    ///
    /// # Panics
    ///
    /// For a script the level does not have (G3).
    pub fn timing(&self, script: i32) -> ScriptTiming {
        self.program(script).timing
    }
}

/// A node found by its id (`_glsplinefuncs_entrypoint_0`'s outputs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeTarget {
    pub path: PathId,
    pub t: f32,
    pub position: Vec3,
    /// The node's yaw and pitch for a control node of orientation mode 7; -9999.0 each
    /// otherwise (the original's marker).
    pub yaw: f32,
    pub pitch: f32,
}

/// What the scripts and the node events call outside the paths (R-up: the caller declares the
/// method). The oracle makes each a stub; the concrete world forwards each to the function it
/// is named after.
pub trait PathScriptServices: Sized {
    /// `func_800D035C`: the collected count of a category of collectibles.
    fn collected_count(&mut self, category: i32) -> i32;
    /// `func_800DA3B8`: stores a game flag from any value (non-zero sets).
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `func_800DA544`: sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800C04C8`: a scripted dialog while dialogs may start, else 0.
    fn start_script_dialog(
        &mut self,
        dialog: i32,
        first: i32,
        second: i32,
        third: i32,
        hook: Option<ScriptDialogHook<Self>>,
    ) -> i32;
    /// `_seqdat_entrypoint_0`: the animation of a cutscene script's index; 0 when `suppress`.
    fn sequence_animation(&mut self, index: i32, suppress: bool) -> i32;
    /// `_chintrotext_entrypoint_1`: an intro text. `placement` is the intro text's style (the
    /// script passes 2).
    fn show_intro_text(&mut self, strings: u16, index: u16, timing: u8, placement: u8);
    /// `func_80108474`: spawns an actor at a point with a yaw.
    fn spawn_at_point(
        &mut self,
        actor_id: ActorId,
        position: &Vec3,
        yaw: i32,
    ) -> Option<ActorIndex>;
    /// `_chbaddiesetup_entrypoint_3`: queues a deferred call of a hook with its words.
    fn defer(&mut self, hook: DeferredHook<Self>, words: &[u32]);
    /// `func_800D674C`: the cached asset of an id (its age is observable).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800FFA88`: marks a marker for deletion.
    fn mark_marker_for_deletion(&mut self, marker: MarkerId);
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `_subaddiefind_entrypoint_12`: the actor with a placement id.
    fn actor_by_placement(&mut self, placement: i32) -> Option<ActorIndex>;
    /// `_gccubesearch_entrypoint_17`: the cube prop with a placement id.
    fn cube_prop_by_placement(&mut self, placement: i32) -> Option<CubePropRef>;
    /// `_gspropctrl_entrypoint_10`: the position of a cube prop. The original passes the address
    /// of the position of the focus slot `slot` for the callee to fill.
    fn cube_prop_position(&mut self, prop: CubePropRef, slot: usize) -> ShortVec3;
    /// `func_800A50B0`: the main camera's mode.
    fn set_main_camera_mode(&mut self, mode: ControllerMode);
    /// `func_8008FFE8` and `func_8010FD38`: the main camera's near override.
    fn set_main_camera_near_override(&mut self, near: f32);
    /// `func_80090708`: the main player's control lock.
    fn set_main_player_control_lock(&mut self, lock: ControlLock);
    /// `func_8009086C`: the main player's model byte. The original passes the command's whole
    /// argument; the callee keeps what it needs.
    fn set_main_player_model_byte(&mut self, value: u16);
    /// `_subaddiefade_entrypoint_1`: the actor's alpha, the fade stopped.
    fn set_alpha_and_stop_fade(&mut self, actor: ActorIndex, alpha: u32);
    /// `func_80104248`: the actor's animation controller, if it has one.
    fn animation_of(&mut self, actor: ActorIndex) -> Option<AnimationId>;
    /// `func_801042B8`: gives the actor a new controller.
    fn acquire_animation(&mut self, actor: ActorIndex) -> AnimationId;
    /// `anctrl_reset`.
    fn reset_animation(&mut self, controller: AnimationId);
    /// `anctrl_setIndex`.
    fn set_animation_index(&mut self, controller: AnimationId, index: i16);
    /// `anctrl_setDuration`.
    fn set_animation_duration(&mut self, controller: AnimationId, seconds: f32);
    /// `func_8008B188`.
    fn set_animation_direction(&mut self, controller: AnimationId, direction: Direction);
    /// `anctrl_start`.
    fn start_animation(&mut self, controller: AnimationId);
    /// `func_8008B10C`: the animation object's timer.
    fn set_animation_timer(&mut self, controller: AnimationId, timer: f32);
    /// `func_8008B1C8`: the transition's duration.
    fn set_animation_transition(&mut self, controller: AnimationId, seconds: f32);
    /// `anctrl_setPlaybackType`.
    fn set_animation_playback(&mut self, controller: AnimationId, playback: PlaybackType);
    /// `func_80101D4C` and `func_80101D7C`: the playback type of the actor's controller.
    fn set_actor_playback(&mut self, actor: ActorIndex, playback: PlaybackType);
}

/// What the scripts and the node events need of a world: the paths' state, the actors, the
/// root's up-calls (the sequence's game flag) and [`PathScriptServices`].
pub trait PathScriptWorld: PathState + ActorWorld + PathLeafWorld + PathScriptServices {}

impl<W> PathScriptWorld for W where W: PathState + ActorWorld + PathLeafWorld + PathScriptServices {}

impl FollowerHead {
    /// Stores the script in bits 31 to 24 (its low byte).
    pub fn set_script(&mut self, script: u8) {
        self.0 = with_field(self.0, 24, 8, u32::from(script));
    }

    /// Stores the command's word index in bits 23 to 11 (its low 13 bits).
    pub fn set_command(&mut self, command: u32) {
        self.0 = with_field(self.0, 11, 13, command);
    }
}

impl FollowerOptions {
    /// Bits 31 to 17: the animation (a cutscene animation index).
    pub fn animation(self) -> u32 {
        bit_field(self.0, 17, 15)
    }

    /// Stores the animation in bits 31 to 17 (its low 15 bits).
    pub fn set_animation(&mut self, animation: u32) {
        self.0 = with_field(self.0, 17, 15, animation);
    }

    /// Stores the wait mode in bits 12 to 9 (its low four bits).
    pub fn set_wait_mode(&mut self, mode: u32) {
        self.0 = with_field(self.0, 9, 4, mode);
    }
}

impl FollowerHolds {
    /// Stores bit 28: the last control node's link bit.
    pub fn set_node_link_bit(&mut self, on: bool) {
        self.0 = with_field(self.0, 28, 1, u32::from(on));
    }

    /// Stores the travel mode in bits 27 to 26 (its low two bits).
    pub fn set_travel_mode(&mut self, mode: u32) {
        self.0 = with_field(self.0, 26, 2, mode);
    }
}

impl FollowerAngles {
    /// Stores the yaw at the window's end in bits 31 to 23 (its low nine bits).
    pub fn set_yaw_end(&mut self, degrees: u32) {
        self.0 = with_field(self.0, 23, 9, degrees);
    }

    /// Stores the yaw at the window's start in bits 22 to 14.
    pub fn set_yaw_start(&mut self, degrees: u32) {
        self.0 = with_field(self.0, 14, 9, degrees);
    }

    /// Stores the pitch at the window's start in bits 13 to 5.
    pub fn set_pitch_start(&mut self, degrees: u32) {
        self.0 = with_field(self.0, 5, 9, degrees);
    }
}

impl FollowerBlend {
    /// Stores the blend mode in bits 30 to 29 (its low two bits).
    pub fn set_blend_mode(&mut self, mode: u32) {
        self.0 = with_field(self.0, 29, 2, mode);
    }

    /// Stores the pitch at the window's end in bits 28 to 20.
    pub fn set_pitch_end(&mut self, degrees: u32) {
        self.0 = with_field(self.0, 20, 9, degrees);
    }
}

impl LifecycleFlags {
    /// Sets or clears bit 18, which only the path scripts write (command 13); no reader has a
    /// name for it yet (Q-4dL8-13).
    pub fn set_script_bit_18(&mut self, on: bool) {
        self.0 = with_flag(self.0, 18, on);
    }

    /// Sets or clears bit 19, which only the path scripts write (command 48); no reader has a
    /// name for it yet (Q-4dL8-13).
    pub fn set_script_bit_19(&mut self, on: bool) {
        self.0 = with_flag(self.0, 19, on);
    }
}

/// The follower of an actor to change, or the stop of the original on its NULL (G11, G14).
pub(crate) fn follower_of<'w, W: ActorWorld + PathState>(
    world: &'w mut W,
    actor: ActorIndex,
    who: &'static str,
) -> &'w mut PathFollower {
    follower_mut(world, actor)
        .unwrap_or_else(|| panic!("paths: {who} on an actor without a follower"))
}

/// Sets the actor's fade: the state in the presentation flags, the fade's speed and a progress of
/// 0 in the first two words of its local block.
pub(crate) fn set_fade(actor: &mut Actor, state: FadeState, speed: f32) {
    actor.presentation.set_fade_state(state);
    actor.local_raw_mut()[0..4].copy_from_slice(&speed.to_be_bytes());
    actor.local_raw_mut()[4..8].copy_from_slice(&0.0f32.to_be_bytes());
}

/// The scripted dialog's hook: the collected count of category 1. The original has no `return`
/// and hands out what the callee left.
#[doc(alias = "glsplinecs_entrypoint_0")]
#[doc(alias = "glsplinenode_entrypoint_0")]
pub fn jiggy_count_hook<W: PathScriptServices>(
    world: &mut W,
    _first: i32,
    _second: i32,
    _third: i32,
) -> i32 {
    world.collected_count(1)
}

/// The angle window's ends: the start angles come from the actor's rotation (to nine bits), the
/// end angles from the command's word; the target angles become the start angles. The pitch's
/// conversion stops after the yaw's two stores for a pitch the console cannot convert.
///
/// # Panics
///
/// For a rotation the console cannot convert to an integer (a float trap), and for an actor
/// without a follower (G11).
#[doc(alias = "func_8080002C_glsplinecs")]
pub fn set_window_angles<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, angles: i32) {
    let rotation = world.actors().get(actor).rotation;
    let yaw_start = truncate_to_u32(rotation.y);
    let follower = follower_of(world, actor, "set_window_angles");
    follower.angles.set_yaw_start(yaw_start);
    follower.angles.set_yaw_end(((angles >> 16) & 0x1FF) as u32);
    let pitch_start = truncate_to_u32(rotation.x);
    follower.angles.set_pitch_start(pitch_start);
    follower.blend.set_pitch_end((angles & 0x1FF) as u32);
    let (yaw, pitch) = (follower.angles.yaw_start(), follower.angles.pitch_start());
    let actor = world.actors_mut().get_mut(actor);
    actor.target_yaw = yaw as f32;
    actor.target_pitch = pitch as f32;
}

/// The window's blend mode, and its start and end: on the parameter (`PARAMETER` timing) or on
/// the clock (`CLOCK`); another timing leaves the window alone.
///
/// # Panics
///
/// For an actor without a follower (G11).
#[doc(alias = "func_80800228_glsplinecs")]
pub fn set_window<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    end_time: i32,
    mode: u32,
    timing: ScriptTiming,
    command_time: i32,
) {
    let clock = world.paths().registry.clock;
    let follower = follower_of(world, actor, "set_window");
    follower.blend.set_blend_mode(mode);
    if timing == ScriptTiming::PARAMETER {
        follower.window_start = follower.t;
        follower.window_end = end_time as f32 / SCRIPT_UNITS;
        follower.blend.set_on_clock(false);
    } else if timing == ScriptTiming::CLOCK {
        follower.window_start = clock;
        follower.window_end = clock + command_time as f32;
        follower.blend.set_on_clock(true);
    }
}

/// The speed window's speeds: from the current speed to the one that covers the rest of the path
/// from the window's end in the time.
///
/// # Panics
///
/// For an actor without a follower (G11) or a follower without a path.
#[doc(alias = "func_80800310_glsplinecs")]
pub fn set_window_speeds<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    end_time: i32,
    quarters: i32,
) {
    let follower = follower_of(world, actor, "set_window_speeds");
    follower.start_speed = follower.speed;
    let route = follower.head.path();
    let route = path(&world.paths().registry, route)
        .unwrap_or_else(|| panic!("paths: a speed window on a follower without a path"));
    let length = arc_length_between(
        route.subtype,
        &route.points,
        end_time as f32 / SCRIPT_UNITS,
        1.0,
    );
    follower_of(world, actor, "set_window_speeds").end_speed = length / (quarters as f32 * 0.25);
}

/// The actor's animation controller, taken and reset if it has none.
#[doc(alias = "func_808003A8_glsplinecs")]
pub fn animation_controller<W: PathScriptServices>(
    world: &mut W,
    actor: ActorIndex,
) -> AnimationId {
    match world.animation_of(actor) {
        Some(controller) => controller,
        None => {
            let controller = world.acquire_animation(actor);
            world.reset_animation(controller);
            controller
        }
    }
}

/// Whether a hold stops the script: a wait, a wait mode, a sequence, a barrier or a pod time.
fn held(follower: &PathFollower) -> bool {
    follower.wait != 0.0
        || follower.options.wait_mode() != 0
        || follower.holds.sequence() != 0
        || follower.holds.event() != 0
        || follower.cap > 0.0
}

/// Runs the commands of `actor`'s script that are due, unless a hold is active: stops at the first
/// command not due, at a hold, or at the end marker, which ends the script.
///
/// # Panics
///
/// For a script beyond the recorded programs (G3), in the commands' G rows, for an actor
/// without a follower (G11) and for a script that never leaves its loop (G17).
#[doc(alias = "glsplinecs_entrypoint_1")]
pub fn run_script<W: PathScriptWorld>(world: &mut W, actor: ActorIndex) {
    let program = i32::from(follower_of(world, actor, "run_script").head.script());
    let asset = world.paths().registry.script_asset;
    world.cached_asset(asset as u16);
    let timing = world.paths().registry.scripts.timing(program);
    let clock = world.paths().registry.clock;
    let follower = follower_of(world, actor, "run_script");
    if follower.head.command() == 0 {
        follower.head.set_command(1);
    }
    if held(follower) {
        return;
    }
    if follower.saved_elapsed != 0.0 {
        if timing == ScriptTiming::CLOCK {
            follower.start_time = clock - follower.saved_elapsed;
        }
        follower.saved_elapsed = 0.0;
    }
    let limit = 4 * world.paths().registry.scripts.commands.len() + 16;
    let mut executed = 0usize;
    loop {
        let follower = follower_of(world, actor, "run_script");
        let (index, start, t) = (
            follower.head.command() as usize,
            follower.start_time,
            follower.t,
        );
        let command = *world.paths().registry.scripts.command(program, index);
        let due = if timing == ScriptTiming::CLOCK {
            command.time as f32 <= clock - start
        } else if timing == ScriptTiming::PARAMETER {
            command.time as f32 / SCRIPT_UNITS <= t
        } else {
            false
        };
        if command.op == ScriptOp::End || !due || held(follower_of(world, actor, "run_script")) {
            break;
        }
        executed += 1;
        assert!(
            executed <= limit,
            "paths: a script runs its commands without an end"
        );
        run_command(world, actor, timing, &command);
        let follower = follower_of(world, actor, "run_script");
        let next = follower.head.command() + 2 + command.extra_words();
        follower.head.set_command(next);
    }
    let index = follower_of(world, actor, "run_script").head.command() as usize;
    if world.paths().registry.scripts.command(program, index).op == ScriptOp::End {
        let follower = follower_of(world, actor, "run_script");
        follower.head.set_script(0);
        follower.head.set_command(0);
        follower.start_time = 0.0;
        follower.saved_elapsed = 0.0;
    }
}

/// One command (its extra words are skipped by the caller).
///
/// # Panics
///
/// In the commands' G rows.
fn run_command<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    timing: ScriptTiming,
    command: &PathScriptCommand,
) {
    match command.op {
        ScriptOp::TargetYaw(a) => set_target_angle(world, actor, a, true),
        ScriptOp::TargetPitch(a) => set_target_angle(world, actor, a, false),
        ScriptOp::OrientationMode(a) => set_orientation_mode(world, actor, i32::from(a)),
        ScriptOp::Follow(a) => follow(world, actor, a),
        ScriptOp::Focus(a) => focus_on(world, actor, i32::from(a)),
        ScriptOp::SpeedClass(a) => {
            follower_of(world, actor, "run_script")
                .holds
                .set_speed_class(u32::from(a));
        }
        ScriptOp::LifecycleBit18(a) => world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_script_bit_18(a != 0),
        ScriptOp::PlayAnimation {
            animation,
            duration,
        } => play_animation(world, actor, animation, duration),
        ScriptOp::AnimationTransition { duration } => {
            let controller = animation_controller(world, actor);
            world.set_animation_transition(controller, duration as f32 / SCRIPT_UNITS);
        }
        ScriptOp::AnimationOnce => {
            let controller = animation_controller(world, actor);
            world.set_animation_playback(controller, PlaybackType::Once);
        }
        ScriptOp::AnimationLoop => {
            let controller = animation_controller(world, actor);
            world.set_animation_playback(controller, PlaybackType::Loop);
        }
        ScriptOp::SpeedToEnd(a) => {
            let follower = follower_of(world, actor, "run_script");
            let (route, t) = (follower.head.path(), follower.t);
            let speed = speed_to_end(&world.paths().registry, route, t, i32::from(a));
            follower_of(world, actor, "run_script").speed = speed;
        }
        ScriptOp::Wait(a) => {
            follower_of(world, actor, "run_script").wait = f32::from(a) * 0.25;
            save_elapsed(world, actor, timing);
        }
        ScriptOp::WaitMode(a) => {
            follower_of(world, actor, "run_script")
                .options
                .set_wait_mode(i32::from(a).wrapping_sub(0x69) as u32);
            save_elapsed(world, actor, timing);
        }
        ScriptOp::JumpToNode(a) => jump_to_node(world, actor, i32::from(a)),
        ScriptOp::StoreSequenceFlag(a) => {
            let flag = world.sequence_flag(i32::from(a & 0x3FFF));
            world.store_progress_flag(flag, i32::from(a & 0x4000 != 0));
        }
        ScriptOp::WaitForSequence(a) => wait_for_sequence(world, actor, timing, a, false),
        ScriptOp::WaitForSequenceAndReset(a) => wait_for_sequence(world, actor, timing, a, true),
        ScriptOp::OpenBranch => world.set_progress_flag(BRANCH_FLAG),
        ScriptOp::WaitForPod(a) => follower_of(world, actor, "run_script").cap = f32::from(a),
        ScriptOp::Barrier(a) => barrier(world, actor, timing, a),
        ScriptOp::ResetBarrier(a) => {
            let registry = &mut world.paths_mut().registry;
            let start = *registry
                .barrier_starts
                .get(usize::from(a))
                .unwrap_or_else(|| panic!("paths: barrier {a} is beyond the table"));
            registry.barriers[usize::from(a)] = start;
        }
        ScriptOp::Delete(a) => {
            let marker = actor_marker(world, actor, a, "delete");
            world.mark_marker_for_deletion(marker);
        }
        ScriptOp::DeleteAndResetCamera(a) => {
            let marker = actor_marker(world, actor, a, "delete");
            world.mark_marker_for_deletion(marker);
            world.set_main_camera_mode(ControllerMode::DYNAMIC);
        }
        ScriptOp::SpawnFollower {
            actor: id,
            placement,
        } => {
            let route = follower_of(world, actor, "run_script").head.path();
            world.defer(
                spawn_path_follower::<W>,
                &[u32::from(id), placement as u32, route.0 as u32],
            );
        }
        ScriptOp::NameActor(a) => set_follow_target(world, actor, usize::from(a)),
        ScriptOp::AngleWindow { angles, end_time } => {
            set_window(world, actor, end_time, 1, timing, command.time);
            set_window_angles(world, actor, angles);
        }
        ScriptOp::SpeedWindow { quarters, end_time } => {
            set_window(world, actor, end_time, 2, timing, command.time);
            set_window_speeds(world, actor, end_time, quarters);
        }
        ScriptOp::Fade(a) => fade(world, actor, a),
        ScriptOp::Dialog { dialog, fields } => {
            world.start_script_dialog(
                i32::from(dialog),
                (fields >> 24) & 0x3F,
                fields & 0xFFFF,
                (fields >> 16) & 0xF,
                Some(jiggy_count_hook::<W>),
            );
        }
        ScriptOp::StartScript(a) => start_script(world, actor, a),
        ScriptOp::PauseScript(a) => {
            let target = script_target(world, actor, u32::from(a), "pause");
            let saved =
                world.paths().registry.clock - follower_of(world, actor, "run_script").start_time;
            let follower = follower_of(world, target, "pause");
            follower.wait = PAUSE_SECONDS;
            if timing == ScriptTiming::CLOCK {
                follower.saved_elapsed = saved;
            }
        }
        ScriptOp::ResumeScript(a) => {
            let target = script_target(world, actor, u32::from(a), "resume");
            follower_of(world, target, "resume").wait = 0.0;
        }
        ScriptOp::BSpline(a) => {
            let route = follower_of(world, actor, "run_script").head.path();
            set_subtype(
                &mut untested_path_mut(&mut world.paths_mut().registry, route).subtype,
                i32::from(a != 0),
            );
        }
        ScriptOp::PlayerModelByte(a) => world.set_main_player_model_byte(a),
        ScriptOp::PlayerControl(a) => world.set_main_player_control_lock(if a != 0 {
            ControlLock::NONE
        } else {
            ControlLock::LISTENING
        }),
        ScriptOp::LifecycleBit19(a) => world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_script_bit_19(a & 1 != 0),
        ScriptOp::Alpha(a) => world.set_alpha_and_stop_fade(actor, u32::from(a)),
        ScriptOp::IntroText(a) => world.show_intro_text(
            SCRIPT_INTRO_STRINGS,
            a,
            SCRIPT_INTRO_TIMING,
            SCRIPT_INTRO_PLACEMENT,
        ),
        ScriptOp::SetFlagZero => world.set_progress_flag(GameFlag(0)),
        ScriptOp::CameraNear(a) => {
            world.set_main_camera_near_override(if a != 0 { 5.0 } else { 0.0 });
        }
        ScriptOp::PresentationBits(a) => world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_blink_step(u32::from(a)),
        ScriptOp::BehaviourBits(a) => world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_draw_mode(i32::from(a)),
        ScriptOp::DeleteAtEnd(a) => super::follower::set_delete_at_end(world, actor, a & 1 != 0),
        ScriptOp::End | ScriptOp::Other { .. } => {}
        ScriptOp::Truncated { opcode } => {
            panic!("paths: command {opcode} has words behind the asset's end")
        }
    }
}

/// Commands 7 and 8: the target yaw or pitch becomes the argument, unless the follower faces the
/// player, follows a slot or has a focus, and only while it interpolates that angle.
fn set_target_angle<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, a: u16, yaw: bool) {
    let follower = follower_of(world, actor, "run_script");
    let interpolates = if yaw {
        follower.options.interpolates_yaw()
    } else {
        follower.options.interpolates_pitch()
    };
    if !follower.options.faces_player()
        && follower.holds.follow() == 0
        && follower.options.focus() == 0
        && interpolates
    {
        let target = world.actors_mut().get_mut(actor);
        if yaw {
            target.target_yaw = f32::from(a);
        } else {
            target.target_pitch = f32::from(a);
        }
    }
}

/// Command 10: the follow slot (bits 11 to 6) of the actor in the slot (bits 5 to 0); the focus
/// and both interpolations are cleared.
fn follow<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, a: u16) {
    let target = script_target(world, actor, u32::from(a & 0x3F), "follow");
    let follower = follower_of(world, target, "follow");
    follower.holds.set_follow(u32::from((a >> 6) & 0x3F));
    follower.options.set_focus(0);
    follower.options.set_faces_player(false);
    follower.options.set_interpolates_yaw(false);
    follower.options.set_interpolates_pitch(false);
}

/// The actor a script command names by a follow-target slot: slot 0 is the actor itself.
///
/// # Panics
///
/// For a slot beyond the table (G11) and an empty slot (G15).
fn script_target<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    slot: u32,
    who: &'static str,
) -> ActorIndex {
    if slot == 0 {
        return actor;
    }
    let marker = follow_target(world, slot as usize)
        .unwrap_or_else(|| panic!("paths: command {who} names the empty follow slot {slot}"));
    world.actor_of_marker(marker)
}

/// The marker commands 34 and 35 delete: the actor's own for the slot 0, else the slot's.
fn actor_marker<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    slot: u16,
    who: &'static str,
) -> MarkerId {
    let marker = if slot == 0 {
        world.actors().get(actor).marker
    } else {
        follow_target(world, usize::from(slot))
    };
    marker.unwrap_or_else(|| panic!("paths: command {who} names the empty follow slot {slot}"))
}

/// Command 11: the first free focus slot takes the actor or the cube prop with the placement id;
/// the id 0 gives the follower's slot back.
///
/// # Panics
///
/// For the id 0 on a follower without a focus slot (G13) and for a registry that has fewer focus
/// slots than the loader makes.
fn focus_on<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, placement: i32) {
    if placement == 0 {
        let follower = follower_of(world, actor, "run_script");
        let slot = follower.options.focus();
        follower.options.set_focus(0);
        let index = slot.checked_sub(1).unwrap_or_else(|| {
            panic!("paths: command 11 frees the focus slot of a follower that has none")
        });
        world
            .paths_mut()
            .registry
            .focus
            .get_mut(index as usize)
            .unwrap_or_else(|| panic!("paths: focus {slot} is beyond the slots"))
            .in_use = false;
        return;
    }
    let target = world.actor_by_placement(placement);
    let prop = if target.is_none() {
        world.cube_prop_by_placement(placement)
    } else {
        None
    };
    let follower = follower_of(world, actor, "run_script");
    follower.holds.set_follow(0);
    follower.options.set_faces_player(false);
    follower.options.set_interpolates_yaw(false);
    follower.options.set_interpolates_pitch(false);
    for index in 0..FOCUS_SLOTS {
        let taken = world
            .paths()
            .registry
            .focus
            .get(index)
            .unwrap_or_else(|| panic!("paths: the registry has no focus slot {index}"))
            .in_use;
        if taken {
            continue;
        }
        follower_of(world, actor, "run_script")
            .options
            .set_focus(index as u32 + 1);
        if let Some(target) = target {
            let marker = world.actors().get(target).marker;
            let slot = &mut world.paths_mut().registry.focus[index];
            slot.in_use = true;
            slot.fixed = false;
            slot.marker = marker;
        } else if let Some(prop) = prop {
            let position = world.cube_prop_position(prop, index);
            let slot = &mut world.paths_mut().registry.focus[index];
            slot.in_use = true;
            slot.fixed = true;
            slot.position = position;
        }
        break;
    }
}

/// Command 14: the animation of the cutscene index, started forward with the duration.
fn play_animation<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    animation: u16,
    duration: i32,
) {
    let controller = animation_controller(world, actor);
    follower_of(world, actor, "run_script").animation_duration = duration as f32 / SCRIPT_UNITS;
    let sequence = world.sequence_animation(i32::from(animation), false);
    let follower = follower_of(world, actor, "run_script");
    follower.options.set_animation(sequence as u32);
    let (index, seconds) = (follower.options.animation(), follower.animation_duration);
    world.set_animation_index(controller, index as i16);
    world.set_animation_duration(controller, seconds);
    world.set_animation_direction(controller, Direction::Forward);
    world.start_animation(controller);
    world.set_animation_timer(controller, 0.00001);
}

/// Command 21: the actor jumps to the node with the id.
///
/// # Panics
///
/// For a node no path has (G7).
fn jump_to_node<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, id: i32) {
    let current = follower_of(world, actor, "run_script").head.path();
    let target = find_node(world, id, current)
        .unwrap_or_else(|| panic!("paths: command 21 names a node no path has"));
    let follower = follower_of(world, actor, "run_script");
    follower.head.set_path(target.path);
    follower.t = target.t;
    world.actors_mut().get_mut(actor).position = target.position;
}

/// Commands 28 and 29: the sequence hold, and whether its game flag is cleared afterwards.
fn wait_for_sequence<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    timing: ScriptTiming,
    a: u16,
    reset: bool,
) {
    let follower = follower_of(world, actor, "run_script");
    follower.holds.set_sequence(u32::from(a) + 1);
    follower.holds.set_reset_sequence(reset);
    save_elapsed(world, actor, timing);
}

/// Command 32: the barrier is decremented unless it is 0, and the follower waits on it.
///
/// # Panics
///
/// For a barrier of 0x80 or more (G12).
fn barrier<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, timing: ScriptTiming, a: u16) {
    let count = world
        .paths_mut()
        .registry
        .barriers
        .get_mut(usize::from(a))
        .unwrap_or_else(|| panic!("paths: barrier {a} is beyond the table"));
    if *count != 0 {
        *count -= 1;
    }
    follower_of(world, actor, "run_script")
        .holds
        .set_event(u32::from(a) + 1);
    save_elapsed(world, actor, timing);
}

/// Command 40: the fade. The argument is a signed halfword: below 0 fades out, above 0 in, 0
/// none; the speed is its magnitude in quarters.
fn fade<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, a: u16) {
    let value = i32::from(a as i16);
    let state = match value {
        ..0 => FadeState::OutAndDelete,
        0 => FadeState::None,
        _ => FadeState::In,
    };
    let speed = if value != 0 {
        value.abs() as f32 * 0.25
    } else {
        0.0
    };
    set_fade(world.actors_mut().get_mut(actor), state, speed);
}

/// Command 42: starts the script (bits 11 to 0) on the actor of the slot (bits 15 to 12) from
/// the clock.
fn start_script<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, a: u16) {
    let target = script_target(world, actor, u32::from((a >> 12) & 0x3F), "start");
    let clock = world.paths().registry.clock;
    let follower = follower_of(world, target, "start");
    follower.head.set_script((a & 0xFFF) as u8);
    follower.start_time = clock;
    follower.head.set_command(0);
    follower.saved_elapsed = 0.0;
}

/// The holds that start a wait save the elapsed time (clock timing only).
fn save_elapsed<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, timing: ScriptTiming) {
    if timing == ScriptTiming::CLOCK {
        let clock = world.paths().registry.clock;
        let follower = follower_of(world, actor, "run_script");
        follower.saved_elapsed = clock - follower.start_time;
    }
}

/// The node with the id: on the path `current` first (unless it is -1), then on the other paths
/// in order of their ids; `None` if no path has it. The yaw and the pitch are the node's for a
/// control node of orientation mode 7, else -9999.0.
///
/// # Panics
///
/// For a `current` path the registry does not have.
#[doc(alias = "glsplinefuncs_entrypoint_0")]
pub fn find_node<W: PathState>(world: &mut W, id: i32, current: PathId) -> Option<NodeTarget> {
    let registry = &world.paths().registry;
    let on_path = |route: PathId| {
        untested_nodes(registry, route)
            .iter()
            .find(|node| node.link.id() as i32 == id)
            .map(|node| node_target(registry, route, node))
    };
    if current.0 != -1
        && let Some(found) = on_path(current)
    {
        return Some(found);
    }
    (0..registry.paths.len() as i32)
        .filter(|&index| index != current.0)
        .find_map(|index| on_path(PathId(index)))
}

/// The target a node makes: its path, parameter and position, and its angles if it is a control
/// node of the orientation mode 7.
fn node_target(
    registry: &super::registry::PathRegistry,
    route: PathId,
    node: &PathNode,
) -> NodeTarget {
    let (mut yaw, mut pitch) = (NO_ANGLE, NO_ANGLE);
    if node.control.timed() && !node.action.is_action() && node.control.orientation_mode() == 7 {
        yaw = node.action.yaw() as f32;
        pitch = node.control.pitch() as f32;
    }
    let curve = path(registry, route).expect("a path with nodes");
    NodeTarget {
        path: route,
        t: node.t,
        position: position(curve.subtype, &curve.points, node.t),
        yaw,
        pitch,
    }
}

/// The deferred hook of command 36: spawns the actor `words[0]` at the node (bits 11 to 0 of
/// `words[1]`, searched from the path `words[2]`) with the node's yaw, puts it on the node's path
/// at the node's parameter, sets its target pitch and pitch, its alternative update and its
/// follow target (bits 17 to 12) if any.
///
/// # Panics
///
/// For a node on no path (G9), a spawn that gives no actor and an actor without a follower (G10).
#[doc(alias = "glsplinefuncs_entrypoint_1")]
pub fn spawn_path_follower<W: PathScriptWorld>(world: &mut W, words: &[u32]) {
    let slot = (words[1] >> 12) & 0x3F;
    let id = words[1] & 0xFFF;
    let target = find_node(world, id as i32, PathId(words[2] as i32))
        .unwrap_or_else(|| panic!("paths: command 36 names a node on no path"));
    let yaw = truncate_to_i32(target.yaw);
    let actor = world
        .spawn_at_point(ActorId(words[0] as u16), &target.position, yaw)
        .unwrap_or_else(|| panic!("paths: command 36's spawn gives no actor"));
    let follower = follower_mut(world, actor)
        .unwrap_or_else(|| panic!("paths: command 36's actor has no follower"));
    follower.head.set_path(target.path);
    follower.t = target.t;
    let actor_record = world.actors_mut().get_mut(actor);
    actor_record.target_pitch = target.pitch;
    actor_record.rotation.x = target.pitch;
    actor_record.behaviour.set_alternative_update(true);
    if slot != 0 {
        set_follow_target(world, actor, slot as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_reads_the_opcode_and_its_extra_words() {
        let words = [5, 14 << 16 | 0x123, 4_000_000, 7, 2];
        let command = PathScriptCommand::decode(&words, 0).unwrap();
        assert_eq!(command.time, 5);
        assert_eq!(
            command.op,
            ScriptOp::PlayAnimation {
                animation: 0x123,
                duration: 4_000_000
            }
        );
        assert_eq!(command.extra_words(), 1);
        assert_eq!(
            PathScriptCommand::decode(&words, 3).unwrap().op,
            ScriptOp::End
        );
        assert_eq!(PathScriptCommand::decode(&words, 4), None);
    }

    #[test]
    fn a_command_with_words_behind_the_end_is_truncated() {
        let words = [0, 38 << 16, 1];
        assert_eq!(
            PathScriptCommand::decode(&words, 0).unwrap().op,
            ScriptOp::Truncated { opcode: 38 }
        );
    }
}
