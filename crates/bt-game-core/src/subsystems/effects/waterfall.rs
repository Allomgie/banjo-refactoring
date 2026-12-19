//! `subsystems::effects::waterfall` (TU `overlays/ch/waterfall/fx.c`, overlay `chwaterfallfx`; plan
//! `4d/l5/ambient_kinds.md`, F34 to F38): the waterfall effect (actor 0x1BB), a placed actor that builds a
//! line segment along its yaw and, while the camera is near and the actor is in view, spawns falling
//! water along it, as fast as its length asks, with a looping water sound.
//!
//! | Original | Item |
//! |---|---|
//! | `chwaterfallfx_entrypoint_0`, `D_80800410_chwaterfallfx` | [`waterfall_entry`] |
//! | `func_8080000C_chwaterfallfx` | [`place_waterfall`] |
//! | `func_80800148_chwaterfallfx` | [`update_waterfall`] |
//! | `func_808001E4_chwaterfallfx` | [`waterfall_on_message`] |
//! | `func_808001F8_chwaterfallfx` | [`spawn_waterfall_drops`] |
//!
//! - **\[D\]** The descriptor's data is initialised data of the build; [`waterfall_entry`] sets the actor id
//!   and the update, first update and message hooks. The kind's alternative update is the generic one
//!   (`func_80102EC0`).
//! - **\[D\]** `func_808001F8_chwaterfallfx` is K&R. The hooks are `pub` so that the oracle's adapters
//!   reach them.
//! - **\[D\]** (Q-4dL5-18) The plan expected the original to pass the cull radius to the sphere test as
//!   its bit pattern converted to a number. The oracle shows otherwise: the compiled call hands the
//!   stored word to the callee unchanged, so the callee reads the stored float (the 0.6 of the
//!   segment's length) as the radius. The port passes the radius as it is; there is no glitch to
//!   reproduce.
//! - **\[D\]** The drop counter lives in the field the actor keeps as `target_yaw` (+0x54) as an integer in
//!   a float field: it is stored as bits.

use super::ambient_kit::{
    AmbientBounds, AmbientCue, AmbientScript, local_float, local_vec3, local_word, set_local_vec3,
    set_local_word,
};
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::flags::LifecycleFlags;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::lerp;
use bt_core::math::vec2::{Vec2, set_direction_from_angle, set_perpendicular};
use bt_core::math::vec3::{
    Vec3, add, add_assign_xz_direction, distance, distance_squared, scale_assign, subtract,
    xz_to_vec3,
};

/// The waterfall's actor id.
pub const WATERFALL: ActorId = ActorId(0x1BB);
/// The cull radius per unit of length.
const CULL_PER_LENGTH: f32 = 0.6;
/// The length that one extra drop is made for.
const LENGTH_PER_DROP: f32 = 25.0;
/// The drops every waterfall has.
const BASE_DROPS: f32 = 8.0;
/// The rate (per second) per drop of the segment.
const RATE_PER_DROP: f32 = 1.5;
/// The loop sound's range.
const LOOP_RANGE: i32 = 0xC80;
/// The loop sound's volume when it starts.
const LOOP_VOLUME: i32 = 0x2AF8;
/// The squared distance of the camera within which the drops spawn.
const NEAR_SQUARED: f32 = 25_000_000.0;
/// The shared emitter of the drops.
const DROP_SLOT: i32 = 0x23;
/// How far back along the yaw the drops' target is.
const TARGET_BACK: f32 = -100.0;
/// How far up the drops' target is.
const TARGET_UP: f32 = 100.0;
/// The scale of a drop's script against the actor's.
const DROP_SCALE: f32 = 1.15;
/// The local word of the drop count (+0x24).
const COUNT_WORD: usize = 3;
/// The local word of the segment's second end (+0x28).
const END_A_WORD: usize = 4;
/// The local word of the cull radius (+0x34).
const CULL_WORD: usize = 7;
/// The message every message gets the answer 0 to.
const NO_ANSWER: i32 = 0;

