//! The entrance of Cauldron Keep (TU `ch/cauldronentrydoor.c`, overlay `chcauldronentrydoor`, 10
//! functions): an electrified door and the drawbridge that two switches lower.
//!
//! - The **door** (0x395) is a fading door of the door library that follows the flag 0x58E. While
//!   the bridge is not down (the flag 0x436 is set once it is) it shocks: a frame in which it is
//!   in view, now and then an arc crackles in the box of its model, and a strike zaps at the
//!   contact and turns it off for a moment. Its data block 1 holds that box ([`SparkBox`]).
//! - The **drawbridge** (0x49F) keeps which of its two switches are down in the ids word
//!   ([`SwitchPair`]); when both are, it sets the flag 0x436, shows
//!   itself with a camera shot and, after a short wait, lowers with a speed that grows by a factor
//!   every frame, the screen shaking when it lands.
//!
//! | Original | Rust |
//! |---|---|
//! | `chcauldronentrydoor_entrypoint_1` | [`keep_entry_door_info`] |
//! | `func_80800000_chcauldronentrydoor` | [`keep_entry_door_first_update`] |
//! | `func_808000C8_chcauldronentrydoor` | [`keep_entry_door_update`] |
//! | `func_80800168_chcauldronentrydoor` | [`keep_entry_door_on_message`] |
//! | `chcauldronentrydoor_entrypoint_2` | [`drawbridge_info`] |
//! | `func_808001FC_chcauldronentrydoor` | [`drawbridge_first_update`] |
//! | `func_80800274_chcauldronentrydoor` | [`drawbridge_on_message`] |
//! | `func_80800398_chcauldronentrydoor` | [`drawbridge_update`] |
//! | `func_80800370_chcauldronentrydoor` | [`keep_entry_on_remove`] (both kinds) |
//! | `chcauldronentrydoor_entrypoint_0` | [`stop_landing_shake`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The door does not forward** the messages it does not know to the door library: it
//!   answers 0 (the other members answer the library's reply).
//! - **\[D\] The delayed call** that ends the landing shake is written without parameters; the
//!   shake's number passes through in the register ([`stop_landing_shake`] takes it as the timed
//!   call's word).
//! - **The bridge counts frames, not seconds:** the wait and the speed are per frame, as the
//!   original's (frame-rate dependent).
//! - **The standard slots.** The descriptors' other slots hold the framework's functions; the
//!   kinds set only their own hooks, as the other kinds of the content do.

use super::grill_door::{SwitchPair, set_switch_pair, switch_pair};
use crate::interactables::door::run::kind_state;
use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindBlock, KindEntry, KindState, block, block_mut, local, local_mut};
use bt_core::math::vec3::Vec3;
use bt_core::time::TimedCall;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, play_one_shot, update_loop_sound};
use bt_game_core::actors::framework::markers::{set_collidable, set_draw_layer};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::{ActorIndex, ActorWorld, MarkerId};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;

/// The overlay `chcauldronentrydoor`'s place in the overlay table.
const OVERLAY: u16 = 509;

/// The actor ids of the door and of the drawbridge.
pub const KEEP_ENTRY_DOOR: ActorId = ActorId(0x395);
pub const DRAWBRIDGE: ActorId = ActorId(0x49F);

/// The flag the door follows (`PHYSICAL_CK_DOOR_OPEN`), and the flag that says the bridge is
/// down (`PHYSICAL_CK_DRAWBRIDGE_OPEN`).
const DOOR_OPEN: GameFlag = GameFlag(0x58E);
const BRIDGE_DOWN: GameFlag = GameFlag(0x436);

/// The drawbridge's messages from its two switches: each switch's bit is cleared by its released
/// message and set by its pressed message (the original's 0x68 to 0x6B).
pub mod messages {
    use bt_game_core::actors::framework::Message;

    /// The first switch came up.
    pub const SWITCH_1_RELEASED: Message = Message(0x68);
    /// The first switch went down.
    pub const SWITCH_1_PRESSED: Message = Message(0x69);
    /// The second switch came up.
    pub const SWITCH_2_RELEASED: Message = Message(0x6A);
    /// The second switch went down.
    pub const SWITCH_2_PRESSED: Message = Message(0x6B);
}

