//! The map's environment markers: five node ids the map may hold, each with a
//! hook that runs when the map loads, in every frame and when it ends
//! (`core2/1EA0AA0.c`, `func_800C71B0` to `func_800C7574`).
//!
//! The records of `g1/manager.md` T10 to T12 are
//! [`WorldManager::environment`](super::WorldManager::environment)'s; the
//! functions are F21 to F32. The table `D_8011A8A0` is initialised data
//! (R-1.10): its node ids are ROM content, loaded by `bt_game`
//! ([`EnvironmentMarkers::node_ids`]); its three function pointers per entry
//! are the enum [`EnvironmentHook`] (R-hook), assigned by
//! [`environment_hooks`] (Q-4b1-4); the word `+0x04` of an entry is the state
//! [`EnvironmentMarkers::found`].
//!
//! # Equivalence decisions
//!
//! - **The hooks are a `match`** ([`run_environment_hook`]): the original calls
//!   the function pointer of the entry with the entry's address; the port
//!   passes the entry's index. `func_800C72C0` and `func_800C72EC` are the
//!   same code and one variant, [`EnvironmentHook::ForgetOnce`].
//! - **The node's value** is the nine top bits of the halfword at `+0x06` of
//!   the node the entry found
//!   ([`NodeProp::radius`](crate::actors::framework::props::NodeProp::radius)), read through the
//!   framework's props. A hook that runs has a found node: the port panics
//!   without one.
//! - **The frame-rate votes** are five calls of [`vote_frame_divisor`] in the
//!   original's order: all five ask whether the map has their node, the first
//!   one that does decides (the original's divisor 0 stands for no vote, the
//!   port's `None`).
//! - **The table's assignment of hooks** (which entry has which hook) is
//!   initialised data of the build; [`environment_hooks`] states it as code
//!   (Q-4b1-4), and the specification's table block holds the same
//!   assignment, so that the oracle compares the hooks the port runs with the
//!   ones the original calls through the table's pointers. The node ids stay
//!   ROM content: loaded into [`EnvironmentMarkers::node_ids`] by `bt_game`
//!   (the oracle's cases draw them).

use crate::actors::framework::props::NodePropRef;
use crate::actors::framework::world::{ActorWorld, EngineWorld, MusicWorld, SoundWorld};
use crate::world::manager::{ManagerState, WorldState};
use crate::world::spatial::GridWorld;
use crate::world::transit::TransitWorld;
use bt_core::math::scalar::remap_clamped;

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

impl EnvironmentMarkers {
    /// F32 \[fixed\]. The frame hooks run only while the world plays. The
    /// original's first parameter (the state before) is not used and not
    /// ported.
    #[doc(alias = "func_800C7574")]
    pub fn world_state_changed(&mut self, next: WorldState) {
        self.frame_hooks_enabled = u8::from(next == WorldState::PLAYING);
    }
}

/// The bound of the hooks.
pub trait EnvironmentWorld:
    ManagerState + ActorWorld + MusicWorld + SoundWorld + TransitWorld + GridWorld + EngineWorld
{
}

impl<W> EnvironmentWorld for W where
    W: ManagerState + ActorWorld + MusicWorld + SoundWorld + TransitWorld + GridWorld + EngineWorld
{
}

/// F21 \[fixed form; R-hook\]. The hooks of a table entry: the conversion of
/// the table `D_8011A8A0` (Q-4b1-4), compared with the build's table by the
/// oracle test.
///
/// # Panics
///
/// For an entry beyond the table's five: the original would read past the
/// table.
pub fn environment_hooks(entry: usize) -> EnvironmentHooks {
    use EnvironmentHook::{ForgetOnce, MusicVolume, Nothing, Reverb, SoftReset, TrackVolume};
    let (on_load, on_frame) = match entry {
        0 => (Some(ForgetOnce), Some(Nothing)),
        1 => (Some(ForgetOnce), Some(SoftReset)),
        2 => (Some(TrackVolume), None),
        3 => (Some(MusicVolume), None),
        4 => (Some(Reverb), None),
        _ => panic!(
            "environment_hooks: the table has {ENVIRONMENT_MARKER_COUNT} entries, \
             there is no entry {entry}"
        ),
    };
    EnvironmentHooks {
        on_load,
        on_frame,
        on_leave: None,
    }
}

