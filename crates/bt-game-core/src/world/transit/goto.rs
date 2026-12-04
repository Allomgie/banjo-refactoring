//! `world::transit::goto` (TU `gc/goto.c`, overlay `gcgoto`): the requests for a warp.
//!
//! Every request goes through one gate ([`request_unless_locked`]) that does
//! nothing while the warp lock is set, remaps the old lagoon's map to its four
//! new maps, asks the root for the warp ([`GotoServices::request_warp`]),
//! switches the world's update as told and sets the lock. A warp from a node
//! ([`warp_from`]) first looks for a warp marker near the node
//! ([`warp_near_marker`]): a marker places the camera and makes the player
//! walk before the warp. The leaf also holds the soft reset from the controller
//! ([`soft_reset`]), the enter hooks of three warp triggers
//! ([`warp_to_code_chamber`], [`warp_to_jade_snake_grove`], [`warp_from_temple`]
//! and the empty [`empty_warp_trigger`]) and the lock's accessors
//! ([`Warps::set_lock`], [`Warps::clear_lock`], [`Warps::locked`]).
//!
//! | Original | Port |
//! |---|---|
//! | `func_80800000_gcgoto` | [`list_contains`] |
//! | `gcgoto_entrypoint_0` | [`remap_lagoon_map`] |
//! | `func_8080011C_gcgoto` | [`request_unless_locked`] |
//! | `gcgoto_entrypoint_1`, `_6` | [`warp_to`] (`_6` has no caller in the decomp and the same body) |
//! | `gcgoto_entrypoint_2` | [`warp_with_transition`] |
//! | `func_808001E0_gcgoto` | [`warp_near_marker`] |
//! | `func_808003D0_gcgoto`, `gcgoto_entrypoint_3` | [`warp_from_packed`], [`warp_from`] |
//! | `gcgoto_entrypoint_4`, `_5` | [`warp_with_camera`], [`warp_with_camera_at_player_height`] |
//! | `gcgoto_entrypoint_7`, `_8` | [`empty_warp_trigger`], [`soft_reset`] |
//! | `gcgoto_entrypoint_9`, `_10`, `_11` | [`warp_to_code_chamber`], [`warp_to_jade_snake_grove`], [`warp_from_temple`] |
//! | `gcgoto_entrypoint_12` | [`init_warps`] |
//! | `gcgoto_entrypoint_13`, `_14`, `_15` | [`Warps::clear_lock`], [`Warps::set_lock`], [`Warps::locked`] |
//!
//! Original globals: the byte `D_80127194` +0x42C (also `D_801275C0`) is
//! [`Warps::lock`], a field of [`Transit`](super::Transit); the five lists of initialised data
//! (`D_80800710_gcgoto` to `D_80800740_gcgoto`) are [`GotoTables`], filled by
//! the loader (ROM content).
//!
//! Equivalence decisions:
//!
//! - **\[E\] The services.** What the leaf asks of the rest of the game is the
//!   narrow trait [`GotoServices`]; the root's warp request, the world's update
//!   switch, the session's flags, the player, the camera, the audio, the input,
//!   the node props and the temple boss are its methods, one per callee. The
//!   vector functions of `bt_core` run for real.
//! - **\[E\] The map stays an `int`** inside the gate: the original compares the
//!   whole word with 0xCE and 0xFB, and [`warp_from_packed`] can give a map
//!   beyond a halfword (the packing `map * 256 + exit`, R1). The root's request
//!   keeps the low halfword ([`GotoServices::request_warp`]). The entry points
//!   the callers use take a [`MapId`].
//! - **\[E\] The marker's reach.** The original passes a flag that makes the reach
//!   500 units (1000 for the marker 0x24F); its one caller, [`warp_from_packed`],
//!   passes it only when it has no position, and then no marker is searched.
//!   The parameter is dropped and the reach is 1000 (plan O5).
//! - **\[E\] Dropped.** `gcgoto_entrypoint_13` also clears the word after the
//!   lock, which nothing reads (plan O10). `gcgoto_entrypoint_8` calls the
//!   empty `gcgoto_entrypoint_7` with its two arguments: not observable.
//!   The player's position that [`warp_near_marker`] reads before the marker
//!   test is kept (the call is a service).
//!
//! Bugs of the game: `gcgoto_entrypoint_11` reads two locals that the temple
//! boss's function leaves unwritten outside its three maps. The port panics,
//! with the message "warp_from_temple: the temple boss's exit sets no map"
//! (the up-call answers `None`); a glitch candidate (DEVIATIONS §1).

use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{Vec3, distance, set_xz_direction, short_to_float};

use super::{GotoTables, TransitState, Warps};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::{NodeProp, NodePropRef};
use crate::actors::player::{PlayerSlot, TransformationId};
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;

