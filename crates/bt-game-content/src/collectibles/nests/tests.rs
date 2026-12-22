//! Tests of the nests in a world that records the calls: the branches the oracle does not reach with its cases (the
//! exact boundaries of the cycle's phases, the order of the services of a take, the respawn ranges, the rows' walk)
//! and the direct calls of the kit the oracle cannot run (rule 20).

use std::collections::VecDeque;

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::animation::shared::SharedAnimation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::flags::FadeState;
use bt_game_core::actors::framework::kind::{ActorId, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{AssetRef, SoundScriptRef};
use bt_game_core::actors::framework::{Actor, ActorInfo, ActorWorld, Actors, Framework};
use bt_game_core::actors::player::{AbilityId, InterruptId, PlayerSlot, TransformationId};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::{LevelId, MapId};
use bt_render::gfx::display_list::DisplayList;

use super::shared::NestsServices;
use super::{
    BLUE_EGG_NEST, CYCLING_EGG_NEST, CYCLING_FEATHER_NEST, GOLD_FEATHER_NEST, NOTE_NEST, Nest,
    NestRow, NestsData, RED_FEATHER_NEST, ROWS, SPECIAL_NEST, TREBLE_CLEF_NEST, cycle_update,
    draw_cycling, draw_note, hide, is_egg_kind, is_feather_kind, nest_value, next_learned_row,
    note_first_update, note_update, on_message, reappear, restart_cycle, set_row, set_up,
    special_first_update, take, take_and_hide, take_note, update,
};
use crate::collectibles::pickups::collect::CollectServices;
use crate::collectibles::pickups::shared::PickupKindsServices;
use crate::kind::local;
use crate::state::{Content, ContentWorld};

/// A world of one actor (actor 0, marker 0; marker 1 is the toucher) that records every service call by name and
/// arguments.
pub(crate) struct World {
    pub(crate) framework: Framework,
    pub(crate) content: Content,
    pub(crate) calls: Vec<String>,
    pub(crate) delta: f32,
    pub(crate) flags_set: Vec<u16>,
    pub(crate) floats: VecDeque<f32>,
    pub(crate) info: ActorInfo<World>,
    pub(crate) section: i32,
    pub(crate) multiplayer: bool,
    pub(crate) egg_seven: bool,
    pub(crate) may_collect: bool,
    pub(crate) collected: i32,
    pub(crate) notes_before: i32,
    pub(crate) level: LevelId,
    pub(crate) learned: Vec<i32>,
    pub(crate) drawn: bool,
    pub(crate) frames: i32,
    pub(crate) health: i32,
    pub(crate) max_health: i32,
    pub(crate) hud_time: bool,
    pub(crate) pad_held: i32,
    pub(crate) skip: bool,
    pub(crate) near: bool,
    pub(crate) integers: VecDeque<i32>,
    pub(crate) bone: Option<Vec3>,
    pub(crate) map_option: bool,
}

pub(crate) const A: ActorIndex = ActorIndex(0);
pub(crate) const TOUCHER_WORD: i32 = 2;

/// The rows of the original's table (`D_80801118_chnests`): marker, ability flag, sparkle, sound, dialog flag, item,
/// amount, part.
/// One row of the table: marker, ability flag, sparkle, sound, dialog flag, item, amount, part.
type TableRow = (i16, i16, i16, i16, u16, u8, u8, u8);

const TABLE: [TableRow; ROWS] = [
    (0x1CE, 49, 3, 4, 0x2B, 0x40, 20, 2),
    (0x1CF, 44, 4, 106, 0, 0x41, 10, 1),
    (0x1D1, 45, 12, 108, 0, 0x43, 10, 5),
    (0x1D0, 47, 3, 107, 0, 0x42, 10, 3),
    (0x1D2, 46, 4, 105, 0, 0x44, 1, 7),
    (-1, 0, 0, 0, 0, 0, 0, 0),
    (0x1D5, 0, 4, 3, 0x2C, 0x46, 20, 2),
    (0x1D6, 0, 5, 6, 0x2D, 0x47, 2, 1),
    (-1, 0, 0, 0, 0, 0, 0, 0),
    (-2, 0, 0, 0, 0, 0, 0, 0),
    (0x1D4, 0, 5, 4, 0, 0, 0, 4),
    (0x1D3, 0, 3, 120, 0, 0x45, 5, 8),
    (0x1D9, 0, 5, 1, 0x29, 0, 5, 0),
    (0x1DA, 0, 5, 20, 0x2E, 0, 20, 0),
];

/// The ranges of the three respawns.
const RESPAWN: [(i16, i16); 3] = [(10, 15), (20, 30), (45, 60)];

/// The nests' content as the original's tables hold it.
pub(crate) fn nests_data() -> NestsData {
    NestsData {
        rows: TABLE.map(
            |(marker_id, ability_flag, sparkle, sound, dialog, reward, amount, map_part)| NestRow {
                marker_id,
                ability_flag,
                sparkle,
                sound,
                dialog_flag: GameFlag::from_raw(dialog),
                reward,
                amount,
                map_part,
            },
        ),
        respawn: RESPAWN,
    }
}

impl World {
    pub(crate) fn new(actor: Actor) -> World {
        let mut content = Content::default();
        content.collectibles.nests = nests_data();
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            content,
            calls: Vec::new(),
            delta: 0.5,
            flags_set: Vec::new(),
            floats: VecDeque::new(),
            info: ActorInfo::default(),
            section: -1,
            multiplayer: false,
            egg_seven: false,
            may_collect: true,
            collected: 0,
            notes_before: 100,
            level: LevelId(1),
            learned: Vec::new(),
            drawn: true,
            frames: 1000,
            health: 4,
            max_health: 6,
            hud_time: false,
            pad_held: 0,
            skip: false,
            near: false,
            integers: VecDeque::new(),
            bone: Some(Vec3::new(0.0, 0.0, 0.0)),
            map_option: false,
        }
    }

    pub(crate) fn log(&mut self, entry: String) {
        self.calls.push(entry);
    }

    pub(crate) fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.calls)
    }

    pub(crate) fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(A)
    }

    /// Sets the kind of the actor's marker.
    pub(crate) fn set_marker_kind(&mut self, kind: u32) {
        self.framework
            .markers
            .get_mut(MarkerId(0))
            .packed
            .set_kind(kind);
    }
}

