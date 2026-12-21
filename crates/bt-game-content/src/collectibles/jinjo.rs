//! The Jinjo (`overlays/ch/jinjo.c`, overlay `chjinjo`, 18 functions): the 45 Jinjos of the game, in nine
//! families of five (collectible category 0). A Jinjo idles, looks around, waves and turns to the player; the
//! player's touch makes it jump and dance, marks it collected, shows the family's counter and, once its family is
//! complete, starts the family's return (a cutscene in Jinjo Village, or the family's dialog). The village
//! Jinjo ([`VILLAGE_JINJO`]) stands in a family's house, one per Jinjo found, and shares the hooks. The overlay
//! also holds the tables that tie a family to its house's map ([`family_of_map`], [`map_of_family`]), which
//! the family cutscene's controller ([`family_cutscene`]) uses.
//!
//! | Original | Rust |
//! |---|---|
//! | `chjinjo_entrypoint_5`, `chjinjo_entrypoint_6` | [`jinjo_entry`], [`jinjo_info`], [`village_jinjo_entry`], [`village_jinjo_info`] |
//! | `func_80800000_chjinjo` | [`first_update`] |
//! | `func_808000DC_chjinjo` | [`character`] |
//! | `chjinjo_entrypoint_0` | [`family_character`] |
//! | `func_80800120_chjinjo` | [`on_remove`] |
//! | `chjinjo_entrypoint_1` | [`award_family_jiggy`] |
//! | `chjinjo_entrypoint_2` | [`family_of_map`] |
//! | `chjinjo_entrypoint_3` | [`map_of_family`] |
//! | `func_808002E0_chjinjo` | [`update`] |
//! | `chjinjo_entrypoint_4` | [`start_family_cutscene`] |
//! | `func_80800C10_chjinjo` | [`on_message`] |
//! | `func_80800EE4_chjinjo` | [`turn_sound`] |
//! | `func_80800F14_chjinjo` | [`idle_sound`] |
//! | `func_80800F80_chjinjo` | [`wave_sound`] |
//! | `func_80800FC4_chjinjo` | [`family_dialog`] |
//! | `func_8080102C_chjinjo` | [`award_if_pending`] |
//! | `func_80801098_chjinjo` | [`after_collect`] |
//!
//! # Equivalence decisions
//!
//! - **The Jinjo's words** are views of the actor's own fields, named by what they mean here: the animation's
//!   state is the kind state (+0x70 bits 15 to 10, the index [`play_animation`](shared::JinjoServices::play_animation)
//!   stores); the turns left before the dance are the presentation's kind index (+0x79 bits 7 to 4); a Jinjo that
//!   looks at the camera, not the player, has the behaviour's bit 29 (`looks_at_camera`); the award that waits
//!   for the family to be complete is the behaviour's talk latch (+0x74 bit 30, `award_pending`); the family
//!   cutscene's choice is the lifecycle's bit 19 (`plays_family_cutscene`); the sparkles of the registry are bit
//!   20 (`sparkles`). The word the original keeps at +0x74 bit 20 as "visible" is the framework's
//!   `has_blob_shadow`: `hide` clears it and copies it to the lifecycle's `visible` bit, as the original does.
//! - **The family** of a Jinjo is the registry's (`Collectibles::jinjo_family`, 0 to 8), and the village Jinjo's
//!   is the family of the house's map ([`family_of_map`] of the current map). The tables the characters and the
//!   dialogs are read from have ten rows (the last is the table's padding); a family past them stops the port
//!   where the original reads what follows the table.
//! - **\[A\]** `family_of_map` can answer -1 (no house), which the village Jinjo's first update hands to
//!   `jinjos_found` as it is: the port passes the same bits (`-1 as u32`), the registry's count of a family that
//!   does not exist is its own matter.
//! - **\[A\]** A model without bone 3 would leave the twinkle's point unwritten in the original; the port uses the
//!   origin there. The Jinjo's model has the bone.
//! - **\[D\]** `chjinjo_entrypoint_1` and `_4`, `func_80800EE4`, `_F14` and `_F80` are declared `s32` or `int` and
//!   return nothing; the value `chjinjo_entrypoint_1` takes (0 or 1) is the `silent` flag here.
//! - **The update's animation calls** are the original's, one for one: every `func_80101F24` and `func_80101E14`
//!   of a branch is its own call, so the service sees the same sequence.

use bt_core::math::angle::{signed_angle_difference, yaw_towards_point};
use bt_core::math::vec3::{Vec3, add_assign, add_assign_direction, scale_assign, subtract_assign};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::world::manager::MapId;

