//! The squash (`Squash`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/pose.md` fills it in
//! its own step (nothing is ported here yet).

/// T3. The squash (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Squash {
    /// +0x00: the spring-back's step whose sound was started (the time in steps).
    pub step: u8,
    pub state: SquashState, // +0x01 [O2]
    /// +0x02: how the model is squashed (1 flat, 2 sideways; others nothing) \[O2: stored as it comes\].
    pub kind: u8,
    pub time: f32, // +0x04
    /// +0x08: 0 flat to 1 the full model.
    pub scale: f32,
}

/// T4. The squash's state \[O2: the setter's switch has three cases and stores any value\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SquashState(pub u8);
impl SquashState {
    pub const IDLE: Self = Self(1);
    pub const SQUASHED: Self = Self(2);
    pub const SPRINGING_BACK: Self = Self(3);
}

/// T5. The spring-back's sounds (`D_808006B0_basquash`, `D_808006C4_basquash`: ROM content).
#[derive(Clone, Debug, Default)]
pub struct SquashSounds {
    /// The script that sets up the source (`D_808006B0_basquash`).
    pub source_script: Vec<i16>,
    /// The step scripts, one every six halfwords (`D_808006C4_basquash`);
    /// a step starts at its offset and runs to its end marker.
    pub step_scripts: Vec<i16>,
}
