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
component_id!(
    /// A block of bone matrices (marker +0x10; the shared animations'
    /// slot +0x00): the original's non-zero `s16` handle of
    /// `func_800AE020`. Declared with group 1's world traits (wave 4a,
    /// `animation.md` T-W1).
    BoneMatricesId
);
component_id!(
    /// A surface attachment block (actor +0x80). The pool is
    /// `subsystems::physics`'s (4b, `core2/1EB2130.c`); group 1 of wave 4a
    /// keeps only the id.
    SurfaceAttachmentId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_none_and_every_other_handle_round_trips() {
        assert_eq!(AnimationId::from_raw(0), None);
        assert_eq!(AnimationId::to_raw(None), 0);
        for raw in [1, 2, 0x7FFF, 0x8000, 0xFFFF] {
            let id = BoneMatricesId::from_raw(raw);
            assert_eq!(BoneMatricesId::to_raw(id), raw);
            assert_eq!(
                SurfaceAttachmentId::to_raw(SurfaceAttachmentId::from_raw(raw)),
                raw
            );
            assert_eq!(RespawnId::to_raw(RespawnId::from_raw(raw)), raw);
            assert_eq!(PathFollowerId::to_raw(PathFollowerId::from_raw(raw)), raw);
            assert_eq!(FloorRecordId::to_raw(FloorRecordId::from_raw(raw)), raw);
            assert_eq!(MeshFxId::to_raw(MeshFxId::from_raw(raw)), raw);
        }
    }

    #[test]
    fn an_id_keeps_the_original_s_handle_value() {
        assert_eq!(AnimationId::from_raw(7).map(|id| id.0.get()), Some(7));
        assert_eq!(
            BoneMatricesId::from_raw(0xFFFF).map(|id| id.0.get()),
            Some(0xFFFF)
        );
    }
}
