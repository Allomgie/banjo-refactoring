//! The stone building on the lava side of Hailfire Peaks (`overlays/ch/lava/explodbuild.c`,
//! overlay `chlavaexplodbuild`): an egg hit blows it up with dust, a sound and a camera shake,
//! and sets its broken flag. A second hook stores each frame whether the player is nearby.

use super::BreakablesWorld;
use crate::interactables::kind_data;
use bt_core::math::vec3::{Vec3, add_assign, copy, set, set_xz_direction};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag that holds whether the player is near the building.
pub const PLAYER_NEAR: GameFlag = GameFlag(0xA24);

/// The flag that stays set once the building is blown up.
pub const BLOWN_UP: GameFlag = GameFlag(0x49);

/// Where the building stands, and its yaw.
const POSITION: (f32, f32, f32) = (-9300.0, 50.0, -500.0);
const YAW: f32 = 45.0;

/// The cylinder around the building the player is near in: radius, top and bottom.
const NEAR_RADIUS: i32 = 0x708;
const NEAR_TOP: i32 = 0x7D0;
const NEAR_BOTTOM: i32 = -0x1F4;

/// The options of the explosion: shake and detach the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xC);

/// The camera shake: its axis, amplitude and decay.
const SHAKE: (i32, f32, f32) = (0, 80.0, 0.95);

/// The rumble: its channel, intensity and duration.
const RUMBLE: (usize, f32, f32) = (0, 4.0, 0.45);

/// The ring of dust: how many particles, the angle between them, the scale and the ranges of the
/// speed along the ground and the rise.
const RING_PARTICLES: i32 = 10;
const RING_ANGLE: f32 = 36.0;
const RING_SCALE: f32 = 2.25;
const RING_SPEED: (f32, f32) = (300.0, 400.0);
const RING_RISE: (f32, f32) = (400.0, 600.0);

/// The building's ROM content: its sound and the particles of its dust.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StoneBuildingData {
    /// `D_80800290_chlavaexplodbuild`.
    pub sound: SoundScriptRef,
    /// `D_808002A4_chlavaexplodbuild`.
    pub dust: ParticleScriptRef,
}

/// The building's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(525, 0x808002E0),
        info: info::<W>,
    }
}

/// The building's descriptor: the hooks of this module.
#[doc(alias = "chlavaexplodbuild_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        on_remove: Some(on_removal::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The building is put in its place and turned.
#[doc(alias = "func_80800000_chlavaexplodbuild")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    {
        let this = world.actors_mut().get_mut(actor);
        this.rotation.y = YAW;
        set(&mut this.position, POSITION.0, POSITION.1, POSITION.2);
    }
    world.sync_marker_rotation(actor);
}

/// Stores whether the player is inside the cylinder around the building.
#[doc(alias = "func_80800048_chlavaexplodbuild")]
pub fn update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let near = world.player_within_cylinder(&position, NEAR_RADIUS, NEAR_TOP, NEAR_BOTTOM);
    world.store_progress_flag(PLAYER_NEAR, near);
}

/// The flag of the player's nearness goes away with the building.
#[doc(alias = "func_80800084_chlavaexplodbuild")]
pub fn on_removal<W: BreakablesWorld>(world: &mut W, _actor: ActorIndex) {
    world.clear_progress_flag(PLAYER_NEAR);
}

/// An egg hit blows the building up.
#[doc(alias = "func_808000A8_chlavaexplodbuild")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    let position = world.actors().get(actor).position;
    world.explode(actor, &position, EXPLOSION);
    dust_ring(world, actor);
    let sound = world.content().interactables.stone_building.sound;
    world.play_sound_script(&position, sound);
    world.start_shake(SHAKE.0, SHAKE.1, SHAKE.2);
    world.start_rumble(RUMBLE.0, RUMBLE.1, RUMBLE.2);
    world.set_progress_flag(BLOWN_UP);
    1
}

/// A ring of dust around the building: ten particles, each thrown outwards at a random speed and
/// up by a random rise.
#[doc(alias = "func_80800138_chlavaexplodbuild")]
pub fn dust_ring<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let mut origin = Vec3::ZERO;
    copy(&mut origin, &position);
    let script = world.content().interactables.stone_building.dust;
    let emitter = world.add_emitter(RING_PARTICLES);
    for i in 0..RING_PARTICLES {
        let mut velocity = Vec3::ZERO;
        let speed = world.next_float_in(RING_SPEED.0, RING_SPEED.1);
        set_xz_direction(&mut velocity, i as f32 * RING_ANGLE, speed);
        add_assign(&mut velocity, &position);
        velocity.y += world.next_float_in(RING_RISE.0, RING_RISE.1);
        world.run_particle_script(emitter, Some(&velocity), Some(&origin), RING_SCALE, script);
    }
}
