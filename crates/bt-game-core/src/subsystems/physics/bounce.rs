//! `subsystems::physics::bounce` (TU `ch/bounce.c`, overlay `chbounce`): objects that are thrown and
//! bounce (plan `l9/bounce.md`).
//!
//! A table of 34 rows ([`BounceRow`]) says what a throw spawns: the actor id (or a random drop), how
//! many, the start velocity's ranges, the sound, the damping and option bits ([`BounceFlags`]). A spawn
//! spreads the objects around a running angle, gives each a record in data block 2 ([`Bounce`]) and
//! marks the actor as bouncing; an existing actor can bounce itself ([`start_bounce`]).
//! Each frame the actor update steps a bouncing actor ([`update_bounce`]): gravity, a sweep against the
//! map or the collision providers (and the territory's edge), a reflection with damping and a sound on
//! each contact, rest when slow; a resting spinner turns until its spin is small; an object that falls
//! 1000 below the floor is stopped or deleted.
//!
//! # Provenance
//!
//! | Original | Rust |
//! |---|---|
//! | `chbounce_entrypoint_0` | [`BounceSpawner::reset`] (F1) |
//! | `chbounce_entrypoint_1` | [`free_bounce`] (F2): empty |
//! | `chbounce_entrypoint_2` | [`BounceSpawner::set_angle`] (F3) |
//! | `chbounce_entrypoint_3` | [`BounceSpawner::set_yaw`] (F4) |
//! | `chbounce_entrypoint_4` | dropped (F5): no caller (D-20); its body passes the actor's address as the row |
//! | `func_80800078_chbounce` | `pick_drop` (F6) |
//! | `func_80800190_chbounce` | `spawn` with `start_record` (F7) |
//! | `chbounce_entrypoint_5` | [`start_bounce`] (F8) |
//! | `chbounce_entrypoint_6` | [`spawn_bounce`] (F9) |
//! | `chbounce_entrypoint_7` | [`spawn_bounce_as`] with `bounce_sound_of` (F10, F16) |
//! | `func_808007B8_chbounce` | `sweep` (F11) |
//! | `chbounce_entrypoint_8` | [`update_bounce`] with `fly`, `bounce_off`, `rest` (F12) |
//! | `chbounce_entrypoint_9` | [`bounce_velocity_mut`] (F13) |
//! | `chbounce_entrypoint_10` | [`bounce_is_fresh`] (F14) |
//! | `func_80800F74_chbounce` | `stop_bounce` (F15) |
//!
//! Original globals: `D_80127188` (three floats) are [`BounceSpawner::angle`],
//! [`BounceSpawner::speed_factor`] and [`BounceSpawner::yaw`]; `D_808014A8` is
//! [`BounceSpawner::spin`]; `D_80800FE0` (34 rows of ROM content, two fields of which the code writes)
//! is [`BounceSpawner::rows`]; `D_808014AC` is [`BounceSpawner::land_sound`]. All of them live in
//! `Physics::bounce`; the loader sets the table's and the sound's start values.
//!
//! Equivalence decisions:
//!
//! * The record is block 2 of the actor. The world stores it typed (how is open, stage F's Q-4a-3: the
//!   narrow trait [`BounceWorld`]); a function copies it out, works on the copy and stores it back before
//!   a call that reaches the world, as the plan's R-local says. The two parts of the original's record
//!   that no code reads (+0x25 and the low bits of +0x26) are not fields.
//! * The record keeps the row's index in seven bits, as the original's bit field does.
//! * The spawn writes only some fields of the record (not the count, and for a thrown object neither
//!   spin nor yaw); the port starts from a default record, which is the original's behaviour if
//!   the allocation of block 2 is zeroed \[A: the oracle's cases make it so, the original's allocation was
//!   not examined\].
//! * The yaw's wrap is two `while` loops (repeated subtraction, not a remainder: the rounding differs).
//! * `speed_factor` has no writer but [`BounceSpawner::reset`] and the spawn's reset (both 1.0): the
//!   spawn's other branch (the velocity from the row's x and z bases scaled by the factor) cannot run in
//!   the game; it is kept, as the state is the original's (G17).
//! * The original's first callee of `chbounce_entrypoint_8` takes the actor from the register (\[D\]).
//!   `chbounce_entrypoint_5` leaves the spawn's result in the return register (\[D\]); the port
//!   returns it.
//!
//! Glitch candidates (DEVIATIONS rows): a row of 34 or more reads past the table (G15, "bounce: no row
//! {row}"); the velocity and freshness of an actor without a record, and [`spawn_bounce_as`] after a
//! failed spawn, read through null (G16, "bounce: actor without a bounce record" and "bounce: no actor
//! spawned").

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::markers::{self, MarkerId};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, EngineWorld, SoundScriptRef};
use crate::subsystems::cheats::{Cheat, CheatWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::subsystems::paths::follower::PathFollower;
use crate::subsystems::physics::PhysicsState;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::manager::{LevelId, ManagerWorld, MapOptions};
use crate::world::scene::SceneWorld;
use crate::world::spatial::{GeometryWorld, SurfaceFlags, ZoneWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{abs_f32, remap_clamped};
use bt_core::math::vec3::{self, Vec3};

/// The number of rows of the table (`D_80800FE0`).
pub const ROW_COUNT: usize = 34;
/// The row's actor id that draws a drop (`pick_drop`).
pub const RANDOM_DROP: ActorId = ActorId(0x229);
/// The drop given for level 0x10 (`pick_drop`).
pub const LEVEL_10_DROP: ActorId = ActorId(0x197);
/// The drop given for level 0x12 (`pick_drop`).
pub const LEVEL_12_DROP: ActorId = ActorId(0x196);

/// The size of the record in data block 2.
const RECORD_BYTES: u32 = 0x34;
/// The message an object that fell out of the world is sent (5b-1's `FELL_OUT`); an answer above zero
/// means it stopped itself.
const FELL_OUT: Message = Message(0x4D);
/// The seconds an object is young: below them it does not touch the world (with
/// [`BounceFlags::GRACE`]) and is not ready.
const GRACE_SECONDS: f32 = 1.2;
/// How far below the floor an object is stopped or deleted.
const FALL_LIMIT: f32 = 1000.0;
/// The share of a marker's radius the sweep's sphere uses.
const SWEEP_RADIUS_SHARE: f32 = 0.666_666_7;
/// The sub-steps of the sphere sweep.
const SWEEP_STEPS: i32 = 3;
/// The chance below which a level's drop is also given when its flag is set.
const REPEAT_DROP_CHANCE: f32 = 0.049_987_793;

/// T26 (0x24 bytes). A row of the table; the halfword at +0x1A is not a field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BounceRow {
    /// +0x00.
    pub flags: BounceFlags,
    /// +0x02: what is spawned ([`RANDOM_DROP`] draws one); [`spawn_bounce_as`] writes it.
    pub actor_id: ActorId,
    /// +0x04: how many objects.
    pub count: i16,
    /// +0x06: the sound of a contact (0: none).
    pub sound: i16,
    /// +0x08: the sound's pitch.
    pub pitch: f32,
    /// +0x0C: the sound's volume.
    pub volume: i16,
    /// +0x0E: the start velocity's x, base.
    pub x_base: i16,
    /// +0x10: its x, range of the draw.
    pub x_range: i16,
    /// +0x12: its y, base.
    pub y_base: i16,
    /// +0x14: its y, range.
    pub y_range: i16,
    /// +0x16: its z, base.
    pub z_base: i16,
    /// +0x18: its z, range.
    pub z_range: i16,
    /// +0x1C: the factor of the velocity's length after a contact.
    pub damping: f32,
    /// +0x20: the fixed yaw ([`BounceFlags::FIXED_YAW`]); [`start_bounce`] writes it.
    pub angle: f32,
}

impl Default for BounceRow {
    fn default() -> BounceRow {
        BounceRow {
            flags: BounceFlags::default(),
            actor_id: ActorId(0),
            count: 0,
            sound: 0,
            pitch: 0.0,
            volume: 0,
            x_base: 0,
            x_range: 0,
            y_base: 0,
            y_range: 0,
            z_base: 0,
            z_range: 0,
            damping: 0.0,
            angle: 0.0,
        }
    }
}

/// T27. The option bits of a row; the code tests single bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BounceFlags(pub u16);

impl BounceFlags {
    /// A resting object turns.
    pub const SPINS: u16 = 0x2;
    /// The contact normal is straight up (also with [`FOLLOWS_PATH`](Self::FOLLOWS_PATH)).
    pub const FLAT: u16 = 0x4;
    /// The sweep goes against the map, else against the collision providers.
    pub const AGAINST_MAP: u16 = 0x8;
    /// The prop flag is set at rest.
    pub const MARKS_PROP: u16 = 0x10;
    /// The yaw is the row's angle, else a random one.
    pub const FIXED_YAW: u16 = 0x20;
    /// No contact before 1.2 seconds.
    pub const GRACE: u16 = 0x40;
    /// The object bounces back at its territory's edge.
    pub const IN_TERRITORY: u16 = 0x80;
    /// Gravity 4000.
    pub const HEAVY: u16 = 0x100;
    /// The follower gives the height; the object lands below the start speed.
    pub const FOLLOWS_PATH: u16 = 0x200;
    /// The velocity is made from the spawner's yaw.
    pub const THROWN: u16 = 0x400;
    /// Gravity 750.
    pub const LIGHT: u16 = 0x800;
    /// The sound fades over four contacts.
    pub const FADING_SOUND: u16 = 0x2000;

    /// Whether any bit of `bits` is set.
    pub fn has(self, bits: u16) -> bool {
        self.0 & bits != 0
    }
}

/// T28. The stage of a record (three bits); the code tests 1 and 2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BounceStage(pub u8);

impl BounceStage {
    /// The object flies.
    pub const FLYING: BounceStage = BounceStage(1);
    /// The object rests.
    pub const RESTING: BounceStage = BounceStage(2);
}

/// T29 (0x34 bytes). The record in data block 2 of a bouncing actor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bounce {
    /// +0x00.
    pub position: Vec3,
    /// +0x0C.
    pub velocity: Vec3,
    /// +0x18: the yaw of a resting spinner.
    pub yaw: f32,
    /// +0x1C: the spin per second.
    pub spin: f32,
    /// +0x20: seconds since the spawn.
    pub age: f32,
    /// +0x24 bit 7 \[O1: stored 0 or 1, tested\]: the object is older than 1.2 seconds or at rest and
    /// may be picked up.
    pub ready: bool,
    /// +0x24 bits 6 to 0: the row.
    pub row: u8,
    /// +0x26 bits 15 to 13.
    pub stage: BounceStage,
    /// +0x28: the sound of a contact.
    pub sound: i16,
    /// +0x2A: its volume.
    pub volume: i16,
    /// +0x2C: its pitch.
    pub pitch: f32,
    /// +0x30: the contacts so far (16 bits, wrapping).
    pub bounce_count: i16,
    /// +0x32: the row's flags, copied.
    pub flags: BounceFlags,
}

