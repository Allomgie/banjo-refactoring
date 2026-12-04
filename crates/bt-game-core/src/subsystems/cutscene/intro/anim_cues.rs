//! `subsystems::cutscene::intro::anim_cues` (TU `in/antab.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l2/anim_cues.md` fills it.

/// T11. A cue character: the index into the ROM list of cue lists (`D_80806D5C`); the holder's `None` is 0.
/// Declared by `l2/anim_seq` because its slots hold one; unit 3 (`l2/anim_cues`) adds its methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CueCharacter(pub i32);

/// T14. The index of a shake preset row (a code literal at every push).
/// Declared by `l2/anim_seq` because its cue actions hold one; unit 3 (`l2/anim_cues`) adds its constants and methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShakePreset(pub i32);
