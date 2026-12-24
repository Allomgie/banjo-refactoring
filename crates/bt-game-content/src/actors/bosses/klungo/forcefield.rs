//! The bubble [Klungo](super) raises around himself (`overlays/ch/klungo/forcefield.c`): a sprite
//! that faces the camera and spins either way, pulses, hums and lights its surroundings as strongly
//! as it is faded in. When the phase of the potion is over it fades out with its light.
//!
//! | Original | Rust |
//! |---|---|
//! | `chklungoforcefield_entrypoint_0` | [`entry`] |
//! | `func_8080000C_chklungoforcefield` | [`first_update`] |
//! | `func_808000F0_chklungoforcefield` | [`update`] |
//! | `func_808001D4_chklungoforcefield` | [`on_remove`] |
//! | `func_80800228_chklungoforcefield` | [`on_message`] |
//! | `func_80800288_chklungoforcefield` | [`draw`] |
//!
//! - **The spawn hook** of the descriptor is the framework's own (`func_80107C2C`); the kind sets
//!   the others.
//! - **\[D\]** `func_80800228` hands the light fader the actor as a fourth argument, which it does
//!   not read.

use super::messages::PHASE_OVER;
use super::shared::{KlungoPartsWorld, light_or_none};
use crate::actor_ids::KLUNGO_FORCEFIELD;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local_mut};
use bt_core::math::color::IntRgb;
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::scalar::{remap_clamped, remap_cosine_eased};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::{DrawHook, set_target_classes};
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::HandlersRef;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::model_draw::draw_offset_of;
use bt_game_core::world::scene::DrawLayerMask;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::sprite::frame_animator::AnimationKey;

#[cfg(test)]
mod tests;

/// The descriptor of the forcefield (`D_80800400_chklungoforcefield`).
pub const DESCRIPTOR: KindDataRef = kind_data(318, 0x8080_0400);

/// Degrees in a second, either way.
const SPIN_SPEEDS: (f32, f32) = (30.0, 45.0);
/// The pulse: the frames of the animator and the seconds of a round.
const PULSE_FRAMES: i32 = 255;
const PULSE_SECONDS: f32 = 1.0;
/// The share of the alpha at the pulse's first and last frame.
const PULSE_SHARES: [f32; 2] = [0.6, 1.0];
const TARGET_CLASSES: DrawLayerMask = DrawLayerMask(0x40);
/// The hum's volume and the light's inner radius, of an invisible bubble and of one that is fully
/// there; the outer radius is twice the inner.
const HUM_VOLUMES: [f32; 2] = [8000.0, 32767.0];
const LIGHT_RADII: [f32; 2] = [300.0, 800.0];
const LIGHT_FADE: (f32, i32) = (2.4, 2);

/// The ROM content of the forcefield.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ForcefieldData {
    /// `D_80800448_chklungoforcefield`: the curve of the pulse.
    pub pulse: [AnimationKey; 3],
    /// `D_80800460_chklungoforcefield`: the light's colour.
    pub light_colour: IntRgb,
    /// `D_8080046C_chklungoforcefield`: the hum.
    pub hum: SoundDesc,
}

/// The local block (R-local).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ForcefieldLocal {
    /// +0x18: the light, while the bubble has it.
    pub light: Option<LightId>,
    /// +0x1C: the angle the sprite has spun, in degrees.
    pub spin: f32,
    /// +0x20: the degrees it spins in a second.
    pub spin_speed: f32,
    /// +0x24: the animator of the pulse.
    pub animator: Option<u8>,
}

impl KindState for ForcefieldLocal {}

/// The first update: chooses the spin, takes the light and the animator, and fades in.
#[doc(alias = "func_8080000C_chklungoforcefield")]
pub fn first_update<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    let direction = if world.chance(0.5) { 1.0 } else { -1.0 };
    let (slowest, fastest) = SPIN_SPEEDS;
    let spin_speed = world.next_float_in(slowest, fastest) * direction;
    let ForcefieldData {
        pulse,
        light_colour,
        ..
    } = world.content().bosses.klungo_parts.forcefield;
    let light = world.allocate_light();
    let position = world.actors().get(actor).position;
    world.set_light_position(light, &position);
    world.set_light_colour(light, &light_colour);
    let animator = world.create_animator(0);
    let this = local_mut::<W, ForcefieldLocal>(world, actor);
    this.spin_speed = spin_speed;
    this.light = light_or_none(light.0);
    this.animator = (animator != 0).then_some(animator);
    world.set_animator_frame_count(animator, PULSE_FRAMES);
    world.set_animator_duration(animator, PULSE_SECONDS);
    world.set_animator_keys(animator, &pulse);
    world.actors_mut().get_mut(actor).start_fade_in();
    set_target_classes(world.framework_mut(), actor, TARGET_CLASSES);
}

