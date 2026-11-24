//! The timer alarm (`TimerAlarm`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/sounds.md` fills it in
//! its own step (nothing is ported here yet).

use bt_audio::sfx::SourceId;

/// T3. The alarm (`BaAlarm`, 2 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TimerAlarm {
    /// +0x00: the beeps' source [O4: tested `!= 0` by the free].
    pub source: Option<SourceId>,
    /// +0x01: set by the init \[O1: a literal 1; the free does not clear it\].
    pub active: bool,
}
