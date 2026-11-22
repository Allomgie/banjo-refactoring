//! The path registry: the map's paths with their nodes, the focus slots and
//! what the followers share (`D_8012BE70`, `D_8012C014`, `core2/1EAF950.c`,
//! `core2/1EA1270.c`), and the functions on them.
//!
//! The records `g2/paths.md` T2 to T6 were declared by wave 4b's step K0-D,
//! which [`Paths::registry`](super::Paths::registry) holds. The part
//! `rest_paths_a` of the plan's rest ports here (F1 to F12, F21, F23 to F28
//! of the plan; the original names are the `doc(alias)` of each item):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C7FD4`, `func_800C8070` | [`advance_parameter`], [`advance_parameter_wrapped`] |
//! | `func_800D7400` | [`registry`] |
//! | `func_800D740C` | [`clear_step_again`] |
//! | `func_800D7418`, `func_800D743C`, `func_800D7460`, `func_800D87B0` | [`load_paths`], [`free_paths`], [`reload_paths`], [`load_path_scripts`] |
//! | `func_800D7488` | [`register_path`] |
//! | `func_800D7520`, `func_800D7570`, `func_800D75DC` | [`path`], [`path_nodes`], [`nodes_passed`] |
//! | `func_800D7708` | [`speed_to_end`] |
//! | `func_800D8648` | [`set_path_start`] |
//! | `func_800D86F0` | [`place_on_path`] |
//! | `func_800D8744` | [`advance_path_clock`] |
//! | `func_800D87D4`, `func_800D87EC` | [`set_follow_target`], [`follow_target`] |
//! | `func_800D8800` | [`reset_path_state`] |
//! | `func_800D8808` | [`release_path_focus`] (part `rest_paths_b`) |
//!
//! The functions of `follower.rs` from `func_80105410` on are part
//! `rest_paths_b`'s too.
//!
//! # Original globals
//!
//! `D_8012BE70` is [`Paths::registry`](super::Paths::registry); its views
//! `D_8012BFF4` and `D_8012BFF6` (the two handle lists) are
//! [`PathRegistry::paths`] (one list of [`RegisteredPath`]: the lists grow
//! together), `D_8012BFFC` is [`PathRegistry::step_again`], `D_8012C000` the
//! [`PathRegistry::clock`], `D_8012BE6F` the byte before the registry
//! (`barriers[event - 1]`, see [`PathRegistry::script_variable`]),
//! `D_8012BF70` [`PathRegistry::follow_targets`] and `D_8012C014`
//! [`PathRegistry::focus`]. `D_8011B920` is [`Paths::node_nudge`](super::Paths::node_nudge) (D-4b-6).
//!
//! # Equivalence decisions
//!
//! - **The handle table (D-20).** The original keeps the two lists as handles
//!   of the resident handle table (`func_8001B798` resolves one,
//!   `func_8001B710` resizes one). The port holds the values; the resize in
//!   `func_800D7488` and the lookups are not observable.
//! - **`func_800D8648` writes into the path.** The original passes the
//!   path's first control point as the destination of the vector copy and the
//!   caller's position as the source: it sets the path's first point to the
//!   position (the assembly: `a0` is the path plus 0x14). The plan reads it
//!   the other way round (`move_to_path_start`); the oracle shows the
//!   original, so the port is [`set_path_start`] (deviation, see the report).
//! - **Path ids.** `func_800D7520` returns NULL for -1 and reads beside the
//!   handle list for any other id the registry does not have. The callers
//!   that test for -1 are the ones that call [`path`], [`path_nodes`] or
//!   [`nodes_passed`]; the others pass the id on and the original stops on
//!   the NULL pointer (G12): they panic with `paths: no path <id>`.
//! - **A path of fewer than two points** has no evaluator: the original
//!   calls a null pointer, and [`advance_parameter`] panics (after the loop
//!   parameter was stored, as the original stores it before the call).
//! - **The calls into 4d** (the loader, the node events, the script, the
//!   intro's clock, the sequence flags, the camera pod's clock) are the
//!   methods of [`PathLeafWorld`], declared here by the caller (4d
//!   INTERFACE 5.2.4); the oracle makes each a stub.
//! - **The follower's script variable** `D_8012BE6F[event]` is the byte
//!   `event - 1` of the registry's first 0x100 bytes, `barriers` and then
//!   `barrier_starts` ([`PathRegistry::script_variable`]).
//! - **Glitch candidates** (G12 and G13, `DEVIATIONS.md`): a path id beyond
//!   the registry or -1 where the original does not test for it, and a follow
//!   slot beyond the table of 33, panic with a message of their own.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, EngineWorld, PhysicsWorld, PlayerWorld};
use crate::subsystems::paths::{
    NodeAction, NodeAnimation, NodeControl, NodeLink, PathId, PathScripts, PathState,
};
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use bt_core::math::spline::SplineKind;
use bt_core::math::spline_path::{arc_length_between, loop_parameter, position, select_kind};
use bt_core::math::vec3::{ShortVec3, Vec3};

