//! `subsystems::combat::homing` (TU `su/missilehome.c`): a projectile's homing, the record the
//! stinger, the torpedo and the eggs keep inside their own state, and the two per-frame steps
//! that use it.
//!
//! Each frame the holder asks [`search_target`] for a target (an actor of a kind in a cone,
//! found through the actor link, or, on maps that let players hit players, a player in the
//! cone) and then calls [`steer`], which turns the projectile's velocity towards the target:
//! at once, keeping the speed ([`turn_at_once`]), or by a steering vector of the turn rate per
//! second ([`turn_limited`]).
//!
//! # Provenance
//!
//! All nine functions of the TU are ported here: the five setters as methods of [`Homing`], the
//! two entry points that need the world as free functions, and the two turns as pure helpers.
//! The original has no global state and no initialised data (the turn rate's default is a
//! literal of the code).
//!
//! - The record is `MissileS`, 0x14 bytes: the actor link of the kit ([`TrackedActor`], 8
//!   bytes) sits at +0x0C. The pad byte +0x0B has no writer and no reader and is not a field.
//! - The projectile's velocity (the holder's local block) is state of the holder, not of the
//!   world: the steps take it as a parameter, as the movement steps take their `Motion`.
//! - The original's `_sumissilehome_entrypoint_3` is declared `int` but has no `return`; nothing
//!   reads the register, so the port returns nothing. Entry point 0 passes the record as a
//!   second argument to the link's clear, which takes one: dropped.
//!
//! # Glitch candidate
//!
//! The original steers towards a local `target_pos` that only the nearest-target-point lookup
//! writes. A tracked actor whose target points all lie out of reach leaves the local as it
//! was on the stack, and the original steers towards whatever that slot held. The port
//! panics instead ("homing: no target point within reach"; DEVIATIONS row).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kit::link::TrackedActor;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::{self, Vec3};

/// How far above a found player's position the projectile aims.
const PLAYER_AIM_HEIGHT: f32 = 60.0;
/// The turn rate a reset record starts with.
const DEFAULT_TURN_RATE: f32 = 6000.0;

/// T22. The homing of a projectile (`su/missilehome.c`, 0x14 bytes), embedded in the
/// projectile's own state (the kit's rule of 4a §4.6). Embedded by the stinger, the torpedo and
/// the eggs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Homing {
    /// +0x00 (a byte): whose targets are searched; [`PlayerSlot::NONE`] after
    /// [`reset`](Self::reset).
    pub searcher: PlayerSlot,
    /// +0x01 (a byte): the player found; the original's negative byte is `None`.
    pub target_player: Option<PlayerSlot>,
    /// +0x02: the marker kind to track; -1 for any.
    pub tracked_kind: i16,
    /// +0x04: the length of the steering added to the velocity per second while the turn is
    /// [`TurnMode::LIMITED`].
    pub turn_rate: f32,
    /// +0x08: whether the actor behind the link is the target. Every writer stores 0 or 1.
    pub track_actor: bool,
    /// +0x09: whether players are tracked: the setter stores its caller's byte as it comes, the
    /// readers only test it for non-zero ([`tracks_player`](Self::tracks_player)).
    pub track_player: u8,
    /// +0x0A.
    pub turn_mode: TurnMode,
    /// +0x0C: the tracked actor.
    pub link: TrackedActor,
}

/// T12. How the velocity turns towards the target. The original's reader tests for 1 and
/// turns at once for anything else, so the type holds the byte as it comes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TurnMode(pub u8);

impl TurnMode {
    /// By a steering vector of the turn rate per second.
    pub const LIMITED: TurnMode = TurnMode(1);
    /// At once, keeping the speed.
    pub const INSTANT: TurnMode = TurnMode(2);
}

