//! A test world for the unit tests of the scripts and the node events: every call out of the
//! paths is logged as a line of text, the answers are fields.

use super::follower::PathFollower;
use super::registry::{PathNode, PathRegistry, SplinePath, register_path};
use super::script::{
    PathScriptCommand, PathScriptServices, PathScripts, ScriptProgram, ScriptTiming,
};
use super::{PathId, PathState, Paths};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::components::{AnimationId, PathFollowerId};
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::CubePropRef;
use crate::actors::framework::world::{ActorWorld, AssetRef, Framework};
use crate::actors::player::ControlLock;
use crate::subsystems::camera::controller::ControllerMode;
use crate::subsystems::dialog::ScriptDialogHook;
use crate::subsystems::paths::registry::PathLeafWorld;
use crate::subsystems::progress::GameFlag;
use bt_core::collections::FreeListPool;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_render::animation::controller::{Direction, PlaybackType};

/// The actor of the follower.
pub(super) const A: ActorIndex = ActorIndex(0);

pub(super) struct TestWorld {
    pub framework: Framework,
    pub paths: Paths,
    /// Every call out of the paths, as text.
    pub log: Vec<String>,
    /// The addresses of the hooks the calls were given.
    pub hooks: Vec<usize>,
    /// What `animation_of` answers.
    pub animation: Option<AnimationId>,
    /// What the lookups of a placement id answer.
    pub placement_actor: Option<ActorIndex>,
    pub placement_prop: Option<CubePropRef>,
    /// What the spawn answers.
    pub spawned: Option<ActorIndex>,
    /// The actor every marker belongs to.
    pub marker_actor: ActorIndex,
    /// The position the cube prop has.
    pub prop_position: ShortVec3,
    /// What the sequence's flag is.
    pub sequence: GameFlag,
    /// The yaw the spawn was asked for, the position it was asked for.
    pub spawn_request: Option<(ActorId, Vec3, i32)>,
}

impl PathState for TestWorld {
    fn paths(&self) -> &Paths {
        &self.paths
    }
    fn paths_mut(&mut self) -> &mut Paths {
        &mut self.paths
    }
}

impl ActorWorld for TestWorld {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        unreachable!("the paths ask no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the paths ask no kind")
    }
}

impl PathLeafWorld for TestWorld {
    fn build_paths(&mut self) {
        unreachable!("no loader")
    }
    fn free_path_data(&mut self) {
        unreachable!("no loader")
    }
    fn load_path_programs(&mut self) {
        unreachable!("no loader")
    }
    fn run_script(&mut self, _: ActorIndex) {
        unreachable!("no script")
    }
    fn run_node(&mut self, _: ActorIndex, _: PathId, _: usize) -> i32 {
        unreachable!("no node")
    }
    fn scaled_frame_time(&mut self) -> f32 {
        unreachable!("no intro time")
    }
    fn sequence_flag(&mut self, sequence: i32) -> GameFlag {
        self.log.push(format!("sequence_flag {sequence}"));
        self.sequence
    }
    fn pod_reached(&mut self, _: f32) -> bool {
        unreachable!("no pod")
    }
}

