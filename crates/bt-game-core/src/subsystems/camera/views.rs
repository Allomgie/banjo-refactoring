//! The view slots: which slot shows in which quadrant and pane, and the view
//! and camera of each slot (`D_801276D0`, `core2/1E82660.c`).
//!
//! The records `g3/views.md` T1 and T2, which
//! [`Cameras::views`](super::Cameras::views) holds. The main player's facades
//! are in [`facades`](super::facades), the node database in
//! [`nodes`](super::nodes).
//!
//! Ported here (wave 4b, step K0-camera-b): the three lookups of a slot's
//! camera, view and pane ([`ViewSlots::camera`], [`ViewSlots::view`],
//! [`ViewSlots::pane`]: `func_800A93E4`, `func_800A93F8`, `func_800A940C`).
//! The rest of the unit (`func_800A8D70` and its neighbours) is ported by the
//! rest of that plan; `func_800A9420` (`view_is_shown`) waits for
//! `GfxWorld`'s pane lookup, which K0-D did not declare.
//!
//! Equivalence decisions:
//! - **\[G\]** The original indexes three arrays of eight entries by a slot
//!   without a bound. The port panics for a slot outside 0 to 7 ("view slot
//!   out of range", DEVIATIONS row V1, glitch candidate: the callers pass
//!   slots from 4c's loops).
//! - A camera is named by its slot ([`CameraRef`]), so `camera` answers the
//!   slot's own number when the slot holds a camera.

use crate::subsystems::camera::controller::Camera;
use crate::subsystems::camera::{CameraRef, VIEW_SLOT_COUNT};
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

impl ViewSlots {
    /// The slot's record.
    ///
    /// # Panics
    ///
    /// "view slot out of range" for a slot outside 0 to 7 (row V1).
    fn slot(&self, slot: usize) -> &ViewSlot {
        self.slots.get(slot).expect("view slot out of range")
    }

    /// F5 \[fixed\]. The camera of a slot, `None` when the slot has none.
    ///
    /// # Panics
    ///
    /// "view slot out of range" for a slot outside 0 to 7 (row V1).
    #[doc(alias = "func_800A93E4")]
    pub fn camera(&self, slot: usize) -> Option<CameraRef> {
        self.slot(slot).camera.as_ref()?;
        Some(CameraRef(slot as u8))
    }

    /// F6 \[fixed\]. The view of a slot, `None` when the slot has none.
    ///
    /// # Panics
    ///
    /// As [`ViewSlots::camera`].
    #[doc(alias = "func_800A93F8")]
    pub fn view(&self, slot: usize) -> Option<ViewHandle> {
        self.slot(slot).view
    }

    /// F7 \[fixed\]. The pane a slot is drawn in.
    ///
    /// # Panics
    ///
    /// As [`ViewSlots::camera`].
    #[doc(alias = "func_800A940C")]
    pub fn pane(&self, slot: usize) -> i32 {
        self.slot(slot).pane
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_answers_its_view_pane_and_camera() {
        let mut views = ViewSlots::default();
        views.slots[3].pane = 2;
        views.slots[3].view = Some(ViewHandle(0x1234));
        assert_eq!(views.pane(3), 2);
        assert_eq!(views.view(3), Some(ViewHandle(0x1234)));
        assert_eq!(views.camera(3), None);
        assert_eq!(views.view(4), None);
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn a_slot_beyond_the_eighth_panics() {
        ViewSlots::default().pane(VIEW_SLOT_COUNT);
    }
}
