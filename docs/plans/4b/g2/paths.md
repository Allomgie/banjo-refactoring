# Plan: bt_game::subsystems::paths (from core2/1EA1270.c's two steppers, the spline half of 1EAF950.c, the follower half of 1EDED00.c; decomp FORK HEAD)

Group-wide questions: `collision.md` §11.

## 1. Summary

The map's paths (splines with nodes) and the actors that follow them.
The registry holds the map's paths and their node lists (filled by the
loader leaf, L8), the scripts' barriers, the follow targets, the focus
slots and the path clock. A follower (one record of 0x48 bytes per
actor, in a free-list pool) holds the path, the parameter `t`, the speed
and what holds it (a wait, a sequence flag, a script barrier, a camera
pod); a step advances `t`, places the actor on the path, triggers the
nodes passed (forward or backward, through the node-events leaf), and
turns the actor (from the tangent, a focus, a followed actor, the player
or interpolated angles). Shape: the state struct `Paths` (S8), free
functions generic over the world; the record replaces 4a's
`PathFollowerState([u8; 0x48])`.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800C7FD4`, `func_800C8070` | rw the path's cached loop parameter | 4d `scaled_frame_time` or `frame_time` (by the path's intro flag); bt_core `loop_parameter`, `spline::parameter_after_arc_length` | the stepper's | – | none | a path of 2 points or more (bt_core panics) | – | – |
| C2 | `func_800D7400`, `func_800D740C`, `func_800D7418`, `func_800D743C`, `func_800D7460`, `func_800D87B0`, `func_800D8800` | r/w the registry (`step_again`); the loader's | L8 loader 0, 1, 2 | – | – | none | – | – | – |
| C3 | `func_800D7488` [D] | w `paths` (appended) | – | none | – | none | – | the two handle lists as one `Vec` | the handle resizes |
| C4 | `func_800D7520`, `func_800D7570`, `func_800D75DC`, `func_800D86F0`, `func_800D8648` [D] | r `paths` | bt_core `position` | **a path id outside the registry (or -1 where untested): panic (G12)** | – | none | -1 or an index | – | – |
| C5 | `func_800D7708` [D] | r a path | bt_core `arc_length_between` | none | – | none | the float `from` passed in an integer register (bits unchanged) | – | – |
| C6 | `func_800D7754`, `func_800D7DE8` | rw the follower's options and holds | – | G11 | – | none | modes 1 to 7 (others: nothing) | – | – |
| C7 | `func_800D7908`, `func_800D7948` | r follower, focus slots, follow targets, clock; w target pitch and yaw, rotation, follower's speed and window | bt_core `tangent_and_angles`, `look_rotation`, `signed_angle_difference`, `normalize_degrees`; stage F `of_marker`; 4c `player_position` | G11, G13, G14; bt_core's angle traps (after the stores of the earlier angles) | the 9-bit angles as whole degrees | none | `flags` bits 0, 8 to 12 | – | the empty `func_800D7900` |
| C8 | `func_800D7E38` | r node lists; rw follower `t`, window | L8 node events | **a walk that leaves the node list: panic (G15)**; G11 | the end marker -9999 | none | node indices -1 to count | the flag `D_8011B920` from the data | – |
| C9 | `func_800D8070`, `func_800D8588` [D] | rw follower (all of C6 to C8), registry `step_again`; w actor position, rotation | C1, C4, C7, C8; `progress_flag`, `clear_progress_flag`, 4d `sequence_flag`, L1 `main_node_camera_crosses_this_frame` (the pod's time test, P4-14); L8 script | G11, G12 | – | none | – | – | – |
| C10 | `func_800D8744` | rw `clock`, `previous_clock` | `frame_time` or 4d `scaled_frame_time` (by `intro_sync_clock`) | none | – | none | – | – | – |
| C11 | `func_800D87D4`, `func_800D87EC`, `func_800D8808` | rw follow targets, focus slots | – | G13, G14 | – | none | slot 0 to 32; focus 1 to the slot count | – | – |
| C12 | `func_80105410`, `func_80105438` | w `followers` | `FreeListPool` | none | – | none | – | the pool of `D_80136EC0` | – |
| C13 | `func_80105494` [D], `func_8010556C`, `func_80105634` | rw `followers`; actor `path_follower`, behaviour bit 4 | bt_assets `AnimationSettings::default_mode_flag` (`func_800E6A00`, L8 loader's name, P4-14) | none | – | none | – | – | – |
| C14 | `func_801054D4` [D], `func_80105834` [D], `func_80105854`, `func_8010588C` | rw follower; actor position; marker bit | C9, physics `move_actor` (one snap step), stage F `mark_for_deletion`; 4a `set_collidable(false)` | G11; C9's; `move_actor`'s | – | none | – | – | – |
| C15 | `func_8010568C`, `func_801056EC`, `func_8010573C`, `func_801058C4`, `func_80105998`, `func_80105A5C`, `func_80105A9C`, `func_80105AC4` [D], `func_80105AE8` [D], `func_80105B0C`, `func_80105BAC` [D], `func_80105BE0` | rw follower; actor position, target angles, rotation | C4, C7's angle calls, C13, `mark_for_deletion` | G11, G12 | – | none | – | – | – |

**Exceptions.** O6: C1 returns the parameter (and the wrap flag);
C4 returns the path, the nodes, the count, the position. The follower,
the registry and the actor's position and angles are state, written in
place. O7: C7 writes the target yaw before the target pitch (the
tangent) and the rotation's yaw before its pitch (the end); C9 writes
`previous_t`, then `t`, then the position. O8: none. O9: C7's stopping
input is a non-finite tangent angle (bt_core's trap after the yaw's
store).

**[D] forms.** `func_801054D4`, `func_80105834`, `func_8010568C`,
`func_801056EC`, `func_80105AC4`, `func_80105AE8`, `func_80105BAC` and
`func_800D8588` call the follower's getter (or the step) without an
argument: the actor is still in the first argument register; the port
passes it. `func_800D7488` is K&R with two `s16` handles; the port takes
the two parsed values. `func_800D8648` is `int` without a `return`
(no caller uses a result).

**G rows.** G11: the original reads or writes the follower without a
null test in C6 to C9, `func_801054D4`, `func_801056EC`,
`func_8010573C`, `func_80105998`, `func_80105A5C`, `func_80105A9C`,
`func_80105AC4`, `func_80105AE8`, `func_80105B0C`: an actor without a
follower panics ("paths: <function> on an actor without a follower"),
a glitch candidate. G12: a path id beyond the registry or -1 in
`func_800D86F0`, `func_800D7E38`, `func_800D7708`, `func_800D8648`
reads beside the handle list: panic ("paths: no path <id>"). G13: a
follow slot beyond the table (the 6-bit field allows 63, the table
holds 33): panic. G14: a focus number beyond the slots: panic. G15: a
node walk whose end lies behind its start reads past the node list:
panic. All glitch candidates (Q-4b2-24, P1-22), each with its unique
message and a DEVIATIONS row marked as a glitch candidate. What the rows
state (`CASE_CHECKS_W4.md` Q-4b2-24): G12 to G15 are **data-driven, not
walked** (path ids from the map's path data and the kinds' path lookups,
the follow slot from the spline events' packed word, the focus number
and the node order from the path records: ROM content; reachability
unsettled); G11 depends on whether a wave-5 kind calls a follower
function before `start_path` (the kinds' code, not read). No row claims
"no caller passes it".

## 3. State (ids T)

| Id | Original | Rust | Rule |
|---|---|---|---|
| T1 | `D_80136EC0` | `Paths::followers` | interface S8, row 197 |
| T2 | `D_8012BE70` (0x1AC bytes, with `D_8012BF70`, `D_8012BFF4`, `D_8012BFF6`, `D_8012BFFC`, `D_8012C000`, `D_8012C014`, `D_8012BE6F` as views) | `Paths::registry` | interface S8, row 198 |
| T3 | `D_8011B920` | `node_nudge()` (a constant from the data) | written by no function |

```rust
//! `bt_game::subsystems::paths` (plan `paths.md`).
use bt_core::collections::FreeListPool;
use bt_core::math::vec3::{ShortVec3, Vec3};

