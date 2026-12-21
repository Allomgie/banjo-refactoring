//! Warps, return points and entrances.
//!
//! The entrance lookup of `overlays/ge/markersDll.c` is ported here (wave 4a,
//! the rest of group 2's registry plan, Q-g2-31): [`entrance_marker_id`].
//!
//! **Wave 4b's step K0-D declares this module's shared items.** What is declared
//! here: the state [`Transit`] (S4) with the state trait [`TransitState`] (F1),
//! the return point [`ReturnPoint`] and the service trait [`TransitWorld`] (F23
//! and the methods `g1/transit.md` adds by R-up and R-leaf). The warp request's
//! record is [`WarpRequest`](crate::world::manager::WarpRequest), a part of
//! `world::manager`'s [`GameCore`](crate::world::manager::GameCore) (Q-4b-5).
//!
//! **The rest of `g1/transit.md` (step `rest_transit`) ports the 26 functions
//! of the three TUs `core2/1E78170.c`, `core2/1E78BF0.c` and
//! `core2/1E80A70.c` that the mapping gives to `bt_game::world::transit`.**
//! This file holds the return points and the way back to them:
//!
//! | Original | Port |
//! |---|---|
//! | `func_8009EB24`, `func_8009EB8C`, `func_8009EBD0` | [`Transit::push_return_point`], [`Transit::reset_to_return_point`], [`Transit::pop_return_point`] |
//! | `func_8009EC08`, `func_8009EC3C`, `func_8009EC60`, `func_8009EC7C`, `func_8009EC88` | [`Transit::return_point`], [`Transit::clear_return_points`], [`Transit::set_newest_return_point`], [`Transit::return_point_count`], [`Transit::replace_return_point`] |
//! | `func_800A05DC` | [`return_to_map`] (with [`ReturnWorld`]) |
//!
//! The warp request's functions (`core2/1E80A70.c`) are in [`warp_request`].
//!
//! The decoder of the hidden maps ([`hidden_map`], with the ROM reads of [`RomWords`]) is shared by the chuffy
//! stations, the warp pads and the warp silos.
//!
//! Original globals: `D_80127040` +0x10 to +0x20 are [`Transit::return_points`]
//! and [`Transit::return_point_count`]. The leaves' records
//! ([`Transit::warps`] and the tables) are 4d's: provisional until it ports them.
//!
//! Equivalence decisions:
//!
//! - **\[E\] The stack is a shift register.** A push moves the three newest
//!   entries one place down and a pop moves the three oldest one place up,
//!   leaving the oldest entry as it is (so it is held twice). The count is a
//!   byte that only counts: it wraps (a pop at 0 gives 255, 255 pushes give 0
//!   again) and the entries do not follow it. [`Transit::return_point`] tests
//!   the newest entry's map, never the count.
//! - **\[E\] The halfwords.** The K&R functions with `s16` parameters
//!   (`func_8009EB24`, `func_8009EB8C`, `func_8009EC60`) keep the low halfword
//!   of what they get: the typed [`ReturnPoint`] has no more bits. The
//!   comparison of `func_8009EC88` is between its `int` arguments and the
//!   sign-extended halfwords; for arguments of a halfword's range it is the
//!   comparison of two return points. Arguments beyond a halfword never match
//!   in the original and are not expressible: a caller holds a [`ReturnPoint`].
//! - **\[E\] `func_800A05DC`** holds the pushed point only for the one read:
//!   push, read the newest, pop (the push has lost the oldest return point by
//!   then, and the pop holds the new oldest one twice, which the state shows).
//!   The parked member's map is narrowed to the halfword the original keeps it in (`as i16`), and
//!   compared with the current map as the original does: the map as an
//!   unsigned halfword, the narrowed value signed.
//! - **\[E\] The player's slot** that `func_800A05DC` passes to
//!   `func_8008E23C` is not passed on: `PartyWorld::is_split_up` takes none
//!   (4c's form; the callee does not read it).
//!
//! Bugs of the game: with no return point at all, `func_800A05DC` warps to
//! two halfwords that nothing has set (Q-4b1-13): the port panics, with the
//! message "return_to_map: no return point"; and `func_8009EC88` with a count
//! above 4 and no match reads past the four entries (the port panics, "the
//! count passes the four return points"). Both are glitch candidates
//! (DEVIATIONS §1).

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::NodePropRef;
use crate::actors::framework::world::{MusicWorld, PlayerWorld, ScreenEffectWorld};
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;
use crate::actors::player::party::PartyWorld;
use crate::session::SessionWorld;
use crate::world::manager::{ManagerWorld, MapId, WarpKind};

