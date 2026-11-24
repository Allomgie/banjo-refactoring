//! The health of the transformations and of the slots.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/vitals.md` fills it in
//! its own step (nothing is ported here yet).

/// T32. Current and highest health of one transformation (3 bytes of `D_8011B640`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealthEntry {
    /// +0x00: the icon the health display shows for the transformation (`func_800D5210`).
    pub hud_icon: u8,
    pub current: u8, // +0x01
    pub max: u8,     // +0x02
}

/// The health of every transformation (`D_8011B640`, 21 entries of 3 bytes: the icons are ROM
/// content, the healths game state) and the shared-health switch (`D_8012B420`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthTable {
    /// Indexed by the transformation id; the init writes entries 0 to 0x13.
    pub entries: [HealthEntry; HealthTable::ENTRIES],
    /// `D_8012B420`: Banjo and Kazooie apart share one health [O1: the setter stores the
    /// argument as it is].
    pub shared: i32,
    /// `D_80127092` (byte 2 of the ui's `D_80127090`): damage is refused (Q-4c2-5).
    pub damage_blocked: u8,
}
impl HealthTable {
    pub const ENTRIES: usize = 21;
}

/// The healths of a deathmatch, per slot (`D_80135530`: current and highest, `s16` each).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotHealth {
    pub current: i16,
    pub max: i16,
}
