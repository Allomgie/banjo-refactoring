//! `subsystems::effects::fire` (TUs `ch/fire/fx.c`, `ch/flamer.c` and `ch/statictor.c`, overlays `chfirefx`,
//! `chflamer` and `chstatictorch`; plan `4d/l5/fire.md`): the four kinds of fire.
//!
//! The **fire** ([`fire`]) draws a pool of up to `capacity` flame sprites around its actor, whose number ramps
//! up and down with the actor's state, spawns at most two a frame towards the camera, ages and lifts them,
//! keeps a flickering point light and plays a looping sound by distance. The **sound limiter** ([`limiter`])
//! lets only the nearest `max_audible` fires of a frame play. The **flamer** ([`flamer`]) burns on an actor
//! that was set on fire: flames on the victim's hit volumes, a light that follows it, an end when the victim
//! stops burning. The **static torch** ([`static_torch`]) is a model with a flame at its bone 5 and a loop
//! sound.
//!
//! - **\[E\] The world is narrow.** [`FireBlocks`] is the typed view of the actors' data blocks,
//!   [`FireServices`], `FlamerServices` and `TorchServices` have one method per original callee that the
//!   oracle replaces by a stub (the player, the camera, the lights, the sounds, the sprite batch, the messages,
//!   the spawn), and [`FireBounds`], `FlamerBounds` and `TorchBounds` join them with the framework's
//!   traits. The vector arithmetic, the random streams, the frame time and the tracked-actor links run for
//!   real. Wave 4d's coordinator decided (2026-12-05) that the entry points wave 5 calls are free functions
//!   of the kinds' modules, not methods of `EffectsWorld`: [`flamer::set_on_fire`], [`fire::init_fire`],
//!   [`fire::update_fire`], [`fire::draw_fire`], [`fire::fire_on_message`] and
//!   [`fire::set_fire_sound_range`].
//! - **\[D\] The hooks are `pub`** so that the oracle's adapters reach them.
//! - **The flames of the fire and of the flamer are one record** ([`FireFlame`], 0x14 bytes in the original) and
//!   share one ageing helper ([`age_flames`], plan F16, O7): the two blocks of the original differ only in the
//!   rise, the push and the bound, which are arguments.
//! - **State.** The fire's block 0 is [`FireState`], the limiter's [`FireSoundLimiter`], the flamer's
//!   [`FlamerState`]; the torch's flame is the services' (`TorchServices`, the original's `suflamefx`
//!   calls), its point the actor's local data (`TorchServices::torch_point`).
//! - **Deferred, dropped:** nothing.
//!
//! # Equivalence decisions
//!
//! - **The flames' count** is the length of the flames' vector (the original keeps a halfword beside the
//!   pool): [`FireState::capacity`] is the pool's size, the vector never grows beyond [`FireState::limit`] or
//!   the capacity.
//! - **The sixteen links** of the limiter are an array ([`FireSoundLimiter::links`]); a seventeenth fire in a
//!   frame panics with [`LIMITER_FULL`] where the original writes past them into its own count (a glitch
//!   candidate, DEVIATIONS row; at most ten fires lie on the limiter's map).
//! - **The lights** are kept as the `int` the original stores ([`FireState::light`], [`FlamerState::light`]):
//!   0 is none.

#[allow(clippy::module_inception)]
pub mod fire;
pub mod flamer;
pub mod limiter;
pub mod static_torch;

#[cfg(test)]
mod test_world;
#[cfg(test)]
mod tests;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kit::link::TrackedActor;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, ShortVec3, Vec3};
use bt_core::time::FrameTime;
use bt_render::gfx::display_list::DisplayList;

/// The message that makes a kind find the actors it keeps links to again (the original's 0x95).
pub const RELOAD: Message = Message(0x95);
/// The message that tells an actor it burns (`0x2B`: 1) or no longer burns (0).
pub const BURNING: Message = Message(0x2B);
/// The message that tells the source of a fire that it set another actor alight (`0x92`).
pub const IGNITED_BY: Message = Message(0x92);

/// The message of a panic where the original writes beside the limiter's links (a glitch candidate).
pub const LIMITER_FULL: &str = "fire sound limiter holds 16 fires";

/// How many fires the limiter registers in one frame.
pub const LIMITER_LINKS: usize = 16;

