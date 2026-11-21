//! The view slots: which slot shows in which quadrant and pane, and the view
//! and camera of each slot (`D_801276D0`, `core2/1E82660.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g3/views.md` T1 and T2, which
//! [`Cameras::views`](super::Cameras::views) holds. The functions of the unit
//! (`func_800A8D70` and its neighbours; the main player's facades are in
//! [`facades`](super::facades), the node database in [`nodes`](super::nodes))
//! are ported by the rest of that plan.

use crate::subsystems::camera::VIEW_SLOT_COUNT;
use crate::subsystems::camera::controller::Camera;
use bt_render::gfx::split_screen::ViewHandle;

// =================================================================== view slots

/// The number of screen quadrants a slot can show in.
pub const QUADRANT_COUNT: usize = 4;

/// T1 \[fixed\]. `D_801276D0` (0x78 bytes): which view slot shows in which
/// quadrant and pane, and the view and camera of each slot.
#[derive(Debug, Default)]
pub struct ViewSlots {
    /// +0x00: the slots bound (`func_800A9460` returns it as an `s16`).
    pub used: i16,
    /// +0x02: the panes added (`func_800A946C`); the adapter maps it to
    /// the `s16` the original keeps.
    pub pane_count: i16,
    /// +0x04: per quadrant, the slots bound to it \[O1 form: a count\].
    pub quadrant_use: [u8; QUADRANT_COUNT],
    /// +0x08 (`s16` each), +0x18, +0x38, +0x58: one element per slot.
    pub slots: [ViewSlot; VIEW_SLOT_COUNT],
}

/// T2 \[fixed\]. One view slot: the four arrays of `D_801276D0` at one index.
#[derive(Debug, Default)]
pub struct ViewSlot {
    /// +0x08 + 2i: the quadrant [O4/O2: -1 is "not bound", tested `!= -1`
    /// by the release; `func_800A96F0` and `func_800A9768` compare it with
    /// their argument, -1 included, so the raw value stays]. Initial value 0
    /// before `init_views` (the block starts zeroed).
    pub quadrant: i16,
    /// +0x18 + 4i: the pane the slot is drawn in [O5: `i32` as stored; the
    /// binding clamps it below the pane count].
    pub pane: i32,
    /// +0x38 + 4i: the slot's view (`bt_render::camera`) [O4: NULL is `None`].
    pub view: Option<ViewHandle>,
    /// +0x58 + 4i: the slot's camera (the controller, 0x40 bytes) [O4; D-20:
    /// the heap block becomes the box].
    pub camera: Option<Box<Camera>>,
}
