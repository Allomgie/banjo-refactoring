//! Fog, reflections, shadows, screen tints, transitions and the letterbox.
//!
//! The TUs this module receives are listed under `bt_render::effects` in
//! `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.
//!
//! # Provenance
//!
//! Ported so far (decomp `dd255b2`):
//!
//! | Submodule | Original |
//! |---|---|
//! | [`tint`] | `core2/1E93280.c`: the screen tint rectangle (3 functions) |
//! | [`fog`] | `core2/1EAC200.c`: the per-map fog (6 functions; the cube grid's layer counts of the same file are not part of this module) |
//! | [`screen_flash`] | `overlays/su/fade.c`: the queue of screen flashes (3 functions) |
//!
//! # Not ported yet
//!
//! The cinematic letterbox (`core2/1E9E480.c`), the underwater view
//! (`core2/1EEE770.c`), the screen transition objects (`core2/1EA1DA0.c`)
//! with the transition overlay (`overlays/gc/transitionDll.c`, submodule
//! `transition`), the bubble (`overlays/ch/bubble.c`, submodule `bubble`),
//! the planar mirror (`core2/1E95F80.c`) and the player's shadows
//! (`core2/1E7F6A0.c`) are still to do; their mapping entries stay
//! `planned` and the submodules `transition` and `bubble` do not exist yet.

pub mod fog;
pub mod screen_flash;
pub mod tint;
