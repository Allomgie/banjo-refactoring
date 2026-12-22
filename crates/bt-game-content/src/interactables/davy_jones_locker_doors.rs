//! The doors of Davy Jones' lockers in Jolly Roger's Lagoon (`overlays/ch/lagoon/lockerdoorhits.c`,
//! overlay `chlagoonlockerdoorhits`): nine doors, one of which is the right one. It is drawn once
//! per save; shooting a door breaks it, and a door that is the right one stays behind as a prop
//! that can be activated.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlagoonlockerdoorhits_entrypoint_0` | [`locker_door_info`] |
//! | `func_80800000_chlagoonlockerdoorhits` | [`locker_door_first_update`] |
//! | `func_8080010C_chlagoonlockerdoorhits` | [`locker_door_on_message`] |
//! | `func_808001B0_chlagoonlockerdoorhits` | [`show_right_locker`] |
//! | `func_8080022C_chlagoonlockerdoorhits` | [`set_lockers_up`] |
//!
//! - **\[D\] The descriptor's update slot holds the framework's `do_nothing`**; the port leaves
//!   the slot empty, which the framework skips.
//! - **\[A\] The "hide" flag is asked twice** in [`show_right_locker`], as the original does.

use crate::interactables::ice_key_vault_door::PuzzleDoorsServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::{DrawHook, draw_nothing_with_model};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::particles::manager::EmitterId;

/// The actor id of the doors.
pub const LOCKER_DOOR: ActorId = ActorId(0x496);

/// The flag that says the right locker's door has been shot (the doors are gone).
const HIDE: GameFlag = GameFlag(0x3A8);
/// The counter (four bits) that holds the right locker's placement value less 0x32.
const RIGHT_LOCKER: GameFlag = GameFlag(0x3A4);
/// The counter (five bits) that holds the offset of the nameplates' row in the nameplates' table.
const NAMEPLATES: GameFlag = GameFlag(0x39F);
/// The placement value of the first of the nine lockers; the right locker's counter holds it less
/// [`FIRST_RIGHT`].
const FIRST_LOCKER: u32 = 0x33;
const FIRST_RIGHT: u32 = 0x32;
/// How many lockers there are.
pub const LOCKER_COUNT: usize = 9;
/// The map parts of the first locker's door and plate; the lockers' parts follow in pairs.
const FIRST_DOOR_PART: i32 = 9;
const FIRST_PLATE_PART: i32 = 11;
/// A door's position: the place's row times this, from the room's corner.
const PLACE_UNIT: f32 = 100.0;
const ROOM_CORNER: Vec3 = Vec3 {
    x: 8500.0,
    y: -8000.0,
    z: -8200.0,
};

/// The ROM content of the lockers' doors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LockerDoorsData {
    /// `D_808003A0_chlagoonlockerdoorhits`: the particles of a broken door.
    pub burst: ParticleScriptRef,
    /// `D_808003CC_chlagoonlockerdoorhits`: the sound of a broken door.
    pub crash: SoundScriptRef,
    /// `D_808003E4_chlagoonlockerdoorhits`: the model of each locker's door.
    pub models: Vec<u16>,
    /// `D_808003F8_chlagoonlockerdoorhits`: the places of the doors, in hundreds from the corner.
    pub places: Vec<[i16; 3]>,
    /// `D_80800430_chlagoonlockerdoorhits`: the nameplates, in rows of nine at the offsets the
    /// flags hold (0 to 31).
    pub nameplates: Vec<u8>,
}

/// The kind's entry for the registry.
pub fn locker_door_entry<W: PuzzleDoorsServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(516, 0x8080_045C),
        info: locker_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chlagoonlockerdoorhits_entrypoint_0")]
pub fn locker_door_info<W: PuzzleDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        draw: Some(draw_nothing_with_model::<W> as DrawHook<W>),
        first_update: Some(locker_door_first_update::<W> as ActorHook<W>),
        on_message: Some(locker_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The index of an actor's locker: its placement value less the first locker's.
fn locker_of<W: PuzzleDoorsServices>(world: &W, actor: ActorIndex) -> usize {
    let variant = world.actors().get(actor).behaviour.placement_value();
    variant.wrapping_sub(FIRST_LOCKER) as usize
}

/// Whether the actor is the right locker's door.
fn is_right<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) -> bool {
    let variant = world.actors().get(actor).behaviour.placement_value();
    world.progress_counter(RIGHT_LOCKER, 4) + FIRST_RIGHT as i32 == variant as i32
}

