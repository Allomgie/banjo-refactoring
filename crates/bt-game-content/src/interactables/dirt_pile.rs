//! Cloud Cuckooland's eight dirt piles (`overlays/ch/fantasy/drillfield.c`, overlay
//! `chfantasydrillfield`): Bill Drill digs them up. A seed kept in the save's flags shuffles which
//! pile hides which item; a pile that is broken spawns its item, sets its flag and bursts into
//! debris. The variables of the overlay (its `.bss`) are [`DirtPiles`]' records.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfantasydrillfield_entrypoint_0` | [`info`] |
//! | `func_80800000_chfantasydrillfield` | [`place`] |
//! | `func_808000C4_chfantasydrillfield` | [`shuffle`] |
//! | `func_80800360_chfantasydrillfield` | [`all_assigned`] |
//! | `func_808003C8_chfantasydrillfield` | [`take_item`] |
//! | `func_8080048C_chfantasydrillfield` | [`first_update`] |
//! | `func_808004E8_chfantasydrillfield` | [`update`] |
//! | `func_8080054C_chfantasydrillfield` | [`on_message`] |
//!
//! - **\[D\] The ninth record.** The original's test of the records goes one past the eight (past
//!   the overlay's `.bss`); [`take_item`] counts that record as not taken, without reading it
//!   (DEVIATIONS row G).
//! - **\[D\] The pile's own actor.** The original calls the placement without its argument;
//!   [`place`] gets the actor.

use super::bill_drill_boulder::BillDrillServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::vec3::{Vec3, copy};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::{actors_of_id, actors_of_id_within};
use bt_game_core::actors::framework::markers::{MarkerId, clear_prop_flag, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::SurfaceFlags;

/// The actor id of the piles.
pub const DIRT_PILE: ActorId = ActorId(0x40A);

/// How many piles there are.
const PILE_COUNT: usize = 8;
/// The flag that says the items have been shuffled in this run of the map.
const SHUFFLED: GameFlag = GameFlag(0xA0F);
/// The flag that says the seed is stored, and the first of the four flags that hold its bits.
const SEED_STORED: GameFlag = GameFlag(0x1DC);
const SEED_BITS: u16 = 0x1DD;
/// How many bits the seed has.
const SEED_WIDTH: i32 = 4;
/// The flag of a broken pile is this plus its row.
const FIRST_PILE_BROKEN: u16 = 0x335;

/// The item rows with a special meaning: nothing, and the empty honeycomb of the pile.
const NO_ITEM: i32 = 0;
const HONEYCOMB_ITEM: i32 = 0x1F7;
/// The honeycomb's number and the mode it is spawned with.
const HONEYCOMB_NUMBER: u32 = 0x16;
const HONEYCOMB_MODE: u32 = 3;
/// The kinds a spawned item is, which need more done: a snail's yaw and a cactus' variant.
const YAWED_KIND: ActorId = ActorId(0x3DB);
const VARIANT_KIND: ActorId = ActorId(0x40D);
const SPAWNED_YAW: f32 = 20.0;

/// The states a pile is in: waiting for the drill, drilled.
const WAITING: u32 = 1;
const DRILLED: u32 = 2;
/// How much a drilled pile shakes.
const SHAKE: i32 = 11;
/// The animation a drilled pile starts.
const STRUCK_ANIMATION: AnimationIndex = AnimationIndex(2);

/// How far above and below the pile the ground is looked for.
const GROUND_SEARCH: f32 = 200.0;

/// The dust of a pile that bursts, in the packed form of the sound and the distances.
const DUST_SOUND: i32 = 0x5991_9413;
const DUST_DISTANCES: i32 = 0x04B0_00FA;
/// How many particles each of the two dust scripts creates.
const DUST_COUNTS: (i32, i32) = (6, 3);
const DUST_SCALE: f32 = 1.0;

/// A record of the overlay's `.bss` (`B_80800A10_chfantasydrillfield`, 8 bytes): which pile it is
/// for and the item row it hides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PileRecord {
    /// The pile's placement number, 0 once its item is taken.
    pub placement: i32,
    /// The item row the pile hides; -1 while none is assigned.
    pub item: i32,
}