impl Homing {
    /// Nothing tracked, no searcher, no player, the default turn rate, turning at once, and the
    /// link cleared.
    #[doc(alias = "sumissilehome_entrypoint_0")]
    pub fn reset(&mut self) {
        self.track_actor = false;
        self.track_player = 0;
        self.searcher = PlayerSlot::NONE;
        self.target_player = None;
        self.turn_rate = DEFAULT_TURN_RATE;
        self.turn_mode = TurnMode::INSTANT;
        self.link.clear();
    }

    /// Tracks the markers of `kind` (its low halfword; -1 for any).
    #[doc(alias = "sumissilehome_entrypoint_1")]
    pub fn track_actors(&mut self, kind: i32) {
        self.track_actor = true;
        self.tracked_kind = kind as i16;
    }

    /// Limits the turn to `turn_rate` per second.
    #[doc(alias = "sumissilehome_entrypoint_2")]
    pub fn limit_turn(&mut self, turn_rate: f32) {
        self.turn_mode = TurnMode::LIMITED;
        self.turn_rate = turn_rate;
    }

    /// Sets the player whose targets are searched: the slot's low byte, read back as a signed
    /// byte.
    #[doc(alias = "sumissilehome_entrypoint_3")]
    pub fn set_searcher(&mut self, player: PlayerSlot) {
        self.searcher = PlayerSlot(i32::from(player.0 as i8));
    }

    /// Sets whether players are tracked: the low byte of `on`, as it comes.
    #[doc(alias = "sumissilehome_entrypoint_4")]
    pub fn set_track_player(&mut self, on: i32) {
        self.track_player = on as u8;
    }

    /// Whether players are tracked: the byte is not 0.
    pub fn tracks_player(&self) -> bool {
        self.track_player != 0
    }
}

/// What [`search_target`] and [`steer`] need of the world: the actors and their markers (the
/// framework), the cone searches for actors and for players, the map's options, the players'
/// positions and the frame's time step. Each method is a service of another unit that the
/// world answers with that unit's function; the trait is narrow so that the adapters of the
/// oracle implement only what the two steps ask.
pub trait HomingEnv: ActorWorld {
    /// `func_8010A01C`. The marker of `kind` (-1: any) whose target point is nearest `origin`
    /// inside the cone along `direction`, if any.
    fn nearest_marker_in_cone(
        &mut self,
        origin: &Vec3,
        direction: &Vec3,
        length: f32,
        radius: f32,
        kind: i32,
    ) -> Option<MarkerId>;

    /// `func_8010A2FC`. The target point of `actor` nearest `reference`; `None` when no point
    /// lies within reach.
    fn nearest_target_point(&mut self, actor: ActorIndex, reference: &Vec3) -> Option<Vec3>;

    /// `func_8010D490`. The nearest player in play, but for `skip`, inside the cone.
    fn nearest_player_in_cone(
        &mut self,
        origin: &Vec3,
        direction: &Vec3,
        length: f32,
        radius: f32,
        skip: Option<PlayerSlot>,
    ) -> Option<PlayerSlot>;

    /// `func_800EA068(0x4000)`. Whether the map lets players hit players.
    fn players_hit_players(&mut self) -> bool;

    /// `func_800F5A00`. Where the player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;

    /// `func_800D8FF8`. The frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;
}

