//! The hardware layer. It replaces the console and libultra and
//! implements the traits that `bt_rom`, `bt_render`, `bt_audio` and
//! `bt_input` define. Only the executable links it (R-3.2, R-3.3).

// R-4.2: `unsafe` is allowed in this crate; every block carries a
// `// SAFETY:` comment.

pub mod audio_backend;
pub mod debug;
pub mod gfx_backend;
pub mod os;
pub mod overlay;
pub mod storage;
