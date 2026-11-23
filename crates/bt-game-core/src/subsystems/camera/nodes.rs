//! The camera node database: per kind of node the data the map loads, the node
//! table and the current node (`D_80119540`, `core2/1E7EE40.c`).
//!
//! The records `g3/views.md` T3 to T6, which
//! [`Cameras::nodes`](super::Cameras::nodes) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the kind of a node
//! ([`NodeDatabase::kind_of`], `func_800A5854`), and, in step K1a (unit
//! `k1a_camera`), whether a node has a kind ([`NodeDatabase::has_kind`],
//! `func_800A5904`). Step `rest_camera_views_a` ported the rest of the
//! functions up to `func_800A5800`: the two path-camera triggers
//! ([`enter_camera_path`], [`leave_camera_path`]: `func_800A5550`,
//! `func_800A5598`), the database's creation and free
//! ([`create_node_database`], [`create_node_database_from`],
//! [`free_node_database`]: `func_800A55E0`, `func_800A5608`, `func_800A5630`),
//! what the defrag leaves ([`NodeDatabase::forget_current_node`],
//! `func_800A5654`), the reset ([`NodeDatabase::reset`], `func_800A56A4`), the
//! record of a kind ([`NodeDatabase::record`], `func_800A5790`), the stride of
//! a kind ([`NodeStrides::stride`], `func_800A57EC`) and the selection of the
//! current node ([`NodeDatabase::select`], `func_800A5800`). Step
//! `rest_camera_views_b` ported the rest: the current node's data and kind and
//! the node itself ([`NodeDatabase::current_data`], [`NodeDatabase::current_kind`],
//! [`NodeDatabase::current_node`]: `func_800A586C`, `func_800A587C`,
//! `func_800A5898`), the change of a node's kind ([`set_node_kind`],
//! `func_800A58A8`) and the node count ([`NodeDatabase::node_count`],
//! `func_800A58F0`).
//!
//! Equivalence decisions:
//! - **\[G\]** The original reads the kind byte at `node * 2 + 0x3C` of the
//!   block without a bound; a node beyond the table reads past the block.
//!   The port panics ("camera node out of range", DEVIATIONS row V4, glitch
//!   candidate: the nodes come from map data). The same holds for
//!   [`NodeDatabase::select`]. A kind beyond the stride table reads past it
//!   ([`NodeStrides::stride`] panics, "camera node kind out of range", row
//!   V4).
//! - **\[G\]** `func_800A587C` reads the kind byte of the current node at
//!   `current_node * 2` of the node table; the current node is -1 after a reset,
//!   and the byte then read lies before the table (inside the slot count). The
//!   port panics ("no current camera node", DEVIATIONS row V5, glitch
//!   candidate: the callers ask while a node is selected). A current node beyond
//!   the table panics as [`NodeDatabase::kind_of`] does (row V4).
//! - **The node data of a kind** is an owned `Vec<u8>` (D-20): the original's
//!   handle of the movable-handle table is non-zero while the kind has data,
//!   and the reset frees the data through the table's free (`func_8001B754`,
//!   an observer's hook, O12). The port drops the `Vec`; the adapter logs the
//!   free of every kind that had data, in the original's order.
//! - **A record's address** (`func_800A5790`) is the kind's data base plus the
//!   index times the stride; the port names the record ([`NodeDataRef`], O14),
//!   the adapter derives the address.
//! - **The defrag** of the database block (`func_800A5654`) is dropped
//!   (D-20); the two stores that follow it are [`NodeDatabase::forget_current_node`].
//! - **The creation and the free** of the block are the leaf `node_db`'s
//!   (`_cadbmgrDll_entrypoint_0`, `_1`): the root reaches them through
//!   [`CameraWorld`]. The creation's result (the leaf's `$v0`, which the leaf
//!   does not set) is read by no caller (`ca/dbio` ignores it; APPLY_DECISIONS
//!   #20), so [`create_node_database_from`] returns nothing.
//! - **The two path triggers** call entry points 5 and 6 of the spline camera
//!   for the dynamic camera of the camera of the player whose marker is
//!   given. L1 reads entry point 5 as `leave_path` and 6 as `enter_path`; the
//!   trigger table binds `func_800A5598` (entry point 6) to the twenty path
//!   selectors 22 to 41 (each starts the path numbered by the selector less
//!   0x16) and `func_800A5550` (entry point 5) to selector 42 alone, which
//!   confirms L1's reading. The functions keep the plan's and the trigger
//!   module's names (`enter_camera_path` is `func_800A5550`), so the one named
//!   `enter` calls the leaf's `leave_spline_path` (see the doc of each).

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::NodePropRef;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::views::ViewSlots;
use crate::subsystems::camera::{CameraRef, CameraState, CameraWorld};

