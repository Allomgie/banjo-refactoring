//! The walker's parameters (`su/coaster/data.c`): a row per walker kind, found by the actor id,
//! three speeds per kind and a list of ice chunks per kind.
//!
//! The rows and the lists are ROM content: `bt_game`'s loader fills [`WalkerData`] in
//! `Content::enemies.walker` (the rows of `D_808003C0_sucoasterdata` and
//! `D_8080041C_sucoasterdata`, the nine lists numbered by the loader). The speeds and the lists'
//! counts are literals of the code and stay here.

use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;

/// T22. The walker's kind: a row of [`WalkerData::kinds`] (O2: stored in four bits of the
/// walker's flag word and read back as it is; the only writer is [`WalkerData::kind_of`], so it
/// is 0 to 8, Q-5b1-9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WalkerKind(pub u8);

impl WalkerKind {
    /// The number of rows.
    pub const COUNT: usize = 9;

    /// The speed the kind strolls at.
    #[doc(alias = "sucoasterdata_entrypoint_2")]
    pub fn stroll_speed(self) -> i32 {
        speed_of(&STROLL_SPEEDS, self)
    }

    /// The speed the kind walks at.
    #[doc(alias = "sucoasterdata_entrypoint_3")]
    pub fn walk_speed(self) -> i32 {
        speed_of(&WALK_SPEEDS, self)
    }

    /// The speed the kind runs at.
    #[doc(alias = "sucoasterdata_entrypoint_4")]
    pub fn run_speed(self) -> i32 {
        speed_of(&RUN_SPEEDS, self)
    }
}

/// The stroll speeds of the nine kinds.
const STROLL_SPEEDS: [i32; WalkerKind::COUNT] = [60, 60, 90, 120, 50, 120, 80, 40, 120];
/// The walk speeds of the nine kinds.
const WALK_SPEEDS: [i32; WalkerKind::COUNT] = [240, 210, 180, 300, 120, 300, 200, 170, 200];
/// The run speeds of the nine kinds.
const RUN_SPEEDS: [i32; WalkerKind::COUNT] = [320, 300, 340, 360, 400, 380, 420, 440, 460];

/// A kind's speed from one of the three tables: 0 for a kind outside them.
fn speed_of(speeds: &[i32; WalkerKind::COUNT], kind: WalkerKind) -> i32 {
    speeds.get(usize::from(kind.0)).copied().unwrap_or(0)
}

/// One of a kind's seven sounds (O2: every caller names its cue; the row has seven, Q-5b1-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WalkerCue {
    /// The walker notices its target.
    Alert = 0,
    /// The walker attacks.
    Attack = 1,
    /// The walker cries while it burns.
    Cry = 2,
    /// The walker dies.
    Death = 3,
    /// The walker is stunned.
    Dizzy = 4,
    /// The walker's attack stomps the ground.
    Stomp = 5,
    /// The walker's attack ends.
    AttackEnd = 6,
}

/// A cue's sound (8 bytes of the row).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CueSound {
    /// The sound; 0: the kind has no such cue.
    pub sound: i16,
    /// The volume.
    pub volume: i16,
    /// The pitch, 8.8 fixed point.
    pub pitch: i16,
    /// The animation time the cue plays at, 8.8 fixed point.
    pub time: i16,
}

/// The option word of a row (+0x44; O1: one bit is read).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WalkerKindOptions(pub u32);

impl WalkerKindOptions {
    /// Bit 1: the kind's attack stomps the ground.
    pub fn stomps(self) -> bool {
        self.0 & 1 << 1 != 0
    }
}

/// The three numbers of the framework's `turn_yaw`, as the row has them (+0x4C).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TurnRate {
    /// The share of the remaining turn taken per frame.
    pub factor: f32,
    /// The dead zone (+0x50; the second number `turn_yaw` takes; the plan named it the largest
    /// step).
    pub dead_zone: i16,
    /// The largest step (+0x52; the third number).
    pub max_step: i16,
}

/// A row of the walker's table (0x5C bytes in the ROM; the halfwords at +0x48 and +0x5A have no
/// reader, O10).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkerKindRow {
    /// +0x00: the actor id the row is for.
    pub actor_id: u16,
    /// +0x02: the model of the kind's expression; its low byte asks the capacity.
    pub expression_model: i16,
    /// +0x04: the sounds of the seven cues.
    pub cues: [CueSound; 7],
    /// +0x3C: the transformations the kind does not notice.
    pub ignored_transformations: TransformationMask,
    /// +0x40: the transformations the kind flees from.
    pub feared_transformations: TransformationMask,
    /// +0x44.
    pub options: WalkerKindOptions,
    /// +0x4A: the reach of the attack.
    pub attack_range: u16,
    /// +0x4C.
    pub turn: TurnRate,
    /// +0x54: the radius players are pushed out of.
    pub push_radius: i16,
    /// +0x56: the height of the push.
    pub push_height: i16,
    /// +0x58: the base of the answer to the hit-reply query.
    pub attack_query_base: i16,
}

impl WalkerKindRow {
    /// The sound of a cue.
    pub fn cue(&self, cue: WalkerCue) -> &CueSound {
        &self.cues[cue as usize]
    }
}

/// The module's tables from the ROM.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WalkerData {
    /// The nine rows by kind.
    pub kinds: Vec<WalkerKindRow>,
    /// The nine lists of ice chunks, in the original's order (`D_808006FC` to
    /// `D_80800990_sucoasterdata`); the loader numbers them. Only the list is read: the counts are
    /// the code's.
    pub ice_chunks: Vec<IceChunksRef>,
}

