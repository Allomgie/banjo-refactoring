//! The camera node database: per kind of node the data the map loads, the node
//! table and the current node (`D_80119540`, `core2/1E7EE40.c`).
//!
//! The records `g3/views.md` T3 to T6, which
//! [`Cameras::nodes`](super::Cameras::nodes) holds.
//!
//! Ported here (wave 4b, step K0-camera-b): the kind of a node
//! ([`NodeDatabase::kind_of`], `func_800A5854`), and, in step K1a (unit
//! `k1a_camera`), whether a node has a kind ([`NodeDatabase::has_kind`],
//! `func_800A5904`). The rest of the database's functions are ported by the rest
//! of that plan.
//!
//! Equivalence decisions:
//! - **\[G\]** The original reads the kind byte at `node * 2 + 0x3C` of the
//!   block without a bound; a node beyond the table reads past the block.
//!   The port panics ("camera node out of range", DEVIATIONS row V4, glitch
//!   candidate: the nodes come from map data).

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
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    #[should_panic(expected = "camera node out of range")]
    fn a_negative_node_panics() {
        let database = NodeDatabase {
            nodes: vec![NodeEntry { kind: 5, index: 2 }],
            ..NodeDatabase::default()
        };
        database.kind_of(-1);
    }
}
