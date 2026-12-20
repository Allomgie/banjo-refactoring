//! The game's content, built on `bt_game_core`: characters, enemies,
//! bosses, hazards, interactables, and the code of single levels
//! (D-14, D-15).

#![forbid(unsafe_code)]

pub mod actor_ids;
pub mod actors;
pub mod collectibles;
pub mod handlers;
pub mod interactables;
pub mod kind;
pub mod state;
pub mod world;