/// The frame at which a flame is gone (the integer part of its frame reaches 9).
const LAST_FRAME: i32 = 9;
/// The speed at which a flame's frame advances, per second.
const FRAME_RATE: f32 = 15.0;

/// A flame of the fire or of the flamer (0x14 bytes in the original): the sprite's frame, the rise speed,
/// the flip, the point relative to the actor and the size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FireFlame {
    /// The sprite's frame (+0x00).
    pub frame: f32,
    /// The rise speed (+0x04).
    pub rise_speed: i16,
    /// Whether the sprite is mirrored (+0x06; the chance's answer).
    pub flip: i16,
    /// The point relative to the actor (+0x08).
    pub point: ShortVec3,
    /// The size factor (+0x10).
    pub size: f32,
}

/// The bits of a fire's flags (T1a).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FireFlags(pub u16);

impl FireFlags {
    /// The fire keeps a point light.
    pub const LIGHT: u16 = 1;
    /// The fire scalds a player in the water (the steam burst).
    pub const SCALDS: u16 = 4;
    /// The fire spawns slowly when its size is at most 70.
    pub const SLOW_WHEN_SMALL: u16 = 8;
    /// The fire spawns slowly.
    pub const SLOW: u16 = 0x10;
    /// The light is of the kind 9 (otherwise 11).
    pub const LIGHT_KIND_9: u16 = 0x20;

    /// Whether the bits of `mask` are all set.
    #[must_use]
    pub fn has(self, mask: u16) -> bool {
        self.0 & mask != 0
    }
}

/// T1. The fire's data block 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FireState {
    /// The slots the count gave up in the last ageing, with the flame each still holds (the flame that moved into a
    /// hole, or the one that was removed from the last slot, with its frame already advanced): the original leaves
    /// them in its memory behind the count (nothing reads them; the oracle compares the bytes).
    pub retired: Vec<(usize, FireFlame)>,
    /// The light the fire keeps (+0x00): the `int` the light fader answers; 0 for none.
    pub light: i32,
    /// The scale (+0x04).
    pub scale: f32,
    /// The flames (+0x20): their number is the original's count.
    pub flames: Vec<FireFlame>,
    /// How many flames the pool holds (+0x0C).
    pub capacity: i16,
    /// How many flames the fire may show now (+0x0A).
    pub limit: i16,
    /// Whether the fire spawns one flame batch per 0.06 seconds (+0x0E, tested against 1).
    pub slow_spawn: bool,
    /// The flags (+0x10).
    pub flags: FireFlags,
    /// The size (+0x12).
    pub size: i16,
    /// The distance within which the loop sound is full (+0x14).
    pub sound_near: u16,
    /// The distance beyond which the loop sound stops (+0x16).
    pub sound_far: u16,
    /// The sound limiter the fire registers with (+0x18).
    pub limiter: TrackedActor,
}

/// T2. The sound limiter's data block 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FireSoundLimiter {
    /// The fires registered in this frame (+0x08).
    pub links: [TrackedActor; LIMITER_LINKS],
    /// How many fires are registered (+0x04).
    pub count: i32,
    /// How many of them may play (+0x00).
    pub max_audible: i32,
}

/// T3. The flamer's data block 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlamerState {
    /// The slots the count gave up in the last ageing, with what they still hold (see [`FireState::retired`]).
    pub retired: Vec<(usize, FireFlame)>,
    /// The light (+0x00): the `int` the light fader answers; 0 for none.
    pub light: i32,
    /// The radius of the victim's sphere, times 0.75 (+0x04).
    pub radius: i16,
    /// The centre of the light (+0x08).
    pub centre: Vec3,
    /// Whether the light was placed (+0x14).
    pub placed: bool,
    /// The flames (+0x1C): at most [`FLAMER_FLAMES`]; their number is the original's count.
    pub flames: Vec<FireFlame>,
    /// How many flames the flamer wants (+0x18).
    pub timer: i16,
    /// The volume's cursor (+0x1AC).
    pub cursor: i32,
    /// The radius of the victim (+0x1B0).
    pub victim_radius: f32,
    /// The victim (+0x1B4).
    pub victim: TrackedActor,
}

/// How many flames a flamer holds.
pub const FLAMER_FLAMES: usize = 20;