/// The old lagoon's map (not in `maps.h`): [`remap_lagoon_map`] replaces it.
pub const OLD_LAGOON: i32 = 0xFB;
/// `MAP_CE_MT_KICKBALL_3`.
pub const MT_KICKBALL_3: MapId = MapId(0xCE);
/// `MAP_BC_MT_CODE_CHAMBER`.
pub const MT_CODE_CHAMBER: MapId = MapId(0xBC);
/// `MAP_C4_MT_JADE_SNAKE_GROVE`.
pub const MT_JADE_SNAKE_GROVE: MapId = MapId(0xC4);
/// `MAP_1A7_JRL_JOLLY_ROGERS_LAGOON`: the lagoon's map of the first list.
pub const JRL_JOLLY_ROGERS_LAGOON: MapId = MapId(0x1A7);
/// `MAP_1A8_JRL_ATLANTIS`: the map of the second list.
pub const JRL_ATLANTIS: MapId = MapId(0x1A8);
/// `MAP_1A9_JRL_SEA_BOTTOM`: the map of the third list.
pub const JRL_SEA_BOTTOM: MapId = MapId(0x1A9);
/// `MAP_1A6_JRL_SMUGGLERS_CAVERN`: the map of the fourth list.
pub const JRL_SMUGGLERS_CAVERN: MapId = MapId(0x1A6);
/// `FLAG_503_UNK`: set by the warp to Kickball 3's exit 4 (the waterfall's grill
/// reads it: it stays open once the player was behind it).
pub const KICKBALL_EXIT_4_TAKEN: GameFlag = GameFlag(0x503);

/// The exit of Kickball 3 that sets [`KICKBALL_EXIT_4_TAKEN`].
const KICKBALL_EXIT: i32 = 4;
/// The marker's reach (strict), in units.
const MARKER_REACH: f32 = 1000.0;
/// The camera's distance from the player at the lowest and the highest end of the
/// parameter's range.
const CAMERA_DISTANCE_RANGE: (f32, f32) = (0.0, 200.0);
/// The XZ offset of the camera at the ends of the range.
const CAMERA_OFFSET_RANGE: (f32, f32) = (10.0, 800.0);
/// The distance [`warp_with_camera_at_player_height`] passes on.
const PLAYER_HEIGHT_CAMERA_DISTANCE: i32 = 0x25;
/// The transformation Stony's id: the code chamber's and the jade snake grove's
/// triggers warp only him.
const WARPING_TRANSFORMATION: TransformationId = TransformationId::STONY;

/// The id of a warp marker (the id of a node prop; the list of
/// [`GotoTables::warp_marker_ids`] holds the ones the search looks for).
/// Any other id acts as [`WarpMarkerId::PLAYER_HEIGHT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WarpMarkerId(pub u16);

impl WarpMarkerId {
    /// The player walks to the marker and the camera looks from the player at it.
    pub const AT_MARKER: WarpMarkerId = WarpMarkerId(0x24D);
    /// The camera stands at the marker's height.
    pub const MARKER_HEIGHT: WarpMarkerId = WarpMarkerId(0x24E);
    /// The camera stands at the player's height.
    pub const PLAYER_HEIGHT: WarpMarkerId = WarpMarkerId(0x24F);
}

/// What the warps ask of the rest of the game: one method per callee of the
/// original (rule 12: a narrow trait). The lock and the tables are state
/// ([`TransitState`]); the vector functions run for real.
pub trait GotoServices: TransitState {
    /// `func_800DA544`. Sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800A7990` (the root's `request_warp`). Asks for the warp. The original
    /// hands the map as an `int` and the root keeps its low halfword.
    fn request_warp(&mut self, map: i32, exit: i32, transition: i32);
    /// `func_800EA334` (the root's `set_update_enabled`). Switches the world's update.
    fn set_update_enabled(&mut self, enabled: i32);
    /// `func_8008FE68`. Where the main player is.
    fn player_position(&mut self) -> Vec3;
    /// `func_800F54E4`. The main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `_plcamera_entrypoint_11`. Turns a player's camera towards a point.
    fn look_from_player_at(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800A1618`. Refuses the damage (1) or allows it (0).
    fn set_damage_blocked(&mut self, blocked: i32);
    /// `func_80090358` with no arrival hook. The main player walks to a point in a time.
    fn walk_main_player_to(&mut self, target: &Vec3, duration: f32);
    /// `_gccubesearch_entrypoint_5`. The node prop with one of the ids that is nearest
    /// to a position, over all cubes.
    fn nearest_prop_with_ids(&mut self, ids: &[i32], position: &Vec3) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`. The position of a prop, as floats.
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;
    /// The node prop's block (the original reads it through its pointer).
    fn node_prop(&mut self, prop: NodePropRef) -> NodeProp;
    /// `func_8008FD48`. The main player's transformation.
    fn main_player_transformation(&mut self) -> TransformationId;
    /// `_sutempleboss_entrypoint_0` (the temple boss's environment, `Q-4dL8-16`). The map
    /// and the exit its warp goes to; `None` where it writes neither (G1).
    fn temple_boss_exit(&mut self, node: NodePropRef) -> Option<(MapId, i32)>;
    /// `func_80015FA0` (`bt_input`). How many frames the Start button was held, once the pad is ready.
    fn start_hold_frames_when_ready(&mut self, pad: usize) -> i32;
    /// `func_800A7AD4` (the root's `set_listed_warp_transition`). Sets the warp's transition and the
    /// entry of the transition list.
    fn set_listed_warp_transition(&mut self, transition: i32, entry: i32);
    /// `func_800FC1CC` (`bt_audio`). Fades every music track but the dedicated one.
    fn fade_all_but_dedicated(&mut self, volume: i32, step: i32);
    /// `func_800FE3EC` (`bt_audio`). Stops the theme's main track.
    fn stop_theme_main_track(&mut self);
}

impl Warps {
    /// F15 \[fixed\]. Clears the lock (the word after it, which nothing reads, is dropped).
    #[doc(alias = "gcgoto_entrypoint_13")]
    #[doc(alias = "_gcgoto_entrypoint_13")]
    pub fn clear_lock(&mut self) {
        self.lock = 0;
    }

