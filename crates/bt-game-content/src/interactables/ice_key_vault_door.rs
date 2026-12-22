//! The door of the ice key's vault in Hailfire Peaks (`overlays/ch/icekeydoor.c`, overlay
//! `chicekeydoor`) and the narrow trait the group of puzzle doors reaches the game with
//! ([`PuzzleDoorsServices`]).
//!
//! The vault's door is a sequence of eight states: the player is asked to walk to the lock, the key
//! appears as an actor of its own (the stop 'n' swop kind [`ICE_KEY`]), flies along a path into the
//! lock and turns, and the door swings open.
//!
//! | Original | Rust |
//! |---|---|
//! | `chicekeydoor_entrypoint_0` | [`vault_door_info`] |
//! | `func_80800000_chicekeydoor` | [`vault_door_update`] |
//! | `func_80800318_chicekeydoor` | [`vault_door_on_message`] |
//! | `func_8080057C_chicekeydoor` | [`vault_door_draw`] |
//! | `func_80800640_chicekeydoor` | [`fly_key`] |
//!
//! - **\[D\] The key and the door link by marker** (`unk3C` of both), as the original does: the key
//!   is an actor with a kind of its own that the framework draws and removes.
//! - **\[D\] `key_path` is the path's id as a float**, as the original stores it (Q-5a1-9);
//!   [`IceKeyVault::key_path_id`] converts back at each use.
//! - **\[A\] The deferred message** that spawns the key ([`Message::AFTER_LOOP`]) is delivered
//!   through the services' [`PuzzleDoorsServices::defer_message`], whose queue the oracle owns.

use super::door::DoorWorld;
use crate::collectibles::stop_n_swop::ice_key::{ICE_KEY, IceKey};
use crate::interactables::kind_data;
use crate::interactables::mermaid_statue_puzzle::{
    MERMAID_PUZZLE_DOOR, MERMAID_STATUE, mermaid_door_entry, mermaid_statue_entry,
};
use crate::interactables::small_trex_door::{SMALL_TREX_DOOR, small_trex_door_entry};
use crate::interactables::van_door::{VAN_DOOR, van_door_entry};
use crate::interactables::{
    bottles_plant_grill::{PLANT_GRILL, plant_grill_entry},
    davy_jones_locker_doors::{LOCKER_DOOR, locker_door_entry},
    madame_grunty_tent_door::{TENT_DOOR, tent_door_entry},
    old_king_coal_door::{OLD_KING_COAL_DOOR, old_king_coal_door_entry},
};
use crate::kind::{ActorInfo, KindState, local, local_mut};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{remap_clamped, remap_cosine_eased};
use bt_core::math::trig::{normalize_degrees, sin_degrees};
use bt_core::math::vec3::{self, Vec3, add_assign_xz_direction, subtract};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, stop_loop_sound, update_loop_sound};
use bt_game_core::actors::framework::kit::skeleton::model_point;
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::{forward_player_notice, player_in_territory};
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::actors::framework::{ActorWorld, KindEntry};
use bt_game_core::actors::player::state_machine::WalkPace;
use bt_game_core::actors::player::{ControlLock, PlayerSlot};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::paths::PathId;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::ManagerWorld;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// What the puzzle doors reach of the game: the door library's bundle, and one method per callee
/// whose port item is bound by more than the library's bundle; the oracle replaces each by the
/// stub of its original.
pub trait PuzzleDoorsServices: DoorWorld + ManagerWorld {
    /// How many of an item the player has (`func_800D1A04`; `CollectiblesWorld::item_count`).
    fn item_count(&mut self, item: i32) -> i32;

    /// Adds to an item's counter, showing it: 0 shows, -1 spends one (`func_800D175C`,
    /// `func_800D1804`, `func_800D1824`, `func_800D1844`; `CollectiblesWorld::add_to_counter`).
    fn add_to_counter(&mut self, counter: i32, amount: i32);

    /// Defers a message to an actor to after the actor loop (`func_80108B04`;
    /// `spawn::defer_message`, `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);