/// The places of the lists in [`WalkerData::ice_chunks`].
mod list {
    /// Kind 3 with actor id 0x327 (`D_808006FC_sucoasterdata`).
    pub const KIND_3_327: usize = 0;
    /// Kind 3 with actor id 0x328 (`D_80800750_sucoasterdata`).
    pub const KIND_3_328: usize = 1;
    /// Kind 3 with actor id 0x329 (`D_808007A4_sucoasterdata`).
    pub const KIND_3_329: usize = 2;
    /// Kind 3 with actor id 0x32A (`D_808007F8_sucoasterdata`).
    pub const KIND_3_32A: usize = 3;
    /// Kind 0 (`D_8080084C_sucoasterdata`).
    pub const KIND_0: usize = 4;
    /// Kind 5 (`D_808008A0_sucoasterdata`).
    pub const KIND_5: usize = 5;
    /// Kind 6 (`D_808008F4_sucoasterdata`).
    pub const KIND_6: usize = 6;
    /// Kind 7 (`D_80800948_sucoasterdata`).
    pub const KIND_7: usize = 7;
    /// Kind 1 (`D_80800990_sucoasterdata`).
    pub const KIND_1: usize = 8;
}

impl WalkerData {
    /// The kind of an actor id: the first row after row 0 with the id; kind 0 for row 0's id and
    /// for an id no row has.
    #[doc(alias = "sucoasterdata_entrypoint_0")]
    pub fn kind_of(&self, actor_id: ActorId) -> WalkerKind {
        if self.kinds[0].actor_id == actor_id.0 {
            return WalkerKind(0);
        }
        (1..WalkerKind::COUNT)
            .find(|&kind| self.kinds[kind].actor_id == actor_id.0)
            .map_or(WalkerKind(0), |kind| WalkerKind(kind as u8))
    }

    /// The row of a kind.
    ///
    /// # Panics
    ///
    /// For a kind of 9 or more, which no walker has (the original reads past the table).
    #[doc(alias = "sucoasterdata_entrypoint_1")]
    pub fn row(&self, kind: WalkerKind) -> &WalkerKindRow {
        &self.kinds[usize::from(kind.0)]
    }

    /// The ice chunks a frozen walker of `kind` breaks into, with the count the original answers
    /// with; `None` for the kinds without a list (kind 3 has one per actor id).
    #[doc(alias = "sucoasterdata_entrypoint_5")]
    pub fn ice_chunks_of(&self, kind: WalkerKind, actor_id: ActorId) -> Option<IceChunksRef> {
        let (place, count) = match (kind.0, actor_id.0) {
            (0, _) => (list::KIND_0, 7),
            (1, _) => (list::KIND_1, 7),
            (3, 0x327) => (list::KIND_3_327, 7),
            (3, 0x328) => (list::KIND_3_328, 7),
            (3, 0x329) => (list::KIND_3_329, 7),
            (3, 0x32A) => (list::KIND_3_32A, 7),
            (5, _) => (list::KIND_5, 7),
            (6, _) => (list::KIND_6, 7),
            (7, _) => (list::KIND_7, 6),
            _ => return None,
        };
        Some(IceChunksRef {
            list: self.ice_chunks[place].list,
            count,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(ids: [u16; WalkerKind::COUNT]) -> WalkerData {
        WalkerData {
            kinds: ids
                .iter()
                .map(|&actor_id| WalkerKindRow {
                    actor_id,
                    ..WalkerKindRow::default()
                })
                .collect(),
            ice_chunks: (0..WalkerKind::COUNT)
                .map(|list| IceChunksRef {
                    list: 100 + list,
                    count: 0,
                })
                .collect(),
        }
    }

    #[test]
    fn the_kind_is_found_by_the_actor_id() {
        let data = table([0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x12]);
        assert_eq!(data.kind_of(ActorId(0x11)), WalkerKind(0), "row 0's id");
        assert_eq!(
            data.kind_of(ActorId(0x14)),
            WalkerKind(3),
            "a later row's id"
        );
        assert_eq!(
            data.kind_of(ActorId(0x12)),
            WalkerKind(1),
            "the first row with the id"
        );
        assert_eq!(data.kind_of(ActorId(0x18)), WalkerKind(7));
        assert_eq!(data.kind_of(ActorId(0x999)), WalkerKind(0), "no row");
    }

    #[test]
    fn the_speeds_are_zero_beyond_the_kinds() {
        assert_eq!(WalkerKind(8).run_speed(), 460);
        assert_eq!(WalkerKind(4).walk_speed(), 120);
        assert_eq!(WalkerKind(0).stroll_speed(), 60);
        assert_eq!(WalkerKind(9).stroll_speed(), 0);
        assert_eq!(WalkerKind(15).run_speed(), 0);
    }

    #[test]
    fn the_ice_chunks_are_the_kinds_lists_with_the_codes_counts() {
        let data = table([0; WalkerKind::COUNT]);
        let of = |kind, id| data.ice_chunks_of(WalkerKind(kind), ActorId(id));
        assert_eq!(
            of(0, 1),
            Some(IceChunksRef {
                list: 104,
                count: 7
            })
        );
        assert_eq!(
            of(7, 1),
            Some(IceChunksRef {
                list: 107,
                count: 6
            })
        );
        assert_eq!(
            of(3, 0x32A),
            Some(IceChunksRef {
                list: 103,
                count: 7
            })
        );
        assert_eq!(of(3, 0x32B), None);
        assert_eq!(of(2, 0), None);
        assert_eq!(of(8, 0), None);
    }

    #[test]
    fn a_row_names_its_cues_and_its_option() {
        let mut row = WalkerKindRow::default();
        row.cues[5].sound = 9;
        assert_eq!(row.cue(WalkerCue::Stomp).sound, 9);
        assert!(WalkerKindOptions(2).stomps());
        assert!(!WalkerKindOptions(!2).stomps());
    }
}