/// T2 \[fixed\]. The map's paths and what the followers share.
#[derive(Clone, Debug, PartialEq)]
pub struct PathRegistry {
    /// +0x000: the scripts' barriers (L8's names, Q-4dL8-11 (b)); a
    /// follower's `event` waits on a byte of `barriers`.
    pub barriers: [u8; 0x80],
    /// +0x080: the barriers' start values.
    pub barrier_starts: [u8; 0x80],
    /// +0x100 (`D_8012BF70`): the markers the followers face (slot 1 up).
    pub follow_targets: [Option<MarkerId>; 33],
    /// +0x184, +0x186, +0x188: the paths and their nodes, by `PathId`.
    pub paths: Vec<RegisteredPath>,
    /// +0x18C (`D_8012BFFC`): a node asked for another step.
    pub step_again: bool,
    /// +0x190 (`D_8012C000`), +0x194: the path clock in ticks of 1/60 s.
    pub clock: f32,
    pub previous_clock: f32,
    /// +0x198: the script asset (L8's).
    pub script_asset: i32,
    /// +0x19C, +0x1A0: the decoded script asset (L8 U4's T9, R-4.8;
    /// replaces the offsets `programs`, Q-4dL8-8 (d)).
    pub scripts: PathScripts,
    /// +0x1A4 (`D_8012C014`): the focus slots, numbered from 1. The
    /// loader makes seven with every field but `in_use` unset in the
    /// original; the port zeroes them (R-zero), and the readers read them
    /// only after L8's `track` command wrote them (Q-4dL8-8 (e)).
    pub focus: Vec<PathFocus>,
    /// +0x1A8: the clock runs on the intro's time.
    pub intro_sync_clock: bool,
}

impl Default for PathRegistry {
    fn default() -> Self {
        PathRegistry {
            barriers: [0; 0x80],
            barrier_starts: [0; 0x80],
            follow_targets: [None; 33],
            paths: Vec::new(),
            step_again: false,
            clock: 0.0,
            previous_clock: 0.0,
            script_asset: 0,
            scripts: PathScripts::default(),
            focus: Vec::new(),
            intro_sync_clock: false,
        }
    }
}

/// A path of the registry with its nodes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegisteredPath {
    pub path: SplinePath,
    /// Empty when the path has none (the count word 0).
    pub nodes: Vec<PathNode>,
}

/// T4 \[fixed\]. A path (the loader's object; bt_core's `spline_path` takes
/// `(subtype, points)` from it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplinePath {
    /// +0x00 (L8's).
    pub start_node: i16,
    /// +0x03.
    pub subtype: u8,
    /// +0x04: the steps use the intro's time. (+0x08: the loader writes
    /// 0.0 and nothing reads it: no field, O10; the adapter writes 0.0,
    /// Q-4dL8-8 (c).)
    pub intro_sync: bool,
    /// +0x0C: cached by `loop_parameter`.
    pub loop_parameter: f32,
    /// +0x10: the loader's node ids (Q-4dL8-8 (b)).
    pub node_ids: Vec<i32>,
    /// +0x14: the control points (the count at +0x02 is the length).
    pub points: Vec<Vec3>,
}

/// T5 \[fixed; the field names are L8's, Q-4dL8-11 (a)\]. A node of a path
/// (0x14 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathNode {
    /// The parameter where the node lies.
    pub t: f32,
    /// +0x04 (L8's view type).
    pub control: NodeControl,
    /// +0x08: `path_index()` is its low byte (+0x0B).
    pub animation: NodeAnimation,
    /// +0x0C.
    pub action: NodeAction,
    /// +0x10: `triggers_backward()` is bit 0.
    pub link: NodeLink,
}

