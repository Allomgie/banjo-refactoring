//! The collision mover: a sphere moved along a segment in up to five passes,
//! sliding along what it hits (`func_800D4584` and its neighbours).
//!
//! Skeleton of wave 4b's step K0-D: nothing is declared here. The records
//! (T6 `MoverState`, T7 `MoverPass`, T9 `MoverAt`) and the functions (F19 to
//! F29 of `g2/collision_resolve.md`) are ported by the rest of that plan; the
//! mover's state is held by 4c's player (the ground tracker) and by the move
//! steps (`subsystems::physics`), which reach it through the ids that plan
//! fixes.
