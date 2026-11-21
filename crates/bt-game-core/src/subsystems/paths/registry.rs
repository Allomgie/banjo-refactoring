//! The path registry: the map's paths with their nodes, the focus slots and
//! what the followers share (`D_8012BE70`, `D_8012C014`, `core2/1EB0AD0.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g2/paths.md` T2 to T6,
//! which [`Paths::registry`](super::Paths::registry) holds. The functions (F1 to
//! F12 and F21 to F29) are ported by the rest of that plan.

use crate::actors::framework::markers::MarkerId;
use crate::subsystems::paths::{NodeAction, NodeAnimation, NodeControl, NodeLink, PathScripts};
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