impl PathScriptServices for TestWorld {
    fn collected_count(&mut self, category: i32) -> i32 {
        self.log.push(format!("collected_count {category}"));
        7
    }
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
        self.log
            .push(format!("store_progress_flag {} {value}", flag.0));
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("set_progress_flag {}", flag.0));
    }
    fn start_script_dialog(
        &mut self,
        dialog: i32,
        first: i32,
        second: i32,
        third: i32,
        hook: Option<ScriptDialogHook<Self>>,
    ) -> i32 {
        self.log.push(format!(
            "start_script_dialog {dialog} {first} {second} {third}"
        ));
        self.hooks.extend(hook.map(|hook| hook as usize));
        0
    }
    fn sequence_animation(&mut self, index: i32, suppress: bool) -> i32 {
        self.log
            .push(format!("sequence_animation {index} {suppress}"));
        index + 1000
    }
    fn show_intro_text(&mut self, strings: u16, index: u16, timing: u8, placement: u8) {
        self.log.push(format!(
            "show_intro_text {strings:#x} {index} {timing} {placement}"
        ));
    }
    fn spawn_at_point(
        &mut self,
        actor_id: ActorId,
        position: &Vec3,
        yaw: i32,
    ) -> Option<ActorIndex> {
        self.log.push(format!("spawn_at_point {}", actor_id.0));
        self.spawn_request = Some((actor_id, *position, yaw));
        self.spawned
    }
    fn defer(&mut self, hook: DeferredHook<Self>, words: &[u32]) {
        self.log.push(format!("defer {words:?}"));
        self.hooks.push(hook as usize);
    }
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef> {
        self.log.push(format!("cached_asset {id}"));
        None
    }
    fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        self.log
            .push(format!("mark_marker_for_deletion {}", marker.0));
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.log.push(format!("actor_of_marker {}", marker.0));
        if marker.0 == 5 {
            return ActorIndex(1);
        }
        self.marker_actor
    }
    fn actor_by_placement(&mut self, placement: i32) -> Option<ActorIndex> {
        self.log.push(format!("actor_by_placement {placement}"));
        self.placement_actor
    }
    fn cube_prop_by_placement(&mut self, placement: i32) -> Option<CubePropRef> {
        self.log.push(format!("cube_prop_by_placement {placement}"));
        self.placement_prop
    }
    fn cube_prop_position(&mut self, _: CubePropRef, slot: usize) -> ShortVec3 {
        self.log.push(format!("cube_prop_position {slot}"));
        self.prop_position
    }
    fn set_main_camera_mode(&mut self, mode: ControllerMode) {
        self.log.push(format!("set_main_camera_mode {}", mode.0));
    }
    fn set_main_camera_near_override(&mut self, near: f32) {
        self.log
            .push(format!("set_main_camera_near_override {near}"));
    }
    fn set_main_player_control_lock(&mut self, lock: ControlLock) {
        self.log
            .push(format!("set_main_player_control_lock {}", lock.0));
    }
    fn set_main_player_model_byte(&mut self, value: u16) {
        self.log.push(format!("set_main_player_model_byte {value}"));
    }
    fn set_alpha_and_stop_fade(&mut self, actor: ActorIndex, alpha: u32) {
        self.log
            .push(format!("set_alpha_and_stop_fade {} {alpha}", actor.0));
    }
    fn animation_of(&mut self, _: ActorIndex) -> Option<AnimationId> {
        self.log.push("animation_of".into());
        self.animation
    }
    fn acquire_animation(&mut self, _: ActorIndex) -> AnimationId {
        self.log.push("acquire_animation".into());
        AnimationId::from_raw(9).expect("a controller")
    }
    fn reset_animation(&mut self, controller: AnimationId) {
        self.log
            .push(format!("reset_animation {}", controller.0.get()));
    }
    fn set_animation_index(&mut self, controller: AnimationId, index: i16) {
        self.log.push(format!(
            "set_animation_index {} {index}",
            controller.0.get()
        ));
    }
    fn set_animation_duration(&mut self, controller: AnimationId, seconds: f32) {
        self.log.push(format!(
            "set_animation_duration {} {seconds}",
            controller.0.get()
        ));
    }
    fn set_animation_direction(&mut self, controller: AnimationId, direction: Direction) {
        self.log.push(format!(
            "set_animation_direction {} {direction:?}",
            controller.0.get()
        ));
    }
    fn start_animation(&mut self, controller: AnimationId) {
        self.log
            .push(format!("start_animation {}", controller.0.get()));
    }
    fn set_animation_timer(&mut self, controller: AnimationId, timer: f32) {
        self.log.push(format!(
            "set_animation_timer {} {timer}",
            controller.0.get()
        ));
    }
    fn set_animation_transition(&mut self, controller: AnimationId, seconds: f32) {
        self.log.push(format!(
            "set_animation_transition {} {seconds}",
            controller.0.get()
        ));
    }
    fn set_animation_playback(&mut self, controller: AnimationId, playback: PlaybackType) {
        self.log.push(format!(
            "set_animation_playback {} {playback:?}",
            controller.0.get()
        ));
    }
    fn set_actor_playback(&mut self, actor: ActorIndex, playback: PlaybackType) {
        self.log
            .push(format!("set_actor_playback {} {playback:?}", actor.0));
    }
}