    /// F16 \[fixed\]. Stores the low byte of the argument as the lock.
    #[doc(alias = "gcgoto_entrypoint_14")]
    #[doc(alias = "_gcgoto_entrypoint_14")]
    pub fn set_lock(&mut self, lock: i32) {
        self.lock = lock as u8;
    }

    /// F17 \[fixed\]. Whether a warp is asked for: the lock is not 0.
    #[doc(alias = "gcgoto_entrypoint_15")]
    #[doc(alias = "_gcgoto_entrypoint_15")]
    pub fn locked(&self) -> bool {
        self.lock != 0
    }
}

/// F1 \[fixed\]. Whether a list of exits holds a value (the list without its end mark; a
/// -1 inside it ends it). The bytes are sign-extended and compared with the halfword.
#[doc(alias = "func_80800000_gcgoto")]
pub fn list_contains(list: &[i8], value: i16) -> bool {
    list.iter()
        .take_while(|&&entry| entry != -1)
        .any(|&entry| i16::from(entry) == value)
}

/// F2 \[fixed; O6\]. The map a warp goes to: the old lagoon's (0xFB) is replaced by the first of the four
/// new maps whose list holds the exit's low halfword; any other map, and a
/// miss, stay.
#[doc(alias = "gcgoto_entrypoint_0")]
#[doc(alias = "_gcgoto_entrypoint_0")]
pub fn remap_lagoon_map(tables: &GotoTables, map: i32, exit: i32) -> i32 {
    if map != OLD_LAGOON {
        return map;
    }
    let exit = exit as i16;
    const MAPS: [MapId; 4] = [
        JRL_JOLLY_ROGERS_LAGOON,
        JRL_ATLANTIS,
        JRL_SEA_BOTTOM,
        JRL_SMUGGLERS_CAVERN,
    ];
    tables
        .lagoon_exits
        .iter()
        .zip(MAPS)
        .find(|(list, _)| list_contains(list, exit))
        .map_or(map, |(_, new_map)| i32::from(new_map.0))
}

/// F3 \[fixed\]. The gate of every warp: nothing while the lock is set. Kickball 3's exit 4 sets
/// [`KICKBALL_EXIT_4_TAKEN`]; then the remap, the root's request, the update switch
/// (`suspend_update`) and the lock, in this order (O7).
#[doc(alias = "func_8080011C_gcgoto")]
pub fn request_unless_locked<W: GotoServices>(
    world: &mut W,
    map: i32,
    exit: i32,
    suspend_update: i32,
    transition: i32,
) {
    if world.transit().warps.locked() {
        return;
    }
    if map == i32::from(MT_KICKBALL_3.0) && exit == KICKBALL_EXIT {
        world.set_progress_flag(KICKBALL_EXIT_4_TAKEN);
    }
    let map = remap_lagoon_map(&world.transit().goto_tables, map, exit);
    world.request_warp(map, exit, transition);
    world.set_update_enabled(suspend_update);
    world.transit_mut().warps.set_lock(1);
}

/// F4 \[fixed\]. Asks for a warp to a map's exit, with the world's update running and the
/// transition 1.
#[doc(alias = "gcgoto_entrypoint_1")]
#[doc(alias = "_gcgoto_entrypoint_1")]
#[doc(alias = "gcgoto_entrypoint_6")]
#[doc(alias = "_gcgoto_entrypoint_6")]
pub fn warp_to<W: GotoServices>(world: &mut W, map: MapId, exit: i32) {
    request_unless_locked(world, i32::from(map.0), exit, 0, 1);
}

/// F5 \[fixed\]. As [`warp_to`] with a transition.
#[doc(alias = "gcgoto_entrypoint_2")]
#[doc(alias = "_gcgoto_entrypoint_2")]
pub fn warp_with_transition<W: GotoServices>(
    world: &mut W,
    map: MapId,
    exit: i32,
    transition: i32,
) {
    request_unless_locked(world, i32::from(map.0), exit, 0, transition);
}

/// F6 \[fixed; O5\]. A warp from a place: with a position the nearest warp marker is searched, and
/// one closer than 1000 units (strict) sets the camera and the walk before the warp
/// (by its id: [`WarpMarkerId`]); without one the warp is asked for as it is.
/// Nothing while the lock is set.
#[doc(alias = "func_808001E0_gcgoto")]
pub fn warp_near_marker<W: GotoServices>(
    world: &mut W,
    position: Option<Vec3>,
    map: i32,
    exit: i32,
) {
    if world.transit().warps.locked() {
        return;
    }
    let ids = world.transit().goto_tables.warp_marker_ids.clone();
    let marker = position.and_then(|position| world.nearest_prop_with_ids(&ids, &position));
    let player = world.player_position();
    if let (Some(position), Some(marker)) = (position, marker) {
        let marker_position = world.prop_position(marker);
        let node = world.node_prop(marker);
        if distance(&position, &marker_position) < MARKER_REACH {
            let id = WarpMarkerId(node.id);
            if id == WarpMarkerId::AT_MARKER {
                let main = world.main_player();
                world.look_from_player_at(main, &marker_position);
                request_unless_locked(world, map, exit, 1, 1);
                world.set_damage_blocked(1);
                world.walk_main_player_to(&marker_position, 1.0);
                return;
            }
            let height = if id == WarpMarkerId::MARKER_HEIGHT {
                marker_position.y
            } else {
                player.y
            };
            warp_with_camera(
                world,
                map,
                exit,
                height,
                node.parameter.high() as f32,
                node.parameter.low() as i32,
            );
            return;
        }
    }
    request_unless_locked(world, map, exit, 0, 1);
}

/// F7 \[fixed; R1\]. [`warp_from`] with the map and the exit packed as the original
/// packs them: the map is the packed word shifted right by 8 (arithmetic), the
/// exit its low byte. An exit beyond 0 to 255 moves the map. Nothing while the lock
/// is set; the node's position gives the warp marker's search, no node none.
#[doc(alias = "func_808003D0_gcgoto")]
pub fn warp_from_packed<W: GotoServices>(world: &mut W, node: Option<NodePropRef>, packed: i32) {
    if world.transit().warps.locked() {
        return;
    }
    let position = node.map(|node| {
        let node = world.node_prop(node);
        let mut position = Vec3::default();
        short_to_float(&mut position, &node.position);
        position
    });
    warp_near_marker(world, position, packed >> 8, packed & 0xFF);
}

/// F7 \[fixed; R1\]. A warp from a node (a map exit, a trigger): packs the map and the exit
/// (`map * 256 + exit` in 32 bits) for [`warp_from_packed`].
#[doc(alias = "gcgoto_entrypoint_3")]
#[doc(alias = "_gcgoto_entrypoint_3")]
pub fn warp_from<W: GotoServices>(world: &mut W, node: Option<NodePropRef>, map: i32, exit: i32) {
    warp_from_packed(world, node, map.wrapping_shl(8).wrapping_add(exit));
}

/// F8 \[fixed\]. A warp with the camera placed first: its XZ offset from the player is the
/// distance (0 to 200, clamped to 10 to 800 units) towards the yaw; it stands at
/// `camera_height`; the player walks to the camera's point.
#[doc(alias = "gcgoto_entrypoint_4")]
#[doc(alias = "_gcgoto_entrypoint_4")]
pub fn warp_with_camera<W: GotoServices>(
    world: &mut W,
    map: i32,
    exit: i32,
    camera_height: f32,
    yaw: f32,
    distance: i32,
) {
    let player = world.player_position();
    let mut offset = Vec3::default();
    set_xz_direction(
        &mut offset,
        yaw,
        remap_clamped(
            distance as f32,
            CAMERA_DISTANCE_RANGE.0,
            CAMERA_DISTANCE_RANGE.1,
            CAMERA_OFFSET_RANGE.0,
            CAMERA_OFFSET_RANGE.1,
        ),
    );
    let point = Vec3::new(offset.x + player.x, camera_height, offset.z + player.z);
    let main = world.main_player();
    world.look_from_player_at(main, &point);
    request_unless_locked(world, map, exit, 1, 1);
    world.set_damage_blocked(1);
    world.walk_main_player_to(&point, 1.0);
}

/// F9 \[fixed\]. [`warp_with_camera`] at the player's height, with the distance 0x25.
#[doc(alias = "gcgoto_entrypoint_5")]
#[doc(alias = "_gcgoto_entrypoint_5")]
pub fn warp_with_camera_at_player_height<W: GotoServices>(
    world: &mut W,
    map: MapId,
    exit: i32,
    yaw: f32,
) {
    let player = world.player_position();
    warp_with_camera(
        world,
        i32::from(map.0),
        exit,
        player.y,
        yaw,
        PLAYER_HEIGHT_CAMERA_DISTANCE,
    );
}

/// F10 \[fixed\]. A warp trigger's enter hook that does nothing.
#[doc(alias = "gcgoto_entrypoint_7")]
#[doc(alias = "_gcgoto_entrypoint_7")]
pub fn empty_warp_trigger(_node: NodePropRef, _marker: MarkerId) {}

/// F11 \[fixed\]. The soft reset: when the first pad's Start button was held for exactly one
/// frame (once the pad is ready), the warp's transition is the listed 1 with the entry 2,
/// the music fades (volume 0, step 0x320) and the theme's main track stops. The
/// original's two arguments only reach the empty [`empty_warp_trigger`].
#[doc(alias = "gcgoto_entrypoint_8")]
#[doc(alias = "_gcgoto_entrypoint_8")]
pub fn soft_reset<W: GotoServices>(world: &mut W, _first: i32, _second: i32) {
    if world.start_hold_frames_when_ready(0) == 1 {
        world.set_listed_warp_transition(1, 2);
        world.fade_all_but_dedicated(0, 0x320);
        world.stop_theme_main_track();
    }
}

/// F12 \[fixed\]. The code chamber's warp trigger: Stony (only) is warped from the node
/// to the code chamber's exit 2.
#[doc(alias = "gcgoto_entrypoint_9")]
#[doc(alias = "_gcgoto_entrypoint_9")]
pub fn warp_to_code_chamber<W: GotoServices>(world: &mut W, node: NodePropRef, _marker: MarkerId) {
    if world.main_player_transformation() == WARPING_TRANSFORMATION {
        warp_from(world, Some(node), i32::from(MT_CODE_CHAMBER.0), 2);
    }
}

/// F13 \[fixed\]. The jade snake grove's warp trigger: Stony (only) is warped from the node
/// to the grove's exit 3.
#[doc(alias = "gcgoto_entrypoint_10")]
#[doc(alias = "_gcgoto_entrypoint_10")]
pub fn warp_to_jade_snake_grove<W: GotoServices>(
    world: &mut W,
    node: NodePropRef,
    _marker: MarkerId,
) {
    if world.main_player_transformation() == WARPING_TRANSFORMATION {
        warp_from(world, Some(node), i32::from(MT_JADE_SNAKE_GROVE.0), 3);
    }
}

/// F14 \[fixed; G1\]. The temple boss's exit trigger: the warp goes where the temple boss's
/// environment says (nothing for the map 0).
///
/// # Panics
///
/// With "warp_from_temple: the temple boss's exit sets no map" when the up-call
/// answers `None`: the original then reads a local that was never written (G1; a
/// glitch candidate, DEVIATIONS §1).
#[doc(alias = "gcgoto_entrypoint_11")]
#[doc(alias = "_gcgoto_entrypoint_11")]
pub fn warp_from_temple<W: GotoServices>(world: &mut W, node: NodePropRef, _marker: MarkerId) {
    let Some((map, exit)) = world.temple_boss_exit(node) else {
        panic!("warp_from_temple: the temple boss's exit sets no map");
    };
    if map != MapId::NONE {
        warp_from(world, Some(node), i32::from(map.0), exit);
    }
}

/// F18 \[fixed\]. Transit's part of the world's init: empty.
#[doc(alias = "gcgoto_entrypoint_12")]
#[doc(alias = "_gcgoto_entrypoint_12")]
pub fn init_warps() {}

#[cfg(test)]
mod tests {
    use super::super::Transit;
    use super::*;
    use crate::actors::framework::props::NodeParameter;
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
    use bt_core::math::vec3::ShortVec3;

