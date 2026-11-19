//! `su/baddie/routeDll.c` (steering inside a territory): wave 4a, group 3
//! (`navigation.md`). **Step K0-D declares the graphs' state**
//! ([`RouteGraphs`], a field of the kit's state); the steering step and the
//! rest of the unit's types are the unit's.

/// The neighbour lists of one territory group and the number of actors that
/// use them (the original's block behind a handle, and its count).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteGraph {
    /// Per volume, the volumes that overlap it, in ascending order.
    pub neighbours: Vec<Vec<u8>>,
    /// The original's `s16` count of users.
    pub users: i16,
}

/// The graphs of the map's territory groups (`D_80135A90`: a handle and a
/// count; the slots behind the handle). `None` before the first use and
/// after `free`; a slot is `None` while no actor uses its group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteGraphs {
    /// One slot per territory group.
    pub groups: Option<Vec<Option<RouteGraph>>>,
}
