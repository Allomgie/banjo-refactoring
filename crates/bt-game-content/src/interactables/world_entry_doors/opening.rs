//! The controller of a world's opening sequence (`overlays/ch/worlddoors.c`, overlay
//! `chworlddoors`): spawned by the map's cutscene message with the world's number, it finds the
//! two props that name the flight (one at the start, one at the entrance), enters a camera shot
//! that follows a giant jiggy's flight to the entrance, shrinks the jiggy there in a flash, tells
//! the entrance's door to open and lets the aftermath rumble.
//!
//! | Original | Rust |
//! |---|---|
//! | `chworlddoors_entrypoint_0` | [`opening_info`] |
//! | `func_80800000_chworlddoors` | [`emit_trail`] |
//! | `func_80800068_chworlddoors` | [`find_flight_path`] |
//! | `func_80800214_chworlddoors` | [`opening_enter_state`] |
//! | `func_80800388_chworlddoors` | [`opening_update`] |
//! | `func_808006A8_chworlddoors` | [`opening_on_message`] |
//! | `func_80800750_chworlddoors` | [`opening_on_remove`] |
//! | `func_80800798_chworlddoors` | [`opening_draw`] |
//!
//! The states (the animation numbers the original enters): 1 the approach (the camera follows the
//! jiggy; ends when the shot ends), 2 the flight, 3 the shrinking, 4 the flash, 5 the door opens,
//! 6 the aftermath.
//!
//! - **\[D\] The flight's shot, without a matching first prop.** The original passes an undefined
//!   word as the shot ([`find_flight_path`]); the port passes 0 (`DEVIATIONS.md`, Q-5a1-13).
//! - **\[A\] The actor's own fields.** The door's opening time is the actor's `target_pitch`, the
//!   aftermath's time its `target_yaw` and the entrance prop's yaw its `rotation.z`; the
//!   controller has no other use for them.
//! - **\[A\] The shake's word** is kept raw ([`WorldOpening::shake_word`]): the approach stores
//!   the handle plus one (0 for none), the aftermath stores the handle itself, and the remove
//!   hook and the flash read the word less one.

use super::WorldEntryServices;
use crate::interactables::door;
use crate::kind::{ActorInfo, KindState, local, local_mut};
use bt_audio::sfx::SourceId;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{
    Vec3, add_assign, add_assign_direction, set_direction_from_angles, short_to_float,
};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::kit::audio::{
    SoundDesc, stop_loop_sound, stop_source, update_loop_sound, update_source,
};
use bt_game_core::actors::framework::markers::set_draw_layer;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::props::NodeProp;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::progress::world_unlocks::WorldIndex;
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;

/// The sequence's states.
const APPROACH: AnimationIndex = AnimationIndex(1);
const FLIGHT: AnimationIndex = AnimationIndex(2);
const SHRINK: AnimationIndex = AnimationIndex(3);
const FLASH: AnimationIndex = AnimationIndex(4);
const DOOR_OPENS: AnimationIndex = AnimationIndex(5);
const AFTERMATH: AnimationIndex = AnimationIndex(6);

/// The controller's local state: where the flight starts (words 0 to 2), the shake's word (3),
/// where it ends (words 4 to 6) and the source of the hum (the first byte of word 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldOpening {
    /// The point the flight starts at (the entrance's prop, moved 4000 units back along the
    /// flight's direction).
    pub start: Vec3,
    /// The shake's word: the handle plus one, or the handle (see the module's \[A\]).
    pub shake_word: i32,
    /// The point the flight ends at (the entrance's prop).
    pub end: Vec3,
    /// The source of the hum while the jiggy flies and shrinks.
    pub hum: Option<SourceId>,
}

impl KindState for WorldOpening {}

/// The controller's ROM content (`D_80800990_chworlddoors` and the three tables after it).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OpeningData {
    /// The particle script of the jiggy's trail.
    pub trail: ParticleScriptRef,
    /// The hum's sound.
    pub hum: SoundDesc,
    /// The loop sound of the sequence (on the actor).
    pub loop_sound: SoundDesc,
    /// The colour of the flash.
    pub flash_colour: [i32; 3],
}