/// T6 \[fixed\]. A focus slot (12 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathFocus {
    /// Byte 0 bit 7: taken (cleared by `release_path_focus`).
    pub in_use: bool,
    /// Byte 0 bit 6: a fixed point, else the marker's.
    pub fixed: bool,
    /// The other bits of bytes 0 and 1 (L8's).
    pub unknown_00: u16,
    /// +0x02.
    pub position: ShortVec3,
    /// +0x08: the marker whose prop's position is faced.
    pub marker: Option<MarkerId>,
}

impl NodeLink {
    /// Bit 0 (N3): the node fires when the follower runs backwards, not
    /// forwards.
    pub fn triggers_backward(self) -> bool {
        self.0 & 1 != 0
    }
}

impl PathRegistry {
    /// The scripts' variable `index` of the registry's first 0x100 bytes:
    /// `barriers` first, then `barrier_starts` (`D_8012BE6F[event]` is the
    /// byte `event - 1`, and an event is eight bits).
    ///
    /// # Panics
    ///
    /// For an index of 0x100 or more.
    pub fn script_variable(&self, index: usize) -> u8 {
        if index < self.barriers.len() {
            self.barriers[index]
        } else {
            self.barrier_starts[index - self.barriers.len()]
        }
    }
}

/// Up-calls from the registry and the followers into 4d's leaves (R-up and
/// R-leaf; 4d INTERFACE 5.2.4: the caller declares the method, here the
/// paths' unit, in a trait named after the leaves it reaches). The oracle
/// makes each of them a stub; the concrete world forwards them to the leaves
/// of `subsystems::paths` (4d L8's `loader`, `script`, `node events`), of the
/// intro's clock, of the sequences and of the camera pod (4d L1).
pub trait PathLeafWorld {
    /// `_glsplineDll_entrypoint_0`, L8's loader: builds the map's paths and
    /// their nodes from the node props, loads the path scripts and makes the
    /// focus slots (it calls [`register_path`] and [`load_path_scripts`]).
    fn build_paths(&mut self);
    /// `_glsplineDll_entrypoint_1`: frees the paths, the focus slots and the
    /// scripts.
    fn free_path_data(&mut self);
    /// `_glsplineDll_entrypoint_2`: loads the level's path scripts.
    fn load_path_programs(&mut self);
    /// `_glsplinecs_entrypoint_1`: runs the follower's path script for the
    /// actor.
    fn run_script(&mut self, actor: ActorIndex);
    /// `_glsplinenode_entrypoint_1`: triggers the node `node` of the path
    /// for the actor; its answer (1 stops a walk, 2 asks for another step).
    fn run_node(&mut self, actor: ActorIndex, path: PathId, node: usize) -> i32;
    /// `_glintrosyncDll_entrypoint_5` (4d `scaled_frame_time`): the frame
    /// time scaled by the intro's speed.
    fn scaled_frame_time(&mut self) -> f32;
    /// `_seqdefine_entrypoint_0` (4d `sequence_flag`): the game flag of a
    /// sequence number.
    fn sequence_flag(&mut self, sequence: i32) -> GameFlag;
    /// `_capod_entrypoint_16` (4d L1 `main_node_camera_crosses_this_frame`):
    /// whether the camera pod reached the time.
    fn pod_reached(&mut self, time: f32) -> bool;
}

/// What the registry's and the followers' functions need of a world: the
/// paths' state, the framework's actors, the frame's time, the player's
/// position, the game flags, the move step ([`PhysicsWorld::move_actor`],
/// which `step_path` runs for a follower that snaps to the floor) and the
/// leaves ([`PathLeafWorld`]).
pub trait PathsEnv:
    PathState + ActorWorld + EngineWorld + PlayerWorld + ProgressWorld + PhysicsWorld + PathLeafWorld
{
}

impl<W> PathsEnv for W where
    W: PathState
        + ActorWorld
        + EngineWorld
        + PlayerWorld
        + ProgressWorld
        + PhysicsWorld
        + PathLeafWorld
{
}

/// The registered path of an id, or the stop of the original on its NULL (a
/// path id the registry does not have, -1 included, G12).
fn registered(registry: &PathRegistry, id: PathId) -> &RegisteredPath {
    usize::try_from(id.0)
        .ok()
        .and_then(|index| registry.paths.get(index))
        .unwrap_or_else(|| panic!("paths: no path {}", id.0))
}

/// The path of an id for a caller that does not test for -1 (G12).
pub(crate) fn untested_path(registry: &PathRegistry, id: PathId) -> &SplinePath {
    &registered(registry, id).path
}

