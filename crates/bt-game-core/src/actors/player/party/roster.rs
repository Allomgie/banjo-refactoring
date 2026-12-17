//! The roster's accessors: the slots, the main player and the bookkeeping words of
//! `Players<W>` (plan `4c/g1/party_roster.md` F7, F8, F11 and F15 of `core2/1ECE0B0.c`).
//!
//! Wave 4c's step K0-E ports the nine accessors K0-a deferred for want of a constructible
//! roster: [`Players::get`] (`func_800F53D0`), [`Players::in_use`] (`func_800F6BE4`),
//! [`Players::main`] (`func_800F54E4`), [`Players::slot_count`] (`func_800F5898`),
//! [`Players::removing_all`] (`func_800F6B34`), [`Players::set_main`] (`func_800F80D8`),
//! [`Players::mark_leaving`] (`func_800F82C0`), [`Players::set_previous`] (`func_800F86C4`)
//! and [`Players::is_controlled_in`] (`func_800F65D0`). Wave 4c's step K1a adds
//! [`spawn_player`] (`func_800F6140`), [`remove_player`] (`func_800F759C`),
//! [`set_main_player`] (`func_800F8128`) and [`Players::slot_of`] (`plsu_entrypoint_1`). The
//! roster's other functions (the update, the draw) are later steps'. Wave 4c's step K1b adds
//! [`spawn_partner`] (`func_800F6224`) and the alias `func_800F6204` of [`spawn_player`], [`Players::both_apart`] (`plsu_entrypoint_2`) (the K&R
//! form, whose callers pass the controller in the register the original does not name).
//! Wave 4c's rest of the plan adds [`for_each_active`] (`func_800F47C0`), [`remove_all_players`]
//! (`func_800F732C`) with its private `remove_players` (`func_800F482C`),
//! [`recall_clockwork_kazooie`] (`func_800F4FC4`), [`spawn_player_in`] (`func_800F6308`),
//! [`init_players`] (`func_800F73C4`), [`update_players`] (`func_800F84FC`),
//! [`interrupt_all_players`] (`func_800F8850` with its visitor `func_800F8830`),
//! [`Players::count`] (`func_800F5310`), [`Players::nearest_to`] (`plsu_entrypoint_0`) and
//! [`Players::slot_standing_on`] (`plsu_entrypoint_3`); `func_800F61E4` is the alias of
//! [`spawn_player`] for the controller -1. The two draw passes and the three model steps are
//! in [`super::draw`].
//!
//! Equivalence decisions:
//! - `func_800F53D0` reads `D_80135490[slot]` without a test. The slot -1 reads the word before
//!   the roster, which is always 0 (the unnamed bss padding no instruction addresses; plan
//!   P1-21), so [`Players::get`] answers `None` for [`PlayerSlot::NONE`]. A slot outside -1 to 7
//!   reads beside the array: it panics in [`PlayerSlot::index`].
//! - `func_800F6BE4` tests the range first, so [`Players::in_use`] never panics.
//! - `func_800F80D8` stores any `int`: the main player's slot is stored as it comes, also one
//!   that holds no player.
//! - `func_800F82C0` writes `leaving[slot]` without a test: a slot outside 0 to 7 writes beside
//!   the array and panics in [`PlayerSlot::index`].
//! - `func_800F86C4` stores the low halfwords of its two `int`s.
//! - `func_800F6140` finds the first free slot; with the roster full it returns slot 0 and does
//!   nothing else (a defined, wrong answer: category G, Q-4c1-8, the original's own loop end).
//!   The controller is the quadrant its view binds to (-1: the first free one) and is handed to
//!   the buttons as the view answers it. The calls whose results the original drops (the pane of
//!   the quadrant, the slot's view and camera) are made, in the original's order, for the call
//!   log's sake.
//! - `func_800F759C` while the update runs only marks the slot as leaving; else the removal is
//!   announced to the actors (message 0xB5, the slot as its argument), the player is freed, its
//!   view released and the slot emptied.

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::FrameworkWorld;
use crate::actors::framework::world::ScreenEffectWorld;
use crate::actors::player::InterruptId;
use crate::actors::player::PartyMode;
use crate::actors::player::Player;
use crate::actors::player::PlayerSlot;
use crate::actors::player::Players;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::api::queries::extent_bounds_of;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::lifecycle::place;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::party::duo::DuoWorld;
use crate::actors::player::party::parked::MemberCameraWorld;
use crate::actors::player::party::parked::respawn_parked_members;
use crate::actors::player::party::swap::update_party;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::actors::player::vitals::VitalsWorld;
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::cutscene::CutsceneWorld;
use crate::subsystems::ui::UiWorld;
use crate::world::manager::LevelId;
use crate::world::manager::ManagerWorld;
use crate::world::manager::WorldState;
use crate::world::transit::TransitWorld;
use bt_core::math::vec3;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

