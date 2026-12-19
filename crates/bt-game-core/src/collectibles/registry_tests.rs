//! Tests of the registry's functions over a recording world (the oracle's cases cover the same ground against the
//! original; these name the rules and the paths a case seldom meets).

use super::registry::*;
use super::{
    CollectibleCategory, CollectibleRef, CollectibleServices, Collectibles, CollectiblesState,
    ItemKey, NestRecord,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::{DeferredHook, marker_word};
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::subsystems::progress::GameFlag;
use crate::subsystems::ui::HudItem;
use crate::world::manager::MapId;
use bt_core::math::color::IntRgb;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::Vec3;
use bt_render::lighting::light_list::LightId;
use std::collections::BTreeSet;

/// A world that answers from a few fields and logs every call it gets.
#[derive(Default)]
struct World {
    state: Collectibles,
    flags: BTreeSet<u16>,
    ending: bool,
    replay: bool,
    rng: Rng,
    map: u16,
    saved: Vec<Option<bool>>,
    events: Vec<String>,
    spawned_actors: usize,
    parent_has_actor: bool,
    deferred: Vec<(bool, Vec<u32>)>,
    sparkle_nothing: bool,
}

impl World {
    /// Flag bases `0x100 * (category + 1)` for the collected flags and `0x1000 * (category + 1)` for the spawned ones.
    fn new() -> World {
        let mut world = World::default();
        let data = &mut world.state.data;
        for category in 0..9 {
            data.collected_flags[category] = 0x100 * (category as i32 + 1);
            data.spawned_flags[category] = 0x1000 * (category as i32 + 1);
        }
        world
    }

    fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.events)
    }

    fn log(&mut self, event: String) {
        self.events.push(event);
    }
}