use self::warp_request::request_return_warp;

pub mod chuffy;
pub mod entrances;
pub mod goto;
pub mod map_exits;
pub mod restart;
pub mod warp_request;

/// T1 \[fixed\]. A place to go back to (4 bytes: two halfwords).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReturnPoint {
    /// +0x00; `MapId::NONE` marks an empty entry [O4: the one test is `!= 0`].
    pub map: MapId,
    /// +0x02.
    pub entrance: i16,
}

/// R-4.11: the stack has four entries; a push drops the oldest.
pub const RETURN_POINT_CAPACITY: usize = 4;

/// The warps of the map's exits and gotos (4d L8 `goto`, T1). **Provisional
/// declaration of wave 4b's step K0-D** (R-leaf, P4-04: Q-4dL8-15): the owner
/// is 4d's leaf, which completes it (its methods are in [`goto`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Warps {
    /// The warp lock (`D_80127194` +0x42C): not 0 while a warp is asked for.
    pub lock: u8,
}

/// The goto tables (4d L8 `goto`, T2; ROM content, filled by `bt_game`'s
/// loader). **Provisional declaration of wave 4b's step K0-D** (P4-04),
/// completed by 4d's leaf [`goto`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GotoTables {
    /// The four lists of exits of the old lagoon's maps (`D_80800710_gcgoto`,
    /// `D_80800720_gcgoto`, `D_8080072C_gcgoto`, `D_8080073C_gcgoto`), in this
    /// order, without the end mark: the loader reads the bytes of each list up to
    /// the first byte of -1.
    pub lagoon_exits: [Vec<i8>; 4],
    /// The ids of the warp markers (`D_80800740_gcgoto`), without the end mark.
    pub warp_marker_ids: Vec<i32>,
}

/// The restart table (4d L8, T5; ROM content). **Provisional declaration of
/// wave 4b's step K0-D** (P4-04), completed by 4d's leaf [`restart`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestartTable {
    /// The rows of `D_808000D0_surestart`, in order.
    pub rows: Vec<restart::RestartRow>,
}

/// The Chuffy tables (4d L8, U5; ROM content): declared by 4b's step K0-D, completed by 4d's leaf
/// [`chuffy`].
pub use chuffy::ChuffyTables;

/// The map-exit tables (4d L8, U7; ROM content): declared by 4b's step K0-D, completed by 4d's leaf
/// [`map_exits`].
pub use map_exits::MapExitTables;

/// S4 \[fixed, 4b\]. The state of `world::transit` (`D_80127040` +0x10..+0x20).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transit {
    /// `D_80127050`: the newest first.
    pub return_points: [ReturnPoint; RETURN_POINT_CAPACITY],
    /// `D_80127060`: a count the pushes and pops keep, as a wrapping byte;
    /// it is not tied to the entries (a pop below 0 and a fifth push both count on).
    pub return_point_count: u8,
    /// NEW \[P4-04: Q-4dL8-15; R-leaf\]: L8's warps (`goto.md` T1).
    pub warps: Warps,
    /// NEW [P4-04: Q-4dL8-15; R-1.10, filled by `bt_game`'s loader]: L8's ROM
    /// tables: the goto tables (T2), the restart table (T5), the Chuffy and
    /// the map-exit tables (U5, U7).
    pub goto_tables: GotoTables,
    pub restart_table: RestartTable,
    pub chuffy_tables: ChuffyTables,
    pub map_exit_tables: MapExitTables,
}

/// F1 \[fixed, 4b\]. The state trait.
pub trait TransitState {
    fn transit(&self) -> &Transit;
    fn transit_mut(&mut self) -> &mut Transit;
}

