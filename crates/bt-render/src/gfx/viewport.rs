//! The viewport pool: the viewports the RSP is given, and the handles the
//! game holds them by.
//!
//! Ported from the end of `core1/1E2C940.c` (decomp `dd255b2`): the nine
//! functions of that file the mapping gives to this module. The rest of the
//! file is the video side of the frame loop (`bt_platform`) and two
//! functions of `bt_render::camera`.
//!
//! # What the original does
//!
//! A viewport (libultra's `Vp`) is the scale and translation that turn
//! clip coordinates into screen coordinates. The RSP reads it from memory
//! when the viewport command runs, which is after the game has built the
//! frame, so a viewport that a list points to must not change any more.
//! The original therefore keeps 32 *slots* of viewports and never rewrites
//! one in use: to change a viewport it marks the old slot for release,
//! takes a free one and writes the new values there. The marks are cleared
//! at the end of the frame, when the old slots are free again.
//!
//! The game does not hold slots but *handles*, of which there are eight: a
//! handle has its current slot and the rectangle of the screen it stands
//! for. The split screen ([`split_screen`](super::split_screen)) has one
//! per view.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800157EC` | [`ViewportPool::set_viewport`] |
//! | `func_80015828` | [`ViewportPool::take_slot`] |
//! | `func_80015860` | [`ViewportPool::release_slot`] |
//! | `func_80015878` | [`ViewportPool::clear_released_slots`] |
//! | `func_800158E4` | [`ViewportPool::free_handle`] |
//! | `func_8001592C` | [`ViewportPool::create_handle`] |
//! | `func_80015A70` | [`ViewportPool::set_handle_transform`] |
//! | `func_80015B34` | [`ViewportPool::move_handle`] |
//! | `func_80015CC0` | [`ViewportPool::handle_rect`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_80079710` (8 bytes) | [`ViewportPool::handles_in_use`] |
//! | `D_80079718` (8 handles of 12 bytes) | [`ViewportPool::handles`] |
//! | `D_80079778` (32 `s16`) | [`ViewportPool::slots`] |
//! | `D_800797B8` (32 `Vp`) | [`ViewportPool::viewports`] |
//! | `D_8003F5E0` | dropped, see below |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **Handles.** The original passes a handle as a pointer into
//!   `D_80079718` and finds its number by dividing the distance from the
//!   table's start by 12. The port passes the number, a [`HandleId`].
//! - **The address of a viewport** in a command is the slot
//!   ([`Address::Viewport`]); the original writes the physical address of
//!   the slot's `Vp`.
//! - **A full pool.** `func_80015828` looks for a free slot and takes the
//!   33rd if there is none: it writes its "in use" mark over the first
//!   viewport and the callers then write a viewport past the array.
//!   `func_8001592C` does the same with a ninth handle, which lies over the
//!   slot marks. The port panics in both cases (docs/DEVIATIONS.md §1).
//!   The game has five views and one slot change per view and frame at
//!   most, so neither is reached.
//! - **The slot marks** are 0 (free), -1 (in use) and 1 (released) in the
//!   original, an `s16` each, and the clearing at the end of the frame
//!   frees every positive mark. No other value is ever stored, so the port
//!   has the enum [`ViewportSlotState`].
//! - **`D_8003F5E0`**, an `s16` that starts as -1 and to which
//!   `func_80015878` stores -1, is read by nothing in the game (decomp
//!   `dd255b2`). The port has no such field.
//! - **The cache.** The original writes the data cache back after it has
//!   written a viewport (`osWritebackDCache`), so that the RSP sees it. The
//!   port has no cache.
//! - **Conversions.** The translation of a viewport is computed in floats
//!   and truncated; where the console stops in that conversion the port
//!   panics (R-4.5b). The callers pass rectangles of the screen, which are
//!   far from it; [`ViewportPool::move_handle`] clamps to the screen first
//!   and cannot stop. A stored value keeps its low 16 bits.
//! - **The order of the stores.** IDO has moved the conversions of
//!   `func_8001592C` and `func_80015A70` between the stores of the
//!   viewport's halfwords, so a console that stops has written some of
//!   them. The port converts first and writes the viewport whole: a stopped
//!   game does not go on, and the oracle's adapter rebuilds the console's
//!   residue for its comparison (`port_tests::render_gfx_screen`).
//! - **Slots** are a [`ViewportSlot`], 0 to 31, in the pool and in
//!   [`Address::Viewport`]; the original's are `s32`.
//! - **`func_80015A70`** takes a pointer to the slot number, which is the
//!   first field of a handle; the port takes the handle.
//! - **`func_80015CC0`** is declared to return an `int` and returns
//!   nothing; it fills four `s32`. The port returns the rectangle.
//!
//! # Functions without a caller
//!
//! [`ViewportPool::set_handle_transform`] (`func_80015A70`).