/// The path of an id for a caller that does not test for -1, to change (G12).
pub(crate) fn untested_path_mut(registry: &mut PathRegistry, id: PathId) -> &mut SplinePath {
    usize::try_from(id.0)
        .ok()
        .and_then(|index| registry.paths.get_mut(index))
        .map(|registered| &mut registered.path)
        .unwrap_or_else(|| panic!("paths: no path {}", id.0))
}

/// The nodes of an id for a caller that does not test for -1 (G12).
pub(crate) fn untested_nodes(registry: &PathRegistry, id: PathId) -> &[PathNode] {
    &registered(registry, id).nodes
}

/// `func_800C7E28`: finds the loop parameter of the path and caches it in the
/// path (+0xC).
pub(crate) fn cache_loop_parameter(path: &mut SplinePath) -> f32 {
    assert!(
        !path.points.is_empty(),
        "paths: a path without control points"
    );
    path.loop_parameter = loop_parameter(&path.points);
    path.loop_parameter
}

/// The time step a path's own steps use: the intro's when the path's flag
/// says so, else the frame's.
fn path_time_step<W: PathsEnv>(world: &mut W, intro_sync: bool) -> f32 {
    if intro_sync {
        world.scaled_frame_time()
    } else {
        world.frame_time().delta()
    }
}

/// The parameter after `speed` times `delta`: F1 with the time step given.
pub(crate) fn advance_parameter_by(path: &mut SplinePath, delta: f32, t: f32, speed: f32) -> f32 {
    let distance = delta * speed;
    let loop_t = cache_loop_parameter(path);
    let points = &path.points;
    let kind: SplineKind = select_kind(points.len(), path.subtype).expect(
        "paths: a path of fewer than two points has no evaluator: the original calls a null pointer",
    );
    bt_core::math::spline::parameter_after_arc_length(
        points.len() as i32,
        t,
        distance,
        loop_t,
        &|u| kind.derivative(u, points),
    )
}

/// F1. `t` moved on by `speed` times the frame time (the intro's time for a
/// path with the intro flag), looping at the path's loop parameter, which it
/// finds again and caches in the path.
///
/// # Panics
///
/// For a path of fewer than two points (after the loop parameter is stored),
/// and as [`bt_core::math::spline::parameter_after_arc_length`].
#[doc(alias = "func_800C7FD4")]
pub fn advance_parameter<W: PathsEnv>(
    world: &mut W,
    path: &mut SplinePath,
    t: f32,
    speed: f32,
) -> f32 {
    let delta = path_time_step(world, path.intro_sync);
    advance_parameter_by(path, delta, t, speed)
}

/// F2. [`advance_parameter`] and whether the parameter ran past the path's
/// end in the direction of travel: it went backwards against the speed's
/// sign (never for a speed of 0).
#[doc(alias = "func_800C8070")]
pub fn advance_parameter_wrapped<W: PathsEnv>(
    world: &mut W,
    path: &mut SplinePath,
    t: f32,
    speed: f32,
) -> (f32, bool) {
    let delta = path_time_step(world, path.intro_sync);
    wrapped_step(path, delta, t, speed)
}

/// F2 with the time step given.
pub(crate) fn wrapped_step(path: &mut SplinePath, delta: f32, t: f32, speed: f32) -> (f32, bool) {
    let new_t = advance_parameter_by(path, delta, t, speed);
    let wrapped = if speed > 0.0 {
        new_t < t
    } else if speed < 0.0 {
        new_t > t
    } else {
        false
    };
    (new_t, wrapped)
}

/// F3. The registry, for the leaves.
#[doc(alias = "func_800D7400")]
pub fn registry<W: PathState>(world: &W) -> &PathRegistry {
    &world.paths().registry
}

/// F4. Clears the flag a node sets when it asks for another step.
#[doc(alias = "func_800D740C")]
pub fn clear_step_again<W: PathState>(world: &mut W) {
    world.paths_mut().registry.step_again = false;
}

/// F5. Builds the map's paths (the loader's entry, [`PathLeafWorld::build_paths`]).
#[doc(alias = "func_800D7418")]
pub fn load_paths<W: PathsEnv>(world: &mut W) {
    world.build_paths();
}

/// F6. Frees the paths ([`PathLeafWorld::free_path_data`]).
#[doc(alias = "func_800D743C")]
pub fn free_paths<W: PathsEnv>(world: &mut W) {
    world.free_path_data();
}

