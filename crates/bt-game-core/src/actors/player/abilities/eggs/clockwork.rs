//! The clockwork egg (`overlays/ch/egg/clockwork.c`).
//!
//! Step K0-F ported the level-0 function [`start_history`] (`func_808007DC_cheggclockwork`) and
//! step K1b the launch; wave 4c's rest of `g6/egg_kinds` ports the rest: the descriptor
//! ([`clockwork_egg_entry`]), the update, the trail, the end of the flight ([`end_clockwork`]),
//! the messages, the removal and the explosion ([`explode`], [`blast_later`]).
//!
//! Which original global became which field: the egg's data block 0 is
//! [`EggState`](super::common::EggState): the trail's timer, the age, and the history of the three
//! last positions (the original's handle block, an owned block here).
//!
//! Equivalence decisions:
//! - The original allocates the history's block and fills it with the point; the port owns the
//!   block in the egg's state (bt-core's memory rule: a handle becomes an owned block). Its
//!   removal ([`clockwork_on_remove`], `func_80800000` and `func_808007B4`) drops it.
//! - The messages' reply is 1 for the four it handles and 0 for the rest.
//! - The deferred explosion carries the position and the yaw as the bits of their floats, the
//!   owner and the flag as words ([`explode`], [`blast_later`]).
//! - The overlay's particle records and the descriptor's data are ROM content: the world hands out
//!   the records ([`ClockworkServices`]).

use super::common::{
    EggActorBounds, EggFlags, EggLaunchBounds, EggLightExit, bounce_sound, finish, hit_test_as,
    release_light, set_sprite_speed, spawn_egg, update as step, velocity,
};
use super::explosion::spawn_at;
use super::motion::{clip_launch, contact, set_bounces, set_fall, set_velocity};
use super::plain::{EggKindBounds, SPRITE_SPEED, laid_scale, trail_tick};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use crate::actors::framework::spawn::defer_message;
use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::PlayerSlot;
use crate::actors::player::{EggKind, InterruptId};
use crate::subsystems::cutscene::in_cutscene;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, is_zero};

/// The overlay's particle records the explosion bursts run (ROM content, by reference).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockworkScript {
    /// `D_80800908_cheggclockwork`: one burst.
    First,
    /// `D_80800950_cheggclockwork`: six bursts.
    Second,
    /// `D_80800998_cheggclockwork`: two bursts.
    Third,
    /// `D_808009E0_cheggclockwork`: one burst.
    Fourth,
}

/// What the clockwork egg asks of the lower crates beyond the egg library: one method per
/// original callee (R-lower, form 2; D-4b-5).
pub trait ClockworkServices {
    /// The overlay's record of a particle script.
    fn clockwork_script(&mut self, script: ClockworkScript) -> ParticleScriptRef;
    /// `func_800C9C70` (`subsystems::cutscene::play_positional_sound_later`): a positional sound
    /// after a delay, with the sound, the pitch, the volume, the position and the distances.
    #[allow(clippy::too_many_arguments)] // one parameter per argument of the original
    fn play_sound_later(
        &mut self,
        delay: f32,
        sound: u32,
        pitch: f32,
        volume: u32,
        at: &Vec3,
        near: f32,
        far: f32,
    );
    /// `func_800F8088` (`input_fully_locked`): whether every button of the player is locked and its
    /// stick frozen. A service so the question reaches the roster the world holds.
    fn input_locked_fully(&mut self, player: PlayerSlot) -> bool;
    /// `func_800BBCB8` with no point and the scale 1: runs a particle script at a position with a
    /// count.
    fn burst_from_script(&mut self, at: &Vec3, count: i32, script: ParticleScriptRef);
}

/// What the clockwork egg's functions need of the world.
pub trait ClockworkBounds: EggKindBounds + EggLightExit + ClockworkServices {}

impl<W> ClockworkBounds for W where W: EggKindBounds + EggLightExit + ClockworkServices {}

/// How a clockwork egg's flight ends (C11's argument; message 0x3D carries any word).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockworkEnd(pub i32);

impl ClockworkEnd {
    /// The player takes the clockwork Kazooie over (interrupt 0x4C).
    pub const HAND_OVER: Self = Self(1);
    /// The egg explodes.
    pub const EXPLODE: Self = Self(2);
    /// The egg is removed with its burst.
    pub const REMOVE: Self = Self(3);
}