/// A frame's search for a target along the projectile's velocity, in a cone of `length` and
/// `radius` from the projectile's position.
///
/// With actors tracked, the nearest marker of the tracked kind in the cone becomes the link,
/// and tracking stops when the link holds no actor. With players tracked, the nearest other
/// player in the cone is found, but only when actors are not tracked and the map lets players
/// hit players; the result (`None` when the search did not run) is stored whenever players are
/// tracked.
///
/// # Panics
///
/// As the cone searches and the link's lookups.
#[doc(alias = "sumissilehome_entrypoint_5")]
pub fn search_target<W: HomingEnv>(
    world: &mut W,
    projectile: ActorIndex,
    homing: &mut Homing,
    velocity: &Vec3,
    length: f32,
    radius: f32,
) {
    if !homing.track_actor && !homing.tracks_player() {
        return;
    }
    let position = world.framework().actors.get(projectile).position;
    if homing.track_actor {
        let found = world.nearest_marker_in_cone(
            &position,
            velocity,
            length,
            radius,
            i32::from(homing.tracked_kind),
        );
        homing.link.track(world.framework(), found);
        if homing.link.actor(world.framework()).is_none() {
            homing.track_actor = false;
        }
    }
    if homing.tracks_player() {
        let mut found = None;
        if !homing.track_actor && world.players_hit_players() {
            // Any searcher byte but -1 names a slot; one outside the roster matches no player.
            let skip = Some(homing.searcher).filter(|slot| !slot.is_none());
            found = world.nearest_player_in_cone(&position, velocity, length, radius, skip);
        }
        homing.target_player = found;
    }
}

/// Turns the projectile's velocity towards the linked actor's nearest target point, or towards
/// a point 60 above the found player; the turn is at once or limited as the
/// record says. A link that holds no actor stops the tracking; with players tracked and none
/// found, nothing happens.
///
/// # Panics
///
/// "homing: no target point within reach", when the tracked actor's target points all lie out
/// of reach (a glitch candidate, see the module's documentation).
#[doc(alias = "sumissilehome_entrypoint_6")]
pub fn steer<W: HomingEnv>(
    world: &mut W,
    projectile: ActorIndex,
    homing: &mut Homing,
    velocity: &mut Vec3,
) {
    let position = world.framework().actors.get(projectile).position;
    let target = if homing.track_actor {
        let Some(actor) = homing.link.actor(world.framework()) else {
            homing.track_actor = false;
            return;
        };
        world
            .nearest_target_point(actor, &position)
            .expect("homing: no target point within reach")
    } else {
        let Some(player) = homing.target_player.filter(|_| homing.tracks_player()) else {
            return;
        };
        let mut point = world.player_position(player);
        point.y += PLAYER_AIM_HEIGHT;
        point
    };
    if homing.turn_mode == TurnMode::LIMITED {
        let step = world.frame_delta() * homing.turn_rate;
        turn_limited(&position, velocity, &target, step);
    } else {
        turn_at_once(&position, velocity, &target);
    }
}

/// Turns the velocity towards `target` at once, keeping its speed.
#[doc(alias = "func_80800178_sumissilehome")]
pub fn turn_at_once(position: &Vec3, velocity: &mut Vec3, target: &Vec3) {
    let speed = vec3::length(velocity);
    vec3::subtract(velocity, target, position);
    vec3::set_length(velocity, speed);
}