// `func_800A95C4` (the defrag of the slots' cameras and views) is dropped
// (D-20).

// =================================================================== facades

// =================================================================== node database

/// The kinds of node data (the eight asset slots, kinds 1 to 8).
pub const NODE_KIND_COUNT: usize = 8;

/// T3 \[fixed\]. The block `D_80119540` points to (allocated by the leaf
/// `node_db`'s `_cadbmgrDll_entrypoint_0`): the node data per kind, the
/// node table and the current node. The leaf `node_db` (4d) fills it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeDatabase {
    /// +0x00 + 4(k-1): per kind, the number of its records (L1's
    /// `node_db` writes it; the reset clears it with the asset; P3-07).
    pub record_counts: [i32; NODE_KIND_COUNT],
    /// +0x20 + 2(k-1): per kind, the node data [D-20: the handle of the
    /// movable-handle table becomes the owned bytes; `None` for handle 0].
    pub kind_data: [Option<Vec<u8>>; NODE_KIND_COUNT],
    /// +0x30: the current node [O4: -1 is none; read back as it is by
    /// `func_800A5898`, so the raw value stays].
    pub current_node: i32,
    /// +0x34: the current node's data \[O14; O4: 0 after a reset\].
    pub current_data: Option<NodeDataRef>,
    /// +0x38: the slot count the creation stores (L1's `create_database`;
    /// P3-07, Q-4dL1-35).
    pub slot_count: i32,
    /// +0x3C: per node, its kind and its index among the kind's records
    /// (`slot_count + 2` entries: the reset clears `slot_count + 1` of them
    /// inside the allocation's slack, Q-4dL1-35).
    pub nodes: Vec<NodeEntry>,
}

/// T4 \[fixed\]. A node's entry (two bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeEntry {
    /// The kind \[O2: 0 is "no kind"; map data writes any byte, Q-4b3-7\].
    pub kind: u8,
    /// The record's index among the kind's records (0xFF after a reset).
    pub index: u8,
}

/// T5 \[fixed\]. A record of a kind's node data [O14: the kind and the index;
/// the adapter derives the address from the kind's data and the stride].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeDataRef {
    pub kind: u8,
    pub index: u8,
}

/// T6 \[fixed\]. ROM content (`D_8011951C`, nine words): the size of a record
/// per kind; loaded at start-up by `bt_game` (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeStrides(pub Vec<i32>);

impl NodeDatabase {
    /// F39 \[fixed\]. The kind of a node (0 is "no kind").
    ///
    /// # Panics
    ///
    /// "camera node out of range" for a node beyond the table (row V4).
    #[doc(alias = "func_800A5854")]
    pub fn kind_of(&self, node: i32) -> u8 {
        usize::try_from(node)
            .ok()
            .and_then(|index| self.nodes.get(index))
            .expect("camera node out of range")
            .kind
    }

    /// F40 \[fixed\]. Whether a node has a kind \[D: K&R, the node passes
    /// through to [`NodeDatabase::kind_of`]\].
    ///
    /// # Panics
    ///
    /// As [`NodeDatabase::kind_of`].
    #[doc(alias = "func_800A5904")]
    pub fn has_kind(&self, node: i32) -> bool {
        self.kind_of(node) != 0
    }

    /// F41 \[fixed\]. The current node's record, as stored (`None` after a
    /// reset).
    #[doc(alias = "func_800A586C")]
    pub fn current_data(&self) -> Option<NodeDataRef> {
        self.current_data
    }

    /// F42 \[fixed\]. The current node's kind.
    ///
    /// # Panics
    ///
    /// "no current camera node" while the current node is -1 (row V5); as
    /// [`NodeDatabase::kind_of`] for a current node beyond the table (row V4).
    #[doc(alias = "func_800A587C")]
    pub fn current_kind(&self) -> u8 {
        assert!(self.current_node != -1, "no current camera node");
        self.kind_of(self.current_node)
    }

    /// F43 \[fixed\]. The current node as stored (-1 after a reset). No caller
    /// in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A5898")]
    pub fn current_node(&self) -> i32 {
        self.current_node
    }