/// The door's sound preset, the seconds of its motion and delay, its shot and the shot's options.
const SOUND_PRESET: usize = 0xB;
const MOVE_SECONDS: f32 = 1.0;
const OPEN_DELAY_SECONDS: f32 = 2.0;
const OPENING_SHOT: u8 = 0x56;
const OPENING_SHOT_OPTIONS: u16 = 0x14;

/// The cutscene whose running deletes the door, and the layer the door is drawn in.
const DELETING_CUTSCENE: i32 = 0x5B;
const DOOR_LAYER: DrawLayer = DrawLayer(0);

/// How far above the box's low corner its high corner's depth is put.
const BOX_DEPTH: f32 = 40.0;

/// How likely a frame an arc crackles in.
const ARC_CHANCE: f32 = 0.2;

/// The seconds the door is off after a strike.
const STUN: f32 = 0.2;

/// The music track that plays when the door opens and when the bridge is released.
const TRACK: i32 = 0xE;

/// The drawbridge's pose: the angles in degrees it starts at when it is up and when it is down,
/// its first speed, the factor the speed grows by every frame, and the frames it waits.
const UP_ANGLE: f32 = 270.0;
const DOWN_ANGLE: f32 = 360.0;
const FIRST_SPEED: f32 = 0.5;
const SPEED_GROWTH: f32 = 1.16;
const WAIT_FRAMES: f32 = 25.0;

/// The camera node of the bridge's shot and its flags.
const BRIDGE_SHOT_NODE: i32 = 4;
const BRIDGE_SHOT_FLAGS: PodFlags = PodFlags(16);

/// The landing's shake: its strength and decay, the seconds before it stops.
const SHAKE_AMPLITUDE: f32 = 20.0;
const SHAKE_DECAY: f32 = 1.0;
const SHAKE_SECONDS: f32 = 0.7;

/// The bridge's states: waiting, lowering, down.
const BRIDGE_WAITING: AnimationIndex = AnimationIndex(1);
const BRIDGE_LOWERING: AnimationIndex = AnimationIndex(2);
const BRIDGE_DOWN_STATE: AnimationIndex = AnimationIndex(3);

/// What the door and the bridge ask of the game outside the door library's bundle: one method per
/// callee whose port item is bound by more than the library's world (rule 19a).
pub trait CauldronKeepEntryServices: DoorWorld {
    /// `func_800DC298`: true with a probability (`Rng::chance`, behind `EngineWorld::rng_mut`).
    fn chance(&mut self, probability: f32) -> bool;

    /// `_chelectricfence_entrypoint_2`: a spark arc between two points of a box
    /// (`electric_sparks::electric_arc`; bound `ElectricSparkBounds`).
    fn electric_arc(&mut self, actor: ActorIndex, box_min: &Vec3, box_max: &Vec3);

    /// `_chelectricfence_entrypoint_1`: the zap at a position (`electric_sparks::electric_zap`;
    /// bound `ElectricSparkBounds`).
    fn electric_zap(&mut self, actor: ActorIndex, position: &Vec3);

    /// `func_800EC75C`: the radius and the centre of a marker's sphere (`markers::bounds`; bound
    /// `ActorWorld + ModelWorld`).
    fn bounds(&mut self, marker: MarkerId) -> (f32, Vec3);

    /// `func_80100094`: fetches the actor's data block `slot`; the typed block is then read with
    /// [`block`] (the original asks for it where it uses it).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);

    /// `func_80104004`: the bounds of the actor's model, scaled (`metrics::scaled_model_bounds`;
    /// bound `ResourceWorld`).
    fn scaled_model_bounds(&mut self, actor: ActorIndex) -> Option<(Vec3, Vec3)>;
}