    /// The standard draw of an actor (`func_80101870`; `model_draw::set_standard_draw`,
    /// `DrawWorld + ManagerWorld`).
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    /// Runs a particle script at a position with a count (`func_800BBCB8`;
    /// `ParticleWorld::create_from_script`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// Runs a particle script (`func_800BABB8`; `ParticleWorld::run_particle_script`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// Gives an actor a model and an animation asset (`func_80103140`; `model::set_model`,
    /// `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// Sets the model variant of a part of the map (`func_800BF744`;
    /// `CollectiblesWorld::set_map_part`).
    fn set_map_part(&mut self, part: i32, value: i32);

    /// Lets the actor's marker follow the actor (`func_80103014`; `markers::sync_marker_rotation`,
    /// `ActorWorld + PhysicsWorld`).
    fn sync_marker_rotation(&mut self, actor: ActorIndex);

    /// Takes the actor out of the map's grid of cubes (`_subaddieDll_entrypoint_0`;
    /// `util::leave_cube_grid`, `ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld +
    /// EngineWorld`).
    fn leave_cube_grid(&mut self, actor: ActorIndex);

    /// The first player in play whose transformation is not in the mask (`func_8010D290`;
    /// `player_sense::first_player_outside_transformations`, `PlayerWorld + PartyWorld`).
    fn first_player_outside_transformations(&mut self, mask: u32) -> Option<PlayerSlot>;

    /// The main player's slot (`func_800F54E4`; `PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// The path with a node exactly at a position (`_glsplinefind_entrypoint_3`;
    /// `PathsEnv::find_path_at_point`).
    fn find_path_at_point(&mut self, position: &Vec3) -> PathId;

    /// The point of a path at a parameter (`func_800D7520` with `func_800C7A68`;
    /// `PathsEnv::path_position`).
    fn path_position(&mut self, path: PathId, t: f32) -> Vec3;
}

/// The actor id the kind is registered under.
pub const VAULT_DOOR: ActorId = ActorId(0x512);

/// The vault's states.
pub const VAULT_SHUT: AnimationIndex = AnimationIndex(1);
/// The player is asked to walk to the lock.
pub const VAULT_AWAITING_PLAYER: AnimationIndex = AnimationIndex(2);
/// The player walks to the lock.
pub const VAULT_PLAYER_WALKS: AnimationIndex = AnimationIndex(3);
/// The key appears.
pub const VAULT_KEY_APPEARS: AnimationIndex = AnimationIndex(4);
/// The key flies along its path.
pub const VAULT_KEY_FLIES: AnimationIndex = AnimationIndex(5);
/// The key turns in the lock.
pub const VAULT_KEY_TURNS: AnimationIndex = AnimationIndex(6);
/// The door opens.
pub const VAULT_OPENING: AnimationIndex = AnimationIndex(7);
/// The door is open.
pub const VAULT_OPEN: AnimationIndex = AnimationIndex(8);