/// Where a pile stands, as its rank among the piles tells (`D_808008D0_chfantasydrillfield`,
/// 0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PilePlace {
    /// The position.
    pub position: Vec3,
    /// The yaw.
    pub yaw: f32,
}

/// The piles' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirtPileData {
    /// `D_808008B0_chfantasydrillfield`: the actor id of the item each row hides; 0 for none.
    pub items: [i32; PILE_COUNT],
    /// `D_808008D0_chfantasydrillfield`: the places of the piles.
    pub places: [PilePlace; PILE_COUNT],
    /// `D_80800950_chfantasydrillfield` and `D_80800988_chfantasydrillfield`: the dust.
    pub dust: SkeletonDust,
}

/// The two particle scripts of the dust a skeleton's breaking leaves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkeletonDust {
    /// The script that creates six particles.
    pub large: ParticleScriptRef,
    /// The script that creates three.
    pub small: ParticleScriptRef,
}

/// The overlay's variables and ROM content: [`PileRecord`]s and [`DirtPileData`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirtPiles {
    /// The records, zero at the start.
    pub records: [PileRecord; PILE_COUNT],
    /// The ROM content.
    pub data: DirtPileData,
}

/// The pile's local state: the item row it hides (word 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirtPile {
    /// The item row.
    pub item_row: i32,
}

impl KindState for DirtPile {}

/// The pile's entry for the registry.
pub fn entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(595, 0x808009C4),
        info: info::<W>,
    }
}

/// The pile's descriptor: the hooks of this module.
#[doc(alias = "chfantasydrillfield_entrypoint_0")]
pub fn info<W: BillDrillServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The pile stands where its rank among the piles puts it.
///
/// # Panics
///
/// If there are more than eight piles.
#[doc(alias = "func_80800000_chfantasydrillfield")]
pub fn place<W: BillDrillServices>(world: &mut W, pile: ActorIndex) {
    let piles = actors_of_id(world.framework(), i32::from(DIRT_PILE.0), PILE_COUNT);
    let own = world.actors().get(pile).ids.placement();
    let rank = piles
        .iter()
        .filter(|other| world.actors().get(**other).ids.placement() < own)
        .count();
    let place = world.content().interactables.dirt_pile.data.places[rank];
    let this = world.actors_mut().get_mut(pile);
    this.position = place.position;
    this.rotation.y = place.yaw;
    world.sync_marker_rotation(pile);
}

/// Assigns the items to the piles: the placements are read from the map's props and exchanged,
/// and the seed of the save draws the rows.
#[doc(alias = "func_808000C4_chfantasydrillfield")]
pub fn shuffle<W: BillDrillServices>(world: &mut W) {
    let props = world.props_with_id(i32::from(DIRT_PILE.0), PILE_COUNT);
    let mut keys = [0_i32; PILE_COUNT];
    for (index, prop) in props.iter().enumerate() {
        keys[index] = world.framework().props.node(*prop).links.placement() as i32;
        world.content_mut().interactables.dirt_pile.records[index].item = -1;
    }
    let count = props.len();
    order_placements(&mut keys[..count]);
    for (index, key) in keys.iter().enumerate().take(count) {
        world.content_mut().interactables.dirt_pile.records[index].placement = *key;
    }
    let seed = if world.progress_flag(SEED_STORED) {
        let mut seed = 0_i32;
        for bit in 0..SEED_WIDTH {
            seed <<= 1;
            seed |= i32::from(world.progress_flag(GameFlag(SEED_BITS + bit as u16)));
        }
        seed
    } else {
        let seed = world.next_int_in(0, 1 << SEED_WIDTH);
        for bit in 0..SEED_WIDTH {
            let value = (seed >> (SEED_WIDTH - 1 - bit)) & 1 != 0;
            world.store_progress_flag(GameFlag(SEED_BITS + bit as u16), value);
        }
        world.set_progress_flag(SEED_STORED);
        seed
    };
    let kept = world.next_u32();
    world.set_primary_seed(seed as u32);
    let mut next = 0;
    while !all_assigned(world) {
        let row = world.next_int_in(0, PILE_COUNT as i32) as usize;
        let record = &mut world.content_mut().interactables.dirt_pile.records[row];
        if record.item == -1 {
            record.item = next;
            next += 1;
        }
    }
    world.set_primary_seed(kept);
}

