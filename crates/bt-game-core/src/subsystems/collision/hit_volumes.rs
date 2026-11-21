//! A model's hit volumes (boxes, cylinders and spheres) and the tests of a
//! sphere against them (`func_800B1F8C` and its neighbours, `core2/1E8B290.c`).
//!
//! Skeleton of wave 4b's step K0-D: nothing is declared here. The records (T3
//! to T7 `ModelHitVolumes`, `ModelHitBox`, `ModelHitCylinder`, `ModelHitSphere`,
//! `VolumePose`; the home of the first four is `bt_assets::model`, P3-24) and the
//! functions (F1 to F10 of `g2/collision_volumes.md`) are ported by the rest of
//! that plan.
