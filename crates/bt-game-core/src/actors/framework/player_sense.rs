//! What the actors know of the players (`core2/1EE5DF0.c`, the framework's
//! 38 functions): wave 4a, group 3 (`player_sense.md`). **Step K0-D
//! declares [`PlayerSense`]** (T9, a field of `Framework`) and the list of
//! players in range; the functions are the unit's.
//!
//! **Step K0-g3 ports five of the 38** (the level-0 core of the plan):
//!
//! - [`refresh_player_sense`] (`func_8010D1E8`): once a frame the main
//!   player's position and four words are copied into the sense;
//! - [`PlayerSense::present`] (`func_8010D23C`) and
//!   [`PlayerSense::position`] (`func_8010D254`): two readers of that copy;
//! - [`PlayerSense::player_within`] (`func_8010CAC0`) and
//!   [`PlayerSense::player_within_cylinder`] (`func_8010CB0C`): the player
//!   against a sphere and a cylinder, answered from the copy without an
//!   up-call.
//!
//! The other 33 functions of the plan (the rest of the range tests, the
//! territory and distance questions, the party's slots) are not ported yet;
//! no entry of `mapping/deferred.toml` waits for these five.
//!
//! **Original global to field.** `D_80136F50` (the position),
//! `D_80136F5C`, `D_80136F5E`, `D_80136F60` and `D_80136F64` are the first
//! five fields of [`PlayerSense`], `D_80136F68` to `D_80136F8C` its
//! `in_range` (not touched by these five functions).
//!
//! **Equivalence decisions.**
//!
//! - \[E\] The two range tests convert their integer arguments to float as
//!   the original does (`(f32)(s32)`), so an argument above `i32::MAX`
//!   reads as negative, as it does in the original (the `u32` parameter of
//!   `player_within` is the plan's, §5.4; its callers pass small
//!   constants).
//! - \[E\] The refresh stores each value as soon as the up-call returns it,
//!   in the original's order (position, present, noticeable, transformation,
//!   movement class); the up-calls read nothing of the sense, so the
//!   order cannot be seen, but it is the original's.
//! - \[E\] `present` and `noticeable` keep the low half of the word the
//!   up-call returns (the original stores into an `s16`, O1).
//! - The bridge: this module replaces `PendingFramework::refresh_player_sense`
//!   and `PendingFramework::player_sense_position`; the manager's call sites
//!   call [`refresh_player_sense`] and read [`PlayerSense::position`].

use super::super::player::PlayerSlot;
use super::world::{ActorWorld, CameraWorld, CutsceneWorld, PlayerWorld};
use bt_core::math::geometry::{is_point_in_cylinder, is_point_in_sphere};
use bt_core::math::vec3::Vec3;

/// What the actors know of the players (`D_80136F50` to `D_80136F8C`); the
/// frame's refresh fills it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerSense {
    /// Where the main player was at the refresh (`D_80136F50`).
    pub position: Vec3,
    /// The low half of the word `PlayerWorld::main_player_present` hands
    /// out (`D_80136F5C`; O1). 0 while the sense is inactive.
    pub present: i16,
    /// The low half of the word `PlayerWorld::main_player_noticeable` hands
    /// out (`D_80136F5E`; O1).
    pub noticeable: i16,
    /// The main player's transformation (`D_80136F60`).
    pub transformation: i32,
    /// The main player's movement class (`D_80136F64`).
    pub movement_class: i32,
    /// The players the last range query found (`D_80136F68`).
    pub in_range: PlayersInRange,
}

/// The result of the last range query and the place its reader has reached
/// (`D_80136F68`: eight slots, the count, and the cursor `D_80136F8C`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayersInRange {
    /// The slots found, in ascending order.
    pub slots: [i32; PlayersInRange::ROOM],
    /// How many were found.
    pub count: i32,
    /// The next slot the reader takes.
    pub cursor: i32,
}

impl PlayerSense {
    /// Whether the main player is in play, as the refresh stored it (the
    /// halfword, sign-extended by the caller as the original's `int`
    /// result).
    #[doc(alias = "func_8010D23C")]
    pub fn present(&self) -> i16 {
        self.present
    }

