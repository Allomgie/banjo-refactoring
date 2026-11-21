//! The dynamic camera: its header, the table of its modes, its update and
//! its spring (`core2/1EE9AB0.c`).
//!
//! Skeleton of wave 4b's step K0-D: the records `g3/dynamic.md` T1 to T5. The
//! spring (component 13) is in this file (the plan puts it in
//! `dynamic/spring.rs`, which the mapping's tree check does not allow). The
//! sixteen leaf components are 4d L1's records, provisional here. The functions
//! are ported by the rest of that plan.

use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::CameraCollision;
use crate::subsystems::camera::components::{
    CButtonTurn, Distance, Pitch, Roll, Sway, Target, Yaw,
};
use bt_core::math::vec3::Vec3;

/// FirstPersonView: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FirstPersonView {}

/// ReservedWord: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReservedWord {}

/// DeathCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeathCamera {}

/// DiveCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiveCamera {}

/// DollyCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DollyCamera {}

/// FixedPositionCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixedPositionCamera {}

/// JigCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JigCamera {}

/// PanCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanCamera {}

/// SplineCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SplineCamera {}

/// SpiralCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpiralCamera {}

/// StringCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StringCamera {}

/// TargetModeCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetModeCamera {}

/// WaypointList: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaypointList {}

// =================================================================== types

/// T1 \[fixed\]. The dynamic camera's mode (`s32` at +0x6C), the row of the
/// mode table `D_801247A0` [O2: a newtype; the value is stored and handed
/// to the leaves, and code tests it against literals]. Rows without a hook
/// keep their number; the names are the leaves' (4d).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DynamicMode(pub i32);

impl DynamicMode {
    pub const NONE: Self = Self(0);
    pub const SWIM: Self = Self(2);
    pub const FLY: Self = Self(3);
    pub const DIVE: Self = Self(4);
    /// The root's own row: only an update (`look_at_focus`).
    pub const LOOK_AT_FOCUS: Self = Self(5);
    pub const FIXED_POSITION: Self = Self(6);
    pub const PAN: Self = Self(8);
    pub const DIE: Self = Self(10);
    pub const CLIMB: Self = Self(12);
    pub const DOLLY: Self = Self(13);
    pub const SPLINE: Self = Self(14);
    /// No hooks; the string leaf is run for it (`report_distance`).
    pub const STRING: Self = Self(17);
    pub const SPIRAL: Self = Self(18);
    pub const PIVOT: Self = Self(19);
    pub const TARGET: Self = Self(20);
    pub const LEDGE: Self = Self(21);
    pub const BEE: Self = Self(22);
    pub const GLIDE: Self = Self(23);
    pub const SUB: Self = Self(24);
    pub const SUCK: Self = Self(25);
    pub const KAZOOIE_TORPEDO: Self = Self(26);
    /// The table's rows.
    pub const COUNT: usize = 27;
}

/// T2 \[fixed\]. Which of a row's three hooks runs [the table's columns 0, 1,
/// 2; R-hook: the hooks are code, `CameraWorld::run_camera_mode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeHook {
    Enter,
    Update,
    Exit,
}

/// T3 \[fixed\]. ROM content: the two halfwords of each row of `D_801247A0`
/// (+0xC: the C-button turn is allowed; +0xE: how the turn resets),
/// loaded by `bt_game` (R-1.10, Q-4b3-1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModeFlags {
    pub rows: Vec<ModeFlagRow>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeFlagRow {
    /// +0xC \[O1: only tested; kept as the halfword, ROM content\].
    pub turnable: i16,
    /// +0xE: 1 resets the pitch to the player's, 2 to the pitch component's
    /// default; other values reset nothing \[O2: the raw halfword\].
    pub reset: i16,
}