pub(super) fn point(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

/// A world with one follower (slot 1) on the actor [`A`], on path 0 of two points, from (0, 0, 0)
/// to (100, 0, 0), with `nodes`; the actor has a marker; the registry holds a program of
/// `words` (clock timing) as script 1 and has a follow target in slot 1 (the actor's marker).
pub(super) fn world(nodes: Vec<PathNode>, words: &[i32]) -> TestWorld {
    let mut registry = PathRegistry::default();
    let path = SplinePath {
        points: vec![point(0.0, 0.0, 0.0), point(100.0, 0.0, 0.0)],
        ..SplinePath::default()
    };
    register_path(&mut registry, path, nodes);
    registry.scripts = scripts_of(words);
    registry.focus = vec![Default::default(); 7];
    let mut pool = FreeListPool::<PathFollower>::new(4);
    let (id, follower) = pool.take_slot();
    assert_eq!(id, 1);
    follower.head.set_path(PathId(0));
    follower.head.set_script(1);
    follower.speed = 100.0;
    let mut actor = Actor::default();
    actor
        .activity
        .set_path_follower(PathFollowerId::from_raw(1));
    actor.marker = Some(MarkerId(3));
    registry.follow_targets[1] = Some(MarkerId(3));
    // A second actor with a follower of its own (slot 2) and the marker 5.
    let (id, second) = pool.take_slot();
    assert_eq!(id, 2);
    second.head.set_path(PathId(0));
    second.head.set_script(1);
    let mut other = Actor::default();
    other
        .activity
        .set_path_follower(PathFollowerId::from_raw(2));
    other.marker = Some(MarkerId(5));
    registry.follow_targets[2] = Some(MarkerId(5));
    let mut world = TestWorld {
        framework: Framework::default(),
        paths: Paths {
            followers: Some(pool),
            registry,
            ..Paths::default()
        },
        log: Vec::new(),
        hooks: Vec::new(),
        animation: None,
        placement_actor: None,
        placement_prop: None,
        spawned: None,
        marker_actor: A,
        prop_position: ShortVec3::default(),
        sequence: GameFlag(677),
        spawn_request: None,
    };
    world.framework.actors = Actors::from_actors(vec![actor, other]);
    world
}

/// The scripts of one program: its words from the timing word on, decoded at every word.
pub(super) fn scripts_of(words: &[i32]) -> PathScripts {
    let commands = (0..words.len())
        .map(|index| PathScriptCommand::decode(words, index))
        .collect();
    let programs = if words.is_empty() {
        Vec::new()
    } else {
        vec![ScriptProgram {
            start: 0,
            timing: ScriptTiming(words[0]),
            starts_b_spline: false,
        }]
    };
    PathScripts { commands, programs }
}

pub(super) fn follower(world: &TestWorld) -> &PathFollower {
    world.paths.followers.as_ref().unwrap().at(1)
}

/// The follower of the second actor (actor 1, slot 2).
pub(super) fn second(world: &TestWorld) -> &PathFollower {
    world.paths.followers.as_ref().unwrap().at(2)
}

pub(super) fn second_mut(world: &mut TestWorld) -> &mut PathFollower {
    world.paths.followers.as_mut().unwrap().at_mut(2)
}

pub(super) fn follower_mut(world: &mut TestWorld) -> &mut PathFollower {
    world.paths.followers.as_mut().unwrap().at_mut(1)
}

/// The words of a program of clock timing: the commands (a time word, an opcode word with its
/// argument and the extra words) then the end marker.
pub(super) fn program(commands: &[Vec<i32>]) -> Vec<i32> {
    let mut words = vec![0x10005];
    for command in commands {
        words.extend_from_slice(command);
    }
    words.extend_from_slice(&[0, 2, 0, 0, 0]);
    words
}

/// A command word: the opcode and its argument.
pub(super) fn op(opcode: i32, argument: i32) -> i32 {
    opcode << 16 | argument
}
