//! `world::props::floater` (TU `overlays/ch/floater.c`, wave 4d, plan `l8/floater`): a thing that floats on water.
//!
//! The kind's first update takes over the nearest model prop of kind 2 within 500 units (the prop is marked
//! replaced and not enabled; the actor takes its position, yaw, pitch, scale and model) and starts three waves; the
//! update then rocks and bobs the actor with them.
//!
//! | Original | Port |
//! |---|---|
//! | `chfloater_entrypoint_0` | [`floater_kind`] |
//! | `func_8080000C_chfloater` | [`floater_update`] |
//! | `func_808000C0_chfloater` | [`floater_first_update`] |
//!
//! - **\[E\]** The descriptor's data (ids, model, flags, block sizes) is initialised data of the overlay and the
//!   registry's, hence ROM content that `bt_game`'s registration fills in (as for the prop lighter); [`floater_kind`]
//!   holds the hooks: the update, the alternative update (`func_80102EC0`, empty), the standard draw
//!   (`func_80101870`), the first update and the generic spawn hook (`func_80107C2C`).
//! - **State.** Block 0 holds the three waves ([`FloaterWaves`]: pitch at +0x00, roll at +0x1C, height at +0x38, as
//!   `bt_core`'s [`Wave`] lays them out, big-endian words), reached through [`FloaterServices`] (the original's
//!   `func_80100094`); the actor's own state holds the base roll (+0x10), base pitch (+0x14) and base height (+0x18).
//!   The first update fills them; before it the block is zeroed.
//! - **\[A\]** The search's cube output is unused by the original; the port takes the prop.
//! - **\[E\]** The original declares the search `void` and uses its result in the register; the port takes the
//!   `Option` of `SpatialWorld::nearest_prop`.
//!
//! # Panics
//!
//! The update on a floater whose first update found no prop: its block holds three zeroed waves (period 0), and the
//! original's step stops the console on the division by the period; `Wave::update` panics the same way (the plan's
//! T-trap). The first update panics where its callees do (an actor without a marker, a position that does not fit
//! whole units, a prop type past the model table).

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::body::do_nothing;
use crate::actors::framework::floor::probe_floor;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::markers::set_draw_layer;
use crate::actors::framework::model::set_model;
use crate::actors::framework::model_draw::{DrawWorld, set_standard_draw};
use crate::actors::framework::props::tables::prop_model;
use crate::actors::framework::resources::ResourceWorld;
use crate::actors::framework::spawn::construct_from_argument;
use crate::actors::framework::world::{ActorWorld, ManagerWorld, SceneWorld, SpatialWorld};
use crate::world::scene::DrawLayer;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{IntVec3, float_to_int, short_to_float};
use bt_core::math::wave::Wave;

/// The kind of cube prop the floater takes over (the search's kind argument).
const REPLACED_PROP_KIND: i32 = 2;

/// How far from the actor the floater looks for a prop.
const SEARCH_RADIUS: i32 = 500;

/// The animation the floater's model is set with: none.
const NO_ANIMATION: u16 = 0;

/// The draw layer the floater is put on.
const FLOATER_DRAW_LAYER: DrawLayer = DrawLayer(2);

/// The prop's percent byte is a hundredth of the scale.
const PERCENT: f32 = 0.01;

/// The period and the speed of the three waves.
const PITCH_PERIOD: f32 = 100.0;
const PITCH_SPEED: f32 = 30.0;
const ROLL_PERIOD: f32 = 100.0;
const ROLL_SPEED: f32 = 20.0;
const HEIGHT_PERIOD: f32 = 100.0;
const HEIGHT_SPEED: f32 = 20.0;

/// The ranges (in periods) the waves' phases start in: pitch, roll and height.
const PITCH_PHASE: (f32, f32) = (0.0, 5.0);
const ROLL_PHASE: (f32, f32) = (5.0, 10.0);
const HEIGHT_PHASE: (f32, f32) = (3.0, 7.0);

/// The swing of the waves in the update: roll in degrees, pitch in degrees, height in units.
const ROLL_SWING: f32 = 7.5;
const PITCH_SWING: f32 = 3.0;
const HEIGHT_SWING: f32 = 20.0;

/// Where the actor's own state keeps the base roll, base pitch and base height (offsets in
/// [`Actor::local`]).
const BASE_ROLL: usize = 0x10;
const BASE_PITCH: usize = 0x14;
const BASE_HEIGHT: usize = 0x18;

/// The bytes of one wave in block 0 (seven `f32`).
const WAVE_BYTES: usize = 0x1C;

/// What the floater asks of the engine: its data block (the original's `func_80100094(actor, 0)`) and the frame's
/// time (`func_800D8FF8`, read by the original's wave step): a narrow service, as the other kinds with a data block
/// have it. The root implements it over the actor's block 0
/// ([`Actor::local_data_mut`], [`FloaterWaves::read`] and [`FloaterWaves::write`]).
pub trait FloaterServices: ActorWorld {
    /// `func_80100094(actor, 0)`: the waves in the actor's block 0.
    ///
    /// # Panics
    ///
    /// If the actor has no block 0 (the original reads through the NULL pointer; the kind's descriptor gives the
    /// block its size).
    fn waves(&mut self, actor: ActorIndex) -> FloaterWaves;