/// F7. Frees the paths, then builds them again.
#[doc(alias = "func_800D7460")]
pub fn reload_paths<W: PathsEnv>(world: &mut W) {
    free_paths(world);
    load_paths(world);
}

/// F25. Loads the level's path scripts ([`PathLeafWorld::load_path_programs`]).
#[doc(alias = "func_800D87B0")]
pub fn load_path_scripts<W: PathsEnv>(world: &mut W) {
    world.load_path_programs();
}

/// F8. Appends a path with its nodes (none for a path without any) to the
/// registry; its id. The original is a K&R function of two `s16` handles (the
/// lists' new entries), which it appends to both lists after growing them.
#[doc(alias = "func_800D7488")]
pub fn register_path(
    registry: &mut PathRegistry,
    path: SplinePath,
    nodes: Vec<PathNode>,
) -> PathId {
    registry.paths.push(RegisteredPath { path, nodes });
    PathId(registry.paths.len() as i32 - 1)
}

/// F9. The path of an id; `None` for -1.
///
/// # Panics
///
/// For an id the registry does not have (G12: the original reads beside the
/// handle list): `paths: no path <id>`.
#[doc(alias = "func_800D7520")]
pub fn path(registry: &PathRegistry, id: PathId) -> Option<&SplinePath> {
    if id.0 == -1 {
        return None;
    }
    Some(untested_path(registry, id))
}

/// F10. The nodes of a path; `None` for -1 and for a path without nodes.
///
/// # Panics
///
/// As [`path`].
#[doc(alias = "func_800D7570")]
pub fn path_nodes(registry: &PathRegistry, id: PathId) -> Option<&[PathNode]> {
    if id.0 == -1 {
        return None;
    }
    let nodes = untested_nodes(registry, id);
    (!nodes.is_empty()).then_some(nodes)
}

/// F11. The number of the path's nodes passed at the parameter `t`: the
/// nodes from the first on, while a node lies before `t` (or both are 1.0).
/// 0 for -1 and for a path without nodes.
///
/// # Panics
///
/// As [`path`].
#[doc(alias = "func_800D75DC")]
pub fn nodes_passed(registry: &PathRegistry, id: PathId, t: f32) -> i32 {
    if id.0 == -1 {
        return 0;
    }
    let mut passed = 0;
    for node in untested_nodes(registry, id) {
        if !(node.t < t || (t == 1.0 && node.t == 1.0)) {
            break;
        }
        passed += 1;
    }
    passed
}

/// F12. The length of the path from the parameter `from` to its end divided by
/// a quarter of `quarters`. The original takes `from` in an integer register
/// (a K&R function whose callers pass a float; the bits are unchanged).
///
/// # Panics
///
/// As `untested_path` and [`arc_length_between`]; a `quarters` of 0
/// divides by zero as a float.
#[doc(alias = "func_800D7708")]
pub fn speed_to_end(registry: &PathRegistry, id: PathId, from: f32, quarters: i32) -> f32 {
    let path = untested_path(registry, id);
    let length = arc_length_between(path.subtype, &path.points, from, 1.0);
    let quarter = quarters as f32 / 4.0;
    length / quarter
}

/// F21. Sets the first control point of a path to a position: the original
/// copies the caller's position over the path's point (see the module
/// documentation; the plan reads it the other way round). The original is
/// declared `int` and has no `return`; no caller uses a result.
///
/// # Panics
///
/// As `untested_path`.
#[doc(alias = "func_800D8648")]
pub fn set_path_start(registry: &mut PathRegistry, id: PathId, position: &Vec3) {
    let path = untested_path_mut(registry, id);
    path.points[0] = *position;
}

/// F23. The point of the path at the parameter `t` (clamped to 0..1), written
/// to `position`.
///
/// # Panics
///
/// As `untested_path` and [`position`].
#[doc(alias = "func_800D86F0")]
pub fn place_on_path(registry: &PathRegistry, id: PathId, t: f32, position_out: &mut Vec3) {
    let path = untested_path(registry, id);
    *position_out = position(path.subtype, &path.points, t);
}

/// F24. Keeps the clock's last value and adds 60 times the frame's time to the
/// clock (the intro's time while the clock runs on it).
#[doc(alias = "func_800D8744")]
pub fn advance_path_clock<W: PathsEnv>(world: &mut W) {
    let registry = &mut world.paths_mut().registry;
    registry.previous_clock = registry.clock;
    let intro_sync = registry.intro_sync_clock;
    let delta = path_time_step(world, intro_sync);
    let registry = &mut world.paths_mut().registry;
    registry.clock += delta * 60.0;
}