/// The ids of the two kinds of props that name the flight: the start's and the entrance's.
const START_PROPS: i32 = 0x4DC;
const END_PROPS: i32 = 0x4DD;
/// How many of each there can be.
const PROPS_LIMIT: usize = 2;
/// The value the entrance's props carry in their radius, less the world's door style.
const PROP_RADIUS_BASE: u32 = 0x32;
/// The first world number the map's message can carry, and how many worlds there are.
const FIRST_WORLD_ARGUMENT: i32 = 0x7A;
const WORLD_ARGUMENTS: i32 = 10;
/// How far behind the entrance the flight starts.
const FLIGHT_LENGTH: f32 = 4000.0;
/// The distance the trail starts behind the jiggy, and its burst.
const TRAIL_OFFSET: f32 = -50.0;
const TRAIL_COUNT: i32 = 6;
/// The camera pod's flags of the approach shot.
const APPROACH_POD_FLAGS: PodFlags = PodFlags(0x6830);
/// The sound at the start of the shrinking (a packed sound).
const SHRINK_SOUND: u32 = 0x7FFF_FC90;
/// The model of the shrinking jiggy.
const JIGGY_MODEL: u16 = 0x8CB;
/// The volume of the rumble's loop sound during the flight.
const FLIGHT_VOLUME: f32 = 24000.0;
/// The rumble's channel and the seconds each frame's request lasts.
const RUMBLE_CHANNEL: usize = 0;
const RUMBLE_FRAME: f32 = 0.1;
/// The seconds of each state.
const FLIGHT_SECONDS: f32 = 1.0;
const SHRINK_SECONDS: f32 = 0.8;
const FLASH_SECONDS: f32 = 2.0;
/// The aftermath's shake (the world 0's only) and its rumble.
const AFTERMATH_SHAKE: (ShakeAxis, f32, f32) = (ShakeAxis::FORWARDS, 50.0, 0.5);
const AFTERMATH_RUMBLE: (f32, f32) = (1.0, 0.4);

/// The controller's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chworlddoors_entrypoint_0")]
pub fn opening_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(opening_update::<W> as ActorHook<W>),
        draw: Some(opening_draw::<W>),
        on_remove: Some(opening_on_remove::<W> as ActorHook<W>),
        on_message: Some(opening_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The marker of an actor.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(
    world: &W,
    actor: ActorIndex,
) -> bt_game_core::actors::framework::markers::MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the controller has a marker")
}

/// The world the controller opens (its presentation's kind index).
fn opened_world<W: ActorWorld>(world: &W, actor: ActorIndex) -> WorldIndex {
    WorldIndex(world.actors().get(actor).presentation.kind_index() as u8)
}

/// The jiggy's trail: a burst of particles at the end of the flight, a little behind the
/// controller's direction.
#[doc(alias = "func_80800000_chworlddoors")]
pub fn emit_trail<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let end = local::<W, WorldOpening>(world, actor).end;
    let rotation = world.actors().get(actor).rotation;
    let mut point = end;
    add_assign_direction(&mut point, rotation.x, rotation.y, TRAIL_OFFSET);
    let trail = world
        .content()
        .interactables
        .world_entry_doors
        .opening
        .trail;
    world.create_from_script(&end, Some(&point), 1.0, TRAIL_COUNT, trail);
}

/// What the flight's start prop gives: the point, the camera shot and the entrance's roll.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FlightStart {
    /// The point the flight starts at.
    position: Vec3,
    /// The camera shot of the approach: the prop's low parameter less one.
    shot: i32,
    /// The roll the controller takes: the prop's high parameter.
    roll: f32,
}

