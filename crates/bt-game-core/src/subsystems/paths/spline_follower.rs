//! `subsystems::paths::spline_follower` (TU `su/spline.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l8/spline_follower.md` fills it.

/// T19. A follower of a spline with its own key data (`su/spline.c`: a header of 0x8C bytes and the
/// channels behind it). Owner: group L8. Held by the pod's node camera (L1, P4-13) and the kinds of
/// wave 5. The channels are owned `Vec`s, the offsets disappear (D-20). The fields and the methods
/// are the owner's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplineFollower {}