/// The ice key's counter.
const KEY_ITEM: i32 = ItemId::ICE_KEY.0;
/// The prop ids of the lock and of the path the key flies along.
const LOCK_PROP: i32 = 0x299;
const PATH_PROP: i32 = 0x511;
/// The flag that says the vault is open.
const VAULT_OPENED: GameFlag = GameFlag(0x3E2);
/// The pace of the player's walk to the lock.
const WALK_PACE: WalkPace = WalkPace::Speed(500.0);
/// How far in front of the lock the player stands.
const STAND_DISTANCE: f32 = 200.0;
/// The seconds of the key's appearance, the flight, the turn in the lock, the door's opening and
/// the pause before the key turns.
const APPEARS_SECONDS: f32 = 5.0;
const FLIGHT_SECONDS: f32 = 5.0;
const KEY_TURN_SECONDS: f32 = 1.0;
const OPEN_SECONDS: f32 = 4.0;
const NOTICE_SECONDS: f32 = 1.0;
/// The door's yaw when open, and the key's pitch when turned.
const OPEN_YAW: f32 = -90.0;
const KEY_TURNED_PITCH: f32 = 90.0;
/// The key's scale at the start of its flight; the flight's fraction in which it grows.
const KEY_START_SCALE: f32 = 0.1;
const GROWTH_END: f32 = 0.5;
/// The flight's fraction in which the key spins, the degrees it turns and the yaw it ends at.
const SPIN_END: f32 = 0.9;
const SPIN_DEGREES: f32 = 1260.0;
const KEY_END_YAW: f32 = 180.0;
/// The yaws at which the spinning key clinks.
const CLINK_YAWS: [f32; 2] = [160.0, 340.0];
/// The sounds: the key lands, turns, the door opens; the distances they carry.
const LAND_SOUND: i32 = 0x7FFB_5D6D;
const TURN_SOUND: i32 = 0x7FFB_5C56;
const OPEN_SOUND: i32 = 0x7FFB_5CC7;
const SOUND_DISTANCES: i32 = 0x04B0_00FA;
/// The model point of the lock, and the jingle's track.
const LOCK_POINT: i32 = 4;
const KEY_JINGLE: i32 = 0xE;
/// The camera's shot, flags and the key's messages.
const KEY_SHOT: i32 = 0x1F;
const KEY_POD_FLAGS: PodFlags = PodFlags(0x10);
const SPAWN_AT_START: i32 = 0;
const SPAWN_AT_END: i32 = 1;

/// The vault door's local state: where the lock is, its yaw, and the path the key flies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IceKeyVault {
    /// +0x00: the lock's position (the lock prop's).
    pub lock_point: Vec3,
    /// +0x0C: the lock's yaw (the lock prop's high parameter).
    pub lock_yaw: f32,
    /// +0x1C: the key's path, its id as a float.
    pub key_path: f32,
}

impl KindState for IceKeyVault {}

impl IceKeyVault {
    /// The key's path: the stored float, truncated.
    ///
    /// # Panics
    ///
    /// If the float does not fit an `i32` (the console stops there).
    #[must_use]
    pub fn key_path_id(&self) -> PathId {
        PathId(truncate_to_i32(self.key_path))
    }
}

/// The vault's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IceKeyVaultData {
    /// `D_80800920_chicekeydoor`: the loop sound of the opening.
    pub loop_sound: SoundDesc,
    /// `D_80800978_chicekeydoor`: the particles of the flying key.
    pub trail: ParticleScriptRef,
}

