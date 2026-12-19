//! Tests of the map set-up over a recording world (the oracle's cases cover the same ground against the original; these
//! name the rules and the paths a case seldom meets).

use super::map_setup::*;
use super::registry::spawn_deferred;
use super::{
    CollectibleCategory, CollectibleRef, CollectibleServices, Collectibles, CollectiblesState,
    ItemKey, MovableJiggy,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::kind::{ActorId, SpawnArgument};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::props::{NodeKind, NodeParameter, NodeProp, NodePropRef, NodeShape};
use crate::subsystems::progress::GameFlag;
use crate::subsystems::ui::HudItem;
use crate::world::manager::{LevelId, MapId};
use crate::world::spatial::CubeRef;
use bt_core::math::color::IntRgb;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};
use bt_render::lighting::light_list::LightId;
use std::collections::BTreeSet;

/// The flag bases of the world: `0x100 * (category + 1)` collected, `0x1000 * (category + 1)` spawned.
fn flag_bases() -> Collectibles {
    let mut state = Collectibles::default();
    for category in 0..9 {
        state.data.collected_flags[category] = 0x100 * (category as i32 + 1);
        state.data.spawned_flags[category] = 0x1000 * (category as i32 + 1);
    }
    state
}

/// A world that answers from a few fields and logs the calls that change something.
struct World {
    state: Collectibles,
    flags: BTreeSet<u16>,
    map: u16,
    map_reads: usize,
    level: LevelId,
    cutscene: bool,
    reflection: u32,
    events: Vec<String>,
    spawned_actors: usize,
    spawn_fails: bool,
    props: Vec<(NodePropRef, NodeProp)>,
    rng: Rng,
}

impl World {
    fn new() -> World {
        World {
            state: flag_bases(),
            flags: BTreeSet::new(),
            map: 0,
            map_reads: 0,
            level: LevelId(0),
            cutscene: false,
            reflection: 0x01C0_03FE,
            events: Vec::new(),
            spawned_actors: 0,
            spawn_fails: false,
            props: Vec::new(),
            rng: Rng::default(),
        }
    }

    fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }

    fn log(&mut self, event: String) {
        self.events.push(event);
    }

    /// Gives the jiggies from `first` a spawned flag each (jiggy `n` has the byte `n`), as the world the kept jiggies
    /// need.
    fn with_flagged_jiggies(mut self, first: u32) -> World {
        for jiggy in first..first + 10 {
            self.state.data.jiggies[jiggy as usize - 1].spawn_flag = jiggy as u8;
        }
        self.state.first_jiggy = Some(first);
        self
    }
}

impl CollectiblesState for World {
    fn collectibles(&self) -> &Collectibles {
        &self.state
    }

    fn collectibles_mut(&mut self) -> &mut Collectibles {
        &mut self.state
    }
}

