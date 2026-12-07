//! `subsystems::effects::weather` (TU `overlays/ch/weather.c`, overlay `chweather`; plan
//! `4d/l5/ambient_kinds.md`, F39 to F47): eight actor kinds that switch the game's weather. Six zone
//! controllers (actors 0x204 to 0x209) start the leaves, the rain or the falling particles when the
//! player enters their zone and stop them when the player leaves it; two (0x20A, 0x20B) start or clear
//! the whole weather once the player is there.
//!
//! | Original | Item |
//! |---|---|
//! | `func_80800000_chweather` | [`always`] |
//! | `func_8080000C_chweather`, `func_80800050_chweather`, `func_80800094_chweather` | [`player_z_below`], [`player_z_above`], [`player_x_above`] |
//! | `chweather_entrypoint_0` to `_5` | [`zone_weather_entry_204`] to [`zone_weather_entry_209`] |
//! | `chweather_entrypoint_6`, `_7` | [`weather_starter_entry`], [`weather_clearer_entry`] |
//! | `func_80800138_chweather` | [`switch_weather`] |
//! | `func_808002A8_chweather` | [`update_zone_weather`] |
//! | `func_8080035C_chweather`, `func_8080038C_chweather` | [`start_weather_when_ready`], [`clear_weather_when_ready`] |
//! | `func_808003BC_chweather` | [`weather_on_message`] |
//!
//! - **\[E\] The world is narrow**: [`ZoneWeatherServices`] has one method per original callee that the
//!   oracle replaces by a stub (the handles of the leaves, the rain and the falling particles, the player's
//!   position), [`ZoneWeatherData`] the zone table of the overlay (ROM content, named by symbol: six rows
//!   of a weather state, the rain option and the condition's function).
//! - **\[D\]** The descriptors' data (the flags 0x140 and 0x1, the generic hooks `func_8010A730` and
//!   `func_80107C2C`) is initialised data of the build; each getter sets the actor id, the update and the
//!   message hook. The conditions' function pointers of the table are this file's functions: the world
//!   names each row's by [`ZoneCondition`].
//! - **\[D\]** `func_8080035C_chweather` and `func_8080038C_chweather` are declared `s32` and return
//!   nothing; the port returns nothing.
//! - **\[D\]** The hooks are `pub` so that the oracle's adapters reach them.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use bt_core::math::vec3::Vec3;

/// The actor id of the first zone controller.
const FIRST_ZONE_ACTOR: u32 = 0x204;
/// The weather state of a zone controller with nothing switched on.
pub const WEATHER_NONE: i32 = 2;
/// The weather state with the falling leaves.
pub const WEATHER_LEAVES: i32 = 3;
/// The weather state with the rain.
pub const WEATHER_RAIN: i32 = 4;
/// The weather state with the falling particles.
pub const WEATHER_FALLING: i32 = 5;
/// The player's coordinate beyond which the zones begin.
const ZONE_EDGE: f32 = 1700.0;
/// The rain's extra parameters (the lower and the upper bounds of its two cycles).
const RAIN_CYCLE: [f32; 4] = [5.0, 30.0, 5.0, 30.0];

/// The condition of a zone row: which function of this file tells that the player is in the zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneCondition {
    /// `func_80800000_chweather`: always.
    Always,
    /// `func_8080000C_chweather`: the player's z below −1700.
    PlayerZBelow,
    /// `func_80800050_chweather`: the player's z above 1700.
    PlayerZAbove,
    /// `func_80800094_chweather`: the player's x above 1700.
    PlayerXAbove,
}

/// A row of the zone table (`D_80800410_chweather`, 8 bytes each).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoneRow {
    /// The weather the zone switches on (+0x00).
    pub state: i32,
    /// Whether the rain gets its extra parameters (+0x02).
    pub rain_option: bool,
    /// The function that tells whether the player is in the zone (+0x04).
    pub condition: ZoneCondition,
}

/// The ROM content of the weather overlay.
pub trait ZoneWeatherData {
    /// Row `index` of the zone table (six rows); `None` past them.
    fn zone_row(&self, index: usize) -> Option<ZoneRow>;
}

