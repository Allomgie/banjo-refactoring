//! `subsystems::cutscene::intro::cue_drivers` (TU `in/drv_audio.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the 4d plans of group L2 fills it.

/// T18. Where a sound cue plays (the third word of `indrv_audio_entrypoint_0`).
/// Declared by `l2/anim_seq` because its cue actions hold one; unit 3 (`l2/anim_cues`) adds its constants and methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioTarget(pub i32);

/// T20. An effect cue: 0 to 30 a row of the code table; others nothing.
/// Declared by `l2/anim_seq` because its cue actions hold one; unit 3 (`l2/anim_cues`) adds its methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FxCue(pub u32);

/// T21. A light command: the light in the high half, the operation in the low half.
/// Declared by `l2/anim_seq` because its cue actions hold one; unit 3 (`l2/anim_cues`) adds its methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightCommand(pub u32);
