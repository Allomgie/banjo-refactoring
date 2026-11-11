//! The queue of screen flashes: full-screen colour tints that other code
//! asks for and the world's draw pass draws once.
//!
//! Ported from `overlays/su/fade.c` (decomp `dd255b2`), the three
//! entrypoints of the overlay `sufade`.
//!
//! # What the original does
//!
//! A caller (the jiggy temple, the master jiggy) pushes a request: a colour
//! and an alpha. The world's draw pass draws every queued request over the
//! active scissor with the tint of [`super::tint`] and then empties the
//! queue; unloading the world frees it. The queue is a vector of four-byte
//! entries (`D_80127EF4`) that is created by the first push.
//!
//! | Original | Rust |
//! |---|---|
//! | `sufade_entrypoint_0` | [`ScreenFlashQueue::push`] |
//! | `sufade_entrypoint_1` | [`ScreenFlashQueue::draw_and_clear`] |
//! | `sufade_entrypoint_2` | [`ScreenFlashQueue::free`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **The vector is a `Vec`.** `core2/vector.c` is replaced as a whole by
//!   the standard library (`bt_core::collections`). The original's vector
//!   grows by five entries when full and has no other bound, so the queue
//!   has no fixed capacity to keep: a request is never dropped.
//! - **The queue before the first push** is `None`, as the pointer is NULL.
//!   [`ScreenFlashQueue::draw_and_clear`] on it panics: the original reads
//!   through the NULL pointer (category G, see the report).
//! - **Entries.** The colour is three `s32` in the original, of which the
//!   entry keeps the low bytes; the alpha likewise. The draw passes the
//!   bytes on as `s32` through the overlay's static array
//!   (`B_80800160_sufade`), which is a temporary here.
//! - **`sufade_entrypoint_2`** has no `return` (a K&R artefact, category D)
//!   and its caller ignores the value; the port returns nothing.

use crate::gfx::display_list::DisplayList;
use crate::gfx::frame::FrameState;

use super::fog::FogState;
use super::tint::tint_active_scissor;

/// One queued flash (four bytes in the original).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenFlash {
    /// Red.
    pub red: u8,
    /// Green.
    pub green: u8,
    /// Blue.
    pub blue: u8,
    /// Alpha.
    pub alpha: u8,
}

/// The flashes of the frame (`D_80127EF4`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScreenFlashQueue {
    /// `None` until the first flash is pushed.
    flashes: Option<Vec<ScreenFlash>>,
}

impl ScreenFlashQueue {
    /// A queue that has not been created: a NULL vector.
    pub const fn new() -> ScreenFlashQueue {
        ScreenFlashQueue { flashes: None }
    }

    /// A queue that exists and holds no flash: what a drawn queue is.
    pub const fn created() -> ScreenFlashQueue {
        ScreenFlashQueue {
            flashes: Some(Vec::new()),
        }
    }

    /// The queued flashes; `None` before the first push.
    pub fn flashes(&self) -> Option<&[ScreenFlash]> {
        self.flashes.as_deref()
    }

    /// Queues a flash; the first push creates the queue.
    #[doc(alias = "sufade_entrypoint_0")]
    pub fn push(&mut self, alpha: i32, color: [i32; 3]) {
        self.flashes.get_or_insert_with(Vec::new).push(ScreenFlash {
            red: color[0] as u8,
            green: color[1] as u8,
            blue: color[2] as u8,
            alpha: alpha as u8,
        });
    }

    /// Draws every flash over the active scissor, in the order they were
    /// queued, and empties the queue (it keeps its room).
    ///
    /// # Panics
    ///
    /// If the queue was never created: the original reads through NULL.
    #[doc(alias = "sufade_entrypoint_1")]
    pub fn draw_and_clear(
        &mut self,
        list: &mut DisplayList,
        fog: &mut FogState,
        frame: &FrameState,
    ) {
        let flashes = self
            .flashes
            .as_mut()
            .expect("the original reads the queue's vector through a NULL pointer");
        for flash in flashes.iter() {
            tint_active_scissor(
                list,
                fog,
                frame,
                i32::from(flash.alpha),
                [
                    i32::from(flash.red),
                    i32::from(flash.green),
                    i32::from(flash.blue),
                ],
            );
        }
        flashes.clear();
    }

    /// Frees the queue, if there is one.
    #[doc(alias = "sufade_entrypoint_2")]
    pub fn free(&mut self) {
        self.flashes = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::frame::ScreenRect;

    #[test]
    fn flashes_are_drawn_in_order_and_the_queue_is_emptied() {
        let mut queue = ScreenFlashQueue::new();
        assert_eq!(queue.flashes(), None);
        queue.push(0x80, [255, 0, 0]);
        queue.push(0x1_FF, [0, 0x1_00, 7]);
        let mut frame = FrameState::new();
        frame.active_scissor = ScreenRect {
            x: 0,
            y: 0,
            width: 304,
            height: 228,
        };
        let mut list = DisplayList::new();
        let mut fog = FogState::new();
        queue.draw_and_clear(&mut list, &mut fog, &frame);
        assert_eq!(list.len(), 6);
        assert_eq!(queue.flashes(), Some(&[][..]));
        queue.free();
        assert_eq!(queue.flashes(), None);
    }

    #[test]
    #[should_panic(expected = "NULL")]
    fn drawing_a_queue_that_was_never_made_stops() {
        let mut queue = ScreenFlashQueue::new();
        let mut list = DisplayList::new();
        queue.draw_and_clear(&mut list, &mut FogState::new(), &FrameState::new());
    }
}