use self::shared::JinjoServices;
use super::jiggy::shared::{follow_path_hook, standard_draw_hook};
use super::pickups::shared::kind_entry;
use crate::kind::{KindState, local_mut};

pub mod family_cutscene;
pub mod shared;

#[cfg(test)]
pub(crate) mod tests;

/// The actor id of the Jinjo.
pub const JINJO: ActorId = ActorId(0x1F4);

/// The actor id of the village Jinjo, which stands in a family's house.
pub const VILLAGE_JINJO: ActorId = ActorId(0x48F);

/// The overlay `chjinjo`'s place in the overlay table.
const OVERLAY: u16 = 425;

/// Where the descriptors lie (`D_808013A4_chjinjo`, `D_808013EC_chjinjo`).
const JINJO_DESCRIPTOR: u32 = 0x8080_13A4;
const VILLAGE_DESCRIPTOR: u32 = 0x8080_13EC;

/// The message that makes the village Jinjos appear (`JINJO_APPEAR`, 0x7E): the family cutscene's controller
/// sends it to every actor of the village Jinjo's id.
pub const JINJO_APPEAR: Message = Message(0x7E);

/// The animation states of the Jinjo (the kind state, the index into its table).
const IDLE: u32 = 1;
const LOOK: u32 = 2;
const WAVE: u32 = 3;
const TURN: u32 = 4;
const JUMP: u32 = 6;
const DANCE: u32 = 7;
const DANCE_END: u32 = 8;
const LEAVE: u32 = 9;

/// A touch counts while the Jinjo is below this state (it has not been touched yet).
const TOUCHABLE_BELOW: u32 = 5;

/// The flag that deletes a Jinjo whose world is done with, and the flags of the family's return.
const REMOVAL_FLAG: GameFlag = GameFlag(0x653);
const FIRST_JINJO_DIALOG_FLAG: GameFlag = GameFlag(0x35);
const FAMILY_RETURN_FLAG: GameFlag = GameFlag(0x43D);
/// The first of the four flags that keep the family that was completed last.
pub(crate) const LAST_FAMILY_FLAG: GameFlag = GameFlag(0x6D0);
/// The width of that counter in flags.
pub(crate) const LAST_FAMILY_BITS: i32 = 4;

/// The map of Jinjo Village.
pub(crate) const JINJO_VILLAGE: MapId = MapId(0x142);

/// The cutscene of the family's return.
pub(crate) const RETURN_CUTSCENE: i32 = 0x84;

/// The track of the Jinjo Village's music, ducked while the Jinjo dances, and the track of the dance's loop.
const MUSIC_TRACK: i32 = 2;
const DANCE_TRACK: i32 = 0x1C;
const APPEAR_TRACK: i32 = 0x10;

/// The first-time dialog of the first Jinjo and the dialog options of the dialogs of the family.
const FIRST_JINJO_DIALOG: i32 = 0xCDA;
const FIRST_JINJO_OPTIONS: u32 = 0xC;
const FAMILY_DIALOG_OPTIONS: u32 = 0x44;

/// The HUD item of the first family's counter and the registry's number of the first family's jiggy.
const FAMILY_COUNTER_FIRST: u32 = 0xE1;
const FAMILY_JIGGY_FIRST: u32 = 0x51;

/// The model slot and the first texture of the family's colour.
const TEXTURE_SLOT: u16 = 0x643;
const TEXTURE_FIRST: i32 = 0xC31;

/// The actor the village Jinjo's appearance spawns, and its placement value.
const APPEAR_SPARKLE: ActorId = ActorId(0x4D6);
const APPEAR_SPARKLE_PLACEMENT: u32 = 0x32;

/// The registry number the Jinjo of the camera's-eye view has (`COLLECTIBLE_NUMBER`).
const CAMERA_JINJO: u32 = 0x1E;

/// The animation times the update's branches test.
const END_OF_ANIMATION: f32 = 0.999;
const LOOK_AROUND_CHANCE: f32 = 0.015;
const WAVE_TOLERANCE: f32 = 55.0;
const TURN_AWAY_ANGLE: f32 = 45.0;

/// The turn the Jinjo makes towards the player, in degrees a second.
const TURN_SPEED: f32 = 80.0;
const FAST_TURN_SPEED: f32 = 120.0;

