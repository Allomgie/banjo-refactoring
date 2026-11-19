//! The single-bit setters, the territory test, the marker's sync with the
//! actor and the shadow request (`core2/1EDC7B0.c`): wave 4a, group 1
//! (`rotation_flags_floor.md`, §6). The kind's flag test is in
//! [`kind`](super::kind) ([`KindFlags::has`](super::kind::KindFlags::has)).
//!
//! Step K0-g1 ports `func_80102FDC` ([`Actor::set_scale`]), `func_80103110`
//! ([`Actor::set_active`]) and `func_80103014` ([`sync_marker_rotation`]).
//! The other functions of the TU are later steps'.
//!
//! - **\[E\]** The original's `set` parameter of `func_80103110` is only
//!   tested (O1); the port takes a `bool`.

use super::array::{Actor, ActorIndex};
use super::markers::place;
use super::world::{ActorWorld, EngineWorld, PendingFramework, SpatialWorld, TriggerWorld};

impl Actor {
    /// Sets the actor's scale (the float at +0x38).
    #[doc(alias = "func_80102FDC")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    /// Sets or clears the active bit of the activity word (bit 14).
    #[doc(alias = "func_80103110")]
    pub fn set_active(&mut self, active: bool) {
        self.activity.set_active(active);
    }
}

/// Moves the actor's marker to the actor: its position, and its rotation
/// wrapped into `[0, 360]` ([`place`]).
///
/// # Panics
///
/// If the actor has no marker (the original passes the NULL pointer on), and
/// as [`place`].
#[doc(alias = "func_80103014")]
pub fn sync_marker_rotation<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + PendingFramework + SpatialWorld + TriggerWorld + EngineWorld,
{
    let this = world.actors().get(actor);
    let marker = this.marker.expect("the actor has a marker");
    let (position, rotation) = (this.position, this.rotation);
    place(world, marker, &position, &rotation);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_is_stored_and_the_active_bit_is_bit_14() {
        let mut actor = Actor::default();
        actor.set_scale(2.5);
        assert_eq!(actor.scale, 2.5);
        actor.activity.0 = 0xFFFF_FFFF;
        actor.set_active(false);
        assert_eq!(actor.activity.0, !(1u32 << 14));
        actor.set_active(true);
        assert_eq!(actor.activity.0, 0xFFFF_FFFF);
        actor.activity.0 = 0;
        actor.set_active(true);
        assert_eq!(actor.activity.0, 0x4000);
    }
}
