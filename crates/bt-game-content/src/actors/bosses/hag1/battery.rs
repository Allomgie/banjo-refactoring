//! The batteries inside the machine of [Hag 1](super) (`overlays/ch/digger/bossbattery.c`): a target
//! that crackles beside itself, and explodes for good when it is shot.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggerbossbattery_entrypoint_0` | [`entry`] |
//! | `func_8080000C_chdiggerbossbattery` | [`first_update`] |
//! | `func_80800090_chdiggerbossbattery` | [`update`] |
//! | `func_80800170_chdiggerbossbattery` | [`on_message`] |
//!
//! - **The battery's place is in its local block**: the first update moves it there and clears the
//!   actor's own position.
//! - **The placement value** is the battery's number, which chooses its flag and its model.
//! - **\[D\]** The C passes the scale to an undeclared function, as the bits of 0.25.
//! - The descriptor's standard slots, the path follower's empty hook (`func_80102EC0`) and the spawn
//!   (`func_80107C2C`), are not named here.

use crate::actor_ids::HAG1_BATTERY;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, clear};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::nearest_to_actor;
use bt_game_core::actors::framework::markers::{HandlersRef, clear_prop_flag, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The flag of the first battery, "it has been destroyed"; the others' follow it. They are the flags
/// of the switches of the colosseum's portcullises.
pub use crate::interactables::colosseum_portcullis::PORTCULLIS_SWITCH_FLAGS as FIRST_FLAG;

/// The descriptor (`D_808002F0_chdiggerbossbattery`).
pub const DESCRIPTOR: KindDataRef = kind_data(381, 0x8080_02F0);

const SCALE: f32 = 0.25;
/// The least and the most seconds from one zap to the next.
const ZAP_PAUSE: (f32, f32) = (1.5, 3.0);
/// Where a zap is, seen from the battery: the yaw to the one side (the other is its negative), the
/// distance and the height.
const ZAP_YAW: f32 = 90.0;
const ZAP_DISTANCE: f32 = 80.0;
const ZAP_HEIGHT: f32 = 300.0;

/// Where the explosion is, seen from the battery: ahead of it (behind, as it is negative) and above.
const EXPLOSION_DISTANCE: f32 = -400.0;
const EXPLOSION_DROP: f32 = 80.0;
const EXPLOSION: ExploderOptions =
    ExploderOptions(ExploderOptions::DETACH_SOURCE.0 | ExploderOptions::REMOVE_SOURCE.0);
/// The jingle of a destroyed battery.
const JINGLE: i32 = 14;

/// What the exploded pieces look and sound like: the section of the model with its shown state, the
/// dust with its scale, and the impact sound.
const PIECES_SECTION: (i32, i32) = (1, 2);
const PIECES_DUST: (DustKind, f32) = (DustKind(2), 1.0);
const PIECES_SOUND: i32 = 1;

/// The callees of the battery that leave the content: one method each, named as the port item it
/// stands for.
pub trait Hag1BatteryServices: ActorWorld {
    /// `func_800D9078`: the timers step by the time of the last frame (`EngineWorld::frame_time`;
    /// bound `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;

    /// `func_800DC178`: a random number in a range (`GameRng::next_float_in`; bound `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// `func_800DC298`: true with a probability (`GameRng::chance`; bound `EngineWorld`).
    fn chance(&mut self, probability: f32) -> bool;

    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; bound
    /// `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;

    /// `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`; bound
    /// `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);

    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;

    /// `_chelectricfence_entrypoint_1`: a zap at a point (`electric_sparks::electric_zap`; bound
    /// `ElectricSparkBounds`).
    fn electric_zap(&mut self, actor: ActorIndex, position: &Vec3);

    /// `_chexploder_entrypoint_3`: starts an explosion of an actor (`exploder::explode`; bound
    /// `ExploderBounds`).
    fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);

    /// `func_80101080` and `func_80106790`: the exploder the message in flight came from
    /// (`ActorArray::of_marker` of the reply register's marker).
    ///
    /// # Panics
    ///
    /// If the message names none (the original reads through the null pointer).
    fn exploder_of_message(&mut self) -> ActorIndex;

    /// `_chexploder_entrypoint_9`: the shown state of a section of the exploded model
    /// (`exploder::set_exploder_section`; bound `ExploderBounds`).
    fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);

    /// `_chexploder_entrypoint_15`: the dust of an impact and its scale
    /// (`exploder::set_exploder_dust`; bound `ExploderBounds`).
    fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);

    /// `_chexploder_entrypoint_13`: the pieces' impact sound
    /// (`exploder::set_exploder_impact_sound`; bound `ExploderBounds`).
    fn set_exploder_impact_sound(&mut self, exploder: ActorIndex, sound: i32);

    /// `func_800FC660`: starts a music track (`MusicWorld::start_track`; bound `MusicWorld`).
    fn start_track(&mut self, track: i32);

    /// `func_80103140`: gives the actor another model (`model::set_model`; bound `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// `func_801015D0`: prepares the actor's draw (`model_draw::standard_pre_draw`; bound
    /// `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);

    /// `func_800DF744`: chooses what a part of the model shows (`DrawSettings::set_part_selector`;
    /// the settings are the host's).
    fn set_part_selector(&mut self, part: i32, value: i32);

    /// `func_801018A4`: the draw that asks the actor's message hook to prepare it
    /// (`model_draw::draw_with_message_setup`; bound `DrawWorld + ManagerWorld`).
    fn draw_with_message_setup(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the functions of the battery need of the world.
pub trait Hag1BatteryWorld: Hag1BatteryServices + ContentWorld {}

impl<W: Hag1BatteryServices + ContentWorld> Hag1BatteryWorld for W {}

/// The ROM content of the batteries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hag1BatteryData {
    /// The four halfwords before `D_808002F0_chdiggerbossbattery`: the model of each battery.
    pub models: [u16; 4],
    /// `D_80800338_chdiggerbossbattery`: the hum.
    pub hum: SoundDesc,
}