/// The typed view of the kinds' data blocks (`func_80100094`, `func_80100074`).
pub trait FireBlocks {
    /// `func_80100074(actor, 0, capacity * 0x14 + 0x20)`: gives a fire its block 0 with room for `capacity`
    /// flames; the fields the original does not set keep what the block held.
    fn allocate_fire_state(&mut self, actor: ActorIndex, capacity: usize);
    /// `func_80100094(actor, 0)` of a fire: its state.
    fn fire_state(&mut self, actor: ActorIndex) -> &mut FireState;
    /// `func_80100094(actor, 0)` of a sound limiter: its state.
    fn limiter_state(&mut self, actor: ActorIndex) -> &mut FireSoundLimiter;
    /// `func_80100094(actor, 0)` of a flamer: its state.
    fn flamer_state(&mut self, actor: ActorIndex) -> &mut FlamerState;
}

/// What the fire and the limiter ask of the rest of the game, one method per original callee that the oracle
/// replaces by a stub (R-reach).
pub trait FireServices {
    /// `_subaddiefind_entrypoint_2`: the marker of the first live actor of an id (the same original as the
    /// kit's `first_of_id`).
    fn first_actor_of_id(&mut self, id: i32) -> Option<MarkerId>;
    /// `func_800DC128`, `func_800DC178` and `func_800DC298`: the random streams.
    fn rng_mut(&mut self) -> &mut Rng;
    /// `func_800D8FF8` and `func_800D9078`: the frame's time.
    fn frame_time(&self) -> &FrameTime;
    /// `func_800EA05C`: the id of the map.
    fn current_map(&mut self) -> i32;
    /// `func_800DA298`: a progress value.
    fn progress_value(&mut self, index: i32) -> i32;
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> i32;
    /// `func_800F6438`: a player query of the scald test (the player is in the pool).
    fn player_in_pool(&mut self, player: i32) -> bool;
    /// `func_800F6AA4`: a player query of the scald test (negated by the caller).
    fn player_under_water(&mut self, player: i32) -> bool;
    /// `func_800F6478`: a player query of the scald test.
    fn player_wading(&mut self, player: i32) -> bool;
    /// `func_8010CEF8`: whether the player is near an actor within a distance.
    fn player_near_actor(&mut self, actor: ActorIndex, distance: i32) -> bool;
    /// `func_800F7B9C`: a state query of a player.
    fn player_state_query(&mut self, player: i32, query: i32) -> i32;
    /// `_chhotwaterpoolbits_entrypoint_5`: the steam burst of a hot pool.
    fn steam_burst(&mut self, actor: ActorIndex, scale: f32);
    /// `func_800E3980`: where the camera is.
    fn camera_position(&mut self) -> Vec3;
    /// `func_8010D640`: where the listener is.
    fn listener_position(&mut self) -> Vec3;
    /// `func_8010D254`: where the main player is.
    fn main_player_position(&mut self) -> Vec3;
    /// `func_800E3E8C(actor->position, radius)`: whether a sphere at the actor's position may be visible.
    fn actor_sphere_visible(&mut self, actor: ActorIndex, radius: f32) -> bool;
    /// `func_8010CAC0(actor->position, distance)`: whether the player is within a distance of the actor's
    /// position.
    fn player_near_point(&mut self, actor: ActorIndex, distance: i32) -> bool;
    /// `_subaddiezone_entrypoint_1`: whether the environment zone of an actor lets it show.
    fn zone_shows(&mut self, actor: ActorIndex) -> bool;
    /// `func_800C8A98`: takes a point light; its id.
    fn allocate_light(&mut self) -> i32;
    /// `func_800C8F64`: sets the kind of a light.
    fn set_light_kind(&mut self, light: i32, kind: i32);
    /// `func_800C8E54`: sets the two radii of a light.
    fn set_light_radii(&mut self, light: i32, inner: f32, outer: f32);
    /// `func_800C8CB8`: moves a light.
    fn set_light_position(&mut self, light: i32, position: &Vec3);
    /// `func_800C8E84`: colours a light.
    fn set_light_colour(&mut self, light: i32, colour: &bt_core::math::color::IntRgb);
    /// `_chlightfader_entrypoint_1`: fades a light out; the answer the original stores.
    fn fade_out_light(&mut self, light: i32, duration: f32, flags: i32) -> i32;
    /// `func_800C4350(source, actor->position, table)`: starts (with a table of sounds) or moves (without) the
    /// actor's loop sound; its source.
    fn loop_sound_at(&mut self, actor: ActorIndex, source: u8, sounds: bool) -> u8;
    /// `func_800C3584`: sets the range of a source.
    fn set_source_range(&mut self, source: u8, near: f32, far: f32);
    /// `func_800C3BDC`: plays a source.
    fn play_source(&mut self, source: u8);
    /// `_subaddieaudioloop_entrypoint_2`: stops the loop sound of an actor.
    fn stop_loop_sound(&mut self, actor: ActorIndex);
    /// `func_80103110`: sets or clears the update bit of an actor.
    fn set_update_bit(&mut self, actor: ActorIndex, on: bool);
    /// `func_800D674C`: the sprite of an id; the handle the original keeps.
    fn sprite(&mut self, id: i32) -> i32;
    /// `func_800E2588`: sets the sprite renderer's combine mode.
    fn set_combine_mode(&mut self, mode: i32);
    /// `func_800E2594`: opens a batch of a sprite.
    fn begin_batch(&mut self, gfx: &mut DisplayList, sprite: i32);
    /// `func_800E24D8`: sets the batch's culling.
    fn set_batch_culling(&mut self, mode: i32);
    /// `func_800E2720`: draws a billboard of the batch.
    fn draw_billboard(
        &mut self,
        gfx: &mut DisplayList,
        frame: i32,
        flip: i16,
        position: &Vec3,
        scale: &Vec3,
        alpha: i32,
    );
    /// `func_800E2A14`: closes the batch.
    fn end_batch(&mut self, gfx: &mut DisplayList);
    /// `D_808012A8_chfirefx` (ROM content, a place in the overlay's data): the colour of the fire's light.
    fn fire_light_colour(&self) -> bt_core::math::color::IntRgb;
}