/// The door's sounds and the bridge's (`D_80800520_chcauldronentrydoor`, `D_80800534_`,
/// `D_80800540_`): ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CauldronKeepEntryData {
    /// The door's humming loop.
    pub hum: SoundDesc,
    /// The sound of the bridge landing.
    pub landing: SoundDesc,
    /// The loop while the bridge lowers.
    pub lowering: SoundDesc,
}

/// The door's local block (word 4): the seconds the door has left off after a strike.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeepEntryDoor {
    /// Word 4 (+0x28).
    pub shock_cooldown: f32,
}

impl KindState for KeepEntryDoor {}

/// The door's data block 1 (0x18 bytes): the box of its model, scaled; the high corner's depth is
/// 40 units above the low corner's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SparkBox {
    /// The box's low corner.
    pub low: Vec3,
    /// The box's high corner.
    pub high: Vec3,
}

impl KindState for SparkBox {}

/// The bridge's local block (words 0 to 2): the frames waited, the angle it has lowered to and its
/// speed per frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawbridge {
    /// Word 0 (+0x18).
    pub waited_frames: f32,
    /// Word 1 (+0x1C).
    pub angle: f32,
    /// Word 2 (+0x20).
    pub speed: f32,
}

impl KindState for Drawbridge {}

/// The door's data block 1 as the constructor makes it from the descriptor's size.
fn spark_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(SparkBox::default());
    block
}

/// The kinds of the module with the actor id each is registered under.
pub fn cauldron_keep_entry_door_kinds<W: CauldronKeepEntryServices>() -> Vec<(ActorId, KindEntry<W>)>
{
    vec![
        (
            KEEP_ENTRY_DOOR,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_0550),
                info: keep_entry_door_info::<W>,
            },
        ),
        (
            DRAWBRIDGE,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_0598),
                info: drawbridge_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the door (`chcauldronentrydoor_entrypoint_1`): its own update, first update
/// and message hook, the empty remove hook, and the box in data block 1.
#[doc(alias = "chcauldronentrydoor_entrypoint_1")]
pub fn keep_entry_door_info<W: CauldronKeepEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(keep_entry_door_update::<W> as ActorHook<W>),
        on_remove: Some(keep_entry_on_remove::<W> as ActorHook<W>),
        data_blocks: [None, Some(spark_block)],
        first_update: Some(keep_entry_door_first_update::<W> as ActorHook<W>),
        on_message: Some(keep_entry_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the drawbridge (`chcauldronentrydoor_entrypoint_2`).
#[doc(alias = "chcauldronentrydoor_entrypoint_2")]
pub fn drawbridge_info<W: CauldronKeepEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(drawbridge_update::<W> as ActorHook<W>),
        on_remove: Some(keep_entry_on_remove::<W> as ActorHook<W>),
        first_update: Some(drawbridge_first_update::<W> as ActorHook<W>),
        on_message: Some(drawbridge_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door's first update (`func_80800000_chcauldronentrydoor`): builds the door as a fading
/// door that follows the flag; if it exists it takes its time, delay, sounds and shot. Then the
/// door goes to its layer, keeps the box of its model (the high corner's depth 40 units above the
/// low corner's) and is deleted when the cutscene 0x5B runs.
#[doc(alias = "func_80800000_chcauldronentrydoor")]
pub fn keep_entry_door_first_update<W: CauldronKeepEntryServices>(
    world: &mut W,
    actor: ActorIndex,
) {
    world.fetch_data_block(actor, 1);
    if door::make_fading(world, actor, DoorOptions::DELETE_WHEN_OPEN, Some(DOOR_OPEN)).exists() {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::set_open_delay(world, actor, OPEN_DELAY_SECONDS);
        door::use_sound_preset(world, actor, SOUND_PRESET);
        door::set_event(world, actor, 0, OPENING_SHOT, OPENING_SHOT_OPTIONS);
    }
    set_draw_layer(world.framework_mut(), actor, DOOR_LAYER);
    let bounds = world.scaled_model_bounds(actor);
    let spark = block_mut::<W, SparkBox>(world, actor, 1);
    if let Some((low, high)) = bounds {
        spark.low = low;
        spark.high = high;
    }
    spark.high.z = spark.low.z + BOX_DEPTH;
    if world.cutscene_runs(DELETING_CUTSCENE) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// The door's update (`func_808000C8_chcauldronentrydoor`): the door hums; the strike's cooldown
/// counts down and the door is collidable again when it ends; on a frame the door is in view and
/// the bridge is not down, an arc now and then crackles in its box; then the library's update.
#[doc(alias = "func_808000C8_chcauldronentrydoor")]
pub fn keep_entry_door_update<W: CauldronKeepEntryServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let hum = world.content().interactables.cauldron_keep_entry.hum;
    update_loop_sound(world, actor, &position, true, hum);
    let mut cooldown = local::<W, KeepEntryDoor>(world, actor).shock_cooldown;
    let ended = world.frame_time().step_timer(&mut cooldown);
    local_mut::<W, KeepEntryDoor>(world, actor).shock_cooldown = cooldown;
    if ended {
        set_collidable(world, actor, true);
    }
    let in_view = world.actors().get(actor).activity.drawn_this_frame();
    if in_view && world.progress_flag(BRIDGE_DOWN) && world.chance(ARC_CHANCE) {
        world.fetch_data_block(actor, 1);
        let spark = block::<W, SparkBox>(world, actor, 1).clone();
        world.electric_arc(actor, &spark.low, &spark.high);
    }
    door::update(world, actor);
}

/// The door's message hook (`func_80800168_chcauldronentrydoor`): opening it starts the music
/// track unless it plays, and is the library's; a strike zaps at the contact, turns the door off
/// for a moment and answers 1; every other message answers 0.
#[doc(alias = "func_80800168_chcauldronentrydoor")]
pub fn keep_entry_door_on_message<W: CauldronKeepEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        door::messages::OPEN => {
            world.start_track_if_free(TRACK);
            door::on_message(world, actor, message, argument)
        }
        Message::STRUCK => {
            let contact = word_marker(argument as u32).expect("a strike has a marker");
            let (_, position) = world.bounds(contact);
            world.electric_zap(actor, &position);
            set_collidable(world, actor, false);
            local_mut::<W, KeepEntryDoor>(world, actor).shock_cooldown = STUN;
            1
        }
        _ => 0,
    }
}

