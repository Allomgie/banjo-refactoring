//! The two doors of [Klungo](super)'s arenas (`overlays/ch/klungo/doors.c`): members of the
//! [door library](crate::interactables::door), one row of the overlay's table per arena.
//!
//! The doors of the first two arenas slide up. Those of the last are locked: they fade, hum as
//! loud as they are visible, and spark at whatever strikes them, which turns them off for a moment.
//! Klungo closes the doors when the fight starts and opens them when it ends; the right one also
//! follows the flag of the won fight.
//!
//! | Original | Rust |
//! |---|---|
//! | `chklungodoors_entrypoint_0` | [`left_entry`] |
//! | `chklungodoors_entrypoint_1` | [`right_entry`] |
//! | `func_80800018_chklungodoors` | [`first_update`] |
//! | `func_80800234_chklungodoors` | [`update`] |
//! | `func_80800300_chklungodoors` | [`on_message`] |
//!
//! - **The spawn hook** of the descriptors is the framework's own (`func_80107C2C`); the kinds set
//!   the others.

use crate::actor_ids::{KLUNGO_DOOR_LEFT, KLUNGO_DOOR_RIGHT};
use crate::interactables::door::{self, CLOSED, DoorOptions, DoorStart, DoorWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, set_loop_pitch, update_loop_sound};
use bt_game_core::actors::framework::markers::{
    HandlersRef, MarkerId, set_collidable, set_draw_layer,
};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::{ManagerWorld, MapId};
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;

/// The overlay's number, and the descriptors of the two doors (`D_808004C0_chklungodoors`,
/// `D_80800508_chklungodoors`).
const OVERLAY: u16 = 319;
pub const LEFT_DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_04C0);
pub const RIGHT_DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_0508);

/// How the locked doors fade; the highest bit has no reader.
const LOCKED_OPTIONS: DoorOptions = DoorOptions::CLOSES
    .with(DoorOptions::STAYS_ACTIVE)
    .with(DoorOptions::KEEPS_FLAG)
    .with(DoorOptions::SOLID_PROP)
    .with(DoorOptions::HIDDEN_WHEN_OPEN)
    .with(DoorOptions(0x8000));
/// How the others slide: yaw and pitch of the direction (straight up).
const SLIDING_OPTIONS: DoorOptions = DoorOptions::CLOSES
    .with(DoorOptions::KEEPS_FLAG)
    .with(DoorOptions::SHAKES_WHEN_SHUT);
const SLIDE_DIRECTION: (f32, f32) = (0.0, 90.0);
const MOVE_SECONDS: f32 = 0.7;
/// The seconds before the left and the right door open.
const OPEN_DELAYS: [f32; 2] = [0.25, 2.0];
/// The marker's kind of a locked door: what electrocutes.
const LOCKED_MARKER_KIND: u32 = 0x331;
/// The pitch of the hum, of an invisible door and of one that is fully there.
const HUM_PITCHES: [f32; 2] = [0.7, 1.4];
/// The seconds a locked door is off after a spark.
const SPARK_TIME: f32 = 0.2;

/// What the doors ask of the game besides the door library's bundle (rule 19a).
pub trait KlungoDoorsServices: DoorWorld + ManagerWorld {
    /// `_chelectricfence_entrypoint_1`: the zap at a position (`electric_sparks::electric_zap`;
    /// bound `ElectricSparkBounds`).
    fn electric_zap(&mut self, actor: ActorIndex, position: &Vec3);
    /// `func_800EC75C`: the radius and the centre of a marker's sphere (`markers::bounds`; bound
    /// `ActorWorld + ModelWorld`).
    fn bounds(&mut self, marker: MarkerId) -> (f32, Vec3);
    /// `func_80103140`: the actor's model, with the animation that goes with it; the old model
    /// (`model::set_model`; bound `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// One arena's row of `D_80800490_chklungodoors` (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KlungoDoorRow {
    /// +0x0: the arena's map.
    pub map: MapId,
    /// +0x2: how far a door slides.
    pub slide_distance: i16,
    /// +0x4: the doors' scale.
    pub scale: f32,
    /// +0x8, +0xA: the models of the left and the right door.
    pub models: [u16; 2],
    /// +0xC: the flag of the won fight, which the right door follows.
    pub open_flag: GameFlag,
    /// +0xE: whether the doors are the locked ones.
    pub locked: bool,
    /// +0xF: the doors' sound preset.
    pub sound_preset: u8,
}

/// The ROM content of the doors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KlungoDoorsData {
    /// `D_80800490_chklungodoors`: a row per arena.
    pub rows: [KlungoDoorRow; 3],
    /// `D_80800550_chklungodoors`: the hum of a locked door.
    pub hum: SoundDesc,
}

/// The local block (R-local).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KlungoDoorLocal {
    /// +0x28: the arena's row of the table.
    pub row: usize,
    /// +0x2C: how long the locked door is still off after a spark.
    pub spark_timer: f32,
}

impl KindState for KlungoDoorLocal {}

/// The row of the arena the door is in, as its first update found it.
fn row_of<W: KlungoDoorsServices>(world: &W, actor: ActorIndex) -> KlungoDoorRow {
    let row = local::<W, KlungoDoorLocal>(world, actor).row;
    world.content().bosses.klungo_parts.doors.rows[row]
}