impl CollectibleServices for World {
    fn current_map(&mut self) -> MapId {
        self.map_reads += 1;
        MapId(self.map)
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.flags.contains(&flag.0)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log(format!("set {:#x}", flag.0));
        self.flags.insert(flag.0);
    }
    fn clear_progress_flag(&mut self, flag: GameFlag) {
        self.log(format!("clear {:#x}", flag.0));
        self.flags.remove(&flag.0);
    }
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool {
        self.log(format!("replace {:#x} {on}", flag.0));
        let old = self.flags.contains(&flag.0);
        if on {
            self.flags.insert(flag.0);
        }
        old
    }
    fn progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
        0
    }
    fn set_progress_counter(&mut self, _: GameFlag, _: i32, _: i32) {}
    fn saved_flag(&mut self, _: &[u8], _: GameFlag) -> Option<bool> {
        unreachable!("the map set-up reads no save")
    }
    fn ending_cutscene_runs(&mut self) -> bool {
        false
    }
    fn in_replay_mode(&mut self) -> bool {
        false
    }
    fn rng(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn set_counter(&mut self, _: HudItem, _: i32, _: i32) -> bool {
        unreachable!("the map set-up counts nothing")
    }
    fn broadcast_message(&mut self, _: Message, _: i32) {
        unreachable!("the map set-up broadcasts nothing")
    }
    fn send_to_marker(&mut self, _: MarkerId, _: Message, _: i32) -> i32 {
        unreachable!("the map set-up sends to no marker")
    }
    fn send_to_actor(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32 {
        self.log(format!("to actor {} {:#x} {argument}", actor.0, message.0));
        0
    }
    fn start_track(&mut self, _: i32) {
        unreachable!("the map set-up plays no music")
    }
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool) {
        self.log(format!("radius {} {everywhere}", actor.0));
    }
    fn spawn_bounce_as(&mut self, _: usize, _: &Vec3, _: ActorId) -> Option<ActorIndex> {
        unreachable!("the map set-up spawns no bounce")
    }
    fn spawn_at_point(&mut self, _: ActorId, _: &Vec3) -> Option<ActorIndex> {
        unreachable!("the map set-up spawns no point")
    }
    fn actor_marker(&mut self, actor: ActorIndex) -> Option<MarkerId> {
        Some(MarkerId(actor.0 as u8 + 40))
    }
    fn set_reply_pointer(&mut self, _: Option<MarkerId>) {
        unreachable!("the map set-up replies to no one")
    }
    fn marker_has_actor(&mut self, _: MarkerId) -> bool {
        unreachable!("the map set-up has no parent")
    }
    fn mark_marker_for_deletion(&mut self, _: MarkerId) {
        unreachable!("the map set-up deletes no actor")
    }
    fn actor_of_marker(&mut self, _: MarkerId) -> ActorIndex {
        unreachable!("the map set-up does not look an actor up")
    }
    fn actor_position(&mut self, _: ActorIndex) -> Vec3 {
        unreachable!("the map set-up reads no actor's position")
    }
    fn set_actor_position(&mut self, _: ActorIndex, _: &Vec3) {
        unreachable!("the map set-up moves no actor")
    }
    fn sync_marker_rotation(&mut self, _: ActorIndex) {
        unreachable!("the map set-up moves no actor")
    }
    fn defer_call(&mut self, _: DeferredHook<Self>, _: &[u32]) {
        let _: DeferredHook<Self> = spawn_deferred::<Self>;
        unreachable!("the map set-up defers nothing")
    }
    fn nest_value(&mut self, _: i32) -> i32 {
        unreachable!("the map set-up counts no notes")
    }
    fn set_light_radii(&mut self, _: LightId, _: [f32; 2]) {
        unreachable!("the map set-up lights nothing")
    }
    fn set_light_colour(&mut self, _: LightId, _: &IntRgb) {
        unreachable!("the map set-up lights nothing")
    }
    fn set_light_flags(&mut self, _: LightId, _: i32) {
        unreachable!("the map set-up lights nothing")
    }
}

impl MapSetupServices for World {
    fn current_level(&self) -> LevelId {
        self.level
    }
    fn in_cutscene(&mut self) -> bool {
        self.log("cutscene?".into());
        self.cutscene
    }
    fn award_jinjo_family_jiggies(&mut self) {
        self.log("award".into());
    }
    fn spawn_actor_with_argument(
        &mut self,
        actor_id: ActorId,
        position: &IntVec3,
        yaw: i32,
        argument: SpawnArgument,
    ) -> Option<ActorIndex> {
        self.log(format!(
            "spawn {:#x} {} {} {} yaw {yaw} argument {}",
            actor_id.0, position.x, position.y, position.z, argument.0
        ));
        if self.spawn_fails {
            return None;
        }
        self.spawned_actors += 1;
        Some(ActorIndex(self.spawned_actors))
    }
    fn reflection_value(&mut self) -> u32 {
        self.reflection
    }
    fn make_uncollidable(&mut self, actor: ActorIndex) {
        self.log(format!("uncollidable {}", actor.0));
    }
    fn set_placement_value(&mut self, actor: ActorIndex, value: u32) {
        self.log(format!("placement {} {value}", actor.0));
    }
    fn cube_props_with_placements(&mut self, _: CubeRef) -> Vec<(NodePropRef, NodeProp)> {
        self.props.clone()
    }
}

// --- the level's first jiggy ---

#[test]
fn the_first_jiggy_of_the_fixed_level_is_the_ninety_first() {
    let mut world = World::new();
    world.level = LevelId(0x13);
    assert_eq!(world_first_jiggy(&world), Some(0x5B));
}

#[test]
fn the_first_jiggy_is_the_first_whose_world_is_the_level() {
    let mut world = World::new();
    world.level = LevelId(7);
    for number in [3, 4, 90] {
        world.state.data.jiggies[number - 1].world = 7;
    }
    world.state.data.jiggies[1].world = 8;
    assert_eq!(world_first_jiggy(&world), Some(3));
    // The last jiggy is looked at too.
    world.state.data.jiggies[2].world = 0;
    world.state.data.jiggies[3].world = 0;
    assert_eq!(world_first_jiggy(&world), Some(90));
    world.state.data.jiggies[89].world = 0;
    assert_eq!(world_first_jiggy(&world), None);
}

// --- clearing the flags ---