fn item(index: u32, category: CollectibleCategory) -> CollectibleRef {
    CollectibleRef::new(index, category)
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
        self.log("current_map".into());
        MapId(self.map)
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.log(format!("flag {:#x}", flag.0));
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
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32 {
        self.log(format!("counter {:#x} {bits}", first.0));
        (0..bits)
            .filter(|bit| self.flags.contains(&(first.0 + *bit as u16)))
            .fold(0, |sum, bit| sum | 1 << bit)
    }
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32) {
        self.log(format!("set counter {:#x} {value} {bits}", first.0));
        for bit in 0..bits {
            let flag = first.0 + bit as u16;
            if value >> bit & 1 != 0 {
                self.flags.insert(flag);
            } else {
                self.flags.remove(&flag);
            }
        }
    }
    fn saved_flag(&mut self, _: &[u8], flag: GameFlag) -> Option<bool> {
        self.log(format!("saved {:#x}", flag.0));
        self.saved.pop().expect("a scripted answer")
    }
    fn ending_cutscene_runs(&mut self) -> bool {
        self.log("ending".into());
        self.ending
    }
    fn in_replay_mode(&mut self) -> bool {
        self.log("replay".into());
        self.replay
    }
    fn rng(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn set_counter(&mut self, item: HudItem, value: i32, extra: i32) -> bool {
        self.log(format!("hud {:#x} {value} {extra}", item.0));
        true
    }
    fn broadcast_message(&mut self, message: Message, argument: i32) {
        self.log(format!("broadcast {:#x} {argument:#x}", message.0));
    }
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32 {
        self.log(format!(
            "to marker {} {:#x} {argument:#x}",
            marker.0, message.0
        ));
        0
    }
    fn send_to_actor(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32 {
        self.log(format!("to actor {} {:#x} {argument}", actor.0, message.0));
        0
    }
    fn start_track(&mut self, track: i32) {
        self.log(format!("track {track}"));
    }
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool) {
        self.log(format!("radius {} {everywhere}", actor.0));
    }
    fn spawn_bounce_as(
        &mut self,
        row: usize,
        position: &Vec3,
        actor_id: ActorId,
    ) -> Option<ActorIndex> {
        self.log(format!(
            "bounce {row:#x} {:?} {:#x}",
            position.x, actor_id.0
        ));
        self.spawned_actors += 1;
        Some(ActorIndex(self.spawned_actors))
    }
    fn spawn_at_point(&mut self, actor_id: ActorId, position: &Vec3) -> Option<ActorIndex> {
        self.log(format!("point {:?} {:#x}", position.x, actor_id.0));
        self.spawned_actors += 1;
        Some(ActorIndex(self.spawned_actors))
    }
    fn actor_marker(&mut self, actor: ActorIndex) -> Option<MarkerId> {
        Some(MarkerId(actor.0 as u8 + 40))
    }
    fn set_reply_pointer(&mut self, marker: Option<MarkerId>) {
        self.log(format!("reply {:?}", marker.map(|marker| marker.0)));
    }
    fn marker_has_actor(&mut self, _: MarkerId) -> bool {
        self.parent_has_actor
    }
    fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        self.log(format!("delete {}", marker.0));
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        ActorIndex(usize::from(marker.0) + 100)
    }
    fn actor_position(&mut self, actor: ActorIndex) -> Vec3 {
        Vec3::new(actor.0 as f32, 2.0, 3.0)
    }
    fn set_actor_position(&mut self, actor: ActorIndex, position: &Vec3) {
        self.log(format!("move {} {:?}", actor.0, position.x));
    }
    fn sync_marker_rotation(&mut self, actor: ActorIndex) {
        self.log(format!("sync {}", actor.0));
    }
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32]) {
        let spawn: DeferredHook<Self> = spawn_deferred::<Self>;
        self.deferred
            .push((hook as usize == spawn as usize, words.to_vec()));
    }
    fn nest_value(&mut self, nest_actor_id: i32) -> i32 {
        if nest_actor_id == 0x1DA { 5 } else { 1 }
    }
    fn set_light_radii(&mut self, light: LightId, radii: [f32; 2]) {
        self.log(format!("radii {} {radii:?}", light.0));
    }
    fn set_light_colour(&mut self, light: LightId, colour: &IntRgb) {
        self.log(format!(
            "colour {} {} {} {}",
            light.0, colour.r, colour.g, colour.b
        ));
    }
    fn set_light_flags(&mut self, light: LightId, flags: i32) {
        self.log(format!("lflags {} {flags}", light.0));
    }
}

#[test]
fn an_item_without_a_flag_counts_as_spawned_and_asks_nothing() {
    let mut world = World::new();
    // Category 5 has no spawned flag; a zero byte is none either.
    assert!(is_spawned(
        &mut world,
        item(1, CollectibleCategory::JADE_STATUES)
    ));
    assert!(is_spawned(
        &mut world,
        item(1, CollectibleCategory::JIGGIES)
    ));
    assert!(world.take().is_empty());
}

#[test]
fn a_spawned_flag_is_the_flag_or_the_ending_or_the_replay_in_that_order() {
    let mut world = World::new();
    world.state.data.jiggies[0].spawn_flag = 3;
    let jiggy = item(1, CollectibleCategory::JIGGIES);
    assert!(!is_spawned(&mut world, jiggy));
    assert_eq!(world.take(), ["flag 0x2002", "ending", "replay"]);
    world.flags.insert(0x2002);
    assert!(is_spawned(&mut world, jiggy));
    assert_eq!(world.take(), ["flag 0x2002"]);
    world.flags.clear();
    world.ending = true;
    assert!(is_spawned(&mut world, jiggy));
    assert_eq!(world.take(), ["flag 0x2002", "ending"]);
    world.ending = false;
    world.replay = true;
    assert!(is_spawned(&mut world, jiggy));
    assert_eq!(world.take(), ["flag 0x2002", "ending", "replay"]);
}

