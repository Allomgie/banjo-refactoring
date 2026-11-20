//! `su/baddie/sect.c` (an actor and the map's sections): wave 4a, group 3
//! (`search_links.md`, rows C21 to C23).
//!
//! An actor that belongs to a section of the map is hidden, disabled or
//! released while its section is not loaded and restored when it is
//! ([`follow_section`]), asks which section its position lies in
//! ([`section_of`]) and casts a ray against its section's models
//! ([`probe_section_floor`]).
//!
//! - `subaddiesect_entrypoint_0` is [`follow_section`];
//! - `subaddiesect_entrypoint_1` is [`section_of`];
//! - `subaddiesect_entrypoint_2` is [`probe_section_floor`].
//!
//! **Equivalence decisions.**
//!
//! - The options are the caller's bit set ([`SectionOptions`], O2), tested
//!   one by one in the original's order.
//! - Section not loaded: release the resources (option 1, and only if the
//!   actor's resources are acquired), clear the marker's collidable bit
//!   (option 2), clear the prop flag (option 4), clear the actor's visible
//!   bit (option 8). Loaded: set collidable (2), set the prop flag (4), then
//!   with option 8: start the fade-in if option 0x10 is given and the actor
//!   is not visible yet, and set visible.
//! - The resources are released by the ported
//!   [`release_resources`] (`func_8010381C`), through the world's
//!   [`ResourceWorld`] bounds.
//! - \[D\] `subaddiesect_entrypoint_1` is declared without a return in the C;
//!   the assembly returns the section query's result in `$v0`.
//! - The cast of [`probe_section_floor`] runs from 100 above the actor to 100
//!   below with the actor's collision filter. On a hit with `snap_to_floor`
//!   the actor's height becomes the hit point's and, when
//!   [`slope_pitch_and_roll`] succeeds, its pitch and roll follow the floor's
//!   slope for the actor's yaw; on any hit the floor is stored in the actor
//!   ([`store_floor_hit`]) with the triangle's flags.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::floor::store_floor_hit;
use crate::actors::framework::markers::{clear_prop_flag, set_collidable, set_prop_flag};
use crate::actors::framework::resources::{ResourceWorld, release_resources};
use crate::actors::framework::world::{ActorWorld, PendingFramework, SpatialWorld};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::slope_pitch_and_roll;
use bt_core::math::vec3::Vec3;

/// What [`follow_section`] does to the actor, as a bit set of the caller
/// (O2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectionOptions(pub u32);

impl SectionOptions {
    /// Release the actor's resources while the section is not loaded.
    pub const RELEASE_RESOURCES: SectionOptions = SectionOptions(0x01);
    /// Make the actor's marker collidable while the section is loaded (and
    /// not while it is not).
    pub const COLLISION: SectionOptions = SectionOptions(0x02);
    /// Set the prop flag while the section is loaded (clear it while not).
    pub const PROP_FLAG: SectionOptions = SectionOptions(0x04);
    /// Show the actor while the section is loaded (hide it while not).
    pub const VISIBILITY: SectionOptions = SectionOptions(0x08);
    /// With [`VISIBILITY`](Self::VISIBILITY): fade the actor in when it
    /// becomes visible.
    pub const FADE_IN: SectionOptions = SectionOptions(0x10);

    /// Whether the set has the option (any of its bits).
    pub fn has(self, option: SectionOptions) -> bool {
        self.0 & option.0 != 0
    }
}

/// Applies the options to the actor according to whether the section holds
/// this frame's point; returns whether it does.
///
/// # Panics
///
/// If the actor has no marker or no prop where an option needs them.
#[doc(alias = "subaddiesect_entrypoint_0")]
pub fn follow_section<W>(
    world: &mut W,
    actor: ActorIndex,
    section: i32,
    options: SectionOptions,
) -> bool
where
    W: ResourceWorld + SpatialWorld,
{
    if world.section_holds_point(section) {
        enter_loaded_section(world, actor, options);
        true
    } else {
        leave_unloaded_section(world, actor, options);
        false
    }
}

/// The options of a section that is not loaded.
fn leave_unloaded_section<W>(world: &mut W, actor: ActorIndex, options: SectionOptions)
where
    W: ResourceWorld,
{
    if options.has(SectionOptions::RELEASE_RESOURCES)
        && world.actors().get(actor).territory.resources_acquired()
    {
        release_resources(world, actor);
    }
    if options.has(SectionOptions::COLLISION) {
        set_collidable(world, actor, false);
    }
    if options.has(SectionOptions::PROP_FLAG) {
        clear_prop_flag(world, actor);
    }
    if options.has(SectionOptions::VISIBILITY) {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_visible(false);
    }
}

/// The options of a section that is loaded.
fn enter_loaded_section<W>(world: &mut W, actor: ActorIndex, options: SectionOptions)
where
    W: ActorWorld + PendingFramework,
{
    if options.has(SectionOptions::COLLISION) {
        set_collidable(world, actor, true);
    }
    if options.has(SectionOptions::PROP_FLAG) {
        set_prop_flag(world, actor);
    }
    if options.has(SectionOptions::VISIBILITY) {
        let this = world.actors_mut().get_mut(actor);
        if options.has(SectionOptions::FADE_IN) && !this.lifecycle.visible() {
            this.start_fade_in();
        }
        this.lifecycle.set_visible(true);
    }
}

/// The map section whose box holds the actor's position; -1 for none (the
/// section query's result as it is).
#[doc(alias = "subaddiesect_entrypoint_1")]
pub fn section_of<W>(world: &mut W, actor: ActorIndex) -> i32
where
    W: ActorWorld + SpatialWorld,
{
    let position = world.actors().get(actor).position;
    world.section_at(&position)
}

/// Casts from 100 above the actor to 100 below against the models of a
/// section, with the actor's collision filter; on a hit stores the floor in
/// the actor, and with `snap_to_floor` puts the actor on the hit point and
/// turns its pitch and roll to the slope. Whether the cast hit.
///
/// # Panics
///
/// As [`slope_pitch_and_roll`] and [`store_floor_hit`].
#[doc(alias = "subaddiesect_entrypoint_2")]
pub fn probe_section_floor<W>(
    world: &mut W,
    actor: ActorIndex,
    section: i32,
    snap_to_floor: bool,
) -> bool
where
    W: ActorWorld + SpatialWorld,
{
    let this = world.actors().get(actor);
    let (position, filter) = (this.position, this.collision_filter);
    let mut from = position;
    from.y += 100.0;
    let mut to = position;
    to.y -= 100.0;
    let mut normal = Vec3::default();
    let Some(hit) =
        world.section_segment_hit(section, &from, &mut to, &mut normal, SurfaceFlags(filter))
    else {
        return false;
    };
    if snap_to_floor {
        let this = world.actors_mut().get_mut(actor);
        this.position.y = to.y;
        let mut tilt = Vec3::default();
        if slope_pitch_and_roll(&mut tilt, &normal, this.rotation.y, 1.0) {
            this.rotation.x = tilt.x;
            this.rotation.z = tilt.z;
        }
    }
    store_floor_hit(world, actor, &normal, &to, hit.triangle.flags.0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_is_in_the_set_by_its_bit() {
        let options = SectionOptions(0x0A);
        assert!(options.has(SectionOptions::COLLISION));
        assert!(options.has(SectionOptions::VISIBILITY));
        assert!(!options.has(SectionOptions::RELEASE_RESOURCES));
        assert!(!options.has(SectionOptions::PROP_FLAG));
        assert!(!options.has(SectionOptions::FADE_IN));
        assert!(!SectionOptions(0).has(SectionOptions::COLLISION));
    }
}