/// A nest of an actor id on the row of a marker kind, in a state, at (10, 0, 0).
pub(crate) fn nest_of(id: ActorId, marker_kind: u32, variant: u32, state: u32) -> World {
    let mut actor = Actor {
        marker: Some(MarkerId(0)),
        position: Vec3::new(10.0, 0.0, 0.0),
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    actor.ids.set_actor_id(id);
    actor.territory.set_kind_state(state);
    actor.behaviour.set_placement_value(variant);
    let mut world = World::new(actor);
    world.set_marker_kind(marker_kind);
    world
}

/// A blue egg nest of the variant (0x32 + variant), after its first update.
fn egg(variant: u32) -> World {
    let mut world = nest_of(BLUE_EGG_NEST, 0x1CE, 0x32 + variant, 1);
    set_up(&mut world, A);
    world.take();
    world
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.info
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        Some(KindRef(0))
    }
}

impl ContentWorld for World {
    fn content(&self) -> &Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut Content {
        &mut self.content
    }
}

impl CollectServices for World {
    fn first_time_dialog(&mut self, topic: GameFlag, options: i32) {
        self.log(format!("first_time_dialog {} {options}", topic.0));
    }
    fn first_time_dialog_later(&mut self, delay: f32, topic: GameFlag) {
        self.log(format!("first_time_dialog_later {delay} {}", topic.0));
    }
    fn start_talk(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        _: Option<&Vec3>,
        argument: i16,
    ) {
        self.log(format!(
            "start_talk {} {dialog:#x} {options} {argument}",
            owner.map_or(-1, |marker| i32::from(marker.0))
        ));
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log(format!("set_progress_flag {}", flag.0));
    }
    fn mark_collected(&mut self, item: CollectibleRef) {
        self.log(format!("mark_collected {} {}", item.index, item.category.0));
    }
    fn add_item(&mut self, item: ItemId) {
        self.log(format!("add_item {}", item.0));
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.log(format!("start_track_if_free {track}"));
    }
    fn start_track(&mut self, track: i32) {
        self.log(format!("start_track {track}"));
    }
    fn start_track_at(&mut self, track: i32, volume: i32) {
        self.log(format!("start_track_at {track} {volume}"));
    }
    fn burst(&mut self, _: &Vec3, _: bt_game_core::actors::framework::world::ParticleScriptRef) {
        self.log("burst".into());
    }
    fn play_one_shot(&mut self, _: ActorIndex, _: &Vec3, sound: SoundScriptRef) {
        self.log(format!("play_one_shot {}", sound.0));
    }
    fn sparkle(&mut self, _: &Vec3, kind: i32) {
        self.log(format!("sparkle {kind}"));
    }
    fn set_collidable(&mut self, _: ActorIndex, on: bool) {
        self.log(format!("set_collidable {on}"));
    }
    fn mark_for_deletion(&mut self, actor: ActorIndex) {
        self.log(format!("mark_for_deletion {}", actor.0));
    }
    fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        self.log(format!("mark_marker_for_deletion {}", marker.0));
    }
}

impl PickupKindsServices for World {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(0)
    }
    fn flag_is_set(&mut self, flag: GameFlag) -> bool {
        self.log(format!("flag_is_set {}", flag.0));
        self.flags_set.contains(&flag.0)
    }
    fn start_state(&mut self, actor: ActorIndex, state: AnimationIndex) {
        self.log(format!("start_state {}", state.0));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(state.0);
    }
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {
        self.log("set_standard_draw".into());
    }
    fn camera_position(&mut self) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn next_unit(&mut self) -> f32 {
        self.floats.pop_front().expect("a drawn unit")
    }
    fn next_float_in(&mut self, low: f32, high: f32) -> f32 {
        self.log(format!("next_float_in {low} {high}"));
        self.floats.pop_front().expect("a drawn float")
    }
    fn chance(&mut self, probability: f32) -> bool {
        self.log(format!("chance {probability}"));
        self.floats.pop_front().expect("a drawn chance") != 0.0
    }
    fn spawn_twinkle(&mut self, _: &Vec3, sprite: i32) {
        self.log(format!("spawn_twinkle {sprite}"));
    }
    fn spawn_gold_twinkle(&mut self, point: &Vec3) {
        self.log(format!(
            "spawn_gold_twinkle {} {} {}",
            point.x, point.y, point.z
        ));
    }
    fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn step_timer(&mut self, timer: &mut f32) -> bool {
        bt_core::time::countdown_step(timer, self.delta)
    }
    fn first_passed(&mut self, _: ActorIndex, _: &[f32]) -> Option<usize> {
        None
    }
    fn player_sees_actor(&mut self, _: ActorIndex, _: PlayerSlot) -> bool {
        true
    }
    fn state_lacks_trait_200000(&mut self, _: PlayerSlot) -> bool {
        self.may_collect
    }
    fn player_form(&mut self, _: PlayerSlot) -> TransformationId {
        TransformationId(0)
    }
    fn set_control_lock(&mut self, player: PlayerSlot, lock: i32) {
        self.log(format!("set_control_lock {} {lock}", player.0));
    }
    fn send_interrupt_with_value(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        value: f32,
    ) {
        self.log(format!(
            "send_interrupt_with_value {} {:#x} {value}",
            player.0, interrupt.0
        ));
    }
    fn collected_count(&mut self, category: i32) -> i32 {
        self.log(format!("collected_count {category}"));
        0
    }
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool {
        self.log(format!("replace_progress_flag {:#x} {on}", flag.0));
        let was = self.flags_set.contains(&flag.0);
        if on && !was {
            self.flags_set.push(flag.0);
        }
        was
    }
    fn start_cutscene(&mut self, map: MapId, cutscene: i32) {
        self.log(format!("start_cutscene {:#x} {cutscene:#x}", map.0));
    }
    fn play_sound_script(&mut self, _: Option<&Vec3>, _: Option<SoundScriptRef>) {}
    fn play_packed_positional_sound(&mut self, _: i32, _: &Vec3, _: i32) {}
}