use crate::iface::types::PathId;
use crate::standins2::*;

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
}

/// T2 [fixed]. The map's paths and what the followers share.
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
    fn default() -> Self { todo!() }
}

/// A path of the registry with its nodes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegisteredPath {
    pub path: SplinePath,
    /// Empty when the path has none (the count word 0).
    pub nodes: Vec<PathNode>,
}

/// T4 [fixed]. A path (the loader's object; bt_core's `spline_path` takes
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

/// T5 [fixed; the field names are L8's, Q-4dL8-11 (a)]. A node of a path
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

/// T6 [fixed]. A focus slot (12 bytes).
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

/// T3. `D_8011B920`: the flag as the TU's data holds it (the porter
/// takes the value from the data; no function writes it).
pub fn node_nudge() -> bool { todo!() }
```

## 4. Types (ids T)

```rust
/// T7 [fixed; replaces 4a's `PathFollowerState([u8; 0x48])`]. A follower
/// (0x48 bytes). The script leaf (L8) shares the record; the fields only
/// it reads keep its provisional names.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathFollower {
    /// +0x00: `script()` (31..24), `command()` (23..11, L8), `path()`
    /// (10..1, signed, -1 none), `started()` (0).
    pub head: FollowerHead,
    /// +0x04, +0x08 (L8).
    pub start_time: f32,
    pub saved_elapsed: f32,
    /// +0x0C, +0x10, +0x14.
    pub t: f32,
    pub previous_t: f32,
    pub speed: f32,
    /// +0x18: `snap_to_floor()` (31), `intro_sync()` (30); never read as
    /// a float (L8, Q-4b2-28).
    pub motion: FollowerMotion,
    /// +0x1C (L8).
    pub animation_duration: f32,
    /// +0x20: the wait in seconds.
    pub wait: f32,
    /// +0x24: `animation()` (31..17, L8), `interpolates_yaw()` (15),
    /// `interpolates_pitch()` (14), `faces_player()` (13), `wait_mode()`
    /// (12..9), `focus()` (8..6), `delete_at_end()` (5).
    pub options: FollowerOptions,
    /// +0x28: `speed_class()` (31..29), `node_link_bit()` (28),
    /// `travel_mode()` (27..26, L8), `event()` (25..18), `sequence()`
    /// (15..7), `reset_sequence()` (6), `follow()` (5..0).
    pub holds: FollowerHolds,
    /// +0x2C: the camera pod's time it waits for.
    pub cap: f32,
    /// +0x30 to +0x3C: the window of interpolation and its speeds.
    pub start_speed: f32,
    pub end_speed: f32,
    pub window_start: f32,
    pub window_end: f32,
    /// +0x40: `yaw_end()` (31..23), `yaw_start()` (22..14), `pitch_start()` (13..5).
    pub angles: FollowerAngles,
    /// +0x44: `on_clock()` (31), `blend_mode()` (30..29), `pitch_end()` (28..20).
    pub blend: FollowerBlend,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerHead(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerMotion(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerOptions(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerHolds(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerAngles(pub u32);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerBlend(pub u32);

impl FollowerHead {
    pub fn script(self) -> u8 { todo!() }
    pub fn path(self) -> PathId { todo!() }
    pub fn set_path(&mut self, path: PathId) { todo!() }
    pub fn started(self) -> bool { todo!() }
    pub fn set_started(&mut self, on: bool) { todo!() }
}
impl FollowerOptions {
    pub fn interpolates_yaw(self) -> bool { todo!() }
    pub fn interpolates_pitch(self) -> bool { todo!() }
    pub fn faces_player(self) -> bool { todo!() }
    pub fn wait_mode(self) -> u32 { todo!() }
    pub fn focus(self) -> u32 { todo!() }
    pub fn delete_at_end(self) -> bool { todo!() }
}
impl FollowerHead {
    /// Bits 23..11: the script command's word index (L8, Q-4dL8-11 (c)).
    pub fn command(self) -> u32 { todo!() }
}
impl FollowerHolds {
    pub fn speed_class(self) -> u32 { todo!() }
    /// Bit 28 (L8, Q-4dL8-11 (c)).
    pub fn node_link_bit(self) -> bool { todo!() }
    /// Bits 27..26 (L8, Q-4dL8-11 (c)).
    pub fn travel_mode(self) -> u32 { todo!() }
    pub fn event(self) -> u32 { todo!() }
    pub fn sequence(self) -> u32 { todo!() }
    pub fn reset_sequence(self) -> bool { todo!() }
    pub fn follow(self) -> u32 { todo!() }
}

/// T8 [fixed]. The orientation flags (`func_800D7948`'s second argument).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OrientFlags(pub u32);

impl OrientFlags {
    /// Bit 0: the tangent as it is (else turned by 180 degrees, pitch mirrored).
    pub const FORWARD: u32 = 0x1;
    pub const TANGENT_YAW: u32 = 0x100;
    pub const TANGENT_PITCH: u32 = 0x200;
    pub const BLENDED_YAW: u32 = 0x800;
    pub const BLENDED_PITCH: u32 = 0x1000;
    /// The bits the step compares.
    pub const MODE_MASK: u32 = 0x3F00;
}

/// T9 [preferred]. A node index of the walk: an index, or the end marker
/// (-9999: the last node as a start, the count plus the offset as an end).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeIndex {
    At(i32),
    End,
}
```

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_800C7FD4` | `advance_parameter` | ported, O6 | C1 | fixed |
| F2 | `func_800C8070` | `advance_parameter_wrapped` | ported, O6 (`(t, wrapped)`) | C1 | fixed |
| F3 | `func_800D7400` | `registry` | ported (a reference, for L8) | C2 | fixed |
| F4 | `func_800D740C` | `clear_step_again` | ported | C2 | fixed |
| F5 | `func_800D7418` | `load_paths` | ported (L8 loader 0) | C2 | fixed |
| F6 | `func_800D743C` | `free_paths` | ported (L8 loader 1) | C2 | fixed |
| F7 | `func_800D7460` | `reload_paths` | ported | C2 | fixed |
| F8 | `func_800D7488` [D] | `register_path` | ported | C3 | fixed |
| F9 | `func_800D7520` | `path` (and the interface's `path_parameter`) | ported | C4 | fixed |
| F10 | `func_800D7570` | `path_nodes` | ported | C4 | fixed |
| F11 | `func_800D75DC` | `nodes_passed` | ported | C4 | fixed |
| F12 | `func_800D7708` [D] | `speed_to_end` | ported | C5 | fixed |
| F13 | `func_800D7754` | `set_orientation_mode` | ported | C6 | fixed |
| F14 | `func_800D7900` | – | dropped (empty; its one call in F16 goes) | C7 | fixed |
| F15 | `func_800D7908` | `face_point` | ported | C7 | fixed |
| F16 | `func_800D7948` | `orient_follower` | ported | C7 | fixed |
| F17 | `func_800D7DE8` | `orientation_flags` | ported | C6 | fixed |
| F18 | `func_800D7E38` | `trigger_nodes` | ported | C8 | fixed |
| F19 | `func_800D8070` | `advance_follower` | ported (split helpers F52, F53) | C9 | fixed |
| F20 | `func_800D8588` [D] | `step_follower` | ported | C9 | fixed |
| F21 | `func_800D8648` [D] | `move_to_path_start` | ported | C4 | fixed |
| F22 | `func_800D8674` | – | dropped (defragmentation, D-20) | – | fixed |
| F23 | `func_800D86F0` | `place_on_path` | ported | C4 | fixed |
| F24 | `func_800D8744` | `advance_path_clock` (`PathWorld`) | ported | C10 | fixed |
| F25 | `func_800D87B0` | `load_path_scripts` | ported (L8 loader 2) | C2 | fixed |
| F26 | `func_800D87D4` | `set_follow_target` | ported (the actor's marker) | C11 | fixed |
| F27 | `func_800D87EC` | `follow_target` | ported | C11 | fixed |
| F28 | `func_800D8800` | `reset_path_state` | ported (empty; a caller in L7) | C2 | fixed |
| F29 | `func_800D8808` | `release_path_focus` (`PathWorld`) | ported | C11 | fixed |
| F30 | `func_80105410` | `init_path_followers` (`PathWorld`) | ported | C12 | fixed |
| F31 | `func_80105438` | `free_path_followers` (`PathWorld`) | ported | C12 | fixed |
| F32 | `func_8010545C` | – | dropped (defragmentation, D-20) | – | fixed |
| F33 | `func_80105494` [D] | `follower`, `follower_mut` | ported | C13 | fixed |
| F34 | `func_801054D4` [D] | `step_path` | ported | C14 | fixed |
| F35 | `func_8010556C` | `acquire_path_follower` (`PathWorld`) | ported | C13 | fixed |
| F36 | `func_80105634` | `release_path_follower` (`PathWorld`) | ported | C13 | fixed |
| F37 | `func_8010568C` | `has_path` | ported | C15 | fixed |
| F38 | `func_801056EC` [D] | `set_path_parameter` | ported | C15 | fixed |
| F39 | `func_8010573C` | `place_and_orient` | ported | C15 | fixed |
| F40 | `func_80105834` [D] | `follow_path` (`PathWorld`) | ported | C14 | fixed |
| F41 | `func_80105854` | `follow_path_to_end` | ported | C14 | fixed |
| F42 | `func_8010588C` | `follow_path_uncollidable` | ported | C14 | fixed |
| F43 | `func_801058C4` | `start_path` | ported | C15 | fixed |
| F44 | `func_80105998` | `parameter_passed` | ported | C15 | fixed |
| F45 | `func_80105A5C` | `at_path_end` | ported | C15 | fixed |
| F46 | `func_80105A9C` | `set_path_speed` | ported | C15 | fixed |
| F47 | `func_80105AC4` [D] | `path_speed` | ported | C15 | fixed |
| F48 | `func_80105AE8` [D] | `follower_parameter` | ported | C15 | fixed |
| F49 | `func_80105B0C` | `path_yaw` | ported (the unused second argument dropped) | C15 | fixed |
| F50 | `func_80105BAC` [D] | `set_snap_to_floor` | ported | C15 | fixed |
| F51 | `func_80105BE0` | `set_delete_at_end` | ported | C15 | fixed |
| F52 | – | `hold_follower` | helper: F19's waiting branch | C9 | preferred |
| F53 | – | `trigger_passed_nodes` | helper: F19's node branch by direction | C9 | preferred |
| F54 | – | `tangent_angles` | helper: the tangent's yaw and pitch, turned unless forward (F16, F39, F49) | C7 | preferred |

Counts: 51 originals; planned 48, merged 0, split 1 (F19 into F52,
F53), deferred 0, dropped 3 (`func_800D7900`, `func_800D8674`,
`func_8010545C`); 3 helpers. The 4a methods `set_follower_path`,
`path_follower_state`, `restore_path_follower` (R-up on `PathWorld`)
take and return `PathFollower` (4a's to plan).

**R-up on `PathWorld` for the spline camera and the spline mode** (P4-05:
Q-4dL1-50, `4d/l1/modes.md` §G3; Q-4c4-11). A path by id, each the
path of F9 with bt_core's `spline_path` function; one name per function
(the callers take these names):
- `path_position(&mut self, path: PathId, t: f32) -> Vec3`
  (`func_800D7520` with `func_800C7A68`; L1's `path_position`, 4c-4's
  `path_point`);
- `path_tangent(&mut self, path: PathId, t: f32) -> Vec3`
  (`func_800C810C`);
- `path_parameter(&mut self, path: PathId, point: &Vec3) -> f32` (exists;
  `func_800C82CC`; L1's `path_nearest_parameter`);
- `path_arc_length(&mut self, path: PathId, from: f32, to: f32, steps:
  i32) -> f32` (`func_800C7B28`);
- `advance_path_parameter(&mut self, path: PathId, t: f32, distance: f32)
  -> f32` (F1, `func_800C7FD4`);
- `visible_path_parameter(&mut self, path: PathId, t: f32, point: &Vec3,
  skip: SurfaceFlags) -> f32` (`collision_resolve.md` F9 on the path).

```rust
pub use crate::iface::traits::PathState; // interface F8

/// What this unit needs.
pub trait PathsEnv: PathState + ActorWorld + PathCalls + ProgressCalls + EngineWorldAdditions + crate::physics_steps::StepsEnv {}

/// F1. `t` moved on by `speed` times the frame time (the intro's time for
/// an intro path), looping at the path's loop parameter (cached).
pub fn advance_parameter<W: PathsEnv>(world: &mut W, path: &mut SplinePath, t: f32, speed: f32) -> f32 { todo!() }
/// F2. F1 and whether `t` went backwards against the speed's sign.
pub fn advance_parameter_wrapped<W: PathsEnv>(world: &mut W, path: &mut SplinePath, t: f32, speed: f32) -> (f32, bool) { todo!() }
/// F3.
pub fn registry<W: PathState>(world: &W) -> &PathRegistry { todo!() }
/// F4.
pub fn clear_step_again<W: PathState>(world: &mut W) { todo!() }
/// F5, F6, F7, F25.
pub fn load_paths<W: PathsEnv>(world: &mut W) { todo!() }
pub fn free_paths<W: PathsEnv>(world: &mut W) { todo!() }
pub fn reload_paths<W: PathsEnv>(world: &mut W) { todo!() }
pub fn load_path_scripts<W: PathsEnv>(world: &mut W) { todo!() }
/// F8. Appended; its id.
pub fn register_path(registry: &mut PathRegistry, path: SplinePath, nodes: Vec<PathNode>) -> PathId { todo!() }
/// F9. `None` for -1; G12 beyond.
pub fn path(registry: &PathRegistry, id: PathId) -> Option<&SplinePath> { todo!() }
/// F10. `None` for -1 or a path without nodes.
pub fn path_nodes(registry: &PathRegistry, id: PathId) -> Option<&[PathNode]> { todo!() }
/// F11. The nodes before `t` (a node at exactly 1.0 counts at 1.0).
pub fn nodes_passed(registry: &PathRegistry, id: PathId, t: f32) -> i32 { todo!() }
/// F12. The path's length from `from` to the end divided by a quarter of `quarters`.
pub fn speed_to_end(registry: &PathRegistry, id: PathId, from: f32, quarters: i32) -> f32 { todo!() }
/// F13. Modes 1 to 7: no focus, no follow target, the player and the two blend bits as the mode says.
pub fn set_orientation_mode<W: PathsEnv>(world: &mut W, actor: ActorIndex, mode: i32) { todo!() }
/// F15. The target pitch and yaw towards the point.
pub fn face_point<W: PathsEnv>(world: &mut W, actor: ActorIndex, point: &Vec3) { todo!() }
/// F16. The target angles from the tangent (by `flags`), then the focus,
/// the follow target or the player, or else the blend over the window
/// (and the speed); the rotation becomes the target angles.
pub fn orient_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex, flags: OrientFlags) { todo!() }
/// F17. The follower's yaw and pitch sources as flags.
pub fn orientation_flags<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> OrientFlags { todo!() }
/// F18. The nodes from `first` to before `end`, by `direction` (+1 or
/// -1): forward the nodes not marked backward, backward the marked ones;
/// stops at a node's 1. Its last answer.
pub fn trigger_nodes<W: PathsEnv>(world: &mut W, actor: ActorIndex, path: PathId, first: NodeIndex, end: NodeIndex, end_offset: i32, direction: i32) -> i32 { todo!() }
/// F19. One step; false without a path.
pub fn advance_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex, flags: OrientFlags) -> bool { todo!() }
/// F20. F19 while a node asks again, then the script; whether any step ran.
pub fn step_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex, flags: OrientFlags) -> bool { todo!() }
/// F21. The path's first point.
pub fn move_to_path_start(registry: &PathRegistry, id: PathId, position: &mut Vec3) { todo!() }
/// F23. The point at `t`.
pub fn place_on_path(registry: &PathRegistry, id: PathId, t: f32, position: &mut Vec3) { todo!() }
/// F24. The previous clock and the clock plus 60 per second.
pub fn advance_path_clock<W: PathsEnv>(world: &mut W) { todo!() }
/// F26, F27.
pub fn set_follow_target<W: PathsEnv>(world: &mut W, actor: ActorIndex, slot: usize) { todo!() }
pub fn follow_target<W: PathState>(world: &W, slot: usize) -> Option<MarkerId> { todo!() }
/// F28. Does nothing.
pub fn reset_path_state<W: PathState>(world: &mut W) { todo!() }
/// F29. Focus 0: nothing.
pub fn release_path_focus<W: PathState>(world: &mut W, focus: u32) { todo!() }
/// F30, F31. A pool of eight to start; freed.
pub fn init_path_followers<W: PathState>(world: &mut W) { todo!() }
pub fn free_path_followers<W: PathState>(world: &mut W) { todo!() }
/// F33.
pub fn follower<W: PathsEnv>(world: &W, actor: ActorIndex) -> Option<&PathFollower> { todo!() }
pub fn follower_mut<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> Option<&mut PathFollower> { todo!() }
/// F34. F20 with the follower's flags, a snap to the floor if asked,
/// deleted at the end if asked.
pub fn step_path<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> bool { todo!() }
/// F35. Zeroed; no path, speed 100, speed class all set, the intro flag.
pub fn acquire_path_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> &mut PathFollower { todo!() }
/// F36. Erased; the actor's id cleared and its behaviour bit 4.
pub fn release_path_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
/// F37. A follower with a path; otherwise false and, if asked, the actor deleted.
pub fn has_path<W: PathsEnv>(world: &mut W, actor: ActorIndex, delete_if_not: bool) -> bool { todo!() }
/// F38. `previous_t`, `t`, the position.
pub fn set_path_parameter<W: PathsEnv>(world: &mut W, actor: ActorIndex, t: f32) { todo!() }
/// F39. F38 and the angles of the tangent (rotation from the targets).
pub fn place_and_orient<W: PathsEnv>(world: &mut W, actor: ActorIndex, t: f32) { todo!() }
/// F40.
pub fn follow_path<W: PathsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
/// F41. F34, then deleted at the end.
pub fn follow_path_to_end<W: PathsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
/// F42. Not collidable, the marker's path bit (N10), then F34.
pub fn follow_path_uncollidable<W: PathsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
/// F43. A follower (acquired if none), the path unless -1, at its start
/// if asked; `t` 0, the speed, the actor's path bit, started, speed class 0.
pub fn start_path<W: PathsEnv>(world: &mut W, actor: ActorIndex, path: PathId, speed: f32, to_start: bool) { todo!() }
/// F44. Whether `t` lies in `[previous_t, t)` of the last step, wrapping.
pub fn parameter_passed<W: PathsEnv>(world: &mut W, actor: ActorIndex, t: f32) -> bool { todo!() }
/// F45. `t == 1.0`.
pub fn at_path_end<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> bool { todo!() }
/// F46, F47, F48.
pub fn set_path_speed<W: PathsEnv>(world: &mut W, actor: ActorIndex, speed: f32) { todo!() }
pub fn path_speed<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> f32 { todo!() }
pub fn follower_parameter<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> f32 { todo!() }
/// F49. The tangent's yaw (turned by the follower's flags).
pub fn path_yaw<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> f32 { todo!() }
/// F50, F51. Nothing without a follower.
pub fn set_snap_to_floor<W: PathsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
pub fn set_delete_at_end<W: PathsEnv>(world: &mut W, actor: ActorIndex, on: bool) { todo!() }
/// F52. The wait, the sequence flag, the script barrier, the pod.
fn hold_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex) { todo!() }
/// F53. The nodes passed between the counts, by the speed's sign and the wrap.
fn trigger_passed_nodes<W: PathsEnv>(world: &mut W, actor: ActorIndex, path: PathId, speed: f32, before: i32, after: i32, wrapped: bool) { todo!() }
/// F54. (yaw, pitch) of the tangent at `t`, turned unless `forward`.
fn tangent_angles(path: &SplinePath, t: f32, forward: bool) -> (f32, f32) { todo!() }
```

## 6. The cut

Files `subsystems/paths/registry.rs` (F1 to F12, F21 to F29),
`subsystems/paths/follower.rs` (F13 to F20, F30 to F54). The node
events, the script and the loader are L8's leaves; this unit calls them
through their entry functions only.

## 7. Idioms

- The registry's lists are handles of the resident handle table
  (`func_8001B798`, `func_8001B710`); the port holds the values.
- `D_8012BE6F[event]` is the registry's byte `event - 1`: a script
  variable.
- `func_800D7488` grows both lists by one and stores the two handles at
  the end.
- `func_800D7E38` walks the nodes with a byte step of 20 (one node) and a
  pointer end; F18 walks indices.
- The 9-bit angles are converted to floats before the difference.
- `func_8010588C` reaches the marker through the actor's first word.
- `func_80105634` clears the actor's +0x7E low twelve bits (the
  follower id) and +0x77 bit 4 (behaviour bit 4, `alternative_update`).

## 8. Names (ids N)

| Id | Field or symbol | Name | Owner |
|---|---|---|---|
| N1 | `D_8012BE70` and its views | `PathRegistry` and its fields | this unit (L8 names the script parts) |
| N2 | the follower record | `PathFollower` and the views (T7) | this unit (L8's provisional names kept for its fields) |
| N3 | a node's +0x10 bit 0 | `triggers_backward` | this unit |
| N4 | actor +0x50, +0x54 | `target_pitch`, `target_yaw` | 4a group 1 |
| N5 | actor +0x74 bit 4 (set by F43, cleared by F36) | `alternative_update` | stage F |
| N6 | actor +0x7C bits 11..0 | `path_follower()` | stage F |
| N8 | `D_8011B920` | `node_nudge` | this unit |
| N9 | the clock | `clock` (ticks of 1/60 s) | this unit |
| N10 | marker +0x28 bit 10 | **`path_steered`** (NEW, R-bit; set by F42 only) | this unit (Q-4b2-26) |

## 9. For the specification and the adapter

- Thresholds: F11 (`node.t < t`, or both exactly 1.0); F16 (`start <=
  time < end`; a window with a non-zero bound outside is cleared; the
  yaw turn at `>= 180`); F18 (the window's test after each node); F44
  (equal parameters: false; the wrapped form `previous <= t || t <
  current`); F45 (exactly 1.0).
- The order in F19: `previous_t`, the nodes before, the step or the
  holds, the nodes after, the first-step angle copy, the triggers, the
  orientation (with the flags of F17 before and after, §2 C9).
- `node_nudge()` (T3): the porter reads the flag's value from the data;
  when set, a node's stop moves `t` 0.00001 past the saved parameter (the
  saved value is taken only when the flag is set).
- The adapter maps the follower pool (`D_80136EC0`, 0x48 bytes per
  record) to `FreeListPool<PathFollower>` and the registry's 0x1AC bytes
  with its handle lists to `PathRegistry`.
- G11 to G15: one unit test each.

## 10. Considered and rejected

- Keeping `PathFollowerState([u8; 0x48])`: the record has a reader in
  this unit for almost every field.
- The handle lists as two parallel `Vec`s: one `Vec<RegisteredPath>`
  (they grow together).
- Passing the unused third and fourth arguments of `func_800D7948` and
  `func_800D8070` on: dropped (read by no function; every caller passes
  constants).

## 11. Open questions

- **Q-4b2-24 (glitch candidates G11 to G15).** Panic (planned) or a
  defined fallback. Recommended: panic; reachability is the kinds'
  (a follower is acquired by `start_path`).
  **Answered (2026-11-18, P1-22):** panic for each, a unique message and
  a DEVIATIONS row marked as a glitch candidate; the rows say
  "data-driven, not walked" (§2's G rows).
- **Q-4b2-25 (against Q-5b1-2 and 4a §4.6).** `step_path` runs one move
  step (snap to the floor) on the following actor, which writes
  `Motion::vertical` of the actor's local block, for any kind. Options:
  (a) the root reads and writes the local block as `Motion` through 4a's
  raw `local` bytes around the call; (b) a kind that sets
  `snap_to_floor` keeps `Motion` as its local block (a rule for wave 5).
  Recommended (b), with (a) as the adapter's check.
  **Answered (2026-11-18, P2-160):** (b): wave 5's rule (5-0,
  `wave5/plans/INTERFACE.md`) that a kind which snaps to the floor keeps
  `Motion` as its local block; the adapter checks it with (a) (the local
  block read and written as `Motion` around `step_path`'s move step).
- **Q-4b2-26 (names, R-bit).** Marker +0x28 bit 10 is set by F42 and
  read by no function found; named `path_steered` provisionally for
  stage F's `MarkerPacked`.
  **Answered (2026-11-18, P2-15):** `path_steered` (P) in `MarkerPacked`,
  added in stage F's tail (a code item, `APPLY_A.md` §5.2).
- **Q-4b2-27 (names, demand on 4d L1 and 4b-4).** `_capod_entrypoint_16`
  (the pod reached a time: `pod_reached`) and `func_800E6A00` (the
  intro's clock runs: `intro_sync_running`) have no planned names.
  **Answered (2026-11-18, P4-14):** the names exist in the written plans:
  the pod's time test is L1's `main_node_camera_crosses_this_frame`
  (`4d/l1/pod.md` G16), the intro flag is `func_800E6A00` as L8's loader
  names it (`AnimationSettings::default_mode_flag`, `4d/l8/loader.md`
  C1); C9 and C13 use them.
- **Q-4b2-28 (against L8).** The script leaf declares the follower's
  +0x18 as a float; this unit reads its bits 31 and 30 as flags. L8
  confirms that it never reads it as a float.
  **Settled (2026-11-18, P3-14):** L8 confirms that no function reads the
  word as a float (Q-4dL8-11 (d)); `motion` keeps its flag views, and the
  L8 field names of Q-4dL8-11 are applied (T5, T2, T7, P4-05).

## 12. Checks

- [x] The C of all 51 functions read in full; each appears once in §5.
- [x] Contract complete; stop points and the G rows named.
- [x] Thresholds with specials.
- [x] Pointers into tables: path ids (`PathId`, O4), focus and follow slots.
- [x] Closed sets: `NodeIndex`, `OrientFlags`.
- [x] `&mut` outputs: positions passed by the callers (F21, F23), state.
- [x] No duplicate type (`PathFollowerState` replaced).
- [x] One representation per concept.
- [x] No function over 80 lines (F19 split).
- [x] Repeated blocks: F54.
- [x] No placeholder name for touched fields; `unknown_` only for L8's.
- [x] No initialised data (T3's value is not written).
- [x] No body, formula or quoted C.
- [x] Ids, fixed/preferred, rejected forms.
- [x] Questions have options and a recommendation.
- [x] Declarations compile (scratch crate).