/// What the flight's end prop gives: the point and the two times, in tenths of a second.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FlightEnd {
    /// The point the flight ends at.
    position: Vec3,
    /// The seconds the door takes to open (the prop's high parameter over ten).
    door_seconds: f32,
    /// The seconds the aftermath lasts (the prop's low parameter over ten).
    aftermath_seconds: f32,
}

/// The start of the flight a prop names, if the prop is of the world's entrance style.
fn flight_start(node: &NodeProp, style: u32) -> Option<FlightStart> {
    (node.radius() == style + PROP_RADIUS_BASE).then(|| {
        let mut position = Vec3::default();
        short_to_float(&mut position, &node.position);
        FlightStart {
            position,
            shot: node.parameter.low() as i32 - 1,
            roll: node.parameter.high() as f32,
        }
    })
}

/// The end of the flight a prop names, if the prop is of the world's entrance style.
fn flight_end(node: &NodeProp, style: u32) -> Option<FlightEnd> {
    (node.radius() == style + PROP_RADIUS_BASE).then(|| {
        let mut position = Vec3::default();
        short_to_float(&mut position, &node.position);
        FlightEnd {
            position,
            door_seconds: node.parameter.high() as f32 / 10.0,
            aftermath_seconds: node.parameter.low() as f32 / 10.0,
        }
    })
}

/// Finds the two props of the world's flight (the last of each kind that fits wins), sets the
/// start, the end, the roll and the door's opening and aftermath times from them, and aims the
/// controller along the flight, which starts 4000 units behind the entrance; the camera shot is
/// the start prop's low parameter less one.
///
/// Without a matching start prop the shot is 0 (the original returns an undefined word; Q-5a1-13).
#[doc(alias = "func_80800068_chworlddoors")]
pub fn find_flight_path<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) -> i32 {
    let world_index = opened_world(world, actor);
    let style = u32::from(world.door_style(world_index));
    let mut shot = 0;
    for prop in world.props_with_id(START_PROPS, PROPS_LIMIT) {
        let node = world.framework().props.node(prop);
        if let Some(start) = flight_start(&node, style) {
            local_mut::<W, WorldOpening>(world, actor).start = start.position;
            shot = start.shot;
            world.actors_mut().get_mut(actor).rotation.z = start.roll;
        }
    }
    for prop in world.props_with_id(END_PROPS, PROPS_LIMIT) {
        let node = world.framework().props.node(prop);
        if let Some(end) = flight_end(&node, style) {
            local_mut::<W, WorldOpening>(world, actor).end = end.position;
            let this = world.actors_mut().get_mut(actor);
            this.target_yaw = end.aftermath_seconds;
            this.target_pitch = end.door_seconds;
        }
    }
    let opening = local::<W, WorldOpening>(world, actor);
    let (start, end) = (opening.start, opening.end);
    let mut angles = Vec3::default();
    pitch_and_yaw_between_points(&end, &start, &mut angles);
    {
        let this = world.actors_mut().get_mut(actor);
        this.rotation.x = angles.x;
        this.rotation.y = angles.y;
    }
    let mut behind = start;
    set_direction_from_angles(&mut behind, &angles, FLIGHT_LENGTH);
    add_assign(&mut behind, &end);
    local_mut::<W, WorldOpening>(world, actor).start = behind;
    shot
}