    /// A call of the services, in the order the original makes them.
    #[derive(Clone, Debug, PartialEq)]
    enum Call {
        Flag(u16),
        Request(i32, i32, i32),
        Update(i32),
        PlayerPosition,
        MainPlayer,
        Look(i32, Vec3),
        DamageBlocked(i32),
        Walk(Vec3, f32),
        Search(Vec<i32>, Vec3),
        Hold(usize),
        Listed(i32, i32),
        Fade(i32, i32),
        StopTheme,
    }

    #[derive(Default)]
    struct Probe {
        transit: Transit,
        calls: Vec<Call>,
        player: Vec3,
        marker: Option<NodePropRef>,
        node: NodeProp,
        transformation: TransformationId,
        temple: Option<(MapId, i32)>,
        hold: i32,
        nodes_read: Vec<NodePropRef>,
    }

    impl TransitState for Probe {
        fn transit(&self) -> &Transit {
            &self.transit
        }
        fn transit_mut(&mut self) -> &mut Transit {
            &mut self.transit
        }
    }

    impl GotoServices for Probe {
        fn set_progress_flag(&mut self, flag: GameFlag) {
            self.calls.push(Call::Flag(flag.0));
        }
        fn request_warp(&mut self, map: i32, exit: i32, transition: i32) {
            self.calls.push(Call::Request(map, exit, transition));
        }
        fn set_update_enabled(&mut self, enabled: i32) {
            self.calls.push(Call::Update(enabled));
        }
        fn player_position(&mut self) -> Vec3 {
            self.calls.push(Call::PlayerPosition);
            self.player
        }
        fn main_player(&mut self) -> PlayerSlot {
            self.calls.push(Call::MainPlayer);
            PlayerSlot(0)
        }
        fn look_from_player_at(&mut self, player: PlayerSlot, position: &Vec3) {
            self.calls.push(Call::Look(player.0, *position));
        }
        fn set_damage_blocked(&mut self, blocked: i32) {
            self.calls.push(Call::DamageBlocked(blocked));
        }
        fn walk_main_player_to(&mut self, target: &Vec3, duration: f32) {
            self.calls.push(Call::Walk(*target, duration));
        }
        fn nearest_prop_with_ids(&mut self, ids: &[i32], position: &Vec3) -> Option<NodePropRef> {
            self.calls.push(Call::Search(ids.to_vec(), *position));
            self.marker
        }
        fn prop_position(&mut self, _prop: NodePropRef) -> Vec3 {
            let at = self.node.position;
            Vec3::new(f32::from(at.x), f32::from(at.y), f32::from(at.z))
        }
        fn node_prop(&mut self, prop: NodePropRef) -> NodeProp {
            self.nodes_read.push(prop);
            self.node
        }
        fn main_player_transformation(&mut self) -> TransformationId {
            self.transformation
        }
        fn temple_boss_exit(&mut self, _node: NodePropRef) -> Option<(MapId, i32)> {
            self.temple
        }
        fn start_hold_frames_when_ready(&mut self, pad: usize) -> i32 {
            self.calls.push(Call::Hold(pad));
            self.hold
        }
        fn set_listed_warp_transition(&mut self, transition: i32, entry: i32) {
            self.calls.push(Call::Listed(transition, entry));
        }
        fn fade_all_but_dedicated(&mut self, volume: i32, step: i32) {
            self.calls.push(Call::Fade(volume, step));
        }
        fn stop_theme_main_track(&mut self) {
            self.calls.push(Call::StopTheme);
        }
    }

