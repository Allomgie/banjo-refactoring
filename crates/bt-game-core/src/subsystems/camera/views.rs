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
//! only calls the broadcast of `core2/1E82660.c`. Step `rest_camera_views_b`
//! ported the rest of the file: the slots' set-up and release
//! ([`init_views`], [`bind_slot`], [`show_slot_view`], [`release_slot`],
//! [`free_views`], [`add_pane`]), the frame's drivers ([`update_cameras`],
//! [`draw_camera_effects`], [`update_clip_planes`]), the lookups
//! ([`player_of_pane`], [`nearest_view_position`]) and the readers of the block
//! ([`ViewSlots::first_free_quadrant`] and the other methods of
//! [`ViewSlots`]). `func_800A95C4` (the defrag of the slots' cameras and
//! views) is dropped (D-20).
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
//! - **The original's names** call the pane a "viewport" (`viewport_count`,
//!   `viewport[]`); the port follows the plan (`pane_count`, `pane`).
//! - **`func_800A8D70`** is declared with two parameters and passes its first
//!   (the map) on to `_gcstatusDll_entrypoint_1`, which is declared without
//!   one (category D, K&R); the second is not read. The stored pane count is
//!   an `s16`: the player count wraps into it, and the loop that opens the
//!   panes reads the stored value.
//! - **A slot with a quadrant holds a view and a camera** (\[A\]): `bind_slot`
//!   stores the quadrant, the view and the camera together and `release_slot`
//!   clears them together. The original passes a NULL view on to the split
//!   screen and frees a NULL camera if a slot broke that; the port panics
//!   ("view slot without a view" and the controller's "camera without a
//!   controller"), since the lower crate takes a view, not a NULL.
//! - **`func_800A91F4`** takes the slot as `s32` and tests only `>= 0`; the
//!   port keeps the `i32` and the lookup's panic for a slot beyond the eighth
//!   (row V1).