impl NestsServices for World {
    fn section_of(&mut self, _: ActorIndex) -> i32 {
        self.log("section_of".into());
        self.section
    }
    fn probe_section_floor(&mut self, _: ActorIndex, section: i32, snap: bool) -> bool {
        self.log(format!("probe_section_floor {section} {snap}"));
        true
    }
    fn give_item(&mut self, player: PlayerSlot, item: i32, amount: i32) {
        self.log(format!("give_item {} {item:#x} {amount}", player.0));
    }
    fn has_egg_kind_7(&mut self, _: PlayerSlot) -> bool {
        self.egg_seven
    }
    fn in_multiplayer(&mut self) -> bool {
        self.multiplayer
    }
    fn collected_state(&mut self, item: CollectibleRef) -> i32 {
        self.log(format!(
            "collected_state {} {}",
            item.index, item.category.0
        ));
        self.collected
    }
    fn notes_before_world(&mut self, category: CollectibleCategory, level: LevelId) -> i32 {
        self.log(format!("notes_before_world {} {}", category.0, level.0));
        self.notes_before
    }
    fn current_level(&mut self) -> LevelId {
        self.level
    }
    fn ability_learned(&mut self, ability: AbilityId) -> bool {
        self.log(format!("ability_learned {}", ability.0));
        self.learned.contains(&ability.0)
    }
    fn acquire_shared(&mut self, animation: SharedAnimation) {
        self.log(format!("acquire_shared {}", animation.0));
    }
    fn release_shared(&mut self, animation: SharedAnimation) {
        self.log(format!("release_shared {}", animation.0));
    }
    fn apply_shared(&mut self, _: ActorIndex, animation: SharedAnimation, model: AssetRef) {
        self.log(format!("apply_shared {} {}", animation.0, model.0));
    }
    fn reset_activity_radius(&mut self, _: ActorIndex, everywhere: bool) {
        self.log(format!("reset_activity_radius {everywhere}"));
    }
    fn draw_nest_model(&mut self, _: ActorIndex, yaw: f32, alpha: u8) -> bool {
        self.log(format!("draw_nest_model {yaw} {alpha}"));
        self.drawn
    }
    fn draw_with_message_setup(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        let (mode, alpha) = {
            let this = self.framework.actors.get(actor);
            (this.presentation.render_mode(), this.alpha())
        };
        self.log(format!("draw_with_message_setup {mode} {alpha}"));
    }
    fn clear_part_selectors(&mut self) {
        self.log("clear_part_selectors".into());
    }
    fn set_part_selector(&mut self, part: i32, value: i32) {
        self.log(format!("set_part_selector {part} {value}"));
    }
}

fn state_of(world: &mut World) -> Nest {
    *local::<World, Nest>(world, A)
}

fn touch(world: &mut World) -> i32 {
    on_message(world, A, Message::TOUCHED, TOUCHER_WORD)
}

#[test]
fn the_value_of_a_nest_type_is_the_amount_of_its_row_and_an_unknown_id_is_worth_nothing() {
    let data = nests_data();
    for (marker, _, _, _, _, _, amount, _) in TABLE {
        if marker >= 0 {
            assert_eq!(nest_value(&data, i32::from(marker)), amount, "{marker:#x}");
        }
    }
    assert_eq!(nest_value(&data, 0x1D9), 5);
    assert_eq!(nest_value(&data, 0x1DA), 20);
    assert_eq!(nest_value(&data, 0x1D7), 0);
    assert_eq!(nest_value(&data, 0), 0);
    assert_eq!(nest_value(&data, -1), 0);
    assert_eq!(nest_value(&data, 0x1_0000 + 0x1CE), 0);
}

#[test]
fn the_egg_and_feather_kinds_are_told_apart_by_their_ids() {
    for id in [0x1C8, 0x1C9, 0x1CA, 0x1CB, 0x1CC, 0x1CD, 0x2B8, 0x1E9] {
        assert!(is_egg_kind(ActorId(id)), "{id:#x}");
        assert!(!is_feather_kind(ActorId(id)), "{id:#x}");
    }
    for id in [0x1CE, 0x1CF, 0x4A6] {
        assert!(is_feather_kind(ActorId(id)), "{id:#x}");
        assert!(!is_egg_kind(ActorId(id)), "{id:#x}");
    }
    for id in [0x1C7, 0x1D0, 0x1D7, 0x1D8, 0x2B7, 0x2B9, 0x4A5, 0x4A7, 0] {
        assert!(
            !is_egg_kind(ActorId(id)) && !is_feather_kind(ActorId(id)),
            "{id:#x}"
        );
    }
}