    /// F44 \[fixed\]. The number of nodes: the slot count plus one (wrapping).
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A58F0")]
    pub fn node_count(&self) -> i32 {
        self.slot_count.wrapping_add(1)
    }
}

impl NodeDatabase {
    /// F36 \[fixed\]. Frees the node data of the eight kinds (each through the
    /// handle table's free, an observer's hook, O12), clears their record
    /// counts, resets the nodes 0 to `slot_count` (kind 0, index 0xFF), the
    /// current node (-1) and its data. A kind without data keeps its count.
    /// The caller does nothing without a database (`Cameras::nodes` is `None`).
    ///
    /// # Panics
    ///
    /// "camera node table shorter than its slot count" when the table has no
    /// room for the nodes up to `slot_count` (\[A\]: the leaf's creation makes
    /// `slot_count + 2` entries).
    #[doc(alias = "func_800A56A4")]
    pub fn reset(&mut self) {
        for kind in 0..NODE_KIND_COUNT {
            if self.kind_data[kind].take().is_some() {
                self.record_counts[kind] = 0;
            }
        }
        // The original clears the nodes 0 to `slot_count` while the count is
        // not negative.
        if self.slot_count >= 0 {
            let cleared = self
                .nodes
                .get_mut(..=self.slot_count as usize)
                .expect("camera node table shorter than its slot count");
            cleared.fill(NodeEntry {
                kind: 0,
                index: 0xFF,
            });
        }
        self.current_node = -1;
        self.current_data = None;
    }

    /// F37 \[fixed\]. The record of a kind at an index \[O14\]. The original adds
    /// the index times the kind's stride ([`NodeStrides::stride`]) to the
    /// kind's data; the adapter does that.
    #[doc(alias = "func_800A5790")]
    pub fn record(&self, kind: u8, index: u8) -> NodeDataRef {
        NodeDataRef { kind, index }
    }

    /// F38 \[fixed\]. Makes `node` current, resolves and returns its record.
    ///
    /// # Panics
    ///
    /// "camera node out of range" for a node beyond the table (row V4).
    #[doc(alias = "func_800A5800")]
    pub fn select(&mut self, node: i32) -> NodeDataRef {
        let entry = usize::try_from(node)
            .ok()
            .and_then(|index| self.nodes.get(index))
            .copied()
            .expect("camera node out of range");
        self.current_node = node;
        let data = self.record(entry.kind, entry.index);
        self.current_data = Some(data);
        data
    }

    /// F47 \[fixed\]. What the defrag of the database leaves: no current node,
    /// no current data (the manager's defrag pass, `core2/1E80A70.c`, calls it;
    /// the defrag itself is dropped, D-20). Nothing without a database (the
    /// caller's `Option`).
    #[doc(alias = "func_800A5654")]
    pub fn forget_current_node(&mut self) {
        self.current_node = -1;
        self.current_data = None;
    }
}

impl NodeStrides {
    /// F45 \[fixed\]. A kind's stride (ROM content).
    ///
    /// # Panics
    ///
    /// "camera node kind out of range" for a kind beyond the table (row V4).
    #[doc(alias = "func_800A57EC")]
    pub fn stride(&self, kind: i32) -> i32 {
        usize::try_from(kind)
            .ok()
            .and_then(|index| self.0.get(index))
            .copied()
            .expect("camera node kind out of range")
    }
}

// =================================================================== the path camera's triggers

/// The camera of the player whose marker it is, for a path trigger.
///
/// # Panics
///
/// "view slot out of range" for a marker whose player is no slot of the views
/// (row V1), "path trigger for a player without a camera" (row V3).
fn path_camera<W: CameraState + ActorWorld>(world: &W, marker: MarkerId) -> CameraRef {
    let player = world.framework().markers.get(marker).player();
    camera_of_path_player(&world.cameras().views, player)
}

/// The camera of a slot, for a path trigger.
///
/// # Panics
///
/// As [`path_camera`].
fn camera_of_path_player(views: &ViewSlots, player: PlayerSlot) -> CameraRef {
    views
        .camera(player.0 as usize)
        .expect("path trigger for a player without a camera")
}

