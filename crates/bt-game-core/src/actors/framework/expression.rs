//! The expression of an actor's face (`overlays/su/expression.c`,
//! `expressjoint.c`, `expressmorph.c`): wave 4a, group 1 (`expression.md`,
//! §6). Filled by that unit: the model table, the header of an actor's
//! expression block, the look-at and the component's acquire, release and
//! update. [`joint`] and [`morph`] hold the two kinds of presets.

pub mod joint;
pub mod morph;
