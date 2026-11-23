//! Collision providers, hit boxes, push-out, ray probes and surface types.
//!
//! **Wave 4b's step K0-D declares this module's shared items:** the querier
//! [`CollisionQuerier`] with its [`Asker`] (T21) and the providers
//! [`CollisionProvider`] (T22), the state [`Collision`] (S6, generic over the
//! world) with the state trait [`CollisionState`] (F6), the service trait
//! [`CollisionWorld`] (F25 and the methods the plans add by R-up) and
//! [`PosedModel`], the model a sphere is tested against. The submodules are the
//! files the three plans of this module name in their section 6
//! (`g2/collision.md`: [`cube_props`]; `g2/collision_resolve.md`: [`queries`],
//! [`mover`]; `g2/collision_volumes.md`: [`hit_volumes`], [`push_out`],
//! [`area`]); each declares the records its plan puts there and is filled by
//! that plan's functions.
//!
//! **This root file holds the registry, the querier and the hook of
//! `g2/collision.md`** (its section 6: F1 to F14 and F35; the core step
//! K0-world ported F3 to F5, F7, F12 and F35 into [`cube_props`], the rest step
//! `rest_collision_core` moved them here and ported the others):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C6920` | [`floor_height_or_default`] (F1) |
//! | `func_800C696C` | [`floor_height_between`] (F2) |
//! | `func_800C6A7C` | [`segment_hit`] (F3) |
//! | `func_800C6B78` | [`sweep_hit`] (F4) |
//! | `func_800C6C94` | [`sphere_hit`] (F5) |
//! | `func_800C69FC` | [`hit_owner`] (F7) |
//! | `func_800C6A28`, `func_800C6A08` | [`register_provider`] (F8) |
//! | `func_800C6A60` | [`init_collision`] (F9) |
//! | `func_800C6A68` | [`reset_providers`] (F10) |
//! | `func_800CB840` | [`set_querier`] (F11) |
//! | `func_800CB854` | [`querier`] (F12) |
//! | `func_800CB870` | [`clear_querier`] (F13) |
//! | `func_800EA600` | [`set_marker_hit_hook`] (F35) |
//! | `func_800EA614` | [`clear_marker_hit_hook`] (F35) |
//!
//! Original globals: `D_8012AA40` is [`Collision::providers`] (the original
//! keeps four function addresses per provider; the set is closed, T22),
//! `D_8012AAC4` is [`Collision::hit_owner`], `D_8012AE70` and `D_8012AE74` are
//! [`Collision::querier`], `D_80132DD0` and `D_80132DD4` are
//! [`Collision::on_marker_hit`]; `D_801357C0`, `D_8011A930` and `D_80127EE0`
//! are the fields the two other plans add.
//!
//! Equivalence decisions:
//!
//! * A provider is an enum, and the original's four tests (segment, sweep,
//!   sphere, owner) are the arms of a `match`. The map's arms are
//!   [`GeometryWorld`]'s (`func_800BEF00`, `func_800BF0E0`, `func_800BF228`,
//!   `func_800BEB4C`). The cube props' arms are the plan's F16 to F18 of
//!   [`cube_props`] (`func_800CD23C`, `func_800CD3A8`, `func_800CD544`), reached
//!   through the registry's up-call [`CubePropsQueries`] (see the file's
//!   documentation for why the seam stays). The cube props have no owner
//!   getter: their hits have no owner.
//! * The registration of a provider takes the variant, whose four words are
//!   fixed by it (`func_800C6A08` registers the cube props' with an owner
//!   getter of 0); a ninth registration panics where the original writes over
//!   the registry's end pointer and the last hit's owner (R-4.11).
//! * The original skips an entry whose test word is 0; an enum variant has all
//!   its tests, so no entry is skipped.
//! * The three queries share one loop (`ask_providers`): they differ only
//!   in the test they ask.
//! * `func_800CB854` has an optional out-parameter for the asker; the port
//!   returns the whole [`CollisionQuerier`] (O6).
//! * The marker-hit hook is a value of the world's own function type; the
//!   original's NULL callback with a non-zero argument has no counterpart
//!   (`set_marker_hit_hook(None, argument)` keeps no argument, and no caller
//!   of the game stores a NULL callback: the clear writes both words).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::AssetRef;
use crate::actors::player::PlayerSlot;
use crate::subsystems::collision::cube_props::CubePropsQueries;
use crate::subsystems::collision::queries::{GroundHit, SurfaceKinds};
use crate::world::spatial::{CollisionTriangle, GeometryWorld, SurfaceFlags, TriangleHit};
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

