//! `world::mesh_fx::registry` (TU `id/world.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l6/registry.md` fills it.

/// The kinds of a map's mesh effects as a mask (L6 `registry.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapMeshEffectKinds(pub u32);

/// The index of a map mesh effect in the registry (L6 `registry.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapEffectIndex(pub usize);