#[test]
fn a_category_clears_its_collected_then_its_spawned_flag_of_every_item_but_the_last() {
    let mut world = World::new();
    world.state.data.glowbos[0].spawn_flag = 1;
    world.state.data.glowbos[1].spawn_flag = 0;
    world.state.data.glowbos[15].spawn_flag = 9;
    clear_category_flags(&mut world, CollectibleCategory::GLOWBOS);
    let events = world.take();
    // Glowbos 1 to 16 (the 17th stays): collected 0x400 + n - 1; the spawned flag of the first and the sixteenth.
    assert_eq!(events.len(), 16 + 2);
    assert_eq!(&events[..3], ["clear 0x400", "clear 0x4000", "clear 0x401"]);
    assert_eq!(events[events.len() - 2..], ["clear 0x40f", "clear 0x4008"]);
    assert!(!events.contains(&"clear 0x410".to_string()));
}

#[test]
fn an_item_without_flags_is_skipped_and_a_category_past_the_nine_has_no_items() {
    let mut world = World::new();
    world.state.data.collected_flags[1] = 0;
    // The jiggies' first item has the flag 0: none. Its spawned flag byte is 0 too.
    clear_category_flags(&mut world, CollectibleCategory::JIGGIES);
    let events = world.take();
    assert_eq!(events.len(), 88);
    assert_eq!(events[0], "clear 0x1");
    clear_category_flags(&mut world, CollectibleCategory(9));
    clear_category_flags(&mut world, CollectibleCategory(40));
    assert!(world.take().is_empty());
}

#[test]
fn the_jade_statues_and_the_notes_have_no_spawned_flag() {
    let mut world = World::new();
    clear_category_flags(&mut world, CollectibleCategory::JADE_STATUES);
    assert_eq!(world.take().len(), 24);
    clear_category_flags(&mut world, CollectibleCategory::NOTES);
    assert_eq!(world.take().len(), 152);
}

#[test]
fn a_new_game_clears_the_nine_categories_in_order() {
    let mut world = World::new();
    clear_all_collectible_flags(&mut world);
    let events = world.take();
    // One collected flag per item but the last: 44 + 89 + 24 + 16 + 24 + 24 + 152 + 29 + 3.
    assert_eq!(events.len(), 405);
    assert_eq!(events[0], "clear 0x100");
    assert_eq!(events[44], "clear 0x200");
    assert_eq!(events[44 + 89], "clear 0x300");
    assert_eq!(events[404], "clear 0x902");
}

// --- the map's start ---

#[test]
fn a_map_without_movable_jiggies_only_forgets_the_first_one() {
    let mut world = World::new().with_flagged_jiggies(3);
    world.level = LevelId(5);
    register_map_collectibles(&mut world);
    assert_eq!(world.state.first_jiggy, None);
    assert!(world.take().is_empty());
}

#[test]
fn a_map_with_movable_jiggies_shuffles_empties_the_slots_and_awards_outside_a_cutscene() {
    let mut world = World::new();
    world.level = LevelId(6);
    world.state.data.jiggies[4].world = 6;
    world.state.movable_jiggies = [MovableJiggy {
        position: Vec3::new(1.0, 2.0, 3.0),
        marker: Some(MarkerId(9)),
        map: 0x77,
    }; 10];
    register_map_collectibles(&mut world);
    assert_eq!(world.state.first_jiggy, Some(5));
    assert_eq!(world.state.movable_jiggies, [MovableJiggy::default(); 10]);
    // The shuffle runs first (it takes the game's flag and sets the one it marks the shuffle with), the cutscene is
    // asked, the fix-up ends.
    assert_eq!(
        world.take(),
        ["replace 0x6a0 true", "set 0x379", "cutscene?", "award"]
    );
}

#[test]
fn a_cutscene_does_not_award_the_families_jiggies() {
    let mut world = World::new();
    world.level = LevelId(0x13);
    world.cutscene = true;
    world.flags.insert(0x6A0);
    register_map_collectibles(&mut world);
    assert_eq!(world.state.first_jiggy, Some(0x5B));
    assert_eq!(world.take(), ["replace 0x6a0 true", "cutscene?"]);
}

// --- the map's end ---
#[test]
#[should_panic(expected = "4294967295")]
fn a_negative_halfword_of_the_reward_table_widens_with_its_sign() {
    // The original compares the table's halfwords as sign-extended ints: -1 is 0xFFFF_FFFF, past every table.
    let mut world = World::new();
    world.state.first_jiggy = Some(1);
    world.state.data.map_setup.virtual_rewards[0] = ItemKey {
        index: -1,
        category: 2,
    };
    free_map_collectibles(&mut world);
}

fn virtual_pairs(world: &mut World) {
    for (row, key) in world
        .state
        .data
        .map_setup
        .virtual_rewards
        .iter_mut()
        .enumerate()
    {
        *key = ItemKey {
            index: row as i16 + 1,
            category: 2,
        };
    }
    // Spawned flags 0x3000 + n - 1 for the honeycombs 1 to 11.
    for row in 0..11 {
        world.state.data.honeycombs[row].spawn_flag = row as u8 + 1;
    }
}

