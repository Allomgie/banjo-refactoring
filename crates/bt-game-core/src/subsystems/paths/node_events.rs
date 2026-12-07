//! `subsystems::paths::node_events` (TU `gl/spline/node.c`): what a path node does to the actor that
//! passes it. A leaf of the root's `paths` module: the root's [`trigger_nodes`] reaches
//! [`run_node`] through [`PathLeafWorld::run_node`], once per node a follower passes.
//!
//! An *action node* starts a script, fades the actor, opens a scripted dialog or sets a game flag
//! and may then jump the actor to another node; a *control node* sets the follower's wait, its
//! animation, its orientation mode, its travel direction, its speed class and the window over
//! which it blends angles or speed towards another node.
//!
//! | Original | Rust |
//! |---|---|
//! | `_glsplinenode_entrypoint_0` | [`jiggy_count_hook`] (one body with `_glsplinecs_entrypoint_0`) |
//! | `_glsplinenode_entrypoint_1` | [`run_node`] (with the helpers `run_action_node`, `run_control_node`, `open_window`) |
//!
//! # State
//!
//! `D_808009B0_glsplinenode` (the follower's speed class per node class, ROM content) is
//! [`NodeEventTables::speed_classes`], a field of the root's [`Paths`](super::Paths).
//!
//! # Equivalence decisions
//!
//! - **The node's words** are views of the four words of the root's [`PathNode`]
//!   ([`NodeControl`], [`NodeAnimation`], [`NodeAction`], [`NodeLink`]); an action node and a
//!   control node read the same words differently, so a word has an accessor per reading.
//! - **The result** is [`NodeOutcome`] (the original returns 0 or 2); the caller's
//!   [`PathLeafWorld::run_node`] maps it back and the root's walk never stops on it.
//! - **A kept sign** (R3): the travel kinds that "keep" the speed's sign leave `-0.0` and NaN as
//!   they are; the original negates only below 0.
//! - **The actor** the original takes as a union of a pointer and a word is an [`ActorIndex`].
//!
//! # Glitch candidates (DEVIATIONS rows, reachability unknown)
//!
//! - **G7** a jump to a node id no path has: the original stores uninitialised locals; the port
//!   stops with `paths: a node jumps to a node no path has`.
//! - **G8** a window whose end node is not in the path's list: the original reads the record
//!   behind the list; the port stops with `paths: a window ends at a node the path does not
//!   have`.
//! - **G11** a node run for an actor without a follower: `paths: run_node on an actor without a
//!   follower`.
//!
//! [`trigger_nodes`]: super::follower::trigger_nodes
//! [`PathLeafWorld::run_node`]: super::registry::PathLeafWorld::run_node
//! [`PathNode`]: super::registry::PathNode

