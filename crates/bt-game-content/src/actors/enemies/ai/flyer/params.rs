//! The flyer's parameters (`su/coaster/flydata.c`): a row per flyer kind, found by the actor id,
//! three speeds per kind and a list of ice chunks per kind.
//!
//! The rows and the lists are ROM content: `bt_game`'s loader fills [`FlyerData`] in
//! `Content::enemies.flyer`. The speeds and the lists' counts are literals of the code and stay
//! here.

use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::subsystems::combat::freeze::chunks::IceChunksRef;

use crate::actors::enemies::ai::walker::params::CueSound;

/// T4. The flyer's kind: a row of [`FlyerData::kinds`] (O2: stored in four bits of the part's
/// flag byte and read back as it is; the only writer is [`FlyerData::kind_of`], so it is 0 to 4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FlyerKind(pub u8);

impl FlyerKind {
    /// The number of rows.
    pub const COUNT: usize = 5;

    /// The speed the kind patrols at (the lower end of its range).
    #[doc(alias = "sucoasterflydata_entrypoint_3")]
    pub fn patrol_speed(self) -> i32 {
        speed_of(&PATROL_SPEEDS, self)
    }

    /// The speed the kind chases at (the upper end of a patrol's range).
    #[doc(alias = "sucoasterflydata_entrypoint_4")]
    pub fn chase_speed(self) -> i32 {
        speed_of(&CHASE_SPEEDS, self)
    }

    /// The speed the kind swoops at.
    #[doc(alias = "sucoasterflydata_entrypoint_5")]
    pub fn swoop_speed(self) -> i32 {
        speed_of(&SWOOP_SPEEDS, self)
    }
}

/// The patrol speeds of the five kinds.
const PATROL_SPEEDS: [i32; FlyerKind::COUNT] = [300, 250, 250, 300, 300];
/// The chase speeds of the five kinds.
const CHASE_SPEEDS: [i32; FlyerKind::COUNT] = [400, 300, 300, 400, 400];
/// The swoop speeds of the five kinds.
const SWOOP_SPEEDS: [i32; FlyerKind::COUNT] = [800, 600, 600, 1200, 1000];

/// A kind's speed from one of the three tables: 0 for a kind outside them.
fn speed_of(speeds: &[i32; FlyerKind::COUNT], kind: FlyerKind) -> i32 {
    speeds.get(usize::from(kind.0)).copied().unwrap_or(0)
}

/// T5. One of a kind's four sounds (O2: every caller names its cue).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlyerCue {
    /// The wings beat.
    Flap = 0,
    /// The flyer winds up for its swoop.
    WindUp = 1,
    /// The flyer cries when it is hit or shot down.
    Cry = 2,
    /// The flyer dies on the ground.
    Death = 3,
}

/// T6. A row of the flyer's table (0x28 bytes in the ROM).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlyerKindRow {
    /// +0x00: the actor id the row is for.
    pub actor_id: u16,
    /// +0x02: the model of the kind's expression; its low byte asks the capacity.
    pub expression_model: i16,
    /// +0x04: the sounds of the four cues.
    pub cues: [CueSound; 4],
    /// +0x24: the seconds the flyer hovers.
    pub hover_seconds: i16,
    /// +0x26: the seconds the flyer patrols.
    pub patrol_seconds: i16,
}

impl FlyerKindRow {
    /// The sound of a cue.
    pub fn cue(&self, cue: FlyerCue) -> &CueSound {
        &self.cues[cue as usize]
    }
}

/// T7. The module's tables from the ROM.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlyerData {
    /// The five rows by kind (`D_80800290_sucoasterflydata`).
    pub kinds: Vec<FlyerKindRow>,
    /// The four lists of ice chunks, in the original's order (`D_80800358`, `D_808003AC`,
    /// `D_808003F4` and `D_8080043C_sucoasterflydata`); the loader numbers them. Only the list is
    /// read: the counts are the code's.
    pub ice_chunks: Vec<IceChunksRef>,
    /// The sound of a hit that beats the flyer (`D_80802294_sucoasterfly`).
    pub hit_sound: SoundScriptRef,
    /// The sound of the shot flyer as it reaches the ground (`D_808022AC_sucoasterfly`).
    pub crash_sound: SoundScriptRef,
    /// The script the cues play with (`D_808022BC_sucoasterfly`).
    pub cue_sound: SoundScriptRef,
}