/// The level in which every player counts as controlled (`func_800F65D0`).
const ALL_CONTROLLED_LEVEL: LevelId = LevelId(0x1B);

impl<W: AnimationEvaluator> Players<W> {
    /// The player of a slot, as the original reads `D_80135490[slot]` (no range test): `None` for
    /// an empty slot and for [`PlayerSlot::NONE`] (the word before the roster is always 0).
    ///
    /// # Panics
    ///
    /// For a slot outside -1 to 7, where the original reads beside the array.
    #[doc(alias = "func_800F53D0")]
    pub fn get(&self, slot: PlayerSlot) -> Option<&Player<W>> {
        if slot.is_none() {
            return None;
        }
        self.slots[slot.index()].as_deref()
    }

    /// [`Players::get`], mutably.
    ///
    /// # Panics
    ///
    /// As [`Players::get`].
    pub fn get_mut(&mut self, slot: PlayerSlot) -> Option<&mut Player<W>> {
        if slot.is_none() {
            return None;
        }
        self.slots[slot.index()].as_deref_mut()
    }

    /// Whether the slot is one of the eight and holds a player.
    #[doc(alias = "func_800F6BE4")]
    #[doc(alias = "func_800F53E4")]
    pub fn in_use(&self, slot: PlayerSlot) -> bool {
        usize::try_from(slot.0)
            .ok()
            .and_then(|index| self.slots.get(index))
            .is_some_and(Option::is_some)
    }

    /// The main player's slot (`D_801354DC`) as the last [`Players::set_main`] stored it (0 in the
    /// zeroed roster).
    #[doc(alias = "func_800F54E4")]
    pub fn main(&self) -> PlayerSlot {
        self.main
    }

    /// The number of slots, 8.
    #[doc(alias = "func_800F5898")]
    pub fn slot_count(&self) -> i32 {
        PlayerSlot::COUNT
    }

    /// The byte "every player is being removed" (`D_801354DA`), as it is.
    #[doc(alias = "func_800F6B34")]
    pub fn removing_all(&self) -> u8 {
        self.removing_all
    }

    /// Stores the main player's slot, as it comes (it need not hold a player).
    #[doc(alias = "func_800F80D8")]
    pub fn set_main(&mut self, slot: PlayerSlot) {
        self.main = slot;
    }

    /// Marks the slot's player as leaving at the end of the update.
    ///
    /// # Panics
    ///
    /// For a slot outside 0 to 7, where the original writes beside the array.
    #[doc(alias = "func_800F82C0")]
    pub fn mark_leaving(&mut self, slot: PlayerSlot) {
        self.leaving[slot.index()] = true;
    }

    /// Stores the main player and its transformation of the last update, each as its low
    /// halfword.
    #[doc(alias = "func_800F86C4")]
    pub fn set_previous(&mut self, main: i32, transformation: i32) {
        self.previous_main = main as i16;
        self.previous_transformation = transformation as i16;
    }

    /// Whether the slot is the main player's; in the level 0x1B every slot is. The level is the
    /// caller's (`ManagerWorld::current_level`).
    #[doc(alias = "func_800F65D0")]
    pub fn is_controlled_in(&self, slot: PlayerSlot, level: LevelId) -> bool {
        level == ALL_CONTROLLED_LEVEL || self.main == slot
    }
}