/// The world the provider registry's queries need (the plan's `CollisionEnv`,
/// F, preferred: one bound for the module): the state, the map's queries and
/// the cube props' three ([`CubePropsQueries`]).
pub trait CollisionEnv: CollisionState + GeometryWorld + CubePropsQueries {}

impl<W: CollisionState + GeometryWorld + CubePropsQueries> CollisionEnv for W {}

/// The size of the provider registry (`D_8012AA40`: eight entries of four
/// words).
const PROVIDER_ROOM: usize = 8;

/// F1 \[fixed\]. The floor's height between `above` and `below` the position
/// (both added to the position's height); 100 when nothing is hit. No caller in
/// the core.
#[doc(alias = "func_800C6920")]
pub fn floor_height_or_default<W: CollisionEnv>(
    world: &mut W,
    position: &Vec3,
    above: f32,
    below: f32,
    skip: SurfaceFlags,
) -> f32 {
    floor_height_between(world, position, above, below, skip).unwrap_or(100.0)
}

/// F2 \[fixed\]. The height of the first hit of the vertical segment from
/// `above` to `below` the position (both added to the position's height), the
/// hit point's: the query moves the segment's end onto the hit.
#[doc(alias = "func_800C696C")]
pub fn floor_height_between<W: CollisionEnv>(
    world: &mut W,
    position: &Vec3,
    above: f32,
    below: f32,
    skip: SurfaceFlags,
) -> Option<f32> {
    let mut start = *position;
    start.y += above;
    let mut end = *position;
    end.y += below;
    let mut normal = Vec3::ZERO;
    segment_hit(world, &start, &mut end, &mut normal, skip).map(|_| end.y)
}

/// F3 \[fixed\]. Every provider's segment query in the order of
/// registration, each with the `to` the one before left; the last hit; its
/// owner kept.
#[doc(alias = "func_800C6A7C")]
pub fn segment_hit<W: CollisionEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    ask_providers(world, |world, provider| match provider {
        CollisionProvider::Map => world.map_segment_hit(from, to, normal, skip),
        CollisionProvider::CubeProps => world.cube_props_segment_hit(from, to, normal, skip),
    })
}

/// F4 \[fixed\]. As [`segment_hit`] with the providers' sweep (`steps`
/// sub-steps of the sphere).
#[doc(alias = "func_800C6B78")]
pub fn sweep_hit<W: CollisionEnv>(
    world: &mut W,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    ask_providers(world, |world, provider| match provider {
        CollisionProvider::Map => world.map_sweep_hit(from, to, radius, normal, steps, skip),
        CollisionProvider::CubeProps => {
            world.cube_props_sweep_hit(from, to, radius, normal, steps, skip)
        }
    })
}

/// F5 \[fixed\]. As [`segment_hit`] with the providers' sphere query; the
/// model queries may move the centre (Q-4b2-2). \[D\]: the original's
/// parameter list names the radius second, as the providers' tests take it.
#[doc(alias = "func_800C6C94")]
pub fn sphere_hit<W: CollisionEnv>(
    world: &mut W,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    ask_providers(world, |world, provider| match provider {
        CollisionProvider::Map => world.map_sphere_hit(centre, radius, normal, skip),
        CollisionProvider::CubeProps => world.cube_props_sphere_hit(centre, radius, normal, skip),
    })
}

/// F6 \[preferred\]. The loop of the three queries: the owner is cleared,
/// then every provider in the order of registration is asked; a provider that
/// hits becomes the owner of the last hit (the cube props have none, so
/// their hit clears it), and the last hit is the result.
fn ask_providers<W: CollisionEnv>(
    world: &mut W,
    mut ask: impl FnMut(&mut W, CollisionProvider) -> Option<TriangleHit>,
) -> Option<TriangleHit> {
    world.collision_mut().hit_owner = None;
    let mut result = None;
    for index in 0..world.collision().providers.len() {
        let provider = world.collision().providers[index];
        let hit = ask(world, provider);
        if hit.is_some() {
            let owner = provider_owner(world, provider);
            world.collision_mut().hit_owner = owner;
        }
        result = hit.or(result);
    }
    result
}