/// The clockwork egg's descriptor (`cheggclockwork_entrypoint_0`): its actor id and hooks; the rest
/// of the descriptor is initialised data of the build.
#[doc(alias = "cheggclockwork_entrypoint_0")]
pub fn clockwork_egg_entry<W: ClockworkBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ACTOR_ID,
        update: Some(clockwork_update::<W>),
        on_remove: Some(clockwork_on_remove::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(clockwork_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The shared first update (`suegg_entrypoint_5`).
fn first_update<W: ClockworkBounds>(world: &mut W, actor: ActorIndex) {
    super::common::first_update(world, actor);
}

/// Removes the egg: the owner gets the interrupt 0x4D with the egg's marker, the history is let
/// go, then the egg's light (`func_80800000_cheggclockwork`, `func_808007B4_cheggclockwork`).
#[doc(alias = "func_80800000_cheggclockwork")]
#[doc(alias = "func_808007B4_cheggclockwork")]
pub fn clockwork_on_remove<W: ClockworkBounds>(world: &mut W, actor: ActorIndex) {
    let owner = world.egg_state(actor).owner;
    let marker = world.actors().get(actor).marker;
    world.send_interrupt_from(owner, InterruptId(0x4D), marker);
    world.egg_state_mut(actor).clockwork_history = None;
    release_light(world, actor);
}

/// The clockwork egg's trail: one spark whenever the timer is out (`func_80800048_cheggclockwork`).
#[doc(alias = "func_80800048_cheggclockwork")]
pub fn clockwork_trail<W: ClockworkBounds>(world: &mut W, actor: ActorIndex) {
    trail_tick(world, actor, 2.0, |world| {
        let this = world.actors().get(actor);
        let (at, scale) = (this.position, this.scale);
        world.clockwork_spark(&at, scale);
    });
}

/// How long a clockwork egg may fly: after this many seconds it explodes.
const FLIGHT_TIME: f32 = 1.0;

/// The clockwork egg's frame (`func_80800124_cheggclockwork`). The result: 0 for none; a hit gives
/// 2 for an owner in the first-person class and 1 for any other; without a hit the scale follows
/// the age, a bounce plays the sound (1), an egg at rest gives 1 and an egg older than a second is
/// finished and gives 2; the trail runs and the egg steps. A 1 or 2 turns into 3 when the owner
/// cannot be handed the egg ([`can_hand_over`]). A result is deferred as a message to the egg
/// ([`end_clockwork`] handles it); without one the history moves on ([`push_history`]).
#[doc(alias = "func_80800124_cheggclockwork")]
pub fn clockwork_update<W: ClockworkBounds>(world: &mut W, actor: ActorIndex) {
    let owner = world.egg_state(actor).owner;
    let mut result = 0;
    if hit_test_as(world, actor, false) {
        result = if world.in_first_person_class_of(owner) {
            2
        } else {
            1
        };
    } else {
        let scale = laid_scale(world, actor);
        world.actors_mut().get_mut(actor).scale = scale;
        if contact(world, actor) {
            bounce_sound(world, actor);
            result = 1;
        }
        if is_zero(&velocity(world, actor)) {
            result = 1;
        }
        if world.egg_state(actor).age > FLIGHT_TIME {
            finish(world, actor);
            result = 2;
        }
        clockwork_trail(world, actor);
        step(world, actor);
    }
    if (result == 1 || result == 2) && !can_hand_over(world, actor) {
        result = 3;
    }
    if result != 0 {
        defer_message(world, actor, result);
    } else {
        push_history(world, actor);
    }
}

/// Whether the egg's owner may take the clockwork Kazooie over: no cutscene runs, the owner has no
/// control lock and its input is not fully locked (`func_80800270_cheggclockwork`).
#[doc(alias = "func_80800270_cheggclockwork")]
pub fn can_hand_over<W: ClockworkBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let owner = world.egg_state(actor).owner;
    !in_cutscene(world) && !world.is_locked(owner) && !world.input_locked_fully(owner)
}

/// The interrupt that hands the egg over to its owner.
const HAND_OVER_INTERRUPT: InterruptId = InterruptId(0x4C);

/// The end of the flight (`func_808002DC_cheggclockwork`): 1 hands the egg over when the owner may
/// take it (the egg returns to a valid point first, the owner is interrupted with the position)
/// and removes it; 2 explodes it at the history's newest point and removes the actor; 3 removes
/// it with its burst; any other word does nothing.
#[doc(alias = "func_808002DC_cheggclockwork")]
pub fn end_clockwork<W: ClockworkBounds>(world: &mut W, actor: ActorIndex, end: ClockworkEnd) {
    let owner = world.egg_state(actor).owner;
    match end {
        ClockworkEnd::HAND_OVER => {
            if can_hand_over(world, actor) {
                return_to_valid_point(world, actor);
                let position = world.actors().get(actor).position;
                world.send_interrupt_at(owner, HAND_OVER_INTERRUPT, &position);
            }
            finish(world, actor);
        }
        ClockworkEnd::EXPLODE => {
            let newest = world
                .egg_state(actor)
                .clockwork_history
                .as_ref()
                .expect("the clockwork egg has no history")[0];
            let yaw = world.actors().get(actor).rotation.y;
            explode(world, &newest, yaw.to_bits(), owner, 1);
            world.framework_mut().mark_for_deletion(actor);
        }
        ClockworkEnd::REMOVE => finish(world, actor),
        _ => {}
    }
}

/// The egg's messages (`func_808003B4_cheggclockwork`): 5 explodes it, 0x3D ends the flight as its
/// argument says (a 1 for an egg that is not steerable is a 2), 0x2C and 0x9F remove it; the
/// reply is 1 for these and 0 for the rest.
#[doc(alias = "func_808003B4_cheggclockwork")]
pub fn clockwork_on_message<W: ClockworkBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message.0 {
        5 => end_clockwork(world, actor, ClockworkEnd::EXPLODE),
        0x3D => {
            let mut result = argument;
            let steerable = world.egg_state(actor).flags.0 & EggFlags::CONTROLLABLE.0 != 0;
            if result == 1 && !steerable {
                result = 2;
            }
            end_clockwork(world, actor, ClockworkEnd(result));
        }
        0x2C | 0x9F => end_clockwork(world, actor, ClockworkEnd::REMOVE),
        _ => return 0,
    }
    1
}

