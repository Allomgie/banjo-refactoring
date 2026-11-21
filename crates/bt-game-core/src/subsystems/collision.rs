//! Collision providers, hit boxes, push-out, ray probes and surface types.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the querier [`CollisionQuerier`] with
//! its [`Asker`] (T21) and the providers [`CollisionProvider`] (T22), the state
//! [`Collision`] (S6, generic over the world) with the state trait
//! [`CollisionState`] (F6), the service trait [`CollisionWorld`] (F25 and the
//! methods the plans add by R-up) and [`PosedModel`], the model a sphere is
//! tested against. The submodules are the files the three plans of this module
//! name in their section 6 (`g2/collision.md`: [`cube_props`];
//! `g2/collision_resolve.md`: [`queries`], [`mover`]; `g2/collision_volumes.md`:
//! [`hit_volumes`], [`push_out`], [`area`]); each declares the records its plan
//! puts there and is filled by that plan's functions.
//!
//! Original globals: `D_8012AA40` is [`Collision::providers`], `D_8012AE70` is
//! [`Collision::querier`], `D_80132DD0` is [`Collision::on_marker_hit`],
//! `D_801357C0`, `D_8011A930` and `D_80127EE0` are the fields the two other
//! plans add.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::AssetRef;
use crate::actors::player::PlayerSlot;
use crate::subsystems::collision::queries::{GroundHit, SurfaceKinds};
use crate::world::spatial::{CollisionTriangle, SurfaceFlags, TriangleHit};
use bt_core::math::vec3::Vec3;

pub mod area;
pub mod cube_props;
pub mod hit_volumes;
pub mod mover;
pub mod push_out;
pub mod queries;

/// Who asks the collision now (T21, `D_8012AE70`, P2-37 and O14): the mode
/// tells the two readings of the asker apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asker {
    /// Nobody (mode 0).
    #[default]
    None,
    /// A player (mode 1): the player's slot.
    Player(PlayerSlot),
    /// An actor (the other modes).
    Actor(ActorIndex),
}

/// Who asks the collision now (T21, `D_8012AE70`): the mode and the asker
/// (`func_800CB840`, `func_800CB854`, `func_800CB870`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionQuerier {
    /// +0x00 \[O2: 0 none, 1 a player; the setter stores what it gets\].
    pub mode: i16,
    /// +0x04: the asker; which reading the mode decides (P2-37).
    pub asker: Asker,
}

impl CollisionQuerier {
    /// The mode of the player's physics; the asker is then [`Asker::Player`].
    pub const PLAYER: i16 = 1;
}

/// What answers a collision query, in the order of registration (T22, O2:
/// the original keeps four functions per provider; the set is closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CollisionProvider {
    /// The map's models and sections (`core2/1E97EF0.c`).
    Map,
    /// The props of the cubes (`core2/1EA6B20.c`).
    CubeProps,
}

/// S6 \[fixed: the interface's four fields; the rest new\]. `D_8012AA40` and
/// the module's other words.
pub struct Collision<W> {
    /// T1.
    pub providers: Vec<CollisionProvider>,
    /// T2.
    pub hit_owner: Option<AssetRef>,
    /// T3.
    pub querier: CollisionQuerier,
    /// T4: the hook and its argument.
    pub on_marker_hit: Option<(MarkerHitHook<W>, i32)>,
    /// T5: added to every cube-props query's reach.
    pub query_margin: f32,
    /// T6.
    pub marker_hits: MarkerHits,
    /// T7.
    pub bound_factors: BoundFactors,
    /// `collision_resolve.md` T1 (`D_801357C0`).
    pub slide_side: f32,
    /// `collision_resolve.md` T2 (`D_8011A930`, ROM content).
    pub surface_kinds: SurfaceKinds,
    /// `collision_volumes.md` T1 (`D_80127EE0`).
    pub last_hit_sphere: i16,
}

/// T8 \[fixed, Q-4b2-1 (a), P1-23\]. Called when a query hits a marker:
/// the target (a marker, or a model prop's head read as one: G2) and the
/// argument registered with it.
pub type MarkerHitHook<W> = fn(&mut W, Option<MarkerId>, i32);

/// T9 \[fixed; R-4.11: 32 places, the original does not check\]. The result
/// list of `markers_hit_by_spheres` (`D_8012AF70`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerHits {
    /// +0x00: the markers hit.
    pub markers: [Option<MarkerId>; MarkerHits::ROOM],
    /// +0x80 (`D_8012AFF0`): the index of the sphere that hit each.
    pub spheres: [u8; MarkerHits::ROOM],
}

impl MarkerHits {
    pub const ROOM: usize = 32;
}

/// T10 \[fixed: ROM content, Q-4b2-6\]. The two factors of `D_801259A0`:
/// the sweep's reach (`sweep`) and the sphere set's reach (`spheres`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundFactors {
    pub sweep: f32,
    pub spheres: f32,
}

impl<W> Default for Collision<W> {
    fn default() -> Self {
        Collision {
            providers: Vec::new(),
            hit_owner: None,
            querier: CollisionQuerier::default(),
            on_marker_hit: None,
            query_margin: 0.0,
            marker_hits: MarkerHits::default(),
            bound_factors: BoundFactors::default(),
            slide_side: 0.0,
            surface_kinds: SurfaceKinds::default(),
            last_hit_sphere: 0,
        }
    }
}