use crate::actors::framework::world::{
    ActorWorld, EngineWorld, GfxWorld, GridWorld, ModelWorld, OcclusionWorld, PlayerWorld,
    ScreenEffectWorld, UnderwaterWorld,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::session::SessionWorld;
use crate::subsystems::camera::controller::{
    Camera, create_camera, draw_camera_effect, free_camera, start_camera, update_camera,
};
use crate::subsystems::camera::{CameraRef, CameraState, CameraWorld, VIEW_SLOT_COUNT, ViewWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::subsystems::progress::ProgressWorld;
use crate::world::manager::{ManagerWorld, MapId, MapOptions, WorldState};
use crate::world::scene::SceneWorld;
use crate::world::spatial::GeometryWorld;
use bt_core::math::vec3::{Vec3, distance_squared};
use bt_render::gfx::display_list::DisplayList;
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

impl ViewSlot {
    /// The quadrant the slot is bound to, `None` for the original's -1
    /// \[O4: the one test of the release\].
    ///
    /// # Panics
    ///
    /// "view slot quadrant out of range" for a negative quadrant other than -1
    /// (\[A\]: the original stores -1 or 0 to 3).
    pub fn bound_quadrant(&self) -> Option<usize> {
        (self.quadrant != -1)
            .then(|| usize::try_from(self.quadrant).expect("view slot quadrant out of range"))
    }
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

    /// The slot's record, to change.
    ///
    /// # Panics
    ///
    /// As [`ViewSlots::slot`](Self::slot): row V1.
    fn slot_mut(&mut self, slot: usize) -> &mut ViewSlot {
        self.slots.get_mut(slot).expect("view slot out of range")
    }

    /// The quadrant and the view of a slot that has a quadrant, `None` for a
    /// slot without one.
    ///
    /// # Panics
    ///
    /// "view slot out of range" for a slot beyond the eighth (row V1), "view
    /// slot without a view" for a slot with a quadrant and no view (\[A\]:
    /// `bind_slot` stores both, `release_slot` clears both).
    fn bound_view(&self, slot: usize) -> Option<(usize, ViewHandle)> {
        let slot = self.slot(slot);
        let quadrant = slot.bound_quadrant()?;
        Some((quadrant, slot.view.expect("view slot without a view")))
    }

    /// The count of the slots bound to a quadrant, to change.
    ///
    /// # Panics
    ///
    /// "view quadrant out of range" for a quadrant beyond the fourth (\[A\]:
    /// the callers pass -1 or 0 to 3, Q-4b3-6; the original would count in
    /// the bytes after the array).
    fn quadrant_uses_mut(&mut self, quadrant: usize) -> &mut u8 {
        self.quadrant_use
            .get_mut(quadrant)
            .expect("view quadrant out of range")
    }

    /// F1 \[fixed\]. The first quadrant no slot uses, `None` when all four are
    /// used (the original's -1). In quadrant order.
    #[doc(alias = "func_800A9010")]
    pub fn first_free_quadrant(&self) -> Option<usize> {
        self.quadrant_use.iter().position(|&uses| uses == 0)
    }

    /// F2 \[fixed\]. The free quadrants in ascending order \[O6: the original
    /// writes them into the caller's array and returns the count, which is the
    /// length here\]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A9670")]
    pub fn free_quadrants(&self) -> Vec<usize> {
        (0..QUADRANT_COUNT)
            .filter(|&quadrant| self.quadrant_use[quadrant] == 0)
            .collect()
    }

    /// F3 \[fixed\]. The first slot whose stored quadrant equals `quadrant`
    /// (-1 included), `None` when there is none (the original's -1). No caller
    /// in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A96F0")]
    pub fn slot_in_quadrant(&self, quadrant: i32) -> Option<usize> {
        self.slots
            .iter()
            .position(|slot| i32::from(slot.quadrant) == quadrant)
    }

    /// F4 \[fixed\]. The pane of the first slot whose stored quadrant equals
    /// `quadrant`, -1 when there is none \[O5: the result is the stored `i32` or
    /// -1, so it stays an integer\]. The original tests four slots per round,
    /// two rounds: the slots in order.
    #[doc(alias = "func_800A9768")]
    pub fn pane_of_quadrant(&self, quadrant: i32) -> i32 {
        self.slots
            .iter()
            .find(|slot| i32::from(slot.quadrant) == quadrant)
            .map_or(-1, |slot| slot.pane)
    }

    /// F8 \[fixed\]. The number of slots bound. No caller in the game (decomp
    /// `dd255b2`).
    #[doc(alias = "func_800A9460")]
    pub fn used(&self) -> i16 {
        self.used
    }

    /// F9 \[fixed\]. The number of panes added.
    #[doc(alias = "func_800A946C")]
    pub fn pane_count(&self) -> i32 {
        i32::from(self.pane_count)
    }

    /// F10 \[fixed\]. The panes that can still be added: four minus the count.
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800A965C")]
    pub fn panes_left(&self) -> i32 {
        4 - i32::from(self.pane_count)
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
        + LifecycleWorld
        + PartyWorld
        + OcclusionWorld
        + EngineWorld
        + SceneWorld
        + GeometryWorld
        + MovementWorld
        + UnderwaterWorld,
{
    // The camera is looked up again after each start (C1: a start calls out).
    for slot in 0..VIEW_SLOT_COUNT {
        if world.cameras().views.slots[slot].camera.is_some() {
            start_camera(world, CameraRef(slot as u8), entrance);
        }
    }
}

// =============================================================== set-up and release

/// F11 \[fixed\]. `CameraWorld::init_views` (4b F29): hands the map to the
/// session's status (`_gcstatusDll_entrypoint_1`), sets the pane count (the
/// players' number if the map's record allows a split screen, else 1; the
/// original stores it as an `s16`), opens that many panes, and clears every
/// slot's quadrant (-1), the quadrants' counts, every slot's view and pane (0)
/// and the used count. The slots' cameras are not touched. `entrance` is not
/// read \[D: the original declares it, the map passes through to the status
/// call, K&R\].
#[doc(alias = "func_800A8D70")]
pub fn init_views<W: CameraState + ManagerWorld + SessionWorld + GfxWorld>(
    world: &mut W,
    map: MapId,
    _entrance: i32,
) {
    world.set_status_map(map);
    let record = world.map_record(map);
    let panes = if world.record_has(record, MapOptions::SPLIT_SCREEN) {
        world.player_count()
    } else {
        1
    };
    // The original stores the count as an `s16` and the loop reads it back.
    world.cameras_mut().views.pane_count = panes as i16;
    let mut pane = 0;
    while pane < i32::from(world.cameras().views.pane_count) {
        world.open_pane(pane);
        pane += 1;
    }
    let views = &mut world.cameras_mut().views;
    for slot in &mut views.slots {
        slot.quadrant = -1;
    }
    views.quadrant_use = [0; QUADRANT_COUNT];
    for slot in &mut views.slots {
        slot.view = None;
    }
    for slot in &mut views.slots {
        slot.pane = 0;
    }
    views.used = 0;
}

/// F14 \[fixed\]. `CameraWorld::free_views`: releases the eight slots in
/// order ([`release_slot`]), then removes the panes from the last, counting the
/// pane count down (an `s16`: the loop ends at 0).
#[doc(alias = "func_800A8F68")]
pub fn free_views<W>(world: &mut W)
where
    W: CameraState
        + CameraWorld
        + PlayerWorld
        + StateMachineWorld
        + LifecycleWorld
        + AppearanceWorld
        + PartyWorld
        + ViewWorld
        + OcclusionWorld
        + GfxWorld,
{
    for slot in 0..VIEW_SLOT_COUNT as i32 {
        release_slot(world, slot);
    }
    while world.cameras().views.pane_count != 0 {
        let last = i32::from(world.cameras().views.pane_count) - 1;
        world.close_pane(last);
        let views = &mut world.cameras_mut().views;
        views.pane_count = views.pane_count.wrapping_sub(1);
    }
}

/// F15 \[fixed\]. Opens the pane numbered by the current pane count and
/// returns the count before the increment (the count wraps as an `s16`,
/// R-4.5).
#[doc(alias = "func_800A8FDC")]
pub fn add_pane<W: CameraState + GfxWorld>(world: &mut W) -> i32 {
    let count = world.cameras().views.pane_count;
    world.open_pane(i32::from(count));
    let views = &mut world.cameras_mut().views;
    let before = views.pane_count;
    views.pane_count = before.wrapping_add(1);
    i32::from(before)
}

/// F16 \[fixed\]. Binds a slot: the quadrant (`None`: the first free one), the
/// pane (`None`, the original's -1: the quadrant's number; then clamped below
/// the pane count).
/// Returns the quadrant, or `None` (the original's -1) when no quadrant is
/// free; a slot that has a view already returns its stored quadrant and changes
/// nothing. Counts the slot as used, stores its quadrant and counts it in the
/// quadrant, creates the view ([`ViewWorld::create_view`]), then the camera
/// ([`create_camera`], the slot's number is its player), stores the pane, and
/// binds the view to the pane when the slot is the quadrant's first user.
/// \[O5: `quadrant` and `pane` are `Option`; the callers pass -1 or 0 to 3,
/// literals or the party's slot loop, Q-4b3-6.\]
///
/// # Panics
///
/// "view slot out of range" for a slot beyond the eighth (row V1), "view
/// quadrant out of range" for a quadrant beyond the fourth (\[A\]).
#[doc(alias = "func_800A907C")]
pub fn bind_slot<W>(
    world: &mut W,
    slot: usize,
    quadrant: Option<usize>,
    pane: Option<i32>,
) -> Option<usize>
where
    W: CameraState
        + CameraWorld
        + ManagerWorld
        + ProgressWorld
        + PlayerWorld
        + StateMachineWorld
        + LifecycleWorld
        + AppearanceWorld
        + PartyWorld
        + ViewWorld
        + OcclusionWorld
        + GfxWorld,
{
    let quadrant = match quadrant {
        Some(quadrant) => quadrant,
        None => world.cameras().views.first_free_quadrant()?,
    };
    let views = &world.cameras().views;
    if views.slot(slot).view.is_some() {
        return views.slot(slot).bound_quadrant();
    }
    let count = i32::from(views.pane_count);
    let pane = pane.unwrap_or(quadrant as i32);
    let pane = if pane >= count { count - 1 } else { pane };
    let views = &mut world.cameras_mut().views;
    views.used = views.used.wrapping_add(1);
    views.slot_mut(slot).quadrant = quadrant as i16;
    let uses = views.quadrant_uses_mut(quadrant);
    *uses = uses.wrapping_add(1);
    let view = world.create_view();
    world.cameras_mut().views.slot_mut(slot).view = Some(view);
    create_camera(world, CameraRef(slot as u8), view, PlayerSlot(slot as i32));
    let views = &mut world.cameras_mut().views;
    views.slot_mut(slot).pane = pane;
    let first_user = views.quadrant_use[quadrant] == 1;
    if first_user {
        world.bind_pane_view(pane, view);
    }
    Some(quadrant)
}

/// F17 \[fixed\]. Binds the slot's view to the pane numbered by the slot's
/// quadrant (not by its pane: as the original) when the slot has a quadrant. A
/// negative slot does nothing \[O5: `i32` kept; the callers pass slots from the
/// party, Q-4b3-6\].
///
/// # Panics
///
/// "view slot out of range" for a slot beyond the eighth (row V1), "view slot
/// without a view" for a slot with a quadrant and no view (\[A\]: `bind_slot`
/// stores both).
#[doc(alias = "func_800A91A8")]
pub fn show_slot_view<W: CameraState + GfxWorld>(world: &mut W, slot: i32) {
    let Ok(index) = usize::try_from(slot) else {
        return;
    };
    let Some((quadrant, view)) = world.cameras().views.bound_view(index) else {
        return;
    };
    world.bind_pane_view(quadrant as i32, view);
}

/// F18 \[fixed\]. Releases a slot that has a quadrant: frees its camera
/// ([`free_camera`]), unbinds the quadrant's pane if the view is the one bound
/// there, frees the view, clears the slot's view, lowers the quadrant's count
/// (wraps as a `u8`), clears the quadrant (-1) and lowers the used count
/// (wraps as an `s16`). A negative slot or a slot without a quadrant does
/// nothing.
///
/// # Panics
///
/// "view slot out of range" for a slot beyond the eighth (row V1), "view slot
/// without a view" as [`show_slot_view`], "view quadrant out of range" as
/// [`bind_slot`], and as [`free_camera`].
#[doc(alias = "func_800A91F4")]
pub fn release_slot<W>(world: &mut W, slot: i32)
where
    W: CameraState
        + CameraWorld
        + PlayerWorld
        + StateMachineWorld
        + LifecycleWorld
        + AppearanceWorld
        + PartyWorld
        + ViewWorld
        + OcclusionWorld
        + GfxWorld,
{
    let Ok(index) = usize::try_from(slot) else {
        return;
    };
    let Some((quadrant, view)) = world.cameras().views.bound_view(index) else {
        return;
    };
    free_camera(world, CameraRef(index as u8));
    if world.pane_view(quadrant as i32) == Some(view) {
        world.unbind_pane_view(quadrant as i32);
    }
    world.free_view(view);
    let views = &mut world.cameras_mut().views;
    views.slot_mut(index).view = None;
    let uses = views.quadrant_uses_mut(quadrant);
    *uses = uses.wrapping_sub(1);
    views.slot_mut(index).quadrant = -1;
    views.used = views.used.wrapping_sub(1);
}

// ===================================================================== the frame

/// F12 \[fixed\]. `CameraWorld::update_cameras`: a frame of each slot's
/// camera, slots in order ([`update_camera`]).
#[doc(alias = "func_800A8E9C")]
pub fn update_cameras<W>(world: &mut W)
where
    W: CameraState
        + CameraWorld
        + ViewWorld
        + PlayerWorld
        + MovementWorld
        + PartyWorld
        + OcclusionWorld
        + EngineWorld
        + SceneWorld
        + GeometryWorld
        + UnderwaterWorld,
{
    // The camera is looked up again after each frame (C1: a frame calls out).
    for slot in 0..VIEW_SLOT_COUNT {
        if world.cameras().views.slots[slot].camera.is_some() {
            update_camera(world, CameraRef(slot as u8));
        }
    }
}

/// F13 \[fixed\]. `CameraWorld::draw_camera_effects`: the underwater draw
/// ([`draw_camera_effect`]) of every camera whose slot is drawn in `pane`, slots
/// in order. \[O5: `pane` is any `i32`, the scene's pane loop.\]
#[doc(alias = "func_800A8EF0")]
pub fn draw_camera_effects<W: CameraState + GfxWorld + UnderwaterWorld>(
    world: &mut W,
    list: &mut DisplayList,
    pane: i32,
) {
    for slot in 0..VIEW_SLOT_COUNT {
        let views = &world.cameras().views;
        if views.slots[slot].camera.is_some() && views.slots[slot].pane == pane {
            draw_camera_effect(world, list, CameraRef(slot as u8));
        }
    }
}

/// F21 \[fixed\]. `CameraWorld::update_clip_planes` (the frame driver's call):
/// the clip planes of every camera whose view is the one shown in its pane
/// ([`view_is_shown`]), slots in order
/// ([`update_clip_planes`](super::controller::update_clip_planes)).
#[doc(alias = "func_800A9378")]
pub fn update_clip_planes<W>(world: &mut W)
where
    W: CameraState
        + GfxWorld
        + ViewWorld
        + SceneWorld
        + CollisionWorld
        + PlayerWorld
        + PartyWorld
        + GridWorld
        + ActorWorld
        + ModelWorld
        + ScreenEffectWorld,
{
    for slot in 0..VIEW_SLOT_COUNT {
        if world.cameras().views.slots[slot].camera.is_some() && view_is_shown(world, slot) {
            super::controller::update_clip_planes(world, CameraRef(slot as u8));
        }
    }
}

// ==================================================================== the lookups

/// F23 \[fixed\]. The player in play whose slot is drawn in `pane`: the first
/// whose view is shown ([`view_is_shown`]), else the last that matches; `None`
/// (the original's -1) if none. Slots 0 to 7 in order; the player is asked
/// first (`PlayerWorld::is_present`), then the pane compared.
#[doc(alias = "func_800A9478")]
pub fn player_of_pane<W: CameraState + GfxWorld + PlayerWorld>(
    world: &mut W,
    pane: i32,
) -> Option<PlayerSlot> {
    let mut fallback = None;
    for slot in 0..VIEW_SLOT_COUNT {
        let player = PlayerSlot(slot as i32);
        if world.is_present(player) && world.cameras().views.slots[slot].pane == pane {
            if view_is_shown(world, slot) {
                return Some(player);
            }
            fallback = Some(player);
        }
    }
    fallback
}

/// F24 \[fixed\]. The position of the view nearest to `point`, `None` when no
/// slot has a view \[O6: the original copies it into the caller's vector only
/// when it finds one\]. Slots in order; a view replaces the best only when it
/// is strictly nearer (squared distance, the start is the largest `f32`). No
/// caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800A9514")]
pub fn nearest_view_position<W: CameraState + ViewWorld>(
    world: &mut W,
    point: &Vec3,
) -> Option<Vec3> {
    let mut nearest = Nearest::default();
    for slot in 0..VIEW_SLOT_COUNT {
        if let Some(view) = world.cameras().views.slots[slot].view {
            let position = world.view_position(view);
            nearest.offer(position, point);
        }
    }
    nearest.position
}

/// The best position so far of [`nearest_view_position`] and its squared
/// distance (the start is the largest `f32`).
struct Nearest {
    distance: f32,
    position: Option<Vec3>,
}

impl Default for Nearest {
    fn default() -> Self {
        Nearest {
            distance: f32::MAX,
            position: None,
        }
    }
}

impl Nearest {
    /// Keeps `position` when it is strictly nearer to `point` than the best.
    fn offer(&mut self, position: Vec3, point: &Vec3) {
        let distance = distance_squared(&position, point);
        if distance < self.distance {
            self.distance = distance;
            self.position = Some(position);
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
    /// `0x77` to the pane 2 only; it records the panes opened, closed and bound.
    #[derive(Default)]
    struct Screen {
        cameras: Cameras,
        opened: Vec<i32>,
        bound: Vec<(i32, ViewHandle)>,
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
        fn open_pane(&mut self, pane: i32) {
            self.opened.push(pane);
        }
        fn close_pane(&mut self, _pane: i32) {
            unreachable!("the views test closes no pane")
        }
        fn bind_pane_view(&mut self, pane: i32, view: ViewHandle) {
            self.bound.push((pane, view));
        }
        fn unbind_pane_view(&mut self, _pane: i32) {
            unreachable!("the views test unbinds no view")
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

    #[test]
    fn the_first_free_quadrant_is_the_first_unused_one() {
        let mut views = ViewSlots::default();
        assert_eq!(views.first_free_quadrant(), Some(0));
        assert_eq!(views.free_quadrants(), vec![0, 1, 2, 3]);
        views.quadrant_use = [1, 0, 3, 0];
        assert_eq!(views.first_free_quadrant(), Some(1));
        assert_eq!(views.free_quadrants(), vec![1, 3]);
        views.quadrant_use = [1, 2, 3, 4];
        assert_eq!(views.first_free_quadrant(), None);
        assert!(views.free_quadrants().is_empty());
    }

    #[test]
    fn a_quadrant_finds_the_first_slot_and_its_pane() {
        let mut views = ViewSlots::default();
        for (i, slot) in views.slots.iter_mut().enumerate() {
            slot.quadrant = -1;
            slot.pane = 10 + i as i32;
        }
        views.slots[2].quadrant = 3;
        views.slots[6].quadrant = 3;
        assert_eq!(views.slot_in_quadrant(3), Some(2));
        assert_eq!(views.pane_of_quadrant(3), 12);
        assert_eq!(views.slot_in_quadrant(0), None);
        assert_eq!(views.pane_of_quadrant(0), -1);
        // The unbound slots hold -1 and are found by it.
        assert_eq!(views.slot_in_quadrant(-1), Some(0));
        assert_eq!(views.pane_of_quadrant(-1), 10);
    }

    #[test]
    fn the_counts_are_read_as_they_are_stored() {
        let views = ViewSlots {
            used: -2,
            pane_count: 3,
            ..ViewSlots::default()
        };
        assert_eq!(views.used(), -2);
        assert_eq!(views.pane_count(), 3);
        assert_eq!(views.panes_left(), 1);
    }

    #[test]
    fn the_bound_quadrant_is_none_for_minus_one() {
        let slot = |quadrant| ViewSlot {
            quadrant,
            ..ViewSlot::default()
        };
        assert_eq!(slot(-1).bound_quadrant(), None);
        assert_eq!(slot(0).bound_quadrant(), Some(0));
        assert_eq!(slot(3).bound_quadrant(), Some(3));
    }

    #[test]
    #[should_panic(expected = "view slot quadrant out of range")]
    fn a_stored_quadrant_below_minus_one_panics() {
        let slot = ViewSlot {
            quadrant: -2,
            ..ViewSlot::default()
        };
        slot.bound_quadrant();
    }

    #[test]
    fn a_bound_slot_answers_its_quadrant_and_view() {
        let mut views = ViewSlots::default();
        views.slots[4].quadrant = 2;
        views.slots[4].view = Some(ViewHandle(0x55));
        views.slots[5].quadrant = -1;
        assert_eq!(views.bound_view(4), Some((2, ViewHandle(0x55))));
        assert_eq!(views.bound_view(5), None);
    }

    #[test]
    #[should_panic(expected = "view slot without a view")]
    fn a_slot_with_a_quadrant_and_no_view_panics() {
        let mut views = ViewSlots::default();
        views.slots[1].quadrant = 0;
        views.bound_view(1);
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn a_bound_view_beyond_the_eighth_slot_panics() {
        ViewSlots::default().bound_view(VIEW_SLOT_COUNT);
    }

    #[test]
    #[should_panic(expected = "view quadrant out of range")]
    fn a_quadrant_beyond_the_fourth_has_no_count() {
        ViewSlots::default().quadrant_uses_mut(4);
    }

    #[test]
    fn a_shown_view_binds_to_the_pane_of_its_quadrant() {
        let mut screen = Screen::default();
        let slots = &mut screen.cameras.views.slots;
        slots[3].quadrant = 1;
        slots[3].pane = 2;
        slots[3].view = Some(ViewHandle(0x31));
        slots[5].quadrant = -1;
        slots[5].view = Some(ViewHandle(0x51));
        show_slot_view(&mut screen, 3);
        // A slot without a quadrant and a negative slot bind nothing.
        show_slot_view(&mut screen, 5);
        show_slot_view(&mut screen, -1);
        assert_eq!(screen.bound, vec![(1, ViewHandle(0x31))]);
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn showing_a_slot_beyond_the_eighth_panics() {
        show_slot_view(&mut Screen::default(), 8);
    }

    #[test]
    fn the_nearest_position_is_replaced_only_by_a_strictly_nearer_one() {
        let point = Vec3::new(0.0, 0.0, 0.0);
        let mut nearest = Nearest::default();
        nearest.offer(Vec3::new(3.0, 0.0, 0.0), &point);
        // The same distance on the other side does not replace it.
        nearest.offer(Vec3::new(-3.0, 0.0, 0.0), &point);
        assert_eq!(nearest.position, Some(Vec3::new(3.0, 0.0, 0.0)));
        nearest.offer(Vec3::new(0.0, 2.0, 0.0), &point);
        assert_eq!(nearest.position, Some(Vec3::new(0.0, 2.0, 0.0)));
        nearest.offer(Vec3::new(0.0, 0.0, 5.0), &point);
        assert_eq!(nearest.position, Some(Vec3::new(0.0, 2.0, 0.0)));
        assert_eq!(nearest.distance, 4.0);
    }

    #[test]
    #[should_panic(expected = "view slot out of range")]
    fn a_mutable_slot_beyond_the_eighth_panics() {
        ViewSlots::default().slot_mut(VIEW_SLOT_COUNT);
    }

    #[test]
    fn a_pane_is_opened_at_the_count_and_the_count_wraps() {
        let mut screen = Screen::default();
        screen.cameras.views.pane_count = 2;
        assert_eq!(add_pane(&mut screen), 2);
        assert_eq!(screen.cameras.views.pane_count, 3);
        screen.cameras.views.pane_count = i16::MAX;
        assert_eq!(add_pane(&mut screen), i32::from(i16::MAX));
        assert_eq!(screen.cameras.views.pane_count, i16::MIN);
        assert_eq!(screen.opened, vec![2, i32::from(i16::MAX)]);
    }
}