impl<W: AnimationEvaluator> Players<W> {
    /// The first slot whose player has the transformation, `NONE` (-1) if there is none.
    #[doc(alias = "plsu_entrypoint_1")]
    #[doc(alias = "_plsu_entrypoint_1")]
    pub fn slot_of(&self, who: TransformationId) -> PlayerSlot {
        PlayerSlot::all()
            .find(|&slot| {
                self.get(slot)
                    .is_some_and(|player| player.common.transformation() == who)
            })
            .unwrap_or(PlayerSlot::NONE)
    }

    /// Whether the party is split up in the roster: a player of Banjo and a player of Kazooie both
    /// exist.
    #[doc(alias = "plsu_entrypoint_2")]
    #[doc(alias = "_plsu_entrypoint_2")]
    pub fn both_apart(&self) -> bool {
        self.slot_of(TransformationId::BANJO) != PlayerSlot::NONE
            && self.slot_of(TransformationId::KAZOOIE) != PlayerSlot::NONE
    }
}

/// The message that tells the actors a player's slot is being removed (`func_800F759C`).
const PLAYER_REMOVED: Message = Message(0xB5);

/// Puts a new player in the first free slot and returns the slot; `controller` is the quadrant
/// the player's view binds to (-1: the first free one). With the roster full nothing happens and
/// slot 0 is returned (category G).
#[doc(alias = "func_800F6140")]
#[doc(alias = "func_800F61E4")]
#[doc(alias = "func_800F6204")]
pub fn spawn_player<W: PlayersState + CameraWorld + LifecycleWorld>(
    world: &mut W,
    controller: i32,
) -> PlayerSlot {
    let Some(index) = world.players().slots.iter().position(Option::is_none) else {
        return PlayerSlot(0);
    };
    let slot = PlayerSlot(index as i32);
    let quadrant = usize::try_from(controller).ok();
    let mapped = world
        .bind_slot(index, quadrant, None)
        .map_or(-1, |quadrant| quadrant as i32);
    world.pane_of_quadrant(mapped);
    world.slot_view(index);
    world.view_camera(index);
    world.new_player(slot);
    let players = world.players_mut();
    players.leaving[index] = false;
    world.player_mut(slot).buttons.set_controller(mapped);
    slot
}

/// Puts a copy of a player in the first free slot and returns the slot: the new player binds the
/// view's quadrant of the original's controller, stands where the original stands and turns the
/// way the original is about to turn; the cameras are told the world plays. With the roster full
/// nothing happens and slot 0 is returned (category G, as [`spawn_player`]).
///
/// # Panics
///
/// For a slot `of` that holds no player (the original reads through NULL).
#[doc(alias = "func_800F6224")]
pub fn spawn_partner<W: PlayersState + CameraWorld + LifecycleWorld>(
    world: &mut W,
    of: PlayerSlot,
) -> PlayerSlot {
    let Some(index) = world.players().slots.iter().position(Option::is_none) else {
        return PlayerSlot(0);
    };
    let slot = PlayerSlot(index as i32);
    let controller = world.player(of).buttons.controller();
    let bound = world
        .bind_slot(index, usize::try_from(controller).ok(), None)
        .map_or(-1, |quadrant| quadrant as i32);
    world.new_player(slot);
    world.player_mut(slot).buttons.set_controller(bound);
    let position = world.player(of).position();
    place(world, slot, &position);
    let ideal = world.player(of).yaw.ideal();
    let yaw = &mut world.player_mut(slot).yaw;
    yaw.set_ideal(ideal);
    yaw.apply_ideal();
    world.world_state_changed(WorldState::PLAYING, WorldState::PLAYING);
    slot
}

/// Removes the player of a slot: while the update runs it only leaves at the end of it.
///
/// # Panics
///
/// For a slot outside 0 to 7 (where the original writes beside the roster; [`PlayerSlot::index`]).
#[doc(alias = "func_800F759C")]
pub fn remove_player<W: PlayersState + FrameworkWorld + LifecycleWorld + CameraWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    if world.players().updating != 0 {
        world.players_mut().mark_leaving(player);
        return;
    }
    world.broadcast_message(PLAYER_REMOVED, player.0);
    world.free_player(player);
    world.release_slot(player.0);
    let players = world.players_mut();
    players.slots[player.index()] = None;
    players.leaving[player.index()] = false;
}