use super::PathId;
use super::follower::{bit_field, set_orientation_mode};
use super::registry::{PathNode, path, path_nodes, speed_to_end};
use super::script::{
    NO_ANGLE, PathScriptWorld, find_node, follower_of, jiggy_count_hook, set_fade,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::flags::FadeState;
use crate::subsystems::progress::GameFlag;
use bt_core::math::spline_path::arc_length_between;
use bt_render::animation::controller::{Direction, PlaybackType};

/// Word +0x04 of a path node: a control node's reading, and an action node's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeControl(pub u32);

impl NodeControl {
    /// Control view, bits 31 to 21: the id of the node whose time ends this node's window; 0 for
    /// none.
    pub fn window_end_node(self) -> u32 {
        bit_field(self.0, 21, 11)
    }

    /// Control view, bits 19 and 18: the speed class (an index of
    /// [`NodeEventTables::speed_classes`]); 0 for none.
    pub fn speed_class(self) -> u32 {
        bit_field(self.0, 18, 2)
    }

    /// Control view, bits 17 and 16: what the window blends (bit 0 the angles, bit 1 the speed).
    pub fn window_blend(self) -> u32 {
        bit_field(self.0, 16, 2)
    }

    /// Control view, bits 15 to 7: the node's pitch in whole degrees.
    pub fn pitch(self) -> u32 {
        bit_field(self.0, 7, 9)
    }

    /// Control view, bits 6 to 4: the orientation mode the follower takes.
    pub fn orientation_mode(self) -> u32 {
        bit_field(self.0, 4, 3)
    }

    /// Bits 3 to 1: the node's kind (a control node: 2 to 5 travel, 6 the third travel mode; an
    /// action node: 0 starts a script, 6 sets a game flag, 7 fades).
    pub fn kind(self) -> u32 {
        bit_field(self.0, 1, 3)
    }

    /// Bit 0: a timed node (the loader's test).
    pub fn timed(self) -> bool {
        self.0 & 1 != 0
    }

    /// Action view, bit 31: the fade's direction (0 fades out, 1 fades in).
    pub fn fade_direction(self) -> u32 {
        bit_field(self.0, 31, 1)
    }

    /// Action view, bits 30 to 16: the fade's speed in quarters.
    pub fn fade_speed_quarters(self) -> u32 {
        bit_field(self.0, 16, 15)
    }

    /// Action view, bits 15 to 8: the scripted dialog's second word.
    pub fn dialog_second(self) -> u32 {
        bit_field(self.0, 8, 8)
    }

    /// Action view, bits 7 to 4: the scripted dialog's third word.
    pub fn dialog_third(self) -> u32 {
        bit_field(self.0, 4, 4)
    }

    /// Action view, bits 31 to 16: the game flag a node of kind 6 sets.
    pub fn flag(self) -> u32 {
        bit_field(self.0, 16, 16)
    }
}

/// Word +0x08 of a path node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeAnimation(pub u32);

impl NodeAnimation {
    /// Bits 31 to 22: the cutscene animation index.
    pub fn sequence(self) -> u32 {
        bit_field(self.0, 22, 10)
    }

    /// Bits 21 to 11: the animation's duration in quarters of a second.
    pub fn duration_quarters(self) -> u32 {
        bit_field(self.0, 11, 11)
    }

    /// Bit 10: the node starts the animation.
    pub fn starts_animation(self) -> bool {
        self.0 >> 10 & 1 != 0
    }

    /// Bit 9: the node sets the speed that reaches the path's end in a time.
    pub fn sets_speed_to_end(self) -> bool {
        self.0 >> 9 & 1 != 0
    }

    /// Bit 8: the node sets the wait (or the wait mode).
    pub fn sets_wait(self) -> bool {
        self.0 >> 8 & 1 != 0
    }

    /// Bits 7 to 0: the path's index (written by the loader).
    pub fn path_index(self) -> u8 {
        self.0 as u8
    }
}

/// Word +0x0C of a path node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeAction(pub u32);

impl NodeAction {
    /// Control view, bits 31 to 23: the node's yaw in whole degrees.
    pub fn yaw(self) -> u32 {
        bit_field(self.0, 23, 9)
    }

    /// Control view, bits 22 to 12: a time in quarters of a second (the speed to the end, the
    /// window's speed).
    pub fn time_quarters(self) -> u32 {
        bit_field(self.0, 12, 11)
    }

    /// Bits 11 to 1: the jump's node id, or the wait (quarters) or the wait mode (plus 0x69).
    pub fn value(self) -> u32 {
        bit_field(self.0, 1, 11)
    }

    /// Bit 0: an action node (else a control node).
    pub fn is_action(self) -> bool {
        self.0 & 1 != 0
    }

    /// Action view, bits 31 to 24: the script the node starts; 0 for none.
    pub fn script(self) -> u32 {
        bit_field(self.0, 24, 8)
    }

    /// Action view, bit 21: the node opens a scripted dialog.
    pub fn starts_dialog(self) -> bool {
        self.0 >> 21 & 1 != 0
    }

    /// Action view, bits 20 to 13: the dialog the node opens.
    pub fn dialog(self) -> u32 {
        bit_field(self.0, 13, 8)
    }
}

/// Word +0x10 of a path node (its links).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeLink(pub u32);

impl NodeLink {
    /// Bits 31 to 21: the node's own id.
    pub fn id(self) -> u32 {
        bit_field(self.0, 21, 11)
    }

    /// Action view, bits 9 to 4: the scripted dialog's first word.
    pub fn dialog_first(self) -> u32 {
        bit_field(self.0, 4, 6)
    }

    /// Bit 8: copied into the follower's [`node_link_bit`](super::follower::FollowerHolds::node_link_bit).
    pub fn holds_bit(self) -> bool {
        self.0 >> 8 & 1 != 0
    }

    /// Bit 7: the action's value is a wait mode (else a wait).
    pub fn value_is_wait_mode(self) -> bool {
        self.0 >> 7 & 1 != 0
    }

    /// Action view, bit 3: a node of kind 7 sets the fade.
    pub fn sets_fade(self) -> bool {
        self.0 >> 3 & 1 != 0
    }
}

/// The node events' state: `D_808009B0_glsplinenode`, the follower's speed class per node class
/// (8 halfwords of ROM content, loaded by `bt_game`'s loader). A field of the root's
/// [`Paths`](super::Paths).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeEventTables {
    pub speed_classes: [i16; 8],
}

/// What a node did (`_glsplinenode_entrypoint_1`'s result).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeOutcome {
    /// 0: the follower stays where it is.
    Stayed,
    /// 2: the node moved the actor to another node.
    Jumped,
}

