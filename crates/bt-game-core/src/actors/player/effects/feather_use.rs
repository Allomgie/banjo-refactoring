//! The use of a feather (`overlays/ch/usefeather.c`, actors 0x26A and 0x26B; plan
//! `4c/g5/effect_actors.md`, F9 and F10).
//!
//! When the player spends a red or a gold feather (outside multiplayer) a small feather is spawned
//! beside the player at the next flush of the deferred calls: it falls and drifts, sparkles while
//! it is young and fades by its life.
//!
//! - **\[E\]** The feather's words (the local block's words 1 and 3) and its life (the actor's
//!   timer, +0x58) are the typed view [`FeatherMotion`] behind [`FeatherView`], which also hands
//!   out the sparkles' particle script (S2, `D_80800340_chusefeather`).
//! - **\[E\]** The framework calls are [`EffectActorWorld`]'s (`freeze`), the player's place is
//!   [`PlayerPlacement`]'s, the emitter's start is [`FeatherServices`]; the other emitter calls are
//!   the world's [`ParticleWorld`] and the push of the deferred call is [`DeferredWorld`]'s
//!   ([`use_feather`] pushes [`spawn_feather`] with the words \[player, actor id\] \[O5\]).
//! - **\[D\]** The update is `pub` (the oracle's adapters reach it). The draw hook of the
//!   descriptors (`_subaddiedraw25d_entrypoint_2`, wave 5's baddie draw) is not ported: the
//!   registration of `bt_game` sets it.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::world::{
    ActorWorld, DeferredWorld, EmitterSetting, EngineWorld, ParticleScriptRef, ParticleWorld,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::effects::freeze::{EffectActorWorld, PlayerPlacement};
use crate::session::SessionWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction};
use bt_render::particles::manager::EmitterId;

/// T5. The feather's motion: the local block's words 1 and 3 and the actor's timer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FeatherMotion {
    /// The fall speed (word 1; per frame, it grows more negative by 3.5 down to -100).
    pub fall_speed: f32,
    /// The drift along the yaw (word 3; per frame).
    pub drift_speed: f32,
    /// The life left, in seconds (+0x58).
    pub life: f32,
}

/// The id of the red feather.
pub const RED_FEATHER: ActorId = ActorId(0x26A);
/// The id of the gold feather.
pub const GOLD_FEATHER: ActorId = ActorId(0x26B);

/// The world's typed view of a feather's motion.
pub trait FeatherView {
    /// The feather's motion.
    fn feather_motion(&self, actor: ActorIndex) -> &FeatherMotion;
    /// The feather's motion, to change.
    fn feather_motion_mut(&mut self, actor: ActorIndex) -> &mut FeatherMotion;
    /// The sparkles' particle script (`D_80800340_chusefeather`, S2 `EffectsData::sparkle_script`).
    fn sparkle_script(&self) -> ParticleScriptRef;
}

/// What the feather asks of the particles beyond [`ParticleWorld`] (D-4b-5).
pub trait FeatherServices {
    /// `func_800BABA0` (`bt_render::particles::emitter::EmitterSettings::start_for`). Makes the
    /// emitter emit for a time.
    fn start_emitter_for(&mut self, emitter: EmitterId, seconds: f32);
}

/// What the feather functions need of the world (plan §4, the stand-in `FeatherBounds`).
pub trait FeatherBounds:
    ActorWorld
    + EngineWorld
    + SessionWorld
    + DeferredWorld
    + ParticleWorld
    + FeatherView
    + EffectActorWorld
    + PlayerPlacement
    + FeatherServices
{
}

impl<W> FeatherBounds for W where
    W: ActorWorld
        + EngineWorld
        + SessionWorld
        + DeferredWorld
        + ParticleWorld
        + FeatherView
        + EffectActorWorld
        + PlayerPlacement
        + FeatherServices
{
}

/// The life above which the feather sparkles.
const SPARKLE_LIFE: f32 = 0.5;
/// The speed the fall stops getting faster at.
const TERMINAL_FALL: f32 = -100.0;
/// How much faster the fall gets each frame.
const GRAVITY: f32 = 3.5;
/// The height below which the feather no longer falls.
const FLOOR: f32 = -16000.0;
/// The particle asset of the red feather's sparkles; the gold feather's is the one before.
const RED_SPARKLE: u16 = 0x9E4;
/// The particle asset of the gold feather's sparkles.
const GOLD_SPARKLE: u16 = 0x9E2;
/// The time an emitter of the sparkles emits.
const SPARKLE_TIME: f32 = 0.25;

/// The red feather's descriptor (`chusefeather_entrypoint_2`, `D_80800364_chusefeather`): its
/// update. The rest of the descriptor is initialised data of the build (`bt_game`'s registration).
#[doc(alias = "chusefeather_entrypoint_2")]
pub fn red_feather_info<W: FeatherBounds>() -> ActorInfo<W> {
    ActorInfo {
        marker_kind: 0x158,
        actor_id: RED_FEATHER,
        model: 0x9BE,
        initial_state: 1,
        update: Some(update::<W>),
        ..ActorInfo::default()
    }
}

