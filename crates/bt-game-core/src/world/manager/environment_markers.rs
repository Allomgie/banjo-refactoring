//! The map's environment markers: five node ids the map may hold, each with a
//! hook that runs when the map loads, in every frame and when it ends
//! (`core2/1EA0AA0.c`, `func_800C71B0` to `func_800C7574`).
//!
//! Skeleton of wave 4b's step K0-D: the records of `g1/manager.md` T10 to T12,
//! which [`WorldManager::environment`](super::WorldManager::environment) holds.
//! The functions (F21 to F32) are ported by the rest of that plan. The table
//! `D_8011A8A0` is ROM content (R-1.10): the node ids are loaded by `bt_game`;
//! the hooks are the enum [`EnvironmentHook`] (R-hook).

use crate::actors::framework::props::NodePropRef;

/// T10 \[fixed\]. The entries of `D_8011A8A0`.
pub const ENVIRONMENT_MARKER_COUNT: usize = 5;

/// T11 \[fixed, R-hook\]. What an environment marker's hook does: the seven
/// functions the table names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnvironmentHook {
    /// `func_800C7230`.
    MusicVolume,
    /// `func_800C725C`.
    Reverb,
    /// `func_800C7290`.
    TrackVolume,
    /// `func_800C72C0`, `func_800C72EC` (the same code twice).
    ForgetOnce,
    /// `func_800C72E4`: empty.
    #[doc(alias = "func_800C72E4")]
    Nothing,
    /// `func_800C7310`.
    SoftReset,
}

/// The three hooks of a table entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvironmentHooks {
    pub on_load: Option<EnvironmentHook>,
    pub on_frame: Option<EnvironmentHook>,
    pub on_leave: Option<EnvironmentHook>,
}

/// T12 \[fixed\]. The environment markers' state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnvironmentMarkers {
    /// ROM content (`D_8011A8A0`, the halfword of each entry): the node ids
    /// searched for at a map's load; loaded at start-up by `bt_game`.
    pub node_ids: [i16; ENVIRONMENT_MARKER_COUNT],
    /// `D_8011A8A0` +0x04 of each entry: the node the map's search found \[O14\].
    pub found: [Option<NodePropRef>; ENVIRONMENT_MARKER_COUNT],
    /// `D_8011A904` \[O1: tested and cleared\]: lets `ForgetOnce` run once.
    /// Its first value is ROM content.
    pub forget_armed: u8,
    /// `D_8012AAF0` \[O1 form: the one writer stores 0 or 1\]: the frame hooks run.
    pub frame_hooks_enabled: u8,
}