/// Enters a state: what it sets up, then the animation of the state.
///
/// # Panics
///
/// In the state that opens the door, for an opening time that does not fit a whole number (the
/// original stops there, before it stores the timer).
#[doc(alias = "func_80800214_chworlddoors")]
pub fn opening_enter_state<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    match state {
        APPROACH => {
            let shot = find_flight_path(world, actor);
            let start = local::<W, WorldOpening>(world, actor).start;
            world.actors_mut().get_mut(actor).position = start;
            let marker = marker_of(world, actor);
            world.main_enter_pod_with_node_camera(
                Some(marker),
                Some(marker),
                shot,
                APPROACH_POD_FLAGS,
            );
            world.actors_mut().get_mut(actor).timer = 0.0;
        }
        FLIGHT => {
            local_mut::<W, WorldOpening>(world, actor).hum = None;
            world.actors_mut().get_mut(actor).timer = FLIGHT_SECONDS;
        }
        SHRINK => {
            world.actors_mut().get_mut(actor).timer = SHRINK_SECONDS;
            local_mut::<W, WorldOpening>(world, actor).hum = None;
            world.play_packed_sound(SHRINK_SOUND);
        }
        FLASH => {
            let word = local::<W, WorldOpening>(world, actor).shake_word;
            world.stop_shake(shake_to_stop(word));
            stop_loop_sound(world, actor);
            world.actors_mut().get_mut(actor).timer = FLASH_SECONDS;
            set_draw_layer(world.framework_mut(), actor, DrawLayer(3));
        }
        DOOR_OPENS => {
            let world_index = opened_world(world, actor);
            let target = world.door_target(world_index);
            let opening_time = world.actors().get(actor).target_pitch;
            send_to_actor_id(
                world,
                i32::from(target),
                door::messages::OPEN,
                truncate_to_i32(opening_time),
            );
            world.actors_mut().get_mut(actor).timer = opening_time;
        }
        AFTERMATH => {
            if opened_world(world, actor) == WorldIndex(0) {
                let (axis, amplitude, decay) = AFTERMATH_SHAKE;
                let shake = world.start_shake(axis, amplitude, decay);
                local_mut::<W, WorldOpening>(world, actor).shake_word = shake.0;
                let (strength, seconds) = AFTERMATH_RUMBLE;
                world.request_constant(RUMBLE_CHANNEL, strength, seconds);
            }
            let seconds = world.actors().get(actor).target_yaw;
            world.actors_mut().get_mut(actor).timer = seconds;
        }
        _ => {}
    }
    start_animation(world, actor, state);
}

/// The shake a word names: the word less one (the original stops the shake without asking
/// whether there is one).
fn shake_to_stop(word: i32) -> ShakeRef {
    ShakeRef(word.wrapping_sub(1))
}

/// The loop sound of the sequence at the actor's position and the volume the sound scripts take
/// from then on (a whole number; the original converts it after the sound is updated).
///
/// # Panics
///
/// For a volume that does not fit a whole number.
fn loop_and_volume<W: WorldEntryServices>(world: &mut W, actor: ActorIndex, volume: f32) {
    let position = world.actors().get(actor).position;
    let sound = world
        .content()
        .interactables
        .world_entry_doors
        .opening
        .loop_sound;
    update_loop_sound(world, actor, &position, true, sound);
    world.set_default_volume(truncate_to_i32(volume));
}

/// The loop sound, its volume and the pad's rumble of a frame of the flight.
fn rumble_loop<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    volume: f32,
    strength: f32,
) {
    loop_and_volume(world, actor, volume);
    world.request_constant(RUMBLE_CHANNEL, strength, RUMBLE_FRAME);
}

/// The hum of the flight at the actor's position.
fn update_hum<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.world_entry_doors.opening.hum;
    let hum = local::<W, WorldOpening>(world, actor).hum;
    let hum = update_source(world, hum, &position, true, sound, false);
    local_mut::<W, WorldOpening>(world, actor).hum = hum;
}