/// The kinds of the group with the actor id each is registered under.
pub fn puzzle_doors_kinds<W: PuzzleDoorsServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            VAULT_DOOR,
            KindEntry {
                data: kind_data(625, 0x8080_0930),
                info: vault_door_info::<W>,
            },
        ),
        (VAN_DOOR, van_door_entry()),
        (SMALL_TREX_DOOR, small_trex_door_entry()),
        (MERMAID_STATUE, mermaid_statue_entry()),
        (MERMAID_PUZZLE_DOOR, mermaid_door_entry()),
        (LOCKER_DOOR, locker_door_entry()),
        (OLD_KING_COAL_DOOR, old_king_coal_door_entry()),
        (PLANT_GRILL, plant_grill_entry()),
        (TENT_DOOR, tent_door_entry()),
    ]
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chicekeydoor_entrypoint_0")]
pub fn vault_door_info<W: PuzzleDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(vault_door_update::<W> as ActorHook<W>),
        draw: Some(vault_door_draw::<W> as DrawHook<W>),
        on_message: Some(vault_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The state of a door: the animation it is in.
fn state_of<W: PuzzleDoorsServices>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Shows the key's counter again (the original does this at the end of states 3 to 7).
fn show_key<W: PuzzleDoorsServices>(world: &mut W) {
    world.add_to_counter(KEY_ITEM, 0);
}

/// The arrival hook of the player's walk: the player's notice goes to the door (the marker is the
/// hook's argument).
fn notice_on_arrival<W: ActorWorld>(world: &mut W, marker: i32, player: PlayerSlot) {
    let marker = MarkerId(u8::try_from(marker).expect("the argument is the door's marker"));
    forward_player_notice(world, marker, player.0);
}

/// The key of a door: the actor of its partner marker.
fn key_of<W: PuzzleDoorsServices>(world: &W, actor: ActorIndex) -> Option<ActorIndex> {
    let marker = world.actors().get(actor).partner?;
    Some(world.actors().of_marker(world.markers(), marker))
}

/// The update, by state. 1 and 8 do nothing. 2: in the door's territory the player walks to the
/// lock. 3: the key's counter shows. 4: when the timer has run out the key appears (a deferred
/// message), the camera follows, the key is spent. 5: the key flies; at its end the key lands.
/// 6: the key turns. 7: the door swings open; at the end the player is free, the vault stays open.
///
/// # Panics
///
/// If a state beyond 4 has a partner marker without an actor, and as the callees.
#[doc(alias = "func_80800000_chicekeydoor")]
pub fn vault_door_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        VAULT_AWAITING_PLAYER => {
            if player_in_territory(world, actor) {
                let lock = local::<W, IceKeyVault>(world, actor).lock_point;
                let marker = i32::from(
                    world
                        .actors()
                        .get(actor)
                        .marker
                        .expect("the door has a marker")
                        .0,
                );
                world.main_player_reset_drone_walk();
                world.main_player_set_drone_byte_04(1);
                world.main_player_set_drone_on_arrival(Some(notice_on_arrival::<W>), marker);
                world.main_player_set_drone_byte_05(1);
                world.main_player_walk_to(&lock, WALK_PACE);
                start_animation(world, actor, VAULT_PLAYER_WALKS);
            }
        }
        VAULT_PLAYER_WALKS => show_key(world),
        VAULT_KEY_APPEARS => {
            let mut timer = world.actors().get(actor).timer;
            let expired = world.frame_time().step_timer_or_expire(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if expired {
                world.defer_message(actor, SPAWN_AT_START as u32);
                world.actors_mut().get_mut(actor).timer = APPEARS_SECONDS;
                let marker = world.actors().get(actor).marker;
                world.main_enter_pod_with_node_camera(marker, marker, KEY_SHOT, KEY_POD_FLAGS);
                world.start_track(KEY_JINGLE);
                world.add_to_counter(KEY_ITEM, -1);
                start_animation(world, actor, VAULT_KEY_FLIES);
            }
            show_key(world);
        }
        VAULT_KEY_FLIES => {
            if let Some(key) = key_of(world, actor)
                && fly_key(world, actor, key)
            {
                let position = world.actors().get(actor).position;
                world.play_packed_positional_sound(LAND_SOUND, &position, SOUND_DISTANCES);
                world.actors_mut().get_mut(actor).timer = KEY_TURN_SECONDS;
                start_animation(world, actor, VAULT_KEY_TURNS);
            }
            show_key(world);
        }
        VAULT_KEY_TURNS => {
            if let Some(key) = key_of(world, actor) {
                let mut timer = world.actors().get(actor).timer;
                if world.frame_time().step_timer_or_expire(&mut timer) {
                    let (door_position, key_position) = (
                        world.actors().get(actor).position,
                        world.actors().get(key).position,
                    );
                    subtract(
                        &mut local_mut::<W, IceKey>(world, key).offset_from_door,
                        &key_position,
                        &door_position,
                    );
                    world.actors_mut().get_mut(actor).timer = OPEN_SECONDS;
                    world.actors_mut().get_mut(key).rotation.x = KEY_TURNED_PITCH;
                    world.play_packed_positional_sound(TURN_SOUND, &door_position, SOUND_DISTANCES);
                    start_animation(world, actor, VAULT_OPENING);
                } else {
                    world.actors_mut().get_mut(actor).timer = timer;
                    world.actors_mut().get_mut(key).rotation.x =
                        remap_cosine_eased(timer, 1.0, 0.0, 0.0, KEY_TURNED_PITCH);
                }
            }
            show_key(world);
        }
        VAULT_OPENING => {
            let mut timer = world.actors().get(actor).timer;
            let expired = world.frame_time().step_timer_or_expire(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if expired {
                world.actors_mut().get_mut(actor).rotation.y = OPEN_YAW;
                let main = world.main_player();
                world.set_control_lock(main, ControlLock::NONE);
                world.set_progress_flag(VAULT_OPENED);
                stop_loop_sound(world, actor);
                let position = world.actors().get(actor).position;
                world.play_packed_positional_sound(OPEN_SOUND, &position, SOUND_DISTANCES);
                reset_activity_radius(world, actor, false);
                start_animation(world, actor, VAULT_OPEN);
            } else {
                let opened = remap_cosine_eased(timer, OPEN_SECONDS, 0.0, 0.0, 1.0);
                let position = world.actors().get(actor).position;
                let sound = world.content().interactables.vault_door.loop_sound;
                update_loop_sound(world, actor, &position, true, sound);
                world.actors_mut().get_mut(actor).rotation.y = opened * OPEN_YAW;
            }
            show_key(world);
        }
        _ => {}
    }
}

/// The messages. The player's notice (the walk has ended): the player is held in front of the
/// lock, the key appears; 0. The activation: an open vault is open at once; with a key in the
/// bag the lock and the path are found and the door waits for the player; otherwise the door is
/// inactive and shut; 0. The deferred message: the key is spawned and linked, at the start of its
/// path (argument 0, small) or at its full size (argument 1); 1.
///
/// # Panics
///
/// If the activation finds no lock or path prop (the original reads through NULL), if the key's
/// kind is not registered, and as the callees.
#[doc(alias = "func_80800318_chicekeydoor")]
pub fn vault_door_on_message<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::PLAYER_NOTICE => {
            let main = world.main_player();
            let mut stand = world.player_position_of(main);
            let yaw = local::<W, IceKeyVault>(world, actor).lock_yaw;
            add_assign_xz_direction(&mut stand, yaw, STAND_DISTANCE);
            let main = world.main_player();
            world.set_control_lock_at(main, ControlLock::LISTENING, Some(&stand));
            start_animation(world, actor, VAULT_KEY_APPEARS);
            world.actors_mut().get_mut(actor).timer = NOTICE_SECONDS;
            reset_activity_radius(world, actor, true);
            0
        }
        Message::ACTIVATED => {
            if world.progress_flag(VAULT_OPENED) {
                let this = world.actors_mut().get_mut(actor);
                this.rotation.y = OPEN_YAW;
                world.defer_message(actor, SPAWN_AT_END as u32);
                start_animation(world, actor, VAULT_OPEN);
            } else if PuzzleDoorsServices::item_count(world, KEY_ITEM) != 0 {
                let lock = world
                    .first_prop_with_id_near_actor(LOCK_PROP, Some(actor))
                    .expect("the vault has a lock prop (the original reads through NULL)");
                let lock = world.framework().props.node(lock);
                let mut point = Vec3::default();
                vec3::short_to_float(&mut point, &lock.position);
                let path_prop = world
                    .first_prop_with_id_near_actor(PATH_PROP, Some(actor))
                    .expect("the vault has a path prop (the original reads through NULL)");
                let path_prop = world.framework().props.node(path_prop);
                let mut path_point = Vec3::default();
                vec3::short_to_float(&mut path_point, &path_prop.position);
                let path = world.find_path_at_point(&path_point);
                let vault = local_mut::<W, IceKeyVault>(world, actor);
                vault.lock_point = point;
                vault.lock_yaw = lock.parameter.high() as f32;
                vault.key_path = path.0 as f32;
                start_animation(world, actor, VAULT_AWAITING_PLAYER);
            } else {
                world.actors_mut().get_mut(actor).set_active(false);
                start_animation(world, actor, VAULT_SHUT);
            }
            0
        }
        Message::AFTER_LOOP => {
            spawn_key(world, actor, argument);
            1
        }
        _ => 0,
    }
}