/// A frame: the bubble spins; the hum and the light follow the alpha.
#[doc(alias = "func_808000F0_chklungoforcefield")]
pub fn update<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    let this = local_mut::<W, ForcefieldLocal>(world, actor);
    this.spin += this.spin_speed * delta;
    let light = this.light;
    let position = world.actors().get(actor).position;
    let hum = world.content().bosses.klungo_parts.forcefield.hum;
    world.update_loop_sound(actor, &position, true, hum);
    let alpha = f32::from(world.actors().get(actor).alpha());
    let by_alpha = |[low, high]: [f32; 2]| remap_cosine_eased(alpha, 0.0, 255.0, low, high);
    let volume = truncate_to_i32(by_alpha(HUM_VOLUMES));
    world.set_loop_volume(actor, volume.cast_unsigned());
    if let Some(light) = light {
        let radius = by_alpha(LIGHT_RADII);
        world.set_light_radii_pair(light, radius, 2.0 * radius);
    }
}

/// The removal: the light and the animator that are still the bubble's are freed.
#[doc(alias = "func_808001D4_chklungoforcefield")]
pub fn on_remove<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    if let Some(light) = local_mut::<W, ForcefieldLocal>(world, actor).light.take() {
        world.free_light(light);
    }
    let animator = local_mut::<W, ForcefieldLocal>(world, actor)
        .animator
        .take();
    if let Some(animator) = animator {
        world.destroy_animator(animator);
    }
}

/// Answers the end of the potion's phase: the bubble fades out with its light.
#[doc(alias = "func_80800228_chklungoforcefield")]
pub fn on_message<W: KlungoPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != PHASE_OVER {
        return 0;
    }
    if let Some(light) = local_mut::<W, ForcefieldLocal>(world, actor).light {
        let (duration, flags) = LIGHT_FADE;
        let left = world.fade_out_light(light, duration, flags);
        local_mut::<W, ForcefieldLocal>(world, actor).light = light_or_none(left);
    }
    let this = world.actors_mut().get_mut(actor);
    this.start_fade_out_and_delete();
    1
}

/// Draws the bubble towards the camera, spun, with the pulse's share of its alpha.
///
/// # Panics
///
/// If the bubble has no marker.
#[doc(alias = "func_80800288_chklungoforcefield")]
pub fn draw<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let alpha = world.actors().get(actor).alpha;
    let ForcefieldLocal { spin, animator, .. } = *local_mut::<W, ForcefieldLocal>(world, actor);
    // An animator's id is 0 for none, and the original asks for that one's frame too.
    let frame = world.animator_frame(animator.unwrap_or(0));
    let [least, most] = PULSE_SHARES;
    let share = remap_clamped(frame as f32, 0.0, PULSE_FRAMES as f32, least, most);
    let mut rotation = world.camera_rotation();
    world.set_draw_distance_of(actor);
    rotation.z += spin;
    let pulsing = truncate_to_u32(f32::from(alpha) * share);
    world.actors_mut().get_mut(actor).alpha = pulsing as u8;
    world.set_standard_pre_draw(actor);
    let offset = draw_offset_of(world.framework_mut(), actor);
    let marker = world.actors().get(actor).marker;
    world.prepare_model_override(marker.expect("the forcefield has a marker"));
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    world.draw_model(list, Some(&position), Some(&rotation), scale, offset, None);
    world.actors_mut().get_mut(actor).alpha = alpha;
}

/// The descriptor's hooks: those of this module and the path follower.
pub fn info<W: KlungoPartsWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: KLUNGO_FORCEFIELD,
        update: Some(update::<W> as ActorHook<W>),
        alternative_update: Some(W::follow_path),
        draw: Some(draw::<W> as DrawHook<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the forcefield: the descriptor and the hooks.
#[doc(alias = "chklungoforcefield_entrypoint_0")]
pub fn entry<W: KlungoPartsWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}
