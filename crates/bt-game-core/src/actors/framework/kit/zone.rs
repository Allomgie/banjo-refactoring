//! `su/baddie/zone.c` (an actor's environment zone): wave 4a, group 3
//! (`search_links.md`).
//!
//! The map has environment zones (`SceneWorld`: a zone model the world
//! keeps, 4b); an actor knows the zone it is in as one byte of its
//! presentation word (bits 31 to 24, [`PresentationFlags::environment_zone`]).
//! **Step K0-g3 ports both functions of the TU:**
//!
//! - [`refresh_environment_zone`] (`subaddiezone_entrypoint_0`) looks the
//!   zone of the actor's position up again, keeping the old one while it still
//!   holds the position, unless the actor keeps its zone (territory bit 18,
//!   [`TerritoryFlags::keeps_environment_zone`], Q-g3-6);
//! - [`environment_zone_flag`] (`subaddiezone_entrypoint_1`) reads the flag of
//!   the actor's zone in the frame's zone set.
//!
//! **Equivalence decisions.**
//!
//! - Where the original makes two calls (the first fetches the zone model the
//!   second works on: `func_800BEC28(0)` and `_glzone_entrypoint_5`, or
//!   `func_800BEC1C()` and `_glzone_entrypoint_4`), the port makes one
//!   up-call ([`SceneWorld::environment_zone_at`],
//!   [`SceneWorld::environment_zone_flag`]); the adapter logs both stubs.
//! - \[D\] The decompilation declares `subaddiezone_entrypoint_1` as returning
//!   nothing. The assembly of the pinned build leaves the callee's result in
//!   the return register and returns it, so the port returns it: the zone's
//!   flag byte.
//! - The bridge: [`refresh_environment_zone`] replaces
//!   `PhysicsWorld::refresh_environment_zone`; the manager's update calls
//!   it.
//!
//! [`PresentationFlags::environment_zone`]: crate::actors::framework::flags::PresentationFlags::environment_zone
//! [`TerritoryFlags::keeps_environment_zone`]: crate::actors::framework::flags::TerritoryFlags::keeps_environment_zone

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::world::{ActorWorld, SceneWorld};

/// Looks the actor's environment zone up again from its position and keeps
/// the old zone while it still holds the position; does nothing for an actor
/// that keeps its zone.
#[doc(alias = "subaddiezone_entrypoint_0")]
pub fn refresh_environment_zone<W: ActorWorld + SceneWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    if this.territory.keeps_environment_zone() {
        return;
    }
    let (position, previous) = (this.position, this.presentation.environment_zone());
    let zone = world.environment_zone_at(&position, previous);
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_environment_zone(zone);
}

/// The flag of the actor's environment zone in the frame's zone set (the
/// zone byte indexes the set).
#[doc(alias = "subaddiezone_entrypoint_1")]
pub fn environment_zone_flag<W: ActorWorld + SceneWorld>(world: &mut W, actor: ActorIndex) -> u8 {
    let zone = world.actors().get(actor).presentation.environment_zone();
    world.environment_zone_flag(zone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorId, KindRef};
    use crate::actors::framework::world::Framework;
    use bt_core::math::vec3::Vec3;

    /// A world with one actor; the zone model answers `zone_at` for any
    /// position and `flag` for any zone, and logs its calls.
    #[derive(Default)]
    struct Zones {
        framework: Framework,
        zone_at: u8,
        flag: u8,
        log: Vec<String>,
    }

    impl ActorWorld for Zones {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &crate::actors::framework::kind::ActorInfo<Self> {
            unreachable!("the zone asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the zone asks no kind")
        }
    }

    impl SceneWorld for Zones {
        k0d_map_has_lens_flare_unreached!("the K0-D additions");
        k0d_scene_world_stubs!("the K0-D additions");
        unreached_scene_extras!("the zone queries of kit::zone");
        fn map_has_zones(&mut self) -> bool {
            unreachable!("the zone does not ask whether the map has zones")
        }
        fn environment_zone_at(&mut self, position: &Vec3, previous: u8) -> u8 {
            self.log
                .push(format!("at {} {} {}", position.x, previous, self.zone_at));
            self.zone_at
        }
        fn environment_zone_flag(&mut self, zone: u8) -> u8 {
            self.log.push(format!("flag {zone}"));
            self.flag
        }
    }

    fn world() -> Zones {
        let mut world = Zones::default();
        let actor = Actor {
            position: Vec3::new(5.0, 6.0, 7.0),
            ..Actor::default()
        };
        world.framework.actors = Actors::from_actors(vec![actor]);
        world
    }

    #[test]
    fn the_zone_is_looked_up_again_from_the_position_and_stored_in_the_top_byte() {
        let mut world = world();
        world.zone_at = 0x42;
        world.framework.actors.get_mut(ActorIndex(0)).presentation.0 = 0x1100_00FF;
        refresh_environment_zone(&mut world, ActorIndex(0));
        let actor = world.framework.actors.get(ActorIndex(0));
        assert_eq!(actor.presentation.0, 0x4200_00FF);
        assert_eq!(world.log, ["at 5 17 66"]);
    }

    #[test]
    fn an_actor_that_keeps_its_zone_is_not_asked() {
        let mut world = world();
        world
            .framework
            .actors
            .get_mut(ActorIndex(0))
            .territory
            .set_keeps_environment_zone(true);
        refresh_environment_zone(&mut world, ActorIndex(0));
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_flag_is_the_zone_sets_answer_for_the_actors_zone() {
        let mut world = world();
        world.flag = 9;
        world
            .framework
            .actors
            .get_mut(ActorIndex(0))
            .presentation
            .set_environment_zone(0x33);
        assert_eq!(environment_zone_flag(&mut world, ActorIndex(0)), 9);
        assert_eq!(world.log, ["flag 51"]);
    }
}
