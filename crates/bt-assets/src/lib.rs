//! The game's asset formats, parsed from the ROM at run time into typed
//! structures (R-4.8): models, animations, textures, sounds, text and
//! level data, and the cache that holds them.

// R-4.2 allows `unsafe` in this crate where parsing speed needs it, each
// block with a `// SAFETY:` comment; allow it locally where that is the case.
#![deny(unsafe_code)]

pub mod anim;
pub mod cache;
pub mod level;
pub mod model;
pub mod sound;
pub mod text;
pub mod texture;