/// T4 \[fixed\]. The dynamic camera (`heap_alloc` by `func_80110424`, size the
/// header plus the 25 components, padded) [D-20, ARCHITECTURE §4.4: typed
/// components; the component pointers of +0x00 to +0x60 and the size table
/// `D_80124950` are the adapter's layout].
#[derive(Debug)]
pub struct DynamicCamera {
    // -- the header
    /// +0x64: the camera that owns it [the adapter derives the pointer from
    /// the slot; `owner()` returns it].
    pub owner: CameraRef,
    /// +0x68.
    pub player: PlayerSlot,
    /// +0x6C.
    pub mode: DynamicMode,
    /// +0x70 [O1: written with the caller's word truncated to a byte by
    /// `set_active` (the player camera's entry point 3 passes its caller's
    /// value); kept, predicate `is_active`].
    pub active: u8,
    /// +0x71 [O1: returned as the byte by `first_person()`].
    pub first_person: u8,
    /// +0x72 [O1: returned as the byte by `frozen()`].
    pub frozen: u8,
    /// +0x74, +0x80, +0x8C.
    pub position: Vec3,
    pub rotation: Vec3,
    pub velocity: Vec3,
    // -- the 25 components, in the order of the size table; the sixteen
    // leaf components have L1's types (R-field, P4-06: Q-4dL1-43; the
    // size functions are dropped, D-20)
    /// 0 (`nc/ba/1p`, 4d).
    pub first_person_view: FirstPersonView,
    /// 1 (`1EEF790`).
    pub sway: Sway,
    /// 2 (`1EEE680`).
    pub c_button: CButtonTurn,
    /// 3, 4 (4d).
    pub climb: ReservedWord,
    pub die: DeathCamera,
    /// 5 (`1EEEC40`).
    pub distance: Distance,
    /// 6 to 9 (4d).
    pub dive: DiveCamera,
    pub dolly: DollyCamera,
    pub fixed_position: FixedPositionCamera,
    pub fly: ReservedWord,
    /// 10 (`1EEC780`).
    pub collision: CameraCollision,
    /// 11 (4d).
    pub jig: JigCamera,
    /// 12 (`1EEBA50`).
    pub target: Target,
    /// 13 (this unit).
    pub spring: Spring,
    /// 14 (4d).
    pub pan: PanCamera,
    /// 15 (`1EEEF00`).
    pub pitch: Pitch,
    /// 16 to 18 (4d).
    pub pivot: ReservedWord,
    pub spline: SplineCamera,
    pub spiral: SpiralCamera,
    /// 19 (`1EEBEA0`).
    pub roll: Roll,
    /// 20 to 23 (4d).
    pub string: StringCamera,
    pub swim: ReservedWord,
    pub target_mode: TargetModeCamera,
    pub waypoint: WaypointList,
    /// 24 (`1EEC090`).
    pub yaw: Yaw,
}

/// T5 \[fixed\]. Component 13, the spring (0x8C bytes, `func_80111340` its
/// size) \[L1: every byte this unit touches is named\].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    /// +0x00 to +0x0C: four limits (`set_limits`); +0x08 and +0x0C are the
    /// speeds of `approach_linearly`.
    pub limits: [f32; 4],
    /// +0x10: cleared by `clear_vectors` only (Q-4b3-10: no reader here).
    pub unknown_10: Vec3,
    /// +0x24: the velocity.
    pub velocity: Vec3,
    /// +0x30, +0x34.
    pub stiffness: f32,
    pub damping: f32,
    /// +0x38: the target of the last step.
    pub last_target: Vec3,
    /// +0x44: cleared by `clear_vectors` only (Q-4b3-10).
    pub unknown_44: Vec3,
    /// +0x50: the position after the move (`check_overshoot`).
    pub moved_position: Vec3,
    /// +0x5C: the position at the frame's start.
    pub start_position: Vec3,
    /// +0x68: the frame's target.
    pub target: Vec3,
    /// +0x74: the last direction product; negative or a reversal places the
    /// camera back.
    pub last_dot: f32,
    /// +0x78: the flat speed of the profile.
    pub speed: f32,
    /// +0x7C to +0x84: the profile (`set_profile`, scaled by the character).
    pub profile: [f32; 3],
    /// +0x88: the height's velocity.
    pub height_velocity: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dynamic_modes_have_the_rows_of_the_mode_table() {
        assert_eq!(DynamicMode::COUNT, 27);
        let rows = [
            (DynamicMode::NONE, 0),
            (DynamicMode::SWIM, 2),
            (DynamicMode::FLY, 3),
            (DynamicMode::DIVE, 4),
            (DynamicMode::LOOK_AT_FOCUS, 5),
            (DynamicMode::FIXED_POSITION, 6),
            (DynamicMode::PAN, 8),
            (DynamicMode::DIE, 10),
            (DynamicMode::CLIMB, 12),
            (DynamicMode::DOLLY, 13),
            (DynamicMode::SPLINE, 14),
            (DynamicMode::STRING, 17),
            (DynamicMode::SPIRAL, 18),
            (DynamicMode::PIVOT, 19),
            (DynamicMode::TARGET, 20),
            (DynamicMode::LEDGE, 21),
            (DynamicMode::BEE, 22),
            (DynamicMode::GLIDE, 23),
            (DynamicMode::SUB, 24),
            (DynamicMode::SUCK, 25),
            (DynamicMode::KAZOOIE_TORPEDO, 26),
        ];
        for (mode, row) in rows {
            assert_eq!(mode, DynamicMode(row));
        }
    }
}