    /// Where the main player was at the refresh.
    #[doc(alias = "func_8010D254")]
    pub fn position(&self) -> Vec3 {
        self.position
    }

    /// Whether the main player is in play and within `radius` of `centre`
    /// (on the sphere counts as within). False while the sense says the
    /// player is not present. The radius is read as the original's `int`.
    #[doc(alias = "func_8010CAC0")]
    pub fn player_within(&self, centre: &Vec3, radius: u32) -> bool {
        if self.present == 0 {
            return false;
        }
        is_point_in_sphere(centre, radius as i32 as f32, &self.position)
    }

    /// Whether the main player is in play and inside the upright cylinder
    /// around `centre`: `top` and `bottom` are heights relative to the
    /// centre (the lower may be negative), the radius excludes its circle.
    /// False while the sense says the player is not present.
    #[doc(alias = "func_8010CB0C")]
    pub fn player_within_cylinder(
        &self,
        centre: &Vec3,
        radius: i32,
        top: i32,
        bottom: i32,
    ) -> bool {
        if self.present == 0 {
            return false;
        }
        is_point_in_cylinder(
            centre,
            radius as f32,
            top as f32,
            bottom as f32,
            &self.position,
        )
    }
}

/// Copies what the actors need to know of the main player into the sense:
/// the position and the words for "in play", "may be noticed", the
/// transformation and the movement class. The frame's update runs it before
/// the actors.
#[doc(alias = "func_8010D1E8")]
pub fn refresh_player_sense<W: ActorWorld + PlayerWorld>(world: &mut W) {
    let position = world.player_position();
    world.framework_mut().player_sense.position = position;
    let present = world.main_player_present();
    world.framework_mut().player_sense.present = present as i16;
    let noticeable = world.main_player_noticeable();
    world.framework_mut().player_sense.noticeable = noticeable as i16;
    let transformation = world.main_player_transformation();
    world.framework_mut().player_sense.transformation = transformation;
    let movement_class = world.main_player_movement_class();
    world.framework_mut().player_sense.movement_class = movement_class;
}

impl PlayersInRange {
    /// R-4.11: the original writes past the eight slots into its own count
    /// if more players are found; the port panics.
    pub const ROOM: usize = 8;

    /// The players found, in ascending slot order.
    pub fn found(&self) -> impl Iterator<Item = PlayerSlot> + '_ {
        let count = usize::try_from(self.count).unwrap_or(0).min(Self::ROOM);
        self.slots.iter().take(count).map(|slot| PlayerSlot(*slot))
    }
}