/// F22 \[fixed\]. The scale an entry's node asks for: its nine-bit value
/// (`NodeProp`'s radius view, 0 to 100 in the maps) mapped from 50..100 to
/// 0..1 and clamped; the default for exactly 50.
///
/// # Panics
///
/// If the entry has no found node: the original reads through a null pointer.
#[doc(alias = "func_800C71B0")]
pub fn marker_scale<W: EnvironmentWorld>(world: &W, entry: usize, default_scale: f32) -> f32 {
    let node = world.manager().environment.found[entry]
        .expect("marker_scale: the entry has no found node (the original reads a null pointer)");
    let value = world.framework().props.node(node).radius();
    if value == 50 {
        default_scale
    } else {
        remap_clamped(value as f32, 50.0, 100.0, 0.0, 1.0)
    }
}

/// F23 \[fixed\]. Runs a hook for an entry: the `match` over
/// [`EnvironmentHook`].
pub fn run_environment_hook<W: EnvironmentWorld>(
    world: &mut W,
    hook: EnvironmentHook,
    entry: usize,
) {
    match hook {
        EnvironmentHook::MusicVolume => set_music_volume_from_marker(world, entry),
        EnvironmentHook::Reverb => set_reverb_from_marker(world, entry),
        EnvironmentHook::TrackVolume => set_track_volume_from_marker(world, entry),
        EnvironmentHook::ForgetOnce => {
            forget_marker_once(&mut world.manager_mut().environment, entry);
        }
        EnvironmentHook::Nothing => {}
        EnvironmentHook::SoftReset => soft_reset_from_marker(world, entry),
    }
}

/// F24 \[fixed\]. `MusicVolume`: the theme's volume from the node.
#[doc(alias = "func_800C7230")]
pub fn set_music_volume_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) {
    let scale = marker_scale(world, entry, 0.2);
    world.set_theme_volume(scale);
}

/// F25 \[fixed\]. `Reverb`: the sound effects' reverb offset from the node,
/// scale 1.
#[doc(alias = "func_800C725C")]
pub fn set_reverb_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) {
    let offset = marker_scale(world, entry, 0.51);
    world.set_reverb_settings(offset, 1.0);
}

/// F26 \[fixed\]. `TrackVolume`: the music's default pair on, with the node's
/// scale.
#[doc(alias = "func_800C7290")]
pub fn set_track_volume_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) {
    let scale = marker_scale(world, entry, 0.2);
    world.set_default_pair(true, scale);
}

/// F27 \[fixed\]. `ForgetOnce`: while armed, disarms and forgets the entry's
/// node.
#[doc(alias = "func_800C72C0")]
#[doc(alias = "func_800C72EC")]
pub fn forget_marker_once(markers: &mut EnvironmentMarkers, entry: usize) {
    if markers.forget_armed != 0 {
        markers.forget_armed = 0;
        markers.found[entry] = None;
    }
}

/// F28 \[fixed\]. `SoftReset`: the leaf `goto`'s soft reset with two zeros.
#[doc(alias = "func_800C7310")]
pub fn soft_reset_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) {
    let _ = entry;
    world.soft_reset(0, 0);
}

/// F29 \[fixed\]. Whether the map has a node of an id (the prop search's
/// position query).
#[doc(alias = "func_800C7338")]
pub fn map_has_node<W: GridWorld>(world: &mut W, node_id: i32) -> bool {
    world.prop_position_by_id_float(node_id).is_some()
}

/// F30 \[fixed; O6: returned\]. One vote for the frame-rate divisor: asks for
/// the node (always), and takes `divisor` if the map has it and none is chosen
/// yet.
#[doc(alias = "func_800C7364")]
pub fn vote_frame_divisor<W: GridWorld>(
    world: &mut W,
    node_id: i32,
    divisor: i32,
    chosen: Option<i32>,
) -> Option<i32> {
    if map_has_node(world, node_id) && chosen.is_none() {
        Some(divisor)
    } else {
        chosen
    }
}

