//! Spline paths and path following.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the path id [`PathId`] (T25), the
//! state [`Paths`] (S8) with the state trait [`PathState`] (F8) and the service
//! trait [`PathWorld`] (F27 and the methods the plans add by R-up). The
//! submodules are the files the plan of this module names in its section 6
//! (`g2/paths.md`: [`registry`], [`follower`]); each declares the records the
//! plan puts there and is filled by that plan's functions.
//!
//! Original globals: `D_80136EC0` is [`Paths::followers`], `D_8012BE70` and
//! `D_8012C014` are [`Paths::registry`]. The records of 4d L8's leaves
//! ([`Paths::loader`], [`Paths::node_events`] and the node views) are
//! provisional.

use crate::actors::framework::array::Actor;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::snapshot::PathFollowerState;
use crate::subsystems::paths::follower::PathFollower;
use crate::subsystems::paths::registry::PathRegistry;
use crate::world::spatial::SurfaceFlags;
use bt_core::collections::FreeListPool;
use bt_core::math::vec3::{IntVec3, Vec3};

pub mod find;
pub mod follower;
pub mod loader;
pub mod node_events;
pub mod registry;
pub mod script;
pub mod spline_follower;
pub mod timed_spline;

/// A path of the map's path set (T25; O4: -1 is none): the index of the path.
/// The original tests the index twice, `== -1` and `>= 0`; the callers found
/// treat the two alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PathId(pub i32);

/// The provisional records of 4d L8's leaves, which the registry and the
/// followers hold. **Provisional declarations of wave 4b's step K0-D**
/// (R-field, P4-05: Q-4dL8-8, Q-4dL8-11): the owner is 4d's leaf, which
/// completes each. `PathLoader` is the loader's state (ROM content, filled
/// by `bt_game`'s loader), `NodeEventTables` the node events' tables,
/// `PathScripts` the decoded script asset, and the four `Node...` words the
/// views of a path node's packed words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathLoader {}

/// See [`PathLoader`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeEventTables {}

/// See [`PathLoader`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathScripts {}

/// See [`PathLoader`]: the word at +0x04 of a path node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeControl(pub u32);

/// See [`PathLoader`]: the word at +0x08 of a path node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeAnimation(pub u32);

/// See [`PathLoader`]: the word at +0x0C of a path node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeAction(pub u32);

/// See [`PathLoader`]: the word at +0x10 of a path node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeLink(pub u32);

/// S8 [fixed: the interface's two fields; the leaves' state fields by
/// R-field, P4-05 (Q-4dL8-8 (a), Q-4dL8-11 (e))].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paths {
    /// T1: the followers, ids in the actors' `path_follower`.
    pub followers: Option<FreeListPool<PathFollower>>,
    /// T2.
    pub registry: PathRegistry,
    /// L8 loader's state (`PathLoader`, its T2): ROM content, filled by
    /// `bt_game`'s loader.
    pub loader: PathLoader,
    /// L8 node events' tables (`NodeEventTables`).
    pub node_events: NodeEventTables,
    /// T3 (`D_8011B920`, D-4b-6): the switch the node walk reads; set from
    /// the ROM's word by the paths' loader, `false` by `Default` (the word is
    /// 0 in the build, and no function writes it). When it is set, a node's
    /// stop that ends a walk moves the follower's parameter 0.00001 past the
    /// value it had before the node ran.
    pub node_nudge: bool,
}

/// F8. The state trait.
pub trait PathState {
    /// The state of `subsystems::paths`, to read.
    fn paths(&self) -> &Paths;
    /// The state of `subsystems::paths`, to change.
    fn paths_mut(&mut self) -> &mut Paths;
}