/// Spawns the key at the door, links the two by marker, and sets the key's start: at the start of
/// its path and small (argument 0), or at its full size (argument 1); the key cannot be touched and
/// is not drawn by the framework.
///
/// # Panics
///
/// If the key cannot be spawned, and as [`IceKeyVault::key_path_id`].
fn spawn_key<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex, argument: i32) {
    let position = world.actors().get(actor).position;
    let key = spawn_at_point(world, ICE_KEY, &position, 0).expect("the key can be spawned");
    let door_marker = world.actors().get(actor).marker;
    let key_marker = world.actors().get(key).marker;
    world.actors_mut().get_mut(key).partner = door_marker;
    world.actors_mut().get_mut(actor).partner = key_marker;
    match argument {
        SPAWN_AT_START => {
            let path = local::<W, IceKeyVault>(world, actor).key_path_id();
            let start = world.path_position(path, 0.0);
            let this = world.actors_mut().get_mut(key);
            this.position = start;
            this.scale = KEY_START_SCALE;
        }
        SPAWN_AT_END => world.actors_mut().get_mut(key).scale = 1.0,
        _ => {}
    }
    set_collidable(world, key, false);
    world.actors_mut().get_mut(key).lifecycle.set_visible(false);
}

/// The draw: the door; and, if the key is there and the door has been drawn this frame, the key
/// too: it is shown for the draw, from the turn on at the lock's point on the door's model and
/// with the door's yaw turned half way round, and hidden again.
///
/// # Panics
///
/// If the key's marker has no actor, and as the callees.
#[doc(alias = "func_8080057C_chicekeydoor")]
pub fn vault_door_draw<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    world.standard_draw(actor, list);
    let Some(key) = key_of(world, actor) else {
        return;
    };
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    world.actors_mut().get_mut(key).lifecycle.set_visible(true);
    if state_of(world, actor) >= VAULT_KEY_TURNS {
        let lock = model_point(world, actor, LOCK_POINT);
        let yaw = normalize_degrees(world.actors().get(actor).rotation.y - 180.0);
        let this = world.actors_mut().get_mut(key);
        this.position = lock;
        this.rotation.y = yaw;
    }
    world.standard_draw(key, list);
    world.actors_mut().get_mut(key).lifecycle.set_visible(false);
}

