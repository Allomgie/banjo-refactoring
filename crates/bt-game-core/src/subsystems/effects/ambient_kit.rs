//! `subsystems::effects::ambient_kit` (wave 4d, unit l5/ambient_kinds, plan `4d/l5/ambient_kinds.md`): the
//! narrow traits of the eight ambient kinds ([`ambient_sounder`](super::ambient_sounder),
//! [`appear_fx`](super::appear_fx), [`floor_bubbles`](super::floor_bubbles),
//! [`floor_smoke`](super::floor_smoke), [`rain_ripples`](super::rain_ripples),
//! [`water_drips`](super::water_drips), [`waterfall`](super::waterfall), [`weather`](super::weather)).
//!
//! - **\[E\] The world is narrow**, as the exploders' ([`exploder`](super::exploder)): [`AmbientBlocks`]
//!   is the typed view of the actors' data blocks, [`AmbientServices`] has one method per original callee
//!   that the oracle replaces by a stub (the random draws, the emitters, the sounds, the probes, the
//!   territory, the camera, the weather), each named by its original in the method's doc. The vector
//!   arithmetic, the angle functions and the timers run for real.
//! - **\[E\] The ROM content** the kinds name (the particle scripts, the sound rows) is named by symbol:
//!   [`AmbientScript`] and [`AmbientCue`] are the places in the overlays' data (O14); the world resolves
//!   them.
//! - **\[D\]** The drips' landing callbacks ([`LandingHook`]) take the world, as the group's plan wants
//!   (`BounceHook<W>`, Q-4dL5-1); that type is the water presets' unit's and not on main, so this module
//!   declares its own alias under its own name.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::world::ActorWorld;
use crate::world::spatial::ZoneVolume;
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// A landing callback of an emitter (`func_800BA544`): the world and the particle's position. The
/// water presets' `BounceHook<W>` under a name of this unit.
pub type LandingHook<W> = fn(&mut W, &Vec3);

/// A particle script of an ambient kind (ROM content of its overlay, named by symbol; O14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbientScript {
    /// `D_80800270_chfloorbubbles`.
    FloorBubbles,
    /// `D_80800318_chhotfloorsmoke`.
    FloorSmoke,
    /// `D_80800350_chhotfloorsmoke`.
    FloorSmokeArena,
    /// `D_808002D8_chrainripples`.
    RainRipple,
    /// `D_80800698_chdrips`.
    DripRelease,
    /// `D_80800658_chdrips`.
    DripSplash,
    /// `D_80800478_chwaterfallfx`.
    WaterfallDrop,
}

/// A sound row of an ambient kind (ROM content of its overlay, named by symbol; O14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbientCue {
    /// `D_808000A0_chsounder`.
    SounderLow,
    /// `D_808000AC_chsounder`.
    SounderHigh,
    /// `D_80800388_chhotfloorsmoke`.
    FloorSmokeHiss,
    /// `D_80800458_chwaterfallfx`.
    WaterfallLoop,
}

/// What the kinds ask of the actors' data blocks (`func_80100094` and `func_80100074`), typed. The
/// points are read and stored by index, as the original addresses them in the block.
pub trait AmbientBlocks {
    /// `func_80100094(actor, 0)` of the floor bubbles: floor point `index` of the ten; `None` past
    /// them (the original reads beside the block).
    fn floor_point(&mut self, actor: ActorIndex, index: usize) -> Option<Vec3>;
    /// Stores floor point `index` (the original writes the block's memory in place).
    fn set_floor_point(&mut self, actor: ActorIndex, index: usize, point: &Vec3);
    /// `func_80100094(actor, 0)` of the drips: drip point `index`; `None` past the block.
    fn drip_point(&mut self, actor: ActorIndex, index: usize) -> Option<DripPoint>;
    /// Stores drip point `index`.
    fn set_drip_point(&mut self, actor: ActorIndex, index: usize, point: &DripPoint);
    /// `func_80100074(actor, 0, count * 0x14)` of the drips: room for `count` zeroed points.
    fn resize_drip_points(&mut self, actor: ActorIndex, count: usize);
}