/// T21. The leaf state of `Physics::bounce`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BounceSpawner {
    /// `D_80127188` word 0: the running angle the next object is turned by.
    pub angle: f32,
    /// Word 1: the factor of the spawn's unreachable branch (G17).
    pub speed_factor: f32,
    /// Word 2: the yaw of a thrown object ([`BounceFlags::THROWN`]).
    pub yaw: f32,
    /// `D_808014A8`: the spin, negated at each spawn.
    pub spin: f32,
    /// `D_80800FE0`: the rows (loaded; `angle` and `actor_id` are written).
    pub rows: Vec<BounceRow>,
    /// `D_808014AC`: the sound script of a landing.
    pub land_sound: SoundScriptRef,
}

impl BounceSpawner {
    /// F1: the three spawn values to their start.
    #[doc(alias = "chbounce_entrypoint_0")]
    pub fn reset(&mut self) {
        self.angle = 0.0;
        self.speed_factor = 1.0;
        self.yaw = 0.0;
    }

    /// F3: the running angle the next object is turned by.
    #[doc(alias = "chbounce_entrypoint_2")]
    pub fn set_angle(&mut self, angle: f32) {
        self.angle = angle;
    }

    /// F4: the yaw of the next thrown object.
    #[doc(alias = "chbounce_entrypoint_3")]
    pub fn set_yaw(&mut self, yaw: f32) {
        self.yaw = yaw;
    }

