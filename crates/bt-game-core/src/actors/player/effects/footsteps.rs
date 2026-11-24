//! The footsteps (`Footsteps`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/footsteps.md` fills it in
//! its own step (nothing is ported here yet).

/// T1. The footsteps (0xC bytes), the interface's `Footsteps<W>`: generic,
/// because the record it holds stores two hooks of the holder (R-hook, P2-94).
pub struct Footsteps<W> {
    /// +0x00: the step record \[O4: created by the init\].
    pub effect: Option<Box<StepSounds<W>>>,
    /// +0x04: the kind of the last step (the model point of the splash).
    pub kind: i8,
    /// +0x08: the steps' volume (passed on to the record).
    pub volume: f32,
}

impl<W> Default for Footsteps<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            effect: Default::default(),
            kind: Default::default(),
            volume: Default::default(),
        }
    }
}

/// 4d L5's T1 `StepSounds<W>` (the record of `fx/step`, 0x28 bytes, boxed;
/// stand-in: L5 declares it). The block holds it (P2-94).
pub struct StepSounds<W> {
    pub on_step: Option<StepHook<W>>,
    pub on_step_argument: i32,
    pub on_splash: Option<StepHook<W>>,
    pub on_splash_argument: i32,
}

/// The record's hook (4d L5's T2): the record, the surface, the hook's argument (the slot).
pub type StepHook<W> = fn(&mut W, &mut StepSounds<W>, StepSurface, i32);

/// 4d L5's T3 (stand-in): the surface a step lands on \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepSurface(pub i32);
