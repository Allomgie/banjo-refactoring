//! `subsystems::combat::homing` (TU `su/missilehome.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/l9/homing.md` fills it.

use crate::actors::framework::kit::link::TrackedActor;

/// T22. The homing of a projectile (`su/missilehome.c`, 0x14 bytes (P2-117)), embedded in the
/// projectile's own state (the kit's rule of 4a §4.6). Owner: group L9 (4c's eggs declared it
/// first, with the link as a marker id). Embedded by the stinger (T2), the torpedo (T3) and the
/// eggs (4c group 6). The functions are the owner's methods.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Homing {
    /// +0x00: the player whose targets are searched (`_sumissilehome_entrypoint_3` stores its
    /// `int`'s low byte; -1 at init).
    pub searcher: u8,
    /// +0x01: the player found (-1 at init).
    pub target_player: u8,
    /// +0x02: the kind of actor that is tracked.
    pub tracked_kind: i16,
    /// +0x04.
    pub turn_rate: f32,
    /// +0x08 \[O1: the enable setter stores its argument\].
    pub track_actor: u8,
    /// +0x09 \[O1\].
    pub track_player: u8,
    /// +0x0A.
    pub turn_mode: u8,
    /// +0x0C: the tracked actor's link, 4a group 3's [`TrackedActor`] (8 bytes; P2-117).
    pub link: TrackedActor,
}