/// A drip point (`DripPoint49`, 0x14 bytes): where a drop is released, the height it lands at and
/// whether it lands in water.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DripPoint {
    /// Where the drop is released (+0x00).
    pub position: Vec3,
    /// The height the drop lands at (+0x0C).
    pub landing_y: f32,
    /// Whether the drop lands in water (+0x10).
    pub in_water: bool,
}

/// The answer of a height probe (`_subaddie3d_entrypoint_0` and `_1`): the callee's result and the
/// height it stored in its out slot. The floor bubbles ignore the result and take the slot as it is;
/// the drips take the slot only where the result is true.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeightProbe {
    /// The callee's result: whether it found a surface.
    pub found: bool,
    /// The height in the out slot.
    pub height: f32,
}

/// The frame's time step and the random draws of the ambient kinds, one method per original callee that the
/// oracle replaces by a stub (the same originals the appear effect needs).
pub trait AmbientRandom {
    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `func_800DC178`: a random float between the bounds.
    fn random_float(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC128`: a random integer from `low` up to, not including, `high`.
    fn random_int(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC0C0`: a random float in `[0, 1)`.
    fn random_unit(&mut self) -> f32;
    /// `func_800DC298`: true with the probability.
    fn chance(&mut self, probability: f32) -> bool;
}

/// What the kinds ask of the rest of the game, one method per original callee that the oracle
/// replaces by a stub (R-reach).
pub trait AmbientServices: AmbientRandom + Sized {
    /// `func_800B53A4`: a new emitter with room for `capacity` particles.
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800B5BE4`: the shared emitter of a slot.
    fn slot_emitter(&mut self, slot: i32) -> EmitterId;
    /// `func_800BABB8`: runs a particle script at a point; a target for the velocity, the scale.
    fn run_script(
        &mut self,
        emitter: Option<EmitterId>,
        position: &Vec3,
        target: Option<&Vec3>,
        scale: f32,
        script: AmbientScript,
    );
    /// `func_800BA22C`: spawns particles of an emitter.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800BA568`: the emitter's ceiling.
    fn set_emitter_max_y(&mut self, emitter: EmitterId, max_y: i16);
    /// `func_800BA4D0`: the emitter's floor.
    fn set_emitter_min_y(&mut self, emitter: EmitterId, min_y: i16);
    /// `func_800BA6B0`: the emitter's box of velocities.
    fn set_emitter_box_range(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
    /// `func_800BA544`: the callback the emitter runs when a particle lands.
    fn set_landing_hook(&mut self, emitter: EmitterId, hook: LandingHook<Self>);

    /// `_subaddieaudioloop_entrypoint_5`: keeps an actor's loop sound going at a point.
    fn update_loop_sound_in_range(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        range: i32,
        sound: AmbientCue,
    );
    /// `func_800C3058`: the volume of a loop sound's source.
    fn set_source_volume(&mut self, source: SourceId, volume: i32);
    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor at a point.
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: AmbientCue);
    /// `func_800C4140`: plays a packed sound at a point with a volume word.
    fn play_packed_sound(&mut self, packed: u32, position: &Vec3, volume_word: u32);
    /// `_fxripple_entrypoint_0`: one ripple of a size at a position.
    fn spawn_ripple(&mut self, size: i32, position: &Vec3);

    /// `_subaddie3d_entrypoint_0`: the floor between `up` above and `down` below a point.
    fn floor_below(&mut self, position: &Vec3, up: f32, down: f32) -> HeightProbe;
    /// `_subaddie3d_entrypoint_1`: the water surface between `up` above and `down` below a point.
    fn water_surface(&mut self, position: &Vec3, up: f32, down: f32) -> HeightProbe;
    /// `func_800BEF00`: casts a ray along a segment against the map; where it hit (the original moves
    /// the end point there), `None` for a miss.
    fn ray_cast(&mut self, from: &Vec3, to: &Vec3, filter: u32) -> Option<Vec3>;
    /// `func_800E3E8C`: whether a sphere is in view.
    fn sphere_visible(&mut self, position: &Vec3, radius: f32) -> bool;
    /// `func_800E3980`: the camera's position.
    fn camera_position(&mut self) -> Vec3;