/// The places of the lists in [`FlyerData::ice_chunks`].
mod list {
    /// Kind 0 (`D_80800358_sucoasterflydata`).
    pub const KIND_0: usize = 0;
    /// Kinds 1 and 2 (`D_808003AC_sucoasterflydata`).
    pub const KINDS_1_AND_2: usize = 1;
    /// Kind 3 (`D_808003F4_sucoasterflydata`).
    pub const KIND_3: usize = 2;
    /// Kind 4 (`D_8080043C_sucoasterflydata`).
    pub const KIND_4: usize = 3;
}

impl FlyerData {
    /// The kind of an actor id: the first row with the id; kind 0 for an id no row has.
    #[doc(alias = "sucoasterflydata_entrypoint_0")]
    pub fn kind_of(&self, actor_id: ActorId) -> FlyerKind {
        self.kinds
            .iter()
            .position(|row| row.actor_id == actor_id.0)
            .map_or(FlyerKind(0), |kind| FlyerKind(kind as u8))
    }

    /// The row of a kind.
    ///
    /// # Panics
    ///
    /// For a kind of 5 or more, which no flyer has (the original reads past the table).
    #[doc(alias = "sucoasterflydata_entrypoint_1")]
    pub fn row(&self, kind: FlyerKind) -> &FlyerKindRow {
        &self.kinds[usize::from(kind.0)]
    }

    /// The ice chunks a frozen flyer of `kind` breaks into, with the count the original answers
    /// with; `None` for a kind outside the table.
    #[doc(alias = "sucoasterflydata_entrypoint_2")]
    pub fn ice_chunks_of(&self, kind: FlyerKind) -> Option<IceChunksRef> {
        let (place, count) = match kind.0 {
            0 => (list::KIND_0, 7),
            1 | 2 => (list::KINDS_1_AND_2, 6),
            3 => (list::KIND_3, 6),
            4 => (list::KIND_4, 6),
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

    /// A table with made-up ids and lists.
    fn table(ids: [u16; FlyerKind::COUNT]) -> FlyerData {
        FlyerData {
            kinds: ids
                .iter()
                .map(|&actor_id| FlyerKindRow {
                    actor_id,
                    ..FlyerKindRow::default()
                })
                .collect(),
            ice_chunks: (0..4)
                .map(|list| IceChunksRef {
                    list: 100 + list,
                    count: 0,
                })
                .collect(),
            ..FlyerData::default()
        }
    }

    #[test]
    fn the_kind_is_the_first_row_with_the_actor_id() {
        let data = table([0x11, 0x12, 0x13, 0x12, 0x15]);
        assert_eq!(data.kind_of(ActorId(0x11)), FlyerKind(0));
        assert_eq!(data.kind_of(ActorId(0x12)), FlyerKind(1), "the first");
        assert_eq!(data.kind_of(ActorId(0x15)), FlyerKind(4));
        assert_eq!(data.kind_of(ActorId(0x99)), FlyerKind(0), "no row");
    }

    #[test]
    fn the_speeds_are_zero_beyond_the_kinds() {
        assert_eq!(FlyerKind(4).swoop_speed(), 1000);
        assert_eq!(FlyerKind(1).patrol_speed(), 250);
        assert_eq!(FlyerKind(2).chase_speed(), 300);
        assert_eq!(FlyerKind(5).patrol_speed(), 0);
        assert_eq!(FlyerKind(15).swoop_speed(), 0);
    }

    #[test]
    fn kinds_1_and_2_share_their_ice_chunks() {
        let data = table([0; FlyerKind::COUNT]);
        let of = |kind| {
            data.ice_chunks_of(FlyerKind(kind))
                .map(|c| (c.list, c.count))
        };
        assert_eq!(of(0), Some((100, 7)));
        assert_eq!(of(1), Some((101, 6)));
        assert_eq!(of(2), of(1));
        assert_eq!(of(3), Some((102, 6)));
        assert_eq!(of(4), Some((103, 6)));
        assert_eq!(of(5), None);
    }
}
