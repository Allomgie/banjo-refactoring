//! The statue puzzle in Jolly Roger's Lagoon (`overlays/ch/mermaidstatue.c`, overlays
//! `chmermaidstatue`): six statues that must be hit in an order that is drawn once per save,
//! and the door that opens when they have been. Each statue hit that is right counts, a wrong
//! one starts the puzzle again.
//!
//! | Original | Rust |
//! |---|---|
//! | `chmermaidstatue_entrypoint_0` | [`mermaid_statue_info`] |
//! | `chmermaidstatue_entrypoint_1` | [`mermaid_door_info`] |
//! | `func_80800018_chmermaidstatue` | [`mermaid_statue_first_update`] |
//! | `func_80800094_chmermaidstatue` | [`mermaid_statue_update`] |
//! | `func_8080009C_chmermaidstatue` | [`mermaid_statue_draw`] |
//! | `func_808000E0_chmermaidstatue` | [`mermaid_statue_on_message`] |
//! | `func_80800150_chmermaidstatue` | [`puzzle_order`] |
//! | `func_808001B0_chmermaidstatue` | [`statue_hit`] |
//! | `func_808002C8_chmermaidstatue` | [`mermaid_door_first_update`] |
//!
//! - **\[D\] The first callee of the statue's first update gets the actor in a register**, not as
//!   an argument; the port passes it.
//! - **\[A\] The order table has the rows the image holds before the statue's descriptor.** An
//!   order beyond them panics (Q-5a1-17).

use crate::interactables::door::{self, DoorOptions};
use crate::interactables::ice_key_vault_door::PuzzleDoorsServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local_mut};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::section::{probe_section_floor, section_of};
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The actor id of the statues.
pub const MERMAID_STATUE: ActorId = ActorId(0x3C0);
/// The actor id of the puzzle's door (the statues send it its message).
pub const MERMAID_PUZZLE_DOOR: ActorId = ActorId(0x3C1);

/// The flag that says the puzzle is solved.
pub const PUZZLE_COMPLETE: GameFlag = GameFlag(0x18D);
/// The flag that says the order has been drawn, and the counter (two bits) that holds it.
const ORDER_CHOSEN: GameFlag = GameFlag(0x6AE);
const ORDER: GameFlag = GameFlag(0x6AF);
/// The counter (three bits) of the statues hit so far in the right order.
const INPUT: GameFlag = GameFlag(0x6B1);
/// How many statues the puzzle has.
const STATUES: i32 = 6;
/// The hit sources the statues ignore.
const IGNORED_HIT_SOURCES: u32 = 0x40;

/// The statue's state number once the puzzle is solved.
pub const STATUE_SOLVED: AnimationIndex = AnimationIndex(2);

/// The tracks: the puzzle is solved, a right statue, a wrong one.
const SOLVED_TRACK: i32 = 0x10;
const RIGHT_TRACK: i32 = 0xE;
const WRONG_TRACK: i32 = 0xF;
/// The camera shot of the solved puzzle and its flags.
const SOLVED_SHOT: i32 = 0x1E;
const SOLVED_POD_FLAGS: PodFlags = PodFlags(0x10);
/// The map part the hint shows and the selector the statues' models use.
const HINT_PART: i32 = 1;
const STATUE_SELECTOR: i32 = 3;
/// The placement value of the first statue (draw) and of the first (puzzle).
const FIRST_STATUE_DRAW: u32 = 0x31;
const FIRST_STATUE_PUZZLE: u32 = 50;
/// The drawn orders are 0 to 3.
const ORDERS: i32 = 3;

/// The statue's local state: the map section it stands in (word 6).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MermaidStatue {
    /// The map section of the statue; -1 for none.
    pub section: i32,
}

impl KindState for MermaidStatue {}

/// The puzzle's ROM content: the order of the statues' numbers, one row per drawn order
/// (`D_80800330_chmermaidstatue`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MermaidPuzzleData {
    /// The rows of the table.
    pub orders: Vec<[i16; 6]>,
}

/// The statue's entry for the registry.
pub fn mermaid_statue_entry<W: PuzzleDoorsServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(292, 0x8080_0354),
        info: mermaid_statue_info::<W>,
    }
}

/// The puzzle door's entry for the registry.
pub fn mermaid_door_entry<W: PuzzleDoorsServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(292, 0x8080_039C),
        info: mermaid_door_info::<W>,
    }
}