/// What the weather kinds ask of the rest of the game, one method per original callee that the oracle
/// replaces by a stub. The handles are the words of the original (0 for none).
pub trait ZoneWeatherServices {
    /// `func_8010D254`: where the main player is.
    fn player_position(&mut self) -> Vec3;
    /// `func_800B7C10`: the leaves' instance (made if there is none).
    fn ensure_leaves(&mut self) -> i32;
    /// `_fxleaves_entrypoint_5`: starts spawning leaves.
    fn start_leaves(&mut self, handle: i32);
    /// `_fxleaves_entrypoint_6`: stops spawning leaves.
    fn stop_leaves(&mut self, handle: i32);
    /// `func_800B7C54`: the rain's instance (made if there is none).
    fn ensure_rain(&mut self) -> i32;
    /// `_fxrain_entrypoint_7`: starts the rain.
    fn start_rain(&mut self, handle: i32);
    /// `_fxrain_entrypoint_6`: gives the rain its extra parameters.
    fn start_rain_cycle(&mut self, handle: i32, a: f32, b: f32, c: f32, d: f32);
    /// `_fxrain_entrypoint_8`: stops the rain.
    fn stop_rain(&mut self, handle: i32);
    /// `func_800B7CA4`: makes the falling particles' emitter.
    fn allocate_falling(&mut self);
    /// `func_800B90C8`: starts the falling particles.
    fn start_falling(&mut self);
    /// `func_800B90E8`: stops the falling particles.
    fn stop_falling(&mut self);
    /// `func_8010C500`: whether the weather kinds may act now.
    fn weather_ready(&mut self) -> bool;
    /// `func_800B7D28`: starts all the weather.
    fn start_weather(&mut self);
    /// `func_800B7DC8`: clears all the weather.
    fn clear_weather(&mut self);
}

/// What the weather kinds need of the world.
pub trait WeatherBounds: ActorWorld + ZoneWeatherServices + ZoneWeatherData {}

impl<W> WeatherBounds for W where W: ActorWorld + ZoneWeatherServices + ZoneWeatherData {}