#[test]
fn the_first_update_finds_the_row_of_the_marker_kind_and_places_the_nest_in_its_section() {
    for (row, &(marker, ..)) in TABLE.iter().enumerate() {
        if marker < 0 {
            continue;
        }
        let mut world = nest_of(BLUE_EGG_NEST, marker as u32, 0x32, 1);
        set_up(&mut world, A);
        assert_eq!(state_of(&mut world).row, row as u32, "{marker:#x}");
        assert_eq!(world.take(), ["section_of"]);
    }
    let mut world = nest_of(BLUE_EGG_NEST, 0x1CE, 0x32, 1);
    world.section = 3;
    set_up(&mut world, A);
    assert_eq!(state_of(&mut world).section, 3);
    assert_eq!(world.take(), ["section_of", "probe_section_floor 3 false"]);
    let mut world = nest_of(BLUE_EGG_NEST, 0x1CE, 0x32, 1);
    world.section = 0;
    set_up(&mut world, A);
    assert_eq!(world.take(), ["section_of", "probe_section_floor 0 false"]);
}

#[test]
fn a_marker_kind_without_a_row_deletes_the_nest() {
    for kind in [0, 0x1CD, 0x1D7, 0x3FF, 0x1DB] {
        let mut world = nest_of(BLUE_EGG_NEST, kind, 0x32, 1);
        set_up(&mut world, A);
        assert_eq!(world.take(), ["mark_for_deletion 0"], "{kind:#x}");
    }
}

#[test]
fn the_special_nest_hides_at_once_for_a_player_with_the_egg_kind_7_outside_multiplayer() {
    for (multiplayer, egg_seven, hidden) in [
        (false, true, true),
        (false, false, false),
        (true, true, false),
        (true, false, false),
    ] {
        let mut world = nest_of(SPECIAL_NEST, 0x1D4, 0x32, 1);
        world.multiplayer = multiplayer;
        world.egg_seven = egg_seven;
        special_first_update(&mut world, A);
        let calls = world.take();
        assert_eq!(calls.contains(&"start_state 4".to_string()), hidden);
        assert_eq!(calls.contains(&"set_collidable false".to_string()), hidden);
        assert_eq!(state_of(&mut world).row, 10);
    }
}

#[test]
fn a_take_gives_the_sparkle_the_track_and_the_item_to_the_toucher_then_the_text() {
    let mut world = egg(0);
    take(&mut world, A, MarkerId(1));
    assert_eq!(
        world.take(),
        [
            "sparkle 3",
            "start_track 4",
            "give_item 0 0x40 20",
            "flag_is_set 43",
            "first_time_dialog 43 0",
            "mark_marker_for_deletion 0",
        ]
    );
    world.flags_set.push(0x2B);
    take(&mut world, A, MarkerId(1));
    assert!(!world.take().contains(&"first_time_dialog 43 0".to_string()));
}

#[test]
fn a_row_without_sparkle_sound_or_item_gives_nothing() {
    let mut world = nest_of(BLUE_EGG_NEST, 0x1D4, 0x32, 1);
    set_up(&mut world, A);
    world.take();
    take(&mut world, A, MarkerId(1));
    assert_eq!(
        world.take(),
        ["sparkle 5", "start_track 4", "mark_marker_for_deletion 0"]
    );
    let mut world = nest_of(BLUE_EGG_NEST, 0x1D9, 0x32, 1);
    set_up(&mut world, A);
    world.take();
    take(&mut world, A, MarkerId(1));
    assert_eq!(
        world.take(),
        [
            "sparkle 5",
            "start_track 1",
            "flag_is_set 41",
            "first_time_dialog 41 0",
            "mark_marker_for_deletion 0"
        ]
    );
}

#[test]
fn a_variant_nest_hides_for_a_time_of_its_range_and_waits() {
    for (variant, low, high) in [(1, 10.0, 15.0), (2, 20.0, 30.0), (3, 45.0, 60.0)] {
        let mut world = egg(variant);
        world.floats.push_back(12.5);
        world.actor().territory.set_kind_state(7);
        world.actor().lifecycle.set_visible(true);
        take(&mut world, A, MarkerId(1));
        let calls = world.take();
        assert_eq!(
            calls[3..],
            [
                "flag_is_set 43".to_string(),
                "first_time_dialog 43 0".to_string(),
                format!("next_float_in {low} {high}"),
                "set_collidable false".to_string(),
                "reset_activity_radius true".to_string(),
                "start_state 4".to_string(),
            ]
        );
        assert_eq!(world.actor().timer, 12.5);
        assert!(!world.actor().lifecycle.visible());
        assert!(world.actor().activity.active());
        assert_eq!(state_of(&mut world).saved_state, 7);
        assert_eq!(state_of(&mut world).phase, 0);
    }
}

#[test]
fn variants_below_and_above_the_three_delete_the_marker() {
    for variant in [0u32, 4, 5, 100] {
        let mut world = egg(variant);
        take(&mut world, A, MarkerId(1));
        assert_eq!(
            world.take().last().map(String::as_str),
            Some("mark_marker_for_deletion 0"),
            "{variant}"
        );
    }
    let mut world = nest_of(BLUE_EGG_NEST, 0x1CE, 0x31, 1);
    set_up(&mut world, A);
    take(&mut world, A, MarkerId(1));
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 0")
    );
}

#[test]
fn a_nest_that_cycles_goes_to_the_hidden_phase_after_a_variant_take() {
    let mut world = egg(1);
    world.floats.push_back(11.0);
    world.actor().lifecycle.set_kind_latch(true);
    take(&mut world, A, MarkerId(1));
    assert_eq!(state_of(&mut world).phase, 2);
    let mut world = egg(1);
    world.floats.push_back(11.0);
    take(&mut world, A, MarkerId(1));
    assert_eq!(state_of(&mut world).phase, 0);
}

