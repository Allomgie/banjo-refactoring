//! The warp request: what asks the game to load another map and how
//! (`func_800A791C` to `func_800A8264`, `core2/1E80A70.c`).
//!
//! Skeleton of wave 4b's step K0-D: nothing is declared here. The functions (F12
//! to F27 of `g1/transit.md`, everything that fills in the request) are ported by
//! the rest of that plan, as methods on
//! [`GameCore`](crate::world::manager::GameCore) and
//! [`WarpRequest`](crate::world::manager::WarpRequest), which the module root
//! of `world::manager` declares.
