//! The walking minion of Hag 1's arena (`ch/digger/ground.c`, overlay `chdiggerground`, 7
//! functions): the [walker], once it has landed. Its stomp
//! throws up a ring of particles.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggerground_entrypoint_0` | [`info`] |
//! | `func_8080000C_chdiggerground` | [`update`] |
//! | `func_80800070_chdiggerground` | [`first_update`] |
//! | `func_808000C4_chdiggerground` | [`wake`] |
//! | `func_80800168_chdiggerground` | [`on_message`] |
//! | `func_808001C8_chdiggerground` | [`draw`] |
//! | `func_80800214_chdiggerground` | [`emit_stomp_ring`] |
//!
//! - **Until it wakes, the minion has no data block 0** ([`is_awake`]): it only draws itself.
//! - The descriptor's standard slots (the path follower, the spawn) are not named here.

use super::{has_landed, set_landed};
use crate::actor_ids::GROUND_MINION;
use crate::actors::enemies::ai::walker::common::{
    self, GroundRing, GroundRingServices, emit_ground_ring,
};
use crate::actors::enemies::ai::walker::{self, Walker, set_alert, set_notice_delay, state};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_core::time::seconds_to_frames;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chdiggerground`'s place in the overlay table.
pub const OVERLAY: u16 = 219;
/// The minion's descriptor (`D_80800408_chdiggerground`).
pub const GROUND_MINION_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0408);

/// The state of a minion on its way to its landing, before it wakes.
pub const CARRIED: AnimationIndex = AnimationIndex(1);

/// The scale of the minion's collision.
const COLLISION_SCALE: f32 = 0.75;
/// How likely the minion strolls when it wakes; else it stands.
const STROLL_CHANCE: f32 = 0.65;
/// The seconds until a minion that was not placed may notice the player.
const NOTICE_DELAY: f32 = 1.5;
/// The ring of the minion's stomp, and its particles.
const STOMP_RING: GroundRing = GroundRing {
    distance: 80.0,
    drop: 10.0,
    radius: 20.0,
};
const RING_COUNT: i32 = 8;
const PARTICLE_SCALE: f32 = 1.0;

/// The ground minion's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroundMinionData {
    /// `D_80800450_chdiggerground`: a particle of the stomp's ring.
    pub stomp_particle: ParticleScriptRef,
}

/// What the minion reaches of the rest of the game besides the walker's and the ring's services.
pub trait GroundMinionServices: GroundRingServices {
    /// `_subaddieDll_entrypoint_1`: gives the actor the territory at its position; whether there is
    /// one (`kit::util::assign_territory_here`; bound `ActorWorld + SpatialWorld`).
    fn assign_territory_here(&mut self, actor: ActorIndex) -> bool;

    /// `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`;
    /// bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
}

/// What the minion's functions need of the world.
pub trait GroundMinionWorld: GroundMinionServices {}

impl<W: GroundMinionServices> GroundMinionWorld for W {}

/// The kind of the module.
pub fn ground_minion_kinds<W: GroundMinionWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: GROUND_MINION_DATA,
        info: info::<W>,
    };
    vec![(GROUND_MINION, entry)]
}

/// The minion's descriptor: the walker's hooks, but for those that ask first whether the minion is
/// awake.
#[doc(alias = "chdiggerground_entrypoint_0")]
pub fn info<W: GroundMinionWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..walker::member_info::<W, Walker>()
    }
}

/// Whether the minion has woken: whether it has the walker's block.
pub fn is_awake<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    !world.actors().get(actor).local_data[0].is_empty()
}

/// A frame: nothing until the minion has landed; then it wakes, and walks.
#[doc(alias = "func_8080000C_chdiggerground")]
pub fn update<W: GroundMinionWorld>(world: &mut W, actor: ActorIndex) {
    if !has_landed(world.actors().get(actor)) {
        return;
    }
    if !is_awake(world, actor) {
        wake(world, actor);
        send_message(world, actor, Message::ACTIVATED, 0);
    }
    walker::update::<W, Walker>(world, actor);
}

/// The first update: a minion that was placed wakes at once; one that was spawned waits until it
/// has landed.
#[doc(alias = "func_80800070_chdiggerground")]
pub fn first_update<W: GroundMinionWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).ids.placement() != 0 {
        world.start_animation(actor, CARRIED);
        wake(world, actor);
        set_landed(world.actors_mut().get_mut(actor), true);
    }
    let body = world.actors_mut().get_mut(actor);
    body.set_collision_scale(COLLISION_SCALE);
}

/// Wakes the minion: it takes the territory it stands in, starts the walker, strolls or stands,
/// and is alert and open to contacts. One that was not placed notices the player only later.
#[doc(alias = "func_808000C4_chdiggerground")]
pub fn wake<W: GroundMinionWorld>(world: &mut W, actor: ActorIndex) {
    world.assign_territory_here(actor);
    if !walker::start::<W, Walker>(world, actor) {
        return;
    }
    let strolls = world.chance(STROLL_CHANCE);
    let state = if strolls { state::STROLL } else { state::IDLE };
    walker::enter_state::<W, Walker>(world, actor, state);
    if world.actors().get(actor).ids.placement() == 0 {
        set_notice_delay(world, actor, seconds_to_frames(NOTICE_DELAY));
    }
    set_alert(world, actor, true);
    set_collidable(world, actor, true);
}

/// The message hook: 0 for every message until the minion wakes. Then the ring at a stomp and the
/// walker's hook, whose reply is the minion's (the original has no `return`; the walker's result
/// stands in the register).
#[doc(alias = "func_80800168_chdiggerground")]
pub fn on_message<W: GroundMinionWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if !is_awake(world, actor) {
        return 0;
    }
    if message == Message::STOMPED {
        emit_stomp_ring(world, actor);
    }
    walker::on_message::<W, Walker>(world, actor, message, argument)
}

/// Draws the minion: as the walker does, and with the standard draw until it wakes.
#[doc(alias = "func_808001C8_chdiggerground")]
pub fn draw<W: GroundMinionWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if is_awake(world, actor) {
        common::draw(world, actor, list);
    } else {
        world.set_standard_draw(actor, list);
    }
}

/// The ring of particles a stomp throws up in front of the minion.
#[doc(alias = "func_80800214_chdiggerground")]
pub fn emit_stomp_ring<W: GroundMinionWorld>(world: &mut W, actor: ActorIndex) {
    let script = world.content().bosses.hag1_minions.ground.stomp_particle;
    emit_ground_ring(
        world,
        actor,
        RING_COUNT,
        &STOMP_RING,
        PARTICLE_SCALE,
        script,
    );
}