/// F6. The state trait: `Sized` because the state holds a hook of the world
/// (R-generic).
#[allow(clippy::too_many_arguments)]
pub trait CollisionState: Sized {
    /// The state of `subsystems::collision`, to read.
    fn collision(&self) -> &Collision<Self>;
    /// The state of `subsystems::collision`, to change.
    fn collision_mut(&mut self) -> &mut Collision<Self>;
}

/// Up-calls into `subsystems::collision` (4b's F25 with the methods the
/// plans add by R-up). The first three methods are 4a's committed ones; the
/// rest are F25's other four and the R-up additions of `g2/collision.md` and
/// `g2/collision_resolve.md` (for the cube grid's set-up, P4-05: Q-4dL7-48,
/// and for 4c-4's ground tracker, Q-4c4-3).
#[allow(clippy::too_many_arguments)]
pub trait CollisionWorld {
    /// A segment against the geometry of the map's collision providers; on
    /// a hit `to` is the hit point and `normal` the normal
    /// (`func_800C6A7C`; 4b's name and types).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// The height of the floor between two heights around a position, if
    /// there is one (`func_800C696C`; 4b's form, row 11: no stop point
    /// between the two results). Step R-D, `g1/rotation_flags_floor.md`
    /// C45.
    fn floor_height_between(
        &mut self,
        position: &Vec3,
        above: f32,
        below: f32,
        skip: SurfaceFlags,
    ) -> Option<f32>;
    /// A sphere against the hit volumes of a posed model; on a hit `normal`
    /// is the up vector (`func_800B1F8C`; 4b's form, row 22). The word the
    /// collision answers. Step R-D, `g3/search_links.md`.
    fn sphere_hits_model(
        &mut self,
        model: &PosedModel<'_>,
        centre: &Vec3,
        radius: f32,
        normal: &mut Vec3,
        mask: u32,
    ) -> i32;
    /// `func_800C6C94` (4b F25 \[D\]): the providers' sphere query; `centre` is written by the model query of `world::spatial`.
    fn sphere_hit(
        &mut self,
        centre: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800FAB50` (4b F25).
    fn segment_hit_with_margin(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
        margin: f32,
    ) -> Option<TriangleHit>;
    /// `func_800FB3C0` (4b F25).
    fn short_sweep_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800C6A28`, `func_800C6A08` (4b F25): appends a provider.
    fn register_provider(&mut self, provider: CollisionProvider);
    /// `func_800C6B78` (R-up, P2-26: `g2/collision.md` Q-4b2-5): the segment query's sweep twin; `steps` sub-steps of the sphere.
    fn sweep_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800CD230` then `func_800C6A08` (R-up, P4-05: Q-4dL7-48; `g2/collision.md`): sets the cube props' query margin to the cell size and registers the cube props' provider.
    fn register_collision_providers(&mut self, cell_size: f32);
    /// `func_800CD230` (R-up, `g2/collision.md` F15).
    fn set_query_margin(&mut self, margin: f32);
    /// `func_800CB840`, `func_800CB854` (R-up for 4c-4, P4-05: Q-4c4-3; `g2/collision.md` F11): who asks the collision now.
    fn set_querier(&mut self, mode: i16, asker: Asker);
    /// `func_800CB870` (R-up for 4c-4; `g2/collision.md` F13).
    fn clear_querier(&mut self);
    /// `func_800D4B94` (R-up for 4c-4, P4-05: Q-4c4-3; `g2/collision_resolve.md` F16): the vertical segment from `from_y` to `to_y` over the position (the map alone when every material is skipped, else every provider); the hit and the probe's record.
    fn probe(
        &mut self,
        position: &Vec3,
        from_y: f32,
        to_y: f32,
        skip: SurfaceFlags,
    ) -> (Option<TriangleHit>, GroundHit);
    /// (R-up for 4c-4; `g2/collision_resolve.md` F17): `probe` in two parts when the span exceeds 500.
    fn probe_in_steps(
        &mut self,
        position: &Vec3,
        from_y: f32,
        to_y: f32,
        skip: SurfaceFlags,
    ) -> (Option<TriangleHit>, GroundHit);
    /// (R-up for 4c-4; `g2/collision_resolve.md` F15): the record of a hit's triangle.
    fn copy_hit_triangle(&mut self, hit: TriangleHit) -> CollisionTriangle;
}

/// A model as an actor shows it: what the sphere-against-model query tests
/// against. The model whose hit volumes are tested (`func_800B2824` of it),
/// where it stands and how it is turned and scaled, and the actor's marker,
/// whose skeleton poses the model (T-form of `g3/search_links.md`'s
/// `PosedModel`, completed by group 2).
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_querier_mode_of_a_player_is_one() {
        assert_eq!(CollisionQuerier::PLAYER, 1);
        assert_eq!(MarkerHits::ROOM, 32);
        assert_eq!(MarkerHits::default().markers.len(), MarkerHits::ROOM);
    }
}