/// F6 \[preferred\]. The owner getter of a provider: the map's `map_hit_model`
/// (`func_800BEB4C`); `None` for the cube props, which have no getter.
fn provider_owner<W: CollisionEnv>(world: &mut W, provider: CollisionProvider) -> Option<AssetRef> {
    match provider {
        CollisionProvider::Map => world.map_hit_model(),
        CollisionProvider::CubeProps => None,
    }
}

/// F7 \[fixed\]. The owner of the last query's last hit.
#[doc(alias = "func_800C69FC")]
pub fn hit_owner<W: CollisionState>(world: &W) -> Option<AssetRef> {
    world.collision().hit_owner
}

/// F8 \[fixed\]. Appends a provider (`func_800C6A28` with its four tests,
/// `func_800C6A08` for the cube props, whose owner getter is 0: the variant
/// carries the getter).
///
/// # Panics
///
/// For a ninth provider ("collision: more than eight providers"): the
/// original writes the entry over the registry's end pointer and the last
/// hit's owner (R-4.11).
#[doc(alias = "func_800C6A28")]
#[doc(alias = "func_800C6A08")]
pub fn register_provider<W: CollisionState>(world: &mut W, provider: CollisionProvider) {
    let providers = &mut world.collision_mut().providers;
    assert!(
        providers.len() < PROVIDER_ROOM,
        "collision: more than eight providers"
    );
    providers.push(provider);
}

/// F9 \[fixed\]. Does nothing (`gs/worldDll` calls it at set-up).
#[doc(alias = "func_800C6A60")]
pub fn init_collision<W: CollisionState>(_world: &mut W) {}

/// F10 \[fixed\]. No providers, no owner (the registry's end pointer goes back
/// to its first entry and the last hit's owner to 0; the entries keep their
/// words, which nothing reads).
#[doc(alias = "func_800C6A68")]
pub fn reset_providers<W: CollisionState>(world: &mut W) {
    let collision = world.collision_mut();
    collision.providers.clear();
    collision.hit_owner = None;
}

/// F11 \[fixed\]. Stores who asks the collision now: the mode as a halfword
/// (the setter stores any value, O2) and the asker.
#[doc(alias = "func_800CB840")]
pub fn set_querier<W: CollisionState>(world: &mut W, mode: i16, asker: Asker) {
    world.collision_mut().querier = CollisionQuerier { mode, asker };
}

/// F12 \[fixed; O6: the out-parameter becomes the returned pair\]. The mode
/// and the asker of the current querier.
#[doc(alias = "func_800CB854")]
pub fn querier<W: CollisionState>(world: &W) -> CollisionQuerier {
    world.collision().querier
}

/// F13 \[fixed\]. Nobody asks: mode 0 and no asker.
#[doc(alias = "func_800CB870")]
pub fn clear_querier<W: CollisionState>(world: &mut W) {
    world.collision_mut().querier = CollisionQuerier::default();
}

/// F14 \[preferred\]. The bit of the querier's mode in an actor's ignored hit
/// sources: bit `mode - 1`, none for mode 0. The original shifts by `mode + 31`
/// (one marker search) or by `mode - 1` (the other); the shift amount is taken
/// modulo 32, so the two are equal, and Rust's `<<` would panic for a mode
/// beyond 32 (the setter stores any value, O2): the shift wraps as the
/// console's does.
pub(crate) fn source_bit(mode: i16) -> u32 {
    if mode == 0 {
        0
    } else {
        1u32.wrapping_shl(i32::from(mode).wrapping_add(31) as u32)
    }
}

/// F35 \[fixed\]. Stores the hook the query calls when it hits a marker, and
/// the argument it is called with. A NULL hook (`None`) stores no argument
/// either (the original stores both words; the equivalence decision in the
/// module's documentation).
#[doc(alias = "func_800EA600")]
pub fn set_marker_hit_hook<W: CollisionState>(
    world: &mut W,
    hook: Option<MarkerHitHook<W>>,
    argument: i32,
) {
    world.collision_mut().on_marker_hit = hook.map(|hook| (hook, argument));
}

