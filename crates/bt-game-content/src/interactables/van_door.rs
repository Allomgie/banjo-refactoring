//! The doors the van's horn opens in the Inferno (`overlays/ch/vandoor.c`, overlay `chvandoor`): a
//! door per variant that slides open when the van sounds its horn near the nearest door of the
//! variant, and closes when the van has left it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chvandoor_entrypoint_0` | [`van_door_info`] |
//! | `func_8080000C_chvandoor` | [`van_door_first_update`] |
//! | `func_80800104_chvandoor` | [`van_door_update`], [`van_door_step_slide`] |
//! | `func_80800280_chvandoor` | [`van_door_on_message`] |
//! | `func_80800388_chvandoor` | [`van_door_enter_state`] |
//! | `func_8080044C_chvandoor` | [`van_left_nearest_door`] |
//!
//! - **\[D\] The door's flag is a number stored as a word in a float field** (`target_pitch`):
//!   [`van_door_flag`] is the view.
//! - **\[A\] [`van_left_nearest_door`] keeps the first minimum** in the kit's search order where the
//!   original sorts the variant's doors (an insertion sort with a strict comparison) and asks
//!   whether this door is the first. The original's buffer of the variant's doors (a scratch
//!   variable, not state) is not needed.

use crate::interactables::door;
use crate::interactables::ice_key_vault_door::PuzzleDoorsServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, float_of_word, local, local_mut, word_of};
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, Vec3};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, update_loop_sound};
use bt_game_core::actors::framework::kit::find::{first_of_id, next_of_id};
use bt_game_core::actors::framework::markers::set_draw_layer;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::scene::DrawLayer;

/// The actor id of the van doors.
pub const VAN_DOOR: ActorId = ActorId(0x3CC);

/// The doors' states: shut, opening, open, closing.
pub const VAN_DOOR_SHUT: AnimationIndex = AnimationIndex(1);
/// See [`VAN_DOOR_SHUT`].
pub const VAN_DOOR_OPENING: AnimationIndex = AnimationIndex(2);
/// See [`VAN_DOOR_SHUT`].
pub const VAN_DOOR_OPEN: AnimationIndex = AnimationIndex(3);
/// See [`VAN_DOOR_SHUT`].
pub const VAN_DOOR_CLOSING: AnimationIndex = AnimationIndex(4);

/// The first flag of the doors: a door's flag is its variant added to it.
const FLAG_BASE: u16 = 0xA08;
/// The set of transformations that is the van (the first update's test).
const VAN: TransformationMask = TransformationMask(0x8000);
/// The set the search's player is outside of.
const NOT_FOR_THE_SEARCH: u32 = 0x1_0000;
/// How far the door opens up, per scale.
const OPEN_HEIGHT: f32 = 300.0;
/// The seconds a slide takes.
const SLIDE_SECONDS: f32 = 2.0;
/// The map in which the doors leave the grid of the map's cubes.
const INFERNO: MapId = MapId(0xE7);
/// The squared distance within which the horn opens a door, and the squared distance beyond which
/// the van has left the nearest door.
const HORN_REACH_SQUARED: f32 = 250_000.0;
const VAN_LEFT_SQUARED: f32 = 2_250_000.0;

/// The doors' local state: the poses of the slide (words 0 to 2 and 4 to 6).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VanDoor {
    /// Where the door is shut.
    pub closed_position: Vec3,
    /// Where the door is open.
    pub open_position: Vec3,
}

impl KindState for VanDoor {}

/// The doors' ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VanDoorData {
    /// `D_80800688_chvandoor`: the loop sound of a sliding door.
    pub loop_sound: SoundDesc,
}

/// The kind's entry for the registry.
pub fn van_door_entry<W: PuzzleDoorsServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(298, 0x8080_0640),
        info: van_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chvandoor_entrypoint_0")]
pub fn van_door_info<W: PuzzleDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(van_door_update::<W> as ActorHook<W>),
        first_update: Some(van_door_first_update::<W> as ActorHook<W>),
        on_message: Some(van_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The variant of a door: its placement value.
fn variant_of<W: PuzzleDoorsServices>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).behaviour.placement_value()
}

/// The door's flag: the number the first update stored as a word in `target_pitch`.
pub fn van_door_flag<W: PuzzleDoorsServices>(world: &W, actor: ActorIndex) -> GameFlag {
    let word = word_of(world.actors().get(actor).target_pitch);
    GameFlag(word as u16)
}

/// A door starts with its poses (shut where it stands, open above by its scale), its flag stored
/// (the variant added to the first flag). A van that is not there clears the flag. An open door
/// is open at once, and a shut one shut; in the Inferno the door leaves the map's cubes.
#[doc(alias = "func_8080000C_chvandoor")]
pub fn van_door_first_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let flag = GameFlag(FLAG_BASE.wrapping_add(variant_of(world, actor) as u16));
    let this = world.actors_mut().get_mut(actor);
    let closed = this.position;
    let mut open = this.position;
    open.y += this.scale * OPEN_HEIGHT;
    this.target_pitch = float_of_word(i32::from(flag.0));
    *local_mut::<W, VanDoor>(world, actor) = VanDoor {
        closed_position: closed,
        open_position: open,
    };
    let main = world.main_player();
    if !world.has_transformation_in(main, VAN) {
        world.clear_progress_flag(flag);
    }
    if world.progress_flag(flag) {
        van_door_enter_state(world, actor, VAN_DOOR_OPEN);
        let open = local::<W, VanDoor>(world, actor).open_position;
        world.actors_mut().get_mut(actor).position = open;
    } else {
        van_door_enter_state(world, actor, VAN_DOOR_SHUT);
    }
    set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
    if world.current_map() == INFERNO {
        world.leave_cube_grid(actor);
    }
}

