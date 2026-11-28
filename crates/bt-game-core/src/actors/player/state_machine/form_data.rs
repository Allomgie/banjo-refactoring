//! The per-transformation tables (`FormData`, `ba/data`, `overlays/ba/data.c`) and the form
//! profiles.
//!
//! This step (4c K0-a) ports [`death_track`] (`badata_entrypoint_16`), the music track of a
//! player's death: a literal of the code. Step K1a adds [`riding_state`]. The look-ups of the
//! tables belong to later steps.

use crate::actors::player::DroneMode;
use crate::actors::player::PlayerStateId;
use crate::actors::player::PlayersState;

/// form_data T10. The tables of `ba/data` and the drone's mode table: ROM content.
pub struct FormData {
    pub drone_mode_takes_hits: [u8; DroneMode::COUNT], // `D_80800630_badrone`
    pub step_sound_sets: Vec<Vec<StepSound>>, // `D_80801060` to `D_808010B0`, `D_80801278` to `D_80801288`
    pub step_sounds: [StepSoundList; FormProfile::COUNT], // `D_808010C8`
    pub step_sounds_alternate: [StepSoundList; FormProfile::COUNT], // `D_80801298`
    pub knocked_states: [i16; FormProfile::COUNT], // `D_80801448`
    pub resting_states: [i16; FormProfile::COUNT], // `D_80801490`
    pub falling_states: [i16; FormProfile::COUNT], // `D_808014D8`
    pub jumping_states: [i16; FormProfile::COUNT], // `D_80801520`
    pub hurt_states: [HurtStates; FormProfile::COUNT], // `D_80801568`
    pub walks_on_ground: [u8; FormProfile::COUNT], // `D_80801640`
    pub turns_in_rest: [u8; FormProfile::COUNT], // `D_80801664`
    pub fall_die: [FallDieProfile; FormProfile::COUNT], // `D_80801718`
    pub fired: [StateAnimation; FormProfile::COUNT], // `D_80801958`
    pub walk: [StateAnimation; FormProfile::COUNT], // `D_80801A78`
    pub transform: [StateAnimation; FormProfile::COUNT], // `D_80801B98`
    pub transform_end: [StateAnimation; FormProfile::COUNT], // `D_80801CB8`
    pub look: [StateAnimation; FormProfile::COUNT], // `D_80801DD8`
    pub bubbled: [StateAnimation; FormProfile::COUNT], // `D_80801EF8`
    pub bitten: [StateAnimation; FormProfile::COUNT], // `D_80802018`
    pub rest_locked: [StateAnimation; FormProfile::COUNT], // `D_80802138`
    pub rest_listening: [StateAnimation; FormProfile::COUNT], // `D_80802258`
    pub rest_waiting: [StateAnimation; FormProfile::COUNT], // `D_80802378`
    pub slide: [AnimationPair; FormProfile::COUNT], // `D_80802498`
    pub jump: [JumpProfile; FormProfile::COUNT], // `D_80802648`
}

impl Default for FormData {
    /// Every table zeroed or empty: the original's tables are ROM content, which the game loads
    /// at run time (K0-E: the constructor's state before that).
    fn default() -> Self {
        /// A zeroed table of the original's profile count (arrays beyond 32 entries have no
        /// `Default` of their own).
        fn table<T: Default, const N: usize>() -> [T; N] {
            std::array::from_fn(|_| T::default())
        }
        Self {
            drone_mode_takes_hits: table(),
            step_sound_sets: Default::default(),
            step_sounds: table(),
            step_sounds_alternate: table(),
            knocked_states: table(),
            resting_states: table(),
            falling_states: table(),
            jumping_states: table(),
            hurt_states: table(),
            walks_on_ground: table(),
            turns_in_rest: table(),
            fall_die: table(),
            fired: table(),
            walk: table(),
            transform: table(),
            transform_end: table(),
            look: table(),
            bubbled: table(),
            bitten: table(),
            rest_locked: table(),
            rest_listening: table(),
            rest_waiting: table(),
            slide: table(),
            jump: table(),
        }
    }
}