#[test]
fn the_virtual_rewards_that_were_spawned_and_not_collected_are_unspawned() {
    let mut world = World::new();
    world.state.first_jiggy = Some(1);
    virtual_pairs(&mut world);
    // Honeycomb 1: spawned (flag 0x3000 set), not collected: cleared. 2: collected too: kept. 3: not spawned: kept.
    world.flags.extend([0x3000, 0x3001, 0x301]);
    free_map_collectibles(&mut world);
    assert_eq!(world.take(), ["clear 0x3000"]);
    // An item without a collected flag (-1) is not touched either: honeycomb 1 keeps its spawned flag, honeycomb 2
    // (whose collected flag is now 1, not set) loses it.
    world.flags.insert(0x3000);
    world.state.data.collected_flags[2] = 0;
    free_map_collectibles(&mut world);
    assert_eq!(world.take(), ["clear 0x3001"]);
}

#[test]
fn every_one_of_the_eleven_virtual_rewards_is_looked_at() {
    let mut world = World::new();
    world.state.first_jiggy = Some(1);
    virtual_pairs(&mut world);
    world.flags.extend((0x3000..0x300B).map(|flag| flag as u16));
    free_map_collectibles(&mut world);
    assert_eq!(world.take().len(), 11);
}

#[test]
fn a_world_without_movable_jiggies_frees_nothing() {
    let mut world = World::new();
    virtual_pairs(&mut world);
    world.flags.insert(0x3000);
    free_map_collectibles(&mut world);
    assert!(world.take().is_empty());
}

#[test]
fn a_virtual_reward_is_any_of_the_eleven_pairs() {
    let mut data = MapSetupData::default();
    for (row, key) in data.virtual_rewards.iter_mut().enumerate() {
        *key = ItemKey {
            index: 10 + row as i16,
            category: row as i16,
        };
    }
    for row in 0..11_u32 {
        let reward = CollectibleRef::new(10 + row, CollectibleCategory(row));
        assert!(data.is_virtual_reward(reward), "pair {row}");
        // Neither half alone is enough.
        assert!(!data.is_virtual_reward(CollectibleRef::new(11 + row, reward.category)));
        assert!(
            !data.is_virtual_reward(CollectibleRef::new(10 + row, CollectibleCategory(row + 1)))
        );
    }
    assert!(
        !MapSetupData::default().is_virtual_reward(CollectibleRef::new(5, CollectibleCategory(5)))
    );
}

// --- keeping the movable jiggies across a map change ---

/// What a store writes: the count, a halfword of padding and the records (slot and position), big-endian.
fn stored_bytes(count: i16, records: &[[i16; 4]]) -> Vec<u8> {
    let header = [count, 0];
    header
        .iter()
        .chain(records.iter().flatten())
        .flat_map(|half| half.to_be_bytes())
        .collect()
}

/// A world of the jiggies 11 to 20 where 11, 13 and 20 are kept: spawned by their flag, not collected, on map 5.
fn keeping_world() -> World {
    let mut world = World::new().with_flagged_jiggies(11);
    world.map = 5;
    for number in [11, 13, 20] {
        world.flags.insert(0x2000 + number as u16 - 1);
        world.state.movable_jiggies[number as usize - 11].map = 5;
        world.state.movable_jiggies[number as usize - 11].position =
            Vec3::new(number as f32 + 0.75, -2.5, 300.0);
    }
    world
}

#[test]
fn the_kept_jiggies_are_stored_as_a_count_and_records_of_a_slot_and_a_position() {
    let mut world = keeping_world();
    let mut data = vec![0xAA];
    store_map_collectibles(&mut world, &mut data);
    #[rustfmt::skip]
    assert_eq!(
        data,
        [
            0xAA,
            0, 3, 0, 0,
            0, 0, 0, 11, 0xFF, 0xFE, 0x01, 0x2C,
            0, 2, 0, 13, 0xFF, 0xFE, 0x01, 0x2C,
            0, 9, 0, 20, 0xFF, 0xFE, 0x01, 0x2C,
        ]
    );
}

#[test]
fn a_jiggy_is_kept_only_if_every_condition_holds() {
    type Change = fn(&mut World);
    let reasons: [(&str, Change); 6] = [
        ("collected", |world| {
            world.flags.insert(0x200 + 10);
        }),
        ("no flag of its own", |world| {
            world.state.data.jiggies[10].spawn_flag = 0;
        }),
        ("another map", |world| {
            world.state.movable_jiggies[0].map = 6;
        }),
        ("a virtual reward", |world| {
            world.state.data.map_setup.virtual_rewards[4] = ItemKey {
                index: 11,
                category: 1,
            };
        }),
        ("flag not set", |world| {
            world.flags.remove(&0x200A);
        }),
        ("no collected flag at all", |world| {
            // The flag of jiggy 11 is the base plus 10: none.
            world.state.data.collected_flags[1] = -10;
        }),
    ];
    for (reason, change) in reasons {
        let mut world = keeping_world();
        change(&mut world);
        let mut data = Vec::new();
        store_map_collectibles(&mut world, &mut data);
        assert_eq!(data[..2], [0, 2], "{reason}: jiggy 11 is not kept");
        assert_eq!(data.len(), 4 + 2 * 8, "{reason}");
    }
}