/// The slide the opening and the closing share: the timer steps, the door moves on its way
/// (`opening`: from shut to open; else back); whether the slide is still running. The caller
/// enters the next state when it has ended.
pub fn van_door_step_slide<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    opening: bool,
) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let ended = world.frame_time().step_timer(&mut timer);
    let (from, to) = if opening { (1.0, 0.0) } else { (0.0, 1.0) };
    let amount = remap_clamped(timer, 0.0, SLIDE_SECONDS, from, to);
    let VanDoor {
        closed_position,
        open_position,
    } = local::<W, VanDoor>(world, actor).clone();
    let this = world.actors_mut().get_mut(actor);
    this.timer = timer;
    lerp(&mut this.position, &closed_position, &open_position, amount);
    ended
}

/// The update: a sliding door steps its slide and enters the next state when it ends; an open
/// door asks whether the van has left it (it is told to close then); the loop sound runs while
/// the door slides.
#[doc(alias = "func_80800104_chvandoor")]
pub fn van_door_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let mut sliding = false;
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        VAN_DOOR_OPENING => {
            let ended = van_door_step_slide(world, actor, true);
            if ended {
                van_door_enter_state(world, actor, VAN_DOOR_OPEN);
            }
            sliding = !ended;
        }
        VAN_DOOR_OPEN => {
            if van_left_nearest_door(world, actor) {
                let variant = variant_of(world, actor);
                send_to_actor_id(
                    world,
                    i32::from(VAN_DOOR.0),
                    door::messages::CLOSE,
                    variant as i32,
                );
            }
        }
        VAN_DOOR_CLOSING => {
            let ended = van_door_step_slide(world, actor, false);
            if ended {
                van_door_enter_state(world, actor, VAN_DOOR_SHUT);
            }
            sliding = !ended;
        }
        _ => {}
    }
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.van_door.loop_sound;
    update_loop_sound(world, actor, &position, sliding, sound);
}

/// The horn of a van near a shut door opens the door's variant; a message to open or close
/// concerns only the doors of its variant. Every handled message is answered with 1.
#[doc(alias = "func_80800280_chvandoor")]
pub fn van_door_on_message<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let variant = variant_of(world, actor);
    match message {
        Message::HORN => {
            if AnimationIndex(world.actors().get(actor).territory.kind_state()) == VAN_DOOR_SHUT {
                let player = world.player_position_of(PlayerSlot(argument));
                let position = world.actors().get(actor).position;
                if vec3::distance_squared(&player, &position) < HORN_REACH_SQUARED {
                    send_to_actor_id(
                        world,
                        i32::from(VAN_DOOR.0),
                        door::messages::OPEN,
                        variant as i32,
                    );
                }
            }
        }
        door::messages::OPEN => {
            if argument != variant as i32 {
                return 0;
            }
            van_door_enter_state(world, actor, VAN_DOOR_OPENING);
        }
        door::messages::CLOSE => {
            if argument != variant as i32 {
                return 0;
            }
            van_door_enter_state(world, actor, VAN_DOOR_CLOSING);
        }
        _ => return 0,
    }
    1
}

/// Enters a state: the animation's state is set; a shut door is inactive and its flag clear; an
/// opening door is active, takes its time and sets its flag; an open door is active; a closing
/// door takes its time.
#[doc(alias = "func_80800388_chvandoor")]
pub fn van_door_enter_state<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    start_animation(world, actor, state);
    match state {
        VAN_DOOR_SHUT => {
            world.actors_mut().get_mut(actor).set_active(false);
            let flag = van_door_flag(world, actor);
            world.clear_progress_flag(flag);
        }
        VAN_DOOR_OPENING => {
            let this = world.actors_mut().get_mut(actor);
            this.set_active(true);
            this.timer = SLIDE_SECONDS;
            let flag = van_door_flag(world, actor);
            world.set_progress_flag(flag);
        }
        VAN_DOOR_OPEN => world.actors_mut().get_mut(actor).set_active(true),
        VAN_DOOR_CLOSING => world.actors_mut().get_mut(actor).timer = SLIDE_SECONDS,
        _ => {}
    }
}

/// Whether the player outside the van has left the nearest door of this door's variant: this
/// door is the first of the variant's doors by distance to the player (the first found among
/// equals, in the kit's search order), and it is farther than the reach. False without a player.
#[doc(alias = "func_8080044C_chvandoor")]
pub fn van_left_nearest_door<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) -> bool {
    let Some(player) = world.first_player_outside_transformations(NOT_FOR_THE_SEARCH) else {
        return false;
    };
    let player = world.player_position_of(player);
    let variant = variant_of(world, actor);
    let id = i32::from(VAN_DOOR.0);
    let mut nearest: Option<(ActorIndex, f32)> = None;
    let mut found = first_of_id(world.framework(), id);
    while let Some((door, mut cursor)) = found.take() {
        let this = world.actors().get(door);
        if this.behaviour.placement_value() == variant {
            let distance = vec3::distance_squared(&this.position, &player);
            if nearest.is_none_or(|(_, best)| distance < best) {
                nearest = Some((door, distance));
            }
        }
        found = next_of_id(world.framework(), id, &mut cursor).map(|next| (next, cursor));
    }
    matches!(nearest, Some((door, distance)) if door == actor && distance > VAN_LEFT_SQUARED)
}
