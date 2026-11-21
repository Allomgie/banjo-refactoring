//! The collision of the cubes' props: markers and models that stand in the
//! grid, asked by the segment, sweep and sphere queries (`core2/1EA6B20.c`,
//! `func_800EA628` and its neighbours), and, until the module root has room
//! for them, the provider registry's queries, the querier and the marker-hit
//! hook (`core2/1EA0210.c`, `core2/1EA5130.c`, `core2/1EC3810.c`).
//!
//! Wave 4b's step K0-world (the level-0 core) ports from `g2/collision.md`:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C6A7C` | [`segment_hit`] (F3) |
//! | `func_800C6B78` | [`sweep_hit`] (F4) |
//! | `func_800C6C94` | [`sphere_hit`] (F5) |
//! | `func_800C69FC` | [`hit_owner`] (F7) |
//! | `func_800CB854` | [`querier`] (F12) |
//! | `func_800EA600` | [`set_marker_hit_hook`] (F35) |
//! | `func_800EA614` | [`clear_marker_hit_hook`] (F35) |
//!
//! The plan's section 6 puts F1 to F14 and F35 into the module root
//! `subsystems/collision.rs`. The steps of 4b never edit a root file (INTERFACE
//! section 14), so they stand here, in the one file of this plan that exists;
//! the coordinator may move them (the module's items are all `pub` and
//! reached by path through [`CollisionEnv`]). The plan's rest ports F1, F2, F6
//! (helpers of this step), F8 to F11, F13 to F34 into the same file.
//!
//! Original globals: `D_8012AA40` is [`Collision::providers`](super::Collision::providers) (the original
//! keeps four function addresses per provider; the set is closed, T22),
//! `D_8012AAC4` is [`Collision::hit_owner`](super::Collision::hit_owner), `D_8012AE70` and `D_8012AE74`
//! are [`Collision::querier`](super::Collision::querier), `D_80132DD0` and `D_80132DD4` are
//! [`Collision::on_marker_hit`](super::Collision::on_marker_hit).
//!
//! Equivalence decisions:
//!
//! * A provider is an enum, and the original's four tests (segment, sweep,
//!   sphere, owner) are the arms of a `match`. The map's arms are
//!   [`GeometryWorld`]'s (`func_800BEF00`, `func_800BF0E0`, `func_800BF228`,
//!   `func_800BEB4C`). The cube props' arms are the plan's F16 to F18
//!   (`func_800CD23C`, `func_800CD3A8`, `func_800CD544`), which belong to the
//!   plan's rest: until it ports them, they are the up-calls of
//!   [`CubePropsQueries`], which the rest replaces by direct calls and removes
//!   (R-reach: a callee of the module's own is called directly once it is
//!   ported). The cube props have no owner getter: their hits have no owner.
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

use super::{CollisionProvider, CollisionQuerier, CollisionState, MarkerHitHook};
use crate::actors::framework::world::AssetRef;
use crate::world::spatial::{GeometryWorld, SurfaceFlags, TriangleHit};
use bt_core::math::vec3::Vec3;

/// The cube props' three queries (the plan's F16 to F18, `func_800CD23C`,
/// `func_800CD3A8`, `func_800CD544`): the up-calls the provider dispatch makes
/// for [`CollisionProvider::CubeProps`] until the plan's rest ports them.
pub trait CubePropsQueries {
    /// `func_800CD23C`: the segment against the props of the cubes it reaches.
    fn cube_props_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800CD3A8`: the sweep against the props of the cubes it reaches.
    fn cube_props_sweep_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        steps: i32,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `func_800CD544`: the sphere against the props of the cubes it reaches.
    fn cube_props_sphere_hit(
        &mut self,
        centre: &mut Vec3,
        radius: f32,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
}

/// The world this step's functions need (the plan's `CollisionEnv`, F,
/// preferred: one bound for the module). The plan's rest adds the bounds of
/// its own functions.
pub trait CollisionEnv: CollisionState + GeometryWorld + CubePropsQueries {}

impl<W: CollisionState + GeometryWorld + CubePropsQueries> CollisionEnv for W {}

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

/// F12 \[fixed; O6: the out-parameter becomes the returned pair\]. The mode
/// and the asker of the current querier.
#[doc(alias = "func_800CB854")]
pub fn querier<W: CollisionState>(world: &W) -> CollisionQuerier {
    world.collision().querier
}

/// F35 \[fixed\]. Stores the hook the query calls when it hits a marker, and
/// the argument it is called with. A NULL hook (`None`) stores no argument
/// either (the original stores both words; the equivalence decision above).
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

/// The state of the module in a form the queries' unit tests can build.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::player::PlayerSlot;
    use crate::subsystems::collision::{Asker, Collision};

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
    fn the_querier_and_the_owner_are_read_from_the_state() {
        let mut state = State(Collision::default());
        assert_eq!(querier(&state), CollisionQuerier::default());
        assert_eq!(hit_owner(&state), None);
        state.0.querier = CollisionQuerier {
            mode: CollisionQuerier::PLAYER,
            asker: Asker::Player(PlayerSlot(2)),
        };
        state.0.hit_owner = Some(AssetRef(9));
        assert_eq!(querier(&state).asker, Asker::Player(PlayerSlot(2)));
        assert_eq!(hit_owner(&state), Some(AssetRef(9)));
    }
}
