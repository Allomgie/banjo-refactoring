//! Canary Mary's cage in Glitter Gulch Mine (`overlays/ch/canarymarycage.c`, overlay
//! `chcanarymarycage`, 7 functions).
//!
//! A shot breaks the cage: debris and a sound, the cage's flag, and the players near it are
//! walked by the drone to the spot where Canary Mary races off. Each player's arrival
//! ([`Message::PLAYER_NOTICE`]) is counted down in the presentation word; with the last one the
//! cage is open and no longer collidable. The cage's removal sets the flags that say the race is
//! ready.
//!
//! | Original | Rust |
//! |---|---|
//! | `chcanarymarycage_entrypoint_0` | [`info`] |
//! | `func_80800000_chcanarymarycage` | [`set_state`] |
//! | `func_8080018C_chcanarymarycage` | [`update`] |
//! | `func_80800284_chcanarymarycage` | [`first_update`] |
//! | `func_808002E0_chcanarymarycage` | [`on_removal`] |
//! | `func_80800338_chcanarymarycage` | [`broken`] |
//! | `func_80800410_chcanarymarycage` | [`on_message`] |
//!
//! - **\[D\] The services are one narrow trait.** [`CanaryMaryCageServices`] adds, to the
//!   breakables' [`BreakServices`], the callees whose port items are bound by more than the
//!   framework: the drone's walk, the player push-outs and the animation start.
//! - **\[D\] The arrivals' counter is the presentation word's `kind_index`** (4 bits at 23 to 20),
//!   where the original keeps it (other code may read it).
//! - **\[D\] The link to the exploder is data block 0** ([`ExploderLink`]).

use super::breakables::{BreakServices, destroyed_exploder};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindBlock, KindEntry, KindState, local_mut};
use bt_core::math::geometry::is_point_in_sphere;
use bt_core::math::vec3::{ShortVec3, Vec3, add_assign, set_xz_direction};
use bt_game_core::actors::framework::KindDataRef;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::block;
use bt_game_core::actors::framework::deferred::{marker_word, word_marker};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::link::TrackedActor;
use bt_game_core::actors::framework::markers::{prop_position, set_collidable};
use bt_game_core::actors::framework::messages::{Message, send_to_marker};
use bt_game_core::actors::framework::player_sense::forward_player_notice;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::actors::player::state_machine::WalkPace;
use bt_game_core::actors::player::state_machine::drone::ArrivalHook;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The overlay `chcanarymarycage`'s place in the overlay table.
pub const OVERLAY: u16 = 400;
/// The descriptor of the cage (`D_80800674_chcanarymarycage`).
pub const CAGE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0674);
/// The cage's actor id.
pub const CAGE: ActorId = ActorId(0x176);

/// The flag set when the cage is broken.
pub const CAGE_BROKEN: GameFlag = GameFlag(1);
/// The flags that say the race can start, and that Canary Mary is free.
pub const READY_TO_RACE: GameFlag = GameFlag(0x66);
pub const FREED: GameFlag = GameFlag(0x507);
/// The flag the open cage clears or sets (the original stores 1 in flag 0).
const OPEN_FLAG: GameFlag = GameFlag(0);

/// The cage's states: closed, breaking, gathering the players, and open.
pub const CLOSED: AnimationIndex = AnimationIndex(1);
pub const BREAKING: AnimationIndex = AnimationIndex(2);
pub const GATHERING: AnimationIndex = AnimationIndex(3);
pub const OPEN: AnimationIndex = AnimationIndex(4);

/// The players the game has room for, and the radius of the circle that gathers them.
const PLAYER_SLOTS: i32 = 8;
const GATHER_RADIUS: f32 = 420.0;
/// How fast the gathered players walk to the spot (per second, as a pace).
const WALK_SPEED: f32 = 200.0;
/// The drone's flags a walk to the spot sets.
const PASS_THROUGH: u8 = 1;
const REST_ON_ARRIVAL: u8 = 1;

/// The push-outs of the closed cage: a cylinder behind it and a box in front of it.
const BEHIND_DISTANCE: f32 = 60.0;
const BEHIND_YAW: f32 = 180.0;
const CYLINDER: (f32, f32, f32) = (440.0, 0.0, 280.0);
const AHEAD_DISTANCE: f32 = 145.0;
const AHEAD_RISE: f32 = 150.0;
const BOX: (f32, f32, f32) = (150.0, 300.0, 50.0);

