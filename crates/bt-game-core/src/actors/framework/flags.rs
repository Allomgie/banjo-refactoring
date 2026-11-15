//! The flag words of an actor (T2 of the interface plan of wave 4a): one
//! newtype over the original's word each. Every bit stays in the word (the
//! kinds and modules not yet ported own most of them); the bits the ported
//! functions decide on have named views, and the setters keep the other
//! bits. Bits are counted from the word's bit 0.

use super::components::{PathFollowerId, RespawnId};

/// Sets or clears one bit of a word.
fn with_bit(word: u32, bit: u32, on: bool) -> u32 {
    if on {
        word | 1 << bit
    } else {
        word & !(1 << bit)
    }
}

/// The flag word at +0x64.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LifecycleFlags(pub u32);

impl LifecycleFlags {
    /// Bit 17: the actor is marked for deletion; the loops skip it.
    pub fn pending_delete(self) -> bool {
        self.0 & 1 << 17 != 0
    }

    /// Sets or clears the mark for deletion (bit 17).
    pub fn set_pending_delete(&mut self, on: bool) {
        self.0 = with_bit(self.0, 17, on);
    }

    /// Bit 26: the kind's on-remove hook has run (it runs once).
    pub fn remove_hook_run(self) -> bool {
        self.0 & 1 << 26 != 0
    }

    /// Sets or clears bit 26.
    pub fn set_remove_hook_run(&mut self, on: bool) {
        self.0 = with_bit(self.0, 26, on);
    }
}

/// The word at +0x6C. Bits 20 to 9 are the actor id (the kind's number in
/// the game's tables); the others stay in the word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActorIds(pub u32);

impl ActorIds {
    /// The actor id, bits 20 to 9.
    pub fn actor_id(self) -> u32 {
        (self.0 << 11) >> 20
    }
}

/// The word at +0x70: the territory and options of the resource set-up.
/// The framework names the bits it decides on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerritoryFlags(pub u32);

impl TerritoryFlags {
    /// Bit 3: the actor's resources are acquired (`func_80103508`).
    pub fn resources_acquired(self) -> bool {
        self.0 & 1 << 3 != 0
    }

    /// Bit 24: the actor alternates bit 23 in every frame in which it has
    /// the frame flag ([`ActivityFlags::frame_flag`]).
    pub fn alternates(self) -> bool {
        self.0 & 1 << 24 != 0
    }

    /// Flips bit 23, the alternating bit.
    pub fn toggle_alternation(&mut self) {
        self.0 ^= 1 << 23;
    }
}

/// The flag word at +0x74.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BehaviourFlags(pub u32);

impl BehaviourFlags {
    /// Bit 28: the actor accepts messages.
    pub fn accepts_messages(self) -> bool {
        self.0 & 1 << 28 != 0
    }

    /// Bit 27: the actor's animation runs in the update.
    pub fn animates(self) -> bool {
        self.0 & 1 << 27 != 0
    }

    /// Bit 21: the kind's first update has run.
    pub fn first_update_done(self) -> bool {
        self.0 & 1 << 21 != 0
    }

    /// Sets or clears bit 21.
    pub fn set_first_update_done(&mut self, on: bool) {
        self.0 = with_bit(self.0, 21, on);
    }

    /// Bit 5: the marker keeps its place; the update copies only the
    /// actor's rotation into it.
    pub fn marker_fixed(self) -> bool {
        self.0 & 1 << 5 != 0
    }

    /// Bit 4: the update runs the kind's alternative update (the path
    /// follower's release clears it) instead of the first update and the
    /// update.
    pub fn alternative_update(self) -> bool {
        self.0 & 1 << 4 != 0
    }

    /// Clears bit 24, which marking the actor for deletion clears; its
    /// readers are not ported yet (Q-F8 of the stage F record).
    pub fn clear_deletion_bit(&mut self) {
        self.0 &= !(1 << 24);
    }
}

/// The flag word at +0x78: the presentation (fade, draw options).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresentationFlags(pub u32);

impl PresentationFlags {
    /// Bits 17 and 16, the fade state: whether the actor fades.
    pub fn fading(self) -> bool {
        self.0 & 3 << 16 != 0
    }

    /// Bit 3: the actor bounces.
    pub fn bounces(self) -> bool {
        self.0 & 1 << 3 != 0
    }

    /// Clears bit 2, which marking the actor for deletion clears; its
    /// readers are not ported yet (Q-F8 of the stage F record).
    pub fn clear_deletion_bit(&mut self) {
        self.0 &= !(1 << 2);
    }
}

/// The flag word at +0x7C: the actor's activity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivityFlags(pub u32);

impl ActivityFlags {
    /// Bits 31 to 16: the radius around the reference point within which
    /// the actor is active; 0 for everywhere.
    pub fn radius(self) -> u32 {
        self.0 >> 16
    }

    /// Bit 15: the actor has been activated (the activation message went
    /// out).
    pub fn activated(self) -> bool {
        self.0 & 1 << 15 != 0
    }

    /// Sets or clears bit 15.
    pub fn set_activated(&mut self, on: bool) {
        self.0 = with_bit(self.0, 15, on);
    }

    /// Bit 14: the actor is active.
    pub fn active(self) -> bool {
        self.0 & 1 << 14 != 0
    }

    /// Sets or clears bit 14.
    pub fn set_active(&mut self, on: bool) {
        self.0 = with_bit(self.0, 14, on);
    }

    /// Bit 13: with the frame flag, the actor is active whatever its
    /// distance.
    pub fn active_while_flagged(self) -> bool {
        self.0 & 1 << 13 != 0
    }

    /// Bit 12, the frame flag: set during a frame by code not yet ported and
    /// cleared for every actor at the frame's end (`func_800FFC3C`); the
    /// activity test, the blob shadow and the alternation read it (Q-F8 of
    /// the stage F record: its meaning).
    pub fn frame_flag(self) -> bool {
        self.0 & 1 << 12 != 0
    }

    /// Clears the frame flag.
    pub fn clear_frame_flag(&mut self) {
        self.0 &= !(1 << 12);
    }

    /// Bits 11 to 0: the actor's path follower.
    pub fn path_follower(self) -> Option<PathFollowerId> {
        PathFollowerId::from_raw((self.0 & 0xFFF) as u16)
    }
}

/// The word at +0x94: the respawn record and options of the constructor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentFlags(pub u32);

impl ComponentFlags {
    /// Bits 29 to 20: the actor's respawn record.
    pub fn respawn_record(self) -> Option<RespawnId> {
        RespawnId::from_raw(((self.0 << 2) >> 22) as u16)
    }
}