/// Where the camera should look for the player: the player's position when
/// the sense says the main player is present and no cutscene runs, else the
/// camera's position. The cutscene is asked only when the player is present.
#[doc(alias = "func_8010D640")]
pub fn player_or_camera_position_in_play<W>(world: &mut W) -> Vec3
where
    W: ActorWorld + PlayerWorld + CutsceneWorld + CameraWorld,
{
    if world.framework().player_sense.present() != 0 && !world.in_cutscene() {
        world.player_position()
    } else {
        world.camera_position()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_players_found_are_the_first_count_slots() {
        let mut range = PlayersInRange::default();
        assert_eq!(range.found().count(), 0);
        range.slots = [3, 5, 7, 0, 0, 0, 0, 0];
        range.count = 3;
        assert_eq!(
            range.found().collect::<Vec<_>>(),
            [PlayerSlot(3), PlayerSlot(5), PlayerSlot(7)]
        );
        range.count = -2;
        assert_eq!(range.found().count(), 0);
        range.count = 99;
        assert_eq!(range.found().count(), PlayersInRange::ROOM);
        assert_eq!(PlayersInRange::ROOM, 8);
    }

    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;

    fn sense(present: i16, position: Vec3) -> PlayerSense {
        PlayerSense {
            present,
            position,
            ..PlayerSense::default()
        }
    }

    #[test]
    fn nobody_is_within_anything_while_the_player_is_not_present() {
        let sense = sense(0, Vec3::new(1.0, 2.0, 3.0));
        let here = Vec3::new(1.0, 2.0, 3.0);
        assert!(!sense.player_within(&here, 100));
        assert!(!sense.player_within_cylinder(&here, 100, 100, -100));
        let sense = PlayerSense {
            present: 1,
            ..sense
        };
        assert!(sense.player_within(&here, 0));
        assert!(sense.player_within_cylinder(&here, 1, 0, 0));
    }

    #[test]
    fn the_sphere_includes_its_surface_and_the_cylinder_excludes_its_circle() {
        let sense = sense(-1, Vec3::new(10.0, 0.0, 0.0));
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        // Distance 5 from the centre: on the sphere, but not inside the circle.
        assert!(sense.player_within(&at(5.0), 5));
        assert!(!sense.player_within(&at(5.0), 4));
        assert!(!sense.player_within_cylinder(&at(5.0), 5, 10, -10));
        assert!(sense.player_within_cylinder(&at(5.0), 6, 10, -10));
        // The heights are inclusive and relative to the centre.
        let sense = self::sense(1, Vec3::new(10.0, 3.0, 0.0));
        let centre = Vec3::new(10.0, 0.0, 0.0);
        assert!(sense.player_within_cylinder(&centre, 1, 3, 0));
        assert!(!sense.player_within_cylinder(&centre, 1, 2, 0));
        assert!(sense.player_within_cylinder(&centre, 1, 4, 3));
        assert!(!sense.player_within_cylinder(&centre, 1, 4, 4));
    }

    #[test]
    fn a_radius_is_read_as_a_signed_integer() {
        let sense = sense(1, Vec3::default());
        // 0xFFFFFFFF is -1: radius squared 1, so the player at distance 1 is within.
        assert!(sense.player_within(&Vec3::new(1.0, 0.0, 0.0), u32::MAX));
        assert!(!sense.player_within(&Vec3::new(2.0, 0.0, 0.0), u32::MAX));
    }

    /// A world of the main player: the up-calls answer fixed values and are
    /// logged.
    #[derive(Default)]
    struct Party {
        framework: Framework,
        log: Vec<&'static str>,
    }

    impl ActorWorld for Party {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the sense asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the sense asks no kind")
        }
    }

    impl PlayerWorld for Party {
        unreached_player_world!("the player sense test world");
        fn main_player(&mut self) -> PlayerSlot {
            unreachable!("the refresh asks no slot")
        }
        fn player_position(&mut self) -> Vec3 {
            self.log.push("position");
            Vec3::new(4.0, 5.0, 6.0)
        }
        fn player_position_of(&mut self, _: PlayerSlot) -> Vec3 {
            unreachable!("the refresh asks no slot")
        }
        fn main_player_present(&mut self) -> i32 {
            self.log.push("present");
            0x1_0001
        }
        fn main_player_noticeable(&mut self) -> i32 {
            self.log.push("noticeable");
            -1
        }
        fn main_player_transformation(&mut self) -> i32 {
            self.log.push("transformation");
            7
        }
        fn main_player_movement_class(&mut self) -> i32 {
            self.log.push("movement_class");
            0x10
        }
    }

    #[test]
    fn the_refresh_keeps_the_low_half_of_the_two_words_and_asks_in_order() {
        let mut world = Party::default();
        world.framework.player_sense.in_range.count = 3;
        refresh_player_sense(&mut world);
        let sense = &world.framework.player_sense;
        assert_eq!(sense.position(), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!((sense.present(), sense.noticeable), (1, -1));
        assert_eq!((sense.transformation, sense.movement_class), (7, 0x10));
        // The list of players in range is not the refresh's.
        assert_eq!(sense.in_range.count, 3);
        assert_eq!(
            world.log,
            [
                "position",
                "present",
                "noticeable",
                "transformation",
                "movement_class"
            ]
        );
    }

    #[test]
    fn the_sense_starts_inactive() {
        let sense = PlayerSense::default();
        assert_eq!((sense.present, sense.noticeable), (0, 0));
        assert_eq!(sense.in_range.count, 0);
    }
}