#[test]
fn hiding_keeps_the_state_and_reappearing_brings_it_back() {
    let mut world = egg(1);
    world.actor().territory.set_kind_state(6);
    world.actor().lifecycle.set_visible(true);
    hide(&mut world, A);
    assert_eq!(world.take(), ["set_collidable false", "start_state 4"]);
    assert!(!world.actor().lifecycle.visible());
    assert_eq!(state_of(&mut world).saved_state, 6);
    world.actor().set_active(true);
    reappear(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "reset_activity_radius false",
            "set_collidable true",
            "start_state 6"
        ]
    );
    assert!(world.actor().lifecycle.visible());
    assert!(!world.actor().activity.active());
    assert_eq!(world.actor().alpha(), 0);
    assert_eq!(world.actor().presentation.fade_state(), FadeState::In);
}

#[test]
fn a_take_and_hide_gives_the_reward_then_hides() {
    let mut world = egg(1);
    take_and_hide(&mut world, A, MarkerId(1));
    assert_eq!(
        world.take(),
        [
            "sparkle 3",
            "start_track 4",
            "give_item 0 0x40 20",
            "set_collidable false",
            "start_state 4"
        ]
    );
}

#[test]
fn a_waiting_nest_counts_its_time_down_and_reappears_when_it_runs_out() {
    let mut world = egg(1);
    world.actor().territory.set_kind_state(4);
    world.actor().timer = 0.75;
    update(&mut world, A);
    assert_eq!(world.actor().timer, 0.25);
    assert!(world.take().is_empty());
    update(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "reset_activity_radius false",
            "set_collidable true",
            "start_state 0"
        ]
    );
    let mut other = egg(1);
    other.actor().territory.set_kind_state(3);
    other.actor().timer = 0.1;
    update(&mut other, A);
    assert_eq!(other.actor().timer, 0.1);
    assert!(other.take().is_empty());
}

#[test]
fn a_touch_by_a_player_that_may_not_collect_is_not_taken() {
    let mut world = egg(0);
    world.may_collect = false;
    assert_eq!(touch(&mut world), 0);
    assert!(world.take().is_empty());
}

#[test]
fn a_touch_takes_the_nest_by_its_marker_kind() {
    let mut world = egg(0);
    assert_eq!(touch(&mut world), 1);
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("mark_marker_for_deletion 0")
    );
    let mut world = egg(2);
    world.floats.push_back(21.0);
    assert_eq!(touch(&mut world), 1);
    assert!(world.take().contains(&"start_state 4".to_string()));
}

#[test]
fn a_touch_of_a_note_collects_it_in_the_registry_and_deletes_the_nest() {
    for kind in [0x1D9, 0x1DA] {
        let mut world = nest_of(NOTE_NEST, kind, 51, 2);
        set_up(&mut world, A);
        local_note(&mut world, 105);
        world.take();
        assert_eq!(touch(&mut world), 1);
        let calls = world.take();
        assert_eq!(
            &calls[calls.len() - 2..],
            ["mark_collected 105 6", "mark_for_deletion 0"]
        );
    }
}

fn local_note(world: &mut World, note: u32) {
    crate::kind::local_mut::<World, Nest>(world, A).note = note;
}

#[test]
fn the_touch_of_the_yaw_nest_sends_the_yaw_then_takes_or_hides_by_its_variant() {
    let mut world = nest_of(SPECIAL_NEST, 0x1D4, 0x32, 1);
    set_up(&mut world, A);
    world.actor().rotation.y = 33.0;
    world.take();
    assert_eq!(touch(&mut world), 1);
    let calls = world.take();
    assert_eq!(calls[0], "send_interrupt_with_value 0 0x5f 33");
    assert_eq!(
        calls.last().map(String::as_str),
        Some("mark_marker_for_deletion 0")
    );
    let mut world = nest_of(SPECIAL_NEST, 0x1D4, 0x33, 1);
    set_up(&mut world, A);
    world.take();
    assert_eq!(touch(&mut world), 1);
    let calls = world.take();
    assert_eq!(calls[0], "send_interrupt_with_value 0 0x5f 0");
    assert_eq!(
        &calls[calls.len() - 2..],
        ["set_collidable false", "start_state 4"]
    );
}

#[test]
fn the_pre_draw_gives_the_egg_kinds_the_first_shared_animation_and_the_feathers_the_second() {
    for (id, animation) in [
        (0x1C8, Some(0)),
        (0x1CD, Some(0)),
        (0x2B8, Some(0)),
        (0x1E9, Some(0)),
        (0x1CE, Some(1)),
        (0x1CF, Some(1)),
        (0x4A6, Some(1)),
        (0x1D7, None),
        (0x1D8, None),
    ] {
        let mut world = nest_of(ActorId(id), 0x1CE, 0x32, 1);
        assert_eq!(on_message(&mut world, A, Message::PRE_DRAW, 0x85C), 1);
        match animation {
            Some(animation) => assert_eq!(world.take(), [format!("apply_shared {animation} 2140")]),
            None => assert!(world.take().is_empty()),
        }
        assert_eq!(on_message(&mut world, A, Message::RESOURCES_ACQUIRED, 0), 1);
        match animation {
            Some(animation) => assert_eq!(world.take(), [format!("acquire_shared {animation}")]),
            None => assert!(world.take().is_empty()),
        }
        assert_eq!(on_message(&mut world, A, Message::RESOURCES_RELEASED, 0), 1);
        match animation {
            Some(animation) => assert_eq!(world.take(), [format!("release_shared {animation}")]),
            None => assert!(world.take().is_empty()),
        }
    }
}