/// Makes a slot the main player and shows its view.
#[doc(alias = "func_800F8128")]
pub fn set_main_player<W: PlayersState + CameraWorld>(world: &mut W, player: PlayerSlot) {
    world.players_mut().set_main(player);
    world.show_slot_view(player.0);
}

/// The interrupt that sends a clockwork Kazooie out (`func_800F4FC4`).
const CLOCKWORK_OUT: InterruptId = InterruptId(0x1F);
/// The interrupt every player gets (`func_800F8830`).
const EVERY_PLAYER: InterruptId = InterruptId(0x99);
/// The actors of this id are told when the clockwork Kazooie is recalled (`func_800F4FC4`).
const CLOCKWORK_ACTORS: i32 = 0x15E;
/// The message they get. It has the value of [`Message::OWNER_GONE`] but stays a local constant:
/// the argument differs (0 here, the player's slot there) and the receiver (the clockwork Kazooie's
/// actor) is not verified to be the one that message names.
const CLOCKWORK_RECALLED: Message = Message(0x2C);
/// The party's mode "split up" (`func_800F73C4` compares the byte with 2).
const SPLIT_UP: PartyMode = PartyMode(2);
/// The transformation of the player a map gets when it has none (`func_800F73C4`); 4c's T2 names
/// no 4 (Q-4c1-4).
const FIRST_FORM: TransformationId = TransformationId(4);

/// Runs `visit` for every player in play, slot 0 to 7, each slot read again when it is reached
/// (a visitor may add or remove players) (`func_800F47C0`).
#[doc(alias = "func_800F47C0")]
pub fn for_each_active<W: PlayersState>(world: &mut W, visit: fn(&mut W, PlayerSlot)) {
    for slot in PlayerSlot::all() {
        if world
            .players()
            .get(slot)
            .is_some_and(|player| player.active != 0)
        {
            visit(world, slot);
        }
    }
}

/// Whom [`remove_players`] removes (the original's argument: 0 for everyone, else a
/// transformation; both callers pass literals, O4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Removal {
    /// Every player.
    All,
    /// The players of one transformation.
    Transformation(TransformationId),
}

/// Removes the players of a kind: each one is freed, its view released and its slot emptied; the
/// "leaving" flags stay as they are (`func_800F482C`).
#[doc(alias = "func_800F482C")]
fn remove_players<W: PlayersState + LifecycleWorld + CameraWorld>(world: &mut W, who: Removal) {
    for slot in PlayerSlot::all() {
        let Some(player) = world.players().get(slot) else {
            continue;
        };
        let wanted = match who {
            Removal::All => true,
            Removal::Transformation(kind) => player.common.transformation() == kind,
        };
        if wanted {
            world.free_player(slot);
            world.release_slot(slot.0);
            world.players_mut().slots[slot.index()] = None;
        }
    }
}

/// Removes every player, the clockwork Kazooies first; the byte "every player is being removed"
/// is 1 meanwhile (`func_800F732C`).
#[doc(alias = "func_800F732C")]
pub fn remove_all_players<W: PlayersState + LifecycleWorld + CameraWorld>(world: &mut W) {
    world.players_mut().removing_all = 1;
    remove_players(
        world,
        Removal::Transformation(TransformationId::CLOCKWORK_KAZOOIE),
    );
    remove_players(world, Removal::All);
    world.players_mut().removing_all = 0;
}

/// Sends the clockwork Kazooie, if one plays, out (the interrupt 0x1F) and tells the actors with
/// the id 0x15E that it is recalled (message 0x2C) (`func_800F4FC4`).
#[doc(alias = "func_800F4FC4")]
pub fn recall_clockwork_kazooie<W: PlayersState + StateMachineWorld + DuoWorld>(world: &mut W) {
    let slot = world.players().slot_of(TransformationId::CLOCKWORK_KAZOOIE);
    if slot != PlayerSlot::NONE {
        world.send_interrupt(slot, CLOCKWORK_OUT);
    }
    world.send_to_actor_id(CLOCKWORK_ACTORS, CLOCKWORK_RECALLED, 0);
}

