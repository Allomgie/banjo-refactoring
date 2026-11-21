//! Warps, return points and entrances.
//!
//! The entrance lookup of `overlays/ge/markersDll.c` is ported here (wave 4a,
//! the rest of group 2's registry plan, Q-g2-31): [`entrance_marker_id`].
//!
//! **Wave 4b's step K0-D declares this module's shared items.** What is declared
//! here: the state [`Transit`] (S4) with the state trait [`TransitState`] (F1),
//! the return point [`ReturnPoint`] and the service trait [`TransitWorld`] (F23
//! and the methods `g1/transit.md` adds by R-up and R-leaf). The functions of
//! the TUs `core2/1E78170.c`, `core2/1E78BF0.c` and `core2/1E80A70.c` come with
//! the unit `g1/transit.md`: [`warp_request`] is its second file, the rest are
//! methods on [`Transit`] and free functions of this file. The warp request's
//! record is [`WarpRequest`](crate::world::manager::WarpRequest), a part of
//! `world::manager`'s [`GameCore`](crate::world::manager::GameCore) (Q-4b-5).
//!
//! Original globals: `D_80127040` +0x10 to +0x20 are [`Transit::return_points`]
//! and [`Transit::return_point_count`]. The leaves' records
//! ([`Transit::warps`] and the tables) are 4d's: provisional until it ports them.

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::NodePropRef;
use crate::actors::player::PlayerSlot;
use crate::session::SessionWorld;
use crate::world::manager::{MapId, WarpKind};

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
/// is 4d's leaf, which completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Warps {}

/// The goto tables (4d L8 `goto`, T2; ROM content, filled by `bt_game`'s
/// loader). **Provisional declaration of wave 4b's step K0-D** (P4-04).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GotoTables {}

/// The restart table (4d L8, T5; ROM content). **Provisional declaration of
/// wave 4b's step K0-D** (P4-04).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestartTable {}

/// The Chuffy tables (4d L8, U5; ROM content). **Provisional declaration of
/// wave 4b's step K0-D** (P4-04).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChuffyTables {}

/// The map-exit tables (4d L8, U7; ROM content). **Provisional declaration of
/// wave 4b's step K0-D** (P4-04).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapExitTables {}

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

#[cfg(test)]
mod tests {
    use super::*;

    struct Sequence(bool);

    impl SessionWorld for Sequence {
        #[allow(unused_variables)]
        fn game_mode(&mut self) -> i16 {
            unreachable!("SessionWorld::game_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn player_count(&mut self) -> i32 {
            unreachable!("SessionWorld::player_count is not called by this test world")
        }
        fn in_special_sequence(&mut self) -> bool {
            self.0
        }
        fn special_sequence(&mut self) -> u8 {
            unreachable!("the entrance lookup asks no sequence number")
        }
        fn in_story_mode(&mut self) -> bool {
            unreachable!("the entrance lookup asks no game mode")
        }
        fn in_replay_mode(&mut self) -> bool {
            unreachable!("the entrance lookup asks no replay mode")
        }
        fn replay_entry_unlocked(&mut self, _: i32) -> bool {
            unreachable!("the entrance lookup asks no replay entry")
        }
        fn population_suppressed(&mut self) -> bool {
            unreachable!("the entrance lookup asks no population state")
        }
        fn in_multiplayer(&mut self) -> bool {
            unreachable!("the entrance lookup asks no multiplayer state")
        }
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