#[test]
fn the_activation_keeps_the_cycling_nests_active_and_makes_the_others_ignore_hits() {
    for (id, stays) in [(0x1C8, false), (0x1E9, true), (0x4A6, true), (0x1D7, false)] {
        let mut world = nest_of(ActorId(id), 0x1CE, 0x32, 1);
        world.actor().set_active(true);
        assert_eq!(on_message(&mut world, A, Message::ACTIVATED, 0), 1);
        assert_eq!(world.actor().activity.active(), stays, "{id:#x}");
        assert_eq!(
            world.actor().lifecycle.ignored_hit_sources_among(0xFFFF),
            0x44
        );
    }
}

#[test]
fn the_reappear_message_brings_the_nest_back_in_state_1_and_other_messages_say_no() {
    let mut world = egg(1);
    world.actor().territory.set_kind_state(5);
    assert_eq!(on_message(&mut world, A, Message::REAPPEAR, 0), 1);
    assert_eq!(world.actor().territory.kind_state(), 1);
    assert_eq!(
        world.take().last().map(String::as_str),
        Some("start_state 1")
    );
    for message in [
        Message::SHOT,
        Message::DIALOG_ENDED,
        Message(0x3F),
        Message(0x75),
        Message(0x77),
    ] {
        assert_eq!(on_message(&mut world, A, message, 0), 0);
    }
    assert!(world.take().is_empty());
}

/// The rows the cycle walks: the eggs 0..=4, then the feathers 6..=7.
#[test]
fn the_next_learned_row_walks_the_group_to_the_next_row_with_a_learned_ability() {
    let eggs = [49, 44, 45, 47, 46];
    for row in 0..5 {
        for learned in 0..32u32 {
            let mut world = egg(0);
            world.learned = (0..5)
                .filter(|k| learned & (1 << k) != 0)
                .map(|k| eggs[k])
                .collect();
            let expected = (1..=5)
                .map(|step| (row + step) % 5)
                .find(|&candidate| world.learned.contains(&eggs[candidate]))
                .unwrap_or(row);
            assert_eq!(
                next_learned_row(&mut world, row),
                expected,
                "{row} {learned:#b}"
            );
        }
    }
}

#[test]
fn the_feather_group_needs_no_ability_and_wraps_around_its_separator() {
    let mut world = egg(0);
    assert_eq!(next_learned_row(&mut world, 6), 7);
    assert_eq!(next_learned_row(&mut world, 7), 6);
    assert!(world.take().is_empty());
}

#[test]
fn a_walk_that_never_ends_in_the_original_ends_after_one_step_per_row_and_answers_the_row() {
    // Row 0 is the first of its group: the original comes back to it through the separator without the start
    // test, finds its ability not learned and goes round again for ever.
    let mut world = egg(0);
    assert_eq!(next_learned_row(&mut world, 0), 0);
    let asked = world.take().len();
    assert_eq!(asked, ROWS, "one ask per step, one step per row");
}

#[test]
fn the_walk_asks_each_row_flag_in_turn() {
    let mut world = egg(0);
    world.learned = vec![46];
    assert_eq!(next_learned_row(&mut world, 0), 4);
    assert_eq!(
        world.take(),
        [
            "ability_learned 44",
            "ability_learned 45",
            "ability_learned 47",
            "ability_learned 46"
        ]
    );
}

#[test]
fn a_note_nest_takes_its_number_from_the_level_and_its_variant() {
    for variant in [51, 60, 67] {
        let mut world = nest_of(NOTE_NEST, 0x1D9, variant, 1);
        world.floats.extend([0.0, 600.0, 90.0]);
        world.actor().rotation.y = 17.0;
        note_first_update(&mut world, A);
        let note = state_of(&mut world);
        assert_eq!(note.note, 100 + variant - 50);
        assert_eq!(note.a, 17.0);
        assert_eq!(note.b, 600.0);
        assert_eq!(world.actor().rotation.y, 90.0);
        assert_eq!(
            world.take(),
            [
                "notes_before_world 6 1".to_string(),
                format!("collected_state {} 6", 100 + variant - 50),
                "section_of".to_string(),
                "chance 0.5".to_string(),
                "next_float_in 540 630".to_string(),
                "next_float_in 0 360".to_string(),
            ]
        );
    }
}

#[test]
fn a_note_nest_spins_the_other_way_on_a_chance() {
    let mut world = nest_of(NOTE_NEST, 0x1D9, 51, 1);
    world.floats.extend([1.0, 600.0, 90.0]);
    note_first_update(&mut world, A);
    assert_eq!(state_of(&mut world).b, -600.0);
}

#[test]
fn a_note_nest_with_a_variant_outside_the_range_or_a_collected_note_is_deleted() {
    for variant in [0, 49, 50, 68, 69, 200] {
        let mut world = nest_of(NOTE_NEST, 0x1D9, variant, 1);
        note_first_update(&mut world, A);
        assert_eq!(world.take(), ["mark_for_deletion 0"], "{variant}");
    }
    let mut world = nest_of(NOTE_NEST, 0x1D9, 51, 1);
    world.collected = 1;
    note_first_update(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "notes_before_world 6 1",
            "collected_state 101 6",
            "mark_for_deletion 0"
        ]
    );
}

#[test]
fn a_spinning_note_turns_by_its_speed_and_does_not_stay_active() {
    let mut world = nest_of(NOTE_NEST, 0x1D9, 51, 2);
    crate::kind::local_mut::<World, Nest>(&mut world, A).b = 100.0;
    world.actor().rotation.y = 10.0;
    world.actor().behaviour.set_animates(true);
    world.actor().set_active(true);
    note_update(&mut world, A);
    assert_eq!(world.actor().rotation.y, 60.0);
    assert!(!world.actor().activity.active());
    for (state, animates) in [(1, true), (3, true), (2, false)] {
        let mut world = nest_of(NOTE_NEST, 0x1D9, 51, state);
        crate::kind::local_mut::<World, Nest>(&mut world, A).b = 100.0;
        world.actor().behaviour.set_animates(animates);
        world.actor().set_active(true);
        note_update(&mut world, A);
        assert_eq!(world.actor().rotation.y, 0.0);
        assert!(world.actor().activity.active());
    }
}