    /// `func_800CC5F4`: the number of volumes of a territory group.
    fn territory_volume_count(&mut self, group: i32) -> u32;
    /// `func_800CC63C`: a volume of a territory group.
    fn territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume;
    /// `func_800CD08C`: a random point of a territory group.
    fn random_territory_point(&mut self, group: i32) -> Vec3;

    /// `func_800EA05C`: the current map.
    fn current_map(&mut self) -> i32;
    /// `func_800DA298`: a game flag.
    fn game_flag(&mut self, flag: i32) -> bool;
    /// `func_80101FDC`: starts the animation of a state number.
    fn start_state(&mut self, actor: ActorIndex, state: i32);
    /// `func_800FFA88`: marks the actor of a marker for deletion (the marker of `actor`).
    fn remove_actor_of_marker(&mut self, actor: ActorIndex);

    /// `func_800B7C98`: the handle of the rain's weather; 0 for none.
    fn rain_weather(&mut self) -> i32;
    /// `_fxrain_entrypoint_3`: whether it rains.
    fn is_raining(&mut self, weather: i32) -> bool;
}

/// What the ambient kinds need of the world.
pub trait AmbientBounds: ActorWorld + AmbientBlocks + AmbientServices {}

impl<W> AmbientBounds for W where W: ActorWorld + AmbientBlocks + AmbientServices {}

/// The kind value of an actor: the low nine bits of its ids word (+0x6C), which the ambient kinds use
/// as a small counter or selector of their own (Q-4dL5-15).
pub fn kind_value(actor: &Actor) -> u32 {
    actor.ids.0 & KIND_VALUE_MASK
}

/// Stores the kind value: the low nine bits of `value`; the other bits of the word stay.
pub fn set_kind_value(actor: &mut Actor, value: u32) {
    actor.ids.0 = (actor.ids.0 & !KIND_VALUE_MASK) | (value & KIND_VALUE_MASK);
}

/// The mask of the kind value in the ids word.
const KIND_VALUE_MASK: u32 = 0x1FF;

/// Word `n` (0 to 7) of the actor's local block (+0x18), as the original's `actorData[n]`.
pub fn local_word(actor: &Actor, n: usize) -> u32 {
    u32::from_be_bytes(
        actor.local[4 * n..4 * n + 4]
            .try_into()
            .expect("four bytes"),
    )
}

/// Stores word `n` of the actor's local block.
pub fn set_local_word(actor: &mut Actor, n: usize, value: u32) {
    actor.local[4 * n..4 * n + 4].copy_from_slice(&value.to_be_bytes());
}

/// Word `n` of the actor's local block as a float.
pub fn local_float(actor: &Actor, n: usize) -> f32 {
    f32::from_bits(local_word(actor, n))
}

/// Stores a float into word `n` of the actor's local block.
pub fn set_local_float(actor: &mut Actor, n: usize, value: f32) {
    set_local_word(actor, n, value.to_bits());
}

/// Three floats from word `n` of the actor's local block.
pub fn local_vec3(actor: &Actor, n: usize) -> Vec3 {
    Vec3::new(
        local_float(actor, n),
        local_float(actor, n + 1),
        local_float(actor, n + 2),
    )
}

/// Stores a vector into three words from word `n` of the actor's local block.
pub fn set_local_vec3(actor: &mut Actor, n: usize, value: &Vec3) {
    set_local_float(actor, n, value.x);
    set_local_float(actor, n + 1, value.y);
    set_local_float(actor, n + 2, value.z);
}
