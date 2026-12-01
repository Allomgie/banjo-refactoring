//! `subsystems::effects::fire` (TU `ch/fire/fx.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l5/fire.md` fills it.

#[allow(clippy::module_inception)] // the plan's file name (`plans/4d/l5/fire.md`)
pub mod fire;
pub mod flamer;
pub mod limiter;
pub mod static_torch;
