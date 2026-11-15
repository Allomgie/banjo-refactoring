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
//! The functions on top of it, each module with its functions, the
//! globals that became fields and its equivalence decisions in its own doc:
//!
//! - [`render_state`]: the render-state cache of `core2/1EC0F10.c`.
//! - [`frame`]: the scissor, the colour and depth image, the clears and
//!   the end of a list, `core2/1EC1380.c` and `func_80014DD4` of
//!   `core1/1E2B840.c`.
//! - [`fill`]: the fill-rectangle helpers at the end of `core2/1E95650.c`.
//! - [`viewport`]: the viewport pool of `core1/1E2C940.c`.
//! - [`matrix`]: the fixed-point matrix of the RSP and the conversion of
//!   the top of the matrix stack, `core1/mlmtx.c`.
//! - [`arena`]: the buffers of a frame, `core1/1E31B40.c`.
//! - [`split_screen`]: the panes of the picture, `core2/1E80A70.c`.
//! - [`render_target`]: the image the frame is drawn into,
//!   `core2/1E82660.c`.
//! - [`offscreen`]: the off-screen target of `core2/1EC1990.c`.
//! - [`frame_copy`]: the copy of a frame image, `core2/1E99980.c`.
//! - [`screen`]: the state of all of these that belongs together, for the
//!   functions that cross the original's files.
//!
//! # What is not ported yet
//!
//! The drawing of a frame, `func_800A73F4` and `func_800A7840` of
//! `core2/1E80A70.c`: they call functions of the game and of
//! `bt_render::effects` that write into the frame's list and are not ported
//! (`mapping/deferred.toml`). The step to the next pane, `func_800A8BD4`,
//! is [`Screen::step_to_next_pane`](screen::Screen::step_to_next_pane).

pub mod address;
pub mod arena;
pub mod combine;
pub mod display_list;
pub mod fill;
pub mod frame;
pub mod frame_copy;
pub mod gbi;
pub mod matrix;
pub mod modes;
pub mod offscreen;
pub mod render_state;
pub mod render_target;
pub mod screen;
pub mod split_screen;
pub mod viewport;
