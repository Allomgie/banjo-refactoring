//! `actors::transformations::washing_machine::laundry` (TU `ch/laundry.c`, overlay `chlaundry`,
//! actor 0x162): the laundry the washing machine shoots. It flies from the machine in an arc
//! with a sprite that cycles its frames and a trail, hits what is in its way and sparkles where
//! it lands.
//!
//! The laundry's state is the first extra block of the actor ([`LaundryState`], 0x1C bytes, in
//! the original's big-endian layout); its velocity and gravity are the neutral views of the
//! actor's own block (+0x28 and +0x34), which the move steps read ([`Motion`]).
//!
//! Equivalence decisions:
//! - The descriptor `D_80800400_chlaundry` is initialised data of the build; [`laundry_info`]
//!   gives the kind's actor id, its update and the message hook, the rest is the build's.
//! - The spawn is the world's service [`LaundryServices::spawn_laundry_actor`] (the original's
//!   `func_80108454`, which truncates the point); a full actor array (no laundry) stops the game
//!   ("laundry without an actor"). The three float-to-integer conversions of the point cannot
//!   stop the game before the service: the point comes from the player's own shot.
//! - The segment test of the spawn (`func_800FAB50`) writes a hit point nothing reads; the call
//!   is made as written ([`LaundryServices::probe_segment`]).
//! - The frame's float-to-integer conversion cannot stop the game: the frame stays below the
//!   sprite's frame count (`fmod`).
//! - The sprite frame lives in five bits of the marker's prop record; the marker's halfword at
//!   +0x20 (the sprite's radius, `centre.y`) is cleared every frame.
//!
//! Glitch candidates (a panic, one row in DEVIATIONS each): "laundry without an actor", "laundry
//! without its block" (the original reads through a null pointer), "laundry without a marker".

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::{MarkerId, set_collidable};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, EngineWorld};
use crate::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::fmod;
use bt_core::math::vec3::Vec3;

/// The laundry's actor id.
pub const LAUNDRY: ActorId = ActorId(0x162);
/// The laundry's actor scale.
const LAUNDRY_SCALE: f32 = 0.5;
/// The laundry's gravity (+0x34).
const LAUNDRY_GRAVITY: f32 = -800.0;
/// The unread float the spawn stores in the block.
const UNREAD_FLOAT: f32 = -22000.0;
/// The seconds the trail runs.
const TRAIL_TIME: f32 = 2.5;
/// The sprite's frames per second.
const FRAMES_PER_SECOND: f32 = 24.0;
/// The sweep's radius.
const SWEEP_RADIUS: f32 = 40.0;
/// The moves the flight makes (`0x100004`).
const FLIGHT_STEPS: MoveSteps = MoveSteps(0x100004);
/// The zoom's cap the life limit uses, and the factor of the limit.
const ZOOM_CAP: f32 = 2.0;
const LIFE_FACTOR: f32 = 4.0;
/// The kind of the landing's sparkles.
const LANDING_SPARKLE: i32 = 0xD;

