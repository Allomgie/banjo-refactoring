//! `world::transit::restart` (TU `su/restart.c`, overlay `surestart`): where a transformation
//! goes back to when it ends.
//!
//! | Original | Port |
//! |---|---|
//! | `surestart_entrypoint_0` | [`restart_as`] |
//!
//! Original globals: the twenty rows of `D_808000D0_surestart` (ROM content) are
//! [`RestartTable`](super::RestartTable), filled by the loader; `D_80800148_surestart`
//! (two words, no reader) is not loaded.
//!
//! Equivalence decisions:
//!
//! - **\[E\] The services.** What the restart asks of the rest of the game is the narrow
//!   trait [`RestartServices`] (the map, the flag); the return points are
//!   [`Transit`](super::Transit)'s own (a direct callee).
//! - **\[E\] The halfwords.** A row's maps are the original's halfwords: the home map is
//!   compared sign-extended with the current map (an unsigned halfword), as the original's
//!   `int` comparison does; the respawn map and the entrance are pushed as the low
//!   halfwords of what the original passes on.

use super::{ReturnPoint, TransitState};
use crate::actors::player::TransformationId;
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;

/// `MAP_13E_CCL_MUMBO`: with [`CCL_MINGY_JONGO`] the home maps of the cloud huts.
pub const CCL_MUMBO: MapId = MapId(0x13E);
/// `MAP_13F_CCL_MINGY_JONGO`.
pub const CCL_MINGY_JONGO: MapId = MapId(0x13F);
/// `FLAG_40A_RANDOMISER_CCL_SKULL_1`: while it is clear, the cloud huts' restart is the entrance 9.
pub const CCL_SKULL_1: GameFlag = GameFlag(0x40A);
/// The entrance of the cloud huts while [`CCL_SKULL_1`] is clear.
const CCL_HUT_ENTRANCE: i16 = 9;

/// T4 \[fixed; R-1.10\]. A row of the restart table (`D_808000D0_surestart`): ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RestartRow {
    /// The map the transformation restarts in.
    pub respawn_map: MapId,
    /// The map the row holds in; 0: in any.
    pub home_map: MapId,
    /// The transformation the row is for.
    pub transformation: TransformationId,
    /// The entrance of the respawn map.
    pub entrance: u8,
}

/// What the restart asks of the rest of the game.
pub trait RestartServices: TransitState {
    /// `func_800EA05C`. The map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `func_800DA298`. A game flag's value.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
}