/// T7. The waterfall's local block (+0x18 to +0x37): the segment and its numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterfallLocal {
    /// The segment's first end (+0x18): the position less the direction.
    pub end_b: Vec3,
    /// The number of drops the segment holds (+0x24).
    pub drop_count: i32,
    /// The segment's second end (+0x28): the position plus the direction.
    pub end_a: Vec3,
    /// The radius of the cull sphere (+0x34).
    pub cull_radius: f32,
}

impl WaterfallLocal {
    /// The block as the actor's local bytes hold it.
    pub fn read(actor: &Actor) -> WaterfallLocal {
        WaterfallLocal {
            end_b: local_vec3(actor, 0),
            drop_count: local_word(actor, COUNT_WORD) as i32,
            end_a: local_vec3(actor, END_A_WORD),
            cull_radius: f32::from_bits(local_word(actor, CULL_WORD)),
        }
    }

    /// Stores the block into the actor's local bytes.
    pub fn write(&self, actor: &mut Actor) {
        set_local_vec3(actor, 0, &self.end_b);
        set_local_word(actor, COUNT_WORD, self.drop_count as u32);
        set_local_vec3(actor, END_A_WORD, &self.end_a);
        set_local_word(actor, CULL_WORD, self.cull_radius.to_bits());
    }
}

impl LifecycleFlags {
    /// The waterfall's view of [`kind_latch`](Self::kind_latch) (lifecycle bit 20): no drops are
    /// spawned where it is set (D-W5-8).
    pub(super) fn without_drops(self) -> bool {
        self.kind_latch()
    }

    /// Sets or clears [`without_drops`](Self::without_drops); the other bits stay.
    pub(super) fn set_without_drops(&mut self, on: bool) {
        self.set_kind_latch(on);
    }

    /// The waterfall's view of [`kind_latch_2`](Self::kind_latch_2) (lifecycle bit 19): the loop
    /// sound's volume has been raised (D-W5-8).
    pub(super) fn loop_volume_raised(self) -> bool {
        self.kind_latch_2()
    }

    /// Sets or clears [`loop_volume_raised`](Self::loop_volume_raised); the other bits stay.
    pub(super) fn set_loop_volume_raised(&mut self, on: bool) {
        self.set_kind_latch_2(on);
    }
}

/// F34. The waterfall's descriptor.
#[doc(alias = "chwaterfallfx_entrypoint_0")]
pub fn waterfall_entry<W: AmbientBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: WATERFALL,
        update: Some(update_waterfall::<W>),
        first_update: Some(place_waterfall::<W>),
        on_message: Some(waterfall_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F35. The first update: the segment runs from the position along the yaw's direction (its
/// perpendicular in the plane) scaled by the instance number, both ways; the cull radius is 0.6 of its
/// length, the counter 0, the "no drops" latch is the territory word's bit 0 (which is cleared), the
/// drops' count a 25th of the length plus 8 (truncated), the timer 0 and the rate 1.5 per drop.
///
/// # Panics
///
/// If the yaw's angle or the drop count does not fit an `i32` (the console stops at the conversion).
#[doc(alias = "func_8080000C_chwaterfallfx")]
pub fn place_waterfall<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let mut sine_cosine = Vec2::default();
    set_direction_from_angle(&mut sine_cosine, this.rotation.y);
    let mut perpendicular = Vec2::default();
    set_perpendicular(&mut perpendicular, &sine_cosine);
    let mut direction = Vec3::ZERO;
    xz_to_vec3(&mut direction, &perpendicular);
    scale_assign(&mut direction, this.behaviour.instance_number() as f32);
    let mut local = WaterfallLocal::default();
    add(&mut local.end_a, &this.position, &direction);
    subtract(&mut local.end_b, &this.position, &direction);
    let length = distance(&local.end_a, &local.end_b);
    local.cull_radius = CULL_PER_LENGTH * length;
    this.target_yaw = f32::from_bits(0);
    this.lifecycle
        .set_without_drops(this.territory.sounds_are_positional());
    this.territory.set_sounds_are_positional(false);
    local.drop_count = truncate_to_i32(length / LENGTH_PER_DROP + BASE_DROPS);
    local.write(this);
    this.timer = 0.0;
    this.target_pitch = local.drop_count as f32 * RATE_PER_DROP;
}

