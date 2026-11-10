//! Display-list building, frame set-up, render targets and viewports.
//!
//! # What is ported
//!
//! The foundation of the game-side rendering (decomp `dd255b2`).
//!
//! The display list, which every `command_list` function of `bt_render`
//! writes its commands with. These modules port no function of their own:
//!
//! - [`display_list`]: the list and its typed commands. Start here.
//! - [`address`]: what a command points to.
//! - [`modes`] and [`combine`]: the modes, formats and small values the
//!   commands carry.
//! - [`gbi`]: the encoding of the commands into the words of `gbi.h`, for
//!   the comparison with the original.
//!
//! The first functions on top of it:
//!
//! - [`render_state`]: the render-state cache of `core2/1EC0F10.c` (all 12
//!   functions).
//! - [`frame`]: the scissor, the colour and depth image, the clears and
//!   the end of the frame's list, `core2/1EC1380.c` (16 of 17 functions).
//! - [`fill`]: the fill-rectangle helpers at the end of `core2/1E95650.c`
//!   (4 functions).
//!
//! Each of these three lists its functions, the globals that became fields
//! and its equivalence decisions in its own doc.
//!
//! # What is not ported yet
//!
//! - `func_800E7F40` of `core2/1EC1380.c` waits for `func_80014DD4`
//!   (`mapping/deferred.toml`).
//! - The other TUs this module receives (the viewports, the matrix
//!   conversion, the arenas, the frame orchestration, the render target
//!   and the off-screen target) are listed under `bt_render::gfx` in
//!   `docs/TU_MAP.md`. What [`frame`] needs of them goes through
//!   [`frame::FrameEnvironment`] until they are ported.

pub mod address;
pub mod combine;
pub mod display_list;
pub mod fill;
pub mod frame;
pub mod gbi;
pub mod modes;
pub mod render_state;