/// The dance's constants: how fast the Jinjo drifts to the player, the twinkles' tries, chance and distance.
const DRIFT_VELOCITY_FACTOR: f32 = 6.0;
const DRIFT_FACTOR: f32 = 3.0;
const TWINKLE_TRIES: usize = 4;
const TWINKLE_CHANCE: f32 = 0.3;
const TWINKLE_DISTANCE: f32 = 15.0;
const TWINKLE_BONE: i32 = 3;

/// The share of the dance's animation in which the state 7 drifts and turns, and the state 8 drifts.
const DANCE_DRIFT_FROM: f32 = 0.1;
const DANCE_DRIFT_UNTIL: f32 = 0.8;
const DANCE_TURN_UNTIL: f32 = 0.2;
const DANCE_FADE_FROM: f32 = 0.75;
const DANCE_FADE_FAST_FROM: f32 = 0.9;
const FADE_STEP: i32 = 7;
const FAST_FADE_STEP: i32 = 21;

/// The dance's sounds: the number of the stomp and the clap, the sound at the end, the volume of the sounds.
const STOMP_SOUND: i32 = 0x4A2;
const CLAP_SOUND: i32 = 0x43A;
const END_SOUND: i32 = 0x411;
const SOUND_VOLUME: i32 = 0x7FFF;
const SOUND_NEAR: f32 = 300.0;
const SOUND_FAR: f32 = 2000.0;
/// The volume the music is ducked to while the Jinjo jumps and the time the track fades out over.
const DUCKED_VOLUME: i32 = 0x6D60;
const FADE_OUT_TIME: i32 = 4000;

/// The state of a Jinjo in its local block: word 4 is the player who touched it, word 5 whether the dance's loop
/// is running.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JinjoLocal {
    /// Word 4: the toucher the award waits for.
    pub toucher: PlayerSlot,
    /// Word 5: the dance's loop sound and music track run.
    pub loop_running: bool,
}

impl KindState for JinjoLocal {}

/// The ROM content of the Jinjo's overlay.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JinjoData {
    /// The houses' maps and the family each is for (`D_80801300_chjinjo` and `D_80801304_chjinjo`: the first row
    /// stands alone, eight rows follow).
    pub maps: Vec<(MapId, i16)>,
    /// The character of each family (`D_80801368_chjinjo`, ten rows, the last is the padding).
    pub characters: [i16; 10],
    /// The dialog of each family (`D_80801390_chjinjo`, ten rows, the last is the padding).
    pub lines: [u16; 10],
    /// The sound of the touch (`D_80801324_chjinjo`).
    pub collect_sound: SoundScriptRef,
    /// The sound of the wave (`D_80801330_chjinjo`).
    pub wave_sound: SoundScriptRef,
    /// The sound of the look around: the Jinjo's, the village Jinjo's (`D_8080133C_chjinjo`,
    /// `D_80801348_chjinjo`).
    pub idle_sounds: [SoundScriptRef; 2],
    /// The sound of the turn (`D_80801358_chjinjo`).
    pub turn_sound: SoundScriptRef,
    /// The loop sound of the dance (`D_8080137C_chjinjo`).
    pub dance_loop: SoundScriptRef,
}

/// Whether the Jinjo looks at the camera, not the player (the behaviour's bit 29).
fn looks_at_camera<W: JinjoServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.kind_behaviour_bit_29()
}

/// Whether the award of the family's jiggy waits for the family to be complete (the behaviour's talk latch,
/// +0x74 bit 30).
fn award_pending<W: JinjoServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.talk_latched()
}

/// Whether the family's return is the cutscene (the lifecycle's bit 19), not the dialog.
fn plays_family_cutscene<W: JinjoServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch_2()
}

/// Whether the registry's sparkles are on (the lifecycle's bit 20).
fn sparkles<W: JinjoServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

/// The animation's state (the kind state).
fn state<W: JinjoServices>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// Whether the actor is the village Jinjo.
fn is_village<W: JinjoServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).ids.actor_id() == VILLAGE_JINJO
}

/// The Jinjo's registry number (the kind's own value of its ids).
fn number<W: JinjoServices>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).ids.kind_value()
}

/// The Jinjo's family: the village Jinjo's is its house's, the others' the registry's.
fn family_of<W: JinjoServices>(world: &mut W, actor: ActorIndex) -> i32 {
    if is_village(world, actor) {
        i32::from(family_of_map(world, None))
    } else {
        let number = number(world, actor);
        world.jinjo_family(number) as i32
    }
}