/// F33 \[fixed\]. `CameraWorld::enter_camera_path` (4b F29): the spline
/// camera's entry point 5 for the dynamic camera of the camera of the player
/// whose marker it is (`Marker::player`; [`CameraWorld::leave_spline_path`],
/// which takes no node: the leaf reads none). Entry point 5 clears the
/// spline's state, so the leaf's name for it is `leave_path`; the trigger
/// table binds this function to selector 42 (see the module doc: the pair's
/// names are the plan's, open in APPLY_DECISIONS #19).
///
/// # Panics
///
/// "path trigger for a player without a camera" (row V3), and as
/// [`ViewSlots::camera`](super::views::ViewSlots::camera) (row V1).
#[doc(alias = "func_800A5550")]
pub fn enter_camera_path<W: CameraState + CameraWorld + ActorWorld>(
    world: &mut W,
    _node: NodePropRef,
    marker: MarkerId,
) {
    let camera = path_camera(world, marker);
    world.leave_spline_path(camera);
}

/// F33 \[fixed\]. `CameraWorld::leave_camera_path` (4b F29): the spline
/// camera's entry point 6 for the dynamic camera of the camera of the player
/// whose marker it is ([`CameraWorld::enter_spline_path`] with the trigger's
/// node). Entry point 6 starts the path the node names, so the leaf's name for
/// it is `enter_path`; the trigger table binds this function to the twenty
/// path selectors 22 to 41 (see [`enter_camera_path`]).
///
/// # Panics
///
/// As [`enter_camera_path`].
#[doc(alias = "func_800A5598")]
pub fn leave_camera_path<W: CameraState + CameraWorld + ActorWorld>(
    world: &mut W,
    node: NodePropRef,
    marker: MarkerId,
) {
    let camera = path_camera(world, marker);
    world.enter_spline_path(camera, node);
}

// =================================================================== the database's life

/// The slot count the world's lifecycle creates the database with (the code's
/// literal in `func_800A55E0`).
pub const DEFAULT_NODE_SLOT_COUNT: i32 = 0x7D;

/// F34 \[fixed\]. `CameraWorld::create_node_database`: the leaf's set-up
/// ([`CameraWorld::create_database`], `_cadbmgrDll_entrypoint_0`) with the
/// default slot count ([`DEFAULT_NODE_SLOT_COUNT`]).
#[doc(alias = "func_800A55E0")]
pub fn create_node_database<W: CameraWorld>(world: &mut W) {
    world.create_database(DEFAULT_NODE_SLOT_COUNT);
}

/// F34 \[fixed\]. `CameraWorld::create_node_database_from`: the leaf's set-up
/// with the given slot count (the node file's section, `ca/dbio`). \[D: the
/// original returns the leaf's `$v0`, which the leaf never sets, and its only
/// caller ignores it (APPLY_DECISIONS #20), so nothing is returned.\]
#[doc(alias = "func_800A5608")]
pub fn create_node_database_from<W: CameraWorld>(world: &mut W, slot_count: i32) {
    world.create_database(slot_count);
}

/// F35 \[fixed\]. `CameraWorld::free_node_database`: the leaf's free
/// ([`CameraWorld::free_database`], `_cadbmgrDll_entrypoint_1`).
#[doc(alias = "func_800A5630")]
pub fn free_node_database<W: CameraWorld>(world: &mut W) {
    world.free_database();
}

/// The world's node database.
///
/// # Panics
///
/// "camera node database missing" without one (\[A\]).
fn database_of<W: CameraState>(world: &W) -> &NodeDatabase {
    world
        .cameras()
        .nodes
        .as_deref()
        .expect("camera node database missing")
}