/// Where the broken cage's debris bursts: along its yaw less 100, at a height.
const DEBRIS_YAW: f32 = -100.0;
const DEBRIS_DISTANCE: f32 = 300.0;
const DEBRIS_HEIGHT: f32 = 180.0;
const DEBRIS_SCALE: f32 = 1.0;
const DEBRIS_COUNT: i32 = 10;
/// The options of the explosion at the shooter's prop point.
const EXPLOSION: ExploderOptions = ExploderOptions(0x44);
/// The sections of the exploded model that are shown (index, shown), and the speeds of its pieces.
const SECTIONS: [(i32, i32); 3] = [(1, 0), (2, 1), (3, 0)];
const PIECE_SPEED: (f32, f32) = (200.0, 300.0);
/// The parts of the cage's model, drawn by its state.
const PART_STATE: i32 = 1;
const PART_BARS: i32 = 2;
const PART_TOP: i32 = 3;

/// The cage's local block: scratch space for a point (words 0 to 2).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cage {
    /// The point of the push-outs and of the debris.
    pub point: Vec3,
}

impl KindState for Cage {}

/// Data block 0: the link to the exploder that breaks the cage's model.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExploderLink {
    /// The tracked exploder.
    pub link: TrackedActor,
}

impl KindState for ExploderLink {}

/// Block 0, made with the actor.
fn exploder_link_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(ExploderLink::default());
    block
}

/// The cage's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CageData {
    /// `D_80800610_chcanarymarycage`: the centre of the circle that gathers the players.
    pub gather_centre: Vec3,
    /// `D_8080061C_chcanarymarycage`: where the gathered players walk to.
    pub walk_target: Vec3,
    /// `D_80800628_chcanarymarycage`: the debris of the broken cage.
    pub debris: ParticleScriptRef,
    /// `D_80800668_chcanarymarycage`: the sound of the break.
    pub break_sound: SoundScriptRef,
}

/// What the cage reaches of the rest of the game besides the breakables' services: one method
/// per callee that leaves the content, with the original's name and the port item in its
/// documentation.
pub trait CanaryMaryCageServices: BreakServices {
    /// Starts the animation of a state (`func_80101FDC`; `playback::start_animation`,
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Fetches the actor's data block `slot`; the typed block is then read with
    /// `block` (`func_80100094`; as the beehives'
    /// `fetch_data_block`: the block is memory the original hands out).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);

    /// Lets a player's drone walk start again (`func_800F497C`; `Drone::reset_walk`,
    /// `PartyWorld`).
    fn reset_drone_walk(&mut self, player: PlayerSlot);

    /// Sets a player's drone's pass-through byte (`func_800F49A8`; `Drone::set_pass_through`,
    /// `PlayerWorld::set_drone_byte_04`).
    fn set_drone_byte_04(&mut self, player: PlayerSlot, value: u8);

    /// Sets a player's drone's rest-on-arrival byte (`func_800F4A00`;
    /// `Drone::set_rest_on_arrival`, `PlayerWorld::set_drone_byte_05`).
    fn set_drone_byte_05(&mut self, player: PlayerSlot, value: u8);

    /// Sets the hook a player's drone calls on arrival and its argument (`func_800F49D4`;
    /// `Drone::set_on_arrival`, `PlayerWorld::set_drone_on_arrival`).
    fn set_drone_on_arrival(
        &mut self,
        player: PlayerSlot,
        hook: Option<ArrivalHook<Self>>,
        argument: i32,
    );

    /// Has a player's drone walk to a target (`func_800F4AC0`; `drone::walk_to`,
    /// `DroneBounds + PlayerPositionWorld`).
    fn walk_to(&mut self, player: PlayerSlot, target: &Vec3, pace: WalkPace);

    /// Pushes the main player out of a cylinder (`func_8008FB10`;
    /// `main_player_push_out_of_cylinder`, `PartyWorld + PlayerWorld`).
    fn main_player_push_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;

    /// Pushes the main player out of a box given by its centre and half extents (`func_8008FAC8`;
    /// `main_player_push_out_of_centred_box`, `PartyWorld + PlayerWorld`).
    fn main_player_push_out_of_centred_box(
        &mut self,
        centre: &Vec3,
        half_x: f32,
        half_y: f32,
        half_z: f32,
    ) -> bool;

    /// Whether the main player cannot be shot at now (`func_80090270`; `main_player_busy`,
    /// `PartyWorld + PlayerWorld`).
    fn main_player_busy(&mut self) -> bool;

    /// Whether a cutscene runs (`func_800DB9B0`; `cutscene::in_cutscene`, `ProgressWorld`).
    fn in_cutscene(&mut self) -> bool;

    /// Starts an explosion of `source` centred on a prop's position (`chexploder_entrypoint_4`;
    /// `exploder::api::explode_at`, `ExploderBounds`).
    fn explode_at(&mut self, source: ActorIndex, position: &ShortVec3, options: ExploderOptions);

    /// The pre-draw step of the standard draw (`func_801015D0`; `model_draw::standard_pre_draw`,
    /// `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);

