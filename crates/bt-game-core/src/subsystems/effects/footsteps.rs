//! `subsystems::effects::footsteps` (TU `fx/step.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l5/footsteps.md` fills it.

/// T23. The footstep sounds of one walker (the record of `fx/step`, 0x28 bytes, boxed). Owner: group
/// L5 (wave 4c's K0-D declared it as a stand-in in `actors::player::effects::footsteps`, which
/// re-exports it, with these fields). Held by the player's `Footsteps<W>` block (4c group 5; P2-94).
/// Generic over the world: it stores two functions of the holder (R-hook).
pub struct StepSounds<W> {
    pub on_step: Option<StepHook<W>>,
    pub on_step_argument: i32,
    pub on_splash: Option<StepHook<W>>,
    pub on_splash_argument: i32,
}

/// The record's hook (T23's hook): the record, the surface, the hook's argument (the slot).
pub type StepHook<W> = fn(&mut W, &mut StepSounds<W>, StepSurface, i32);

/// The surface a step lands on \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepSurface(pub i32);