/// Clears the bit the original calls "visible" and copies it to the lifecycle's own `visible` bit.
fn hide<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_has_blob_shadow(false);
    let visible = this.behaviour.has_blob_shadow();
    this.lifecycle.set_visible(visible);
}

/// `func_80800000_chjinjo`: the first update: the turn count starts at 1; a Jinjo whose world is done with is
/// deleted, and so is a village Jinjo for a family member that has not been found yet (its place says which); one
/// the registry asked to sparkle starts the music's track.
#[doc(alias = "func_80800000_chjinjo")]
pub fn first_update<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_kind_index(1);
    if world.flag_is_set(REMOVAL_FLAG) {
        world.mark_for_deletion(actor);
    }
    let family = family_of(world, actor);
    if is_village(world, actor) {
        let found = world.jinjos_found(family as u32);
        if found as f32 <= world.actors().get(actor).rotation.y {
            world.mark_for_deletion(actor);
        }
    }
    if sparkles(world, actor) {
        world.start_track(APPEAR_TRACK);
    }
}

/// `func_808000DC_chjinjo`: the character of the Jinjo's family.
///
/// # Panics
///
/// As [`family_character`].
#[doc(alias = "func_808000DC_chjinjo")]
pub fn character<W: JinjoServices>(world: &mut W, actor: ActorIndex) -> i16 {
    let number = number(world, actor);
    let family = world.jinjo_family(number);
    family_character(&world.content().collectibles.jinjo, family)
}

/// `chjinjo_entrypoint_0`: the character of a family.
///
/// # Panics
///
/// If the family is past the table's ten rows.
#[doc(alias = "chjinjo_entrypoint_0")]
pub fn family_character(data: &JinjoData, family: u32) -> i16 {
    data.characters[family as usize]
}

/// `func_80800120_chjinjo`: the removal: a dance that is still running stops its music track, an award that waits
/// is given (silently) and the expression block is released.
#[doc(alias = "func_80800120_chjinjo")]
pub fn on_remove<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    if local_mut::<W, JinjoLocal>(world, actor).loop_running {
        world.stop_track(DANCE_TRACK);
        local_mut::<W, JinjoLocal>(world, actor).loop_running = false;
    }
    award_if_pending(world, actor, true);
    world.release_expression(actor, 1);
}

/// `chjinjo_entrypoint_1`: collects the jiggy of a family (the registry's jiggies from 0x51 on, one per family).
#[doc(alias = "chjinjo_entrypoint_1")]
pub fn award_family_jiggy<W: JinjoServices>(world: &mut W, family: u32, silent: bool) {
    let jiggy = CollectibleRef::new(
        family.wrapping_add(FAMILY_JIGGY_FIRST),
        CollectibleCategory::JIGGIES,
    );
    world.collect_jiggy(jiggy, silent);
}

/// `chjinjo_entrypoint_2`: the family the house of a map is for; `None` asks for the current map. -1 for a map that
/// is no house.
#[doc(alias = "chjinjo_entrypoint_2")]
pub fn family_of_map<W: JinjoServices>(world: &mut W, map: Option<MapId>) -> i16 {
    let map = match map {
        Some(map) => map,
        None => world.current_map(),
    };
    world
        .content()
        .collectibles
        .jinjo
        .maps
        .iter()
        .find(|(house, _)| *house == map)
        .map_or(-1, |&(_, family)| family)
}

/// `chjinjo_entrypoint_3`: the map of a family's house, -1 for a family that has none.
#[doc(alias = "chjinjo_entrypoint_3")]
pub fn map_of_family(data: &JinjoData, family: u32) -> i32 {
    data.maps
        .iter()
        .find(|&&(_, house)| i32::from(house) == family as i32)
        .map_or(-1, |&(map, _)| i32::from(map.0))
}

/// The turn towards the player: a yaw difference of 0 or more turns the Jinjo back, a smaller one forward.
fn turn_towards<W: JinjoServices>(
    world: &mut W,
    actor: ActorIndex,
    yaw_difference: f32,
    speed: f32,
    delta: f32,
) {
    let rotation = &mut world.actors_mut().get_mut(actor).rotation;
    if yaw_difference >= 0.0 {
        rotation.y -= speed * delta;
    } else {
        rotation.y += speed * delta;
    }
}