/// F20 \[fixed\]. Sets where a transformation goes back to when it ends. Banjo-Kazooie takes
/// the way back of the return points (pops one); every other one the first row of the table
/// that is for it and holds in the current map (home map 0: any) pushes the row's place
/// as a return point (the cloud huts, while their flag is clear, with the entrance 9). A
/// transformation with no row changes nothing. The current map is read first.
#[doc(alias = "surestart_entrypoint_0")]
#[doc(alias = "_surestart_entrypoint_0")]
pub fn restart_as<W: RestartServices>(world: &mut W, transformation: TransformationId) {
    let current = world.current_map();
    if transformation == TransformationId::BANJO_KAZOOIE {
        world.transit_mut().pop_return_point();
        return;
    }
    let rows = world.transit().restart_table.rows.clone();
    for row in rows {
        if row.transformation != transformation {
            continue;
        }
        let home = i32::from(row.home_map.0 as i16);
        if home != 0 && i32::from(current.0) != home {
            continue;
        }
        let mut entrance = i16::from(row.entrance);
        if (row.home_map == CCL_MUMBO || row.home_map == CCL_MINGY_JONGO)
            && !world.progress_flag(CCL_SKULL_1)
        {
            entrance = CCL_HUT_ENTRANCE;
        }
        world.transit_mut().push_return_point(ReturnPoint {
            map: row.respawn_map,
            entrance,
        });
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::super::Transit;
    use super::*;

    struct Probe {
        transit: Transit,
        map: MapId,
        flag: bool,
        flag_reads: Vec<u16>,
    }

    impl TransitState for Probe {
        fn transit(&self) -> &Transit {
            &self.transit
        }
        fn transit_mut(&mut self) -> &mut Transit {
            &mut self.transit
        }
    }

    impl RestartServices for Probe {
        fn current_map(&mut self) -> MapId {
            self.map
        }
        fn progress_flag(&mut self, flag: GameFlag) -> bool {
            self.flag_reads.push(flag.0);
            self.flag
        }
    }

    fn row(respawn: u16, home: u16, transformation: u8, entrance: u8) -> RestartRow {
        RestartRow {
            respawn_map: MapId(respawn),
            home_map: MapId(home),
            transformation: TransformationId(transformation),
            entrance,
        }
    }

    fn probe(rows: Vec<RestartRow>, map: u16) -> Probe {
        let mut transit = Transit::default();
        transit.restart_table.rows = rows;
        Probe {
            transit,
            map: MapId(map),
            flag: false,
            flag_reads: Vec::new(),
        }
    }

    fn newest(world: &Probe) -> ReturnPoint {
        world.transit.return_points[0]
    }

    #[test]
    fn banjo_kazooie_pops_a_return_point() {
        let mut world = probe(vec![row(0x10, 0, 1, 2)], 5);
        world.transit.push_return_point(ReturnPoint {
            map: MapId(0x20),
            entrance: 3,
        });
        world.transit.push_return_point(ReturnPoint {
            map: MapId(0x21),
            entrance: 4,
        });
        restart_as(&mut world, TransformationId::BANJO_KAZOOIE);
        assert_eq!(
            newest(&world).map,
            MapId(0x20),
            "the table's row is not used"
        );
        assert_eq!(world.transit.return_point_count, 1);
    }

    #[test]
    fn the_first_row_of_the_transformation_in_the_current_map_is_pushed() {
        let rows = vec![
            row(0x10, 0x30, 8, 2),
            row(0x11, 0, 8, 3),
            row(0x12, 0, 8, 4),
        ];
        let mut world = probe(rows.clone(), 0x30);
        restart_as(&mut world, TransformationId(8));
        assert_eq!(
            newest(&world),
            ReturnPoint {
                map: MapId(0x10),
                entrance: 2
            }
        );
        let mut world = probe(rows.clone(), 0x31);
        restart_as(&mut world, TransformationId(8));
        assert_eq!(
            newest(&world),
            ReturnPoint {
                map: MapId(0x11),
                entrance: 3
            },
            "home map 0 holds anywhere"
        );
        let mut world = probe(rows, 0x30);
        restart_as(&mut world, TransformationId(9));
        assert_eq!(world.transit.return_point_count, 0, "no row: nothing");
    }

    #[test]
    fn the_home_map_is_compared_signed() {
        // A home map of 0xFFFF is the halfword -1: it never equals a current map of 0xFFFF's `int`.
        let mut world = probe(vec![row(0x10, 0xFFFF, 8, 2)], 0xFFFF);
        restart_as(&mut world, TransformationId(8));
        assert_eq!(world.transit.return_point_count, 0);
    }

    #[test]
    fn the_cloud_huts_restart_at_entrance_9_while_the_flag_is_clear() {
        for hut in [0x13E, 0x13F] {
            let mut world = probe(vec![row(0x40, hut, 0xD, 0x16)], hut);
            restart_as(&mut world, TransformationId::MUMBO);
            assert_eq!(
                newest(&world),
                ReturnPoint {
                    map: MapId(0x40),
                    entrance: 9
                }
            );
            assert_eq!(world.flag_reads, [0x40A]);
            let mut world = probe(vec![row(0x40, hut, 0xD, 0x16)], hut);
            world.flag = true;
            restart_as(&mut world, TransformationId::MUMBO);
            assert_eq!(
                newest(&world),
                ReturnPoint {
                    map: MapId(0x40),
                    entrance: 0x16
                }
            );
        }
        let mut world = probe(vec![row(0x40, 0x13D, 0xD, 0x16)], 0x13D);
        restart_as(&mut world, TransformationId::MUMBO);
        assert!(world.flag_reads.is_empty(), "another home map does not ask");
        assert_eq!(newest(&world).entrance, 0x16);
    }
}