/// One frame of the sequence in its state.
///
/// # Panics
///
/// In the approach, for a camera progress far outside 0 to 1 (the volume does not fit a whole
/// number; the original stops there, after it has stored the shake).
#[doc(alias = "func_80800388_chworlddoors")]
pub fn opening_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        APPROACH => {
            let mut progress = world.main_node_camera_progress();
            if progress < 0.1 {
                progress = 0.1;
            }
            if local::<W, WorldOpening>(world, actor).shake_word == 0 {
                let shake = world.start_shake(ShakeAxis::UP, 0.0, 1.0);
                local_mut::<W, WorldOpening>(world, actor).shake_word = shake.0 + 1;
            }
            let word = local::<W, WorldOpening>(world, actor).shake_word;
            world.set_shake_amplitude(shake_to_stop(word), progress * 10.0);
            rumble_loop(world, actor, FLIGHT_VOLUME * progress, progress);
        }
        FLIGHT => {
            rumble_loop(world, actor, FLIGHT_VOLUME, 1.0);
            if step_timer(world, actor) {
                opening_enter_state(world, actor, SHRINK);
                let end = local::<W, WorldOpening>(world, actor).end;
                world.actors_mut().get_mut(actor).position = end;
            } else {
                let opening = local::<W, WorldOpening>(world, actor);
                let (start, end) = (opening.start, opening.end);
                let t = remap_clamped(world.actors().get(actor).timer, 1.0, 0.0, 0.0, 1.0);
                lerp(
                    &mut world.actors_mut().get_mut(actor).position,
                    &start,
                    &end,
                    t,
                );
            }
            update_hum(world, actor);
        }
        SHRINK => {
            if step_timer(world, actor) {
                opening_enter_state(world, actor, FLASH);
                let hum = local::<W, WorldOpening>(world, actor).hum;
                local_mut::<W, WorldOpening>(world, actor).hum = stop_source(world, hum);
                stop_loop_sound(world, actor);
            } else {
                rumble_loop(world, actor, FLIGHT_VOLUME, 1.0);
                emit_trail(world, actor);
                let timer = world.actors().get(actor).timer;
                world.actors_mut().get_mut(actor).scale =
                    remap_clamped(timer, SHRINK_SECONDS, 0.0, 1.0, 0.001);
                update_hum(world, actor);
                loop_and_volume(world, actor, FLIGHT_VOLUME);
            }
        }
        // The three timed states step their timer in the guard: until it runs out they do nothing else.
        FLASH if step_timer(world, actor) => opening_enter_state(world, actor, DOOR_OPENS),
        DOOR_OPENS if step_timer(world, actor) => opening_enter_state(world, actor, AFTERMATH),
        AFTERMATH if step_timer(world, actor) => world.end_cutscene(),
        _ => {}
    }
}

/// Steps the actor's timer, which runs out at or below zero.
fn step_timer<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) -> bool {
    super::step_actor_timer_or_expire(world, actor)
}

/// The map's message that a cutscene opens a world (with the world's cutscene number) puts the
/// controller in the approach, in its world; a number that is no world's deletes the controller.
/// The shot's end moves the approach on to the flight.
#[doc(alias = "func_808006A8_chworlddoors")]
pub fn opening_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::MAP_LOADED => {
            if (FIRST_WORLD_ARGUMENT..FIRST_WORLD_ARGUMENT + WORLD_ARGUMENTS).contains(&argument) {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .presentation
                    .set_kind_index((argument - FIRST_WORLD_ARGUMENT) as u32);
                set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
                opening_enter_state(world, actor, APPROACH);
                return 1;
            }
            super::mark_for_deletion(world, actor);
            0
        }
        Message::SHOT_END => {
            if AnimationIndex(world.actors().get(actor).territory.kind_state()) == APPROACH {
                opening_enter_state(world, actor, FLIGHT);
            }
            3
        }
        _ => 0,
    }
}

/// The removal: the shake is stopped if there is one and the loop sound if the actor has one.
#[doc(alias = "func_80800750_chworlddoors")]
pub fn opening_on_remove<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let word = local::<W, WorldOpening>(world, actor).shake_word;
    if word != 0 {
        world.stop_shake(shake_to_stop(word));
    }
    if world.actors().get(actor).loop_sound.is_some() {
        stop_loop_sound(world, actor);
    }
}