/// The battery's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hag1BatteryLocal {
    /// Where the battery is (words 0 to 2).
    pub home: Vec3,
}

impl KindState for Hag1BatteryLocal {}

/// The number of a battery.
fn number<W: ActorWorld>(world: &W, actor: ActorIndex) -> u16 {
    world.actors().get(actor).behaviour.placement_value() as u16
}

/// The flag of a battery that has been destroyed.
fn flag<W: ActorWorld>(world: &W, actor: ActorIndex) -> GameFlag {
    GameFlag(FIRST_FLAG.0 + number(world, actor))
}

/// The time to the next zap.
fn draw_pause<W: Hag1BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let (least, most) = ZAP_PAUSE;
    let pause = world.next_float_in(least, most);
    world.actors_mut().get_mut(actor).timer = pause;
}

/// The battery's first update: it notes its place, and goes away if it has been destroyed before.
#[doc(alias = "func_8080000C_chdiggerbossbattery")]
pub fn first_update<W: Hag1BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let home = this.position;
    clear(&mut this.position);
    this.set_scale(SCALE);
    local_mut::<W, Hag1BatteryLocal>(world, actor).home = home;
    draw_pause(world, actor);
    let flag = flag(world, actor);
    if world.progress_flag(flag) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// A frame of the battery: its hum, and now and then a zap to the one side of it or the other. The
/// sides are those of the map, not of the battery's yaw.
#[doc(alias = "func_80800090_chdiggerbossbattery")]
pub fn update<W: Hag1BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let home = local::<W, Hag1BatteryLocal>(world, actor).home;
    let hum = world.content().bosses.hag1_battery.hum;
    world.update_loop_sound(actor, &home, true, hum);
    let time = *world.frame_time();
    if !time.step_timer(&mut world.actors_mut().get_mut(actor).timer) {
        return;
    }
    let mut point = home;
    let yaw = if world.chance(0.5) { ZAP_YAW } else { -ZAP_YAW };
    add_assign_xz_direction(&mut point, yaw, ZAP_DISTANCE);
    point.y += ZAP_HEIGHT;
    world.electric_zap(actor, &point);
    draw_pause(world, actor);
}

/// The battery's messages: a shot destroys it, its explosion asks for the pieces' settings, its
/// activation gives it its model, and its draw is prepared. Answers whether it took the message.
///
/// # Panics
///
/// If its activation finds no model for its number (the original reads past the four), or as
/// [`Hag1BatteryServices::exploder_of_message`].
#[doc(alias = "func_80800170_chdiggerbossbattery")]
pub fn on_message<W: Hag1BatteryWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => blow_up(world, actor),
        Message::EXPLODED => {
            let exploder = world.exploder_of_message();
            let (section, shown) = PIECES_SECTION;
            world.set_exploder_section(exploder, section, shown);
            let (dust, scale) = PIECES_DUST;
            world.set_exploder_dust(exploder, dust, scale);
            world.set_exploder_impact_sound(exploder, PIECES_SOUND);
        }
        Message::ACTIVATED => {
            let models = world.content().bosses.hag1_battery.models;
            let model = models[usize::from(number(world, actor))];
            world.set_model(actor, model, 0);
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            world.set_part_selector(1, 1);
        }
        _ => return 0,
    }
    1
}

/// Destroys the battery for good: it explodes, and the nearest other actor of its id cannot be hit
/// any more either.
fn blow_up<W: Hag1BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let mut point = local::<W, Hag1BatteryLocal>(world, actor).home;
    let yaw = world.actors().get(actor).rotation.y;
    add_assign_xz_direction(&mut point, yaw, EXPLOSION_DISTANCE);
    point.y -= EXPLOSION_DROP;
    let flag = flag(world, actor);
    world.set_progress_flag(flag);
    clear_prop_flag(world, actor);
    world.explode(actor, Some(&point), EXPLOSION);
    world.start_track(JINGLE);
    let id = world.actors().get(actor).ids.actor_id();
    if let Some(other) = nearest_to_actor(world.framework(), actor, Some(id), None).actor {
        set_collidable(world, other, false);
    }
}

/// The battery's descriptor.
pub fn info<W: Hag1BatteryWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: HAG1_BATTERY,
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(W::draw_with_message_setup),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the battery: the descriptor and the hooks.
#[doc(alias = "chdiggerbossbattery_entrypoint_0")]
pub fn entry<W: Hag1BatteryWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}

/// The battery with the actor id it is registered under.
pub fn battery_kinds<W: Hag1BatteryWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(HAG1_BATTERY, entry::<W>())]
}
