//! `subsystems::paths::timed_spline` (TU `su/splinet.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l8/timed_spline.md` fills it.

/// T20. A follower of a spline whose keys have times (`su/splinet.c`: a header of 0x5C bytes). Owner:
/// group L8. Held by the pod's node camera (L1, P4-13) and the kinds of wave 5. The fields and the
/// methods are the owner's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimedSpline {}

/// The flag bits of a timed spline's key (L8 `timed_spline.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KeyFlags(pub i16);