/// The draw: the controller's position is moved along its direction by its model's radius for
/// the draw and back after it. The shrinking draws the jiggy's model at the flight's end, the
/// standard model, and a flash of the screen that grows; the flight draws the standard model;
/// the flash fades.
#[doc(alias = "func_80800798_chworlddoors")]
pub fn opening_draw<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    let saved = world.actors().get(actor).position;
    let radius = world.scaled_model_radius(actor);
    {
        let this = world.actors_mut().get_mut(actor);
        let (pitch, yaw) = (this.rotation.x, this.rotation.y);
        add_assign_direction(&mut this.position, pitch, yaw, radius);
    }
    let timer = world.actors().get(actor).timer;
    let colour = world
        .content()
        .interactables
        .world_entry_doors
        .opening
        .flash_colour;
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        SHRINK => {
            let scale = remap_clamped(timer, SHRINK_SECONDS, 0.0, 0.0001, 20.0);
            let alpha = truncate_to_i32(remap_clamped(timer, SHRINK_SECONDS, 0.0, 0.0, 255.0));
            world.set_render_mode(0);
            let (end, rotation) = (
                local::<W, WorldOpening>(world, actor).end,
                world.actors().get(actor).rotation,
            );
            let asset = world.model_asset(JIGGY_MODEL);
            world.draw_model_at(list, &end, &rotation, scale, 0, asset);
            world.standard_draw(actor, list);
            world.tint_active_scissor(list, alpha, colour);
        }
        FLIGHT => world.standard_draw(actor, list),
        FLASH => {
            let alpha = truncate_to_i32(remap_clamped(timer, FLASH_SECONDS, 0.0, 255.0, 0.0));
            world.tint_active_scissor(list, alpha, colour);
        }
        _ => {}
    }
    world.actors_mut().get_mut(actor).position = saved;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_core::math::vec3::ShortVec3;
    use bt_game_core::actors::framework::props::{NodeParameter, NodeShape};

    /// A node prop of the radius `radius` at (10, -20, 30) with the parameter word `parameter`.
    fn node(radius: u32, parameter: u32) -> NodeProp {
        let mut shape = NodeShape::default();
        shape.set_radius(radius);
        NodeProp {
            position: ShortVec3 {
                x: 10,
                y: -20,
                z: 30,
            },
            shape,
            parameter: NodeParameter(parameter),
            ..NodeProp::default()
        }
    }

    #[test]
    fn the_start_prop_gives_its_point_its_shot_and_its_roll() {
        // The roll is the high part, the shot the low part less one.
        let prop = node(0x32 + 3, (45 << 23) | 5);
        let start = flight_start(&prop, 3).expect("a prop of the style");
        assert_eq!(start.position, Vec3::new(10.0, -20.0, 30.0));
        assert_eq!(start.shot, 4);
        assert_eq!(start.roll, 45.0);
    }

    #[test]
    fn a_start_prop_with_no_low_part_asks_for_the_shot_before_the_first() {
        let start = flight_start(&node(0x32, 0), 0).expect("a prop of the style");
        assert_eq!(start.shot, -1);
    }

    #[test]
    fn the_end_prop_gives_its_point_and_two_times_in_tenths_of_seconds() {
        let prop = node(0x32 + 1, (25 << 23) | 15);
        let end = flight_end(&prop, 1).expect("a prop of the style");
        assert_eq!(end.position, Vec3::new(10.0, -20.0, 30.0));
        assert_eq!(end.door_seconds, 2.5);
        assert_eq!(end.aftermath_seconds, 1.5);
    }

    #[test]
    fn the_shake_to_stop_is_the_word_less_one_even_for_none() {
        assert_eq!(shake_to_stop(5), ShakeRef(4));
        assert_eq!(shake_to_stop(1), ShakeRef(0));
        // The original stops the shake without asking whether there is one: no word names the shake before the first.
        assert_eq!(shake_to_stop(0), ShakeRef(-1));
        assert_eq!(shake_to_stop(i32::MIN), ShakeRef(i32::MAX));
    }

    #[test]
    fn a_prop_of_another_style_is_not_the_flight() {
        let prop = node(0x32 + 2, 7);
        assert_eq!(flight_start(&prop, 3), None);
        assert_eq!(flight_end(&prop, 3), None);
        assert_eq!(flight_start(&prop, 1), None);
    }
}