/// `func_808002E0_chjinjo`: the update. Once its resources are there the Jinjo's expression runs and it takes
/// the player (or the camera) for the target it turns to; the village Jinjo stands on the floor. State 1
/// (idle) may look around or wave, 2 to 4 play the look, the wave and the turn, 6 is the jump of the touch, 7 and 8
/// the dance with its twinkles, sounds, drift and fade, and 9 the end, which hands the family's award on and deletes
/// the Jinjo. A Jinjo in a state below 4 that is more than 45 degrees off the player turns.
///
/// # Panics
///
/// If the Jinjo has no expression block while it dances (the original writes through NULL), and as the services do.
#[doc(alias = "func_808002E0_chjinjo")]
pub fn update<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    if !world.actors().get(actor).territory.resources_acquired() {
        return;
    }
    world.update_expression(actor, None);
    let target = if looks_at_camera(world, actor) {
        world.camera_position()
    } else {
        world.framework().player_sense.position()
    };
    let position = world.actors().get(actor).position;
    if is_village(world, actor) {
        world.push_players_out_of_actor_scaled(actor, &position);
    }
    let position = world.actors().get(actor).position;
    let target_yaw = yaw_towards_point(&position, &target).unwrap_or(0.0);
    let yaw_difference = signed_angle_difference(world.actors().get(actor).rotation.y, target_yaw);
    match state(world, actor) {
        IDLE => {
            if world.next_unit() < LOOK_AROUND_CHANCE {
                if world.main_player_faces_away_from(&position, WAVE_TOLERANCE) {
                    world.play_animation(actor, AnimationIndex(WAVE));
                } else {
                    world.play_animation(actor, AnimationIndex(LOOK));
                }
            }
        }
        LOOK => {
            idle_sound(world, actor);
            if world.animation_passed(actor, END_OF_ANIMATION) {
                world.play_animation(actor, AnimationIndex(IDLE));
            }
        }
        WAVE => {
            wave_sound(world, actor);
            if world.animation_passed(actor, END_OF_ANIMATION) {
                world.play_animation(actor, AnimationIndex(IDLE));
            }
        }
        TURN => {
            turn_sound(world, actor);
            if world.animation_passed(actor, END_OF_ANIMATION) {
                world.play_animation(actor, AnimationIndex(IDLE));
            } else {
                turn_towards(world, actor, yaw_difference, TURN_SPEED, delta);
            }
        }
        JUMP => {
            turn_sound(world, actor);
            turn_towards(world, actor, yaw_difference, FAST_TURN_SPEED, delta);
            if world.animation_passed(actor, 0.0) {
                let this = world.actors_mut().get_mut(actor);
                // A four-bit field: the count wraps within it.
                let left = this.presentation.kind_index().wrapping_sub(1) & 0xF;
                this.presentation.set_kind_index(left);
                if left == 0 {
                    world.play_animation(actor, AnimationIndex(DANCE));
                    world.actors_mut().get_mut(actor).set_marker_fixed(false);
                    world.start_track_at(MUSIC_TRACK, DUCKED_VOLUME);
                }
            }
        }
        DANCE | DANCE_END => dance(world, actor, delta, yaw_difference, &target),
        LEAVE => leave(world, actor),
        _ => {}
    }
    if state(world, actor) < TURN && yaw_difference.abs() > TURN_AWAY_ANGLE {
        world.play_animation(actor, AnimationIndex(TURN));
    }
}

/// States 7 and 8 of the update: the dance. It drifts towards the player, twinkles, plays the stomps of the
/// first half (state 7) or the claps and the fade of the second (state 8) at the animation's marks; the second half,
/// at the end of the animation, hides the Jinjo and sends it to state 9, the first goes on to the second.
fn dance<W: JinjoServices>(
    world: &mut W,
    actor: ActorIndex,
    delta: f32,
    yaw_difference: f32,
    target: &Vec3,
) {
    world.set_expression_limits(actor, 0.0, 0.0);
    let is_state_7 = state(world, actor) == DANCE;
    if !is_state_7 || world.animation_timer(actor) > DANCE_DRIFT_FROM {
        let mut step = world.main_player_velocity();
        scale_assign(&mut step, delta * DRIFT_VELOCITY_FACTOR);
        add_assign(&mut step, target);
        let position = world.actors().get(actor).position;
        subtract_assign(&mut step, &position);
        scale_assign(&mut step, delta * DRIFT_FACTOR);
        add_assign(&mut world.actors_mut().get_mut(actor).position, &step);
        if is_state_7 || world.animation_timer(actor) < DANCE_DRIFT_UNTIL {
            for _ in 0..TWINKLE_TRIES {
                if world.next_unit() < TWINKLE_CHANCE {
                    let mut point = world
                        .bone_position(actor, TWINKLE_BONE)
                        .unwrap_or(Vec3::ZERO);
                    let pitch = world.next_float_in(0.0, 360.0);
                    let yaw = world.next_float_in(0.0, 360.0);
                    add_assign_direction(&mut point, pitch, yaw, TWINKLE_DISTANCE);
                    world.spawn_gold_twinkle(&point);
                }
            }
        }
    }
    if is_state_7 {
        first_half(world, actor, yaw_difference, delta);
    } else {
        second_half(world, actor);
        if world.animation_passed(actor, END_OF_ANIMATION) {
            world.play_animation(actor, AnimationIndex(LEAVE));
            hide(world, actor);
        }
    }
    if is_state_7
        && (world.animation_passed(actor, 0.96) || world.animation_passed(actor, END_OF_ANIMATION))
    {
        world.play_animation(actor, AnimationIndex(DANCE_END));
    }
}