#[test]
fn the_spawned_flag_is_set_and_cleared_and_an_item_without_one_is_left_alone() {
    let mut world = World::new();
    world.state.data.glowbos[1].spawn_flag = 2;
    let glowbo = item(2, CollectibleCategory::GLOWBOS);
    set_spawned(&mut world, glowbo, true);
    set_spawned(&mut world, glowbo, false);
    set_spawned(&mut world, item(1, CollectibleCategory::GLOWBOS), true);
    assert_eq!(world.take(), ["set 0x4001", "clear 0x4001"]);
}

#[test]
fn the_collected_state_is_minus_one_for_a_flag_of_zero() {
    let mut world = World::new();
    world.state.data.collected_flags[0] = 0;
    // Base 0 and index 1: the flag 0 is none.
    assert_eq!(
        collected_state(&mut world, item(1, CollectibleCategory::JINJOS)),
        -1
    );
    assert!(world.take().is_empty());
    assert_eq!(
        collected_state(&mut world, item(2, CollectibleCategory::JINJOS)),
        0
    );
    world.flags.insert(1);
    assert_eq!(
        collected_state(&mut world, item(2, CollectibleCategory::JINJOS)),
        1
    );
}

#[test]
fn collecting_a_jiggy_sets_the_flag_then_counts_then_announces() {
    let mut world = World::new();
    world.flags.insert(0x200);
    mark_collected(&mut world, item(2, CollectibleCategory::JIGGIES));
    let events = world.take();
    assert_eq!(events[0], "set 0x201");
    assert_eq!(events[events.len() - 2], "hud 0xd6 2 0");
    assert_eq!(events[events.len() - 1], "broadcast 0xb7 0x20001");
}

#[test]
fn collecting_a_jinjo_announces_without_a_count() {
    let mut world = World::new();
    mark_collected(&mut world, item(3, CollectibleCategory::JINJOS));
    assert_eq!(world.take(), ["set 0x102", "broadcast 0xb7 0x30000"]);
}

#[test]
fn collecting_a_note_nest_counts_the_notes_and_announces_nothing() {
    let mut world = World::new();
    world.state.data.nests[0].treble_clef = true;
    mark_collected(&mut world, item(1, CollectibleCategory::NOTES));
    let events = world.take();
    assert_eq!(events[0], "set 0x700");
    // The count is read over the whole range: the nest is collected, worth 5 of a treble clef.
    assert!(events.contains(&"hud 0xd0 5 0".to_string()), "{events:?}");
    assert!(events.iter().all(|event| !event.starts_with("broadcast")));
}

#[test]
fn collecting_another_category_sets_the_flag_only() {
    let mut world = World::new();
    mark_collected(&mut world, item(1, CollectibleCategory::GLOWBOS));
    assert_eq!(world.take(), ["set 0x400"]);
}

#[test]
fn an_item_without_a_collected_flag_is_not_marked() {
    let mut world = World::new();
    world.state.data.collected_flags[1] = 0;
    mark_collected(&mut world, item(1, CollectibleCategory::JIGGIES));
    assert!(world.take().is_empty());
}

#[test]
fn collecting_a_jiggy_spawns_it_marks_it_and_plays_the_jingle_unless_silent() {
    let mut world = World::new();
    world.state.data.jiggies[0].spawn_flag = 1;
    collect_jiggy(&mut world, item(1, CollectibleCategory::JIGGIES), false);
    let events = world.take();
    assert_eq!(events[0], "set 0x2000");
    assert_eq!(events[1], "set 0x200");
    assert_eq!(events.last().unwrap(), "track 5");
    collect_jiggy(&mut world, item(1, CollectibleCategory::JIGGIES), true);
    assert!(!world.take().contains(&"track 5".to_string()));
    collect_jiggy(&mut world, item(1, CollectibleCategory::JINJOS), false);
    assert!(world.take().is_empty());
}