/// The first update: finds the arena's row and builds the door.
///
/// # Panics
///
/// "klungo door: no row for this map" in a map without a row (the original reads through NULL),
/// and if the door has no marker.
#[doc(alias = "func_80800018_chklungodoors")]
pub fn first_update<W: KlungoDoorsServices>(world: &mut W, actor: ActorIndex) {
    let rows = world.content().bosses.klungo_parts.doors.rows;
    let index = rows.iter().position(|row| world.current_map() == row.map);
    let index = index.expect("klungo door: no row for this map");
    local_mut::<W, KlungoDoorLocal>(world, actor).row = index;
    let row = rows[index];
    world.actors_mut().get_mut(actor).set_scale(row.scale);
    set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
    let is_right = world.actors().get(actor).ids.actor_id() == KLUNGO_DOOR_RIGHT;
    let flag = is_right.then_some(row.open_flag);
    let start = if row.locked {
        world.actors_mut().get_mut(actor).set_active(true);
        door::make_fading(world, actor, LOCKED_OPTIONS, flag)
    } else {
        let (yaw, pitch) = SLIDE_DIRECTION;
        let distance = f32::from(row.slide_distance);
        door::make_sliding(world, actor, yaw, pitch, distance, SLIDING_OPTIONS, flag)
    };
    if start.exists() {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::set_open_delay(world, actor, OPEN_DELAYS[usize::from(is_right)]);
        door::use_sound_preset(world, actor, usize::from(row.sound_preset));
    }
    if row.locked {
        let marker = world.actors().get(actor).marker;
        let marker = marker.expect("a klungo door has a marker");
        let marker = world.markers_mut().get_mut(marker);
        marker.packed.set_kind(LOCKED_MARKER_KIND);
        world.actors_mut().get_mut(actor).set_active(true);
        set_collidable(world, actor, start == DoorStart::Closed);
    }
}

/// A frame: the library's, then the hum of a locked door and the end of its spark.
#[doc(alias = "func_80800234_chklungodoors")]
pub fn update<W: KlungoDoorsServices>(world: &mut W, actor: ActorIndex) {
    door::update(world, actor);
    if !row_of(world, actor).locked {
        return;
    }
    let this = world.actors().get(actor);
    let (position, alpha) = (this.position, this.alpha());
    let hum = world.content().bosses.klungo_parts.doors.hum;
    update_loop_sound(world, actor, &position, alpha > 0, hum);
    let [low, high] = HUM_PITCHES;
    let pitch = remap_clamped(f32::from(alpha), 0.0, 255.0, low, high);
    set_loop_pitch(world, actor, pitch);
    if door::run::kind_state(world, actor) == CLOSED {
        let mut timer = local::<W, KlungoDoorLocal>(world, actor).spark_timer;
        let expired = world.frame_time().step_timer(&mut timer);
        local_mut::<W, KlungoDoorLocal>(world, actor).spark_timer = timer;
        if expired {
            set_collidable(world, actor, true);
        }
    }
}

/// Takes the arena's model when the door is placed; a locked door that opens or closes lets
/// everything through; a strike sparks (answer 1). The library answers all but the strike.
///
/// # Panics
///
/// If the door has no marker when it is placed, or a strike comes without one.
#[doc(alias = "func_80800300_chklungodoors")]
pub fn on_message<W: KlungoDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => {
            let [left, right] = row_of(world, actor).models;
            let model = match world.actors().get(actor).ids.actor_id() {
                KLUNGO_DOOR_LEFT => Some(left),
                KLUNGO_DOOR_RIGHT => Some(right),
                _ => None,
            };
            if let Some(model) = model {
                let marker = world.actors().get(actor).marker;
                let marker = marker.expect("a klungo door has a marker");
                let animation = world.markers().get(marker).animation;
                world.set_model(actor, model, animation);
            }
        }
        door::messages::OPEN | door::messages::CLOSE => {
            if row_of(world, actor).locked {
                set_collidable(world, actor, false);
            }
        }
        Message::STRUCK => {
            let striker = word_marker(argument.cast_unsigned()).expect("a strike has a marker");
            let (_, position) = world.bounds(striker);
            world.electric_zap(actor, &position);
            local_mut::<W, KlungoDoorLocal>(world, actor).spark_timer = SPARK_TIME;
            set_collidable(world, actor, false);
            return 1;
        }
        _ => {}
    }
    door::on_message(world, actor, message, argument)
}

/// The hooks the two descriptors have in common.
fn info<W: KlungoDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        alternative_update: Some(W::follow_path),
        draw: Some(W::set_standard_draw),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The left door's descriptor.
pub fn left_info<W: KlungoDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: KLUNGO_DOOR_LEFT,
        ..info()
    }
}

/// The right door's descriptor.
pub fn right_info<W: KlungoDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: KLUNGO_DOOR_RIGHT,
        ..info()
    }
}

/// The registry's entry of the left door.
#[doc(alias = "chklungodoors_entrypoint_0")]
pub fn left_entry<W: KlungoDoorsServices>() -> KindEntry<W> {
    KindEntry {
        data: LEFT_DESCRIPTOR,
        info: left_info::<W>,
    }
}

/// The registry's entry of the right door.
#[doc(alias = "chklungodoors_entrypoint_1")]
pub fn right_entry<W: KlungoDoorsServices>() -> KindEntry<W> {
    KindEntry {
        data: RIGHT_DESCRIPTOR,
        info: right_info::<W>,
    }
}