/// The marks of state 7: the turn to the player while the animation is early, the loop sound and the music
/// track at 0.1 with the first stomp, and a stomp at each of two later marks.
fn first_half<W: JinjoServices>(world: &mut W, actor: ActorIndex, yaw_difference: f32, delta: f32) {
    if world.animation_timer(actor) < DANCE_TURN_UNTIL {
        turn_towards(world, actor, yaw_difference, FAST_TURN_SPEED, delta);
    }
    let position = world.actors().get(actor).position;
    if world.animation_passed(actor, 0.1) {
        let loop_sound = world.content().collectibles.jinjo.dance_loop;
        world.update_loop_sound(actor, &position, true, loop_sound);
        local_mut::<W, JinjoLocal>(world, actor).loop_running = true;
        world.start_track_at(DANCE_TRACK, SOUND_VOLUME);
        world.stop_track_when_silent(DANCE_TRACK);
        world.play_positional_sound(
            STOMP_SOUND,
            0.8,
            SOUND_VOLUME,
            &position,
            SOUND_NEAR,
            SOUND_FAR,
        );
    } else if world.animation_passed(actor, 0.434) || world.animation_passed(actor, 0.811) {
        world.play_positional_sound(
            STOMP_SOUND,
            0.9,
            SOUND_VOLUME,
            &position,
            SOUND_NEAR,
            SOUND_FAR,
        );
    }
}

/// The marks of state 8: a stomp, a clap, the music's fade, and the end of the loop with the closing sound; and
/// the alpha's fade from 0.75 on (by 7 a frame, 21 more from 0.9).
fn second_half<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    if world.animation_passed(actor, 0.214) {
        world.play_positional_sound(
            STOMP_SOUND,
            1.1,
            SOUND_VOLUME,
            &position,
            SOUND_NEAR,
            SOUND_FAR,
        );
    } else if world.animation_passed(actor, 0.55) {
        world.play_positional_sound(
            CLAP_SOUND,
            1.5,
            SOUND_VOLUME,
            &position,
            SOUND_NEAR,
            SOUND_FAR,
        );
    } else if world.animation_passed(actor, 0.75) {
        if world.track_playing(MUSIC_TRACK) {
            world.fade_track(MUSIC_TRACK, 0, FADE_OUT_TIME);
            world.stop_track_when_silent(MUSIC_TRACK);
        }
    } else if world.animation_passed(actor, 0.85) {
        world.stop_loop_sound(actor);
        world.play_default_unaffected(END_SOUND);
        world.stop_track(DANCE_TRACK);
        local_mut::<W, JinjoLocal>(world, actor).loop_running = false;
    }
    if world.animation_timer(actor) > DANCE_FADE_FROM {
        let mut fade = i32::from(world.actors().get(actor).alpha());
        if fade >= FADE_STEP {
            fade -= FADE_STEP;
        }
        if world.animation_timer(actor) > DANCE_FADE_FAST_FROM {
            if fade >= FAST_FADE_STEP {
                fade -= FAST_FADE_STEP;
            } else {
                fade = 0;
            }
        }
        world
            .actors_mut()
            .get_mut(actor)
            .set_alpha_and_stop_fade(fade as u32);
    }
}

/// State 9 of the update: a family that completed starts its return (the cutscene or the dialog), and the
/// Jinjo is deleted.
fn leave<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    if award_pending(world, actor) {
        let number = number(world, actor);
        let family = world.jinjo_family(number);
        if plays_family_cutscene(world, actor) {
            let toucher = local_mut::<W, JinjoLocal>(world, actor).toucher;
            world.set_control_lock(toucher, 0);
            world.set_progress_counter(LAST_FAMILY_FLAG, family as i32, LAST_FAMILY_BITS);
            world.start_cutscene(JINJO_VILLAGE, RETURN_CUTSCENE);
        } else {
            award_if_pending(world, actor, false);
        }
        let this = world.actors_mut().get_mut(actor);
        this.behaviour.set_talk_latched(false);
        this.lifecycle.set_kind_latch_2(false);
    }
    world.mark_for_deletion(actor);
}