use bt_core::math::float::truncate_to_i32;

use super::display_list::{Address, Command, DisplayList};
use super::frame::{LayoutRect, ScreenRect};
use super::screen::{SCREEN_HEIGHT, SCREEN_WIDTH};

/// The number of viewport slots.
pub const SLOT_COUNT: usize = 32;
/// The number of viewport handles.
pub const HANDLE_COUNT: usize = 8;

/// The scale and translation of the depth of every viewport of the game:
/// half the RSP's depth range (`G_MAXZ / 2`).
const DEPTH_HALF_RANGE: i16 = 0x1FF;

/// A length in pixels as quarter pixels, truncated.
///
/// # Panics
///
/// Where the console stops the game in the conversion: if the result does
/// not fit an `i32` (R-4.5b).
fn quarter_pixels(pixels: f32) -> i32 {
    truncate_to_i32(pixels * 4.0)
}

/// A viewport as the RSP reads it (libultra's `Vp`, catalogue entry
/// `RspViewport`): x, y and depth are scaled and then translated. x and y are
/// in quarter pixels; the fourth element of each is padding and 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RspViewport {
    /// The scale: half the width and half the height in quarter pixels,
    /// and half the depth range.
    pub scale: [i16; 4],
    /// The translation: the centre in quarter pixels, and half the depth
    /// range.
    pub translate: [i16; 4],
}

impl RspViewport {
    /// The viewport with this scale and translation of x and y, and the
    /// game's depth range.
    const fn new(scale_x: i16, scale_y: i16, translate_x: i16, translate_y: i16) -> RspViewport {
        RspViewport {
            scale: [scale_x, scale_y, DEPTH_HALF_RANGE, 0],
            translate: [translate_x, translate_y, DEPTH_HALF_RANGE, 0],
        }
    }
}

/// The state of a viewport slot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ViewportSlotState {
    /// Free to be taken.
    #[default]
    Free,
    /// The viewport of a handle.
    InUse,
    /// Given up by its handle in this frame; lists of the frame may still
    /// point to it. Free again once the frame has ended.
    Released,
}

/// A viewport handle (catalogue entry `ViewportHandle`): the slot of its
/// viewport and the rectangle of the screen it was made for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewportHandle {
    /// The slot that holds the handle's viewport.
    pub slot: ViewportSlot,
    /// The rectangle of the screen.
    pub rect: ScreenRect,
}

/// The number of a viewport handle, 0 to 7.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HandleId(u8);

impl HandleId {
    /// The handle with this number.
    ///
    /// # Panics
    ///
    /// If `number` is 8 or more.
    pub const fn new(number: usize) -> HandleId {
        assert!(number < HANDLE_COUNT, "the pool has 8 handles");
        HandleId(number as u8)
    }

    /// The handle's number, 0 to 7.
    pub const fn number(self) -> usize {
        self.0 as usize
    }
}

/// The number of a viewport slot, 0 to 31.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ViewportSlot(u8);

impl ViewportSlot {
    /// The slot with this number.
    ///
    /// # Panics
    ///
    /// If `number` is 32 or more.
    pub const fn new(number: usize) -> ViewportSlot {
        assert!(number < SLOT_COUNT, "the pool has 32 slots");
        ViewportSlot(number as u8)
    }

    /// The slot's number, 0 to 31.
    pub const fn number(self) -> usize {
        self.0 as usize
    }
}

/// The viewport pool (catalogue entry `ViewportPool`). It starts zeroed, as
/// the original's memory does: every handle and every slot free.
#[doc(alias = "D_80079710")]
#[doc(alias = "D_80079718")]
#[doc(alias = "D_80079778")]
#[doc(alias = "D_800797B8")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewportPool {
    /// Which handles are in use.
    pub handles_in_use: [bool; HANDLE_COUNT],
    /// The handles.
    pub handles: [ViewportHandle; HANDLE_COUNT],
    /// The state of each slot.
    pub slots: [ViewportSlotState; SLOT_COUNT],
    /// The viewport of each slot.
    pub viewports: [RspViewport; SLOT_COUNT],
}