/// The descriptor of the zone controller of an actor id: the zone update and the message hook.
fn zone_info<W: WeatherBounds>(actor_id: u32) -> ActorInfo<W> {
    ActorInfo {
        actor_id: ActorId(actor_id as u16),
        update: Some(update_zone_weather::<W>),
        on_message: Some(weather_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F41. The descriptor of the zone controller 0x204.
#[doc(alias = "chweather_entrypoint_0")]
pub fn zone_weather_entry_204<W: WeatherBounds>() -> ActorInfo<W> {
    zone_info(0x204)
}

/// F41. The descriptor of the zone controller 0x205.
#[doc(alias = "chweather_entrypoint_1")]
pub fn zone_weather_entry_205<W: WeatherBounds>() -> ActorInfo<W> {
    zone_info(0x205)
}

/// F41. The descriptor of the zone controller 0x206.
#[doc(alias = "chweather_entrypoint_2")]
pub fn zone_weather_entry_206<W: WeatherBounds>() -> ActorInfo<W> {
    zone_info(0x206)
}

/// F41. The descriptor of the zone controller 0x207.
#[doc(alias = "chweather_entrypoint_3")]
pub fn zone_weather_entry_207<W: WeatherBounds>() -> ActorInfo<W> {
    zone_info(0x207)
}

/// F41. The descriptor of the zone controller 0x208.
#[doc(alias = "chweather_entrypoint_4")]
pub fn zone_weather_entry_208<W: WeatherBounds>() -> ActorInfo<W> {
    zone_info(0x208)
}

/// F41. The descriptor of the zone controller 0x209.
#[doc(alias = "chweather_entrypoint_5")]
pub fn zone_weather_entry_209<W: WeatherBounds>() -> ActorInfo<W> {
    zone_info(0x209)
}

/// F42. The descriptor of the weather starter (actor 0x20A).
#[doc(alias = "chweather_entrypoint_6")]
pub fn weather_starter_entry<W: WeatherBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ActorId(0x20A),
        update: Some(start_weather_when_ready::<W>),
        on_message: Some(weather_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F42. The descriptor of the weather clearer (actor 0x20B).
#[doc(alias = "chweather_entrypoint_7")]
pub fn weather_clearer_entry<W: WeatherBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ActorId(0x20B),
        update: Some(clear_weather_when_ready::<W>),
        on_message: Some(weather_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F39. The condition of the zones that hold everywhere.
#[doc(alias = "func_80800000_chweather")]
pub fn always<W: WeatherBounds>(_world: &mut W, _actor: ActorIndex) -> bool {
    true
}

/// F40. The player is below z = −1700.
#[doc(alias = "func_8080000C_chweather")]
pub fn player_z_below<W: WeatherBounds>(world: &mut W, _actor: ActorIndex) -> bool {
    world.player_position().z < -ZONE_EDGE
}

/// F40. The player is above z = 1700.
#[doc(alias = "func_80800050_chweather")]
pub fn player_z_above<W: WeatherBounds>(world: &mut W, _actor: ActorIndex) -> bool {
    ZONE_EDGE < world.player_position().z
}

/// F40. The player is above x = 1700.
#[doc(alias = "func_80800094_chweather")]
pub fn player_x_above<W: WeatherBounds>(world: &mut W, _actor: ActorIndex) -> bool {
    ZONE_EDGE < world.player_position().x
}

impl ZoneCondition {
    /// Runs the condition's function.
    fn holds<W: WeatherBounds>(self, world: &mut W, actor: ActorIndex) -> bool {
        match self {
            ZoneCondition::Always => always(world, actor),
            ZoneCondition::PlayerZBelow => player_z_below(world, actor),
            ZoneCondition::PlayerZAbove => player_z_above(world, actor),
            ZoneCondition::PlayerXAbove => player_x_above(world, actor),
        }
    }
}

/// The zone row of an actor: the table's row of its actor id minus 0x204.
///
/// # Panics
///
/// If the actor id names no row of the six (only the kinds 0x20A and 0x20B can, and their callers
/// never ask).
fn zone_row_of<W: WeatherBounds>(world: &W, actor: &Actor) -> ZoneRow {
    let row = u32::from(actor.ids.actor_id().0).wrapping_sub(FIRST_ZONE_ACTOR) as usize;
    world
        .zone_row(row)
        .expect("weather zone row outside the table")
}

/// F43. Switches the weather of a zone controller to `new`: the leaves, the rain and the falling
/// particles of the new state start (the rain with its extra parameters where the row has the option),
/// those of the old state stop, and the controller's weather state is `new`.
///
/// # Panics
///
/// If the new state is the rain and the actor's id names no row of the zone table.
#[doc(alias = "func_80800138_chweather")]
pub fn switch_weather<W: WeatherBounds>(world: &mut W, actor: ActorIndex, new: i32) {
    if new == WEATHER_LEAVES {
        let leaves = world.ensure_leaves();
        world.start_leaves(leaves);
    }
    if old_state(world, actor) == WEATHER_LEAVES {
        let leaves = world.ensure_leaves();
        world.stop_leaves(leaves);
    }
    if new == WEATHER_RAIN {
        let rain = world.ensure_rain();
        let row = zone_row_of(world, world.actors().get(actor));
        world.start_rain(rain);
        if row.rain_option {
            let [a, b, c, d] = RAIN_CYCLE;
            world.start_rain_cycle(rain, a, b, c, d);
        }
    }
    if old_state(world, actor) == WEATHER_RAIN {
        let rain = world.ensure_rain();
        world.stop_rain(rain);
    }
    if new == WEATHER_FALLING {
        world.allocate_falling();
        world.start_falling();
    }
    if old_state(world, actor) == WEATHER_FALLING {
        world.allocate_falling();
        world.stop_falling();
    }
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_kind_state(new as u32);
}

/// The weather state a zone controller holds now (its kind state).
fn old_state<W: WeatherBounds>(world: &W, actor: ActorIndex) -> i32 {
    world.actors().get(actor).territory.kind_state() as i32
}

/// F44. The update of a zone controller: with nothing switched on and the player in the zone, the
/// zone's weather starts; with something on and the player out of the zone, it stops.
///
/// # Panics
///
/// If the actor's id names no row of the zone table.
#[doc(alias = "func_808002A8_chweather")]
pub fn update_zone_weather<W: WeatherBounds>(world: &mut W, actor: ActorIndex) {
    let row = zone_row_of(world, world.actors().get(actor));
    if old_state(world, actor) == WEATHER_NONE && row.condition.holds(world, actor) {
        switch_weather(world, actor, row.state);
    }
    if old_state(world, actor) != WEATHER_NONE && !row.condition.holds(world, actor) {
        switch_weather(world, actor, WEATHER_NONE);
    }
}

/// F45. The update of the weather starter: the weather starts once it may.
#[doc(alias = "func_8080035C_chweather")]
pub fn start_weather_when_ready<W: WeatherBounds>(world: &mut W, _actor: ActorIndex) {
    if world.weather_ready() {
        world.start_weather();
    }
}

/// F46. The update of the weather clearer: the weather clears once it may.
#[doc(alias = "func_8080038C_chweather")]
pub fn clear_weather_when_ready<W: WeatherBounds>(world: &mut W, _actor: ActorIndex) {
    if world.weather_ready() {
        world.clear_weather();
    }
}

/// F47. The message hook of the eight kinds: the activation message (0x95) switches the zone's weather
/// off and is answered with 1; every other message with 0.
#[doc(alias = "func_808003BC_chweather")]
pub fn weather_on_message<W: WeatherBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _data: i32,
) -> i32 {
    if message == Message::ACTIVATED {
        switch_weather(world, actor, WEATHER_NONE);
        return 1;
    }
    0
}
