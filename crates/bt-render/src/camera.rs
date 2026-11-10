//! The camera's render side: the views the renderer draws with, their
//! lens, frustum and projection maths, and the commands that load their
//! matrices.
//!
//! # What is ported
//!
//! The parts of six TUs that the mapping gives to this module (decomp
//! `dd255b2`), 109 functions; each submodule lists its functions, the
//! globals that became fields and its equivalence decisions:
//!
//! - [`view`]: the view object of `core2/1EA3AA0.c` (48 of its 49
//!   functions): position, rotation, field of view, the matrices and
//!   frustum planes derived from them, the frustum tests and the
//!   perspective matrix. Start here.
//! - [`current`]: the current view of `core2/1EBCFC0.c` (48 of 51
//!   functions): which view is drawn with, the save and restore of it,
//!   the frustum tests that also look into the mirror, and the display-list
//!   commands that load the orthographic and the perspective projection.
//!   27 of these functions only pass the current view on to a function of
//!   the view; they are the methods of [`view::View`].
//! - [`lens`]: the field of view and zoom per view slot of
//!   `core2/1E9E480.c` (8 of 12 functions).
//! - [`aspect`]: the aspect ratio from the viewport and the widescreen
//!   option, `core1/1E2C940.c` (3 functions).
//! - [`look_at`]: the look-at matrix with the lights of reflection
//!   mapping, `core2/1ECBCC0.c` (1 function).
//! - [`screen_edges`]: five fixed directions that the world overlay has
//!   computed at start-up, `core2/1E7EC10.c` (1 function).
//!
//! # What is not ported
//!
//! - **Deferred** (`mapping/deferred.toml`): `func_800C4B90`,
//!   `func_800C4C34`, `func_800C4E58` and `func_800C54F0` of
//!   `core2/1E9E480.c`, which read a view or a viewport through a pointer
//!   the frame driver returns, and their callers `func_800E40DC`,
//!   `func_800E4140` and `func_800E4190` of `core2/1EBCFC0.c`. They wait
//!   for the frame driver's view slots (`core2/1E80A70.c`).
//! - **Dropped**: `func_800CA384` of `core2/1EA3AA0.c`, the view's hook
//!   for the heap defragmentation (D-20, D-23).
//!
//! # The boundary to the game's camera
//!
//! This module is the *lens and the picture*: where a view is, what it
//! sees, and how that becomes matrices and culling answers for the
//! renderer. It does not decide where the camera goes. That is the game's
//! camera, `bt_game::subsystems::camera` (ARCHITECTURE §4.4 and §4.15):
//! the camera modes in the overlays, the scripted cameras, the collision
//! of the camera with the world and the shakes. The game's camera writes
//! its result into a view through the setters of [`view::View`]
//! (position, rotation, field of view, near and far), and the game's code
//! asks the view where it looks and whether something is visible. The
//! frame driver of `bt_render::gfx` (`core2/1E80A70.c`, not ported yet)
//! owns the views, one per view slot, and names the one that is drawn with
//! ([`current::ViewContext`]).
//!
//! What this module needs of code that is not ported yet goes through
//! traits its functions receive: [`lens::ViewSlots`] (the frame driver),
//! [`current::Mirror`] (the map's mirror) and [`current::MatrixPool`]
//! (the frame's fixed-point matrices).

pub mod aspect;
pub mod current;
pub mod lens;
pub mod look_at;
pub mod screen_edges;
pub mod view;