/// F36. The update: the loop sound at the position; a sound that has a source gets its volume once
/// (the latch is lifecycle bit 19), none clears the latch; unless the "no drops" latch (bit 20) is set
/// the drops are spawned ([`spawn_waterfall_drops`]).
#[doc(alias = "func_80800148_chwaterfallfx")]
pub fn update_waterfall<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.update_loop_sound_in_range(
        actor,
        &position,
        true,
        LOOP_RANGE,
        AmbientCue::WaterfallLoop,
    );
    let this = world.actors().get(actor);
    match this.loop_sound {
        Some(source) => {
            if !this.lifecycle.loop_volume_raised() {
                world.set_source_volume(source, LOOP_VOLUME);
                world
                    .actors_mut()
                    .get_mut(actor)
                    .lifecycle
                    .set_loop_volume_raised(true);
            }
        }
        None => world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_loop_volume_raised(false),
    }
    if !world.actors().get(actor).lifecycle.without_drops() {
        spawn_waterfall_drops(world, actor);
    }
}

/// F37. The message hook: no message is answered.
#[doc(alias = "func_808001E4_chwaterfallfx")]
pub fn waterfall_on_message<W: AmbientBounds>(
    _world: &mut W,
    _actor: ActorIndex,
    _message: Message,
    _data: i32,
) -> i32 {
    NO_ANSWER
}

/// F38. Spawns the falling water while the camera is within 5000 and the actor is in view (the cull
/// radius: the stored float, see the module's \[D\] on it): the timer gains the rate times
/// the frame's time and each whole unit it holds is a drop, each at a random point of the segment with
/// a target 100 back along the yaw and 100 up; the counter goes round the drop count.
#[doc(alias = "func_808001F8_chwaterfallfx")]
pub fn spawn_waterfall_drops<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let camera = world.camera_position();
    let this = world.actors().get(actor);
    let (position, cull_radius) = (this.position, local_float(this, CULL_WORD));
    if distance_squared(&position, &camera) < NEAR_SQUARED
        && world.sphere_visible(&position, cull_radius)
    {
        let emitter = world.slot_emitter(DROP_SLOT);
        let delta = world.frame_delta();
        let this = world.actors_mut().get_mut(actor);
        this.timer += this.target_pitch * delta;
        let mut count = 0;
        while this.timer >= 1.0 {
            count += 1;
            this.timer -= 1.0;
        }
        for _ in 0..count {
            let t = world.random_float(0.0, 1.0);
            let this = world.actors().get(actor);
            let local = WaterfallLocal::read(this);
            let (yaw, scale) = (this.rotation.y, this.scale);
            let mut spawn = Vec3::ZERO;
            lerp(&mut spawn, &local.end_a, &local.end_b, t);
            let mut target = spawn;
            add_assign_xz_direction(&mut target, yaw, TARGET_BACK);
            target.y += TARGET_UP;
            world.run_script(
                Some(emitter),
                &spawn,
                Some(&target),
                scale * DROP_SCALE,
                AmbientScript::WaterfallDrop,
            );
            let this = world.actors_mut().get_mut(actor);
            let counter = (this.target_yaw.to_bits().cast_signed()).wrapping_add(1);
            let counter = if counter >= local.drop_count {
                0
            } else {
                counter
            };
            this.target_yaw = f32::from_bits(counter.cast_unsigned());
        }
    }
}
