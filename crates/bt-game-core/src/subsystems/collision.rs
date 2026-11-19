//! Collision providers, hit boxes, push-out, ray probes and surface types.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::subsystems::collision` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::AssetRef;
use bt_core::math::vec3::Vec3;

/// A model as an actor shows it: what the sphere-against-model query tests
/// against. The model whose hit volumes are tested (`func_800B2824` of it),
/// where it stands and how it is turned and scaled, and the actor's marker,
/// whose skeleton poses the model.
///
/// **Provisional declaration of wave 4a's step R-D.** The owner is 4b's
/// group 2 (`subsystems::collision`, 4b interface plan §4.3), which completes
/// it; 4a's form is `g3/search_links.md`'s `PosedModel` with the marker an
/// `Option`, as the 4b group plan reads it.
#[derive(Clone, Copy, Debug)]
pub struct PosedModel<'a> {
    /// The model whose hit volumes are tested.
    pub model: AssetRef,
    /// Where the model stands.
    pub position: &'a Vec3,
    /// The rotation the model is drawn with (`Actor::drawn_rotation`).
    pub rotation: &'a Vec3,
    /// The model's scale.
    pub scale: f32,
    /// The actor's marker, whose skeleton poses the model.
    pub actor: Option<MarkerId>,
}