/// Puts a new player in a given slot, bound to the given controller (as it comes, also -1), at a
/// point; the cameras are told the world plays. The slot's player, if there is one, is replaced
/// (`func_800F6308`; the original hands out the player's pointer, which no caller reads).
///
/// # Panics
///
/// For a slot outside 0 to 7 (the original writes beside the roster; [`PlayerSlot::index`]).
#[doc(alias = "func_800F6308")]
pub fn spawn_player_in<W: PlayersState + CameraWorld + LifecycleWorld>(
    world: &mut W,
    slot: PlayerSlot,
    controller: i32,
    position: &Vec3,
) {
    let pane = world.add_pane();
    world.bind_slot(slot.index(), usize::try_from(controller).ok(), Some(pane));
    world.new_player(slot);
    world.player_mut(slot).buttons.set_controller(controller);
    place(world, slot, position);
    world.world_state_changed(WorldState::PLAYING, WorldState::PLAYING);
}

/// Empties the roster and makes the map's players: `count` new ones unless a cutscene plays or a
/// swap runs, the parked members that wait in the map, one player of the transformation 4 if
/// there is none yet, and, when the party is split up, the controlled one of Banjo, Kazooie and
/// the clockwork Kazooie as the main player; then every player enters the map (`func_800F73C4`).
#[doc(alias = "func_800F73C4")]
pub fn init_players<
    W: PlayersState
        + CameraWorld
        + LifecycleWorld
        + CutsceneWorld
        + ManagerWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + MemberCameraWorld
        + ScreenEffectWorld
        + TransitWorld
        + VitalsWorld
        + UiWorld,
>(
    world: &mut W,
    count: i32,
) {
    reset_roster(world.players_mut());
    if !world.in_cutscene() && !world.cutscene_playing() && !world.players().party.swap_running() {
        for _ in 0..count {
            spawn_player(world, -1);
        }
    }
    respawn_parked_members(world);
    if !PlayerSlot::all().any(|slot| world.players().in_use(slot)) {
        let first = spawn_player(world, -1);
        world.become_transformation(first, FIRST_FORM);
    }
    if world.players().party.mode() == SPLIT_UP {
        choose_controlled_of_split_pair(world);
    }
    for slot in PlayerSlot::all() {
        if world.players().get(slot).is_some() {
            world.enter_map(slot);
        }
    }
}

/// The roster as a new map finds it: no player, nobody leaving, the update not running, nobody
/// being removed, no previous main player, slot 0 the main one (`func_800F73C4`'s first part; the
/// drawn-last list and its count stay as they are).
fn reset_roster<W: AnimationEvaluator>(players: &mut Players<W>) {
    players.updating = 0;
    players.removing_all = 0;
    for slot in PlayerSlot::all() {
        players.slots[slot.index()] = None;
        players.leaving[slot.index()] = false;
    }
    players.previous_transformation = -1;
    players.previous_main = players.previous_transformation;
    players.set_main(PlayerSlot(0));
}

/// While Banjo and Kazooie both play: Kazooie is the main player if she is controlled, else
/// Banjo, else the clockwork Kazooie.
fn choose_controlled_of_split_pair<W: PlayersState + CameraWorld + ManagerWorld>(world: &mut W) {
    let banjo = world.players().slot_of(TransformationId::BANJO);
    let kazooie = world.players().slot_of(TransformationId::KAZOOIE);
    if banjo == PlayerSlot::NONE || kazooie == PlayerSlot::NONE {
        return;
    }
    let level = world.current_level();
    let chosen = if world.players().is_controlled_in(kazooie, level) {
        kazooie
    } else if world.players().is_controlled_in(banjo, level) {
        banjo
    } else {
        world.players().slot_of(TransformationId::CLOCKWORK_KAZOOIE)
    };
    set_main_player(world, chosen);
}

