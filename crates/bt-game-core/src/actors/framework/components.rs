//! The typed ids of an actor's components (T3 of the interface plan of
//! wave 4a, decision A5 of stage F): each a newtype over the original's
//! non-zero handle, held by the actor as `Option<Id>` (the original's 0 is
//! `None`, one test for "none"). The pools behind them are ported with
//! their units; the framework only tests the ids and passes the actor on.

use std::num::NonZeroU16;

macro_rules! component_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub NonZeroU16);

        impl $name {
            /// The id of a stored handle; `None` for 0, the original's
            /// "none".
            pub fn from_raw(raw: u16) -> Option<Self> {
                NonZeroU16::new(raw).map(Self)
            }

            /// The handle as the original stores it; 0 for `None`.
            pub fn to_raw(id: Option<Self>) -> u16 {
                id.map_or(0, |id| id.0.get())
            }
        }
    };
}

component_id!(
    /// A controller of the actor animation pool (actor +0x8C).
    AnimationId
);
component_id!(
    /// A record of the floor pool (actor +0x8E).
    FloorRecordId
);
component_id!(
    /// A mesh-effect instance (actor +0x90); the pool is `world::mesh_fx`'s.
    MeshFxId
);
component_id!(
    /// A path follower (actor +0x7C, bits 11 to 0); the pool is
    /// `subsystems::paths`'s.
    PathFollowerId
);
component_id!(
    /// A respawn record (actor +0x94, bits 29 to 20).
    RespawnId
);