    /// A row of the table.
    ///
    /// # Panics
    ///
    /// "bounce: no row {row}" for a row past the table (G15: the original reads beyond it).
    fn row(&self, row: usize) -> BounceRow {
        match self.rows.get(row) {
            Some(row) => *row,
            None => panic!("bounce: no row {row}"),
        }
    }

    /// A row of the table, to change.
    ///
    /// # Panics
    ///
    /// As [`row`](Self::row).
    fn row_mut(&mut self, row: usize) -> &mut BounceRow {
        match self.rows.get_mut(row) {
            Some(row) => row,
            None => panic!("bounce: no row {row}"),
        }
    }
}

/// What the bounce asks of the world that has no home on main yet: the typed record of data block 2 and
/// the calls into the actor table, the markers, the paths and the sound pool (one method per original
/// callee, or per group of calls that always go together).
pub trait BounceWorld {
    /// `func_80100074(actor, 2, bytes)`: sizes block 2 (0 frees it).
    fn resize_bounce_record(&mut self, actor: ActorIndex, bytes: u32);
    /// `func_80100094(actor, 2)`: the record, if the actor has one.
    fn bounce_record_mut(&mut self, actor: ActorIndex) -> Option<&mut Bounce>;
    /// Writes a record back into block 2: the original works through the pointer the lookup gave, so
    /// this is no call of the original.
    fn store_bounce_record(&mut self, actor: ActorIndex, record: &Bounce);
    /// `func_80106790`: the actor a marker belongs to.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_80108474`: spawns an actor at a point with a yaw; `None` when it cannot.
    fn spawn_at_point(&mut self, actor_id: ActorId, at: &Vec3, yaw: i32) -> Option<ActorIndex>;
    /// `func_800EC708`: the radius of a marker's prop.
    fn marker_radius(&mut self, marker: MarkerId) -> f32;
    /// `func_80105494`: the path follower of an actor, if it has one.
    fn path_follower_mut(&mut self, actor: ActorIndex) -> Option<&mut PathFollower>;
    /// `func_800C4B64`, `func_800C4B70`, `func_800C4B7C` and `func_8010D930` (pool 3): plays a contact's
    /// sound at a position with the given pitch and volume.
    fn play_contact_sound(
        &mut self,
        sound: i16,
        pitch: f32,
        volume: i32,
        positional: bool,
        position: &Vec3,
        script: SoundScriptRef,
    );
    /// `func_8010108C`: sends a message to an actor; the answer.
    fn deliver_message(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32;
}

/// What the bounce needs of the world.
pub trait BounceEnv:
    ActorWorld
    + PhysicsState
    + ManagerWorld
    + ProgressWorld
    + CheatWorld
    + CollisionWorld
    + GeometryWorld
    + ZoneWorld
    + SceneWorld
    + EngineWorld
    + BounceWorld
{
}

impl<W> BounceEnv for W where
    W: ActorWorld
        + PhysicsState
        + ManagerWorld
        + ProgressWorld
        + CheatWorld
        + CollisionWorld
        + GeometryWorld
        + ZoneWorld
        + SceneWorld
        + EngineWorld
        + BounceWorld
{
}

/// F2: the bounce's free, which the original leaves empty; the call stays so that the call log has it.
#[doc(alias = "chbounce_entrypoint_1")]
pub fn free_bounce() {}

/// F6: the actor a random-drop row spawns: the level's drop when the player may enter the level and has
/// not had it yet (or, afterwards, at 5 %), else the random drop's own id (none).
///
/// The roll is drawn first, whatever follows. The progress flags 0x31 and 0x30 are set as the drops are
/// given.
#[doc(alias = "func_80800078_chbounce")]
fn pick_drop<W: BounceEnv>(world: &mut W) -> ActorId {
    let roll = world.rng_mut().next_unit();
    let level_10 = world.level_is_open(LevelId(0x10));
    let level_12 = world.level_is_open(LevelId(0x12));
    if world.cheat_active(Cheat::HONEYKING) || world.map_has(MapOptions(0x8000)) {
        return RANDOM_DROP;
    }
    if !level_10 && !level_12 {
        return RANDOM_DROP;
    }
    if level_10 && (!world.replace_progress_flag(GameFlag(0x31), true) || roll < REPEAT_DROP_CHANCE)
    {
        return LEVEL_10_DROP;
    }
    if level_12 && (!world.replace_progress_flag(GameFlag(0x30), true) || roll < REPEAT_DROP_CHANCE)
    {
        return LEVEL_12_DROP;
    }
    RANDOM_DROP
}

/// F7: spawns the row's objects at a position, each with a record in block 2 and a random start
/// velocity, spreading them around the running angle. The first object is the actor of `first` when
/// given. The result is the last object's actor (`None` when its spawn failed).
#[doc(alias = "func_80800190_chbounce")]
fn spawn<W: BounceEnv>(
    world: &mut W,
    row: usize,
    position: &Vec3,
    first: Option<MarkerId>,
) -> Option<ActorIndex> {
    let table_row = world.physics().bounce.row(row);
    let mut actor = None;
    for index in 0..table_row.count {
        let spawner = &mut world.physics_mut().bounce;
        spawner.angle += 360.0 / f32::from(table_row.count);
        while 360.0 <= spawner.angle {
            spawner.angle -= 360.0;
        }
        actor = match first {
            Some(marker) if index == 0 => Some(world.actor_of_marker(marker)),
            _ if table_row.actor_id != RANDOM_DROP => {
                world.spawn_at_point(table_row.actor_id, position, 0)
            }
            _ => {
                let drop = pick_drop(world);
                world.spawn_at_point(drop, position, 0)
            }
        };
        if let Some(actor) = actor {
            start_record(world, actor, row);
        }
    }
    actor
}

/// F7's record set-up: marks the actor as bouncing, gives it a record of the row and its start
/// velocity, spin and yaw.
///
/// The original's order is kept: the record's fields, then the draws (x, y, z of the velocity; for a
/// thrown object x and y; else the yaw), then the rest.
fn start_record<W: BounceEnv>(world: &mut W, actor: ActorIndex, row: usize) {
    let table_row = world.physics().bounce.row(row);
    world.resize_bounce_record(actor, RECORD_BYTES);
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_bounces(true);
    let mut record = Bounce {
        row: (row & 0x7F) as u8,
        stage: BounceStage::FLYING,
        sound: table_row.sound,
        pitch: table_row.pitch,
        volume: table_row.volume,
        position: world.actors().get(actor).position,
        ..Bounce::default()
    };
    let spawner_factor = world.physics().bounce.speed_factor;
    if spawner_factor != 1.0 {
        let y = world
            .rng_mut()
            .next_float_in(0.0, f32::from(table_row.y_range))
            + f32::from(table_row.y_base);
        vec3::set(
            &mut record.velocity,
            spawner_factor * f32::from(table_row.x_base),
            y,
            spawner_factor * f32::from(table_row.z_base),
        );
        world.physics_mut().bounce.speed_factor = 1.0;
    } else {
        let x = world
            .rng_mut()
            .next_float_in(0.0, f32::from(table_row.x_range))
            + f32::from(table_row.x_base);
        let y = world
            .rng_mut()
            .next_float_in(0.0, f32::from(table_row.y_range))
            + f32::from(table_row.y_base);
        let z = world
            .rng_mut()
            .next_float_in(0.0, f32::from(table_row.z_range))
            + f32::from(table_row.z_base);
        vec3::set(&mut record.velocity, x, y, z);
    }
    if table_row.flags.has(BounceFlags::THROWN) {
        let speed = world
            .rng_mut()
            .next_float_in(0.0, f32::from(table_row.x_range))
            + f32::from(table_row.x_base);
        let yaw = world.physics().bounce.yaw;
        vec3::set_xz_direction(&mut record.velocity, yaw, speed);
        record.velocity.y = world
            .rng_mut()
            .next_float_in(0.0, f32::from(table_row.y_range))
            + f32::from(table_row.y_base);
    } else {
        let spawner = &mut world.physics_mut().bounce;
        spawner.spin *= -1.0;
        record.spin = spawner.spin;
        let yaw = if table_row.flags.has(BounceFlags::FIXED_YAW) {
            table_row.angle
        } else {
            world.rng_mut().next_float_in(0.0, 360.0)
        };
        record.yaw = yaw;
        world.actors_mut().get_mut(actor).rotation.y = yaw;
        let turn = world.physics().bounce.angle + yaw;
        let straight = record.velocity;
        vec3::rotate_y(&mut record.velocity, &straight, turn);
    }
    record.age = 0.0;
    record.ready = false;
    record.flags = table_row.flags;
    let start_height = record.position.y;
    *world
        .bounce_record_mut(actor)
        .expect("bounce: actor without a bounce record") = record;
    if table_row.flags.has(BounceFlags::FOLLOWS_PATH)
        && let Some(follower) = world.path_follower_mut(actor)
    {
        follower.animation_duration = start_height;
    }
}

/// F8: the actor bounces as the row says (the row's yaw first set to the actor's); the row's further
/// objects are spawned at its position. \[D\]: the original leaves the spawn's result in the return
/// register, and callers read it.
///
/// # Panics
///
/// "bounce: no row {row}" for a row past the table (G15).
#[doc(alias = "chbounce_entrypoint_5")]
pub fn start_bounce<W: BounceEnv>(
    world: &mut W,
    row: usize,
    actor: ActorIndex,
) -> Option<ActorIndex> {
    let this = world.actors().get(actor);
    let (yaw, position, marker) = (this.rotation.y, this.position, this.marker);
    world.physics_mut().bounce.row_mut(row).angle = yaw;
    spawn(world, row, &position, marker)
}

/// F9: spawns the row's objects at a position.
///
/// # Panics
///
/// "bounce: no row {row}" for a row past the table (G15).
#[doc(alias = "chbounce_entrypoint_6")]
pub fn spawn_bounce<W: BounceEnv>(world: &mut W, row: usize, position: &Vec3) {
    spawn(world, row, position, None);
}

/// F10: spawns the row's objects as the actor id says (the row keeps the id), and gives a few kinds
/// their own contact sound. The result is the last object's actor.
///
/// # Panics
///
/// "bounce: no row {row}" for a row past the table (G15); "bounce: no actor spawned" when the last
/// spawn failed (G16: the original reads through null; a glitch candidate for a full actor array).
#[doc(alias = "chbounce_entrypoint_7")]
pub fn spawn_bounce_as<W: BounceEnv>(
    world: &mut W,
    row: usize,
    position: &Vec3,
    actor_id: ActorId,
) -> Option<ActorIndex> {
    world.physics_mut().bounce.row_mut(row).actor_id = actor_id;
    let actor = spawn(world, row, position, None);
    let actor_index = actor.expect("bounce: no actor spawned");
    let record = world
        .bounce_record_mut(actor_index)
        .expect("bounce: actor without a bounce record");
    if let Some((sound, pitch, volume)) = bounce_sound_of(actor_id) {
        record.sound = sound;
        record.pitch = pitch;
        record.volume = volume;
    }
    actor
}

/// F16: the contact sound, pitch and volume of the actor ids that have their own (literals of the
/// code).
fn bounce_sound_of(actor_id: ActorId) -> Option<(i16, f32, i16)> {
    match actor_id.0 {
        0x1C9..=0x1CC | 0x1F4 | 0x136 | 0x3C6 => Some((0x404, 1.8, 20000)),
        0x513 => Some((0x3E9, 1.0, 16000)),
        0x517 => Some((0x53D, 1.6, 16000)),
        _ => None,
    }
}

/// F11: one step's sweep of a bouncing actor against the world, from `from` to `to`: against the map
/// (`against_map`) or the collision providers, with a sphere of two thirds of the marker's radius lifted
/// to the actor's centre. On a hit `to` is where it stopped and `normal` the surface's normal. An object
/// of a territory that leaves it is put back and bounced (the answer is a hit).
///
/// # Panics
///
/// "bounce: actor without a bounce record"; "bounce: actor without a marker".
#[doc(alias = "func_808007B8_chbounce")]
fn sweep<W: BounceEnv>(
    world: &mut W,
    actor: ActorIndex,
    from: &mut Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    against_map: bool,
) -> bool {
    let flags = world
        .bounce_record_mut(actor)
        .expect("bounce: actor without a bounce record")
        .flags;
    if flags.has(BounceFlags::IN_TERRITORY) {
        let territory = world.actors().get(actor).territory;
        if territory.has_territory() {
            let group = territory.territory_group();
            let volume = world.territory_volume_at(to, group, territory.territory_volume());
            if volume == -1 {
                vec3::subtract(normal, to, from);
                vec3::normalize(normal);
                *to = *from;
                return true;
            }
            world
                .actors_mut()
                .get_mut(actor)
                .territory
                .set_territory_volume(volume);
        }
    }
    let this = world.actors().get(actor);
    let (marker, filter) = (this.marker, SurfaceFlags(this.collision_filter));
    let marker = marker.expect("bounce: actor without a marker");
    let height = world.marker_radius(marker) * SWEEP_RADIUS_SHARE;
    from.y += height;
    to.y += height;
    let hit = if against_map {
        let mut hit = world
            .map_sweep_hit(from, to, height, normal, SWEEP_STEPS, filter)
            .is_some();
        if !hit {
            hit = world.map_segment_hit(from, to, normal, filter).is_some();
            if hit {
                vec3::add_assign(to, normal);
            }
        }
        hit
    } else {
        let saved = markers::prop_flag(world, actor);
        markers::replace_prop_flag(world, actor, false);
        let mut hit = world
            .sweep_hit(from, to, height, normal, SWEEP_STEPS, filter)
            .is_some();
        markers::replace_prop_flag(world, actor, saved);
        if !hit {
            hit = world.segment_hit(from, to, normal, filter).is_some();
            if hit {
                vec3::add_assign(to, normal);
            }
        }
        hit
    };
    from.y -= height;
    to.y -= height;
    hit
}

/// F12: a frame of a bouncing actor: flying (stage 1) or resting (stage 2); then the fall check.
///
/// \[D\]: the original's first callee takes the actor from the register.
///
/// # Panics
///
/// "bounce: actor without a bounce record"; "bounce: no row {row}" when the record's row is past the
/// table (G15).
#[doc(alias = "chbounce_entrypoint_8")]
pub fn update_bounce<W: BounceEnv>(world: &mut W, actor: ActorIndex) {
    crate::actors::framework::floor::invalidate_floor(world.framework_mut(), actor);
    let tick = world.frame_time().delta();
    let mut record = world
        .bounce_record_mut(actor)
        .expect("bounce: actor without a bounce record")
        .clone();
    let row = world.physics().bounce.row(usize::from(record.row));
    if record.stage == BounceStage::FLYING {
        fly(world, actor, &mut record, &row, tick);
    } else if record.stage == BounceStage::RESTING {
        rest(world, actor, &mut record, &row, tick);
    }
    let floor = world.map_floor_level();
    if world.actors().get(actor).position.y < floor - FALL_LIMIT {
        if world.deliver_message(actor, FELL_OUT, 0) > 0 {
            stop_bounce(world, actor);
        } else {
            world.framework_mut().mark_for_deletion(actor);
        }
    }
}

/// F12, stage 1: ages the object, moves it by its velocity, tests the world and either bounces or falls
/// on.
fn fly<W: BounceEnv>(
    world: &mut W,
    actor: ActorIndex,
    record: &mut Bounce,
    row: &BounceRow,
    tick: f32,
) {
    record.age += tick;
    let mut previous = record.position;
    let mut step = Vec3::ZERO;
    vec3::scale_into(&mut step, &record.velocity, tick);
    vec3::add_assign(&mut record.position, &step);
    if GRACE_SECONDS < record.age {
        record.ready = true;
    }
    let mut normal = Vec3::ZERO;
    let grace = row.flags.has(BounceFlags::GRACE) && record.age < GRACE_SECONDS;
    let touches = !grace && {
        world.store_bounce_record(actor, record);
        sweep(
            world,
            actor,
            &mut previous,
            &mut record.position,
            &mut normal,
            row.flags.has(BounceFlags::AGAINST_MAP),
        ) || (row.flags.has(BounceFlags::FOLLOWS_PATH)
            && record.velocity.y < follow_limit(row) as f32)
    };
    if touches {
        bounce_off(world, actor, record, row, &mut normal);
    } else {
        let gravity = if row.flags.has(BounceFlags::HEAVY) {
            4000.0
        } else if row.flags.has(BounceFlags::LIGHT) {
            750.0
        } else {
            1500.0
        };
        record.velocity.y -= gravity * tick;
    }
    world.actors_mut().get_mut(actor).position = record.position;
    world.store_bounce_record(actor, record);
}

/// The upward speed below which an object that follows a path counts as landing: the negated half range
/// plus base of the row's y velocity, in whole units.
fn follow_limit(row: &BounceRow) -> i32 {
    -(i32::from(row.y_range) / 2 + i32::from(row.y_base))
}

/// F12's contact: reflects the velocity at the normal, counts it, plays the sound, damps, caps the speed
/// and lets the object rest when slow.
fn bounce_off<W: BounceEnv>(
    world: &mut W,
    actor: ActorIndex,
    record: &mut Bounce,
    row: &BounceRow,
    normal: &mut Vec3,
) {
    if row.flags.has(BounceFlags::FLAT | BounceFlags::FOLLOWS_PATH) {
        vec3::set(normal, 0.0, 1.0, 0.0);
    }
    vec3::scale_assign(&mut record.velocity, -1.0);
    let along = vec3::dot(&record.velocity, normal);
    vec3::scale_assign(normal, along + along);
    let reflected = *normal;
    let incoming = record.velocity;
    vec3::subtract(&mut record.velocity, &reflected, &incoming);
    record.bounce_count = record.bounce_count.wrapping_add(1);
    if record.sound != 0 {
        let fade = if record.flags.has(BounceFlags::FADING_SOUND) {
            remap_clamped(f32::from(record.bounce_count), 1.0, 4.0, 1.0, 0.65)
        } else {
            1.0
        };
        let positional = world.actors().get(actor).territory.sounds_are_positional();
        let script = world.physics().bounce.land_sound;
        world.play_contact_sound(
            record.sound,
            record.pitch * fade,
            truncate_to_i32(f32::from(record.volume) * fade),
            positional,
            &record.position,
            script,
        );
    }
    vec3::scale_assign(&mut record.velocity, row.damping);
    let mut speed = vec3::length(&record.velocity);
    if 800.0 < speed {
        speed = 800.0;
        vec3::set_length(&mut record.velocity, speed);
    }
    if (speed < 200.0 && normal.y > 0.75) || speed < 10.0 {
        record.stage = BounceStage::RESTING;
        record.ready = true;
        if row.flags.has(BounceFlags::MARKS_PROP) {
            markers::set_prop_flag(world, actor);
        }
    }
    if row.flags.has(BounceFlags::FOLLOWS_PATH)
        && let Some(follower) = world.path_follower_mut(actor)
    {
        record.position.y = follower.animation_duration;
    }
}

/// F12, stage 2: a resting spinner turns; an object with no spin left (or that does not spin) stops.
fn rest<W: BounceEnv>(
    world: &mut W,
    actor: ActorIndex,
    record: &mut Bounce,
    row: &BounceRow,
    tick: f32,
) {
    let spins = row.flags.has(BounceFlags::SPINS);
    if spins {
        record.yaw += record.spin * tick;
        while record.yaw >= 360.0 {
            record.yaw -= 360.0;
        }
        while record.yaw < 0.0 {
            record.yaw += 360.0;
        }
        world.actors_mut().get_mut(actor).rotation.y = record.yaw;
        world.store_bounce_record(actor, record);
    }
    if abs_f32(record.spin) < 0.1 || !spins {
        stop_bounce(world, actor);
    }
}

/// F13: the velocity of a bouncing actor, to change (the caller writes one component at once).
///
/// # Panics
///
/// "bounce: actor without a bounce record" (G16: the original reads through null).
#[doc(alias = "chbounce_entrypoint_9")]
pub fn bounce_velocity_mut<W: BounceWorld>(world: &mut W, actor: ActorIndex) -> &mut Vec3 {
    &mut world
        .bounce_record_mut(actor)
        .expect("bounce: actor without a bounce record")
        .velocity
}

/// F14: whether the object is not ready yet (younger than 1.2 seconds and still flying): the original
/// tests the record's bit 7 for zero, and the interface's name `bounce_is_settled` says the opposite.
///
/// # Panics
///
/// "bounce: actor without a bounce record" (G16).
#[doc(alias = "chbounce_entrypoint_10")]
pub fn bounce_is_fresh<W: BounceWorld>(world: &mut W, actor: ActorIndex) -> bool {
    !world
        .bounce_record_mut(actor)
        .expect("bounce: actor without a bounce record")
        .ready
}

/// F15: the actor stops bouncing: bit 3 of its presentation word is cleared and its record is freed.
#[doc(alias = "func_80800F74_chbounce")]
fn stop_bounce<W: ActorWorld + BounceWorld>(world: &mut W, actor: ActorIndex) {
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_bounces(false);
    world.resize_bounce_record(actor, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_test_any_bit() {
        let flags = BounceFlags(BounceFlags::SPINS | BounceFlags::HEAVY);
        assert!(flags.has(BounceFlags::SPINS));
        assert!(flags.has(BounceFlags::FLAT | BounceFlags::HEAVY));
        assert!(!flags.has(BounceFlags::FLAT));
        assert!(!BounceFlags::default().has(0xFFFF));
    }

    #[test]
    fn the_spawner_resets_its_three_spawn_values_only() {
        let mut spawner = BounceSpawner {
            angle: 123.0,
            speed_factor: 3.0,
            yaw: 4.0,
            spin: 400.0,
            rows: vec![BounceRow::default(); 2],
            land_sound: SoundScriptRef(7),
        };
        spawner.reset();
        assert_eq!(
            (spawner.angle, spawner.speed_factor, spawner.yaw),
            (0.0, 1.0, 0.0)
        );
        assert_eq!(spawner.spin, 400.0);
        assert_eq!(spawner.rows.len(), 2);
        spawner.set_angle(10.0);
        spawner.set_yaw(20.0);
        assert_eq!((spawner.angle, spawner.yaw), (10.0, 20.0));
    }

    #[test]
    #[should_panic(expected = "bounce: no row 34")]
    fn a_row_past_the_table_panics() {
        let spawner = BounceSpawner {
            rows: vec![BounceRow::default(); ROW_COUNT],
            ..BounceSpawner::default()
        };
        spawner.row(ROW_COUNT);
    }

    #[test]
    fn seven_actor_ids_have_their_own_sound() {
        let own = [0x1C9, 0x1CA, 0x1CB, 0x1CC, 0x1F4, 0x136, 0x3C6];
        for id in own {
            assert_eq!(bounce_sound_of(ActorId(id)), Some((0x404, 1.8, 20000)));
        }
        assert_eq!(bounce_sound_of(ActorId(0x513)), Some((0x3E9, 1.0, 16000)));
        assert_eq!(bounce_sound_of(ActorId(0x517)), Some((0x53D, 1.6, 16000)));
        assert_eq!(bounce_sound_of(ActorId(0x21F)), None);
        assert_eq!(bounce_sound_of(ActorId(0x1CD)), None);
    }
}