/// What the fire kinds' functions need of the world.
pub trait FireBounds: ActorWorld + DeferredWorld + FireBlocks + FireServices {}

impl<W> FireBounds for W where W: ActorWorld + DeferredWorld + FireBlocks + FireServices {}

/// The marker of an actor of the framework; every actor has one.
pub(crate) fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("fire: the actor has no marker")
}

/// A word stored into a halfword (the original's store keeps the low sixteen bits).
pub(crate) const fn halfword(value: i32) -> i16 {
    value as i16
}

/// A word stored into an unsigned halfword (the low sixteen bits).
pub(crate) const fn unsigned_halfword(value: u32) -> u16 {
    value as u16
}

/// C6, plan F16: ages the flames of a fire or a flamer (one frame): the frame advances by `15 * delta`; a
/// flame whose frame reaches 9 is removed (the last takes its place and is looked at next); the others
/// rise (the rise speed grows by `rise`, the point's height by `delta` times it), and a flame beyond the
/// bound (squared, flat) from the actor is pushed back towards it by `push`. The answer is what the original's
/// memory keeps in the slots the count gives up: for every removal the place of the last flame and the flame there
/// ([`FireState::retired`]).
#[must_use]
pub fn age_flames(
    flames: &mut Vec<FireFlame>,
    centre: &Vec3,
    delta: f32,
    rise: f32,
    push: f32,
    bound_squared: f32,
) -> Vec<(usize, FireFlame)> {
    let mut retired = Vec::new();
    let mut index = 0;
    while index < flames.len() {
        let flame = &mut flames[index];
        flame.frame += delta * FRAME_RATE;
        if truncate_to_i32(flame.frame) >= LAST_FRAME {
            let last = flames.len() - 1;
            retired.push((last, flames[last]));
            flames.swap_remove(index);
            continue;
        }
        flame.rise_speed = halfword(truncate_to_i32(f32::from(flame.rise_speed) + rise));
        flame.point.y = halfword(truncate_to_i32(
            f32::from(flame.point.y) + delta * f32::from(flame.rise_speed),
        ));
        let mut point = Vec3::default();
        vec3::short_to_float(&mut point, &flame.point);
        vec3::add_assign(&mut point, centre);
        if bound_squared < vec3::distance_squared_xz(&point, centre) {
            let mut back = Vec3::default();
            vec3::subtract(&mut back, centre, &point);
            back.y = 0.0;
            vec3::set_length(&mut back, push);
            flame.point.x = halfword(truncate_to_i32(f32::from(flame.point.x) + back.x));
            flame.point.z = halfword(truncate_to_i32(f32::from(flame.point.z) + back.z));
        }
        index += 1;
    }
    retired
}