    /// Draws the actor's model with the list in the message register (`func_801018A4`;
    /// `model_draw::draw_with_message_setup`, `DrawWorld + ManagerWorld`).
    fn draw_with_message_list(&mut self, actor: ActorIndex);
}

/// The kind of the unit with the actor id it is registered under.
pub fn canary_mary_cage_kinds<W: CanaryMaryCageServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(CAGE, entry())]
}

/// The cage's entry for the registry.
pub fn entry<W: CanaryMaryCageServices>() -> KindEntry<W> {
    KindEntry {
        data: CAGE_DATA,
        info: info::<W>,
    }
}

/// The cage's descriptor: the hooks of this module.
#[doc(alias = "chcanarymarycage_entrypoint_0")]
pub fn info<W: CanaryMaryCageServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_remove: Some(on_removal::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        data_blocks: [Some(exploder_link_block), None],
        ..ActorInfo::default()
    }
}

/// The cage's state number.
fn kind_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// The number of players still on their way.
fn arrivals<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).presentation.kind_index()
}

fn set_arrivals<W: ActorWorld>(world: &mut W, actor: ActorIndex, count: u32) {
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_kind_index(count);
}

/// The hook of a drone's arrival: tells the cage (the marker word is the hook's argument) which
/// player came.
fn arrived<W: CanaryMaryCageServices>(world: &mut W, marker_argument: i32, player: PlayerSlot) {
    let marker = word_marker(marker_argument as u32).expect("the cage's marker was stored");
    forward_player_notice(world, marker, player.0);
}

/// Starts the animation of a state and does what the state asks: gathering has every player in
/// the circle walked to the spot (and counted), and with nobody to wait for the cage is open;
/// open clears the cage's flag and makes it passable.
#[doc(alias = "func_80800000_chcanarymarycage")]
pub fn set_state<W: CanaryMaryCageServices>(
    world: &mut W,
    actor: ActorIndex,
    state: AnimationIndex,
) {
    world.start_animation(actor, state);
    match kind_state(world, actor) {
        3 => {
            gather_players(world, actor);
            if arrivals(world, actor) == 0 {
                set_state(world, actor, OPEN);
            }
        }
        4 => {
            world.store_progress_flag(OPEN_FLAG, true);
            set_collidable(world, actor, false);
        }
        _ => {}
    }
}

/// Walks every player in the circle to the spot, and counts them.
fn gather_players<W: CanaryMaryCageServices>(world: &mut W, actor: ActorIndex) {
    let data = world.content().interactables.canary_mary_cage.clone();
    let marker = world.actors().get(actor).marker;
    for slot in 0..PLAYER_SLOTS {
        let player = PlayerSlot(slot);
        if !world.is_present(player) {
            continue;
        }
        let position = world.player_position_of(player);
        if is_point_in_sphere(&position, GATHER_RADIUS, &data.gather_centre) {
            world.reset_drone_walk(player);
            world.set_drone_byte_04(player, PASS_THROUGH);
            world.set_drone_byte_05(player, REST_ON_ARRIVAL);
            world.set_drone_on_arrival(
                player,
                Some(arrived::<W> as ArrivalHook<W>),
                marker.map_or(0, marker_word) as i32,
            );
            world.walk_to(
                player,
                &data.walk_target,
                WalkPace::SpeedAsDuration(WALK_SPEED),
            );
            let counted = arrivals(world, actor) + 1;
            set_arrivals(world, actor, counted);
        }
    }
}

/// The closed cage keeps the main player out: a cylinder behind it and a box in front of it; a
/// broken cage starts to gather the players.
#[doc(alias = "func_8080018C_chcanarymarycage")]
pub fn update<W: CanaryMaryCageServices>(world: &mut W, actor: ActorIndex) {
    match kind_state(world, actor) {
        1 => {
            let (position, yaw) = {
                let this = world.actors().get(actor);
                (this.position, this.rotation.y)
            };
            let mut point = Vec3::ZERO;
            set_xz_direction(&mut point, yaw + BEHIND_YAW, BEHIND_DISTANCE);
            add_assign(&mut point, &position);
            local_mut::<W, Cage>(world, actor).point = point;
            world.main_player_push_out_of_cylinder(&point, CYLINDER.0, CYLINDER.1, CYLINDER.2);
            set_xz_direction(&mut point, yaw, AHEAD_DISTANCE);
            add_assign(&mut point, &position);
            point.y += AHEAD_RISE;
            local_mut::<W, Cage>(world, actor).point = point;
            world.main_player_push_out_of_centred_box(&point, BOX.0, BOX.1, BOX.2);
        }
        2 => set_state(world, actor, GATHERING),
        _ => {}
    }
}