    /// The stores through the pointer that [`waves`](Self::waves) returned: the actor's block 0 now holds `waves`.
    fn set_waves(&mut self, actor: ActorIndex, waves: &FloaterWaves);

    /// `func_800D8FF8`: the time of the last frame in seconds (`bt_core::time::FrameTime::delta`); the original's
    /// wave step reads it, once per wave.
    fn frame_delta(&mut self) -> f32;
}

/// What the floater's hooks reach: the services, the draw, the manager, the spawn and the models.
pub trait FloaterWorld:
    FloaterServices + ResourceWorld + SpatialWorld + SceneWorld + DrawWorld + ManagerWorld
{
}

impl<W> FloaterWorld for W where
    W: FloaterServices + ResourceWorld + SpatialWorld + SceneWorld + DrawWorld + ManagerWorld
{
}

/// The floater's three waves, block 0 of the actor (T1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloaterWaves {
    /// Rocks the nose up and down (+0x00).
    pub pitch: Wave,
    /// Rocks the actor sideways (+0x1C).
    pub roll: Wave,
    /// Lifts and sinks the actor (+0x38).
    pub height: Wave,
}

impl FloaterWaves {
    /// The size of block 0.
    pub const BYTES: usize = 3 * WAVE_BYTES;

    /// The framework's zeroed block: three waves of period 0. The first update replaces it; an update before that
    /// stops (the original divides by the period).
    pub const ZEROED: FloaterWaves = FloaterWaves {
        pitch: ZERO_WAVE,
        roll: ZERO_WAVE,
        height: ZERO_WAVE,
    };

    /// The waves of a block's bytes (big-endian words).
    ///
    /// # Panics
    ///
    /// If the block is shorter than [`FloaterWaves::BYTES`].
    pub fn read(block: &[u8]) -> FloaterWaves {
        FloaterWaves {
            pitch: read_wave(&block[..WAVE_BYTES]),
            roll: read_wave(&block[WAVE_BYTES..2 * WAVE_BYTES]),
            height: read_wave(&block[2 * WAVE_BYTES..3 * WAVE_BYTES]),
        }
    }

    /// Stores the waves into a block's bytes.
    ///
    /// # Panics
    ///
    /// If the block is shorter than [`FloaterWaves::BYTES`].
    pub fn write(&self, block: &mut [u8]) {
        write_wave(&self.pitch, &mut block[..WAVE_BYTES]);
        write_wave(&self.roll, &mut block[WAVE_BYTES..2 * WAVE_BYTES]);
        write_wave(&self.height, &mut block[2 * WAVE_BYTES..3 * WAVE_BYTES]);
    }
}

/// A wave with every word zero.
const ZERO_WAVE: Wave = Wave {
    phase: 0.0,
    radians_per_unit: 0.0,
    period: 0.0,
    speed: 0.0,
    target_speed: 0.0,
    acceleration: 0.0,
    fraction: 0.0,
};

fn word(bytes: &[u8], at: usize) -> f32 {
    f32::from_be_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
}

fn read_wave(bytes: &[u8]) -> Wave {
    Wave {
        phase: word(bytes, 0x00),
        radians_per_unit: word(bytes, 0x04),
        period: word(bytes, 0x08),
        speed: word(bytes, 0x0C),
        target_speed: word(bytes, 0x10),
        acceleration: word(bytes, 0x14),
        fraction: word(bytes, 0x18),
    }
}