/// `chjinjo_entrypoint_4`: the dialog's hook: starts the cutscene of the family's return in Jinjo Village.
#[doc(alias = "chjinjo_entrypoint_4")]
pub fn start_family_cutscene<W: JinjoServices>(
    world: &mut W,
    _owner: Option<MarkerId>,
    _: i32,
    _: i32,
) {
    world.start_cutscene(JINJO_VILLAGE, RETURN_CUTSCENE);
}

/// `func_80800C10_chjinjo`: the message hook: the expression with the model, the touch (the jump, the first-time
/// dialog, the registry's mark, the family's counter and the award), the registry's number and sparkles, the
/// village Jinjo's appearance and the family's colour.
///
/// # Panics
///
/// If a touch comes from no marker, and as [`character`].
#[doc(alias = "func_80800C10_chjinjo")]
pub fn on_message<W: JinjoServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::RESOURCES_ACQUIRED => {
            let model = character(world, actor);
            world.acquire_expression(actor, 1, model, 65.0, 30.0);
        }
        Message::RESOURCES_RELEASED => world.release_expression(actor, 1),
        Message::TOUCHED => {
            if state(world, actor) < TOUCHABLE_BELOW {
                let toucher = word_marker(argument as u32).expect("jinjo: touched by no marker");
                let player = world.markers().get(toucher).player();
                if world.player_sees_actor(actor, player) {
                    collect(world, actor, player);
                }
            }
        }
        Message::COLLECTIBLE_NUMBER => {
            let this = world.actors_mut().get_mut(actor);
            this.ids.set_kind_value(argument as u32);
            if this.ids.kind_value() == CAMERA_JINJO {
                this.behaviour.set_kind_behaviour_bit_29(true);
            }
        }
        JINJO_APPEAR => {
            let this = world.actors().get(actor);
            if this.rotation.y == 0.0 {
                let position = this.position;
                world.defer_spawn(APPEAR_SPARKLE, &position, 0.0, APPEAR_SPARKLE_PLACEMENT);
            }
        }
        Message::COLLECTIBLE_SPARKLES => {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch(true);
        }
        Message::ACTIVATED => {
            let family = family_of(world, actor);
            world.set_model(actor, TEXTURE_SLOT, (family + TEXTURE_FIRST) as u16);
        }
        _ => return 0,
    }
    1
}

/// The touch of a Jinjo the player sees: the sound, the jump, no more activity radius and no collision, the
/// first Jinjo's dialog, the registry's mark, the family's counter and the award.
fn collect<W: JinjoServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let number = number(world, actor);
    let family = world.jinjo_family(number);
    let (position, collect_sound) = (
        world.actors().get(actor).position,
        world.content().collectibles.jinjo.collect_sound,
    );
    world.play_one_shot(actor, &position, collect_sound);
    world.play_animation(actor, AnimationIndex(JUMP));
    world.reset_activity_radius(actor, true);
    world.set_collidable(actor, false);
    if !world.replace_progress_flag(FIRST_JINJO_DIALOG_FLAG, true) {
        let argument = character(world, actor);
        world.start_dialog_without_choice(
            FIRST_JINJO_DIALOG,
            FIRST_JINJO_OPTIONS,
            None,
            None,
            Some(start_family_cutscene::<W>),
            None,
            argument,
        );
    }
    world.mark_collected(CollectibleRef::new(number, CollectibleCategory::JINJOS));
    let found = world.jinjos_found(family);
    let total = world.jinjos_total(family);
    world.set_hud_counter(HudItem(family + FAMILY_COUNTER_FIRST), found, total);
    after_collect(world, actor, player);
}

/// `func_80800EE4_chjinjo`: the turn's sound, once the animation has passed 0.6.
#[doc(alias = "func_80800EE4_chjinjo")]
pub fn turn_sound<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    let (position, sound) = (
        world.actors().get(actor).position,
        world.content().collectibles.jinjo.turn_sound,
    );
    world.play_one_shot_at(actor, Some(&position), sound, 0.6);
}