/// F26. Makes the actor's marker the one the followers of `slot` face.
///
/// # Panics
///
/// For a slot beyond the table of 33 (G13: the original writes beside it):
/// `paths: follow slot <n> beyond the table`.
#[doc(alias = "func_800D87D4")]
pub fn set_follow_target<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex, slot: usize) {
    let marker = world.actors().get(actor).marker;
    let targets = &mut world.paths_mut().registry.follow_targets;
    let entry = targets
        .get_mut(slot)
        .unwrap_or_else(|| panic!("paths: follow slot {slot} beyond the table"));
    *entry = marker;
}

/// F27. The marker the followers of `slot` face.
///
/// # Panics
///
/// As [`set_follow_target`].
#[doc(alias = "func_800D87EC")]
pub fn follow_target<W: PathState>(world: &W, slot: usize) -> Option<MarkerId> {
    *world
        .paths()
        .registry
        .follow_targets
        .get(slot)
        .unwrap_or_else(|| panic!("paths: follow slot {slot} beyond the table"))
}

/// F28. Does nothing (the original is empty; `world::manager` calls it).
#[doc(alias = "func_800D8800")]
pub fn reset_path_state<W: PathState>(_world: &mut W) {}

/// F29. Gives a focus slot of the registry back: the slot's taken bit is
/// cleared (the other bits stay). Focus 0 is no focus and does nothing.
///
/// # Panics
///
/// For a focus beyond the slots (G14: the original writes beside the table):
/// `paths: focus <n> beyond the slots`.
#[doc(alias = "func_800D8808")]
pub fn release_path_focus<W: PathState>(world: &mut W, focus: u32) {
    let Some(index) = focus.checked_sub(1) else {
        return;
    };
    world
        .paths_mut()
        .registry
        .focus
        .get_mut(index as usize)
        .unwrap_or_else(|| panic!("paths: focus {focus} beyond the slots"))
        .in_use = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    fn node(t: f32) -> PathNode {
        PathNode {
            t,
            ..PathNode::default()
        }
    }

    /// Path 0 without nodes, path 1 with the nodes at 0.25, 0.5, 0.5 and 1.0.
    fn registry_of_two() -> PathRegistry {
        let mut registry = PathRegistry::default();
        let line = SplinePath {
            points: vec![point(0.0, 0.0, 0.0), point(100.0, 0.0, 0.0)],
            ..SplinePath::default()
        };
        assert_eq!(
            register_path(&mut registry, line.clone(), vec![]),
            PathId(0)
        );
        let nodes = vec![node(0.25), node(0.5), node(0.5), node(1.0)];
        assert_eq!(register_path(&mut registry, line, nodes), PathId(1));
        registry
    }

    #[test]
    fn a_registered_path_gets_the_next_id() {
        let registry = registry_of_two();
        assert_eq!(registry.paths.len(), 2);
        assert!(path(&registry, PathId(1)).is_some());
    }

    #[test]
    fn minus_one_is_no_path() {
        let registry = registry_of_two();
        assert!(path(&registry, PathId(-1)).is_none());
        assert!(path_nodes(&registry, PathId(-1)).is_none());
        assert_eq!(nodes_passed(&registry, PathId(-1), 0.9), 0);
    }

    #[test]
    #[should_panic(expected = "paths: no path 2")]
    fn g12_a_path_beyond_the_registry_stops() {
        path(&registry_of_two(), PathId(2));
    }

    #[test]
    #[should_panic(expected = "paths: no path -2")]
    fn g12_a_path_before_the_list_stops() {
        nodes_passed(&registry_of_two(), PathId(-2), 0.5);
    }

    #[test]
    #[should_panic(expected = "paths: no path 5")]
    fn g12_the_nodes_of_a_path_beyond_the_registry_stop() {
        path_nodes(&registry_of_two(), PathId(5));
    }

    #[test]
    #[should_panic(expected = "paths: no path -1")]
    fn g12_setting_the_start_of_no_path_stops() {
        set_path_start(&mut registry_of_two(), PathId(-1), &Vec3::ZERO);
    }

    #[test]
    #[should_panic(expected = "paths: no path -1")]
    fn g12_placing_on_no_path_stops() {
        let mut out = Vec3::ZERO;
        place_on_path(&registry_of_two(), PathId(-1), 0.5, &mut out);
    }

    #[test]
    #[should_panic(expected = "paths: no path -1")]
    fn g12_the_speed_to_the_end_of_no_path_stops() {
        speed_to_end(&registry_of_two(), PathId(-1), 0.0, 4);
    }

    #[test]
    fn a_path_without_nodes_has_none() {
        let registry = registry_of_two();
        assert!(path_nodes(&registry, PathId(0)).is_none());
        assert_eq!(nodes_passed(&registry, PathId(0), 1.0), 0);
        assert_eq!(path_nodes(&registry, PathId(1)).map(<[_]>::len), Some(4));
    }

    #[test]
    fn the_nodes_before_the_parameter_are_passed() {
        let registry = registry_of_two();
        let passed = |t| nodes_passed(&registry, PathId(1), t);
        assert_eq!(passed(0.0), 0);
        assert_eq!(passed(0.25), 0);
        assert_eq!(passed(0.2500001), 1);
        assert_eq!(passed(0.5), 1);
        assert_eq!(passed(0.50001), 3);
        assert_eq!(passed(0.99), 3);
        // A node at exactly 1.0 counts at exactly 1.0 only.
        assert_eq!(passed(1.0), 4);
        assert_eq!(passed(1.5), 4);
        assert_eq!(passed(-1.0), 0);
    }

    #[test]
    fn the_start_of_a_path_is_set_to_the_position() {
        let mut registry = registry_of_two();
        set_path_start(&mut registry, PathId(1), &point(1.0, 2.0, 3.0));
        let points = &path(&registry, PathId(1)).unwrap().points;
        assert_eq!(points[0], point(1.0, 2.0, 3.0));
        assert_eq!(points[1], point(100.0, 0.0, 0.0));
        assert_eq!(path(&registry, PathId(0)).unwrap().points[0], Vec3::ZERO);
    }

    #[test]
    fn a_position_on_a_path_is_clamped_to_its_ends() {
        let registry = registry_of_two();
        let mut at = Vec3::ZERO;
        place_on_path(&registry, PathId(1), 0.25, &mut at);
        assert_eq!(at, point(25.0, 0.0, 0.0));
        place_on_path(&registry, PathId(1), 7.0, &mut at);
        assert_eq!(at, point(100.0, 0.0, 0.0));
        place_on_path(&registry, PathId(1), -7.0, &mut at);
        assert_eq!(at, Vec3::ZERO);
    }

    #[test]
    fn the_speed_to_the_end_divides_the_rest_of_the_length() {
        let registry = registry_of_two();
        // The whole line is 100 long; a quarter of 8 is 2.
        let speed = speed_to_end(&registry, PathId(1), 0.0, 8);
        assert!((speed - 50.0).abs() < 0.01);
        let speed = speed_to_end(&registry, PathId(1), 0.5, 4);
        assert!((speed - 50.0).abs() < 0.01);
        assert_eq!(speed_to_end(&registry, PathId(1), 1.0, 4), 0.0);
    }

    #[test]
    fn the_script_variables_span_the_first_two_halves() {
        let mut registry = PathRegistry::default();
        registry.barriers[0x7F] = 3;
        registry.barrier_starts[0] = 4;
        registry.barrier_starts[0x7F] = 5;
        assert_eq!(registry.script_variable(0x7F), 3);
        assert_eq!(registry.script_variable(0x80), 4);
        assert_eq!(registry.script_variable(0xFF), 5);
    }

    #[test]
    #[should_panic]
    fn a_script_variable_beyond_the_two_halves_stops() {
        PathRegistry::default().script_variable(0x100);
    }

    #[test]
    fn the_backward_bit_of_a_node_link_is_bit_zero() {
        assert!(!NodeLink(0).triggers_backward());
        assert!(NodeLink(1).triggers_backward());
        assert!(!NodeLink(0xFFFF_FFFE).triggers_backward());
    }

    #[test]
    fn a_node_beyond_one_is_not_passed_at_one() {
        let mut registry = PathRegistry::default();
        let line = SplinePath {
            points: vec![point(0.0, 0.0, 0.0), point(1.0, 0.0, 0.0)],
            ..SplinePath::default()
        };
        register_path(&mut registry, line, vec![node(1.5)]);
        assert_eq!(nodes_passed(&registry, PathId(0), 1.0), 0);
        assert_eq!(nodes_passed(&registry, PathId(0), 2.0), 1);
    }

    #[test]
    fn the_loop_parameter_is_cached_in_the_path() {
        let mut ring = SplinePath {
            points: vec![
                point(0.0, 0.0, 0.0),
                point(10.0, 0.0, 0.0),
                point(10.0, 10.0, 0.0),
                point(0.0, 0.0, 0.0),
            ],
            ..SplinePath::default()
        };
        assert_eq!(cache_loop_parameter(&mut ring), 0.0);
        ring.points[3] = point(1.0, 2.0, 3.0);
        assert_eq!(cache_loop_parameter(&mut ring), 1.0);
        assert_eq!(ring.loop_parameter, 1.0);
        ring.points[1] = point(1.0, 2.0, 3.0);
        assert_eq!(cache_loop_parameter(&mut ring), 1.0 / 3.0);
        assert_eq!(ring.loop_parameter, 1.0 / 3.0);
    }

    #[test]
    fn a_step_by_a_time_wraps_at_the_loop_parameter() {
        let mut line = SplinePath {
            points: vec![point(0.0, 0.0, 0.0), point(100.0, 0.0, 0.0)],
            ..SplinePath::default()
        };
        // 10 units a second for 2 seconds: a fifth of the line.
        let (t, wrapped) = wrapped_step(&mut line, 2.0, 0.0, 10.0);
        assert!((t - 0.2).abs() < 1e-3 && !wrapped);
        // A line does not loop: the parameter stops at its end.
        let (t, wrapped) = wrapped_step(&mut line, 2.0, 0.95, 50.0);
        assert_eq!((t, wrapped), (1.0, false));
        let (t, wrapped) = wrapped_step(&mut line, 2.0, 0.95, 0.0);
        assert_eq!((t, wrapped), (0.95, false));
        let (t, wrapped) = wrapped_step(&mut line, 2.0, 0.5, -10.0);
        assert!(t < 0.5 && !wrapped);
        // A path that ends where it starts loops.
        let mut ring = SplinePath {
            points: vec![
                point(0.0, 0.0, 0.0),
                point(100.0, 0.0, 0.0),
                point(0.0, 0.0, 0.0),
            ],
            ..SplinePath::default()
        };
        let (t, wrapped) = wrapped_step(&mut ring, 2.0, 0.95, 50.0);
        assert!(t < 0.5 && wrapped, "{t}");
        let (t, wrapped) = wrapped_step(&mut ring, 2.0, 0.05, -50.0);
        assert!(t > 0.5 && wrapped, "{t}");
    }

    #[test]
    #[should_panic(expected = "paths: a path of fewer than two points has no evaluator")]
    fn a_path_of_one_point_has_no_evaluator() {
        let mut dot = SplinePath {
            points: vec![point(1.0, 1.0, 1.0)],
            ..SplinePath::default()
        };
        advance_parameter_by(&mut dot, 1.0, 0.0, 10.0);
    }

    struct Focused(crate::subsystems::paths::Paths);

    impl PathState for Focused {
        fn paths(&self) -> &crate::subsystems::paths::Paths {
            &self.0
        }
        fn paths_mut(&mut self) -> &mut crate::subsystems::paths::Paths {
            &mut self.0
        }
    }

    fn focused() -> Focused {
        let mut state = crate::subsystems::paths::Paths::default();
        state.registry.focus = vec![
            PathFocus {
                in_use: true,
                fixed: true,
                unknown_00: 5,
                ..PathFocus::default()
            };
            3
        ];
        Focused(state)
    }

    #[test]
    fn a_released_focus_loses_its_taken_bit_only() {
        let mut world = focused();
        release_path_focus(&mut world, 2);
        let focus = &world.0.registry.focus;
        assert!(focus[0].in_use && !focus[1].in_use && focus[2].in_use);
        assert!(focus[1].fixed && focus[1].unknown_00 == 5);
        // Releasing it again changes nothing.
        release_path_focus(&mut world, 2);
        assert!(!world.0.registry.focus[1].in_use);
        // Focus 0 is none.
        let before = world.0.registry.focus.clone();
        release_path_focus(&mut world, 0);
        assert_eq!(world.0.registry.focus, before);
        release_path_focus(&mut world, 3);
        assert!(!world.0.registry.focus[2].in_use);
    }

    #[test]
    #[should_panic(expected = "paths: focus 4 beyond the slots")]
    fn g14_releasing_a_focus_beyond_the_slots_stops() {
        release_path_focus(&mut focused(), 4);
    }

    #[test]
    fn the_nudge_is_off_by_default() {
        assert!(!crate::subsystems::paths::Paths::default().node_nudge);
    }
}
