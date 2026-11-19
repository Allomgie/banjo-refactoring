//! The two helpers that pose vertices or bones outside the draw
//! (`core2/1EDB4D0.c`, `animation.md` C34, C35, F36, F37). Step K0-g1 ports
//! `func_8010262C` ([`bone_overrides_of`]); `func_80102204` belongs to a later
//! step.

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, BoneOverridesRef, ModelRenderWorld};

/// The list of bone overrides of a marker's bone matrices, made if the matrices
/// have none, reset and set to full weight; `None` when the marker has no
/// bone matrices or the capacity is 0 (no up-call is made then).
///
/// The original looks the matrices up by their handle (`func_800AE080`; the
/// up-calls take the id) and creates a list with `func_800E09B8`, sets it on
/// the matrices with `func_800AE6FC` and gets it with `func_800E0A28`; the
/// port's [`ModelRenderWorld::new_bone_overrides`] does the three.
#[doc(alias = "func_8010262C")]
pub fn bone_overrides_of<W>(
    world: &mut W,
    marker: MarkerId,
    capacity: u32,
) -> Option<BoneOverridesRef>
where
    W: ActorWorld + ModelRenderWorld,
{
    let matrices = world.markers().get(marker).bone_matrices;
    let matrices = matrices.filter(|_| capacity != 0)?;
    let overrides = match world.bone_overrides(Some(matrices)) {
        Some(overrides) => overrides,
        None => world.new_bone_overrides(matrices, capacity as i32),
    };
    world.reset_bone_overrides(overrides);
    world.set_bone_override_weight(overrides, 1.0);
    Some(overrides)
}
