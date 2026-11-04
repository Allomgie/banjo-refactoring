//! The developer's ROM: identification, reading, decompression,
//! decryption, and the asset and overlay tables. This crate is the
//! copyright boundary (R-1).

// R-4.2 allows `unsafe` in this crate where parsing speed needs it, each
// block with a `// SAFETY:` comment; allow it locally where that is the case.
#![deny(unsafe_code)]

pub mod compression;
pub mod crypt;
pub mod read;
pub mod tables;
pub mod verify;
