//! The impact shake.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/sounds.md` fills it in
//! its own step (nothing is ported here yet).

/// T6. The shake's tables (`D_80800100_bashake`: five strengths of three
/// floats; `D_8080013C_bashake`: six durations of two; ROM content).
#[derive(Clone, Debug, Default)]
pub struct ShakeTables {
    /// The shake's amplitude and the rumble's start and end strength.
    pub strengths: Vec<[f32; 3]>,
    /// The shake's decay and the rumble's time.
    pub durations: Vec<[f32; 2]>,
}
