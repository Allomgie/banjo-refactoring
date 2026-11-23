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
//! Step K0-D-b (unit `k0d_b`) declared `GfxWorld::pane_view` and ported
//! [`view_is_shown`] (`func_800A9420`). Step `rest_camera_views_a` ported the
//! two broadcasts [`world_state_changed`] (`func_800A92A8`, `func_800A5104`) and
//! [`start_cameras`] (`func_800A9318`, `func_800A5124`): each is one function
//! with two names (PORTING_GUIDE 6.7), because the facade in `core2/1E7E9A0.c`
//! only calls the broadcast of `core2/1E82660.c`. The rest of the unit
//! (`func_800A8D70` and its neighbours) is ported by the rest of that plan.
//!
//! Equivalence decisions:
//! - **\[G\]** The original indexes three arrays of eight entries by a slot
//!   without a bound. The port panics for a slot outside 0 to 7 ("view slot
//!   out of range", DEVIATIONS row V1, glitch candidate: the callers pass
//!   slots from 4c's loops).
//! - **A slot without a view** shows when its pane has none either: the
//!   original compares the two words, and NULL equals NULL ([`view_is_shown`]
//!   compares the two `Option`s).
//! - A camera is named by its slot ([`CameraRef`]), so `camera` answers the
//!   slot's own number when the slot holds a camera.

use crate::actors::framework::world::{
    EngineWorld, GfxWorld, OcclusionWorld, PlayerWorld, UnderwaterWorld,
};
use crate::subsystems::camera::controller::{Camera, start_camera};
use crate::subsystems::camera::{CameraRef, CameraState, CameraWorld, VIEW_SLOT_COUNT, ViewWorld};
use crate::world::manager::WorldState;
use crate::world::scene::SceneWorld;
use crate::world::spatial::GeometryWorld;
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

/// F22 \[fixed\]. Whether a slot's view is the one bound to its pane: the
/// slot's view equals what the split screen holds for the slot's pane.
///
/// # Panics
///
/// "view slot out of range" for a slot outside 0 to 7 (row V1).
#[doc(alias = "func_800A9420")]
pub fn view_is_shown<W: CameraState + GfxWorld>(world: &mut W, slot: usize) -> bool {
    let views = &world.cameras().views;
    let (view, pane) = (views.view(slot), views.pane(slot));
    view == world.pane_view(pane)
}

/// F19 \[fixed\]. `CameraWorld::world_state_changed` (the world's lifecycle
/// calls it when the world's state changes): every camera runs while the world
/// plays ([`Camera::set_runs`]), slots in order. \[D: declared without
/// parameters; the caller's two arguments pass through in `$a0`, `$a1`; the
/// first is not read.\] `func_800A5104` (the facade in `core2/1E7E9A0.c`) is the
/// same call \[merged, PORTING_GUIDE 6.7\].
#[doc(alias = "func_800A92A8")]
#[doc(alias = "func_800A5104")]
pub fn world_state_changed<W: CameraState>(world: &mut W, _previous: WorldState, next: WorldState) {
    for slot in &mut world.cameras_mut().views.slots {
        if let Some(camera) = slot.camera.as_deref_mut() {
            camera.set_runs(next);
        }
    }
}

/// F20 \[fixed\]. `CameraWorld::start_cameras` (the map's load): each camera
/// applies its queued request or its start placement for the entrance
/// ([`start_camera`]), slots in order \[D: the argument passes through\].
/// `func_800A5124` (the facade in `core2/1E7E9A0.c`) is the same call \[merged,
/// PORTING_GUIDE 6.7\].
///
/// # Panics
///
/// As [`start_camera`].
#[doc(alias = "func_800A9318")]
#[doc(alias = "func_800A5124")]
pub fn start_cameras<W>(world: &mut W, entrance: i32)
where
    W: CameraState
        + CameraWorld
        + ViewWorld
        + PlayerWorld
        + OcclusionWorld
        + EngineWorld
        + SceneWorld
        + GeometryWorld
        + UnderwaterWorld,
{
    // The camera is looked up again after each start (C1: a start calls out).
    for slot in 0..VIEW_SLOT_COUNT {
        if world.cameras().views.slots[slot].camera.is_some() {
            start_camera(world, CameraRef(slot as u8), entrance);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::camera::Cameras;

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

    /// A world with the camera state and a split screen that binds the view
    /// `0x77` to the pane 2 only.
    #[derive(Default)]
    struct Screen {
        cameras: Cameras,
    }

    impl CameraState for Screen {
        fn cameras(&self) -> &Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.cameras
        }
    }

    impl GfxWorld for Screen {
        fn matrix_cursor(&mut self) -> bt_render::camera::current::MatrixSlot {
            unreachable!("the views test draws nothing")
        }
        fn pane_view(&mut self, pane: i32) -> Option<ViewHandle> {
            (pane == 2).then_some(ViewHandle(0x77))
        }
    }

    fn camera() -> Camera {
        use crate::actors::player::PlayerSlot;
        use crate::subsystems::camera::clip_planes::ClipPlanes;
        use crate::subsystems::camera::controller::{CameraRequest, ControllerMode};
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

    #[test]
    fn the_cameras_of_all_slots_follow_the_worlds_state() {
        let mut screen = Screen::default();
        for slot in [0, 3, 7] {
            screen.cameras.views.slots[slot].camera = Some(Box::new(camera()));
        }
        // The first state is not read.
        world_state_changed(&mut screen, WorldState::LOADING, WorldState::PLAYING);
        for (slot, held) in screen.cameras.views.slots.iter().enumerate() {
            match &held.camera {
                Some(camera) => assert!(camera.runs, "slot {slot}"),
                None => assert!([1, 2, 4, 5, 6].contains(&slot)),
            }
        }
        world_state_changed(&mut screen, WorldState::PLAYING, WorldState::HELD);
        assert!(
            screen
                .cameras
                .views
                .slots
                .iter()
                .flat_map(|slot| slot.camera.as_deref())
                .all(|camera| !camera.runs)
        );
    }

    #[test]
    fn a_view_is_shown_when_it_is_the_one_of_its_pane() {
        let mut screen = Screen::default();
        let slots = &mut screen.cameras.views.slots;
        slots[1].pane = 2;
        slots[1].view = Some(ViewHandle(0x77));
        slots[2].pane = 2;
        slots[2].view = Some(ViewHandle(0x78));
        slots[3].pane = 1;
        slots[3].view = None;
        slots[4].pane = 2;
        slots[4].view = None;
        assert!(view_is_shown(&mut screen, 1));
        assert!(!view_is_shown(&mut screen, 2));
        // No view in a pane without one: both words are NULL.
        assert!(view_is_shown(&mut screen, 3));
        assert!(!view_is_shown(&mut screen, 4));
    }
}