/// The exchange pass of the shuffle: every placement is compared with all the others and
/// exchanged with a larger one when it is smaller than it, which leaves the placements in ascending order.
fn order_placements(keys: &mut [i32]) {
    for first in 0..keys.len() {
        for second in 0..keys.len() {
            if keys[first] < keys[second] {
                keys.swap(first, second);
            }
        }
    }
}

/// Whether every pile has an item.
#[doc(alias = "func_80800360_chfantasydrillfield")]
pub fn all_assigned<W: BillDrillServices>(world: &W) -> bool {
    world
        .content()
        .interactables
        .dirt_pile
        .records
        .iter()
        .all(|record| record.item != -1)
}

/// Takes the item row of the pile with a placement; when every pile has been taken the shuffle
/// flag is cleared. The answer is 0 for a placement none of the records has.
#[doc(alias = "func_808003C8_chfantasydrillfield")]
pub fn take_item<W: BillDrillServices>(world: &mut W, placement: i32) -> i32 {
    let records = &mut world.content_mut().interactables.dirt_pile.records;
    let mut result = 0;
    if let Some(record) = records
        .iter_mut()
        .find(|record| record.placement == placement)
    {
        result = record.item;
        record.placement = 0;
    }
    // The original tests a ninth record, past the overlay's `.bss`: not taken (DEVIATIONS row G).
    const NINTH_TAKEN: bool = false;
    let all_taken = records.iter().all(|record| record.placement == 0) && NINTH_TAKEN;
    if all_taken {
        world.clear_progress_flag(SHUFFLED);
    }
    result
}

/// The pile is placed, the items are shuffled once, and the pile takes its item.
#[doc(alias = "func_8080048C_chfantasydrillfield")]
pub fn first_update<W: BillDrillServices>(world: &mut W, pile: ActorIndex) {
    place(world, pile);
    if !world.progress_flag(SHUFFLED) {
        world.set_progress_flag(SHUFFLED);
        shuffle(world);
    }
    let placement = world.actors().get(pile).ids.placement() as i32;
    local_mut::<W, DirtPile>(world, pile).item_row = take_item(world, placement);
}

/// A pile that is waiting stops being active; a drilled one shakes, and breaks when the drill
/// leaves it.
#[doc(alias = "func_808004E8_chfantasydrillfield")]
pub fn update<W: BillDrillServices>(world: &mut W, pile: ActorIndex) {
    match world.actors().get(pile).territory.kind_state() {
        WAITING => world.actors_mut().get_mut(pile).set_active(false),
        DRILLED if world.shake_if_drilled(pile, SHAKE) => world.defer_message(pile, 1),
        _ => {}
    }
}

/// The pile's messages: a shot starts it, the end of the loop breaks it open, the skeleton's
/// explosion leaves dust, and its activation restores what the save says.
#[doc(alias = "func_8080054C_chfantasydrillfield")]
pub fn on_message<W: BillDrillServices>(
    world: &mut W,
    pile: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            if world.is_drilled_by(pile, MarkerId(argument as u8)) {
                world.actors_mut().get_mut(pile).set_active(true);
                world.start_animation(pile, STRUCK_ANIMATION);
            }
        }
        Message::AFTER_LOOP => break_open(world, pile, argument),
        Message::SKELETON_EXPLODED => {
            let position = world.actors().get(pile).position;
            let dust = world.content().interactables.dirt_pile.data.dust;
            skeleton_dust(world, &position, dust);
        }
        Message::ACTIVATED => activated(world, pile),
        _ => return 0,
    }
    1
}

/// The item the pile hides.
fn item_of<W: BillDrillServices>(world: &W, pile: ActorIndex) -> (i32, i32) {
    let row = local::<W, DirtPile>(world, pile).item_row;
    (
        row,
        world.content().interactables.dirt_pile.data.items[row as usize],
    )
}