/// The remove hook of both kinds (`func_80800370_chcauldronentrydoor`): empty.
#[doc(alias = "func_80800370_chcauldronentrydoor")]
pub fn keep_entry_on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// The bridge's first update (`func_808001FC_chcauldronentrydoor`): clears the pair; the bridge
/// starts at its lowered angle if the flag says it is down and at the raised one otherwise, and
/// has its first speed; the pitch is the angle.
#[doc(alias = "func_808001FC_chcauldronentrydoor")]
pub fn drawbridge_first_update<W: CauldronKeepEntryServices>(world: &mut W, actor: ActorIndex) {
    set_switch_pair(world, actor, SwitchPair::NEITHER);
    let angle = if world.progress_flag(BRIDGE_DOWN) {
        DOWN_ANGLE
    } else {
        UP_ANGLE
    };
    *local_mut::<W, Drawbridge>(world, actor) = Drawbridge {
        waited_frames: 0.0,
        angle,
        speed: FIRST_SPEED,
    };
    world.actors_mut().get_mut(actor).rotation.x = angle;
}

/// The bridge's message hook (`func_80800274_chcauldronentrydoor`): the activation sets its pitch
/// from the angle and answers 1; while the bridge is not down, one of the four switch messages
/// changes the pair, and when both are down the flag is set, the camera shows the bridge and the
/// track starts; the reply is 1. Everything else answers 0.
#[doc(alias = "func_80800274_chcauldronentrydoor")]
pub fn drawbridge_on_message<W: CauldronKeepEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message == Message::ACTIVATED {
        let angle = local::<W, Drawbridge>(world, actor).angle;
        world.actors_mut().get_mut(actor).rotation.x = angle;
        return 1;
    }
    if world.progress_flag(BRIDGE_DOWN) {
        return 0;
    }
    let offset = message.0 - messages::SWITCH_1_RELEASED.0;
    if !(0..4).contains(&offset) {
        return 0;
    }
    let pair = switch_pair(world, actor).after(offset);
    set_switch_pair(world, actor, pair);
    if switch_pair(world, actor) == SwitchPair::BOTH {
        world.set_progress_flag(BRIDGE_DOWN);
        let marker = world.actors().get(actor).marker;
        world.main_enter_pod_with_node_camera(marker, None, BRIDGE_SHOT_NODE, BRIDGE_SHOT_FLAGS);
        world.start_track_if_free(TRACK);
    }
    1
}