/// A frame of all players: they push each other apart, each one updates, the party updates, the
/// health display is told when the main player or its transformation changed, the players that
/// left are removed, and the main player and its transformation are kept (`func_800F84FC`).
#[doc(alias = "func_800F84FC")]
pub fn update_players<
    W: PlayersState
        + CameraWorld
        + FrameworkWorld
        + LifecycleWorld
        + CutsceneWorld
        + ManagerWorld
        + PartyWorld
        + PlayerWorld
        + StateMachineWorld
        + MemberCameraWorld
        + ScreenEffectWorld
        + TransitWorld
        + VitalsWorld
        + UiWorld,
>(
    world: &mut W,
) {
    push_players_apart(world);
    update_each_player(world);
    update_party(world);
    let main = world.players().main();
    let transformation = world.transformation_of(main);
    report_main_change(world, main, transformation);
    remove_leaving_players(world);
    world
        .players_mut()
        .set_previous(main.0, i32::from(transformation.0));
}

/// Every player that pushes others pushes every other player that may be pushed out of its
/// cylinder.
fn push_players_apart<W: PlayersState + LifecycleWorld + PlayerWorld>(world: &mut W) {
    for pusher in PlayerSlot::all() {
        let pushes = world
            .players()
            .get(pusher)
            .is_some_and(|player| player.common.pushes_others() != 0);
        if !pushes {
            continue;
        }
        let centre = world.player_position_of(pusher);
        let (top, bottom, radius) = extent_bounds_of(world, pusher);
        for pushed in PlayerSlot::all() {
            let may_be_pushed = pushed != pusher
                && world
                    .players()
                    .get(pushed)
                    .is_some_and(|player| player.common.pushable() != 0);
            if may_be_pushed {
                world.push_out_of_cylinder(pushed, &centre, top, bottom, radius);
            }
        }
    }
}

/// Updates every player, with the byte "the update runs" set meanwhile (a removal during the
/// update only marks the player as leaving).
fn update_each_player<W: PlayersState + LifecycleWorld>(world: &mut W) {
    world.players_mut().updating = 1;
    for slot in PlayerSlot::all() {
        if world.players().get(slot).is_some() {
            world.update_player(slot);
        }
    }
    world.players_mut().updating = 0;
}

/// Tells the health display the main player's transformation when the main player or its
/// transformation differs from the last frame's (not before the first frame, and not while a
/// shared health is on).
fn report_main_change<W: PlayersState + UiWorld>(
    world: &mut W,
    main: PlayerSlot,
    transformation: TransformationId,
) {
    let players = world.players();
    let (previous, previous_transformation) =
        (players.previous_main, players.previous_transformation);
    let changed = main.0 != i32::from(previous)
        || i32::from(transformation.0) != i32::from(previous_transformation);
    if previous != -1 && changed && world.players().health.shared() == 0 {
        world.request_transformation_change(u32::from(transformation.0));
    }
}

/// Removes the players the update marked as leaving.
fn remove_leaving_players<W: PlayersState + FrameworkWorld + LifecycleWorld + CameraWorld>(
    world: &mut W,
) {
    for slot in PlayerSlot::all() {
        if world.players().leaving[slot.index()] {
            remove_player(world, slot);
        }
    }
}

/// Gives every player in play the interrupt 0x99 (`func_800F8830` for one player).
fn interrupt_99<W: PlayersState + StateMachineWorld>(world: &mut W, slot: PlayerSlot) {
    world.send_interrupt(slot, EVERY_PLAYER);
}

/// Gives every player in play the interrupt 0x99 (`func_800F8850`).
#[doc(alias = "func_800F8830")]
#[doc(alias = "func_800F8850")]
pub fn interrupt_all_players<W: PlayersState + StateMachineWorld>(world: &mut W) {
    for_each_active(world, interrupt_99);
}

impl<W: AnimationEvaluator> Players<W> {
    /// The number of players (`func_800F5310`).
    #[doc(alias = "func_800F5310")]
    pub fn count(&self) -> i32 {
        self.slots.iter().filter(|slot| slot.is_some()).count() as i32
    }

