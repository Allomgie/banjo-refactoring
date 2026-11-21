//! The camera node database: per kind of node the data the map loads, the node
//! table and the current node (`D_80119540`, `core2/1E7EE40.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g3/views.md` T3 to T6, which
//! [`Cameras::nodes`](super::Cameras::nodes) holds. The functions are ported by
//! the rest of that plan.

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
