//! The map change: loading a map, unloading it and carrying out the warp
//! request (`func_800A72A4`, `func_800A7380`, `func_800A76F4`, `func_800A718C`).
//!
//! Skeleton of wave 4b's step K0-D: nothing is declared here. The functions
//! (F17 to F20 of `g1/manager.md`) are ported by the rest of that plan
//! (`world::manager`); the traits they need are [`ManagerWorld`] and the
//! service traits of the modules they call, which the module roots declare.
//!
//! [`ManagerWorld`]: super::ManagerWorld