#[test]
fn a_category_counts_what_is_collected_and_an_item_without_a_flag_counts_too() {
    let mut world = World::new();
    world.flags.extend([0x300, 0x302]);
    // Glowbos: the flags 0x400 + n - 1; none set.
    assert_eq!(collected_count(&mut world, 3), 0);
    // Honeycombs: 0x300 + n - 1: 1 and 3 are set.
    assert_eq!(collected_count(&mut world, 2), 2);
    // With the flag 0 for the first item, its state is -1 and it counts.
    world.state.data.collected_flags[2] = 0;
    world.flags.clear();
    assert_eq!(collected_count(&mut world, 2), 1);
}

#[test]
fn the_notes_count_by_their_nests() {
    let mut world = World::new();
    world.state.data.nests[1].treble_clef = true;
    world.flags.extend([0x700, 0x701, 0x702]);
    assert_eq!(collected_count(&mut world, 6), 1 + 5 + 1);
}

#[test]
fn the_count_in_a_world_takes_the_table_world_or_counts_whole() {
    let mut world = World::new();
    world.state.data.jiggies[0].world = 0x10;
    world.state.data.jiggies[1].world = 0x10;
    world.state.data.jiggies[2].world = 0x11;
    world.flags.extend([0x200, 0x201, 0x202]);
    assert_eq!(
        collected_in_world(&mut world, CollectibleCategory::JIGGIES, 0x10),
        2
    );
    assert_eq!(
        collected_in_world(&mut world, CollectibleCategory::JIGGIES, 0x11),
        1
    );
    // The Jade statues have no world: all collected count.
    world.flags.extend([0x600, 0x603]);
    assert_eq!(
        collected_in_world(&mut world, CollectibleCategory::JADE_STATUES, 0x99),
        2
    );
    // The notes: the nest of the world, by its value.
    world.state.data.nests[0].world = 0x10;
    world.state.data.nests[1].world = 0x10;
    world.state.data.nests[1].treble_clef = true;
    world.flags.extend([0x700, 0x701]);
    assert_eq!(
        collected_in_world(&mut world, CollectibleCategory::NOTES, 0x10),
        6
    );
}

#[test]
fn the_items_located_in_a_world_follow_the_table_or_the_range() {
    let mut world = World::new();
    world.state.data.glowbos[0].world = 5;
    world.state.data.glowbos[16].world = 5;
    assert_eq!(
        located_in_world(&mut world, CollectibleCategory::GLOWBOS, 5),
        2
    );
    assert_eq!(
        located_in_world(&mut world, CollectibleCategory::JADE_STATUES, 5),
        25
    );
    assert_eq!(
        located_in_world(&mut world, CollectibleCategory::DOUBLOONS, 5),
        30
    );
    assert_eq!(
        located_in_world(&mut world, CollectibleCategory::BIG_TOP_TICKETS, 5),
        4
    );
    assert_eq!(located_in_world(&mut world, CollectibleCategory(9), 5), -1);
    world.state.data.nests[152] = NestRecord {
        world: 5,
        treble_clef: true,
    };
    world.state.data.nests[0].world = 5;
    assert_eq!(
        located_in_world(&mut world, CollectibleCategory::NOTES, 5),
        1 + 5
    );
}

#[test]
fn the_jinjos_found_of_a_family_are_the_collected_members() {
    let mut world = World::new();
    world.state.jinjo_families[0] = 2;
    world.state.jinjo_families[1] = 2;
    world.state.jinjo_families[2] = 1;
    world.flags.extend([0x100, 0x102]);
    assert_eq!(jinjos_found(&mut world, 2), 1);
    assert_eq!(jinjos_found(&mut world, 1), 1);
    assert_eq!(jinjos_found(&mut world, 0), 0);
}