/// The statue's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chmermaidstatue_entrypoint_0")]
pub fn mermaid_statue_info<W: PuzzleDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(mermaid_statue_update::<W> as ActorHook<W>),
        draw: Some(mermaid_statue_draw::<W> as DrawHook<W>),
        first_update: Some(mermaid_statue_first_update::<W> as ActorHook<W>),
        on_message: Some(mermaid_statue_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The puzzle door's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chmermaidstatue_entrypoint_1")]
pub fn mermaid_door_info<W: PuzzleDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(mermaid_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The statue finds its map section and is put on the section's floor; the puzzle starts again;
/// the statue ignores one kind of hit; in a solved puzzle it can no longer be hit and is in its
/// solved state.
#[doc(alias = "func_80800018_chmermaidstatue")]
pub fn mermaid_statue_first_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let section = section_of(world, actor);
    local_mut::<W, MermaidStatue>(world, actor).section = section;
    probe_section_floor(world, actor, section, false);
    world.set_progress_counter(INPUT, 0, 3);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_ignored_hit_sources(IGNORED_HIT_SOURCES);
    if world.progress_flag(PUZZLE_COMPLETE) {
        set_collidable(world, actor, false);
        start_animation(world, actor, STATUE_SOLVED);
    }
}

/// The statue's update does nothing.
#[doc(alias = "func_80800094_chmermaidstatue")]
pub fn mermaid_statue_update<W: PuzzleDoorsServices>(_world: &mut W, _actor: ActorIndex) {}

/// The draw: the statue's own model is the one the selector picks for its number; then the
/// standard draw.
#[doc(alias = "func_8080009C_chmermaidstatue")]
pub fn mermaid_statue_draw<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    let variant = world.actors().get(actor).behaviour.placement_value();
    world.set_part_selector(
        STATUE_SELECTOR,
        variant.wrapping_sub(FIRST_STATUE_DRAW) as i32,
    );
    world.standard_draw(actor, list);
}

/// A shot on a statue is a hit on the puzzle; the activation shows the hint of the drawn order
/// on the map. Both are answered with 1.
#[doc(alias = "func_808000E0_chmermaidstatue")]
pub fn mermaid_statue_on_message<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => statue_hit(world, actor),
        Message::ACTIVATED => {
            let order = puzzle_order(world);
            world.set_map_part(HINT_PART, order + 1);
        }
        _ => return 0,
    }
    1
}

/// The order of the statues of this save: drawn from 0 to 3 at the first call, then kept in the
/// flags.
#[doc(alias = "func_80800150_chmermaidstatue")]
pub fn puzzle_order<W: PuzzleDoorsServices>(world: &mut W) -> i32 {
    if world.progress_flag(ORDER_CHOSEN) {
        return world.progress_counter(ORDER, 2);
    }
    let order = world.rng_mut().next_int_in(0, ORDERS);
    world.set_progress_counter(ORDER, order, 2);
    world.set_progress_flag(ORDER_CHOSEN);
    order
}

/// A statue is hit. The puzzle counts the statues hit in the order: a right one counts (the last
/// one opens the door, with a shot of the camera and a jingle); a wrong one starts again.
///
/// # Panics
///
/// If the drawn order is beyond the table's rows (Q-5a1-17).
#[doc(alias = "func_808001B0_chmermaidstatue")]
pub fn statue_hit<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (variant, marker) = (this.behaviour.placement_value(), this.marker);
    let statue = variant.wrapping_sub(FIRST_STATUE_PUZZLE) as i32;
    let mut hit = world.progress_counter(INPUT, 3);
    if hit == STATUES {
        return;
    }
    let order = puzzle_order(world);
    let expected =
        world.content().interactables.mermaid_puzzle.orders[order as usize][hit as usize];
    if statue == i32::from(expected) {
        hit += 1;
        world.set_progress_counter(INPUT, hit, 3);
        if hit == STATUES {
            if !world.progress_flag(PUZZLE_COMPLETE) {
                world.start_track(SOLVED_TRACK);
                world.main_enter_pod_with_node_camera(marker, None, SOLVED_SHOT, SOLVED_POD_FLAGS);
                send_to_actor_id(
                    world,
                    i32::from(MERMAID_PUZZLE_DOOR.0),
                    door::messages::OPEN,
                    0,
                );
                world.set_progress_flag(PUZZLE_COMPLETE);
            }
        } else {
            world.start_track(RIGHT_TRACK);
        }
    } else {
        world.set_progress_counter(INPUT, 0, 3);
        world.start_track(WRONG_TRACK);
    }
}

/// The door of the puzzle: built as a door that slides down and is deleted when open, following
/// the flag of the solved puzzle; with its sound and its times.
///
/// # Panics
///
/// As the door library's builder.
#[doc(alias = "func_808002C8_chmermaidstatue")]
pub fn mermaid_door_first_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let start = door::make_sliding(
        world,
        actor,
        0.0,
        90.0,
        400.0,
        DoorOptions::DELETE_WHEN_OPEN,
        Some(PUZZLE_COMPLETE),
    );
    if start.exists() {
        door::use_sound_preset(world, actor, 0xD);
        door::set_move_time(world, actor, 2.0);
        door::set_open_delay(world, actor, 3.0);
    }
}