/// `func_80800F14_chjinjo`: the look around's sound (the village Jinjo has its own), once the animation has
/// passed 0.2.
#[doc(alias = "func_80800F14_chjinjo")]
pub fn idle_sound<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    if world.animation_passed(actor, 0.2) {
        let village = is_village(world, actor);
        let (position, sounds) = (
            world.actors().get(actor).position,
            world.content().collectibles.jinjo.idle_sounds,
        );
        world.play_one_shot(actor, &position, sounds[usize::from(village)]);
    }
}

/// `func_80800F80_chjinjo`: the wave's sound, once the animation has passed 0.2; not for the village Jinjo.
#[doc(alias = "func_80800F80_chjinjo")]
pub fn wave_sound<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    if !is_village(world, actor) {
        let (position, sound) = (
            world.actors().get(actor).position,
            world.content().collectibles.jinjo.wave_sound,
        );
        world.play_one_shot_at(actor, Some(&position), sound, 0.2);
    }
}

/// `func_80800FC4_chjinjo`: the dialog of the Jinjo's family (the family's line, spoken by its character).
///
/// # Panics
///
/// As [`family_character`], and if the family is past the table's ten rows.
#[doc(alias = "func_80800FC4_chjinjo")]
pub fn family_dialog<W: JinjoServices>(world: &mut W, actor: ActorIndex) {
    let number = number(world, actor);
    let family = world.jinjo_family(number);
    let line = world.content().collectibles.jinjo.lines[family as usize];
    let argument = character(world, actor);
    world.start_dialog_without_choice(
        i32::from(line),
        FAMILY_DIALOG_OPTIONS,
        None,
        None,
        None,
        None,
        argument,
    );
}

/// `func_8080102C_chjinjo`: gives the award that waits (the family's jiggy) and clears the wait; whether there was
/// one.
#[doc(alias = "func_8080102C_chjinjo")]
pub fn award_if_pending<W: JinjoServices>(world: &mut W, actor: ActorIndex, silent: bool) -> bool {
    if award_pending(world, actor) {
        let number = number(world, actor);
        let family = world.jinjo_family(number);
        award_family_jiggy(world, family, silent);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(false);
        true
    } else {
        false
    }
}

/// `func_80801098_chjinjo`: after a collect: the toucher is kept; the first Jinjo of the game stores its family
/// as the last one; a family that is complete makes the award wait and starts its return (the cutscene, the
/// first time, else the family's dialog). Whether the award waits.
#[doc(alias = "func_80801098_chjinjo")]
pub fn after_collect<W: JinjoServices>(
    world: &mut W,
    actor: ActorIndex,
    toucher: PlayerSlot,
) -> bool {
    let number = number(world, actor);
    let family = world.jinjo_family(number);
    {
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_kind_latch_2(false);
        this.behaviour.set_talk_latched(false);
    }
    local_mut::<W, JinjoLocal>(world, actor).toucher = toucher;
    let found = world.jinjos_found(family);
    let total = world.jinjos_total(family);
    let all_collected = found == total;
    if world.collected_count(0) == 1 {
        let last = world.jinjo_family(number);
        world.set_progress_counter(LAST_FAMILY_FLAG, last as i32, LAST_FAMILY_BITS);
    } else if all_collected {
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(true);
        if !world.flag_is_set(FAMILY_RETURN_FLAG) {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch_2(true);
            world.set_control_lock(toucher, 2);
        } else {
            family_dialog(world, actor);
        }
    }
    award_pending(world, actor)
}

/// The Jinjo's descriptor entry's hooks: the first update, the update, the path follower, the standard draw, the
/// removal and the message hook.
pub fn jinjo_info<W: JinjoServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: JINJO,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        on_remove: Some(on_remove::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The village Jinjo's descriptor entry's hooks: the Jinjo's, without the removal.
pub fn village_jinjo_info<W: JinjoServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: VILLAGE_JINJO,
        on_remove: None,
        ..jinjo_info::<W>()
    }
}

/// `chjinjo_entrypoint_5`: the Jinjo's entry of the family's list.
#[doc(alias = "chjinjo_entrypoint_5")]
pub fn jinjo_entry<W: JinjoServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, JINJO_DESCRIPTOR, jinjo_info::<W>)
}

/// `chjinjo_entrypoint_6`: the village Jinjo's entry of the family's list.
#[doc(alias = "chjinjo_entrypoint_6")]
pub fn village_jinjo_entry<W: JinjoServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, VILLAGE_DESCRIPTOR, village_jinjo_info::<W>)
}