#[test]
fn a_note_is_drawn_at_the_yaw_of_its_first_update_and_is_active_on_screen_while_it_spins() {
    for (state, on_screen, active) in [(2, true, true), (2, false, false), (1, true, false)] {
        let mut world = nest_of(NOTE_NEST, 0x1D9, 51, state);
        crate::kind::local_mut::<World, Nest>(&mut world, A).a = 70.0;
        world.actor().rotation.y = 5.0;
        world.actor().activity.set_drawn_this_frame(on_screen);
        world.actor().alpha = 200;
        draw_note(&mut world, A, &mut DisplayList::default());
        assert_eq!(
            world.take(),
            ["draw_nest_model 70 200", "set_standard_draw"]
        );
        assert_eq!(world.actor().activity.active(), active);
    }
    let mut world = nest_of(NOTE_NEST, 0x1D9, 51, 2);
    world.drawn = false;
    world.actor().activity.set_drawn_this_frame(true);
    draw_note(&mut world, A, &mut DisplayList::default());
    assert_eq!(world.take(), ["draw_nest_model 0 0"]);
    assert!(!world.actor().activity.active());
}

/// A cycling egg nest after its first update.
fn cycling() -> World {
    let mut world = nest_of(CYCLING_EGG_NEST, 0x1CE, 0, 1);
    world.floats.push_back(2.0);
    super::cycling_egg_first_update(&mut world, A);
    world.take();
    world
}

#[test]
fn the_first_update_of_a_cycling_nest_sets_its_start_type_and_its_first_wait() {
    let mut world = nest_of(CYCLING_EGG_NEST, 0x1CE, 0, 1);
    world.set_marker_kind(0x3FF);
    world.floats.push_back(2.0);
    super::cycling_egg_first_update(&mut world, A);
    assert_eq!(world.take(), ["section_of", "next_float_in 1 1"]);
    assert_eq!(world.actor().timer, 2.0);
    assert!(world.actor().lifecycle.kind_latch());
    let nest = state_of(&mut world);
    assert_eq!((nest.row, nest.a, nest.b, nest.phase), (0, 1.0, 1.0, 0));
    let mut world = nest_of(CYCLING_FEATHER_NEST, 0x1D5, 0, 1);
    world.set_marker_kind(0);
    world.floats.push_back(2.0);
    super::cycling_feather_first_update(&mut world, A);
    assert_eq!(state_of(&mut world).row, 6);
}

#[test]
fn a_cycling_nest_waits_for_the_fade_and_the_time_before_it_looks_for_the_next_type() {
    let mut world = cycling();
    world.actor().timer = 5.0;
    cycle_update(&mut world, A);
    assert_eq!(world.actor().timer, 4.5);
    assert!(world.take().is_empty());
    world.actor().timer = 0.5;
    world.actor().presentation.set_fade_state(FadeState::Out);
    cycle_update(&mut world, A);
    assert_eq!(world.actor().timer, 0.5);
    for state in [FadeState::In, FadeState::OutAndDelete] {
        world.actor().presentation.set_fade_state(state);
        cycle_update(&mut world, A);
        assert_eq!(world.actor().timer, 0.5);
    }
    assert!(world.take().is_empty());
}

#[test]
fn a_cycling_nest_that_finds_the_next_type_starts_the_cross_fade() {
    let mut world = cycling();
    world.learned = vec![44];
    world.actor().timer = 0.5;
    cycle_update(&mut world, A);
    assert_eq!(world.take(), ["ability_learned 44"]);
    assert_eq!(world.actor().timer, 0.25);
    assert_eq!(world.actor().ids.kind_value(), 1);
    assert_eq!(state_of(&mut world).phase, 1);
    assert_eq!(state_of(&mut world).row, 0);
}

#[test]
fn a_cycling_nest_that_finds_no_other_type_restarts_its_wait() {
    let mut world = cycling();
    // Only the nest's own ability (49) is learned: the walk comes back to its row (with none learned the original
    // never ends on the first row of a group).
    world.learned = vec![49];
    world.actor().timer = 0.5;
    world.floats.push_back(3.0);
    cycle_update(&mut world, A);
    assert!(world.take().contains(&"next_float_in 1 1".to_string()));
    assert_eq!(world.actor().timer, 3.0);
    assert_eq!(state_of(&mut world).phase, 0);
    assert_eq!(state_of(&mut world).row, 0);
}

#[test]
fn the_cross_fade_ends_with_the_new_type_in_the_first_draw_layer() {
    let mut world = cycling();
    {
        let nest = crate::kind::local_mut::<World, Nest>(&mut world, A);
        nest.phase = 1;
    }
    world.actor().ids.set_kind_value(3);
    world.actor().timer = 0.75;
    cycle_update(&mut world, A);
    assert_eq!(world.actor().timer, 0.25);
    assert_eq!(state_of(&mut world).phase, 1);
    world.floats.push_back(4.0);
    cycle_update(&mut world, A);
    let nest = state_of(&mut world);
    assert_eq!((nest.row, nest.phase), (3, 0));
    assert_eq!(world.actor().timer, 4.0);
    let marker_kind = world.framework.markers.get(MarkerId(0)).packed.kind();
    assert_eq!(marker_kind, 0x1D0);
    assert_eq!(
        world
            .framework
            .markers
            .get(MarkerId(0))
            .packed
            .draw_layers()
            .0,
        1
    );
}