fn write_wave(wave: &Wave, bytes: &mut [u8]) {
    let words = [
        wave.phase,
        wave.radians_per_unit,
        wave.period,
        wave.speed,
        wave.target_speed,
        wave.acceleration,
        wave.fraction,
    ];
    for (i, value) in words.iter().enumerate() {
        bytes[i * 4..i * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
}

/// A float of the actor's own state.
fn local_float(actor: &Actor, at: usize) -> f32 {
    f32::from_be_bytes(
        actor.local_raw()[at..at + 4]
            .try_into()
            .expect("four bytes"),
    )
}

/// Stores a float into the actor's own state.
fn set_local_float(actor: &mut Actor, at: usize, value: f32) {
    actor.local_raw_mut()[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

/// F1. The floater's descriptor (`chfloater_entrypoint_0`, `D_808002A0_chfloater`): its hooks. The rest of the
/// descriptor is initialised data of the build.
#[doc(alias = "chfloater_entrypoint_0")]
pub fn floater_kind<W: FloaterWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(floater_update::<W>),
        alternative_update: Some(idle::<W>),
        draw: Some(set_standard_draw::<W>),
        first_update: Some(floater_first_update::<W>),
        spawn: Some(construct_from_argument::<W>),
        ..ActorInfo::default()
    }
}

/// The alternative update of the descriptor: nothing to do (`func_80102EC0`, [`do_nothing`]).
fn idle<W>(_world: &mut W, actor: ActorIndex) {
    do_nothing(actor);
}

/// F2. The floater's update: the three waves step by the frame's time, then the actor rolls by the base roll plus
/// the roll wave (±7.5 degrees), pitches by the base pitch plus the pitch wave (±3 degrees; both normalised into
/// degrees) and bobs by the base height plus the height wave (±20 units).
///
/// # Panics
///
/// On a floater whose first update found no prop (the waves are zeroed; see the module's Panics).
#[doc(alias = "func_8080000C_chfloater")]
pub fn floater_update<W: FloaterServices>(world: &mut W, actor: ActorIndex) {
    let mut waves = world.waves(actor);
    // each step is stored as the original's is (through the pointer), so a stop in a later wave leaves the earlier
    // ones advanced
    let dt = world.frame_delta();
    waves.pitch.update(dt);
    world.set_waves(actor, &waves);
    let dt = world.frame_delta();
    waves.roll.update(dt);
    world.set_waves(actor, &waves);
    let dt = world.frame_delta();
    waves.height.update(dt);
    world.set_waves(actor, &waves);
    let this = world.actors_mut().get_mut(actor);
    this.rotation.z = normalize_degrees(
        local_float(this, BASE_ROLL) + waves.roll.sample(-ROLL_SWING, ROLL_SWING),
    );
    this.rotation.x = normalize_degrees(
        local_float(this, BASE_PITCH) + waves.pitch.sample(-PITCH_SWING, PITCH_SWING),
    );
    this.position.y =
        local_float(this, BASE_HEIGHT) + waves.height.sample(-HEIGHT_SWING, HEIGHT_SWING);
}

/// F3. The floater's first update: takes over the nearest cube prop of kind 2 within 500 units; with none, nothing
/// happens (the block stays zeroed).
///
/// The steps, in order: the actor's position is converted to whole units (the only step that can stop the game
/// before a store); the prop is searched; the prop is marked replaced and not enabled; the actor takes the prop's
/// position, its yaw and pitch (the prop's bytes doubled, wrapped into `[0, 360]`); the base roll is 0, the base
/// pitch the pitch and the base height the position's height; the scale is set (the prop's percent over a hundred),
/// then the model (the type's entry of the model table, no animation); the three waves are made and their phases
/// drawn (pitch in 0 to 5 periods, roll in 5 to 10, height in 3 to 7); the actor goes to draw layer 2; the floor is
/// probed (the result is not used).
///
/// # Panics
///
/// If the actor's position does not fit whole units (the console stops there), the prop's type lies beyond the model
/// table, the actor has no marker, and as the callees.
#[doc(alias = "func_808000C0_chfloater")]
pub fn floater_first_update<W>(world: &mut W, actor: ActorIndex)
where
    W: FloaterServices + ResourceWorld + SpatialWorld,
{
    let _block = world.waves(actor);
    let mut search_position = IntVec3::default();
    float_to_int(&mut search_position, &world.actors().get(actor).position);
    let Some((_cube, found)) =
        world.nearest_prop(&search_position, REPLACED_PROP_KIND, SEARCH_RADIUS)
    else {
        return;
    };
    world.framework_mut().props.update_prop(found, |prop| {
        prop.flags.set_replaced(true);
        prop.flags.set_enabled(false);
    });
    let prop = world.framework().props.prop(found);
    let this = world.actors_mut().get_mut(actor);
    short_to_float(&mut this.position, &prop.position);
    this.rotation.y = normalize_degrees(2.0 * f32::from(prop.model_yaw()));
    this.rotation.x = normalize_degrees(2.0 * f32::from(prop.model_pitch()));
    let (pitch, height) = (this.rotation.x, this.position.y);
    set_local_float(this, BASE_PITCH, pitch);
    set_local_float(this, BASE_ROLL, 0.0);
    set_local_float(this, BASE_HEIGHT, height);
    let scale = f32::from(prop.flags.model_scale_percent()) * PERCENT;
    this.set_scale(scale);
    let model = prop_model(&world.framework().props.tables.models, &prop);
    set_model(world, actor, model as u16, NO_ANIMATION);
    let mut waves = FloaterWaves {
        pitch: Wave::new(PITCH_PERIOD, PITCH_SPEED),
        roll: Wave::new(ROLL_PERIOD, ROLL_SPEED),
        height: Wave::new(HEIGHT_PERIOD, HEIGHT_SPEED),
    };
    waves
        .pitch
        .randomize_phase(world.rng_mut(), PITCH_PHASE.0, PITCH_PHASE.1);
    waves
        .roll
        .randomize_phase(world.rng_mut(), ROLL_PHASE.0, ROLL_PHASE.1);
    waves
        .height
        .randomize_phase(world.rng_mut(), HEIGHT_PHASE.0, HEIGHT_PHASE.1);
    world.set_waves(actor, &waves);
    set_draw_layer(world.framework_mut(), actor, FLOATER_DRAW_LAYER);
    probe_floor(world, actor);
}

#[cfg(test)]
mod tests;
