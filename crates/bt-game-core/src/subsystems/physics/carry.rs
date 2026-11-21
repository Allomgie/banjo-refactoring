//! Carrying on moving platforms: the surface attachments and the carry slots
//! (`core2/1EB2130.c`, `core2/1EC2540.c` part).
//!
//! Skeleton of wave 4b's step K0-D: the constant `g2/physics.md` T5, the size
//! of a block of attachments, which
//! [`Physics::attachments`](super::Physics::attachments) uses. The functions
//! (F1 to F15) are ported by the rest of that plan.

/// The records of a block of surface attachments (T5, R-4.11 and G6): the
/// callers pass a player's slot, 0 to 3.
pub const ATTACHMENTS_PER_BLOCK: usize = 4;
