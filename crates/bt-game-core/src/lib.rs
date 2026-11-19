//! The engine of the game: the actor framework, the player and the
//! transformations, the shared subsystems, the world, and what every
//! member of a content family shares (D-14, D-15).

#![forbid(unsafe_code)]

pub mod actors;
pub mod collectibles;
pub mod session;
pub mod subsystems;
pub mod world;