#[test]
fn the_save_counts_read_the_flag_of_every_item() {
    let mut world = World::new();
    world.saved = vec![Some(true), None, Some(false), Some(true)];
    // The answers pop from the back: 4 items of the tickets.
    let count = count_in_save(&mut world, &[], CollectibleCategory::BIG_TOP_TICKETS);
    assert_eq!(count, 2);
    assert_eq!(
        world.take(),
        ["saved 0x900", "saved 0x901", "saved 0x902", "saved 0x903"]
    );
    world.saved = vec![None];
    assert_eq!(
        collected_in_save(&mut world, &[], item(1, CollectibleCategory::JIGGIES)),
        None
    );
    // A flag of zero is still asked for.
    world.state.data.collected_flags[0] = 0;
    world.saved = vec![Some(true)];
    assert_eq!(
        collected_in_save(&mut world, &[], item(1, CollectibleCategory::JINJOS)),
        Some(true)
    );
    assert_eq!(world.take().last().unwrap(), "saved 0x0");
}

#[test]
fn the_shuffle_gives_family_f_exactly_f_plus_one_members_and_keeps_the_seeds() {
    let mut world = World::new();
    world.rng.primary.seed = 0x1234;
    world.rng.secondary.seed = 0x5678;
    assert!(shuffle_jinjo_families(&mut world));
    let mut members = [0; 9];
    for family in world.state.jinjo_families {
        members[usize::from(family)] += 1;
    }
    assert_eq!(members, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    // The draw's seed was kept in the flags; the primary stream is back where it was after the seed draw.
    assert!(world.flags.contains(&0x379));
    assert_eq!(world.rng.secondary.seed, 0x5678);
    // Once per game.
    let before = world.state.jinjo_families;
    world.take();
    assert!(!shuffle_jinjo_families(&mut world));
    assert_eq!(world.take(), ["replace 0x6a0 true"]);
    assert_eq!(world.state.jinjo_families, before);
}

#[test]
fn the_shuffle_with_a_kept_seed_reads_it_and_repeats() {
    let mut first = World::new();
    first.rng.primary.seed = 77;
    assert!(shuffle_jinjo_families(&mut first));
    let mut second = World::new();
    second
        .flags
        .extend(first.flags.iter().copied().filter(|flag| *flag != 0x6A0));
    second.rng.primary.seed = 999;
    assert!(shuffle_jinjo_families(&mut second));
    assert_eq!(second.state.jinjo_families, first.state.jinjo_families);
    assert!(second.take().contains(&"counter 0x37a 5".to_string()));
}

#[test]
fn a_new_collectible_is_told_its_number_and_what_it_does() {
    let mut world = World::new();
    let data = &mut world.state.data;
    data.always_active[1] = ItemKey {
        index: 4,
        category: 1,
    };
    data.falls[0] = ItemKey {
        index: 4,
        category: 1,
    };
    data.lights[3].key = ItemKey {
        index: 4,
        category: 1,
    };
    announce(
        &mut world,
        ActorIndex(7),
        item(4, CollectibleCategory::JIGGIES),
    );
    assert_eq!(
        world.take(),
        [
            "to actor 7 0x13 4",
            "radius 7 true",
            "to actor 7 0x12 1",
            "to actor 7 0x55 1"
        ]
    );
    announce(
        &mut world,
        ActorIndex(7),
        item(5, CollectibleCategory::JIGGIES),
    );
    assert_eq!(world.take(), ["to actor 7 0x13 5"]);
}

#[test]
fn a_light_is_set_up_from_its_row() {
    let mut world = World::new();
    world.state.data.lights[2] = crate::collectibles::LightRow {
        key: ItemKey {
            index: 9,
            category: 3,
        },
        radii: [1.5, 2.5],
        colour: [10, 20, 30],
        flags: 0xAB,
    };
    set_up_light(
        &mut world,
        item(9, CollectibleCategory::GLOWBOS),
        LightId(6),
    );
    assert_eq!(
        world.take(),
        ["radii 6 [1.5, 2.5]", "colour 6 10 20 30", "lflags 6 171"]
    );
}

#[test]
#[should_panic(expected = "no light row")]
fn a_light_for_an_item_without_a_row_panics() {
    let mut world = World::new();
    world.state.data.lights[0].key = ItemKey {
        index: 1,
        category: 1,
    };
    set_up_light(
        &mut world,
        item(2, CollectibleCategory::GLOWBOS),
        LightId(1),
    );
}

#[test]
fn a_spawn_mode_picks_the_bounce_row_or_the_point() {
    let mut world = World::new();
    let origin = Vec3::new(1.0, 2.0, 3.0);
    for (mode, row) in [(0, 0x1C), (1, 0x1D), (4, 0x1E), (5, 0x1F), (6, 0x20)] {
        let spawned = spawn_actor(&mut world, ActorId(0x21F), &origin, mode);
        assert!(spawned.sparkles);
        assert_eq!(world.take(), [format!("bounce {row:#x} 1.0 0x21f")]);
    }
    assert!(spawn_actor(&mut world, ActorId(5), &origin, 2).sparkles);
    assert!(!spawn_actor(&mut world, ActorId(5), &origin, 3).sparkles);
    assert_eq!(world.take(), ["point 1.0 0x5", "point 1.0 0x5"]);
}

#[test]
#[should_panic(expected = "unknown spawn mode 7")]
fn an_unknown_spawn_mode_panics() {
    spawn_actor(&mut World::new(), ActorId(5), &Vec3::default(), 7);
}

#[test]
fn a_jiggy_spawns_sparkling_and_keeps_its_marker_in_its_slot() {
    let mut world = World::new();
    world.state.set_first_jiggy(Some(1));
    let jiggy = item(3, CollectibleCategory::JIGGIES);
    let marker = spawn_packed(&mut world, jiggy, &Vec3::new(5.0, 0.0, 0.0), 0, None);
    assert_eq!(marker, Some(MarkerId(41)));
    assert_eq!(
        world.take(),
        [
            "bounce 0x1c 5.0 0x21f",
            "to actor 1 0x14 1",
            "to actor 1 0x13 3"
        ]
    );
    assert_eq!(world.state.marker(jiggy), Some(MarkerId(41)));
}

#[test]
fn a_spawn_without_sparkles_or_for_a_category_that_has_none_sends_no_sparkle() {
    let mut world = World::new();
    spawn_packed(
        &mut world,
        item(1, CollectibleCategory::JINJOS),
        &Vec3::default(),
        3,
        None,
    );
    assert_eq!(world.take(), ["point 0.0 0x1f4", "to actor 1 0x13 1"]);
    spawn_packed(
        &mut world,
        item(1, CollectibleCategory::GLOWBOS),
        &Vec3::default(),
        0,
        None,
    );
    assert_eq!(world.take(), ["bounce 0x1c 0.0 0x21b", "to actor 2 0x13 1"]);
    for (category, id) in [
        (CollectibleCategory::EMPTY_HONEYCOMBS, 0x220),
        (CollectibleCategory::DOUBLOONS, 0x4E5),
        (CollectibleCategory::BIG_TOP_TICKETS, 0x3C6),
    ] {
        spawn_packed(&mut world, item(1, category), &Vec3::default(), 2, None);
        assert!(world.take()[0].ends_with(&format!("{id:#x}")));
    }
    spawn_packed(
        &mut world,
        item(1, CollectibleCategory::CHEATO_PAGES),
        &Vec3::default(),
        2,
        None,
    );
    assert!(world.take()[0].ends_with("0x136"));
}

#[test]
#[should_panic(expected = "category 5 has no actor")]
fn a_category_without_an_actor_panics() {
    spawn_packed(
        &mut World::new(),
        item(1, CollectibleCategory::JADE_STATUES),
        &Vec3::default(),
        2,
        None,
    );
}

#[test]
fn a_parent_that_holds_an_actor_is_told_to_release_the_new_one() {
    let mut world = World::new();
    let parent = Some(MarkerId(9));
    spawn_packed(
        &mut world,
        item(2, CollectibleCategory::DOUBLOONS),
        &Vec3::default(),
        2,
        parent,
    );
    assert_eq!(world.take().len(), 2);
    world.parent_has_actor = true;
    spawn_packed(
        &mut world,
        item(2, CollectibleCategory::DOUBLOONS),
        &Vec3::default(),
        2,
        parent,
    );
    assert_eq!(
        world.take(),
        [
            "point 0.0 0x4e5",
            "to actor 2 0x13 2",
            "reply Some(42)",
            "to marker 9 0xd 0x20007"
        ]
    );
}

#[test]
fn the_deferred_spawn_reads_its_words() {
    let mut world = World::new();
    let words = [
        item(4, CollectibleCategory::DOUBLOONS).packed(),
        (-3_i32) as u32,
        7,
        0,
        3,
        marker_word(MarkerId(9)),
    ];
    world.parent_has_actor = true;
    spawn_deferred(&mut world, &words);
    assert_eq!(
        world.take(),
        [
            "point -3.0 0x4e5",
            "to actor 1 0x13 4",
            "reply Some(41)",
            "to marker 9 0xd 0x40007"
        ]
    );
}

#[test]
#[should_panic(expected = "carries six words")]
fn a_deferred_spawn_with_other_than_six_words_panics() {
    spawn_deferred(&mut World::new(), &[1, 2, 3]);
}

#[test]
fn a_spawn_through_the_queue_keeps_the_whole_numbers_and_the_slot() {
    let mut world = World::new();
    world.map = 0x8123;
    world.state.set_first_jiggy(Some(1));
    world.state.data.jiggies[1].spawn_flag = 2;
    let jiggy = item(2, CollectibleCategory::JIGGIES);
    spawn_collectible(
        &mut world,
        jiggy,
        Some(&Vec3::new(1.75, -2.5, 3.0)),
        4,
        Some(MarkerId(3)),
    );
    assert_eq!(
        world.take(),
        [
            "flag 0x2001",
            "ending",
            "replay",
            "flag 0x201",
            "ending",
            "replay",
            "set 0x2001",
            "current_map"
        ]
    );
    assert_eq!(world.state.map(jiggy), i32::from(0x8123_u16 as i16));
    let (is_spawn, words) = world.deferred.pop().unwrap();
    assert!(is_spawn);
    assert_eq!(words, [0x2_0001, 1, (-2_i32) as u32, 3, 4, 4]);
    // Without a position the slot's is taken.
    world.state.set_position(jiggy, &Vec3::new(9.9, 8.0, -7.5));
    world.flags.clear();
    spawn_collectible(&mut world, jiggy, None, 0, None);
    let (_, words) = world.deferred.pop().unwrap();
    assert_eq!(words, [0x2_0001, 9, 8, (-7_i32) as u32, 0, 0]);
}

#[test]
fn a_spawned_or_collected_item_is_not_spawned_again() {
    let mut world = World::new();
    world.state.data.glowbos[0].spawn_flag = 1;
    let glowbo = item(1, CollectibleCategory::GLOWBOS);
    // Spawned already: the flag 0x4000 is set.
    world.flags.insert(0x4000);
    spawn_collectible(&mut world, glowbo, Some(&Vec3::default()), 0, None);
    assert!(spawn_collectible_now(&mut world, glowbo, Some(&Vec3::default()), 0, None).is_none());
    assert!(world.deferred.is_empty());
    // Collected: the flag 0x400.
    world.flags.clear();
    world.flags.insert(0x400);
    world.take();
    spawn_collectible(&mut world, glowbo, Some(&Vec3::default()), 0, None);
    assert!(world.deferred.is_empty());
    assert!(!world.take().iter().any(|event| event.starts_with("set")));
}

#[test]
fn spawning_at_once_gives_the_actor_s_marker() {
    let mut world = World::new();
    world.state.data.doubloons[0] = 1;
    let marker = spawn_collectible_now(
        &mut world,
        item(1, CollectibleCategory::DOUBLOONS),
        Some(&Vec3::new(4.5, 0.0, 0.0)),
        2,
        None,
    );
    assert_eq!(marker, Some(MarkerId(41)));
    let events = world.take();
    assert!(events.contains(&"set 0x8000".to_string()), "{events:?}");
    assert!(events.contains(&"point 4.5 0x4e5".to_string()));
    // A doubloon has no slot: the map is not asked.
    assert!(!events.contains(&"current_map".to_string()));
}

#[test]
fn despawning_a_jiggy_deletes_its_actor_and_clears_the_flag() {
    let mut world = World::new();
    world.state.set_first_jiggy(Some(1));
    world.state.data.jiggies[0].spawn_flag = 1;
    let jiggy = item(1, CollectibleCategory::JIGGIES);
    world.state.set_marker(jiggy, Some(MarkerId(12)));
    world.flags.insert(0x2000);
    despawn_collectible(&mut world, jiggy);
    let events = world.take();
    assert!(events.contains(&"delete 12".to_string()), "{events:?}");
    assert_eq!(events.last().unwrap(), "clear 0x2000");
    assert_eq!(world.state.marker(jiggy), None);
    // Not spawned, or collected: nothing.
    despawn_collectible(&mut world, jiggy);
    assert!(!world.take().iter().any(|event| event.starts_with("delete")));
    world.flags.extend([0x2000, 0x200]);
    despawn_collectible(&mut world, jiggy);
    assert!(!world.take().iter().any(|event| event.starts_with("clear")));
}

#[test]
fn another_category_only_clears_the_flag() {
    let mut world = World::new();
    world.state.data.glowbos[0].spawn_flag = 1;
    world.flags.insert(0x4000);
    despawn_collectible(&mut world, item(1, CollectibleCategory::GLOWBOS));
    assert_eq!(world.events.last().unwrap(), "clear 0x4000");
    assert!(!world.events.iter().any(|event| event.starts_with("delete")));
}

#[test]
fn a_collectible_is_read_and_moved_through_its_marker() {
    let mut world = World::new();
    world.state.set_first_jiggy(Some(1));
    let jiggy = item(1, CollectibleCategory::JIGGIES);
    assert_eq!(collectible_position(&mut world, jiggy), None);
    move_collectible(&mut world, jiggy, &Vec3::new(1.0, 1.0, 1.0));
    assert!(world.take().is_empty());
    world.state.set_marker(jiggy, Some(MarkerId(5)));
    assert_eq!(
        collectible_position(&mut world, jiggy),
        Some(Vec3::new(105.0, 2.0, 3.0))
    );
    move_collectible(&mut world, jiggy, &Vec3::new(1.0, 1.0, 1.0));
    assert_eq!(world.take(), ["move 105 1.0", "sync 105"]);
}

#[test]
fn the_map_is_stored_for_a_slot_only() {
    let mut world = World::new();
    world.state.set_first_jiggy(Some(1));
    world.map = 0xFFFF;
    store_current_map(&mut world, item(1, CollectibleCategory::JIGGIES));
    assert_eq!(world.state.map(item(1, CollectibleCategory::JIGGIES)), -1);
    assert_eq!(world.take(), ["current_map"]);
    store_current_map(&mut world, item(1, CollectibleCategory::JINJOS));
    store_current_map(&mut world, item(30, CollectibleCategory::JIGGIES));
    assert!(world.take().is_empty());
}

#[test]
fn the_sparkle_flag_is_the_inverse_of_the_original_s_out_flag() {
    // Only mode 3 sets the original's out flag; the others leave it 0 and the jiggy is told to sparkle.
    let mut world = World::new();
    world.sparkle_nothing = false;
    for mode in [0, 1, 2, 4, 5, 6] {
        assert!(spawn_actor(&mut world, ActorId(1), &Vec3::default(), mode).sparkles);
    }
    assert!(!spawn_actor(&mut world, ActorId(1), &Vec3::default(), 3).sparkles);
}