/// One step of the key's flight along its path; whether the flight has ended. The timer counts
/// down; the key is at the path's point of the timer's fraction, level; early on it leaves a
/// trail of particles and spins, and grows to its full size; each time the spin passes one of two
/// yaws upwards the key clinks, at a pitch from the flight's fraction.
///
/// # Panics
///
/// As [`IceKeyVault::key_path_id`].
#[doc(alias = "func_80800640_chicekeydoor")]
pub fn fly_key<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex, key: ActorIndex) -> bool {
    let before = world.actors().get(key).rotation.y;
    let mut timer = world.actors().get(actor).timer;
    let ended = world.frame_time().step_timer_or_expire(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    let fraction = remap_clamped(timer, FLIGHT_SECONDS, 0.0, 0.0, 1.0);
    let path = local::<W, IceKeyVault>(world, actor).key_path_id();
    let position = world.path_position(path, fraction);
    {
        let this = world.actors_mut().get_mut(key);
        this.position = position;
        this.rotation.x = 0.0;
    }
    let yaw = if fraction < SPIN_END {
        let trail = world.content().interactables.vault_door.trail;
        world.create_from_script(&position, Some(&position), 1.0, 1, trail);
        normalize_degrees(remap_cosine_eased(
            fraction,
            0.0,
            SPIN_END,
            0.0,
            SPIN_DEGREES,
        ))
    } else {
        KEY_END_YAW
    };
    let scale = if fraction < GROWTH_END {
        remap_cosine_eased(fraction, 0.0, GROWTH_END, KEY_START_SCALE, 1.0)
    } else {
        1.0
    };
    {
        let this = world.actors_mut().get_mut(key);
        this.rotation.y = yaw;
        this.scale = scale;
    }
    if CLINK_YAWS.iter().any(|&mark| before < mark && yaw >= mark) {
        let pitch = truncate_to_i32(sin_degrees(fraction * 180.0) * 0.4 + 1227.6);
        let word = (u32::from(pitch as u16) << 21).wrapping_add(0x1B_5E64);
        world.play_packed_positional_sound(word as i32, &position, SOUND_DISTANCES);
    }
    ended
}