/// The sound of the explosion: the delay, the sound, the pitch, the volume and the distances.
const EXPLOSION_SOUND: (f32, u32, f32, u32, f32, f32) = (0.4, 0x5F3, 1.0, 20000, 250.0, 5400.0);
/// The bursts of the explosion: the record and the count.
const EXPLOSION_BURSTS: [(ClockworkScript, i32); 4] = [
    (ClockworkScript::First, 1),
    (ClockworkScript::Second, 6),
    (ClockworkScript::Third, 2),
    (ClockworkScript::Fourth, 1),
];

/// The explosion of the clockwork egg at a point (`cheggclockwork_entrypoint_3`; the player's
/// states call it through `AbilitiesWorld`): a delayed sound, four bursts of particles and the
/// deferred call that spawns the blast ([`blast_later`]) with the point, the yaw's bits, the owner
/// and the flag.
#[doc(alias = "cheggclockwork_entrypoint_3")]
pub fn explode<W: ClockworkBounds>(
    world: &mut W,
    at: &Vec3,
    yaw_bits: u32,
    owner: PlayerSlot,
    flag: i32,
) {
    let (delay, sound, pitch, volume, near, far) = EXPLOSION_SOUND;
    world.play_sound_later(delay, sound, pitch, volume, at, near, far);
    for (script, count) in EXPLOSION_BURSTS {
        let script = world.clockwork_script(script);
        world.burst_from_script(at, count, script);
    }
    world.deferred_mut().push(
        blast_later::<W>,
        &[
            at.x.to_bits(),
            at.y.to_bits(),
            at.z.to_bits(),
            yaw_bits,
            owner.0 as u32,
            flag as u32,
        ],
    );
}

/// The kind the clockwork egg's explosion is spawned as.
const EXPLOSION_KIND: EggKind = EggKind(5);