/// F31a \[fixed\]. A map's load: the theme volume and the default pair off,
/// each entry's node searched for and its load hook run, then the frame pacing
/// from the five votes (2 without a vote).
#[doc(alias = "func_800C73A4")]
pub fn load_environment_markers<W: EnvironmentWorld>(world: &mut W) {
    world.set_theme_volume_enabled(false);
    world.set_default_pair(false, 0.0);
    for entry in 0..ENVIRONMENT_MARKER_COUNT {
        let node_id = world.manager().environment.node_ids[entry];
        let found = world.first_prop_with_id(i32::from(node_id), None);
        world.manager_mut().environment.found[entry] = found;
        if found.is_some()
            && let Some(hook) = environment_hooks(entry).on_load
        {
            run_environment_hook(world, hook, entry);
        }
    }
    let mut chosen = None;
    for (node_id, divisor) in [(0x7B, 1), (0x7C, 2), (0x7D, 3), (0x7E, 4), (0x7F, 5)] {
        chosen = vote_frame_divisor(world, node_id, divisor, chosen);
    }
    world
        .frame_pacing_mut()
        .set_min_retraces(chosen.unwrap_or(2));
}

/// F31b \[fixed\]. A frame: the frame hooks of the found entries, while
/// enabled.
#[doc(alias = "func_800C7494")]
pub fn update_environment_markers<W: EnvironmentWorld>(world: &mut W) {
    if world.manager().environment.frame_hooks_enabled == 0 {
        return;
    }
    for entry in 0..ENVIRONMENT_MARKER_COUNT {
        if world.manager().environment.found[entry].is_some()
            && let Some(hook) = environment_hooks(entry).on_frame
        {
            run_environment_hook(world, hook, entry);
        }
    }
}

/// F31c \[fixed\]. A map's end: the leave hooks of the found entries, then
/// the reverb back to offset 0, scale 1.
#[doc(alias = "func_800C7500")]
pub fn leave_environment_markers<W: EnvironmentWorld>(world: &mut W) {
    for entry in 0..ENVIRONMENT_MARKER_COUNT {
        if world.manager().environment.found[entry].is_some()
            && let Some(hook) = environment_hooks(entry).on_leave
        {
            run_environment_hook(world, hook, entry);
        }
    }
    world.set_reverb_settings(0.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_five_entries_with_the_hooks_of_the_build() {
        let all: Vec<_> = (0..ENVIRONMENT_MARKER_COUNT)
            .map(environment_hooks)
            .collect();
        assert_eq!(all[0].on_load, Some(EnvironmentHook::ForgetOnce));
        assert_eq!(all[0].on_frame, Some(EnvironmentHook::Nothing));
        assert_eq!(all[1].on_frame, Some(EnvironmentHook::SoftReset));
        assert!(all.iter().all(|h| h.on_leave.is_none()));
    }

    #[test]
    #[should_panic(expected = "there is no entry 5")]
    fn an_entry_beyond_the_table_panics() {
        environment_hooks(ENVIRONMENT_MARKER_COUNT);
    }

    #[test]
    fn forgetting_once_disarms_and_clears_the_entry() {
        let mut markers = EnvironmentMarkers {
            forget_armed: 1,
            found: [Some(NodePropRef(3)); ENVIRONMENT_MARKER_COUNT],
            ..EnvironmentMarkers::default()
        };
        forget_marker_once(&mut markers, 1);
        assert_eq!(markers.forget_armed, 0);
        assert_eq!(markers.found[1], None);
        assert_eq!(markers.found[0], Some(NodePropRef(3)));
        forget_marker_once(&mut markers, 0);
        assert_eq!(markers.found[0], Some(NodePropRef(3)));
    }

    #[test]
    fn the_frame_hooks_run_only_while_the_world_plays() {
        let mut markers = EnvironmentMarkers::default();
        markers.world_state_changed(WorldState::PLAYING);
        assert_eq!(markers.frame_hooks_enabled, 1);
        markers.world_state_changed(WorldState::HELD);
        assert_eq!(markers.frame_hooks_enabled, 0);
    }
}