/// What the laundry asks of the world besides the actors and the frame time (R-outside; one
/// method per original callee, level 4).
pub trait LaundryServices {
    /// `func_800FAB50(from, to, out, 0x24200A1, 15.0)`. The segment against the map with a margin
    /// of 15; the hit point goes unread.
    fn probe_segment(&mut self, from: &Vec3, to: &Vec3);
    /// `func_80108454(0x162, point, 0)` (`spawn::spawn_at_point`). Spawns the laundry's actor at a
    /// point (truncated); `None` where the spawn fails (the original reads through NULL then).
    fn spawn_laundry_actor(&mut self, at: &Vec3) -> Option<ActorIndex>;
    /// `func_800B5BE4(0x19)` and `func_800BABB8(.., position, 0, 1.0, D_80800448_chlaundry)`. The
    /// trail's start script (64 bytes) on the shared emitter 0x19.
    fn start_trail(&mut self, position: &Vec3);
    /// `func_800B5BE4(0x19)` and `func_800BABB8(.., position, 0, 1.0, D_80800488_chlaundry)`. The
    /// trail's script (4 bytes) on the shared emitter 0x19.
    fn fly_trail(&mut self, position: &Vec3);
    /// `func_800EC3E8` and `func_800AF5A0`. The frame count of the sprite of a marker.
    fn sprite_frame_count(&mut self, marker: MarkerId) -> i32;
    /// `func_800CD820`. The first marker a sphere of the radius meets on its way from one point to
    /// another, as the asker's marker.
    fn first_marker_on_sweep(
        &mut self,
        asker: MarkerId,
        from: &Vec3,
        to: &Vec3,
        radius: f32,
    ) -> Option<MarkerId>;
    /// `_glhittableDll_entrypoint_1`. Resolves a hit of the asker on a marker.
    fn resolve_hit(&mut self, attacker: Option<MarkerId>, target: MarkerId) -> bool;
    /// `func_8010B990`. The steps of a move word on the actor: the actor's block is stored from
    /// `motion` before the call and read again after it.
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_8010AA78`. Where the last wall test of a move step ended.
    fn last_step_end(&mut self) -> Vec3;
    /// `func_800A940C` and `func_800C5190`. The zoom of the pane of a player's view slot.
    fn pane_zoom(&mut self, slot: u8) -> f32;
    /// `func_8010D930(0, -1, position, D_8080048C_chlaundry)`. The landing's sound at a position.
    fn play_landing_sound(&mut self, position: &Vec3);
    /// `_fxsparkle_entrypoint_1`. Sparkles of a kind at a position.
    fn sparkle(&mut self, position: &Vec3, kind: i32);
}

/// The laundry's bounds: the actors, the frame time and [`LaundryServices`].
pub trait LaundryBounds: ActorWorld + EngineWorld + LaundryServices {}

impl<W> LaundryBounds for W where W: ActorWorld + EngineWorld + LaundryServices {}

/// T4. The laundry's first extra block (0x1C bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaundryState {
    /// +0x00: the slot of the player that shot it.
    pub slot: u8,
    /// +0x01: whether it has landed (the writers store 0 and 1).
    pub landed: bool,
    /// +0x04: the seconds since the shot.
    pub age: f32,
    /// +0x08: written by the spawn, read by nothing.
    pub unread_float: f32,
    /// +0x0C: where the laundry was a frame ago.
    pub previous: Vec3,
    /// +0x18: the sprite's frame, as a float.
    pub frame: f32,
}

impl LaundryState {
    /// The block's size.
    pub const SIZE: usize = 0x1C;

    /// Reads the state from the actor's first extra block.
    pub fn read(block: &[u8]) -> Self {
        let float =
            |at: usize| f32::from_be_bytes(block[at..at + 4].try_into().expect("four bytes"));
        Self {
            slot: block[0],
            landed: block[1] != 0,
            age: float(0x04),
            unread_float: float(0x08),
            previous: Vec3::new(float(0x0C), float(0x10), float(0x14)),
            frame: float(0x18),
        }
    }

    /// Writes the state into the actor's first extra block.
    pub fn write(&self, block: &mut [u8]) {
        debug_assert!(Self::SIZE <= block.len());
        block[0] = self.slot;
        block[1] = u8::from(self.landed);
        let mut put = |at: usize, value: f32| {
            block[at..at + 4].copy_from_slice(&value.to_be_bytes());
        };
        put(0x04, self.age);
        put(0x08, self.unread_float);
        put(0x0C, self.previous.x);
        put(0x10, self.previous.y);
        put(0x14, self.previous.z);
        put(0x18, self.frame);
    }
}

/// The laundry's state of an actor.
///
/// # Panics
///
/// "laundry without its block": the actor has no first extra block (the original reads through
/// NULL).
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> LaundryState {
    LaundryState::read(
        world
            .actors()
            .get(actor)
            .local_data(0)
            .expect("laundry without its block"),
    )
}

/// Stores the laundry's state (as [`state_of`]).
fn store_state<W: ActorWorld>(world: &mut W, actor: ActorIndex, state: &LaundryState) {
    state.write(
        world
            .actors_mut()
            .get_mut(actor)
            .local_data_mut(0)
            .expect("laundry without its block"),
    );
}

/// The actor's own block as the [`Motion`] the move steps take (eight big-endian floats).
fn motion_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Motion {
    let local = &world.actors().get(actor).local_raw();
    let float = |index: usize| {
        f32::from_be_bytes(
            local[4 * index..4 * index + 4]
                .try_into()
                .expect("four bytes"),
        )
    };
    Motion {
        anchor: Vec3::new(float(0), float(1), float(2)),
        speed: float(3),
        velocity: Vec3::new(float(4), float(5), float(6)),
        vertical: float(7),
    }
}

/// Stores a [`Motion`] back into the actor's own block.
fn store_motion<W: ActorWorld>(world: &mut W, actor: ActorIndex, motion: &Motion) {
    let floats = [
        motion.anchor.x,
        motion.anchor.y,
        motion.anchor.z,
        motion.speed,
        motion.velocity.x,
        motion.velocity.y,
        motion.velocity.z,
        motion.vertical,
    ];
    let local = &mut world.actors_mut().get_mut(actor).local_raw_mut();
    for (index, value) in floats.into_iter().enumerate() {
        local[4 * index..4 * index + 4].copy_from_slice(&value.to_be_bytes());
    }
}

/// The marker of the laundry's actor.
///
/// # Panics
///
/// "laundry without a marker".
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("laundry without a marker")
}

/// The laundry's descriptor (`chlaundry_entrypoint_0`): the kind's actor id, its update and its
/// message hook; the rest of the descriptor is initialised data of the build (`bt_game`'s
/// registration).
#[doc(alias = "chlaundry_entrypoint_0")]
pub fn laundry_info<W: LaundryBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: LAUNDRY,
        update: Some(update_laundry::<W>),
        on_message: Some(laundry_hook_none::<W>),
        ..ActorInfo::default()
    }
}

/// The laundry's message hook (`func_80800288_chlaundry`): no reply.
#[doc(alias = "func_80800288_chlaundry")]
pub fn laundry_hook_none<W: LaundryBounds>(
    _world: &mut W,
    _actor: ActorIndex,
    _message: Message,
    _argument: i32,
) -> i32 {
    0
}

/// Spawns a laundry at `to` that flies with `velocity` (`chlaundry_entrypoint_1`, called by
/// `bawasher_entrypoint_6`): the segment from `from` to `to` is tested with a margin, the actor
/// is spawned at the truncated `to` and gets its block, its scale, its gravity and its velocity;
/// the trail starts. Returns the laundry's actor.
///
/// # Panics
///
/// "laundry without an actor" if the actor array is full (the original writes through a null
/// pointer), "laundry without its block" and "laundry without a marker" as the original's NULL.
#[doc(alias = "chlaundry_entrypoint_1")]
pub fn spawn_laundry<W: LaundryBounds>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    velocity: &Vec3,
    slot: u8,
) -> ActorIndex {
    world.probe_segment(from, to);
    let actor = world
        .spawn_laundry_actor(to)
        .expect("laundry without an actor");
    let position = world.actors().get(actor).position;
    store_state(
        world,
        actor,
        &LaundryState {
            slot,
            landed: false,
            age: 0.0,
            unread_float: UNREAD_FLOAT,
            previous: position,
            frame: 0.0,
        },
    );
    world.actors_mut().get_mut(actor).scale = LAUNDRY_SCALE;
    let mut motion = motion_of(world, actor);
    motion.vertical = LAUNDRY_GRAVITY;
    motion.velocity = *velocity;
    store_motion(world, actor, &motion);
    world.start_trail(&position);
    actor
}

/// How long the laundry may fly: four times the zoom of its player's pane, the zoom at most 2
/// (`func_8080000C_chlaundry`).
#[doc(alias = "func_8080000C_chlaundry")]
pub fn life_limit<W: ActorWorld + LaundryServices>(world: &mut W, actor: ActorIndex) -> f32 {
    let slot = state_of(world, actor).slot;
    let zoom = world.pane_zoom(slot);
    if zoom > ZOOM_CAP { ZOOM_CAP } else { zoom }
}

/// Whether the trail still runs at this age: below [`TRAIL_TIME`].
fn trail_runs(age: f32) -> bool {
    age < TRAIL_TIME
}

/// Whether the laundry has flown past its limit: the age is above the limit's multiple.
fn has_expired(life_limit: f32, age: f32) -> bool {
    life_limit * LIFE_FACTOR < age
}

/// The sprite's frame after `delta` seconds, wrapped to the sprite's frame count.
fn next_frame(frame: f32, delta: f32, frames: i32) -> f32 {
    fmod(frame + delta * FRAMES_PER_SECOND, frames as f32)
}

/// Flies the laundry for a frame (`func_80800058_chlaundry`): the trail, the sprite's frame, the
/// sweep for what it hits, the move, and whether it has landed.
#[doc(alias = "func_80800058_chlaundry")]
pub fn fly_laundry<W: LaundryBounds>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    fly_step(world, actor, delta);
}

/// [`fly_laundry`] for a frame of `delta` seconds.
fn fly_step<W: ActorWorld + LaundryServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let mut state = state_of(world, actor);
    let position = world.actors().get(actor).position;
    if trail_runs(state.age) {
        world.fly_trail(&position);
    }
    let marker = marker_of(world, actor);
    let frames = world.sprite_frame_count(marker);
    state.frame = next_frame(state.frame, delta, frames);
    store_state(world, actor, &state);
    let prop = world
        .markers()
        .get(marker)
        .prop
        .expect("laundry: the marker has no prop");
    let sprite_frame = truncate_to_i32(state.frame);
    world
        .framework_mut()
        .props
        .update_prop(prop, |prop| prop.flags.set_frame(sprite_frame as u16));
    world.markers_mut().get_mut(marker).centre.y = 0;
    set_collidable(world, actor, true);
    let hit = world.first_marker_on_sweep(marker, &state.previous, &position, SWEEP_RADIUS);
    if let Some(target) = hit {
        world.resolve_hit(Some(marker), target);
    }
    set_collidable(world, actor, false);
    state.previous = position;
    store_state(world, actor, &state);
    let mut motion = motion_of(world, actor);
    let moved = world.move_actor(actor, &mut motion, FLIGHT_STEPS);
    store_motion(world, actor, &motion);
    let hit_wall = moved == MoveResult::HIT_WALL;
    if hit_wall {
        let end = world.last_step_end();
        world.actors_mut().get_mut(actor).position = end;
    }
    if hit.is_some() || hit_wall || has_expired(life_limit(world, actor), state.age) {
        state.landed = true;
        store_state(world, actor, &state);
    }
}

/// The laundry's update (`func_80800218_chlaundry`): flies it, adds the frame's time to its age,
/// and when it has landed plays the landing and deletes it.
#[doc(alias = "func_80800218_chlaundry")]
pub fn update_laundry<W: LaundryBounds>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    update_step(world, actor, delta);
}

/// [`update_laundry`] for a frame of `delta` seconds.
fn update_step<W: ActorWorld + LaundryServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let age = state_of(world, actor).age;
    fly_step(world, actor, delta);
    let mut state = state_of(world, actor);
    state.age = age + delta;
    store_state(world, actor, &state);
    if state.landed {
        land_laundry(world, actor);
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// The landing (`func_808003A0_chlaundry`): the sound and the sparkles at the laundry.
#[doc(alias = "func_808003A0_chlaundry")]
pub fn land_laundry<W: ActorWorld + LaundryServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.play_landing_sound(&position);
    world.sparkle(&position, LANDING_SPARKLE);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorInfo as Info, KindRef};
    use crate::actors::framework::markers::is_collidable;
    use crate::actors::framework::props::cube_prop::CubePropRef;
    use crate::actors::framework::world::Framework;

    /// A laundry (actor 0) with its marker and prop and its block, a world that answers the
    /// services by the fields and logs them in order.
    struct LaundryWorld {
        framework: Framework,
        zoom: f32,
        frames: i32,
        hit: Option<MarkerId>,
        moved: MoveResult,
        pushes: Vec3,
        end: Vec3,
        /// Whether the marker was collidable, and the stored frame, when the sweep ran.
        seen_in_sweep: Option<(bool, f32)>,
        log: Vec<String>,
    }

    impl LaundryWorld {
        fn new(state: &LaundryState) -> Self {
            let mut framework = Framework::default();
            framework.props.init();
            let marker = framework.markers.alloc().expect("a free marker");
            framework.markers.get_mut(marker).prop = Some(CubePropRef(0));
            let mut actor = Actor {
                marker: Some(marker),
                position: Vec3::new(1.0, 2.0, 3.0),
                ..Actor::default()
            };
            state.write(
                actor
                    .resize_local_data(0, LaundryState::SIZE as u32)
                    .expect("the block"),
            );
            framework.actors = Actors::from_actors(vec![actor]);
            LaundryWorld {
                framework,
                zoom: 1.0,
                frames: 8,
                hit: None,
                moved: MoveResult::NONE,
                pushes: Vec3::ZERO,
                end: Vec3::ZERO,
                seen_in_sweep: None,
                log: Vec::new(),
            }
        }

        fn state(&self) -> LaundryState {
            state_of(self, ActorIndex(0))
        }
    }

    impl ActorWorld for LaundryWorld {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &Info<Self> {
            unreachable!("the laundry asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the laundry asks no kind")
        }
    }

    impl LaundryServices for LaundryWorld {
        fn probe_segment(&mut self, _: &Vec3, _: &Vec3) {
            unreachable!("the flight does not probe")
        }
        fn spawn_laundry_actor(&mut self, _: &Vec3) -> Option<ActorIndex> {
            unreachable!("the flight does not spawn")
        }
        fn start_trail(&mut self, _: &Vec3) {
            unreachable!("the flight does not start the trail")
        }
        fn fly_trail(&mut self, _: &Vec3) {
            self.log.push("trail".to_string());
        }
        fn sprite_frame_count(&mut self, _: MarkerId) -> i32 {
            self.frames
        }
        fn first_marker_on_sweep(
            &mut self,
            _: MarkerId,
            from: &Vec3,
            to: &Vec3,
            radius: f32,
        ) -> Option<MarkerId> {
            self.seen_in_sweep = Some((
                is_collidable(&self.framework, ActorIndex(0)),
                self.state().frame,
            ));
            self.log.push(format!("sweep {} {} {radius}", from.x, to.x));
            self.hit
        }
        fn resolve_hit(&mut self, _: Option<MarkerId>, _: MarkerId) -> bool {
            self.log.push("hit".to_string());
            true
        }
        fn move_actor(
            &mut self,
            _: ActorIndex,
            motion: &mut Motion,
            steps: MoveSteps,
        ) -> MoveResult {
            assert_eq!(steps, FLIGHT_STEPS);
            motion.velocity.y = self.pushes.y;
            self.moved
        }
        fn last_step_end(&mut self) -> Vec3 {
            self.end
        }
        fn pane_zoom(&mut self, _: u8) -> f32 {
            self.zoom
        }
        fn play_landing_sound(&mut self, _: &Vec3) {
            self.log.push("sound".to_string());
        }
        fn sparkle(&mut self, _: &Vec3, kind: i32) {
            self.log.push(format!("sparkle {kind}"));
        }
    }

    fn flying() -> LaundryState {
        LaundryState {
            age: 1.0,
            frame: 2.0,
            previous: Vec3::new(0.5, 0.0, 0.0),
            ..LaundryState::default()
        }
    }

    #[test]
    fn the_marker_is_collidable_during_the_sweep_only() {
        let mut world = LaundryWorld::new(&flying());
        fly_step(&mut world, ActorIndex(0), 0.5);
        assert_eq!(world.seen_in_sweep.map(|seen| seen.0), Some(true));
        assert!(!is_collidable(&world.framework, ActorIndex(0)));
    }

    #[test]
    fn the_frame_is_stored_before_the_sweep() {
        let mut world = LaundryWorld::new(&flying());
        fly_step(&mut world, ActorIndex(0), 0.5);
        assert_eq!(world.seen_in_sweep.map(|seen| seen.1), Some(6.0));
        assert_eq!(world.state().frame, 6.0);
        assert_eq!(world.state().previous, Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn the_move_is_stored_in_the_actor() {
        let mut world = LaundryWorld::new(&flying());
        world.pushes = Vec3::new(0.0, 7.0, 0.0);
        fly_step(&mut world, ActorIndex(0), 0.5);
        assert_eq!(motion_of(&world, ActorIndex(0)).velocity.y, 7.0);
    }

    #[test]
    fn a_hit_a_wall_or_old_age_lands_it() {
        let mut flies = LaundryWorld::new(&flying());
        fly_step(&mut flies, ActorIndex(0), 0.5);
        assert!(!flies.state().landed);
        assert_eq!(flies.log, ["trail", "sweep 0.5 1 40"]);

        let mut hits = LaundryWorld::new(&flying());
        hits.hit = Some(MarkerId(9));
        fly_step(&mut hits, ActorIndex(0), 0.5);
        assert!(hits.state().landed);
        assert_eq!(hits.log, ["trail", "sweep 0.5 1 40", "hit"]);

        let mut wall = LaundryWorld::new(&flying());
        wall.moved = MoveResult::HIT_WALL;
        wall.end = Vec3::new(5.0, 6.0, 7.0);
        fly_step(&mut wall, ActorIndex(0), 0.5);
        assert!(wall.state().landed);
        assert_eq!(wall.framework.actors.get(ActorIndex(0)).position, wall.end);

        let mut old = LaundryWorld::new(&LaundryState {
            age: 4.5,
            ..flying()
        });
        fly_step(&mut old, ActorIndex(0), 0.5);
        assert!(old.state().landed);
        assert_eq!(old.log, ["sweep 0.5 1 40"]);
    }

    #[test]
    fn the_zoom_caps_the_life_limit_at_two() {
        let mut world = LaundryWorld::new(&flying());
        world.zoom = 3.0;
        assert_eq!(life_limit(&mut world, ActorIndex(0)), 2.0);
        world.zoom = 1.5;
        assert_eq!(life_limit(&mut world, ActorIndex(0)), 1.5);
    }

    #[test]
    fn the_update_ages_the_laundry_and_deletes_the_landed_one() {
        let mut world = LaundryWorld::new(&flying());
        update_step(&mut world, ActorIndex(0), 0.5);
        assert_eq!(world.state().age, 1.5);
        assert!(world.log.iter().all(|call| call != "sound"));

        let mut landed = LaundryWorld::new(&flying());
        landed.hit = Some(MarkerId(9));
        update_step(&mut landed, ActorIndex(0), 0.5);
        assert_eq!(landed.log[3..], ["sound", "sparkle 13"]);
        assert!(
            landed
                .framework
                .actors
                .get(ActorIndex(0))
                .lifecycle
                .pending_delete()
        );
        assert!(
            !world
                .framework
                .actors
                .get(ActorIndex(0))
                .lifecycle
                .pending_delete()
        );
    }

    #[test]
    fn the_descriptor_names_the_laundry() {
        assert_eq!(LAUNDRY, ActorId(0x162));
    }

    #[test]
    fn the_trail_stops_at_its_time() {
        assert!(trail_runs(2.4));
        assert!(!trail_runs(TRAIL_TIME));
    }

    #[test]
    fn the_laundry_expires_above_the_limit_only() {
        assert!(!has_expired(1.0, 4.0));
        assert!(has_expired(1.0, 4.5));
        assert!(!has_expired(1.0, 3.5));
    }

    #[test]
    fn the_frame_advances_and_wraps() {
        assert_eq!(next_frame(1.0, 0.5, 100), 13.0);
        assert!((next_frame(22.0, 0.25, 24) - 4.0).abs() < 1e-4);
    }

    #[test]
    fn the_state_survives_the_block() {
        let state = LaundryState {
            slot: 3,
            landed: true,
            age: 0.25,
            unread_float: -22000.0,
            previous: Vec3::new(1.0, 2.0, 3.0),
            frame: 7.5,
        };
        let mut block = [0u8; 0x1C];
        state.write(&mut block);
        assert_eq!(LaundryState::read(&block), state);
        // The original's big-endian layout: the age sits at +0x04, the frame at +0x18.
        assert_eq!(block[0x04..0x08], 0.25f32.to_be_bytes());
        assert_eq!(block[0x18..0x1C], 7.5f32.to_be_bytes());
        assert_eq!(block[2..4], [0, 0]);
    }
}
