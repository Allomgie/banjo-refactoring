//! The game's asset formats, parsed from the ROM at run time into typed
//! structures (R-4.8): models, animations, textures, sounds, text and
//! level data, and the cache that holds them.
//!
//! # The ROM
//!
//! The functions here that may read the ROM (the caches and the loaders on
//! top of them, the wave cache of [`sound`]) take a [`RomSource`], the reading
//! interface of `bt_rom`, which this crate re-exports. `bt_render` and
//! `bt_audio` may use this crate and `bt_core`, not `bt_rom` (R-3.2): they
//! name the ROM as `bt_assets::RomSource`, take it as `&impl RomSource` (or
//! `&dyn RomSource` where a struct holds it) and pass it on to the functions
//! of this crate; they never read the ROM themselves. Only the reading
//! interface is handed on: the asset table, decompression and the DMA reads
//! stay behind `bt_rom` (ARCHITECTURE D-26).

// R-4.2 allows `unsafe` in this crate where parsing speed needs it, each
// block with a `// SAFETY:` comment; allow it locally where that is the case.
#![deny(unsafe_code)]

pub use bt_rom::read::RomSource;

pub mod anim;
pub mod cache;
pub mod level;
pub mod model;
pub mod sound;
pub mod text;
pub mod texture;