/// F46 \[fixed\]. `CameraWorld::set_node_kind`: hands a node's new kind to the
/// leaf ([`CameraWorld::insert_node`], `_cadbmgrDll_entrypoint_2`; the
/// original passes the database's pointer first, the leaf's own state here)
/// unless it equals the node's stored kind or is 0. Map data gives both (no
/// narrowing, O5): the stored kind is a byte, so a kind beyond it never
/// equals it.
///
/// # Panics
///
/// "camera node database missing" without a database (\[A\]: the original
/// reads through the NULL global; the leaf's creation comes first), and as
/// [`NodeDatabase::kind_of`] for a node beyond the table (row V4).
#[doc(alias = "func_800A58A8")]
pub fn set_node_kind<W: CameraState + CameraWorld>(world: &mut W, node: i32, kind: i32) {
    let stored = database_of(world).kind_of(node);
    if kind != i32::from(stored) && kind != 0 {
        world.insert_node(kind, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::camera::clip_planes::ClipPlanes;
    use crate::subsystems::camera::controller::{Camera, CameraRequest, ControllerMode};
    use bt_render::gfx::split_screen::ViewHandle;

    #[test]
    fn the_kind_of_a_node_is_its_entrys_first_byte() {
        let database = NodeDatabase {
            nodes: vec![
                NodeEntry {
                    kind: 0,
                    index: 0xFF,
                },
                NodeEntry { kind: 5, index: 2 },
            ],
            ..NodeDatabase::default()
        };
        assert_eq!(database.kind_of(0), 0);
        assert_eq!(database.kind_of(1), 5);
    }

    #[test]
    #[should_panic(expected = "camera node out of range")]
    fn a_node_beyond_the_table_panics() {
        NodeDatabase::default().kind_of(0);
    }

    fn camera() -> Camera {
        Camera {
            view: ViewHandle(0),
            dynamic: None,
            fixed: None,
            underwater: None,
            clip: ClipPlanes::default(),
            pod: None,
            mode: ControllerMode::NONE,
            runs: false,
            updating_now: 0,
            player: PlayerSlot(0),
            request: CameraRequest::default(),
        }
    }

    fn database() -> NodeDatabase {
        NodeDatabase {
            record_counts: [3, 0, 5, 0, 0, 0, 0, 7],
            kind_data: [
                Some(vec![1]),
                None,
                Some(vec![2, 3]),
                None,
                None,
                None,
                None,
                Some(vec![]),
            ],
            current_node: 4,
            current_data: Some(NodeDataRef { kind: 1, index: 2 }),
            slot_count: 2,
            nodes: vec![
                NodeEntry { kind: 1, index: 0 },
                NodeEntry { kind: 3, index: 4 },
                NodeEntry { kind: 8, index: 9 },
                NodeEntry { kind: 5, index: 6 },
                NodeEntry { kind: 5, index: 7 },
            ],
        }
    }

    #[test]
    fn the_reset_frees_the_data_and_clears_what_it_owned() {
        let mut database = database();
        database.reset();
        assert!(database.kind_data.iter().all(Option::is_none));
        // The counts of the kinds that had data are cleared, the others stay.
        assert_eq!(database.record_counts, [0; 8]);
        assert_eq!(database.current_node, -1);
        assert_eq!(database.current_data, None);
    }

    #[test]
    fn the_reset_keeps_the_count_of_a_kind_without_data() {
        let mut database = database();
        database.record_counts[1] = 9;
        database.reset();
        assert_eq!(database.record_counts[1], 9);
    }

    #[test]
    fn the_reset_clears_the_nodes_up_to_the_slot_count() {
        let mut database = database();
        database.reset();
        let cleared = NodeEntry {
            kind: 0,
            index: 0xFF,
        };
        assert_eq!(database.nodes[..3], [cleared; 3]);
        // The nodes after the slot count stay.
        assert_eq!(database.nodes[3], NodeEntry { kind: 5, index: 6 });
        assert_eq!(database.nodes[4], NodeEntry { kind: 5, index: 7 });
    }

    #[test]
    fn the_reset_of_a_negative_slot_count_clears_no_node() {
        let mut database = database();
        database.slot_count = -1;
        database.reset();
        assert_eq!(database.nodes[0], NodeEntry { kind: 1, index: 0 });
        assert_eq!(database.current_node, -1);
    }

    #[test]
    #[should_panic(expected = "camera node table shorter than its slot count")]
    fn the_reset_of_a_table_shorter_than_its_slot_count_panics() {
        let mut database = database();
        database.slot_count = 5;
        database.reset();
    }

    #[test]
    fn a_record_is_its_kind_and_index() {
        assert_eq!(
            database().record(4, 200),
            NodeDataRef {
                kind: 4,
                index: 200
            }
        );
    }

    #[test]
    fn the_selection_makes_the_node_current_and_resolves_its_record() {
        let mut database = database();
        let record = database.select(1);
        assert_eq!(record, NodeDataRef { kind: 3, index: 4 });
        assert_eq!(database.current_node, 1);
        assert_eq!(database.current_data, Some(record));
        // A node without a kind resolves like any other (kind 0).
        database.nodes[0] = NodeEntry {
            kind: 0,
            index: 0xFF,
        };
        assert_eq!(
            database.select(0),
            NodeDataRef {
                kind: 0,
                index: 0xFF
            }
        );
    }

    #[test]
    #[should_panic(expected = "camera node out of range")]
    fn the_selection_of_a_node_beyond_the_table_panics() {
        database().select(5);
    }

    #[test]
    #[should_panic(expected = "camera node out of range")]
    fn the_selection_of_a_negative_node_panics() {
        database().select(-1);
    }

    #[test]
    fn forgetting_the_current_node_keeps_the_rest() {
        let mut database = database();
        database.forget_current_node();
        assert_eq!(database.current_node, -1);
        assert_eq!(database.current_data, None);
        assert_eq!(database.slot_count, 2);
        assert!(database.kind_data[0].is_some());
        assert_eq!(database.nodes.len(), 5);
    }

    #[test]
    fn a_kinds_stride_is_its_word() {
        let strides = NodeStrides(vec![0x10, 0x2C, 0x18, 0x34, 0x18, 0x2C, 0x34, 4, 0x30]);
        assert_eq!(strides.stride(0), 0x10);
        assert_eq!(strides.stride(4), 0x18);
        assert_eq!(strides.stride(8), 0x30);
    }

    #[test]
    #[should_panic(expected = "camera node kind out of range")]
    fn a_kind_beyond_the_nine_words_panics() {
        NodeStrides(vec![0; 9]).stride(9);
    }

    #[test]
    #[should_panic(expected = "camera node kind out of range")]
    fn a_negative_kind_panics() {
        NodeStrides(vec![0; 9]).stride(-1);
    }

    #[test]
    fn a_path_trigger_finds_the_camera_of_the_markers_player() {
        let mut views = ViewSlots::default();
        views.slots[2].camera = Some(Box::new(camera()));
        assert_eq!(camera_of_path_player(&views, PlayerSlot(2)), CameraRef(2));
    }

    #[test]
    #[should_panic(expected = "path trigger for a player without a camera")]
    fn a_path_trigger_for_a_player_without_a_camera_panics() {
        camera_of_path_player(&ViewSlots::default(), PlayerSlot(2));
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn a_path_trigger_for_a_player_beyond_the_slots_panics() {
        camera_of_path_player(&ViewSlots::default(), PlayerSlot(8));
    }

    #[test]
    #[should_panic(expected = "camera node out of range")]
    fn a_negative_node_panics() {
        let database = NodeDatabase {
            nodes: vec![NodeEntry { kind: 5, index: 2 }],
            ..NodeDatabase::default()
        };
        database.kind_of(-1);
    }

    #[test]
    fn the_current_node_and_its_data_are_read_as_stored() {
        let database = database();
        assert_eq!(database.current_node(), 4);
        assert_eq!(
            database.current_data(),
            Some(NodeDataRef { kind: 1, index: 2 })
        );
        assert_eq!(database.current_kind(), 5);
        let mut forgotten = database;
        forgotten.forget_current_node();
        assert_eq!(forgotten.current_node(), -1);
        assert_eq!(forgotten.current_data(), None);
    }

    #[test]
    #[should_panic(expected = "no current camera node")]
    fn the_kind_of_no_current_node_panics() {
        let mut database = database();
        database.forget_current_node();
        database.current_kind();
    }

    #[test]
    #[should_panic(expected = "camera node out of range")]
    fn the_kind_of_a_current_node_beyond_the_table_panics() {
        let mut database = database();
        database.current_node = 5;
        database.current_kind();
    }

    #[test]
    fn the_node_count_is_the_slot_count_plus_one() {
        let mut database = database();
        assert_eq!(database.node_count(), 3);
        database.slot_count = i32::MAX;
        assert_eq!(database.node_count(), i32::MIN);
    }

    /// A world that holds only the camera state.
    #[derive(Default)]
    struct Views {
        cameras: crate::subsystems::camera::Cameras,
    }

    impl CameraState for Views {
        fn cameras(&self) -> &crate::subsystems::camera::Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut crate::subsystems::camera::Cameras {
            &mut self.cameras
        }
    }

    #[test]
    fn the_worlds_database_is_the_one_its_state_holds() {
        let mut views = Views::default();
        views.cameras.nodes = Some(Box::new(database()));
        assert_eq!(database_of(&views).current_node(), 4);
    }

    #[test]
    #[should_panic(expected = "camera node database missing")]
    fn a_world_without_a_database_panics() {
        database_of(&Views::default());
    }
}