/// Up-calls into `world::transit` and its leaves (`goto`, `entrances`,
/// `map_exits`, `restart`, `chuffy`; 4b's F23, which the interface plan left
/// empty, with the methods the plans add by R-up and R-leaf). The first two
/// methods are 4d's F14, the next ones the return points' and the warp
/// request's functions that other modules call (4c group 3's names for the
/// return points), the last four the leaves' functions the trigger tables
/// name.
pub trait TransitWorld {
    // 4d F14 (the leaves `goto`, `entrances`, `map_exits`, `restart`, `chuffy`): the methods group 1 calls
    /// `_gcgoto_entrypoint_8`.
    fn soft_reset(&mut self, first: i32, second: i32);
    /// `_gcsectionskip_entrypoint_1` (4d's `use_map_exit`; the last argument is the marker: Q-4b1-12).
    fn use_map_exit(
        &mut self,
        prop: NodePropRef,
        map: MapId,
        exit: i32,
        condition: i32,
        marker: MarkerId,
    ) -> i32;
    // the root's functions that other modules call (R-up)
    /// `func_8009EC08`, `func_8009EB24`, `func_8009EBD0` (4c group 3's names).
    fn return_point(&mut self) -> Option<ReturnPoint>;
    fn push_return_point(&mut self, point: ReturnPoint);
    fn pop_return_point(&mut self);
    /// `func_8009EC7C`.
    fn return_point_count(&mut self) -> i32;
    /// `func_8009EC88`.
    fn replace_return_point(&mut self, old: ReturnPoint, new: ReturnPoint) -> bool;
    /// `func_800A05DC` (4c's `return_to_map`; Q-4c3-3 (a)).
    fn return_to_map(&mut self, player: PlayerSlot);
    /// `_surestart_entrypoint_0` (4c's `func_800F8730` restarts the player as the transformation; INTERFACE §5.2.2).
    fn restart_as(&mut self, transformation: TransformationId);
    /// `func_800A791C`, `func_800A7990`.
    fn request_warp_with_reset(&mut self, map: MapId, entrance: i32, transition: i32);
    fn request_warp(&mut self, map: MapId, entrance: i32, transition: i32);
    /// `func_800A79D4`, `func_800A7A90`, `func_800A7B18` (`session` builds its own requests from them).
    fn target_warp_with_reset(&mut self, map: MapId, entrance: i32);
    fn set_warp_transition(&mut self, transition: i32);
    fn set_warp_kind(&mut self, kind: WarpKind);
    /// `func_800A7AD4`.
    fn set_listed_warp_transition(&mut self, transition: i32, entry: i32);
    /// `func_800A7A5C`.
    fn reload_level_on_next_warp(&mut self);
    /// `func_800A81C4`.
    fn warp_changes_level(&mut self) -> bool;
    /// `func_800A8230`, `func_800A8240`, `func_800A824C`.
    fn set_keep_level(&mut self);
    fn clear_keep_level(&mut self);
    fn keep_level(&mut self) -> i16;
    /// `func_800A8264`.
    fn warp_pending(&mut self) -> bool;
    // the leaves' functions the trigger tables name (named in `triggers.md`)
    /// `_gcgoto_entrypoint_9`, `_10`, `_11`, `_7`.
    fn warp_to_code_chamber(&mut self, node: NodePropRef, marker: MarkerId);
    fn warp_to_jade_snake_grove(&mut self, node: NodePropRef, marker: MarkerId);
    fn warp_from_temple(&mut self, node: NodePropRef, marker: MarkerId);
    fn empty_warp_trigger(&mut self, node: NodePropRef, marker: MarkerId);

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_gcgoto_entrypoint_1`. Asks for a warp to a map's exit, unless the warp lock is set; sets the lock.
    fn warp_to(&mut self, map: crate::world::manager::MapId, exit: i32);
    /// `_gcgoto_entrypoint_14`. Stores the warp lock (as it comes).
    fn set_warp_lock(&mut self, lock: i32);
    /// `_gcgoto_entrypoint_13`. Clears the warp lock (the word beside it, which nothing reads, is dropped: P4-13).
    fn clear_warp_lock(&mut self);
    /// `_gcgoto_entrypoint_12`. Empty: transit's part of the world's init.
    fn init_warps(&mut self);
    /// `_gemarkersDll_entrypoint_1`. The entrance marker's id of an entrance number; 0 outside the range (another range in the special sequence).
    fn entrance_marker(&mut self, entrance: i32) -> i32;
    /// `_chchuffycont_entrypoint_3`. The level of the map Chuffy stands in \[D: declared without a result\].
    fn chuffy_level(&mut self) -> crate::world::manager::LevelId;
}

impl Transit {
    /// F3 \[fixed\]. Pushes a return point: the three newest move down (the
    /// oldest is lost), the count goes up (wrapping), the point becomes the
    /// newest.
    #[doc(alias = "func_8009EB24")]
    pub fn push_return_point(&mut self, point: ReturnPoint) {
        self.return_points
            .copy_within(0..RETURN_POINT_CAPACITY - 1, 1);
        self.return_point_count = self.return_point_count.wrapping_add(1);
        self.set_newest_return_point(point);
    }

    /// F4 \[fixed\]. Forgets all return points, then holds this one (count 1).
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8009EB8C")]
    pub fn reset_to_return_point(&mut self, point: ReturnPoint) {
        self.clear_return_points();
        self.return_point_count = self.return_point_count.wrapping_add(1);
        self.set_newest_return_point(point);
    }

    /// F5 \[fixed\]. Pops the newest: the three older move up (the oldest
    /// stays in place, so it is held twice), the count goes down (wrapping).
    #[doc(alias = "func_8009EBD0")]
    pub fn pop_return_point(&mut self) {
        self.return_points.copy_within(1..RETURN_POINT_CAPACITY, 0);
        self.return_point_count = self.return_point_count.wrapping_sub(1);
    }

    /// F6 \[fixed; O4, O6: returned\]. The newest return point; `None` when
    /// its map is none (the count is not asked).
    #[doc(alias = "func_8009EC08")]
    pub fn return_point(&self) -> Option<ReturnPoint> {
        let newest = self.return_points[0];
        (newest.map != MapId::NONE).then_some(newest)
    }

    /// F7 \[fixed\]. Empties the four entries and the count.
    #[doc(alias = "func_8009EC3C")]
    pub fn clear_return_points(&mut self) {
        self.return_points = [ReturnPoint::default(); RETURN_POINT_CAPACITY];
        self.return_point_count = 0;
    }

    /// F8 \[fixed\]. Overwrites the newest entry.
    #[doc(alias = "func_8009EC60")]
    pub fn set_newest_return_point(&mut self, point: ReturnPoint) {
        self.return_points[0] = point;
    }

    /// F9 \[fixed\]. The count, the byte as it is.
    #[doc(alias = "func_8009EC7C")]
    pub fn return_point_count(&self) -> i32 {
        i32::from(self.return_point_count)
    }

    /// F10 \[fixed\]. Replaces the first of the counted entries that equals
    /// `old`, newest first; whether one did.
    ///
    /// The original reads on past the four entries when the count is above 4
    /// and none of the four matches (into the count's own bytes); the port
    /// panics there (a glitch candidate, DEVIATIONS §1).
    #[doc(alias = "func_8009EC88")]
    pub fn replace_return_point(&mut self, old: ReturnPoint, new: ReturnPoint) -> bool {
        for place in 0..usize::from(self.return_point_count) {
            let Some(entry) = self.return_points.get_mut(place) else {
                panic!(
                    "return points: replace_return_point: the count {} passes the four return points without a match",
                    self.return_point_count
                );
            };
            if *entry == old {
                *entry = new;
                return true;
            }
        }
        false
    }
}

/// The entrance markers of a special sequence are numbered from this offset
/// (entrance 1 is marker 0x80).
const SPECIAL_SEQUENCE_OFFSET: i32 = 0x7F;

/// The id of the marker of an entrance number
/// (`gemarkersDll_entrypoint_1`): while a special sequence runs the
/// entrances 1 to 8 are the markers 0x80 to 0x87; otherwise the entrances 1
/// to 0x28 are the markers of the same number; every other entrance, and
/// every entrance of the other kind, gives 0 (no marker). The result stays
/// the original's `int` (the one caller passes it on, O5).
#[doc(alias = "gemarkersDll_entrypoint_1")]
pub fn entrance_marker_id<W: SessionWorld>(world: &mut W, entrance: i32) -> i32 {
    if world.in_special_sequence() {
        if entrance > 0 && entrance < 9 {
            return entrance + SPECIAL_SEQUENCE_OFFSET;
        }
    } else if entrance > 0 && entrance < 0x29 {
        return entrance;
    }
    0
}

/// What the way back reaches: the state of `world::transit`, the warp request
/// (`world::manager`'s block, the music, the screen's transitions), the party,
/// the player's roster and the session.
pub trait ReturnWorld:
    TransitState
    + ManagerWorld
    + PartyWorld
    + PlayerWorld
    + SessionWorld
    + MusicWorld
    + ScreenEffectWorld
{
}

impl<W> ReturnWorld for W where
    W: TransitState
        + ManagerWorld
        + PartyWorld
        + PlayerWorld
        + SessionWorld
        + MusicWorld
        + ScreenEffectWorld
{
}

/// The member of the party whose place the way back goes to: Banjo's number.
const BANJO: TransformationId = TransformationId(0xA);
/// Kazooie's number.
const KAZOOIE: TransformationId = TransformationId(0xB);

/// F11 \[fixed\]. Sends the player back: in a special sequence only its end
/// is asked for; else, while the pair is split up, the parked member's
/// place is pushed for the moment; the newest return point is the warp's
/// target (a level-reloading warp with transition 1).
///
/// The party's byte `D_801354FD` is set to 1 first, in every case. The
/// player's slot is passed to `func_8008E23C` in the original, which does not
/// read it: [`PartyWorld::is_split_up`] takes none.
///
/// Panics, with "return_to_map: no return point", when there is none to go
/// back to: the original warps to two halfwords that nothing has set
/// (Q-4b1-13; a glitch candidate, DEVIATIONS §1).
#[doc(alias = "func_800A05DC")]
pub fn return_to_map<W: ReturnWorld>(world: &mut W, _player: PlayerSlot) {
    world.set_party_byte_fd(1);
    if world.in_special_sequence() {
        world.end_special_sequence();
        return;
    }
    let pushed = if world.is_split_up() {
        Some(parked_return_point(world)).filter(|point| point.map != MapId::NONE)
    } else {
        None
    };
    if let Some(point) = pushed {
        world.transit_mut().push_return_point(point);
    }
    let newest = world.transit().return_point();
    if pushed.is_some() {
        world.transit_mut().pop_return_point();
    }
    let Some(target) = newest else {
        panic!("return_to_map: no return point");
    };
    request_return_warp(world, target.map, i32::from(target.entrance), 1);
}

/// H1 \[preferred\]. Where the parked member waits: its map and the
/// entrance (the map's own entrance when it is the current map).
///
/// The parked pair is placed first; Banjo is the member when he is parked,
/// else Kazooie. The map is the halfword the original keeps it in; it is
/// compared with the current map as the original does (the narrowed map
/// signed, the current map unsigned).
fn parked_return_point<W: ReturnWorld>(world: &mut W) -> ReturnPoint {
    world.place_parked_pair();
    let member = if world.member_is_parked(BANJO) {
        BANJO
    } else {
        KAZOOIE
    };
    let (_place, left_map) = world.left_at(member);
    let map = left_map as i16;
    let entrance = if i32::from(world.current_map().0) != i32::from(map) {
        i16::from(world.parked_entrance(member))
    } else {
        world.map_entrance()
    };
    ReturnPoint {
        map: MapId(map as u16),
        entrance,
    }
}

/// What the hidden-map decoder asks of the cartridge: the original reads one word per call and takes the half it
/// needs (ARCHITECTURE 4.9).
pub trait RomWords {
    /// `rom_read_word`. The big-endian word at an address of the cartridge's space (0xB000_0000 plus an offset).
    fn rom_word(&mut self, address: u32) -> u32;
}

/// The halfword the original's word read gives at a ROM offset: the word at the aligned address, its high half
/// for an offset with bit 1 set, its low half otherwise.
fn rom_halfword<W: RomWords>(world: &mut W, offset: u32) -> u32 {
    let address = offset.wrapping_add(0xB000_0000);
    if address & 2 != 0 {
        world.rom_word((address >> 2) << 2) >> 16
    } else {
        world.rom_word(address) & 0xFFFF
    }
}

/// W-14. The map a code hides (ARCHITECTURE 4.9): the sum of one or two halfwords of the ROM's first 64 KiB
/// (the low half of the code is the first offset, the high half the second, which is read only when it is not
/// 0) plus 0xA0, in 32 bits. The chuffy stations, the warp pads' rows and the silos' destinations are coded so.
///
/// \[D\] The sum is returned as the original's `s32`, not as a [`MapId`]: the stations compare it with the
/// current map as it is, and a caller that warps narrows it (`MapId(sum as u16)`) where the original stores it
/// in the request's halfword.
#[doc(alias = "func_80800E10_chwarppad")]
#[doc(alias = "func_80800000_chsilo")]
pub fn hidden_map<W: RomWords>(world: &mut W, code: u32) -> i32 {
    let (first, second) = (code & 0xFFFF, code >> 16);
    let mut sum = rom_halfword(world, first);
    if second != 0 {
        sum = sum.wrapping_add(rom_halfword(world, second));
    }
    sum.wrapping_add(0xA0) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sequence(bool);

    impl SessionWorld for Sequence {
        fn game_timer(&mut self) -> f32 {
            unreachable!("SessionWorld::game_timer is not called by this test world")
        }
        fn flush_saved_game(&mut self) {
            unreachable!("SessionWorld::flush_saved_game is not called by this test world")
        }
        fn session_start_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!(
                "SessionWorld::session_start_transformation is not called by this test world"
            )
        }
        fn current_replay_entry(&mut self) -> crate::session::ReplayEntry {
            unreachable!("SessionWorld::current_replay_entry is not called by this test world")
        }
        fn player_controller(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::player_controller is not called by this test world")
        }
        fn joined_player_count(&mut self) -> i32 {
            unreachable!("SessionWorld::joined_player_count is not called by this test world")
        }
        fn character_of(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::character_of is not called by this test world")
        }
        fn game_kind(&mut self) -> i32 {
            unreachable!("SessionWorld::game_kind is not called by this test world")
        }
        fn designated_player(&mut self) -> i32 {
            unreachable!("SessionWorld::designated_player is not called by this test world")
        }
        fn team_of(&mut self, _: i32) -> i32 {
            unreachable!("SessionWorld::team_of is not called by this test world")
        }
        fn time_limit(&mut self) -> i32 {
            unreachable!("SessionWorld::time_limit is not called by this test world")
        }
        fn score_limit(&mut self) -> i32 {
            unreachable!("SessionWorld::score_limit is not called by this test world")
        }
        fn weapon_set(&mut self) -> i32 {
            unreachable!("SessionWorld::weapon_set is not called by this test world")
        }
        fn match_mode(&mut self) -> i32 {
            unreachable!("SessionWorld::match_mode is not called by this test world")
        }
        fn first_replay_entry(&mut self, _: i32) -> crate::session::ReplayEntry {
            unreachable!("SessionWorld::first_replay_entry is not called by this test world")
        }
        fn start_replay_entry(&mut self, _: crate::session::ReplayEntry, _: i32) {
            unreachable!("SessionWorld::start_replay_entry is not called by this test world")
        }
        fn leave_replay_entry(&mut self) {
            unreachable!("SessionWorld::leave_replay_entry is not called by this test world")
        }
        fn restart_replay_entry(&mut self) {
            unreachable!("SessionWorld::restart_replay_entry is not called by this test world")
        }
        fn quit_to_title(&mut self) {
            unreachable!("SessionWorld::quit_to_title is not called by this test world")
        }
        fn prepare_special_sequence(&mut self) {
            unreachable!("SessionWorld::prepare_special_sequence is not called by this test world")
        }
        fn set_special_sequence_return(&mut self, _: crate::world::manager::MapId, _: i32) {
            unreachable!(
                "SessionWorld::set_special_sequence_return is not called by this test world"
            )
        }
        fn start_special_sequence(
            &mut self,
            _: crate::session::SequenceKind,
            _: crate::world::manager::MapId,
            _: i32,
        ) {
            unreachable!("SessionWorld::start_special_sequence is not called by this test world")
        }
        fn return_from_special_sequence(&mut self) {
            unreachable!(
                "SessionWorld::return_from_special_sequence is not called by this test world"
            )
        }
        fn start_attract_mode(&mut self, _: i32) {
            unreachable!("SessionWorld::start_attract_mode is not called by this test world")
        }
        fn show_attract_banner(&mut self, _: i32) {
            unreachable!("SessionWorld::show_attract_banner is not called by this test world")
        }
        fn return_to_replay_menu(&mut self) {
            unreachable!("SessionWorld::return_to_replay_menu is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_status_map(&mut self, map: crate::world::manager::MapId) {
            unreachable!("SessionWorld::set_status_map is not called by this test world")
        }
        #[allow(unused_variables)]
        fn game_running(&mut self) -> bool {
            unreachable!("SessionWorld::game_running is not called by this test world")
        }
        fn end_special_sequence(&mut self) {
            unreachable!("SessionWorld::end_special_sequence is not called by this test world")
        }

        #[allow(unused_variables)]
        fn game_mode(&mut self) -> i16 {
            unreachable!("SessionWorld::game_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn player_count(&mut self) -> i32 {
            unreachable!("SessionWorld::player_count is not called by this test world")
        }
        #[allow(unused_variables)]
        fn memory_purged(&mut self) -> i16 {
            unreachable!("SessionWorld::memory_purged is not called by this test world")
        }
        fn in_special_sequence(&mut self) -> bool {
            self.0
        }
        fn special_sequence(&mut self) -> u8 {
            unreachable!("the entrance lookup asks no sequence number")
        }
        fn in_bottles_revenge(&mut self) -> bool {
            unreachable!("the entrance lookup asks no game mode")
        }
        fn in_replay_mode(&mut self) -> bool {
            unreachable!("the entrance lookup asks no replay mode")
        }
        fn replay_entry_unlocked(&mut self, _: crate::session::ReplayEntry) -> bool {
            unreachable!("the entrance lookup asks no replay entry")
        }
        fn population_suppressed(&mut self) -> bool {
            unreachable!("the entrance lookup asks no population state")
        }
        fn in_multiplayer(&mut self) -> bool {
            unreachable!("the entrance lookup asks no multiplayer state")
        }

        #[allow(unused_variables)]
        fn set_game_mode(&mut self, mode: i16, fade_in: i32) {
            unreachable!("SessionWorld::set_game_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn free_game(&mut self) {
            unreachable!("SessionWorld::free_game is not called by this test world")
        }
        #[allow(unused_variables)]
        fn init_game(&mut self, with_fixups: bool) {
            unreachable!("SessionWorld::init_game is not called by this test world")
        }
        fn unlock_frontend_entry(&mut self, _: i32) {
            unreachable!("SessionWorld::unlock_frontend_entry is not called by this test world")
        }
    }

    fn point(map: u16, entrance: i16) -> ReturnPoint {
        ReturnPoint {
            map: MapId(map),
            entrance,
        }
    }

    /// A stack with the points 1 to 4 pushed in this order (4 is the newest).
    fn four_points() -> Transit {
        let mut transit = Transit::default();
        for n in 1..=4 {
            transit.push_return_point(point(n, -(n as i16)));
        }
        transit
    }

    #[test]
    fn a_push_moves_the_points_down_and_loses_the_oldest() {
        let mut transit = four_points();
        assert_eq!(transit.return_point_count(), 4);
        assert_eq!(
            transit.return_points,
            [point(4, -4), point(3, -3), point(2, -2), point(1, -1)]
        );
        transit.push_return_point(point(5, -5));
        assert_eq!(
            transit.return_points,
            [point(5, -5), point(4, -4), point(3, -3), point(2, -2)]
        );
        // The count is not tied to the entries: it goes on to 5.
        assert_eq!(transit.return_point_count(), 5);
    }

    #[test]
    fn a_pop_moves_the_points_up_and_holds_the_oldest_twice() {
        let mut transit = four_points();
        transit.pop_return_point();
        assert_eq!(
            transit.return_points,
            [point(3, -3), point(2, -2), point(1, -1), point(1, -1)]
        );
        assert_eq!(transit.return_point_count(), 3);
    }

    #[test]
    fn the_count_wraps_as_a_byte() {
        let mut transit = Transit::default();
        transit.pop_return_point();
        assert_eq!(transit.return_point_count(), 255);
        transit.push_return_point(point(7, 1));
        assert_eq!(transit.return_point_count(), 0);
        // The count 0 does not hide the point: the map is what is tested.
        assert_eq!(transit.return_point(), Some(point(7, 1)));
    }

    #[test]
    fn the_newest_point_is_none_when_its_map_is_none() {
        let mut transit = Transit::default();
        assert_eq!(transit.return_point(), None);
        // A point with an entrance and no map is no point (a count of 3 is not asked).
        transit.set_newest_return_point(point(0, 9));
        transit.return_point_count = 3;
        assert_eq!(transit.return_point(), None);
        transit.set_newest_return_point(point(0x25, 9));
        assert_eq!(transit.return_point(), Some(point(0x25, 9)));
    }

    #[test]
    fn a_reset_holds_this_point_alone() {
        let mut transit = four_points();
        transit.return_point_count = 200;
        transit.reset_to_return_point(point(9, 8));
        assert_eq!(
            transit.return_points,
            [point(9, 8), point(0, 0), point(0, 0), point(0, 0)]
        );
        assert_eq!(transit.return_point_count(), 1);
    }

    #[test]
    fn clearing_empties_the_entries_and_the_count() {
        let mut transit = four_points();
        transit.clear_return_points();
        assert_eq!(transit, Transit::default());
    }

    #[test]
    fn a_replace_changes_the_first_counted_match_only() {
        let mut transit = four_points();
        transit.return_points[2] = point(4, -4);
        assert!(transit.replace_return_point(point(4, -4), point(8, 8)));
        assert_eq!(
            transit.return_points,
            [point(8, 8), point(3, -3), point(4, -4), point(1, -1)]
        );
        // A match in the map alone or in the entrance alone is no match.
        assert!(!transit.replace_return_point(point(3, 0), point(5, 5)));
        assert!(!transit.replace_return_point(point(0, -3), point(5, 5)));
        // An entry past the count is never replaced.
        transit.return_point_count = 1;
        assert!(!transit.replace_return_point(point(1, -1), point(5, 5)));
        transit.return_point_count = 0;
        assert!(!transit.replace_return_point(point(8, 8), point(5, 5)));
        assert_eq!(transit.return_points[0], point(8, 8));
    }

    #[test]
    fn a_match_among_the_four_is_found_whatever_the_count() {
        let mut transit = four_points();
        transit.return_point_count = 255;
        assert!(transit.replace_return_point(point(1, -1), point(6, 6)));
        assert_eq!(transit.return_points[3], point(6, 6));
    }

    #[test]
    #[should_panic(expected = "passes the four return points without a match")]
    fn a_replace_past_the_four_entries_panics() {
        let mut transit = four_points();
        transit.return_point_count = 5;
        transit.replace_return_point(point(9, 9), point(1, 1));
    }

    #[test]
    fn a_special_sequence_offsets_the_first_eight_entrances() {
        let mut world = Sequence(true);
        for (entrance, marker) in [
            (-1, 0),
            (0, 0),
            (1, 0x80),
            (8, 0x87),
            (9, 0),
            (0x28, 0),
            (0x29, 0),
            (i32::MIN, 0),
            (i32::MAX, 0),
        ] {
            assert_eq!(
                entrance_marker_id(&mut world, entrance),
                marker,
                "{entrance}"
            );
        }
    }

    #[test]
    fn outside_a_special_sequence_the_entrances_one_to_0x28_are_their_markers() {
        let mut world = Sequence(false);
        for (entrance, marker) in [
            (-1, 0),
            (0, 0),
            (1, 1),
            (8, 8),
            (9, 9),
            (0x28, 0x28),
            (0x29, 0),
            (i32::MIN, 0),
            (i32::MAX, 0),
        ] {
            assert_eq!(
                entrance_marker_id(&mut world, entrance),
                marker,
                "{entrance}"
            );
        }
    }
}