/// The bridge's update (`func_80800398_chcauldronentrydoor`): once both switches are down it waits
/// 25 frames, then lowers with a speed that grows by 16 percent every frame until the angle
/// reaches 360 degrees; it then lands, with a sound and a shake of the screen that ends after
/// 0.7 seconds. The pitch is the angle.
#[doc(alias = "func_80800398_chcauldronentrydoor")]
pub fn drawbridge_update<W: CauldronKeepEntryServices>(world: &mut W, actor: ActorIndex) {
    if switch_pair(world, actor) == SwitchPair::BOTH {
        match kind_state(world, actor) {
            BRIDGE_WAITING => {
                let bridge = local_mut::<W, Drawbridge>(world, actor);
                bridge.waited_frames += 1.0;
                if bridge.waited_frames > WAIT_FRAMES {
                    start_animation(world, actor, BRIDGE_LOWERING);
                }
            }
            BRIDGE_LOWERING => {
                let Drawbridge { angle, speed, .. } = *local::<W, Drawbridge>(world, actor);
                if angle < DOWN_ANGLE {
                    let bridge = local_mut::<W, Drawbridge>(world, actor);
                    bridge.angle = angle + speed;
                    bridge.speed = speed * SPEED_GROWTH;
                    if bridge.angle > DOWN_ANGLE {
                        bridge.angle = DOWN_ANGLE;
                    }
                    let position = world.actors().get(actor).position;
                    let sound = world.content().interactables.cauldron_keep_entry.lowering;
                    update_loop_sound(world, actor, &position, true, sound);
                } else {
                    start_animation(world, actor, BRIDGE_DOWN_STATE);
                    let position = world.actors().get(actor).position;
                    let sound = world.content().interactables.cauldron_keep_entry.landing;
                    play_one_shot(world, actor, Some(&position), sound);
                    let shake = world.start_shake(ShakeAxis::UP, SHAKE_AMPLITUDE, SHAKE_DECAY);
                    world.timed_calls_mut().schedule(
                        SHAKE_SECONDS,
                        TimedCall::OneArg(stop_landing_shake::<W>, shake.0 as u32),
                    );
                }
            }
            _ => {}
        }
    }
    let angle = local::<W, Drawbridge>(world, actor).angle;
    world.actors_mut().get_mut(actor).rotation.x = angle;
}

/// Stops the landing's shake (`chcauldronentrydoor_entrypoint_0`, the delayed call): the word is
/// the shake's number.
#[doc(alias = "chcauldronentrydoor_entrypoint_0")]
pub fn stop_landing_shake<W: CauldronKeepEntryServices>(world: &mut W, word: u32) {
    world.stop_shake(ShakeRef(word as i32));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_are_the_originals() {
        assert_eq!(KEEP_ENTRY_DOOR, ActorId(0x395));
        assert_eq!(DRAWBRIDGE, ActorId(0x49F));
        assert_eq!((DOOR_OPEN, BRIDGE_DOWN), (GameFlag(0x58E), GameFlag(0x436)));
        assert_eq!(messages::SWITCH_1_RELEASED, Message(0x68));
        assert_eq!(messages::SWITCH_1_PRESSED, Message(0x69));
        assert_eq!(messages::SWITCH_2_RELEASED, Message(0x6A));
        assert_eq!(messages::SWITCH_2_PRESSED, Message(0x6B));
        assert_eq!((UP_ANGLE, DOWN_ANGLE), (270.0, 360.0));
        assert_eq!(SPEED_GROWTH, 1.16);
    }
}