/// The deferred call that spawns the clockwork egg's explosion (`cheggclockwork_entrypoint_2`): the
/// point from the first three words, the yaw's bits as a float (truncated for the spawn), the
/// owner and the flag.
///
/// # Panics
/// With "the deferred blast carries six words" for fewer words (the original reads the stack).
#[doc(alias = "cheggclockwork_entrypoint_2")]
pub fn blast_later<W: ClockworkBounds>(world: &mut W, words: &[u32]) {
    let [x, y, z, yaw, owner, flag, ..] = *words else {
        panic!("the deferred blast carries six words, not {}", words.len());
    };
    let at = Vec3::new(f32::from_bits(x), f32::from_bits(y), f32::from_bits(z));
    let yaw = truncate_to_i32(f32::from_bits(yaw));
    spawn_at(
        world,
        &at,
        yaw,
        PlayerSlot(owner as i32),
        EXPLOSION_KIND,
        flag as i32,
    );
}

/// Puts the egg back where it can stand: when its position does not fit, the newest of the three
/// history points that does, else the oldest (`func_808006E8_cheggclockwork`).
#[doc(alias = "func_808006E8_cheggclockwork")]
pub fn return_to_valid_point<W: ClockworkBounds>(world: &mut W, actor: ActorIndex) {
    let history = **world
        .egg_state(actor)
        .clockwork_history
        .as_ref()
        .expect("the clockwork egg has no history");
    let position = world.actors().get(actor).position;
    if !world.clockwork_fits_at(&position) {
        let mut chosen = history[2];
        for point in history.iter().copied() {
            if world.clockwork_fits_at(&point) {
                chosen = point;
                break;
            }
        }
        world.actors_mut().get_mut(actor).position = chosen;
    }
}

/// Moves the history on: the oldest point is dropped and the egg's position is the newest
/// (`func_80800850_cheggclockwork`).
///
/// # Panics
/// With "the clockwork egg has no history" without one.
#[doc(alias = "func_80800850_cheggclockwork")]
pub fn push_history<W: EggActorBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let history = world
        .egg_state_mut(actor)
        .clockwork_history
        .as_mut()
        .expect("the clockwork egg has no history");
    history[2] = history[1];
    history[1] = history[0];
    history[0] = position;
}

/// The clockwork egg's actor id.
const ACTOR_ID: ActorId = ActorId(0x15E);

/// Starts the clockwork egg's history: three copies of the point
/// (`func_808007DC_cheggclockwork`).
#[doc(alias = "func_808007DC_cheggclockwork")]
pub fn start_history<W: EggActorBounds>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    world.egg_state_mut(actor).clockwork_history = Some(Box::new([*point; 3]));
}

/// Launches a clockwork egg for a player: the end point is clipped against the map (`from` to `at`),
/// the egg spawns there, its history starts at `from`, and it is steerable when the low bit of
/// `controllable` is set; it bounces once and rests in its second state
/// (`cheggclockwork_entrypoint_1`).
///
/// # Panics
/// As [`spawn_egg`].
#[doc(alias = "cheggclockwork_entrypoint_1")]
pub fn launch<W: EggLaunchBounds>(
    world: &mut W,
    from: &Vec3,
    at: &Vec3,
    velocity: &Vec3,
    owner: PlayerSlot,
    controllable: u32,
) -> ActorIndex {
    let end = clip_launch(world, from, *at);
    let egg = spawn_egg(world, ACTOR_ID, &end, owner);
    start_history(world, egg, from);
    let state = world.egg_state_mut(egg);
    let flag = EggFlags::CONTROLLABLE.0;
    state.flags = EggFlags(if controllable & 1 != 0 {
        state.flags.0 | flag
    } else {
        state.flags.0 & !flag
    });
    let this = world.actors_mut().get_mut(egg);
    this.scale = 0.134;
    this.territory.set_kind_state(2);
    set_sprite_speed(world, egg, SPRITE_SPEED);
    set_bounces(world, egg, 1);
    set_fall(world, egg, -2200.0, -100_000.0);
    set_velocity(world, egg, velocity);
    egg
}

#[cfg(test)]
mod tests {
    use super::super::common::tests::world_with_one_actor;
    use super::*;

    #[test]
    fn the_history_starts_as_three_copies_of_the_point() {
        let mut world = world_with_one_actor();
        let point = Vec3::new(1.0, 2.0, 3.0);
        start_history(&mut world, ActorIndex(0), &point);
        let history = world.egg.clockwork_history.as_deref().expect("a history");
        assert_eq!(*history, [point; 3]);
    }
}