impl Default for ViewportPool {
    fn default() -> ViewportPool {
        ViewportPool::new()
    }
}

impl ViewportPool {
    /// The pool before anything was created: zeroed.
    pub const fn new() -> ViewportPool {
        let handle = ViewportHandle {
            slot: ViewportSlot(0),
            rect: ScreenRect {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
        };
        let viewport = RspViewport {
            scale: [0; 4],
            translate: [0; 4],
        };
        ViewportPool {
            handles_in_use: [false; HANDLE_COUNT],
            handles: [handle; HANDLE_COUNT],
            slots: [ViewportSlotState::Free; SLOT_COUNT],
            viewports: [viewport; SLOT_COUNT],
        }
    }

    /// Writes the command that makes the handle's viewport the current
    /// one.
    #[doc(alias = "func_800157EC")]
    pub fn set_viewport(&self, list: &mut DisplayList, handle: HandleId) {
        let slot = self.handles[handle.number()].slot;
        list.push(Command::SetViewport(Address::Viewport { slot }));
    }

    /// Takes the first free slot and returns it.
    ///
    /// # Panics
    ///
    /// If no slot is free. The original then takes the place after the
    /// last slot, which is the first viewport.
    #[doc(alias = "func_80015828")]
    pub fn take_slot(&mut self) -> ViewportSlot {
        let slot = self
            .slots
            .iter()
            .position(|state| *state == ViewportSlotState::Free)
            .expect("no viewport slot is free");
        self.slots[slot] = ViewportSlotState::InUse;
        ViewportSlot::new(slot)
    }

    /// Marks a slot as released: it is free again after
    /// [`clear_released_slots`](Self::clear_released_slots).
    #[doc(alias = "func_80015860")]
    pub fn release_slot(&mut self, slot: ViewportSlot) {
        self.slots[slot.number()] = ViewportSlotState::Released;
    }

    /// Releases the handle's slot and gives the handle the first free one,
    /// which it returns.
    fn replace_slot(&mut self, handle: HandleId) -> ViewportSlot {
        self.release_slot(self.handles[handle.number()].slot);
        let slot = self.take_slot();
        self.handles[handle.number()].slot = slot;
        slot
    }

    /// Frees the slots that were released, at the end of a frame.
    #[doc(alias = "func_80015878")]
    pub fn clear_released_slots(&mut self) {
        for state in &mut self.slots {
            if *state == ViewportSlotState::Released {
                *state = ViewportSlotState::Free;
            }
        }
    }

    /// Gives a handle up: releases its slot and frees the handle.
    #[doc(alias = "func_800158E4")]
    pub fn free_handle(&mut self, handle: HandleId) {
        self.release_slot(self.handles[handle.number()].slot);
        self.handles_in_use[handle.number()] = false;
    }

    /// Creates a handle for a rectangle of the screen, with a viewport that
    /// maps onto it, and returns it. The rectangle is stored as its low 16
    /// bits.
    ///
    /// # Panics
    ///
    /// If all eight handles are in use or no slot is free; and where the
    /// console stops the game, if four times the centre of the rectangle
    /// does not fit an `i32`. The handle and its slot are taken by then,
    /// and the viewport is not written.
    #[doc(alias = "func_8001592C")]
    pub fn create_handle(&mut self, rect: LayoutRect) -> HandleId {
        let number = self
            .handles_in_use
            .iter()
            .position(|in_use| !in_use)
            .expect("no viewport handle is free");
        self.handles_in_use[number] = true;
        let slot = self.take_slot();
        self.handles[number] = ViewportHandle {
            slot,
            rect: rect.truncated(),
        };
        let translate_x = quarter_pixels(rect.x as f32 + rect.width as f32 * 0.5);
        let translate_y = quarter_pixels(rect.y as f32 + rect.height as f32 * 0.5);
        self.viewports[slot.number()] = RspViewport::new(
            rect.width.wrapping_mul(2) as i16,
            rect.height.wrapping_mul(2) as i16,
            translate_x as i16,
            translate_y as i16,
        );
        HandleId::new(number)
    }

    /// Gives the handle a new viewport with this scale and translation of
    /// x and y in pixels: releases its slot and takes a new one. The
    /// handle's rectangle stays as it is.
    ///
    /// No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If no slot is free; and where the console stops the game, if four
    /// times a value does not fit an `i32`. The new slot is taken by then,
    /// and the viewport is not written.
    #[doc(alias = "func_80015A70")]
    pub fn set_handle_transform(
        &mut self,
        handle: HandleId,
        scale_x: f32,
        scale_y: f32,
        translate_x: f32,
        translate_y: f32,
    ) {
        let slot = self.replace_slot(handle);
        let [scale_x, scale_y, translate_x, translate_y] =
            [scale_x, scale_y, translate_x, translate_y].map(quarter_pixels);
        self.viewports[slot.number()] = RspViewport::new(
            scale_x as i16,
            scale_y as i16,
            translate_x as i16,
            translate_y as i16,
        );
    }

    /// Moves the handle to another rectangle, clamped to the screen:
    /// releases its slot and takes a new one with the viewport of the
    /// clamped rectangle. Both corners are clamped, so a rectangle that
    /// leaves the screen shrinks.
    ///
    /// # Panics
    ///
    /// If no slot is free.
    #[doc(alias = "func_80015B34")]
    pub fn move_handle(&mut self, handle: HandleId, rect: LayoutRect) {
        let slot = self.replace_slot(handle);

        let right = rect.x.wrapping_add(rect.width).clamp(0, SCREEN_WIDTH);
        let bottom = rect.y.wrapping_add(rect.height).clamp(0, SCREEN_HEIGHT);
        let x = rect.x.clamp(0, SCREEN_WIDTH);
        let y = rect.y.clamp(0, SCREEN_HEIGHT);
        let width = right - x;
        let height = bottom - y;
        let center_x = x as f32 + width as f32 * 0.5;
        let center_y = y as f32 + height as f32 * 0.5;

        self.handles[handle.number()].rect = LayoutRect::new(x, y, width, height).truncated();
        // The clamped values are within the screen: nothing wraps and the
        // conversions cannot stop.
        let translate_x = quarter_pixels(center_x);
        let translate_y = quarter_pixels(center_y);
        self.viewports[slot.number()] = RspViewport::new(
            (width * 2) as i16,
            (height * 2) as i16,
            translate_x as i16,
            translate_y as i16,
        );
    }

    /// The rectangle of the screen the handle stands for.
    #[doc(alias = "func_80015CC0")]
    pub fn handle_rect(&self, handle: HandleId) -> ScreenRect {
        self.handles[handle.number()].rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_gets_the_first_free_handle_and_slot() {
        let mut pool = ViewportPool::new();
        pool.handles_in_use[0] = true;
        pool.slots[0] = ViewportSlotState::InUse;
        pool.slots[1] = ViewportSlotState::Released;
        let handle = pool.create_handle(LayoutRect::new(8, 16, 100, 50));
        assert_eq!(handle.number(), 1);
        assert!(pool.handles_in_use[1]);
        assert_eq!(pool.handles[1].slot, ViewportSlot::new(2));
        assert_eq!(pool.slots[2], ViewportSlotState::InUse);
        assert_eq!(
            pool.handle_rect(handle),
            ScreenRect {
                x: 8,
                y: 16,
                width: 100,
                height: 50
            }
        );
        // Half the size and the centre, in quarter pixels.
        assert_eq!(
            pool.viewports[2],
            RspViewport {
                scale: [200, 100, 0x1FF, 0],
                translate: [232, 164, 0x1FF, 0],
            }
        );
    }

    #[test]
    fn the_full_screen_viewport() {
        let mut pool = ViewportPool::new();
        let handle = pool.create_handle(LayoutRect::new(0, 0, 304, 228));
        assert_eq!(
            pool.viewports[pool.handles[handle.number()].slot.number()],
            RspViewport::new(608, 456, 608, 456)
        );
    }

    #[test]
    fn a_moved_handle_takes_a_new_slot_and_frees_the_old_one_after_the_frame() {
        let mut pool = ViewportPool::new();
        let handle = pool.create_handle(LayoutRect::new(0, 0, 304, 228));
        pool.move_handle(handle, LayoutRect::new(10, 20, 100, 60));
        assert_eq!(pool.handles[0].slot, ViewportSlot::new(1));
        assert_eq!(pool.slots[0], ViewportSlotState::Released);
        assert_eq!(pool.slots[1], ViewportSlotState::InUse);
        assert_eq!(pool.viewports[1], RspViewport::new(200, 120, 240, 200));
        // The old viewport is still there for the lists of the frame.
        assert_eq!(pool.viewports[0], RspViewport::new(608, 456, 608, 456));
        pool.clear_released_slots();
        assert_eq!(pool.slots[0], ViewportSlotState::Free);
        assert_eq!(pool.slots[1], ViewportSlotState::InUse);
        // The next change takes the freed slot again.
        pool.move_handle(handle, LayoutRect::new(0, 0, 2, 2));
        assert_eq!(pool.handles[0].slot, ViewportSlot::new(0));
    }

    #[test]
    fn a_moved_rectangle_is_clamped_to_the_screen_at_both_corners() {
        let mut pool = ViewportPool::new();
        let handle = pool.create_handle(LayoutRect::new(0, 0, 1, 1));
        let mut moved = |x, y, width, height| {
            pool.move_handle(handle, LayoutRect::new(x, y, width, height));
            pool.clear_released_slots();
            let rect = pool.handle_rect(handle);
            [rect.x, rect.y, rect.width, rect.height]
        };
        assert_eq!(moved(0, 0, 304, 228), [0, 0, 304, 228]);
        assert_eq!(moved(-10, -20, 100, 100), [0, 0, 90, 80]);
        assert_eq!(moved(300, 220, 100, 100), [300, 220, 4, 8]);
        assert_eq!(moved(305, 229, 10, 10), [304, 228, 0, 0]);
        assert_eq!(moved(-50, -50, 10, 10), [0, 0, 0, 0]);
        // A negative size puts the far corner before the near one.
        assert_eq!(moved(100, 100, -30, -40), [100, 100, -30, -40]);
        // The far corner wraps in 32 bits before it is clamped.
        assert_eq!(moved(i32::MAX, 0, 1, 1), [304, 0, -304, 1]);
    }

    #[test]
    fn a_transform_replaces_the_viewport_but_not_the_rectangle() {
        let mut pool = ViewportPool::new();
        let handle = pool.create_handle(LayoutRect::new(1, 2, 3, 4));
        pool.set_handle_transform(handle, 10.5, 20.25, -3.0, 70000.0);
        assert_eq!(pool.handles[0].slot, ViewportSlot::new(1));
        assert_eq!(pool.slots[0], ViewportSlotState::Released);
        // 70000 * 4 keeps its low 16 bits.
        assert_eq!(
            pool.viewports[1],
            RspViewport::new(42, 81, -12, (280_000_i32 & 0xFFFF) as i16)
        );
        assert_eq!(pool.handle_rect(handle).width, 3);
    }

    #[test]
    fn a_freed_handle_releases_its_slot() {
        let mut pool = ViewportPool::new();
        let first = pool.create_handle(LayoutRect::new(0, 0, 1, 1));
        let second = pool.create_handle(LayoutRect::new(0, 0, 2, 2));
        pool.free_handle(first);
        assert_eq!(pool.handles_in_use[..2], [false, true]);
        assert_eq!(
            pool.slots[..2],
            [ViewportSlotState::Released, ViewportSlotState::InUse]
        );
        // The freed handle is the next one handed out, with a new slot.
        let third = pool.create_handle(LayoutRect::new(0, 0, 3, 3));
        assert_eq!(third, first);
        assert_eq!(pool.handles[0].slot, ViewportSlot::new(2));
        assert_eq!(pool.handles[second.number()].slot, ViewportSlot::new(1));
    }

    #[test]
    fn the_viewport_command_points_to_the_slot_of_the_handle() {
        let mut pool = ViewportPool::new();
        let handle = pool.create_handle(LayoutRect::new(0, 0, 304, 228));
        pool.move_handle(handle, LayoutRect::new(0, 0, 100, 100));
        let mut list = DisplayList::new();
        pool.set_viewport(&mut list, handle);
        assert_eq!(
            list.commands(),
            [Command::SetViewport(Address::Viewport {
                slot: ViewportSlot::new(1)
            })]
        );
    }

    #[test]
    #[should_panic(expected = "no viewport slot is free")]
    fn a_full_pool_stops() {
        let mut pool = ViewportPool::new();
        pool.slots = [ViewportSlotState::InUse; SLOT_COUNT];
        pool.take_slot();
    }

    #[test]
    #[should_panic(expected = "no viewport handle is free")]
    fn a_ninth_handle_stops() {
        let mut pool = ViewportPool::new();
        pool.handles_in_use = [true; HANDLE_COUNT];
        pool.create_handle(LayoutRect::new(0, 0, 1, 1));
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_centre_past_the_i32_range_stops() {
        let mut pool = ViewportPool::new();
        pool.create_handle(LayoutRect::new(i32::MAX, 0, 0, 0));
    }
}