/// Turns the velocity towards `target` by a steering vector of length `step` (the caller's frame
/// time times the turn rate), keeping its speed.
#[doc(alias = "func_808001C8_sumissilehome")]
pub fn turn_limited(position: &Vec3, velocity: &mut Vec3, target: &Vec3, step: f32) {
    let speed = vec3::length(velocity);
    let mut steering = Vec3::ZERO;
    vec3::subtract(&mut steering, target, position);
    vec3::set_length(&mut steering, step);
    vec3::add_assign(velocity, &steering);
    vec3::set_length(velocity, speed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorId, ActorInfo};
    use crate::actors::framework::markers::MarkerStamp;
    use crate::actors::framework::{Actor, Actors, Framework, KindRef};

    /// A world that answers the services with what a test sets, and logs the questions.
    struct Probe {
        framework: Framework,
        marker: Option<MarkerId>,
        target_point: Option<Vec3>,
        player: Option<PlayerSlot>,
        hit_players: bool,
        player_at: Vec3,
        delta: f32,
        log: Vec<String>,
    }

    impl ActorWorld for Probe {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the homing asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the homing asks no kind")
        }
    }

    impl HomingEnv for Probe {
        fn nearest_marker_in_cone(
            &mut self,
            _: &Vec3,
            _: &Vec3,
            _: f32,
            _: f32,
            kind: i32,
        ) -> Option<MarkerId> {
            self.log.push(format!("markers of kind {kind}"));
            self.marker
        }
        fn nearest_target_point(&mut self, _: ActorIndex, _: &Vec3) -> Option<Vec3> {
            self.log.push("target point".into());
            self.target_point
        }
        fn nearest_player_in_cone(
            &mut self,
            _: &Vec3,
            _: &Vec3,
            _: f32,
            _: f32,
            skip: Option<PlayerSlot>,
        ) -> Option<PlayerSlot> {
            self.log.push(format!("players, skipping {skip:?}"));
            self.player
        }
        fn players_hit_players(&mut self) -> bool {
            self.hit_players
        }
        fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
            self.player_at
        }
        fn frame_delta(&mut self) -> f32 {
            self.log.push("frame time".into());
            self.delta
        }
    }

    /// The projectile is actor 1, at the origin; actor 0 is the one a link tracks, through
    /// the marker 0 (running number 5).
    fn probe() -> Probe {
        let mut framework = Framework {
            actors: Actors::from_actors(vec![Actor::default(), Actor::default()]),
            ..Framework::default()
        };
        framework.markers.get_mut(MarkerId(0)).stamp = MarkerStamp(10);
        Probe {
            framework,
            marker: None,
            target_point: None,
            player: None,
            hit_players: false,
            player_at: Vec3::ZERO,
            delta: 0.5,
            log: Vec::new(),
        }
    }

    const PROJECTILE: ActorIndex = ActorIndex(1);

    /// A record that tracks actor 0 through a valid link.
    fn tracking(world: &Probe) -> Homing {
        let mut homing = Homing::default();
        homing.reset();
        homing.track_actors(7);
        homing.link.track(&world.framework, Some(MarkerId(0)));
        homing
    }

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    #[test]
    fn a_reset_record_tracks_nothing() {
        let mut homing = Homing {
            searcher: PlayerSlot(3),
            target_player: Some(PlayerSlot(2)),
            tracked_kind: 9,
            turn_rate: 1.0,
            track_actor: true,
            track_player: 1,
            turn_mode: TurnMode::LIMITED,
            link: TrackedActor {
                marker: Some(MarkerId(0)),
                number: 5,
            },
        };
        homing.reset();
        assert_eq!(homing.searcher, PlayerSlot::NONE);
        assert_eq!(homing.target_player, None);
        assert_eq!(homing.tracked_kind, 9, "the kind stays");
        assert_eq!(homing.turn_rate, 6000.0);
        assert!(!homing.track_actor && !homing.tracks_player());
        assert_eq!(homing.turn_mode, TurnMode::INSTANT);
        assert_eq!(homing.link, TrackedActor::default());
    }

    #[test]
    fn the_setters_keep_the_low_bytes() {
        let mut homing = Homing::default();
        homing.track_actors(0x1_0007);
        assert!(homing.track_actor);
        assert_eq!(homing.tracked_kind, 7);
        homing.track_actors(0x1C7);
        assert_eq!(homing.tracked_kind, 0x1C7);
        homing.track_actors(-1);
        assert_eq!(homing.tracked_kind, -1);
        homing.limit_turn(1200.0);
        assert_eq!(
            (homing.turn_mode, homing.turn_rate),
            (TurnMode::LIMITED, 1200.0)
        );
        homing.set_searcher(PlayerSlot(0x1FF));
        assert_eq!(homing.searcher, PlayerSlot::NONE);
        homing.set_searcher(PlayerSlot(0x80));
        assert_eq!(homing.searcher, PlayerSlot(-128));
        homing.set_searcher(PlayerSlot(3));
        assert_eq!(homing.searcher, PlayerSlot(3));
        homing.set_track_player(0x100);
        assert!(!homing.tracks_player());
        homing.set_track_player(0xFF);
        assert!(homing.tracks_player());
        assert_eq!(homing.track_player, 0xFF);
    }

    #[test]
    fn a_turn_at_once_keeps_the_speed() {
        let mut velocity = v(3.0, 0.0, 0.0);
        turn_at_once(&v(1.0, 1.0, 1.0), &mut velocity, &v(1.0, 11.0, 1.0));
        assert_eq!(velocity, v(0.0, 3.0, 0.0));
        let mut still = v(0.0, 0.0, 0.0);
        turn_at_once(&v(1.0, 1.0, 1.0), &mut still, &v(1.0, 11.0, 1.0));
        assert_eq!(
            still,
            Vec3::ZERO,
            "a velocity of zero has no direction to keep"
        );
        let mut on_target = v(3.0, 0.0, 0.0);
        turn_at_once(&v(1.0, 1.0, 1.0), &mut on_target, &v(1.0, 1.0, 1.0));
        assert_eq!(
            on_target,
            Vec3::ZERO,
            "a target on the position leaves the zero vector"
        );
    }

    #[test]
    fn a_limited_turn_adds_the_step_and_keeps_the_speed() {
        let mut velocity = v(3.0, 0.0, 0.0);
        turn_limited(&Vec3::ZERO, &mut velocity, &v(0.0, 10.0, 0.0), 4.0);
        assert!((velocity.x - 1.8).abs() < 1e-6 && (velocity.y - 2.4).abs() < 1e-6);
        let mut on_target = v(3.0, 0.0, 0.0);
        turn_limited(&Vec3::ZERO, &mut on_target, &Vec3::ZERO, 4.0);
        assert_eq!(
            on_target,
            v(3.0, 0.0, 0.0),
            "no steering towards the position itself"
        );
    }

    #[test]
    fn a_search_with_nothing_tracked_asks_nothing() {
        let mut world = probe();
        let mut homing = Homing {
            target_player: Some(PlayerSlot(2)),
            ..Homing::default()
        };
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert!(world.log.is_empty());
        assert_eq!(
            homing.target_player,
            Some(PlayerSlot(2)),
            "the player stays"
        );
    }

    #[test]
    fn a_search_for_a_marker_links_its_actor_or_stops_tracking() {
        let mut world = probe();
        world.marker = Some(MarkerId(0));
        let mut homing = Homing::default();
        homing.reset();
        homing.track_actors(0x1C7);
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert_eq!(world.log, ["markers of kind 455"]);
        assert!(homing.track_actor);
        assert_eq!(homing.link.marker, Some(MarkerId(0)));
        assert_eq!(homing.link.number, 5);
        // The marker's actor is marked for deletion: the link is cleared, tracking stops.
        world
            .framework
            .actors
            .get_mut(ActorIndex(0))
            .lifecycle
            .set_pending_delete(true);
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert!(!homing.track_actor);
        assert_eq!(homing.link, TrackedActor::default());
        // Nothing found: the same.
        world.marker = None;
        homing.track_actors(-1);
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert!(!homing.track_actor);
    }

    #[test]
    fn players_are_searched_only_without_an_actor_and_on_a_map_that_lets_them_hit() {
        let mut world = probe();
        world.player = Some(PlayerSlot(1));
        let mut homing = Homing::default();
        homing.reset();
        homing.set_track_player(1);
        homing.set_searcher(PlayerSlot(0));
        homing.target_player = Some(PlayerSlot(5));
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert!(
            world.log.is_empty(),
            "the map does not let players hit players"
        );
        assert_eq!(homing.target_player, None, "no search: the original's -1");
        world.hit_players = true;
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert_eq!(world.log, ["players, skipping Some(PlayerSlot(0))"]);
        assert_eq!(homing.target_player, Some(PlayerSlot(1)));
        // No searcher: nobody is skipped; a slot outside the roster is passed on as it is.
        world.log.clear();
        homing.searcher = PlayerSlot::NONE;
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        homing.searcher = PlayerSlot(-5);
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert_eq!(
            world.log,
            [
                "players, skipping None",
                "players, skipping Some(PlayerSlot(-5))"
            ]
        );
        // With an actor tracked as well, players are not searched, but the result is stored.
        world.log.clear();
        homing.track_actors(0);
        world.marker = Some(MarkerId(0));
        search_target(
            &mut world,
            PROJECTILE,
            &mut homing,
            &Vec3::ZERO,
            1000.0,
            50.0,
        );
        assert_eq!(world.log, ["markers of kind 0"]);
        assert_eq!(homing.target_player, None);
    }

    #[test]
    fn a_steer_without_a_target_leaves_the_velocity() {
        let mut world = probe();
        let mut homing = Homing::default();
        let mut velocity = v(3.0, 0.0, 0.0);
        steer(&mut world, PROJECTILE, &mut homing, &mut velocity);
        homing.track_player = 1;
        steer(&mut world, PROJECTILE, &mut homing, &mut velocity);
        homing.target_player = Some(PlayerSlot(0));
        homing.track_player = 0;
        steer(&mut world, PROJECTILE, &mut homing, &mut velocity);
        assert_eq!(velocity, v(3.0, 0.0, 0.0));
        assert!(world.log.is_empty());
    }

    #[test]
    fn a_steer_aims_sixty_above_the_player() {
        let mut world = probe();
        world.player_at = v(0.0, 40.0, 0.0);
        let mut homing = Homing {
            target_player: Some(PlayerSlot(2)),
            track_player: 1,
            turn_mode: TurnMode::INSTANT,
            ..Homing::default()
        };
        let mut velocity = v(3.0, 0.0, 0.0);
        steer(&mut world, PROJECTILE, &mut homing, &mut velocity);
        assert_eq!(velocity, v(0.0, 3.0, 0.0));
        assert!(world.log.is_empty(), "no frame time for a turn at once");
    }

    #[test]
    fn a_steer_limited_by_the_turn_rate_takes_the_frame_time_times_the_rate() {
        let mut world = probe();
        world.target_point = Some(v(0.0, 10.0, 0.0));
        let mut homing = tracking(&world);
        homing.limit_turn(8.0);
        let mut velocity = v(3.0, 0.0, 0.0);
        steer(&mut world, PROJECTILE, &mut homing, &mut velocity);
        // The step is 0.5 * 8: the steering (0, 4, 0) added to the velocity, the speed kept.
        assert!((velocity.x - 1.8).abs() < 1e-6 && (velocity.y - 2.4).abs() < 1e-6);
        assert_eq!(world.log, ["target point", "frame time"]);
        // Any mode but 1 turns at once.
        let mut other = tracking(&world);
        other.turn_mode = TurnMode(0);
        let mut velocity = v(3.0, 0.0, 0.0);
        steer(&mut world, PROJECTILE, &mut other, &mut velocity);
        assert_eq!(velocity, v(0.0, 3.0, 0.0));
    }

    #[test]
    fn a_steer_with_a_stale_link_stops_tracking() {
        let mut world = probe();
        let mut homing = tracking(&world);
        world
            .framework
            .actors
            .get_mut(ActorIndex(0))
            .lifecycle
            .set_pending_delete(true);
        let mut velocity = v(3.0, 0.0, 0.0);
        steer(&mut world, PROJECTILE, &mut homing, &mut velocity);
        assert!(!homing.track_actor);
        assert_eq!(velocity, v(3.0, 0.0, 0.0));
        assert!(world.log.is_empty());
    }

    #[test]
    #[should_panic(expected = "homing: no target point within reach")]
    fn a_tracked_actor_out_of_reach_is_a_glitch_candidate() {
        let mut world = probe();
        let mut homing = tracking(&world);
        let mut velocity = v(3.0, 0.0, 0.0);
        steer(&mut world, PROJECTILE, &mut homing, &mut velocity);
    }
}
