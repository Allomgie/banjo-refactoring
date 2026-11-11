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
//! | [`letterbox`] | `core2/1E9E480.c`: the cinematic letterbox (4 functions; the lenses of the same file are `bt_render::camera::lens`) |
//! | [`underwater`] | `core2/1EEE770.c`: the wobble and the tint of the underwater view (2 functions) |
//! | [`bubble`] | `overlays/ch/bubble.c`: the refractive bubble (1 function) |
//! | [`mirror`] | `core2/1E95F80.c`: the set-up and the questions of the planar mirror (6 of 8 functions) |
//! | [`shadow`] | `core2/1E7F6A0.c`: the blit of the projected shadow and the set-up of the model renderer for it (2 of 6 rendering functions) |
//! | [`transition_objects`] | `core2/1EA1DA0.c`: the screen transition objects, their pool and the questions about the main transition (16 of 19 functions) |
//! | [`transition`] | `overlays/gc/transitionDll.c`: what one transition does, its start and its per-frame update, the table lookups and the state queries (12 of 14 functions) |
//!
//! # Not ported yet
//!
//! Deferred (`mapping/deferred.toml`): the redirection of the scene into the
//! mirror's buffers and the drawing of the reflection (`func_800BC8F8`,
//! `func_800BC948`), the blob and projected shadows (`func_800A5DB0`,
//! `func_800A6250`, `func_800A69F0`, `func_800A6B24`), and the drawing of the
//! screen transitions (`func_800C9358`, `func_800C940C` and the overlay's draw
//! with its pane scale); the entries say why (most of them call the model
//! draw).

pub mod bubble;
pub mod fog;
pub mod letterbox;
pub mod mirror;
pub mod screen_flash;
pub mod shadow;
pub mod tint;
pub mod transition;
pub mod transition_objects;
pub mod underwater;