    fn lagoon_tables() -> GotoTables {
        GotoTables {
            lagoon_exits: [vec![3, 4], vec![5, 6], vec![7], vec![8, 9]],
            warp_marker_ids: vec![0x24D, 0x24E],
        }
    }

    /// Installs a sine table that the tests compute (the original's is read from the ROM at start-up).
    fn install_sine_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| {
                        (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32).sin()
                    })
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
    }

    fn probe() -> Probe {
        install_sine_table();
        Probe {
            transit: Transit {
                goto_tables: lagoon_tables(),
                ..Transit::default()
            },
            ..Probe::default()
        }
    }

    fn marker_node(id: u16, parameter: u32, position: ShortVec3) -> NodeProp {
        NodeProp {
            position,
            id,
            parameter: NodeParameter(parameter),
            ..NodeProp::default()
        }
    }

    #[test]
    fn the_lock_is_a_byte() {
        let mut warps = Warps::default();
        assert!(!warps.locked());
        warps.set_lock(0x100);
        assert!(!warps.locked(), "the low byte of 0x100 is 0");
        warps.set_lock(0x1FF);
        assert!(warps.locked());
        assert_eq!(warps.lock, 0xFF);
        warps.clear_lock();
        assert_eq!(warps.lock, 0);
    }

    #[test]
    fn a_list_ends_at_its_mark_and_compares_signed() {
        assert!(list_contains(&[1, 2, 3], 2));
        assert!(!list_contains(&[1, 2, 3], 4));
        assert!(list_contains(&[-2], -2), "the byte is sign-extended");
        assert!(!list_contains(&[-2], 0xFE), "and not zero-extended");
        assert!(!list_contains(&[1, -1, 2], 2), "a -1 ends the list");
        assert!(!list_contains(&[-1], -1), "the mark is never an entry");
        assert!(!list_contains(&[], 0));
    }

    #[test]
    fn the_lagoon_remap_takes_the_first_list_with_the_exit() {
        let tables = lagoon_tables();
        assert_eq!(remap_lagoon_map(&tables, 0xFB, 3), 0x1A7);
        assert_eq!(remap_lagoon_map(&tables, 0xFB, 5), 0x1A8);
        assert_eq!(remap_lagoon_map(&tables, 0xFB, 7), 0x1A9);
        assert_eq!(remap_lagoon_map(&tables, 0xFB, 9), 0x1A6);
        assert_eq!(remap_lagoon_map(&tables, 0xFB, 100), 0xFB, "a miss stays");
        assert_eq!(
            remap_lagoon_map(&tables, 0xFA, 3),
            0xFA,
            "another map stays"
        );
        assert_eq!(
            remap_lagoon_map(&tables, 0x1FB, 3),
            0x1FB,
            "the whole word is compared"
        );
        // The exit's low halfword is looked up.
        assert_eq!(remap_lagoon_map(&tables, 0xFB, 0x1_0003), 0x1A7);
        let mut first = lagoon_tables();
        first.lagoon_exits[1].push(3);
        assert_eq!(
            remap_lagoon_map(&first, 0xFB, 3),
            0x1A7,
            "the lists are tried in order"
        );
    }

    #[test]
    fn the_gate_asks_in_the_originals_order_and_locks() {
        let mut world = probe();
        request_unless_locked(&mut world, 0x50, 2, 1, 7);
        assert_eq!(world.calls, [Call::Request(0x50, 2, 7), Call::Update(1)]);
        assert!(world.transit.warps.locked());
        world.calls.clear();
        request_unless_locked(&mut world, 0x50, 2, 1, 7);
        assert!(world.calls.is_empty(), "nothing while the lock is set");
    }

    #[test]
    fn kickball_exit_4_sets_its_flag_first_and_only_there() {
        let mut world = probe();
        request_unless_locked(&mut world, 0xCE, 4, 0, 1);
        assert_eq!(world.calls[0], Call::Flag(0x503));
        assert_eq!(world.calls.len(), 3);
        for (map, exit) in [(0xCE, 3), (0xCD, 4), (0x1CE, 4)] {
            let mut world = probe();
            request_unless_locked(&mut world, map, exit, 0, 1);
            assert_eq!(world.calls.len(), 2, "map {map:#X} exit {exit}");
        }
    }

    #[test]
    fn the_gate_requests_the_remapped_map() {
        let mut world = probe();
        request_unless_locked(&mut world, 0xFB, 5, 0, 1);
        assert_eq!(world.calls[0], Call::Request(0x1A8, 5, 1));
    }

    #[test]
    fn the_entry_points_fix_their_arguments() {
        let mut world = probe();
        warp_to(&mut world, MapId(0x20), 3);
        assert_eq!(world.calls, [Call::Request(0x20, 3, 1), Call::Update(0)]);
        let mut world = probe();
        warp_with_transition(&mut world, MapId(0x20), 3, 9);
        assert_eq!(world.calls, [Call::Request(0x20, 3, 9), Call::Update(0)]);
    }

    #[test]
    fn without_a_position_there_is_no_search() {
        let mut world = probe();
        warp_near_marker(&mut world, None, 0x20, 1);
        assert_eq!(
            world.calls,
            [
                Call::PlayerPosition,
                Call::Request(0x20, 1, 1),
                Call::Update(0)
            ]
        );
    }

    #[test]
    fn a_locked_warp_near_a_marker_does_nothing() {
        let mut world = probe();
        world.transit.warps.lock = 1;
        warp_near_marker(&mut world, Some(Vec3::default()), 0x20, 1);
        assert!(world.calls.is_empty());
    }

    fn near_marker(id: u16, parameter: u32, at: Vec3, player: Vec3) -> Probe {
        let mut world = probe();
        world.marker = Some(NodePropRef(1));
        world.node = marker_node(id, parameter, ShortVec3::new(100, 20, 0));
        world.player = player;
        let _ = at;
        world
    }

    #[test]
    fn a_marker_at_the_reach_does_not_count() {
        let position = Vec3::new(0.0, 20.0, 0.0);
        // The marker is at (100, 20, 0): 900 units away is in reach, 1000 is not.
        let mut world = near_marker(0x24D, 0, position, Vec3::default());
        warp_near_marker(&mut world, Some(Vec3::new(-800.0, 20.0, 0.0)), 5, 1);
        assert!(
            world.calls.contains(&Call::DamageBlocked(1)),
            "900 is in reach"
        );
        let mut world = near_marker(0x24D, 0, position, Vec3::default());
        warp_near_marker(&mut world, Some(Vec3::new(-900.0, 20.0, 0.0)), 5, 1);
        assert!(
            !world.calls.contains(&Call::DamageBlocked(1)),
            "1000 is not"
        );
        assert_eq!(world.calls.last(), Some(&Call::Update(0)));
        let mut world = near_marker(0x24D, 0, position, Vec3::default());
        warp_near_marker(&mut world, Some(Vec3::new(-899.0, 20.0, 0.0)), 5, 1);
        assert!(
            world.calls.contains(&Call::DamageBlocked(1)),
            "999 is in reach"
        );
    }

    #[test]
    fn the_marker_in_the_way_places_the_camera_and_walks() {
        let mut world = near_marker(0x24D, 0, Vec3::default(), Vec3::default());
        warp_near_marker(&mut world, Some(Vec3::new(0.0, 20.0, 0.0)), 5, 1);
        let at = Vec3::new(100.0, 20.0, 0.0);
        assert_eq!(
            world.calls,
            [
                Call::Search(vec![0x24D, 0x24E], Vec3::new(0.0, 20.0, 0.0)),
                Call::PlayerPosition,
                Call::MainPlayer,
                Call::Look(0, at),
                Call::Request(5, 1, 1),
                Call::Update(1),
                Call::DamageBlocked(1),
                Call::Walk(at, 1.0),
            ]
        );
    }

    #[test]
    fn the_other_markers_use_the_camera_at_the_markers_or_the_players_height() {
        // yaw 0 (high part), distance 200 (low part): the camera is 800 units along +z.
        let parameter = 200;
        for (id, height) in [(0x24E, 20.0), (0x24F, 7.0), (0x1234, 7.0)] {
            let mut world = near_marker(id, parameter, Vec3::default(), Vec3::new(1.0, 7.0, 2.0));
            warp_near_marker(&mut world, Some(Vec3::new(0.0, 20.0, 0.0)), 5, 1);
            let point = Vec3::new(1.0, height, 802.0);
            assert!(
                world.calls.contains(&Call::Look(0, point)),
                "id {id:#X}: {:?}",
                world.calls
            );
            assert_eq!(world.calls.last(), Some(&Call::Walk(point, 1.0)));
        }
    }

    #[test]
    fn the_parameter_splits_into_the_yaw_and_the_distance() {
        // The yaw is the top nine bits (90 degrees), the distance the low 23 bits.
        let parameter = 90 << 23;
        let mut world = near_marker(0x24F, parameter, Vec3::default(), Vec3::default());
        warp_near_marker(&mut world, Some(Vec3::new(0.0, 20.0, 0.0)), 5, 1);
        let looked = world.calls.iter().find_map(|call| match call {
            Call::Look(_, point) => Some(*point),
            _ => None,
        });
        let point = looked.expect("the camera is placed");
        assert!((point.x - 10.0).abs() < 1e-3, "{point:?}");
        assert!(point.z.abs() < 1e-3, "{point:?}");
    }

    #[test]
    fn no_marker_in_reach_warps_as_it_is() {
        let mut world = probe();
        world.player = Vec3::new(1.0, 2.0, 3.0);
        warp_near_marker(&mut world, Some(Vec3::default()), 0x20, 1);
        assert_eq!(
            world.calls,
            [
                Call::Search(vec![0x24D, 0x24E], Vec3::default()),
                Call::PlayerPosition,
                Call::Request(0x20, 1, 1),
                Call::Update(0)
            ]
        );
    }

    #[test]
    fn a_node_gives_the_position_of_the_search() {
        let mut world = probe();
        world.node = marker_node(0, 0, ShortVec3::new(-3, 4, 5));
        warp_from(&mut world, Some(NodePropRef(2)), 0x20, 1);
        assert_eq!(
            world.calls[0],
            Call::Search(vec![0x24D, 0x24E], Vec3::new(-3.0, 4.0, 5.0))
        );
        assert_eq!(world.nodes_read.len(), 1);
        assert_eq!(world.nodes_read[0].0, 2, "the node given is the one read");
        let mut world = probe();
        warp_from(&mut world, None, 0x20, 1);
        assert_eq!(world.calls[0], Call::PlayerPosition, "no node: no search");
    }

    #[test]
    fn the_packing_moves_the_map_for_a_big_exit() {
        let mut world = probe();
        warp_from(&mut world, None, 0x20, 255);
        assert!(world.calls.contains(&Call::Request(0x20, 255, 1)));
        let mut world = probe();
        warp_from(&mut world, None, 0x20, 256);
        assert!(world.calls.contains(&Call::Request(0x21, 0, 1)), "R1");
        let mut world = probe();
        warp_from(&mut world, None, 0x20, -1);
        assert!(world.calls.contains(&Call::Request(0x1F, 255, 1)));
    }

    #[test]
    fn a_locked_node_warp_reads_nothing() {
        let mut world = probe();
        world.transit.warps.lock = 1;
        warp_from(&mut world, Some(NodePropRef(2)), 0x20, 1);
        assert!(world.calls.is_empty());
        assert!(world.nodes_read.is_empty(), "the node is not even read");
    }

    #[test]
    fn the_camera_point_is_the_offset_from_the_player_at_the_given_height() {
        let mut world = probe();
        world.player = Vec3::new(100.0, 50.0, -20.0);
        warp_with_camera(&mut world, 5, 1, 33.0, 0.0, 0);
        // The distance 0 is the offset 10 along the yaw 0: +z.
        let point = Vec3::new(100.0, 33.0, -10.0);
        assert_eq!(
            world.calls,
            [
                Call::PlayerPosition,
                Call::MainPlayer,
                Call::Look(0, point),
                Call::Request(5, 1, 1),
                Call::Update(1),
                Call::DamageBlocked(1),
                Call::Walk(point, 1.0),
            ]
        );
    }

    #[test]
    fn the_camera_at_the_players_height_reads_the_player_twice() {
        let mut world = probe();
        world.player = Vec3::new(0.0, 50.0, 0.0);
        warp_with_camera_at_player_height(&mut world, MapId(5), 1, 0.0);
        assert_eq!(world.calls[0], Call::PlayerPosition);
        assert_eq!(world.calls[1], Call::PlayerPosition);
        // The distance 0x25 = 37 of 200: 10 + 790 * 37 / 200 along +z, at height 50.
        let Call::Look(_, point) = world.calls[3] else {
            panic!("{:?}", world.calls)
        };
        assert_eq!(point.y, 50.0);
        let expected = remap_clamped(37.0, 0.0, 200.0, 10.0, 800.0);
        assert_eq!(point.z, expected);
    }

    #[test]
    fn the_soft_reset_needs_exactly_one_held_frame() {
        for hold in [0, 2, -1] {
            let mut world = probe();
            world.hold = hold;
            soft_reset(&mut world, 9, 9);
            assert_eq!(world.calls, [Call::Hold(0)], "hold {hold}");
        }
        let mut world = probe();
        world.hold = 1;
        soft_reset(&mut world, 9, 9);
        assert_eq!(
            world.calls,
            [
                Call::Hold(0),
                Call::Listed(1, 2),
                Call::Fade(0, 0x320),
                Call::StopTheme
            ]
        );
    }

    #[test]
    fn the_triggers_warp_stony_only() {
        for (trigger, map, exit) in [
            (
                warp_to_code_chamber::<Probe> as fn(&mut Probe, NodePropRef, MarkerId),
                0xBC,
                2,
            ),
            (warp_to_jade_snake_grove::<Probe>, 0xC4, 3),
        ] {
            let mut world = probe();
            world.transformation = TransformationId::STONY;
            trigger(&mut world, NodePropRef(1), MarkerId(0));
            assert!(world.calls.contains(&Call::Request(map, exit, 1)));
            let mut world = probe();
            world.transformation = TransformationId::BANJO;
            trigger(&mut world, NodePropRef(1), MarkerId(0));
            assert!(world.calls.is_empty());
        }
    }

    #[test]
    fn the_temple_exit_warps_where_the_boss_says() {
        let mut world = probe();
        world.temple = Some((MapId(0x77), 6));
        warp_from_temple(&mut world, NodePropRef(1), MarkerId(0));
        assert!(world.calls.contains(&Call::Request(0x77, 6, 1)));
        let mut world = probe();
        world.temple = Some((MapId::NONE, 6));
        warp_from_temple(&mut world, NodePropRef(1), MarkerId(0));
        assert!(world.calls.is_empty(), "map 0: nothing");
    }

    #[test]
    #[should_panic(expected = "warp_from_temple: the temple boss's exit sets no map")]
    fn the_temple_exit_without_a_map_panics() {
        let mut world = probe();
        warp_from_temple(&mut world, NodePropRef(1), MarkerId(0));
    }
}
