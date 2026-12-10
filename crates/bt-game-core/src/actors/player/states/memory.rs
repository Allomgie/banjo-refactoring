//! The memories of the state families and of the drone modes (4d's §4.3).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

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

/// T12. The flight families' memory (0x20 bytes; `bs/bfly.c`, `bs/kaz/fly.c`; plan 4d/s3/fly.md T1).
/// The allocation leaves the block uninitialised; every reader follows a writer in the same
/// session, so the default stands for it \[A\].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlightMemory {
    /// +0x00 [O3: two views, the fly state's beak bomb cooldown and the recovery's hover time].
    pub countdown: f32,
    /// +0x04: where the beak bomb started.
    pub dive_start: Vec3,
    /// +0x10: the beak bomb's direction (a unit vector).
    pub dive_direction: Vec3,
    /// +0x1C [O1: the writers store 0 and 1]: a flap A queued during a climb.
    pub flap_queued: u8,
    // +0x1D to +0x1F: padding [O10].
}

impl StateMemory {
    /// The flight view of the block. The original reads the block as its own layout whatever it
    /// holds; every reader runs inside the session that allocated it \[A\].
    ///
    /// # Panics
    ///
    /// If the block is another family's.
    pub fn flight(&self) -> &FlightMemory {
        match self {
            StateMemory::Flight(memory) => memory,
            other => panic!("the flight's memory is read from {other:?}"),
        }
    }

    /// As [`StateMemory::flight`], to write.
    ///
    /// # Panics
    ///
    /// If the block is another family's.
    pub fn flight_mut(&mut self) -> &mut FlightMemory {
        match self {
            StateMemory::Flight(memory) => memory,
            other => panic!("the flight's memory is written in {other:?}"),
        }
    }
}

impl StateMemory {
    /// The vanish view of the block.
    ///
    /// # Panics
    ///
    /// If the block is another family's.
    pub fn vanish(&self) -> &VanishMemory {
        match self {
            StateMemory::Vanish(memory) => memory,
            other => panic!("the vanish's memory is read from {other:?}"),
        }
    }

    /// As [`StateMemory::vanish`], to write.
    ///
    /// # Panics
    ///
    /// If the block is another family's.
    pub fn vanish_mut(&mut self) -> &mut VanishMemory {
        match self {
            StateMemory::Vanish(memory) => memory,
            other => panic!("the vanish's memory is written in {other:?}"),
        }
    }
}

/// T13. The vanish mode's memory (0x1C bytes; `bs/drone/vanish.c`; the names are group S1's,
/// Q-4dS1-2).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VanishMemory {
    /// +0x00, +0x04: the two particle emitters (`func_800B53A4`'s results; the first is the one
    /// the vanish's sparkles spawn into last).
    pub emitters: [Option<EmitterId>; 2],
    /// +0x08: the sparkles' time, which only grows by a step times the speed.
    pub sparkle_time: f32,
    /// +0x0C: the sparkles' speed.
    pub sparkle_speed: f32,
    /// +0x10: the fixed-step countdown of the sparkle loop.
    pub sparkle_countdown: f32,
    // +0x14: touched by nobody (O10).
    /// +0x18: the phase that runs.
    pub phase: VanishPhase,
}

/// T14. The first person's memory (0x2A8 bytes). The fields are group S5's: the struct is
/// declared in `states::first_person` (wave 4d's step K-S5).
pub use super::first_person::FirstPersonMemory;

/// T15. The van's memory (0x14 bytes). The fields are group T1's: the struct is declared in
/// `transformations::van::states` (wave 4d's unit t1/van).
pub use crate::actors::transformations::van::states::VanMemory;

/// T16. The drone's memory (0x34 bytes): only the mode `bs/drone/xform.c` (the change of
/// transformation) allocates one, so it is a struct, not an enum. Owner: group S1. The five
/// setters of the original (`func_808003BC`, `func_808003CC`, `func_808003DC`, `func_80800704`,
/// `func_80800714`) are one store each: the fields carry their names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DroneMemory {
    /// +0x00, +0x04: two particle emitters.
    pub emitters: [Option<EmitterId>; 2],
    pub spiral_time: f32, // +0x08
    #[doc(alias = "func_808003BC_bsdronexform")]
    pub spiral_speed: f32, // +0x0C (P2-118)
    pub spiral_countdown: f32, // +0x10
    #[doc(alias = "func_808003DC_bsdronexform")]
    pub sparkle_size: f32, // +0x14 (P2-118)
    #[doc(alias = "func_808003CC_bsdronexform")]
    pub spiral_radius: f32, // +0x18
    pub spiral_active: bool, // +0x1C [O1] (P2-118)
    pub elapsed: f32,     // +0x20
    #[doc(alias = "func_80800714_bsdronexform")]
    pub scale: f32, // +0x24
    #[doc(alias = "func_80800704_bsdronexform")]
    pub wobble: f32, // +0x28
    pub start_height: f32, // +0x2C
    pub target_transformation: u8, // +0x30 (`func_800A33F8`'s result; P2-118)
    /// +0x31: the transformation when the mode began (`func_800A3274`).
    pub from_transformation: u8,
    pub phase: TransformPhase, // +0x32: the phase that runs (P2-118; S1 types it)
}

/// S1 `drone_transform.md`: the transform mode's phase (the literals 0 to 9 \[O2\]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TransformPhase(pub i8);

/// S1 `drone_transform.md`: the vanish mode's phase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct VanishPhase(pub u8);
