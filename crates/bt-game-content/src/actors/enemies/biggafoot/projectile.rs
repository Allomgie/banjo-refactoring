//! What the biggafoot throws (`overlays/ch/biggafoot.c`, overlay `chbiggafoot`, 5 of its 19
//! functions): it flies in a straight line from the thrower's home to a point before the thrower,
//! trailing smoke, explodes there and tells the thrower.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbiggafoot_entrypoint_1` | [`info`] |
//! | `func_80800D38_chbiggafoot` | [`first_update`] |
//! | `func_80800D5C_chbiggafoot` | [`update`] |
//! | `func_80800E2C_chbiggafoot` | [`on_message`] |
//! | `func_80800E98_chbiggafoot` | [`emit_smoke`] |
//!
//! The descriptor's other hooks are standard ones, which [`info`] leaves `None`: the alternate
//! update `func_80105834`, the draw `func_80101870` and the constructor `func_80107C2C`.
//!
//! - **\[G\] A projectile that lands without a thrower panics**, and so does the message of an
//!   explosion without an exploder (the original reads through NULL).

use super::{BiggafootWorld, OVERLAY, messages};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local};
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::{Message, ReplyRef, send_to_marker};
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;

/// The descriptor of the projectile (`D_808010DC_chbiggafoot`).
pub const PROJECTILE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_10DC);
/// The projectile's actor id.
pub const PROJECTILE: ActorId = ActorId(0x44E);

/// The projectile's states.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    pub const FLY: AnimationIndex = AnimationIndex(1);
    pub const LANDED: AnimationIndex = AnimationIndex(2);
}
use state::{FLY, LANDED};

/// The projectile's scale.
const SCALE: f32 = 1.4;
/// The explosion shakes the pad and the camera and takes the projectile away.
const EXPLOSION: ExploderOptions = ExploderOptions(
    ExploderOptions::RUMBLE.0 | ExploderOptions::SHAKE.0 | ExploderOptions::REMOVE_SOURCE.0,
);
/// What the explosion shows of the section 1 of the model, and the speed of its pieces.
const SECTION: (i32, i32) = (1, 2);
const PIECE_SPEED: (f32, f32) = (400.0, 500.0);

/// The projectile's local block, which its thrower fills.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    /// Words 0 to 2: where it lands.
    pub target: Vec3,
    /// Word 3: how many seconds it flies; the actor's timer starts there.
    pub seconds: f32,
    /// Words 4 to 6: where it starts.
    pub start: Vec3,
}

impl KindState for Flight {}

/// The ROM content of the projectile.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProjectileData {
    /// `D_80801238_chbiggafoot`.
    pub explosion_sound: SoundScriptRef,
    /// `D_80801244_chbiggafoot`: the smoke it trails.
    pub smoke: ParticleScriptRef,
}

/// The projectile's entry for the registry.
pub fn entry<W: BiggafootWorld>() -> KindEntry<W> {
    KindEntry {
        data: PROJECTILE_DATA,
        info: info::<W>,
    }
}

/// The projectile's descriptor: the hooks of this module.
#[doc(alias = "chbiggafoot_entrypoint_1")]
pub fn info<W: BiggafootWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the projectile takes its size.
#[doc(alias = "func_80800D38_chbiggafoot")]
pub fn first_update<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).set_scale(SCALE);
}

/// A frame of the flight; at its end the projectile explodes and tells the thrower.
///
/// # Panics
///
/// If the projectile lands without a thrower.
#[doc(alias = "func_80800D5C_chbiggafoot")]
pub fn update<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let flight = *local::<W, Flight>(world, actor);
    let time = *world.frame_time();
    let this = world.actors_mut().get_mut(actor);
    let arrived = time.step_timer(&mut this.timer);
    let way = remap_clamped(this.timer, 0.0, flight.seconds, 1.0, 0.0);
    lerp(&mut this.position, &flight.start, &flight.target, way);
    let position = this.position;
    let state = AnimationIndex(this.territory.kind_state());
    emit_smoke(world, actor);
    if state == FLY && arrived {
        world.explode(actor, Some(&position), EXPLOSION);
        let sound = world.content().enemies.biggafoot.projectile.explosion_sound;
        world.play_one_shot(actor, Some(&position), sound);
        world.start_animation(actor, LANDED);
        let thrower = world.actors().get(actor).partner;
        let thrower = thrower.expect("biggafoot projectile: no thrower");
        send_to_marker(world, thrower, messages::PROJECTILE_LANDED, 0);
    }
}

/// The message hook; 1 for the explosion that reports, whose pieces it sets up.
///
/// # Panics
///
/// If the message of the explosion names no exploder.
#[doc(alias = "func_80800E2C_chbiggafoot")]
pub fn on_message<W: BiggafootWorld>(
    world: &mut W,
    _: ActorIndex,
    message: Message,
    _: i32,
) -> i32 {
    if message != Message::EXPLODED {
        return 0;
    }
    let Some(ReplyRef::Marker(exploder)) = world.replies().pointer() else {
        panic!("biggafoot projectile: the pieces come from no exploder");
    };
    let exploder = world.actors().of_marker(world.markers(), exploder);
    world.set_exploder_section(exploder, SECTION.0, SECTION.1);
    world.set_exploder_speed(exploder, PIECE_SPEED.0, PIECE_SPEED.1);
    1
}

/// A puff of smoke where the projectile is.
#[doc(alias = "func_80800E98_chbiggafoot")]
pub fn emit_smoke<W: BiggafootWorld>(world: &mut W, actor: ActorIndex) {
    let smoke = world.content().enemies.biggafoot.projectile.smoke;
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    world.create_from_script(&position, None, scale, 1, smoke);
}