/// A cage whose race is ready, or at the ending cutscene, starts open; the link to the exploder
/// is cleared.
#[doc(alias = "func_80800284_chcanarymarycage")]
pub fn first_update<W: CanaryMaryCageServices>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    if world.progress_flag(READY_TO_RACE) || world.ending_cutscene_runs() {
        set_state(world, actor, OPEN);
    }
    block_mut_link(world, actor).clear();
}

/// The link of data block 0.
fn block_mut_link<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut TrackedActor {
    &mut bt_game_core::actors::framework::block_mut::<W, ExploderLink>(world, actor, 0).link
}

/// Removing the cage outside a cutscene, once it is broken and Canary Mary not yet free, sets
/// the flags that say the race is ready and she is free.
#[doc(alias = "func_808002E0_chcanarymarycage")]
pub fn on_removal<W: CanaryMaryCageServices>(world: &mut W, _actor: ActorIndex) {
    if !world.in_cutscene() && world.progress_flag(CAGE_BROKEN) && !world.progress_flag(FREED) {
        world.set_progress_flag(READY_TO_RACE);
        world.set_progress_flag(FREED);
    }
}

/// A shot breaks the cage: a sound, debris along its side, the exploder at the shooter's prop
/// point, the cage's flag, and the gathering of the players.
#[doc(alias = "func_80800338_chcanarymarycage")]
pub fn broken<W: CanaryMaryCageServices>(
    world: &mut W,
    actor: ActorIndex,
    attacker: bt_game_core::actors::framework::markers::MarkerId,
) {
    let data = world.content().interactables.canary_mary_cage.clone();
    let (position, yaw) = {
        let this = world.actors().get(actor);
        (this.position, this.rotation.y)
    };
    world.play_one_shot(actor, &position, data.break_sound);
    let mut point = Vec3::ZERO;
    set_xz_direction(&mut point, yaw + DEBRIS_YAW, DEBRIS_DISTANCE);
    point.y = DEBRIS_HEIGHT;
    add_assign(&mut point, &position);
    local_mut::<W, Cage>(world, actor).point = point;
    world.create_from_script(&point, None, DEBRIS_SCALE, DEBRIS_COUNT, data.debris);
    let at = prop_position(world, attacker);
    world.explode_at(actor, &at, EXPLOSION);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_visible(true);
    world.set_progress_flag(CAGE_BROKEN);
    set_state(world, actor, BREAKING);
}

/// The cage's messages: the exploder's answer is tuned and linked, the draw is passed on to the
/// linked exploder, the pre-draw shows the model's parts, an arrival is counted, and a shot
/// breaks the cage when the main player is free.
///
/// # Panics
///
/// If the shot names no marker (the original reads through the null pointer).
#[doc(alias = "func_80800410_chcanarymarycage")]
pub fn on_message<W: CanaryMaryCageServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    world.fetch_data_block(actor, 0);
    match message {
        Message::EXPLODED => {
            let exploder = destroyed_exploder(world);
            for (index, shown) in SECTIONS {
                world.set_exploder_section(exploder, index, shown);
            }
            world.set_exploder_speed(exploder, PIECE_SPEED.0, PIECE_SPEED.1);
            let marker = world.actors().get(exploder).marker;
            let mut link = block::<W, ExploderLink>(world, actor, 0).link;
            link.track(world.framework(), marker);
            *block_mut_link(world, actor) = link;
        }
        Message::DRAW_NOW => {
            let mut link = block::<W, ExploderLink>(world, actor, 0).link;
            let linked = link.actor(world.framework());
            *block_mut_link(world, actor) = link;
            world.draw_with_message_list(actor);
            if let Some(linked) = linked
                && let Some(marker) = world.actors().get(linked).marker
            {
                send_to_marker(world, marker, Message::DRAW_NOW, 0);
            }
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            let bars = if kind_state(world, actor) == CLOSED.0 {
                1
            } else {
                2
            };
            world.set_part_selector(PART_STATE, bars);
            world.set_part_selector(PART_BARS, 0);
            world.set_part_selector(PART_TOP, 1);
        }
        Message::PLAYER_NOTICE => {
            let left = arrivals(world, actor).wrapping_sub(1) & 0xF;
            set_arrivals(world, actor, left);
            if left == 0 {
                set_state(world, actor, OPEN);
            }
        }
        Message::SHOT => {
            if !world.main_player_busy() {
                let attacker = word_marker(argument as u32).expect("the cage is shot by no marker");
                broken(world, actor, attacker);
            }
        }
        _ => return 0,
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The descriptor is the overlay's data at the original's address; the gathering radius is the original's.
    #[test]
    fn the_descriptor_and_the_numbers_are_the_originals() {
        assert_eq!(OVERLAY, 400);
        assert_eq!(CAGE_DATA, kind_data(400, 0x8080_0674));
        assert_eq!(GATHER_RADIUS, 420.0);
    }
}
