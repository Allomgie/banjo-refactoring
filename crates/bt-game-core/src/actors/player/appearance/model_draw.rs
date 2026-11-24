//! The draw of the model and the detail model (`core2/1E6B900.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/model_draw.md` fills it in. Step K0-c ports
//! [`detail_model_of`] (`func_80093F30`, level 0). The draw, the transform and the detail model's
//! asset (`func_80092018`, `func_80093F7C`) need a whole player and are deferred
//! (`mapping/deferred.toml`).
//!
//! Equivalence decision: `func_80093F30` takes the index of a row of the detail table
//! (`D_80117DD0`, two rows) and reads the table; the port takes the row itself. The table is
//! ROM content the caller owns (`ModelTables::detail_models`), and a row reference cannot lie
//! beside the table, where the original's index could.

use crate::actors::player::appearance::model::DetailModelRow;
use crate::actors::player::lifecycle::LifecycleWorld;

/// The detail model of a row of the detail table: the dragon's model for a Dragon Kazooie, the
/// plain one for any other (`func_80093F30`).
#[doc(alias = "func_80093F30")]
pub fn detail_model_of<W: LifecycleWorld>(world: &mut W, row: &DetailModelRow) -> i32 {
    if world.is_dragon_kazooie() {
        row.dragon_model
    } else {
        row.model
    }
}