/// The item is spawned on the ground under the pile; with an argument the pile bursts too.
///
/// # Panics
///
/// If the item cannot be spawned (the original reads through null).
fn break_open<W: BillDrillServices>(world: &mut W, pile: ActorIndex, argument: i32) {
    let position = world.actors().get(pile).position;
    let mut ground = Vec3::ZERO;
    copy(&mut ground, &position);
    let mut top = Vec3::ZERO;
    copy(&mut top, &position);
    top.y += GROUND_SEARCH;
    ground.y -= GROUND_SEARCH;
    let mut normal = Vec3::ZERO;
    world.map_segment_hit(&top, &mut ground, &mut normal, SurfaceFlags(0));
    let (row, item) = item_of(world, pile);
    let marker = world.actors().get(pile).marker;
    match item {
        NO_ITEM => world.mark_marker_for_deletion(marker.expect("the pile has a marker")),
        HONEYCOMB_ITEM => {
            let item = CollectibleRef {
                index: HONEYCOMB_NUMBER,
                category: CollectibleCategory::EMPTY_HONEYCOMBS,
            };
            let spawned = world
                .spawn_collectible_now(item, Some(&ground), HONEYCOMB_MODE, None)
                .expect("the honeycomb is spawned (the original reads through null)");
            world.actor_of_marker(spawned);
        }
        _ => {
            let spawned = spawn_at_point(world, ActorId(item as u16), &ground, 0)
                .expect("the item is spawned (the original reads through null)");
            let kind = world.actors().get(spawned).ids.actor_id();
            if kind == YAWED_KIND {
                world.actors_mut().get_mut(spawned).rotation.y = SPAWNED_YAW;
            } else if kind == VARIANT_KIND {
                world
                    .actors_mut()
                    .get_mut(spawned)
                    .behaviour
                    .set_placement_value(row as u32);
            }
        }
    }
    if argument != 0 {
        world.set_progress_flag(GameFlag(FIRST_PILE_BROKEN + row as u16));
        world.explode_skeleton_at(pile, &position);
        set_collidable(world, pile, false);
        clear_prop_flag(world, pile);
        world.mark_marker_for_deletion(marker.expect("the pile has a marker"));
    }
}

/// The pile is activated: if it was broken, it is gone or kept, as its item says; the flag of the
/// shuffle is cleared.
fn activated<W: BillDrillServices>(world: &mut W, pile: ActorIndex) {
    let (row, item) = item_of(world, pile);
    if world.progress_flag(GameFlag(FIRST_PILE_BROKEN + row as u16)) {
        world
            .actors_mut()
            .get_mut(pile)
            .lifecycle
            .set_visible(false);
        set_collidable(world, pile, false);
        clear_prop_flag(world, pile);
        let marker = world.actors().get(pile).marker;
        match item {
            NO_ITEM => world.mark_marker_for_deletion(marker.expect("the pile has a marker")),
            HONEYCOMB_ITEM => {
                let honeycomb = CollectibleRef {
                    index: HONEYCOMB_NUMBER,
                    category: CollectibleCategory::EMPTY_HONEYCOMBS,
                };
                if world.collected_state(honeycomb) != 0 {
                    world.mark_marker_for_deletion(marker.expect("the pile has a marker"));
                } else {
                    world.defer_message(pile, 0);
                }
            }
            _ => {
                let position = world.actors().get(pile).position;
                let radius = world.scaled_model_radius(pile);
                let found = actors_of_id_within(
                    world.framework(),
                    item,
                    1,
                    &position,
                    radius,
                    bt_core::math::vec3::distance_squared,
                );
                if found.is_empty() {
                    world.defer_message(pile, 0);
                }
            }
        }
    }
    world.clear_progress_flag(SHUFFLED);
}

/// The dust of a skeleton's breaking: a sound at its position and two bursts of particles.
pub fn skeleton_dust<W: BillDrillServices>(world: &mut W, position: &Vec3, dust: SkeletonDust) {
    world.play_packed_positional_sound(DUST_SOUND, position, DUST_DISTANCES);
    world.create_from_script(
        position,
        Some(position),
        DUST_SCALE,
        DUST_COUNTS.0,
        dust.large,
    );
    world.create_from_script(
        position,
        Some(position),
        DUST_SCALE,
        DUST_COUNTS.1,
        dust.small,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exchange pass leaves the placements in ascending order, whatever they were.
    #[test]
    fn placements_end_in_ascending_order() {
        let mut keys = [3, 9, 1, 9, 0, 7];
        order_placements(&mut keys);
        assert_eq!(keys, [0, 1, 3, 7, 9, 9]);
        let mut none: [i32; 0] = [];
        order_placements(&mut none);
    }
}
