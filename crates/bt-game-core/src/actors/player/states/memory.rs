//! The memories of the state families and of the drone modes (4d's §4.3).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// T11. What a state family keeps in the block it allocates (`_bastatemem_entrypoint_0`)
/// \[O2: closed; five allocations in the whole game, four layouts\]. One variant per layout;
/// the variant's struct is its owner's.
#[derive(Clone, Debug, PartialEq)]
pub enum StateMemory {
    /// 0x20 bytes: `bs/bfly.c` and `bs/kaz/fly.c` (class 9). Owner: group S3.
    Flight(FlightMemory),
    /// 0x1C bytes: the drone mode `bs/drone/vanish.c`. Owner: group S1.
    Vanish(VanishMemory),
    /// 0x2A8 bytes: `bs/firstp.c` (class 5). Owner: group S5. Boxed for its size.
    FirstPerson(Box<FirstPersonMemory>),
    /// 0x14 bytes: `bs/van.c` (class 13). Owner: group T1.
    Van(VanMemory),
}

/// T12. The flight families' memory (0x20 bytes). The fields are group S3's; found so far:
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlightMemory {
    pub flap_cooldown: f32,    // +0x00
    pub unknown_04: [u8; 0xC], // +0x04 to +0x0F
    pub dive_direction: Vec3,  // +0x10
    pub flap_queued: u8,       // +0x1C
}

/// T13. The vanish mode's memory (0x1C bytes). The fields are group S1's; found so far:
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VanishMemory {
    /// +0x00, +0x04: two particle emitters (`func_800B53A4`'s result).
    pub emitters: [Option<EmitterId>; 2],
    pub unknown_08: [f32; 3], // +0x08, +0x0C, +0x10
    pub unknown_14: u32,      // +0x14
    pub unknown_18: u8,       // +0x18
}

/// T14. The first person's memory (0x2A8 bytes). The fields are group S5's; other groups
/// read none of them. Found so far: the opponents' slots at +0x64 and +0x68, the
/// movement's mode at +0x19C.
#[derive(Clone, Debug, PartialEq)]
pub struct FirstPersonMemory {
    pub unknown_000: [u8; 0x64],
    pub opponent: PlayerSlot,    // +0x64 (`_bsfirstp_entrypoint_28`)
    pub opponent_of: PlayerSlot, // +0x68
    pub unknown_06c: [u8; 0x130],
    pub movement_mode: i32, // +0x19C
    pub unknown_1a0: [u8; 0x108],
}

/// T15. The van's memory (0x14 bytes). The fields are group T1's; found so far:
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VanMemory {
    pub unknown_00: u32, // +0x00
    pub target: Vec3,    // +0x04
    pub unknown_10: u32, // +0x10
}

/// T16. The drone's memory (0x34 bytes): only the mode `bs/drone/xform.c` (the change of
/// transformation) allocates one, so it is a struct, not an enum. Owner: group S1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DroneMemory {
    /// +0x00, +0x04: two particle emitters.
    pub emitters: [Option<EmitterId>; 2],
    pub spiral_time: f32,          // +0x08
    pub spiral_speed: f32,         // +0x0C (P2-118)
    pub spiral_countdown: f32,     // +0x10
    pub sparkle_size: f32,         // +0x14 (P2-118)
    pub spiral_radius: f32,        // +0x18
    pub spiral_active: bool,       // +0x1C [O1] (P2-118)
    pub elapsed: f32,              // +0x20
    pub scale: f32,                // +0x24
    pub wobble: f32,               // +0x28
    pub start_height: f32,         // +0x2C
    pub target_transformation: u8, // +0x30 (`func_800A33F8`'s result; P2-118)
    /// +0x31: the transformation when the mode began (`func_800A3274`).
    pub from_transformation: u8,
    pub phase: i8, // +0x32: the phase that runs (P2-118; S1 types it)
}

/// S1 `drone_transform.md`: the vanish mode's phase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VanishPhase(pub u8);