    /// The player nearest to a point and where it is, the nearest by the squared distance, the
    /// first of equals (`plsu_entrypoint_0`).
    ///
    /// # Panics
    ///
    /// "nearest_player: no player in the roster" if no player is nearer than the largest float
    /// (the original returns an unset local; glitch candidate: its callers run in maps that have
    /// a player).
    #[doc(alias = "plsu_entrypoint_0")]
    #[doc(alias = "_plsu_entrypoint_0")]
    pub fn nearest_to(&self, point: &Vec3) -> (PlayerSlot, Vec3) {
        let mut nearest = None;
        let mut least = f32::MAX;
        for slot in PlayerSlot::all() {
            let Some(player) = self.get(slot) else {
                continue;
            };
            let position = player.position();
            let distance = vec3::distance_squared(&position, point);
            if distance < least {
                least = distance;
                nearest = Some((slot, position));
            }
        }
        nearest.expect("nearest_player: no player in the roster")
    }

    /// The first player that stands firm on a marker, `NONE` (-1) if there is none
    /// (`plsu_entrypoint_3`).
    #[doc(alias = "plsu_entrypoint_3")]
    #[doc(alias = "_plsu_entrypoint_3")]
    pub fn slot_standing_on(&self, marker: MarkerId) -> PlayerSlot {
        PlayerSlot::all()
            .find(|&slot| {
                self.get(slot).is_some_and(|player| {
                    player.is_stable() && player.collision.standing_on() == Some(marker)
                })
            })
            .unwrap_or(PlayerSlot::NONE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::actors::player::test_world::TestWorld;

    fn roster() -> Players<TestWorld> {
        Players::new()
    }

    #[test]
    fn an_empty_roster_has_no_player_anywhere() {
        let players = roster();
        assert!(players.get(PlayerSlot::NONE).is_none());
        for slot in PlayerSlot::all() {
            assert!(players.get(slot).is_none());
            assert!(!players.in_use(slot));
        }
        assert_eq!(players.slot_count(), 8);
        assert_eq!(players.removing_all(), 0);
    }

    #[test]
    fn a_slot_holding_a_player_is_in_use_and_answers_it() {
        let mut players = roster();
        players.slots[3] = Some(Box::new(Player::new(PlayerSlot(3))));
        assert!(players.in_use(PlayerSlot(3)));
        assert_eq!(
            players.get(PlayerSlot(3)).map(|p| p.slot),
            Some(PlayerSlot(3))
        );
        assert!(!players.in_use(PlayerSlot(2)));
    }

    #[test]
    fn in_use_is_false_outside_the_roster() {
        let mut players = roster();
        players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        for slot in [-2, -1, 8, 9, i32::MAX, i32::MIN] {
            assert!(!players.in_use(PlayerSlot(slot)), "slot {slot}");
        }
    }

    #[test]
    #[should_panic(expected = "outside the roster of eight")]
    fn get_beside_the_roster_panics() {
        let _ = roster().get(PlayerSlot(8));
    }

    #[test]
    fn the_main_slot_is_stored_as_it_comes() {
        let mut players = roster();
        for slot in [5, -1, 99] {
            players.set_main(PlayerSlot(slot));
            assert_eq!(players.main(), PlayerSlot(slot));
        }
    }

    #[test]
    fn marking_a_slot_sets_its_leaving_flag_only() {
        let mut players = roster();
        players.mark_leaving(PlayerSlot(6));
        assert_eq!(
            players.leaving,
            [false, false, false, false, false, false, true, false]
        );
    }

    #[test]
    #[should_panic(expected = "outside the roster of eight")]
    fn marking_a_slot_beside_the_roster_panics() {
        roster().mark_leaving(PlayerSlot(-1));
    }

    #[test]
    fn the_previous_pair_keeps_the_low_halfwords() {
        let mut players = roster();
        players.set_previous(65536 + 5, -1);
        assert_eq!(
            (players.previous_main, players.previous_transformation),
            (5, -1)
        );
        players.set_previous(0x1_8000, i32::MIN);
        assert_eq!(
            (players.previous_main, players.previous_transformation),
            (i16::MIN, 0)
        );
    }

    #[test]
    fn every_slot_is_controlled_in_level_0x1b_and_only_the_main_one_elsewhere() {
        let mut players = roster();
        players.set_main(PlayerSlot(2));
        assert!(players.is_controlled_in(PlayerSlot(2), LevelId(1)));
        assert!(!players.is_controlled_in(PlayerSlot(3), LevelId(1)));
        assert!(players.is_controlled_in(PlayerSlot(3), LevelId(0x1B)));
        assert!(players.is_controlled_in(PlayerSlot::NONE, LevelId(0x1B)));
        assert!(!players.is_controlled_in(PlayerSlot::NONE, LevelId(0x1C)));
    }

    fn player_at(players: &mut Players<TestWorld>, slot: usize, x: f32) {
        let mut player = Player::new(PlayerSlot(slot as i32));
        player.position.current = Vec3::new(x, 0.0, 0.0);
        players.slots[slot] = Some(Box::new(player));
    }

    #[test]
    fn the_count_is_the_number_of_players() {
        let mut players = roster();
        assert_eq!(players.count(), 0);
        player_at(&mut players, 1, 0.0);
        player_at(&mut players, 6, 0.0);
        assert_eq!(players.count(), 2);
    }

    #[test]
    fn the_nearest_player_is_found_by_the_squared_distance() {
        let mut players = roster();
        player_at(&mut players, 0, 10.0);
        player_at(&mut players, 2, 3.0);
        player_at(&mut players, 5, -4.0);
        let (slot, at) = players.nearest_to(&Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(slot, PlayerSlot(2));
        assert_eq!(at, Vec3::new(3.0, 0.0, 0.0));
    }

    #[test]
    fn of_two_equally_near_players_the_first_slot_is_nearest() {
        let mut players = roster();
        player_at(&mut players, 3, 2.0);
        player_at(&mut players, 4, -2.0);
        assert_eq!(
            players.nearest_to(&Vec3::new(0.0, 0.0, 0.0)).0,
            PlayerSlot(3)
        );
    }

    #[test]
    #[should_panic(expected = "nearest_player: no player in the roster")]
    fn the_nearest_player_of_an_empty_roster_panics() {
        let _ = roster().nearest_to(&Vec3::new(0.0, 0.0, 0.0));
    }

    fn standing(players: &mut Players<TestWorld>, slot: usize, marker: u8, stable: bool) {
        player_at(players, slot, 0.0);
        let player = players.slots[slot].as_mut().expect("a player");
        player.collision.mover.standing_on = Some(MarkerId(marker));
        player.water.contact = u8::from(stable);
        player.physics.velocity.y = -1.0;
    }

    #[test]
    fn the_first_stable_player_on_the_marker_is_found() {
        let mut players = roster();
        standing(&mut players, 1, 2, false);
        standing(&mut players, 3, 2, true);
        standing(&mut players, 4, 2, true);
        standing(&mut players, 5, 1, true);
        assert_eq!(players.slot_standing_on(MarkerId(2)), PlayerSlot(3));
        assert_eq!(players.slot_standing_on(MarkerId(1)), PlayerSlot(5));
        assert_eq!(players.slot_standing_on(MarkerId(3)), PlayerSlot::NONE);
    }

    #[test]
    fn a_player_that_moves_up_stands_on_nothing() {
        let mut players = roster();
        standing(&mut players, 2, 1, true);
        players.slots[2]
            .as_mut()
            .expect("a player")
            .physics
            .velocity
            .y = 0.5;
        assert_eq!(players.slot_standing_on(MarkerId(1)), PlayerSlot::NONE);
    }

    #[test]
    fn the_start_of_a_map_empties_the_roster_but_not_the_drawn_last_list() {
        let mut players = roster();
        player_at(&mut players, 2, 0.0);
        players.leaving[2] = true;
        players.updating = 1;
        players.removing_all = 1;
        players.drawn_last_count = 3;
        players.main = PlayerSlot(5);
        reset_roster(&mut players);
        assert_eq!(players.count(), 0);
        assert_eq!(players.leaving, [false; 8]);
        assert_eq!((players.updating, players.removing_all), (0, 0));
        assert_eq!(players.drawn_last_count, 3);
        assert_eq!(players.main, PlayerSlot(0));
        assert_eq!(
            (players.previous_main, players.previous_transformation),
            (-1, -1)
        );
    }
}