/// Up-calls into `subsystems::paths` and its leaves (`find`, `loader`; 4b's
/// F27 with the methods the plans add by R-up). The first thirteen methods
/// are 4a's committed ones, typed with [`PathId`] (T25); the rest are F27's
/// `advance_path_clock` and the additions of `g2/paths.md` for the spline
/// camera and the spline mode (P4-05: Q-4dL1-50).
pub trait PathWorld {
    /// Makes the pool of path followers. The original's `func_80105410`.
    fn init_path_followers(&mut self);
    /// Frees the pool of path followers. The original's `func_80105438`.
    fn free_path_followers(&mut self);
    /// The focus entry (1 to 7, 0 for none) of the actor's path follower:
    /// the original's `func_80105494`, which hands out the follower, and
    /// bits 8 to 6 of the follower's word at +0x24, which the caller reads.
    fn path_focus(&mut self, actor: ActorIndex) -> u32;
    /// Releases a focus entry of the path registry. The original's
    /// `func_800D8808`.
    fn release_path_focus(&mut self, focus: u32);
    /// Releases the actor's path follower. The original's `func_80105634`.
    fn release_path_follower(&mut self, actor: ActorIndex);
    /// Finds the path from one point to another (`_glsplinefind_entrypoint_4`);
    /// the path's index, -1 for none (a `PathId` of 4b's `subsystems::paths`,
    /// T25, once it exists).
    fn find_path_through(&mut self, from: &IntVec3, to: &IntVec3) -> PathId;
    /// Finds the path through a point (`_glsplinefind_entrypoint_2`).
    fn find_path_at(&mut self, position: &IntVec3) -> PathId;
    /// Makes a path follower for an actor of the array (`func_8010556C`).
    fn acquire_path_follower(&mut self, actor: ActorIndex);
    /// The two stores of `func_80108DC0` into the actor's new follower: the
    /// path and the parameter along it (no call in the original).
    fn set_follower_path(&mut self, actor: ActorIndex, path: PathId, parameter: f32);
    /// The parameter of a point along a path (`func_800D7520`, then
    /// `func_800C82CC` on its result).
    fn path_parameter(&mut self, path: PathId, point: &Vec3) -> f32;
    /// The state of the actor's path follower as the snapshot keeps it
    /// (`func_80105494` and the copy of the follower's 0x48 bytes).
    fn path_follower_state(&mut self, actor: ActorIndex) -> PathFollowerState;
    /// Makes a path follower for a staged actor and copies the saved state
    /// into it (`func_8010556C`).
    fn restore_path_follower(&mut self, staged: &mut Actor, state: &PathFollowerState);
    /// Moves an actor along its path (`func_80105834`; 4b's `follow_path`,
    /// F27): the shadow kind's alternative update. Step R-D,
    /// `g1/animation.md` §5.1, `g1/presentation.md` F8.
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_800D8744` (4b F27): keeps the clock's last value and adds 60 times the frame's time (the intro's own time while it runs).
    fn advance_path_clock(&mut self);
    /// `func_800D7520` with `func_800C7A68` (R-up, P4-05: Q-4dL1-50, Q-4c4-11; `g2/paths.md`): the point of the path at the parameter `t`.
    fn path_position(&mut self, path: PathId, t: f32) -> Vec3;
    /// `func_800C810C` (R-up, `g2/paths.md`): the path's direction at the parameter `t`.
    fn path_tangent(&mut self, path: PathId, t: f32) -> Vec3;
    /// `func_800C7B28` (R-up, `g2/paths.md`): the length of the path between two parameters, in `steps` steps.
    fn path_arc_length(&mut self, path: PathId, from: f32, to: f32, steps: i32) -> f32;
    /// `func_800C7FD4` (R-up, `g2/paths.md` F1): `t` moved on by `distance` along the path.
    fn advance_path_parameter(&mut self, path: PathId, t: f32, distance: f32) -> f32;
    /// (R-up, `g2/paths.md`; `g2/collision_resolve.md` F9 on the path): the parameter of the farthest point from `t` on that the point can see, `skip` the surfaces the line of sight passes.
    fn visible_path_parameter(
        &mut self,
        path: PathId,
        t: f32,
        point: &Vec3,
        skip: SurfaceFlags,
    ) -> f32;

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_glsplinefind_entrypoint_3`. The path with a node exactly at a position (4b's `PathId`; P2-114).
    fn find_path_at_point(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
    ) -> crate::subsystems::paths::PathId;
    /// `_susplinet_entrypoint_16`. Moves a timed spline's time on; at a branch key it jumps by the game flag 0x644.
    fn advance_timed_spline(
        &mut self,
        spline: &mut crate::subsystems::paths::timed_spline::TimedSpline,
        time: f32,
        new_time: f32,
    );
    /// `_susplinet_entrypoint_19`. A new timed spline (`TimedSpline::new`), and the game flag 0x644 cleared: the original's one call (P2-114 (b); `reset_timed_spline_branch` is dropped).
    fn new_timed_spline(
        &mut self,
        count: i32,
        vector_channels: i32,
        scalar_channels: i32,
    ) -> crate::subsystems::paths::timed_spline::TimedSpline;
}
