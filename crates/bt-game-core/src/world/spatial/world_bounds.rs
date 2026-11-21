//! The player's world-bounds check: whether the player left the map's box
//! (`core2/1E72180.c`, Player +0xBC).
//!
//! Skeleton of wave 4b's step K0-D: the records `g1/spatial_map.md` T1 to T3.
//! [`WorldBoundsCheck`] is the player's block (R-component, 4b §3.3: 4c's
//! `Player` holds it, the 4b function takes it beside the world and the slot);
//! [`WorldBoundsMargins`] is the ROM table `D_80117EC0`
//! ([`Spatial::bounds_margins`](super::Spatial::bounds_margins)). The functions
//! (F16 to F19 with the helpers H3, H4) are ported by the rest of that plan.

use bt_core::math::vec3::Vec3;

/// T1 \[fixed, 4b §3.3\]. The player's block at +0xBC (0x1C bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldBoundsCheck {
    /// +0x00.
    pub high: Vec3,
    /// +0x0C.
    pub low: Vec3,
    /// +0x18 \[O1 form: the writers store 0 and 1\]: the player was found outside.
    pub outside: u8,
    /// +0x19 \[O1 form: the setter stores the negation of its argument\].
    pub disabled: u8,
}

/// T2 \[fixed\]. A row of the table `D_80117EC0` (ROM content): how far a
/// map's check reaches beyond the map's box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldBoundsMargin {
    pub map: i16,
    /// Taken off the low corner.
    pub below: [i16; 3],
    /// Added to the high corner.
    pub above: [i16; 3],
}

/// T3 \[fixed\]. The table: rows by map, then the row every other map gets
/// (its map is 0). Loaded at start-up by `bt_game`; a field of `Spatial` in the port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldBoundsMargins(pub Vec<WorldBoundsMargin>);