#[test]
fn a_map_that_keeps_no_jiggies_stores_an_empty_header() {
    let mut world = keeping_world();
    world.map = 6;
    let mut data = Vec::new();
    store_map_collectibles(&mut world, &mut data);
    assert_eq!(data, [0, 0, 0, 0]);
}

#[test]
fn the_test_of_a_jiggy_runs_in_the_counting_pass_and_again_in_the_writing_pass() {
    let mut world = keeping_world();
    let mut data = Vec::new();
    store_map_collectibles(&mut world, &mut data);
    // The map is read for each of the ten jiggies (all spawned by a flag of their own, none collected), in each pass.
    assert_eq!(world.map_reads, 20);
}

#[test]
fn no_world_and_the_fixed_level_store_and_restore_nothing() {
    let mut data = Vec::new();
    let mut world = keeping_world();
    world.state.first_jiggy = None;
    store_map_collectibles(&mut world, &mut data);
    assert!(data.is_empty());
    assert_eq!(restore_map_collectibles(&mut world, &[0, 1, 0, 0]), 0);
    world.state.first_jiggy = Some(0x5B);
    store_map_collectibles(&mut world, &mut data);
    assert!(data.is_empty());
    assert_eq!(restore_map_collectibles(&mut world, &[0, 1, 0, 0]), 0);
    assert!(world.take().is_empty());
}

#[test]
fn what_a_map_stored_is_spawned_again_where_the_jiggy_is_still_to_be_taken() {
    let mut stored = keeping_world();
    let mut data = Vec::new();
    store_map_collectibles(&mut stored, &mut data);
    let mut world = World::new().with_flagged_jiggies(11);
    world.map = 7;
    // Jiggies 11 and 13 are spawned and 20 is not; 13 has been collected meanwhile.
    world.flags.extend([0x200A, 0x200C, 0x20C]);
    assert_eq!(restore_map_collectibles(&mut world, &data), data.len());
    // Only jiggy 11 comes back, at the whole position that was stored; it is entered in its slot and announced.
    assert_eq!(
        world.take(),
        [
            "spawn 0x21f 11 -2 300 yaw 0 argument 0",
            "to actor 1 0x13 11"
        ]
    );
    let slot = world.state.movable_jiggies[0];
    assert_eq!((slot.marker, slot.map), (Some(MarkerId(41)), 7));
    assert_eq!(world.state.movable_jiggies[2], MovableJiggy::default());
}

#[test]
fn a_store_and_restore_of_none_one_and_ten_jiggies_round_trips() {
    for kept in [0_u32, 1, 10] {
        let mut stored = World::new().with_flagged_jiggies(21);
        stored.map = 3;
        for number in 21..21 + kept {
            stored.flags.insert(0x2000 + number as u16 - 1);
            stored.state.movable_jiggies[number as usize - 21].map = 3;
        }
        let mut data = vec![];
        store_map_collectibles(&mut stored, &mut data);
        assert_eq!(data.len(), 4 + 8 * kept as usize, "{kept} kept");
        let mut world = World::new().with_flagged_jiggies(21);
        world.flags.extend(stored.flags.iter().copied());
        assert_eq!(restore_map_collectibles(&mut world, &data), data.len());
        let spawns = world
            .take()
            .iter()
            .filter(|event| event.starts_with("spawn"))
            .count();
        assert_eq!(spawns, kept as usize);
    }
}

#[test]
fn restoring_reads_a_count_of_zero_and_a_negative_one_as_a_header_only() {
    let mut world = World::new().with_flagged_jiggies(11);
    assert_eq!(
        restore_map_collectibles(&mut world, &[0, 0, 0xAA, 0xAA, 1, 2, 3]),
        4
    );
    assert_eq!(
        restore_map_collectibles(&mut world, &[0xFF, 0xFF, 0, 0, 1, 2, 3]),
        4
    );
    assert!(world.take().is_empty());
}