#[test]
fn a_hidden_cycling_nest_comes_back_when_its_time_is_out() {
    let mut world = cycling();
    {
        let nest = crate::kind::local_mut::<World, Nest>(&mut world, A);
        nest.phase = 2;
        nest.saved_state = 9;
    }
    world.actor().timer = 0.75;
    cycle_update(&mut world, A);
    assert!(world.take().is_empty());
    world.floats.push_back(3.0);
    cycle_update(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "set_collidable true",
            "reset_activity_radius false",
            "start_state 9",
            "next_float_in 1 1"
        ]
    );
    assert!(world.actor().lifecycle.visible());
    assert_eq!(world.actor().presentation.fade_state(), FadeState::In);
    assert_eq!(state_of(&mut world).phase, 0);
}

#[test]
fn restarting_the_cycle_draws_the_wait_between_the_two_bounds_and_waits_again() {
    let mut world = cycling();
    {
        let nest = crate::kind::local_mut::<World, Nest>(&mut world, A);
        nest.a = 3.0;
        nest.b = 7.0;
        nest.phase = 2;
    }
    world.floats.push_back(5.5);
    restart_cycle(&mut world, A);
    assert_eq!(world.take(), ["next_float_in 3 7"]);
    assert_eq!(world.actor().timer, 5.5);
    assert_eq!(state_of(&mut world).phase, 0);
}

#[test]
fn switching_the_row_sets_the_marker_kind_to_the_rows() {
    let mut world = cycling();
    for row in [0usize, 4, 6, 7, 10, 13] {
        set_row(&mut world, A, row);
        assert_eq!(state_of(&mut world).row, row as u32);
        assert_eq!(
            i32::from(TABLE[row].0),
            world.framework.markers.get(MarkerId(0)).packed.kind() as i32
        );
    }
    set_row(&mut world, A, 5);
    assert_eq!(
        world.framework.markers.get(MarkerId(0)).packed.kind(),
        0x3FF
    );
}

#[test]
fn a_cycling_nest_draws_one_part_and_during_the_cross_fade_two_with_complementary_alphas() {
    let mut world = cycling();
    world.actor().alpha = 77;
    world.actor().rotation.y = 12.0;
    draw_cycling(&mut world, A, &mut DisplayList::default());
    assert_eq!(
        world.take(),
        [
            "draw_nest_model 12 77",
            "clear_part_selectors",
            "set_part_selector 2 1",
            "draw_with_message_setup 0 77"
        ]
    );
    {
        let nest = crate::kind::local_mut::<World, Nest>(&mut world, A);
        nest.phase = 1;
    }
    world.actor().ids.set_kind_value(3);
    world.actor().timer = 0.1;
    draw_cycling(&mut world, A, &mut DisplayList::default());
    assert_eq!(
        world.take(),
        [
            "draw_nest_model 12 77",
            "clear_part_selectors",
            "set_part_selector 2 1",
            "draw_with_message_setup 2 102",
            "clear_part_selectors",
            "set_part_selector 3 1",
            "draw_with_message_setup 1 153",
        ]
    );
    assert_eq!(world.actor().alpha(), 255);
    assert_eq!(world.actor().presentation.render_mode(), 1);
    assert_eq!(world.actor().presentation.fade_state(), FadeState::None);
}

#[test]
fn an_egg_or_feather_nest_that_is_not_drawn_selects_no_part() {
    let mut world = egg(0);
    world.drawn = false;
    super::draw_nest_with_row_part(&mut world, A, &mut DisplayList::default());
    assert_eq!(world.take(), ["draw_nest_model 0 0"]);
    world.drawn = true;
    super::draw_nest_with_row_part(&mut world, A, &mut DisplayList::default());
    assert_eq!(
        world.take(),
        [
            "draw_nest_model 0 0",
            "clear_part_selectors",
            "set_part_selector 2 1",
            "draw_with_message_setup 0 0"
        ]
    );
}

#[test]
fn the_registry_names_all_thirteen_kinds_with_the_original_descriptors() {
    let kinds = super::nest_kinds::<World>();
    let expected = [
        (0x1C8, 0x11E8),
        (0x1C9, 0x1230),
        (0x1CA, 0x1278),
        (0x1CB, 0x12C0),
        (0x1CC, 0x1308),
        (0x1CD, 0x1350),
        (0x2B8, 0x1398),
        (0x1CE, 0x13E0),
        (0x1CF, 0x1428),
        (0x1D7, 0x1470),
        (0x1D8, 0x14B8),
        (0x1E9, 0x1500),
        (0x4A6, 0x1548),
    ];
    assert_eq!(kinds.len(), expected.len());
    for ((id, entry), (actor_id, offset)) in kinds.iter().zip(expected) {
        assert_eq!(id.0, actor_id);
        assert_eq!((entry.info)().actor_id.0, actor_id);
        assert_eq!(entry.data.overlay.0, 191);
        assert_eq!(entry.data.offset, offset);
    }
}

#[test]
fn the_treble_clef_and_the_gold_feather_use_the_kinds_of_their_group() {
    let clef = super::treble_clef_nest_info::<World>();
    let note = super::note_nest_info::<World>();
    assert!(clef.update.is_some() && note.update.is_some());
    assert_eq!(clef.actor_id, TREBLE_CLEF_NEST);
    let gold = super::gold_feather_nest_info::<World>();
    let red = super::red_feather_nest_info::<World>();
    assert_eq!(
        (gold.actor_id, red.actor_id),
        (GOLD_FEATHER_NEST, RED_FEATHER_NEST)
    );
    assert!(gold.on_remove.is_none() && red.on_remove.is_none());
}

#[test]
fn the_unused_names_stay_in_use() {
    let _ = (
        CollectibleCategory::NOTES,
        SoundScriptRef(0),
        take_note::<World>,
    );
    let _ = (CYCLING_FEATHER_NEST, InterruptId(0));
}