/// form_data T6. A row of `D_80802498` (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AnimationPair {
    pub animations: [i16; 2], // +0x00, +0x02
    pub durations: [f32; 2],  // +0x04, +0x08
}

/// form_data T5. A row of `D_80801718` (0x10 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FallDieProfile {
    pub state: i16,       // +0x00
    pub animation: i16,   // +0x02
    pub values: [f32; 3], // +0x04, +0x08, +0x0C: the fall-die mode's (4d names them)
}

/// form_data T1. The row of the tables `ba/data` keeps per transformation and situation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FormProfile {
    WashingMachine = 0x00,
    KazooieWadingBoots = 0x01,
    Snowball = 0x02,
    KazooieFlying = 0x03,
    Swimming = 0x04,
    Diving = 0x05,
    Pair = 0x06,
    PairFlying = 0x07,
    PairTalonTrot = 0x08,
    PairWadingBoots = 0x09,
    BanjoSackPack = 0x0A,
    Bee = 0x0B,
    PairClimbing = 0x0C,
    PairWonderwing = 0x0D,
    Stony = 0x0E,
    Banjo = 0x0F,
    Kazooie = 0x10,
    Mumbo = 0x11,
    MumboSwimming = 0x12,
    GoldenGoliath = 0x13,
    Detonator = 0x14,
    Van = 0x15,
    Submarine = 0x16,
    ClockworkKazooie = 0x17,
    TRexSmall = 0x18,
    TRexLarge = 0x19,
    KazooieSwapping = 0x1A,
    KazooieSwimming = 0x1B,
    Carrying = 0x1C,
    FirstPerson = 0x1D,
    BeeFlying = 0x1E,
    BanjoShackPack = 0x1F,
    BanjoSnoozePack = 0x20,
    BanjoSwappingInWater = 0x21,
    KazooieGliding = 0x22,
    PairLedgeHang = 0x23,
}
impl FormProfile {
    pub const COUNT: usize = 0x24;
}

/// form_data T4. A row of `D_80801568` (6 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct HurtStates {
    pub hurt: i16,       // +0x00
    pub death: [i16; 2], // +0x02, +0x04
}

/// form_data T6. A row of `D_80802648` (0xC bytes; nothing reads the halfword +0x02).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct JumpProfile {
    pub animation: i16,   // +0x00
    pub values: [f32; 2], // +0x04, +0x08: the jump mode's (4d names them)
}

/// form_data T2. A row of the ten tables of a state, an animation and its duration (8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StateAnimation {
    pub state: i16,     // +0x00
    pub animation: i16, // +0x02
    pub duration: f32,  // +0x04
}

/// form_data T7. An entry of a step-sound set (8 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepSound {
    pub sound: i16,  // +0x00
    pub volume: i16, // +0x02
    pub pitch: f32,  // +0x04
}

/// form_data T7. A row of `D_808010C8` and `D_80801298` (0xC bytes) \[O14: the set by its index\].
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StepSoundList {
    pub set: usize, // +0x00: the pointer, as an index into `FormData::step_sound_sets`
    pub count: i32, // +0x04: as stored
    pub pitch_offset: f32, // +0x08
}

/// The state a player arrives in, by the actor it rides (`badata_entrypoint_33`; the original
/// takes the player and does not read it): the actors 0x305, 0x171, 0x2A2 and 0x38A give the
/// third ride, the Chuffy ride, the fourth ride and the ride; any other actor the ride too.
#[doc(alias = "badata_entrypoint_33")]
pub fn riding_state<W: PlayersState>(world: &W) -> PlayerStateId {
    match world.players().handover.ride_actor() {
        0x305 => PlayerStateId::RIDE_THIRD,
        0x171 => PlayerStateId::RIDE_CHUFFY,
        0x2A2 => PlayerStateId::RIDE_FOURTH,
        _ => PlayerStateId::RIDE,
    }
}

/// The music track played when a player dies (a literal of the code).
#[doc(alias = "badata_entrypoint_16")]
pub const fn death_track() -> i32 {
    11
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_death_track_is_the_literal_of_the_code() {
        assert_eq!(death_track(), 11);
    }
}