#[test]
#[should_panic(expected = "shorter than their count")]
fn restoring_from_too_few_bytes_panics() {
    let mut world = World::new().with_flagged_jiggies(11);
    world.flags.insert(0x200A); // jiggy 11 is spawned, so the record's position is read
    restore_map_collectibles(&mut world, &[0, 1, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn a_restore_without_a_first_jiggy_counts_from_minus_one() {
    // The entry points guard against it; called directly, the original adds the stored number to its -1.
    let mut world = World::new();
    world.state.data.jiggies[1].spawn_flag = 2;
    world.flags.insert(0x2001); // jiggy 2 is spawned
    let stored = stored_bytes(1, &[[3, 0, 0, 0]]);
    assert_eq!(restore_movable_jiggies(&mut world, &stored), 12);
    assert_eq!(
        world.take(),
        ["spawn 0x21f 0 0 0 yaw 0 argument 0", "to actor 1 0x13 2"]
    );
}

// --- spawning a jiggy ---

#[test]
fn a_movable_jiggy_is_spawned_entered_in_its_slot_and_announced() {
    let mut world = World::new().with_flagged_jiggies(11);
    world.map = 9;
    spawn_movable_jiggy(&mut world, 12, ShortVec3::new(-5, 6, 700));
    assert_eq!(
        world.take(),
        [
            "spawn 0x21f -5 6 700 yaw 0 argument 0",
            "to actor 1 0x13 12"
        ]
    );
    let slot = world.state.movable_jiggies[1];
    assert_eq!((slot.marker, slot.map), (Some(MarkerId(41)), 9));
    // The other slots are as they were.
    assert_eq!(world.state.movable_jiggies[0], MovableJiggy::default());
}

#[test]
fn a_jiggy_that_stays_active_everywhere_is_told_so_before_the_tamper_check() {
    let mut world = World::new().with_flagged_jiggies(11);
    world.state.data.always_active[0] = ItemKey {
        index: 12,
        category: 1,
    };
    spawn_movable_jiggy(&mut world, 12, ShortVec3::default());
    assert_eq!(
        world.take(),
        [
            "spawn 0x21f 0 0 0 yaw 0 argument 0",
            "to actor 1 0x13 12",
            "radius 1 true"
        ]
    );
}

#[test]
fn a_tampered_game_makes_the_jiggy_untouchable_and_a_clean_one_does_not() {
    for (reflection, untouchable) in [
        (0x01C0_03FE, false),
        (0xFE, false),
        (0xFF, true),
        (0x01C0_03FF, true),
        (0x0001_FE00, true),
    ] {
        let mut world = World::new().with_flagged_jiggies(11);
        world.reflection = reflection;
        spawn_movable_jiggy(&mut world, 12, ShortVec3::default());
        let events = world.take();
        assert_eq!(
            events.last().map(String::as_str) == Some("uncollidable 1"),
            untouchable,
            "{reflection:#x}"
        );
    }
}

#[test]
#[should_panic(expected = "the spawn made no actor")]
fn a_jiggy_whose_spawn_made_no_actor_panics() {
    let mut world = World::new().with_flagged_jiggies(11);
    world.spawn_fails = true;
    spawn_movable_jiggy(&mut world, 12, ShortVec3::default());
}

// --- a jiggy prop ---

#[test]
fn a_jiggy_prop_spawns_the_jiggy_that_is_spawned_not_collected_and_without_an_actor() {
    let mut world = World::new().with_flagged_jiggies(11);
    world.flags.insert(0x2000 + 11); // jiggy 12 is spawned
    set_up_jiggy_prop(&mut world, 12, ShortVec3::new(1, 2, 3));
    assert_eq!(world.take()[0], "spawn 0x21f 1 2 3 yaw 0 argument 0");
    assert_eq!(world.state.movable_jiggies[1].position, Vec3::ZERO);
}

#[test]
fn any_other_jiggy_prop_stores_its_position_in_the_slot() {
    type Change = fn(&mut World);
    let cases: [(&str, Change); 3] = [
        ("not spawned", |_| {}),
        ("collected", |world| {
            world.flags.extend([0x200B, 0x20B]);
        }),
        ("has an actor", |world| {
            world.flags.insert(0x200B);
            world.state.movable_jiggies[1].marker = Some(MarkerId(3));
        }),
    ];
    for (reason, change) in cases {
        let mut world = World::new().with_flagged_jiggies(11);
        change(&mut world);
        set_up_jiggy_prop(&mut world, 12, ShortVec3::new(-1, 2, 3));
        assert!(world.take().is_empty(), "{reason}");
        assert_eq!(
            world.state.movable_jiggies[1].position,
            Vec3::new(-1.0, 2.0, 3.0),
            "{reason}"
        );
    }
}

// --- the other collectible props ---

fn collectible_world() -> World {
    let mut world = World::new();
    world.state.data.map_setup.category_actors =
        [0x1F4, 0x21F, 0x220, 0x21B, 0x136, 0, 0, 0x4E5, 0x3C6, 0].map(ActorId);
    world.state.data.glowbos[1].spawn_flag = 1;
    world
}

#[test]
fn a_collectible_prop_spawns_its_categorys_actor_with_the_number_as_yaw_and_the_placement_as_argument()
 {
    let mut world = collectible_world();
    world.flags.insert(0x4000);
    let glowbo = CollectibleRef::new(2, CollectibleCategory::GLOWBOS);
    let got = spawn_prop_collectible(&mut world, glowbo, ShortVec3::new(7, -8, 9), NodePropRef(4));
    assert_eq!(got, Some(ActorIndex(1)));
    assert_eq!(world.take(), ["spawn 0x21b 7 -8 9 yaw 2 argument 5"]);
}

#[test]
fn a_collectible_prop_of_an_item_not_to_be_spawned_makes_nothing() {
    let glowbo = CollectibleRef::new(2, CollectibleCategory::GLOWBOS);
    let mut world = collectible_world();
    // Not spawned.
    assert_eq!(
        spawn_prop_collectible(&mut world, glowbo, ShortVec3::default(), NodePropRef(0)),
        None
    );
    // Spawned and collected.
    world.flags.extend([0x4000, 0x401]);
    assert_eq!(
        spawn_prop_collectible(&mut world, glowbo, ShortVec3::default(), NodePropRef(0)),
        None
    );
    assert!(world.take().is_empty());
}

#[test]
fn a_collectible_prop_is_made_untouchable_in_a_tampered_game_and_none_without_actor_is_fine_in_a_clean_one()
 {
    let glowbo = CollectibleRef::new(2, CollectibleCategory::GLOWBOS);
    let mut world = collectible_world();
    world.flags.insert(0x4000);
    world.reflection = 0;
    spawn_prop_collectible(&mut world, glowbo, ShortVec3::default(), NodePropRef(0));
    assert_eq!(world.take().last().unwrap(), "uncollidable 1");
    world.reflection = 0xFE;
    world.spawn_fails = true;
    assert_eq!(
        spawn_prop_collectible(&mut world, glowbo, ShortVec3::default(), NodePropRef(0)),
        None
    );
}

#[test]
#[should_panic(expected = "the spawn made no actor")]
fn a_tampered_game_with_no_actor_panics() {
    let mut world = collectible_world();
    world.flags.insert(0x4000);
    world.reflection = 0;
    world.spawn_fails = true;
    spawn_prop_collectible(
        &mut world,
        CollectibleRef::new(2, CollectibleCategory::GLOWBOS),
        ShortVec3::default(),
        NodePropRef(0),
    );
}

#[test]
#[should_panic(expected = "category 12 has no actor entry")]
fn a_category_past_the_actor_table_panics() {
    let world = collectible_world();
    world
        .state
        .data
        .map_setup
        .category_actor(CollectibleCategory(12));
}

#[test]
fn the_category_actors_are_the_tables_entries() {
    let world = collectible_world();
    let data = &world.state.data.map_setup;
    assert_eq!(
        data.category_actor(CollectibleCategory::DOUBLOONS),
        ActorId(0x4E5)
    );
    assert_eq!(data.category_actor(CollectibleCategory(9)), ActorId(0));
}

// --- a cube's props ---

/// A prop of the actor-placing kind: its actor id, the number in its parameter, its radius and its position.
fn prop(id: u16, number: u32, radius: u32, position: ShortVec3) -> NodeProp {
    let mut shape = NodeShape::default();
    shape.set_radius(radius);
    shape.set_kind(NodeKind::ACTOR);
    NodeProp {
        position,
        shape,
        id,
        parameter: NodeParameter(number << 23),
        ..NodeProp::default()
    }
}

/// A world of the level 4 with movable jiggies, in which every collectible of every kind of prop is spawned.
fn cube_world() -> World {
    let mut world = collectible_world().with_flagged_jiggies(11);
    world.level = LevelId(4);
    world.state.data.jinjos[2].spawn_flag = 1;
    world.state.data.jinjos[2].world = 4;
    world.state.data.jiggies[11].world = 4;
    world.state.data.jiggies[12].world = 4;
    world.state.data.honeycombs[2].spawn_flag = 1;
    world.state.data.honeycombs[2].world = 4;
    world.state.data.glowbos[2].spawn_flag = 1;
    world.state.data.glowbos[2].world = 4;
    world.state.data.cheato_pages[2].spawn_flag = 1;
    world.state.data.cheato_pages[2].world = 4;
    world.state.data.doubloons[2] = 1;
    world.state.data.big_top_tickets[2] = 1;
    // The spawned flags: each category's base plus the table's byte less 1 (the jiggy's byte is its number).
    world
        .flags
        .extend([0x1000, 0x200B, 0x3000, 0x4000, 0x5000, 0x8000, 0x9000]);
    world
}

#[test]
fn each_kind_of_collectible_prop_spawns_its_category() {
    let kinds = [
        (0x1F5, "0x1f4", 3, 0),
        (0x1F7, "0x220", 3, 2),
        (0x201, "0x136", 3, 4),
        (0x29D, "0x4e5", 3, 7),
        (0x4E6, "0x3c6", 3, 8),
    ];
    for (prop_id, actor, number, category) in kinds {
        let mut world = cube_world();
        world.props = vec![(
            NodePropRef(6),
            prop(prop_id, number, 0, ShortVec3::new(1, 2, 3)),
        )];
        set_up_cube_collectibles(&mut world, CubeRef(0));
        assert_eq!(
            world.take(),
            [
                format!("spawn {actor} 1 2 3 yaw {number} argument 7"),
                format!("to actor 1 0x13 {number}")
            ],
            "category {category}"
        );
    }
}

#[test]
fn a_glowbo_prop_also_gets_its_radius_as_the_placement_value_before_it_is_announced() {
    let mut world = cube_world();
    world.props = vec![(
        NodePropRef(0),
        prop(0x1F8, 3, 0x155, ShortVec3::new(4, 5, 6)),
    )];
    set_up_cube_collectibles(&mut world, CubeRef(0));
    assert_eq!(
        world.take(),
        [
            "spawn 0x21b 4 5 6 yaw 3 argument 1",
            "placement 1 341",
            "to actor 1 0x13 3"
        ]
    );
}

#[test]
fn a_jiggy_prop_goes_through_the_jiggy_set_up_and_is_not_announced() {
    let mut world = cube_world();
    world.props = vec![(NodePropRef(0), prop(0x1F6, 12, 0, ShortVec3::new(4, 5, 6)))];
    set_up_cube_collectibles(&mut world, CubeRef(0));
    // The jiggy is spawned by the jiggy's own path (a yaw of 0 and no argument), and announced by it.
    assert_eq!(
        world.take(),
        ["spawn 0x21f 4 5 6 yaw 0 argument 0", "to actor 1 0x13 12"]
    );
    world.props = vec![(NodePropRef(0), prop(0x1F6, 13, 0, ShortVec3::new(4, 5, 6)))];
    set_up_cube_collectibles(&mut world, CubeRef(0));
    // Jiggy 13 is not spawned: its slot only learns the position.
    assert!(world.take().is_empty());
    assert_eq!(
        world.state.movable_jiggies[2].position,
        Vec3::new(4.0, 5.0, 6.0)
    );
}

#[test]
fn props_that_are_no_collectibles_or_not_of_this_world_are_skipped() {
    let mut world = cube_world();
    let mut other_kind = prop(0x1F5, 3, 0, ShortVec3::default());
    other_kind.shape.set_kind(NodeKind(7));
    let mut elsewhere = prop(0x1F5, 3, 0, ShortVec3::default());
    // The Jinjo's world is another level.
    world.state.data.jinjos[2].world = 5;
    elsewhere.parameter = NodeParameter(3 << 23);
    world.props = vec![
        (NodePropRef(0), other_kind),
        (NodePropRef(1), prop(0x1F9, 3, 0, ShortVec3::default())),
        (NodePropRef(2), prop(0x1F5, 46, 0, ShortVec3::default())),
        (NodePropRef(3), prop(0x1F5, 0, 0, ShortVec3::default())),
        (NodePropRef(4), elsewhere),
    ];
    set_up_cube_collectibles(&mut world, CubeRef(0));
    assert!(world.take().is_empty());
}

#[test]
fn a_prop_of_no_world_or_of_a_world_that_is_the_level_is_set_up() {
    let mut world = cube_world();
    // The doubloon has no world (-1): set up whatever the level. The Jinjo's world is the level: set up.
    world.level = LevelId(200);
    world.state.data.jinjos[2].world = 200;
    world.props = vec![
        (NodePropRef(0), prop(0x29D, 3, 0, ShortVec3::default())),
        (NodePropRef(1), prop(0x1F5, 3, 0, ShortVec3::default())),
    ];
    set_up_cube_collectibles(&mut world, CubeRef(0));
    let spawns = world
        .take()
        .iter()
        .filter(|event| event.starts_with("spawn"))
        .count();
    assert_eq!(spawns, 2);
}

#[test]
fn a_cube_in_a_world_without_movable_jiggies_sets_up_nothing() {
    let mut world = cube_world();
    world.state.first_jiggy = None;
    world.props = vec![(NodePropRef(0), prop(0x1F5, 3, 0, ShortVec3::default()))];
    set_up_cube_collectibles(&mut world, CubeRef(0));
    assert!(world.take().is_empty());
}