/// F35 \[fixed\]. Clears the marker-hit hook and its argument.
#[doc(alias = "func_800EA614")]
pub fn clear_marker_hit_hook<W: CollisionState>(world: &mut W) {
    world.collision_mut().on_marker_hit = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world with the collision state and nothing else of the traits (the
    /// queries are the oracle's business; these tests cover the state's
    /// functions).
    struct State(Collision<State>);

    impl CollisionState for State {
        fn collision(&self) -> &Collision<Self> {
            &self.0
        }
        fn collision_mut(&mut self) -> &mut Collision<Self> {
            &mut self.0
        }
    }

    fn hook(_: &mut State, _: Option<MarkerId>, _: i32) {}

    #[test]
    fn the_querier_mode_of_a_player_is_one() {
        assert_eq!(CollisionQuerier::PLAYER, 1);
        assert_eq!(MarkerHits::ROOM, 32);
        assert_eq!(MarkerHits::default().markers.len(), MarkerHits::ROOM);
    }

    #[test]
    fn the_hook_is_stored_with_its_argument_and_cleared_with_it() {
        let mut state = State(Collision::default());
        set_marker_hit_hook(&mut state, Some(hook), -7);
        let (stored, argument) = state.0.on_marker_hit.expect("a hook");
        assert!(std::ptr::fn_addr_eq(stored, hook as MarkerHitHook<State>));
        assert_eq!(argument, -7);
        clear_marker_hit_hook(&mut state);
        assert!(state.0.on_marker_hit.is_none());
        set_marker_hit_hook(&mut state, Some(hook), 1);
        set_marker_hit_hook(&mut state, None, 1);
        assert!(state.0.on_marker_hit.is_none());
    }

    #[test]
    fn the_querier_is_set_read_and_cleared() {
        let mut state = State(Collision::default());
        assert_eq!(querier(&state), CollisionQuerier::default());
        set_querier(&mut state, 3, Asker::Actor(ActorIndex(5)));
        assert_eq!(
            querier(&state),
            CollisionQuerier {
                mode: 3,
                asker: Asker::Actor(ActorIndex(5)),
            }
        );
        set_querier(&mut state, 1, Asker::Player(PlayerSlot(2)));
        assert_eq!(querier(&state).asker, Asker::Player(PlayerSlot(2)));
        clear_querier(&mut state);
        assert_eq!(querier(&state), CollisionQuerier::default());
    }

    #[test]
    fn the_owner_is_read_from_the_state() {
        let mut state = State(Collision::default());
        assert_eq!(hit_owner(&state), None);
        state.0.hit_owner = Some(AssetRef(9));
        assert_eq!(hit_owner(&state), Some(AssetRef(9)));
    }

    #[test]
    fn providers_are_appended_in_order_and_reset_clears_them_and_the_owner() {
        let mut state = State(Collision::default());
        state.0.hit_owner = Some(AssetRef(1));
        init_collision(&mut state);
        register_provider(&mut state, CollisionProvider::Map);
        register_provider(&mut state, CollisionProvider::CubeProps);
        assert_eq!(
            state.0.providers,
            [CollisionProvider::Map, CollisionProvider::CubeProps]
        );
        reset_providers(&mut state);
        assert!(state.0.providers.is_empty());
        assert_eq!(state.0.hit_owner, None);
    }

    #[test]
    fn eight_providers_are_registered() {
        let mut state = State(Collision::default());
        for _ in 0..PROVIDER_ROOM {
            register_provider(&mut state, CollisionProvider::Map);
        }
        assert_eq!(state.0.providers.len(), PROVIDER_ROOM);
    }

    #[test]
    #[should_panic(expected = "collision: more than eight providers")]
    fn a_ninth_provider_panics() {
        let mut state = State(Collision::default());
        for _ in 0..=PROVIDER_ROOM {
            register_provider(&mut state, CollisionProvider::CubeProps);
        }
    }

    #[test]
    fn the_source_bit_is_the_modes_bit_modulo_32() {
        assert_eq!(source_bit(0), 0);
        assert_eq!(source_bit(1), 1);
        assert_eq!(source_bit(3), 1 << 2);
        assert_eq!(source_bit(32), 1 << 31);
        assert_eq!(source_bit(33), 1);
        assert_eq!(source_bit(-1), 1 << 30);
        assert_eq!(source_bit(i16::MIN), 1 << ((i32::from(i16::MIN) + 31) & 31));
    }
}
