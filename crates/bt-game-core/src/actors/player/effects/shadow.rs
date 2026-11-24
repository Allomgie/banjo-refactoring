//! The player's shadow.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/effect_actors.md` fills it in
//! its own step (nothing is ported here yet).

/// T2. The maps without a projected shadow (`D_8011A2E0`, ended by -1: ROM content).
#[derive(Clone, Debug, Default)]
pub struct ShadowTables {
    pub blob_only_maps: Vec<i16>,
}