/// The gold feather's descriptor (`chusefeather_entrypoint_3`, `D_808003AC_chusefeather`): as the
/// red one's, with the gold feather's id and model.
#[doc(alias = "chusefeather_entrypoint_3")]
pub fn gold_feather_info<W: FeatherBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: GOLD_FEATHER,
        model: 0x9BF,
        ..red_feather_info()
    }
}

/// The feather's update (`func_80800000_chusefeather`): it drifts along its yaw, falls, sparkles
/// while its life is above half a second, loses life and fades by it; it is removed when the life is
/// below 0 or the alpha reaches 0.
#[doc(alias = "func_80800000_chusefeather")]
pub fn update<W: FeatherBounds>(world: &mut W, actor: ActorIndex) {
    let drift = world.feather_motion(actor).drift_speed;
    let this = world.actors_mut().get_mut(actor);
    add_assign_xz_direction(&mut this.position, this.rotation.y, drift);
    let motion = world.feather_motion_mut(actor);
    if motion.fall_speed > TERMINAL_FALL {
        motion.fall_speed -= GRAVITY;
    }
    let fall = motion.fall_speed;
    let this = world.actors_mut().get_mut(actor);
    if this.position.y > FLOOR {
        this.position.y += fall;
    }
    if world.feather_motion(actor).life > SPARKLE_LIFE {
        let position = world.actors().get(actor).position;
        let sparkle_id = world.actors().get(actor).ids.actor_id();
        let mut spark = Vec3::ZERO;
        for (axis, offset) in [(0, 25.0), (1, 0.0), (2, 25.0)] {
            let jitter = world.rng_mut().next_unit() * 2.0 * 25.0;
            let value = [position.x, position.y, position.z][axis] + jitter - offset;
            match axis {
                0 => spark.x = value,
                1 => spark.y = value,
                _ => spark.z = value,
            }
        }
        let script = world.sparkle_script();
        let emitter = world.run_particle_script(EmitterId(0), Some(&spark), None, 1.0, script);
        world.set_emitter_asset(
            emitter,
            if sparkle_id == RED_FEATHER {
                RED_SPARKLE
            } else {
                GOLD_SPARKLE
            },
        );
        world.configure_emitter(emitter, EmitterSetting::Origin(spark));
        world.start_emitter_for(emitter, SPARKLE_TIME);
    }
    let delta = world.frame_time().delta();
    let life = {
        let motion = world.feather_motion_mut(actor);
        motion.life -= delta;
        motion.life
    };
    if life < 0.0 {
        world.framework_mut().mark_for_deletion(actor);
    } else {
        let alpha = truncate_to_i32(remap_clamped(life, 0.0, 0.3, 0.0, 255.0));
        world.fade_actor(actor, alpha);
        if alpha == 0 {
            world.framework_mut().mark_for_deletion(actor);
        }
    }
}

/// Spawns a feather beside a player (`chusefeather_entrypoint_0`; the deferred call, the words are
/// \[player, actor id\] \[O5\]): at the player, turned to the yaw plus 30 or -30 degrees (by one
/// draw of the generator, above 0.5 is +30), small, falling from a height of 48 with a drift of 22
/// and a life of 1.2 seconds.
///
/// # Panics
///
/// If the call carries fewer than two words or the spawn fails (the original reads through NULL).
#[doc(alias = "chusefeather_entrypoint_0")]
pub fn spawn_feather<W: FeatherBounds>(world: &mut W, words: &[u32]) {
    let (player, actor_id) = (words[0], words[1]);
    let slot = PlayerSlot(player as i32);
    let position = world.player_position(slot);
    let yaw = world.player_yaw(slot);
    let side: i32 = if world.rng_mut().next_unit() > 0.5 {
        30
    } else {
        -30
    };
    let actor = world
        .spawn_actor(
            ActorId(actor_id as u16),
            &position,
            truncate_to_i32(side as f32 + yaw),
        )
        .expect("the feather is spawned");
    world.actors_mut().get_mut(actor).set_scale(0.45);
    let motion = world.feather_motion_mut(actor);
    motion.drift_speed = 22.0;
    motion.fall_speed = 48.0;
    motion.life = 1.2;
}

/// Spends a feather (`chusefeather_entrypoint_1`): outside multiplayer, queues the spawn of the
/// red (kind 0) or the gold feather for the next flush of the deferred calls.
#[doc(alias = "chusefeather_entrypoint_1")]
pub fn use_feather<W: FeatherBounds>(world: &mut W, player: u32, kind: i32) {
    if !world.in_multiplayer() {
        let actor_id = if kind == 0 { RED_FEATHER } else { GOLD_FEATHER };
        let hook: DeferredHook<W> = spawn_feather::<W>;
        world
            .deferred_mut()
            .push(hook, &[player, u32::from(actor_id.0)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feather_ids_are_adjacent() {
        assert_eq!(RED_FEATHER, ActorId(0x26A));
        assert_eq!(GOLD_FEATHER, ActorId(0x26B));
        assert_eq!(FeatherMotion::default().life, 0.0);
    }
}