/// Runs node `node` of path `path` for `actor`: an action node starts a script, fades the actor
/// or opens a dialog, or sets a game flag, then jumps to the node its value names; a control node
/// sets the wait, the animation, the orientation mode, the travel, the speed class and the window
/// towards its end node.
///
/// # Panics
///
/// For a node the path does not have, for an actor without a follower (G11) where the node
/// touches it, for a jump to a node no path has (G7) and for a window whose end node is not in
/// the list (G8).
#[doc(alias = "glsplinenode_entrypoint_1")]
pub fn run_node<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    path_id: PathId,
    node: usize,
) -> NodeOutcome {
    let record = *path_nodes(&world.paths().registry, path_id)
        .and_then(|nodes| nodes.get(node))
        .unwrap_or_else(|| panic!("paths: node {node} beyond the list of path {}", path_id.0));
    if record.action.is_action() {
        run_action_node(world, actor, &record)
    } else {
        run_control_node(world, actor, path_id, &record);
        NodeOutcome::Stayed
    }
}

/// An action node: its kind's effect, then the jump its value names.
fn run_action_node<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    node: &PathNode,
) -> NodeOutcome {
    match node.control.kind() {
        0 => {
            let script = node.action.script();
            if script != 0 {
                let clock = world.paths().registry.clock;
                let follower = follower_of(world, actor, "run_node");
                follower.head.set_script(script as u8);
                follower.start_time = clock;
                follower.head.set_command(0);
                follower.saved_elapsed = 0.0;
            }
        }
        7 => {
            if node.link.sets_fade() {
                let state = if node.control.fade_direction() == 0 {
                    FadeState::OutAndDelete
                } else {
                    FadeState::In
                };
                let quarters = node.control.fade_speed_quarters();
                let speed = if quarters != 0 {
                    quarters as f32 * 0.25
                } else {
                    0.0
                };
                set_fade(world.actors_mut().get_mut(actor), state, speed);
            }
            if node.action.starts_dialog() {
                world.start_script_dialog(
                    node.action.dialog() as i32,
                    node.link.dialog_first() as i32,
                    node.control.dialog_second() as i32,
                    node.control.dialog_third() as i32,
                    Some(jiggy_count_hook::<W>),
                );
            }
        }
        6 => world.store_progress_flag(GameFlag(node.control.flag() as u16), 1),
        _ => {}
    }
    if node.action.value() == 0 {
        return NodeOutcome::Stayed;
    }
    jump_to_node(world, actor, node.action.value() as i32);
    NodeOutcome::Jumped
}

/// The jump of an action node: the follower takes the node's path and parameter, the actor its
/// position and the angles the node has.
fn jump_to_node<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, id: i32) {
    let current = follower_of(world, actor, "run_node").head.path();
    let target = find_node(world, id, current)
        .unwrap_or_else(|| panic!("paths: a node jumps to a node no path has"));
    let follower = follower_of(world, actor, "run_node");
    follower.head.set_path(target.path);
    follower.t = target.t;
    let actor = world.actors_mut().get_mut(actor);
    actor.position = target.position;
    if target.yaw != NO_ANGLE {
        actor.rotation.y = target.yaw;
        actor.target_yaw = actor.rotation.y;
    }
    if target.pitch != NO_ANGLE {
        actor.rotation.x = target.pitch;
        actor.target_pitch = actor.rotation.x;
    }
}

/// A control node: the wait, the animation, the orientation, the travel, the speed class, the
/// window and the target angles.
fn run_control_node<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    path_id: PathId,
    node: &PathNode,
) {
    if node.animation.sets_wait() {
        let value = node.action.value();
        let follower = follower_of(world, actor, "run_node");
        if node.link.value_is_wait_mode() {
            follower
                .options
                .set_wait_mode((value as i32).wrapping_sub(0x69) as u32);
        } else {
            follower.wait = value as f32 / 4.0;
        }
    }
    if node.animation.starts_animation() {
        start_node_animation(world, actor, node);
    }
    set_orientation_mode(world, actor, node.control.orientation_mode() as i32);
    travel(world, actor, node.control.kind());
    if node.control.speed_class() != 0 {
        let class = world.paths().node_events.speed_classes[node.control.speed_class() as usize];
        follower_of(world, actor, "run_node")
            .holds
            .set_speed_class(class as u32);
    }
    let follower = follower_of(world, actor, "run_node");
    if follower.holds.node_link_bit() != node.link.holds_bit() {
        follower.holds.set_node_link_bit(node.link.holds_bit());
    }
    if node.animation.sets_speed_to_end() {
        let follower = follower_of(world, actor, "run_node");
        let (route, t) = (follower.head.path(), follower.t);
        let speed = speed_to_end(
            &world.paths().registry,
            route,
            t,
            node.action.time_quarters() as i32,
        );
        follower_of(world, actor, "run_node").speed = speed;
    }
    if node.control.window_end_node() != 0 {
        let end = *path_nodes(&world.paths().registry, path_id)
            .and_then(|nodes| {
                nodes
                    .iter()
                    .find(|n| n.link.id() == node.control.window_end_node())
            })
            .unwrap_or_else(|| panic!("paths: a window ends at a node the path does not have"));
        open_window(world, actor, node, &end);
    }
    let follower = follower_of(world, actor, "run_node");
    let (faces, focus, follow) = (
        follower.options.faces_player(),
        follower.options.focus(),
        follower.holds.follow(),
    );
    if !faces && follow == 0 && focus == 0 {
        let (yaw, pitch) = (
            follower.options.interpolates_yaw(),
            follower.options.interpolates_pitch(),
        );
        let actor = world.actors_mut().get_mut(actor);
        if yaw {
            actor.target_yaw = node.action.yaw() as f32;
        }
        if pitch {
            actor.target_pitch = node.control.pitch() as f32;
        }
    }
}