/// After the right door has been shot the doors are gone: the door is deleted. Otherwise it is
/// put at its place in the room.
///
/// # Panics
///
/// If the door's placement value is not one of the nine lockers'.
#[doc(alias = "func_80800000_chlagoonlockerdoorhits")]
pub fn locker_door_first_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let locker = locker_of(world, actor);
    if world.progress_flag(HIDE) && is_right(world, actor) {
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    let place = world.content().interactables.locker_doors.places[locker];
    let this = world.actors_mut().get_mut(actor);
    this.position = Vec3 {
        x: f32::from(place[0]) * PLACE_UNIT + ROOM_CORNER.x,
        y: f32::from(place[1]) * PLACE_UNIT + ROOM_CORNER.y,
        z: f32::from(place[2]) * PLACE_UNIT + ROOM_CORNER.z,
    };
    world.sync_marker_rotation(actor);
}

/// A shot door is gone for good: the flag is stored, the door deleted, with the burst and the
/// sound at its place; the map's parts follow the flag. The activation sets the lockers up.
#[doc(alias = "func_8080010C_chlagoonlockerdoorhits")]
pub fn locker_door_on_message<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            world.store_progress_flag(HIDE, 1);
            world.framework_mut().mark_for_deletion(actor);
            let this = world.actors().get(actor);
            let (position, scale) = (this.position, this.scale);
            let data = &world.content().interactables.locker_doors;
            let (burst, crash) = (data.burst, data.crash);
            world.play_sound_script(Some(&position), Some(crash));
            world.run_particle_script(EmitterId(0), Some(&position), Some(&position), scale, burst);
            show_right_locker(world);
            1
        }
        Message::ACTIVATED => {
            set_lockers_up(world, actor);
            1
        }
        _ => 0,
    }
}

/// Sets the map's parts of the right locker: its door shows until the door is shot, its plate
/// until then too. The flag is asked for each part.
#[doc(alias = "func_808001B0_chlagoonlockerdoorhits")]
pub fn show_right_locker<W: PuzzleDoorsServices>(world: &mut W) {
    let right = world.progress_counter(RIGHT_LOCKER, 4);
    let door = if world.progress_flag(HIDE) { 0 } else { 1 };
    world.set_map_part(right * 2 + FIRST_DOOR_PART, door);
    let plate = if world.progress_flag(HIDE) { 0 } else { 0xF };
    world.set_map_part(right * 2 + FIRST_DOOR_PART + 1, plate);
}

/// The activation: the right locker is drawn at the first activation (from 1 to 9, by two random
/// numbers, the second also giving the nameplates' offset); the nameplates are set on the map's
/// parts; the right door becomes solid; and the door takes the model of its locker.
///
/// # Panics
///
/// If the door's placement value is not one of the nine lockers', or the nameplates' table is
/// shorter than its offset and a row.
#[doc(alias = "func_8080022C_chlagoonlockerdoorhits")]
pub fn set_lockers_up<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let locker = locker_of(world, actor);
    let mut right = world.progress_counter(RIGHT_LOCKER, 4);
    if right == 0 {
        while right == 0 || right >= 10 {
            right = (world.rng_mut().next_u32() & 15) as i32;
            let offset = (world.rng_mut().next_u32() & 31) as i32;
            world.set_progress_counter(NAMEPLATES, offset, 5);
        }
        world.set_progress_counter(RIGHT_LOCKER, right, 4);
    }
    let offset = world.progress_counter(NAMEPLATES, 5) as usize;
    for row in 0..LOCKER_COUNT {
        let plate = world.content().interactables.locker_doors.nameplates[offset + row];
        world.set_map_part(row as i32 * 2 + FIRST_PLATE_PART, 1);
        world.set_map_part(row as i32 * 2 + FIRST_PLATE_PART + 1, i32::from(plate));
    }
    show_right_locker(world);
    if is_right(world, actor) {
        set_collidable(world, actor, true);
    }
    let model = world.content().interactables.locker_doors.models[locker];
    world.set_model(actor, model, 0);
}
