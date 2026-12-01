//! `subsystems::effects::mumbo_magic::effect`: declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l5/mumbo_magic.md` fills it.

/// T21. The sparkles of a Mumbo spell (`su/mumbofx.c`: a header of 0x64 bytes and `count` sparkles of
/// 0x2C bytes, in an extra data block of an actor). Owner: group L5. Held by the spells of the
/// transformations (T2, T3) and the kinds of wave 5. The fields and the methods are the owner's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MagicEffect {}

/// The strength of a magic effect's screen tint (L5 `mumbo_magic.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TintStrength(pub i32);