/// The node's animation: the controller (taken if the actor has none), the index of the node's
/// sequence, the duration, forward, started.
fn start_node_animation<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, node: &PathNode) {
    let existing = world.animation_of(actor);
    let duration = node.animation.duration_quarters() as f32 / 4.0;
    let follower = follower_of(world, actor, "run_node");
    follower.animation_duration = duration;
    let animation = world.sequence_animation(node.animation.sequence() as i32, false);
    let follower = follower_of(world, actor, "run_node");
    follower.options.set_animation(animation as u32);
    let index = follower.options.animation();
    let duration = follower.animation_duration;
    let controller = existing.unwrap_or_else(|| {
        let controller = world.acquire_animation(actor);
        world.reset_animation(controller);
        controller
    });
    world.set_animation_index(controller, index as i16);
    world.set_animation_duration(controller, duration);
    world.set_animation_direction(controller, Direction::Forward);
    world.start_animation(controller);
}

/// The travel the node's kind sets: the mode, the speed's sign and the playback of the actor's
/// animation. A kind that keeps the sign leaves `-0.0` and NaN as they are (R3).
fn travel<W: PathScriptWorld>(world: &mut W, actor: ActorIndex, kind: u32) {
    let (mode, positive, playback) = match kind {
        2 => (0, Some(true), Some(PlaybackType::Once)),
        3 => (0, Some(false), Some(PlaybackType::Once)),
        4 => (1, Some(true), Some(PlaybackType::Loop)),
        5 => (1, Some(false), Some(PlaybackType::Loop)),
        6 => (2, None, None),
        _ => return,
    };
    let follower = follower_of(world, actor, "run_node");
    follower.holds.set_travel_mode(mode);
    if let Some(positive) = positive {
        let speed = follower.speed;
        follower.speed = match (positive, speed < 0.0) {
            (true, true) | (false, false) => -speed,
            _ => speed,
        };
    }
    if let Some(playback) = playback {
        world.set_actor_playback(actor, playback);
    }
}

/// The window from the node to its end node: the blend bits, the window's two times, and, with
/// the angles blended, the angles of both nodes and the actor's rotation; with the speed blended,
/// the speeds.
fn open_window<W: PathScriptWorld>(
    world: &mut W,
    actor: ActorIndex,
    node: &PathNode,
    end: &PathNode,
) {
    let blend = node.control.window_blend();
    let follower = follower_of(world, actor, "run_node");
    follower.blend.set_blend_mode(blend);
    follower.blend.set_on_clock(false);
    follower.window_start = node.t;
    follower.window_end = end.t;
    if blend & 1 != 0 {
        follower.angles.set_yaw_start(node.action.yaw());
        follower.angles.set_yaw_end(end.action.yaw());
        follower.angles.set_pitch_start(node.control.pitch());
        follower.blend.set_pitch_end(end.control.pitch());
        let (yaw, pitch) = (follower.angles.yaw_start(), follower.angles.pitch_start());
        let actor = world.actors_mut().get_mut(actor);
        actor.target_yaw = yaw as f32;
        actor.rotation.y = actor.target_yaw;
        actor.target_pitch = pitch as f32;
        actor.rotation.x = actor.target_pitch;
    }
    if blend & 2 != 0 {
        let follower = follower_of(world, actor, "run_node");
        let (speed, route) = (follower.speed, follower.head.path());
        follower.start_speed = speed;
        let route = path(&world.paths().registry, route)
            .unwrap_or_else(|| panic!("paths: a window on a follower without a path"));
        let length = arc_length_between(route.subtype, &route.points, end.t, 1.0);
        follower_of(world, actor, "run_node").end_speed =
            length / (end.action.time_quarters() as f32 / 4.0);
    }
}
