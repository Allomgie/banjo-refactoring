//! The TNT stick a [box](super) throws (`overlays/ch/tnt/box.c`, the second half): it tumbles through
//! the air with a burning fuse and explodes where it lands.
//!
//! | Original | Rust |
//! |---|---|
//! | `chtntbox_entrypoint_1` | [`info`] |
//! | `func_80800624_chtntbox` | [`update`] |
//! | `func_808007B0_chtntbox` | [`fuse_spark`] |
//!
//! The local block is [`Motion`]: `anchor` is the point the stick was thrown at and `velocity` its
//! velocity in units per second; the box sets both.

use super::{OVERLAY, TntBoxWorld, blast, blast_point, boom};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local_mut};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::player::state_machine::HitSource;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::particles::manager::EmitterId;

/// The descriptor of the stick (`D_808009D0_chtntbox`).
pub const STICK_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_09D0);
/// The stick's actor id.
pub const STICK: ActorId = ActorId(0x200);

/// The stick's fall in units per second, per second.
pub(super) const GRAVITY: f32 = 3800.0;
/// The steps that move the stick.
const STEPS: MoveSteps = MoveSteps(0x40_0007);
/// The degrees per second the stick pitches and rolls by.
const PITCH_SPIN: f32 = 750.0;
const ROLL_SPIN: f32 = 40.0;
/// How near the player has to be to the explosion to be hit, and the kind of the hit.
const BLAST_RADIUS: i32 = 0xA0;
const HIT_KIND: i32 = 5;
const FLASH_SCALE: f32 = 1.0;
/// The fuse's scale, and the sprites it shows in odd and in even frames.
const FUSE_SCALE: f32 = 1.4;
const ODD_SPRITE: u16 = 0x9E3;
const EVEN_SPRITE: u16 = 0x9E2;

/// The stick's entry for the registry.
pub fn entry<W: TntBoxWorld>() -> KindEntry<W> {
    KindEntry {
        data: STICK_DATA,
        info: info::<W>,
    }
}

/// The stick's descriptor: the hooks of this module.
#[doc(alias = "chtntbox_entrypoint_1")]
pub fn info<W: TntBoxWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// A frame of the flight. The stick goes when it leaves the map.
#[doc(alias = "func_80800624_chtntbox")]
pub fn update<W: TntBoxWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    let this = world.actors_mut().get_mut(actor);
    this.rotation.x += PITCH_SPIN * delta;
    this.rotation.z += ROLL_SPIN * delta;
    fuse_spark(world, actor);
    let mut motion = *local_mut::<W, Motion>(world, actor);
    let result = world.move_actor(actor, &mut motion, STEPS);
    let lands = result.any(MoveResult::HIT_WALL);
    let position = world.actors().get(actor).position;
    if lands {
        explode(world, actor);
    }
    if lands || !world.in_map_bounds(&position) {
        world.framework_mut().mark_for_deletion(actor);
    } else {
        motion.velocity.y -= GRAVITY * delta;
    }
    *local_mut::<W, Motion>(world, actor) = motion;
}

/// The stick explodes and hits a player close by.
fn explode<W: TntBoxWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let point = blast_point(&position);
    blast(world, &point, scale);
    boom(world, actor, &point, FLASH_SCALE, &position);
    if world.player_touches_actor(actor, BLAST_RADIUS) {
        world.main_player_hit(HIT_KIND, HitSource::Point(&position));
    }
}

/// A spark of the burning fuse.
#[doc(alias = "func_808007B0_chtntbox")]
pub fn fuse_spark<W: TntBoxWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let script = world.content().enemies.tnt_box.fuse_script;
    let emitter = EmitterId::default();
    let emitter = world.run_particle_script(emitter, Some(&position), None, FUSE_SCALE, script);
    let odd = world.frame_count() & 1 != 0;
    world.set_emitter_asset(emitter, if odd { ODD_SPRITE } else { EVEN_SPRITE });
    world.spawn_particles(emitter, 1);
}
