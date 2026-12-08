//! Unit tests of `map_sections`: what the oracle cannot reach (the lagoon's
//! set-up adds sections; G-L7-8, G-L7-9, G-L7-10), the order of the calls and
//! the decisions between two calls of one callee.

use super::*;
use crate::world::scene::Scene;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// A section the lagoon's set-up adds: models, origin, low and high corner.
type SetUpSection = ([i16; 2], Vec3, Vec3, Vec3);

/// A world whose services log each call and answer from scripted tables.
#[derive(Default)]
struct Rec {
    scene: Scene,
    log: Vec<String>,
    map: u16,
    /// The ids that are in the cache.
    in_cache: BTreeSet<u16>,
    /// The ids the cache can give (`cached_asset`, `asset_if_cached`).
    models: BTreeSet<u16>,
    /// Ids that are streaming.
    streaming: BTreeSet<u16>,
    /// The answers of the stream steps, by id.
    stream_done: BTreeSet<u16>,
    /// The answers of `in_cutscene`, in order (false when empty).
    cutscene: VecDeque<bool>,
    /// Models with a texture section / a mesh-group section.
    texture_models: BTreeSet<u32>,
    mesh_models: BTreeSet<u32>,
    visible_spheres: BTreeSet<usize>,
    visible_boxes: BTreeSet<usize>,
    player: Vec3,
    camera: Vec3,
    player_present: bool,
    draw_answers: BTreeMap<usize, bool>,
    /// The sections the lagoon's set-up adds, by part.
    set_up: BTreeMap<u8, Vec<SetUpSection>>,
    next_handle: u32,
}

impl Rec {
    fn new() -> Rec {
        Rec {
            next_handle: 1000,
            ..Rec::default()
        }
    }

    fn sections(&mut self) -> &mut MapSections {
        &mut self.scene.map.sections
    }

    fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    /// Adds `count` sections of known boxes and clears the log.
    fn with_sections(count: usize) -> Rec {
        let mut world = Rec::new();
        world.sections().capacity = count as u8;
        for i in 0..count {
            let base = 100.0 * i as f32;
            add_section(
                &mut world,
                [10 + i as i16, 0],
                &Vec3::new(base, 0.0, 0.0),
                &Vec3::new(base, 0.0, 0.0),
                &Vec3::new(base + 10.0, 10.0, 10.0),
                1.5,
            );
        }
        for i in 0..count {
            world.models.insert(10 + i as u16);
        }
        world.log.clear();
        world
    }

    fn flags(&mut self, index: usize) -> SectionFlags {
        self.sections().records[index].flags
    }
}

fn handle_of(id: u16) -> AssetRef {
    AssetRef(u32::from(id) + 5000)
}

impl SceneState for Rec {
    fn scene(&self) -> &Scene {
        &self.scene
    }

    fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
}

impl JollyRogersLagoonWorld for Rec {
    fn set_up_lagoon_sections(&mut self, part: LagoonPart) {
        self.log.push(format!("set_up({part:?})"));
        let sections = self.set_up.get(&(part as u8)).cloned().unwrap_or_default();
        reserve_sections(self, sections.len() as i32);
        for (models, origin, low, high) in sections {
            add_section(self, models, &origin, &low, &high, 0.0);
        }
    }

    fn run_lagoon_section_hook(&mut self, part: LagoonPart) {
        self.log.push(format!("hook({part:?})"));
    }
}

impl MapSectionsServices for Rec {
    fn asset_in_cache(&mut self, id: u16) -> bool {
        self.log.push(format!("in_cache({id})"));
        self.in_cache.contains(&id)
    }

    fn mark_map_asset(&mut self) {
        self.log.push("mark".into());
    }

    fn cached_asset(&mut self, id: u16) -> Option<AssetRef> {
        self.log.push(format!("cached({id})"));
        self.models.contains(&id).then(|| handle_of(id))
    }

    fn asset_if_cached(&mut self, id: u16) -> Option<AssetRef> {
        self.log.push(format!("if_cached({id})"));
        self.models.contains(&id).then(|| handle_of(id))
    }

    fn adjust_holds_of(&mut self, id: u16, hold: bool) {
        self.log.push(format!("holds({id},{hold})"));
    }

    fn free_entry(&mut self, id: u16) {
        self.log.push(format!("free_entry({id})"));
    }

    fn end_asset_use(&mut self, id: u16) {
        self.log.push(format!("end_use({id})"));
    }

    fn is_streaming(&mut self, id: u16) -> bool {
        self.log.push(format!("streaming({id})"));
        self.streaming.contains(&id)
    }

    fn cancel_stream(&mut self, id: u16) {
        self.log.push(format!("cancel({id})"));
    }

    fn stream_step(&mut self, id: u16) -> bool {
        self.log.push(format!("step({id})"));
        self.stream_done.contains(&id)
    }

    fn texture_slot_of(&mut self, id: u16) -> u8 {
        self.log.push(format!("slot({id})"));
        (id % 4) as u8
    }

    fn has_texture_section(&mut self, model: AssetRef) -> bool {
        self.log.push(format!("has_textures({})", model.0));
        self.texture_models.contains(&model.0)
    }

    fn load_model_textures(&mut self, model: AssetRef) -> Option<TextureBlockRef> {
        self.log.push(format!("load_textures({})", model.0));
        Some(TextureBlockRef(model.0 + 1))
    }

    fn free_textures(&mut self, textures: TextureBlockRef) {
        self.log.push(format!("free_textures({})", textures.0));
    }

    fn has_mesh_group_section(&mut self, model: AssetRef) -> bool {
        self.log.push(format!("has_mesh({})", model.0));
        self.mesh_models.contains(&model.0)
    }

    fn new_mesh_groups(&mut self, model_asset: u16, section: usize) -> Option<MeshGroupsRef> {
        self.log
            .push(format!("new_groups({model_asset},{section})"));
        self.next_handle += 1;
        Some(MeshGroupsRef(self.next_handle))
    }

    fn free_mesh_groups(&mut self, groups: MeshGroupsRef) {
        self.log.push(format!("free_groups({})", groups.0));
    }

    fn remove_mesh_effects(&mut self, groups: MeshGroupsRef) {
        self.log.push(format!("remove_fx({})", groups.0));
    }

    fn create_mesh_effects(&mut self, groups: MeshGroupsRef, host: MeshEffectHost) {
        self.log.push(format!("create_fx({},{})", groups.0, host.0));
    }

    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef {
        self.log.push(format!("vertices({})", model.0));
        VertexBufferRef(model.0 + 2)
    }

    fn set_mesh_group_vertices(&mut self, groups: MeshGroupsRef, vertices: VertexBufferRef) {
        self.log.push(format!("bind({},{})", groups.0, vertices.0));
    }

    fn apply_map_part_selectors(&mut self) {
        self.log.push("selectors".into());
    }

    fn set_render_mode(&mut self, mode: i32) {
        self.log.push(format!("render_mode({mode})"));
    }

    fn set_anim_texture_slot(&mut self, slot: u8) {
        self.log.push(format!("anim_slot({slot})"));
    }

    fn set_texture_block(&mut self, textures: Option<TextureBlockRef>) {
        self.log
            .push(format!("tex_block({:?})", textures.map(|t| t.0)));
    }

    fn set_vertex_block(&mut self, vertices: VertexBufferRef) {
        self.log.push(format!("vtx_block({})", vertices.0));
    }

    fn set_frustum_test(&mut self, on: bool) {
        self.log.push(format!("frustum({on})"));
    }

    fn set_draw_distance(&mut self, distance: f32) {
        self.log.push(format!("distance({distance})"));
    }

    fn select_geometry_table(&mut self, table: i32) {
        self.log.push(format!("table({table})"));
    }

    fn draw_model(&mut self, _list: &mut DisplayList, section: usize, model: AssetRef) -> bool {
        self.log.push(format!("draw({section},{})", model.0));
        self.draw_answers.get(&section).copied().unwrap_or(true)
    }

    fn sphere_is_visible(&mut self, section: usize) -> bool {
        self.log.push(format!("sphere_visible({section})"));
        self.visible_spheres.contains(&section)
    }

    fn box_is_visible(&mut self, section: usize) -> bool {
        self.log.push(format!("box_visible({section})"));
        self.visible_boxes.contains(&section)
    }

    fn player_position(&mut self) -> Vec3 {
        self.log.push("player_position".into());
        self.player
    }

    fn main_player_present(&mut self) -> bool {
        self.log.push("player_present".into());
        self.player_present
    }

    fn camera_position(&mut self) -> Vec3 {
        self.log.push("camera_position".into());
        self.camera
    }

    fn push_control_mask(&mut self, mask: ControlMask) {
        self.log.push(format!("push_mask({:#x})", mask.0));
    }

    fn pop_control_mask(&mut self) {
        self.log.push("pop_mask".into());
    }

    fn in_cutscene(&mut self) -> bool {
        self.log.push("in_cutscene".into());
        self.cutscene.pop_front().unwrap_or(false)
    }

    fn current_map(&mut self) -> MapId {
        self.log.push("current_map".into());
        MapId(self.map)
    }

    fn load_sky(&mut self) {
        self.log.push("load_sky".into());
    }

    fn free_sky(&mut self) {
        self.log.push("free_sky".into());
    }

    fn set_layer_visible(&mut self, layer: MapLayer, visible: i32) {
        self.log.push(format!("layer_visible({layer:?},{visible})"));
    }
}

fn has(log: &[String], text: &str) -> bool {
    log.iter().any(|l| l == text)
}

fn position(log: &[String], text: &str) -> usize {
    log.iter()
        .position(|l| l == text)
        .unwrap_or_else(|| panic!("{text} is not in {log:?}"))
}

// ------------------------------------------------------------------ types

#[test]
fn flags_set_and_clear_single_bits() {
    let mut flags = SectionFlags::default();
    assert!(!flags.has(SectionFlags::DRAWN));
    flags.set(SectionFlags::DRAWN, true);
    flags.set(SectionFlags::WANTED, true);
    assert!(flags.has(SectionFlags::DRAWN) && flags.has(SectionFlags::WANTED));
    assert!(!flags.has(SectionFlags::HOLDS_POINT));
    assert_eq!(flags.0, 0xA000_0000);
    flags.set(SectionFlags::DRAWN, false);
    assert_eq!(flags.0, 0x2000_0000);
    flags.set(SectionFlags::WANTED, false);
    assert_eq!(flags.0, 0);
}

#[test]
fn the_flags_keep_the_original_bit_positions() {
    assert_eq!(SectionFlags::DRAWN, 0x8000_0000);
    assert_eq!(SectionFlags::HOLDS_POINT, 0x4000_0000);
    assert_eq!(SectionFlags::WANTED, 0x2000_0000);
    assert_eq!(SectionFlags::MODEL_HELD, 0x1000_0000);
    assert_eq!(SectionFlags::WANTS_SKY, 0x0800_0000);
    assert_eq!(SectionFlags::WAS_WANTED, 0x0400_0000);
    assert_eq!(SectionFlags::SHOWS_TRANSLUCENT, 0x0100_0000);
}

#[test]
fn the_modes_have_the_originals_values() {
    assert_eq!(SectionMode::Play as u8, 1);
    assert_eq!(SectionMode::Cutscene as u8, 2);
    assert_eq!(SectionMode::Off as u8, 3);
    assert_eq!(SECTIONS_CUTSCENE_MASK, ControlMask(0x77));
    assert_eq!(FAR, 29999.0);
    assert_eq!(SECTION_MARGIN, Vec3::new(50.0, 50.0, 50.0));
    assert_eq!(SECTION_HOST, MeshEffectHost(2));
}

#[test]
fn the_boot_state_is_zero_with_the_mode_off() {
    let boot = MapSections::default();
    assert!(boot.records.is_empty());
    assert_eq!(boot.mode, SectionMode::Off);
    assert_eq!(boot.hook, None);
    assert_eq!(
        (
            boot.capacity,
            boot.current,
            boot.loaded,
            boot.next_sky,
            boot.sky_shown
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(
        (
            boot.sky_wanted,
            boot.next_translucent,
            boot.translucent_visible
        ),
        (0, 0, 0)
    );
    assert_eq!(
        (
            boot.point_mode,
            boot.vertex_set_mask,
            boot.player_placed,
            boot.keep_all
        ),
        (0, 0, 0, 0)
    );
}

// ------------------------------------------------------------------ set-up

#[test]
fn a_section_gets_the_grown_box_and_its_sphere() {
    let mut world = Rec::new();
    world.sections().capacity = 2;
    add_section(
        &mut world,
        [7, -2],
        &Vec3::new(1.0, 2.0, 3.0),
        &Vec3::new(0.0, 0.0, 0.0),
        &Vec3::new(100.0, 200.0, 300.0),
        4.5,
    );
    let record = &world.sections().records[0];
    assert_eq!(record.origin, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(record.low, Vec3::new(-50.0, -50.0, -50.0));
    assert_eq!(record.high, Vec3::new(150.0, 250.0, 350.0));
    assert_eq!(record.centre, Vec3::new(50.0, 100.0, 150.0));
    assert_eq!(record.radius, vec3::distance(&record.centre, &record.low));
    assert_eq!(record.water_level, 4.5);
    assert_eq!(record.neighbours, [0xFF; 4]);
    assert_eq!(record.hidden_links, [0xFF; 4]);
    assert_eq!(record.models, [7, 0xFFFE]);
    assert_eq!(record.textures, [None, None]);
    assert_eq!(record.vertex_sets, [None, None]);
    assert_eq!(
        record.flags,
        SectionFlags(SectionFlags::WANTS_SKY | SectionFlags::SHOWS_TRANSLUCENT)
    );
}

#[test]
fn the_sections_come_in_the_order_they_are_added() {
    let world = Rec::with_sections(3);
    let models: Vec<u16> = world
        .scene
        .map
        .sections
        .records
        .iter()
        .map(|r| r.models[0])
        .collect();
    assert_eq!(models, [10, 11, 12]);
}

#[test]
#[should_panic(expected = "map sections: no room for section 2 (capacity 2)")]
fn adding_past_the_capacity_panics() {
    let mut world = Rec::with_sections(2);
    add_section(
        &mut world,
        [1, 1],
        &Vec3::ZERO,
        &Vec3::ZERO,
        &Vec3::ZERO,
        0.0,
    );
}

#[test]
#[should_panic(expected = "map sections: no room for section 0 (capacity 0)")]
fn adding_without_a_reservation_panics() {
    let mut world = Rec::new();
    add_section(
        &mut world,
        [1, 1],
        &Vec3::ZERO,
        &Vec3::ZERO,
        &Vec3::ZERO,
        0.0,
    );
}

#[test]
fn the_flag_setters_write_bit_zero_of_their_argument() {
    let mut world = Rec::with_sections(2);
    world.sections().records[1].flags = SectionFlags(0);
    set_section_wants_sky(&mut world, 1, 3);
    assert_eq!(world.flags(1).0, SectionFlags::WANTS_SKY);
    set_section_wants_sky(&mut world, 1, 2);
    assert_eq!(world.flags(1).0, 0);
    set_section_shows_translucent(&mut world, 1, 1);
    assert_eq!(world.flags(1).0, SectionFlags::SHOWS_TRANSLUCENT);
    set_section_shows_translucent(&mut world, 1, 4);
    assert_eq!(world.flags(1).0, 0);
    assert_eq!(
        world.flags(0).0,
        SectionFlags::WANTS_SKY | SectionFlags::SHOWS_TRANSLUCENT
    );
}

#[test]
fn two_sections_link_to_each_other_in_their_first_free_slot() {
    let mut world = Rec::with_sections(3);
    link_sections(&mut world, 0, 1);
    link_sections(&mut world, 0, 2);
    let records = &world.sections().records;
    assert_eq!(records[0].neighbours, [1, 2, 0xFF, 0xFF]);
    assert_eq!(records[1].neighbours, [0, 0xFF, 0xFF, 0xFF]);
    assert_eq!(records[2].neighbours, [0, 0xFF, 0xFF, 0xFF]);
}

#[test]
fn a_full_neighbour_list_drops_the_link_and_the_other_side_still_gets_it() {
    let mut world = Rec::with_sections(3);
    world.sections().records[0].neighbours = [1, 1, 1, 1];
    link_sections(&mut world, 0, 2);
    let records = &world.sections().records;
    assert_eq!(records[0].neighbours, [1, 1, 1, 1]);
    assert_eq!(records[2].neighbours, [0, 0xFF, 0xFF, 0xFF]);
}

#[test]
fn linking_a_section_with_itself_fills_two_slots() {
    let mut world = Rec::with_sections(1);
    link_sections(&mut world, 0, 0);
    assert_eq!(world.sections().records[0].neighbours, [0, 0, 0xFF, 0xFF]);
}

#[test]
fn a_reservation_sets_the_capacity_to_the_low_byte() {
    let mut world = Rec::new();
    reserve_sections(&mut world, 0);
    assert_eq!(world.sections().capacity, 0);
    reserve_sections(&mut world, 5);
    assert_eq!(world.sections().capacity, 5);
    reserve_sections(&mut world, 0);
    assert_eq!(world.sections().capacity, 5);
    reserve_sections(&mut world, 0x105);
    assert_eq!(world.sections().capacity, 5);
    reserve_sections(&mut world, 3);
    assert_eq!(world.sections().capacity, 3);
    assert!(world.sections().records.capacity() >= 3);
}

#[test]
fn the_setters_store_the_low_byte() {
    let mut world = Rec::new();
    set_next_sky_and_translucent(&mut world, 0x101, 0x1FF);
    assert_eq!(
        (world.sections().next_sky, world.sections().next_translucent),
        (1, 0xFF)
    );
    set_point_mode(&mut world, 0x102);
    assert_eq!(world.sections().point_mode, 2);
    set_vertex_set_mask(&mut world, 0x1FE);
    assert_eq!(world.sections().vertex_set_mask, 0xFE);
    set_section_hook(&mut world, Some(LagoonPart::Mid));
    assert_eq!(world.sections().hook, Some(LagoonPart::Mid));
    set_section_hook(&mut world, None);
    assert_eq!(world.sections().hook, None);
    refresh_sections(&mut world);
    assert_eq!(world.sections().loaded, 0);
    world.sections().loaded = 1;
    refresh_sections(&mut world);
    assert_eq!(world.sections().loaded, 0);
}

// ------------------------------------------------------------------ init and free

fn lagoon_set_up(world: &mut Rec, part: LagoonPart, count: usize) {
    let sections = (0..count)
        .map(|i| {
            let base = 100.0 * i as f32;
            (
                [20 + i as i16, 30 + i as i16],
                Vec3::new(base, 0.0, 0.0),
                Vec3::new(base, 0.0, 0.0),
                Vec3::new(base + 10.0, 10.0, 10.0),
            )
        })
        .collect();
    for i in 0..count as u16 {
        world.models.extend([20 + i, 30 + i]);
    }
    world.set_up.insert(part as u8, sections);
}

#[test]
fn the_init_resets_the_state_before_asking_for_the_map() {
    let mut world = Rec::new();
    world.map = 7;
    {
        let s = world.sections();
        s.records = vec![MapSection::default(); 2];
        s.capacity = 9;
        s.loaded = 1;
        s.sky_wanted = 0;
        s.translucent_visible = 0;
        s.sky_shown = 0;
        s.mode = SectionMode::Cutscene;
        s.current = 3;
        s.player_placed = 1;
        s.hook = Some(LagoonPart::Top);
        s.next_sky = 4;
        s.next_translucent = 5;
        s.point_mode = 6;
        s.vertex_set_mask = 7;
        s.keep_all = 1;
    }
    init_sections(&mut world);
    let s = world.sections();
    assert!(s.records.is_empty());
    assert_eq!(
        (
            s.capacity,
            s.loaded,
            s.sky_wanted,
            s.translucent_visible,
            s.sky_shown
        ),
        (0, 1, 1, 1, 1)
    );
    assert_eq!(s.mode, SectionMode::Off);
    assert_eq!((s.current, s.player_placed, s.hook), (-1, 0, None));
    assert_eq!(
        (
            s.next_sky,
            s.next_translucent,
            s.point_mode,
            s.vertex_set_mask
        ),
        (0, 0, 0, 0)
    );
    // the original never clears the byte that keeps every section wanted
    assert_eq!(s.keep_all, 1);
    assert_eq!(world.take(), ["current_map", "in_cutscene"]);
}

#[test]
fn the_init_of_another_map_does_not_set_up_sections() {
    let mut world = Rec::new();
    world.map = 0x1AA;
    init_sections(&mut world);
    assert!(!world.log.iter().any(|l| l.starts_with("set_up")));
    assert_eq!(world.sections().keep_all, 0);
    assert_eq!(world.sections().loaded, 1);
    let mut world = Rec::new();
    world.map = 0x1A6;
    init_sections(&mut world);
    assert!(!world.log.iter().any(|l| l.starts_with("set_up")));
}

#[test]
fn the_init_sets_up_each_lagoon_map_by_its_part() {
    for (map, part) in [
        (0x1A7, LagoonPart::Top),
        (0x1A8, LagoonPart::Mid),
        (0x1A9, LagoonPart::Bottom),
    ] {
        let mut world = Rec::new();
        world.map = map;
        lagoon_set_up(&mut world, part, 2);
        init_sections(&mut world);
        let set_ups: Vec<&String> = world
            .log
            .iter()
            .filter(|l| l.starts_with("set_up"))
            .collect();
        assert_eq!(set_ups, [&format!("set_up({part:?})")]);
        assert_eq!(world.sections().records.len(), 2);
        assert_eq!(world.sections().keep_all, 1);
        assert_eq!(world.sections().mode, SectionMode::Play);
    }
}

#[test]
fn the_init_wants_every_section_of_the_lagoon_and_loads_them() {
    let mut world = Rec::new();
    world.map = 0x1A8;
    lagoon_set_up(&mut world, LagoonPart::Mid, 2);
    world.sections().keep_all = 0;
    init_sections(&mut world);
    for i in 0..2 {
        let flags = world.flags(i);
        assert!(!flags.has(SectionFlags::DRAWN));
        assert!(flags.has(SectionFlags::HOLDS_POINT));
        assert!(flags.has(SectionFlags::WANTED));
        assert!(!flags.has(SectionFlags::WAS_WANTED));
    }
    // load_sections(keep_all = 1) held the opaque models of both and made the textures
    assert!(has(&world.log, "holds(20,true)"));
    assert!(has(&world.log, "holds(21,true)"));
    assert!(has(&world.log, "holds(30,true)"));
    assert!(has(&world.log, "holds(31,true)"));
    assert_eq!(world.sections().loaded, 1);
}

#[test]
fn the_init_copies_wanted_to_was_wanted_and_takes_bit_zero_of_keep_all() {
    let mut world = Rec::new();
    world.map = 0x1A9;
    lagoon_set_up(&mut world, LagoonPart::Bottom, 1);
    // the set-up's section starts without the wanted bit; keep_all is set by the init to 1
    init_sections(&mut world);
    assert!(world.flags(0).has(SectionFlags::WANTED));
    assert!(!world.flags(0).has(SectionFlags::WAS_WANTED));
    // a second init: the set-up's new record is wanted by its own flags? no, add clears it
    world.sections().keep_all = 2;
    world.map = 0x1AA;
    world.sections().records = vec![MapSection::default()];
    world.sections().records[0].flags = SectionFlags(SectionFlags::WANTED);
    // another map: the records are dropped by the reset, nothing to copy
    init_sections(&mut world);
    assert!(world.sections().records.is_empty());
}

#[test]
fn the_init_enters_play_mode_through_the_mode_setter() {
    let mut world = Rec::new();
    world.map = 0x1A7;
    lagoon_set_up(&mut world, LagoonPart::Top, 1);
    init_sections(&mut world);
    // the mode was Off: no pop; Play: no push
    assert!(!world.log.iter().any(|l| l.contains("mask")));
    assert_eq!(world.sections().mode, SectionMode::Play);
}

#[test]
fn the_init_without_sections_stays_off() {
    let mut world = Rec::new();
    world.map = 0x1A7;
    lagoon_set_up(&mut world, LagoonPart::Top, 0);
    init_sections(&mut world);
    assert_eq!(world.sections().mode, SectionMode::Off);
}

#[test]
fn the_free_does_nothing_without_sections() {
    let mut world = Rec::new();
    world.sections().mode = SectionMode::Play;
    world.sections().sky_wanted = 0;
    free_sections(&mut world);
    assert!(world.log.is_empty());
    assert_eq!(world.sections().mode, SectionMode::Play);
    assert_eq!(world.sections().sky_wanted, 0);
}

#[test]
fn the_free_runs_for_a_reservation_without_records() {
    let mut world = Rec::new();
    world.sections().capacity = 3;
    world.sections().loaded = 1;
    world.sections().mode = SectionMode::Play;
    free_sections(&mut world);
    let s = world.sections();
    assert_eq!(
        (s.capacity, s.loaded, s.sky_wanted, s.translucent_visible),
        (0, 0, 1, 1)
    );
    assert_eq!(s.mode, SectionMode::Off);
}

#[test]
fn the_free_unloads_every_section_and_drops_the_records() {
    let mut world = Rec::with_sections(2);
    world.sections().mode = SectionMode::Play;
    world.sections().records[0].textures = [Some(TextureBlockRef(7)), None];
    world.sections().records[1].vertex_sets = [None, Some(MeshGroupsRef(8))];
    free_sections(&mut world);
    assert!(has(&world.log, "free_textures(7)"));
    assert!(has(&world.log, "remove_fx(8)"));
    assert!(has(&world.log, "free_groups(8)"));
    // each section is unloaded before its textures are freed, sections in order
    assert!(position(&world.log, "in_cache(10)") < position(&world.log, "free_textures(7)"));
    assert!(position(&world.log, "free_textures(7)") < position(&world.log, "in_cache(11)"));
    let s = world.sections();
    assert!(s.records.is_empty());
    assert_eq!(
        (s.capacity, s.loaded, s.sky_wanted, s.translucent_visible),
        (0, 0, 1, 1)
    );
    assert_eq!(s.mode, SectionMode::Off);
}

#[test]
fn freeing_in_a_cutscene_leaves_the_control_mask_pushed() {
    // G-L7-10 (reproduced): the free sets the mode `Off` without leaving `Cutscene`
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Play;
    world.cutscene.push_back(true);
    update_sections(&mut world);
    assert_eq!(world.sections().mode, SectionMode::Cutscene);
    assert!(has(&world.log, "push_mask(0x77)"));
    world.take();
    free_sections(&mut world);
    assert!(!world.log.iter().any(|l| l == "pop_mask"));
    assert_eq!(world.sections().mode, SectionMode::Off);
    // an init afterwards starts Off and never pops either
    world.map = 0x1A7;
    lagoon_set_up(&mut world, LagoonPart::Top, 1);
    world.take();
    init_sections(&mut world);
    assert!(!world.log.iter().any(|l| l == "pop_mask"));
}

// ------------------------------------------------------------------ the mode

#[test]
fn leaving_the_cutscene_pops_and_entering_it_pushes_the_mask() {
    let mut world = Rec::new();
    world.sections().mode = SectionMode::Play;
    set_section_mode(&mut world, SectionMode::Cutscene);
    assert_eq!(world.take(), ["push_mask(0x77)"]);
    set_section_mode(&mut world, SectionMode::Play);
    assert_eq!(world.take(), ["pop_mask"]);
    set_section_mode(&mut world, SectionMode::Play);
    assert!(world.take().is_empty());
    set_section_mode(&mut world, SectionMode::Off);
    assert!(world.take().is_empty());
    world.sections().mode = SectionMode::Cutscene;
    set_section_mode(&mut world, SectionMode::Cutscene);
    assert_eq!(world.take(), ["pop_mask", "push_mask(0x77)"]);
    set_section_mode(&mut world, SectionMode::Off);
    assert_eq!(world.take(), ["pop_mask"]);
}

// ------------------------------------------------------------------ the update

#[test]
fn the_update_copies_the_next_bytes_and_resets_the_frames_flags() {
    let mut world = Rec::with_sections(2);
    world.sections().mode = SectionMode::Off;
    world.sections().next_sky = 0;
    world.sections().next_translucent = 0;
    world.sections().sky_wanted = 1;
    world.sections().translucent_visible = 1;
    world.sections().keep_all = 0;
    for i in 0..2 {
        world.sections().records[i].flags = SectionFlags(
            SectionFlags::DRAWN
                | SectionFlags::HOLDS_POINT
                | SectionFlags::WANTED
                | SectionFlags::MODEL_HELD,
        );
    }
    world.cutscene.clear();
    update_sections(&mut world);
    assert_eq!(
        (
            world.sections().sky_wanted,
            world.sections().translucent_visible
        ),
        (0, 0)
    );
    for i in 0..2 {
        let flags = world.flags(i);
        assert!(!flags.has(SectionFlags::DRAWN) && !flags.has(SectionFlags::HOLDS_POINT));
        assert!(flags.has(SectionFlags::WAS_WANTED));
        assert!(!flags.has(SectionFlags::WANTED));
    }
}

#[test]
fn the_update_wants_every_section_when_keep_all_is_odd_only() {
    for (keep_all, wanted) in [(0u8, false), (1, true), (2, false), (3, true)] {
        let mut world = Rec::with_sections(1);
        world.sections().mode = SectionMode::Off;
        world.sections().keep_all = keep_all;
        update_sections(&mut world);
        assert_eq!(
            world.flags(0).has(SectionFlags::WANTED),
            wanted,
            "keep_all {keep_all}"
        );
    }
}

#[test]
fn the_play_mode_asks_for_the_cutscene_once_and_places_player_and_camera() {
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Play;
    world.player_present = true;
    update_sections(&mut world);
    let log = world.take();
    assert_eq!(log.iter().filter(|l| *l == "in_cutscene").count(), 2);
    assert!(position(&log, "player_position") < position(&log, "camera_position"));
    assert!(position(&log, "in_cutscene") < position(&log, "player_position"));
}

#[test]
fn a_cutscene_begun_in_play_mode_switches_before_the_placement() {
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Play;
    world.sections().loaded = 1;
    world.cutscene.extend([true, true]);
    update_sections(&mut world);
    let log = world.take();
    assert_eq!(world.sections().mode, SectionMode::Cutscene);
    assert!(has(&log, "push_mask(0x77)"));
    // the cutscene mode does not place anything and clears `loaded`
    assert!(!has(&log, "player_position") && !has(&log, "camera_position"));
    assert_eq!(world.sections().loaded, 0);
}

#[test]
fn a_cutscene_that_ended_switches_back_to_play_before_the_placement() {
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Cutscene;
    world.cutscene.push_back(false);
    update_sections(&mut world);
    let log = world.take();
    assert_eq!(world.sections().mode, SectionMode::Play);
    assert!(position(&log, "pop_mask") < position(&log, "player_position"));
}

#[test]
fn the_cutscene_mode_stays_while_the_cutscene_runs() {
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Cutscene;
    world.sections().loaded = 1;
    world.cutscene.extend([true, true]);
    update_sections(&mut world);
    let log = world.take();
    assert_eq!(world.sections().mode, SectionMode::Cutscene);
    assert!(!has(&log, "pop_mask") && !has(&log, "push_mask(0x77)"));
    assert_eq!(world.sections().loaded, 0);
}

#[test]
fn the_off_mode_places_nothing_and_leaves_loaded_alone() {
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Off;
    world.sections().loaded = 1;
    update_sections(&mut world);
    let log = world.take();
    assert!(!has(&log, "player_position") && !has(&log, "camera_position"));
    assert_eq!(world.sections().loaded, 1);
    assert!(!log.iter().any(|l| l == "in_cutscene"));
}

#[test]
fn the_hook_runs_after_the_placement_and_before_the_unloads() {
    let mut world = Rec::with_sections(2);
    world.sections().mode = SectionMode::Play;
    world.sections().hook = Some(LagoonPart::Bottom);
    world.sections().loaded = 1;
    update_sections(&mut world);
    let log = world.take();
    assert!(position(&log, "camera_position") < position(&log, "hook(Bottom)"));
    assert!(position(&log, "hook(Bottom)") < position(&log, "in_cache(10)"));
    world.sections().hook = None;
    update_sections(&mut world);
    assert!(!world.log.iter().any(|l| l.starts_with("hook")));
}

#[test]
fn the_unwanted_sections_are_unloaded_and_the_wanted_ones_keep_their_models() {
    let mut world = Rec::with_sections(2);
    world.sections().mode = SectionMode::Off;
    world.sections().keep_all = 0;
    world.sections().loaded = 1;
    update_sections(&mut world);
    // neither section is wanted (keep_all 0, Off mode places nothing): both unloaded
    assert!(has(&world.log, "in_cache(10)") && has(&world.log, "in_cache(11)"));
    assert!(!has(&world.log, "step(10)"));
}

#[test]
fn a_loaded_frame_streams_and_an_unloaded_one_loads() {
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Off;
    world.sections().keep_all = 1;
    world.sections().loaded = 0;
    update_sections(&mut world);
    assert!(has(&world.log, "mark"), "{:?}", world.log);
    assert!(!has(&world.log, "step(10)"));
    assert_eq!(world.sections().loaded, 1);
    world.take();
    update_sections(&mut world);
    assert!(has(&world.log, "in_cache(10)") && has(&world.log, "step(10)"));
    assert!(!has(&world.log, "mark"));
}

#[test]
fn the_load_asks_with_the_keep_all_byte() {
    let mut world = Rec::with_sections(1);
    world.sections().mode = SectionMode::Off;
    world.sections().keep_all = 2;
    world.sections().loaded = 0;
    update_sections(&mut world);
    // bit 0 of 2 is 0: the section is not wanted, but the whole byte loads everything
    assert!(has(&world.log, "mark"));
    assert!(has(&world.log, "holds(10,true)"));
}

#[test]
fn the_vertex_sets_of_the_wanted_sections_follow_the_opaque_model_of_the_cache() {
    let mut world = Rec::with_sections(2);
    world.sections().mode = SectionMode::Off;
    world.sections().keep_all = 1;
    world.sections().loaded = 1;
    world.models.insert(10);
    world.models.insert(11);
    update_sections(&mut world);
    assert!(has(&world.log, "if_cached(10)") && has(&world.log, "if_cached(11)"));
    // sync with the model of the cache, so the sets are bound when they exist
    world.take();
    world.sections().records[0].vertex_sets[0] = Some(MeshGroupsRef(77));
    update_sections(&mut world);
    assert!(has(&world.log, "bind(77,5012)"), "{:?}", world.log);
    world.models.remove(&10);
    world.take();
    update_sections(&mut world);
    assert!(has(&world.log, "remove_fx(77)"));
    assert_eq!(world.sections().records[0].vertex_sets[0], None);
}

// ------------------------------------------------------------------ the textures and models

#[test]
fn a_section_without_textures_loads_them_when_the_model_has_a_texture_section() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 11];
    world.models.extend([10, 11]);
    world.texture_models.insert(handle_of(10).0);
    load_section_textures(&mut world, 0);
    assert_eq!(
        world.take(),
        [
            "cached(10)",
            "has_textures(5010)",
            "load_textures(5010)",
            "free_entry(10)",
            "cached(11)",
            "has_textures(5011)",
            "free_entry(11)",
        ]
    );
    assert_eq!(
        world.sections().records[0].textures,
        [Some(TextureBlockRef(5011)), None]
    );
}

#[test]
fn textures_that_exist_are_not_loaded_again_and_a_missing_model_id_is_skipped() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 0];
    world.sections().records[0].textures = [Some(TextureBlockRef(1)), None];
    load_section_textures(&mut world, 0);
    assert!(world.take().is_empty());
    world.sections().records[0].textures = [None, None];
    world.models.insert(10);
    load_section_textures(&mut world, 0);
    assert!(has(&world.log, "cached(10)"));
    assert!(!has(&world.log, "cached(0)"));
}

#[test]
#[should_panic(expected = "map sections: model 10 of section 0 not in the cache")]
fn a_model_the_cache_does_not_give_panics_in_the_textures() {
    let mut world = Rec::with_sections(1);
    world.models.clear();
    load_section_textures(&mut world, 0);
}

#[test]
#[should_panic(expected = "map sections: model 11 of section 1 not in the cache")]
fn a_translucent_model_the_cache_does_not_give_panics_in_the_textures() {
    let mut world = Rec::with_sections(2);
    world.sections().records[1].models = [0, 11];
    world.models.remove(&11);
    load_section_textures(&mut world, 1);
}

#[test]
fn the_textures_of_a_section_are_freed_and_cleared() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].textures = [Some(TextureBlockRef(3)), Some(TextureBlockRef(4))];
    free_section_textures(&mut world, 0);
    assert_eq!(world.take(), ["free_textures(3)", "free_textures(4)"]);
    assert_eq!(world.sections().records[0].textures, [None, None]);
    free_section_textures(&mut world, 0);
    assert!(world.take().is_empty());
}

#[test]
fn unloading_a_section_releases_its_models_stream_and_vertex_sets() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 11];
    world.sections().records[0].flags = SectionFlags(
        SectionFlags::DRAWN
            | SectionFlags::WANTED
            | SectionFlags::MODEL_HELD
            | SectionFlags::WANTS_SKY,
    );
    world.sections().records[0].vertex_sets = [Some(MeshGroupsRef(5)), Some(MeshGroupsRef(6))];
    world.in_cache.extend([10, 11]);
    world.streaming.insert(10);
    unload_section(&mut world, 0);
    assert_eq!(
        world.take(),
        [
            "holds(10,false)",
            "in_cache(10)",
            "free_entry(10)",
            "in_cache(11)",
            "holds(11,false)",
            "free_entry(11)",
            "streaming(10)",
            "cancel(10)",
            "remove_fx(5)",
            "free_groups(5)",
            "remove_fx(6)",
            "free_groups(6)",
        ]
    );
    let record = &world.sections().records[0];
    assert_eq!(record.flags.0, SectionFlags::WANTS_SKY);
    assert_eq!(record.vertex_sets, [None, None]);
}

#[test]
fn unloading_a_section_without_a_held_model_or_translucent_model_skips_them() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 0];
    unload_section(&mut world, 0);
    assert_eq!(world.take(), ["in_cache(10)", "streaming(10)"]);
    world.sections().records[0].models = [10, 11];
    unload_section(&mut world, 0);
    assert_eq!(
        world.take(),
        ["in_cache(10)", "in_cache(11)", "streaming(10)"]
    );
}

#[test]
fn unload_all_unloads_then_frees_the_textures_of_each_section_in_order() {
    let mut world = Rec::with_sections(2);
    world.sections().records[0].textures = [Some(TextureBlockRef(3)), None];
    world.sections().records[1].textures = [None, Some(TextureBlockRef(4))];
    unload_all_sections(&mut world);
    let log = world.take();
    assert!(position(&log, "in_cache(10)") < position(&log, "free_textures(3)"));
    assert!(position(&log, "free_textures(3)") < position(&log, "in_cache(11)"));
    assert!(position(&log, "in_cache(11)") < position(&log, "free_textures(4)"));
}

#[test]
fn the_load_holds_the_wanted_opaque_models_and_marks_them_held() {
    let mut world = Rec::with_sections(3);
    world.sections().records[0]
        .flags
        .set(SectionFlags::WANTED, true);
    world.sections().records[1].models = [11, 21];
    world.models.insert(21);
    world.sections().records[1]
        .flags
        .set(SectionFlags::WANTED, true);
    world.in_cache.insert(10);
    load_sections(&mut world, 0);
    let log = world.take();
    // section 0: cached already: nothing; section 1: both models loaded and held; section 2 unwanted
    assert!(!has(&log, "holds(10,true)"));
    assert!(has(&log, "holds(11,true)") && has(&log, "holds(21,true)"));
    assert!(!has(&log, "holds(12,true)"));
    assert!(world.flags(1).has(SectionFlags::MODEL_HELD));
    assert!(!world.flags(0).has(SectionFlags::MODEL_HELD));
    assert!(!world.flags(2).has(SectionFlags::MODEL_HELD));
    assert_eq!(world.sections().loaded, 1);
}

#[test]
fn the_translucent_model_is_held_without_the_flag() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [0, 21];
    world.models.insert(21);
    world.sections().records[0]
        .flags
        .set(SectionFlags::WANTED, true);
    load_sections(&mut world, 0);
    assert!(has(&world.log, "holds(21,true)"));
    assert!(!world.flags(0).has(SectionFlags::MODEL_HELD));
}

#[test]
fn load_all_loads_the_unwanted_sections_too() {
    let mut world = Rec::with_sections(2);
    load_sections(&mut world, 1);
    assert!(has(&world.log, "holds(10,true)") && has(&world.log, "holds(11,true)"));
    assert!(world.flags(0).has(SectionFlags::MODEL_HELD));
}

#[test]
fn a_load_during_a_cutscene_does_not_mark_the_sections_loaded() {
    let mut world = Rec::with_sections(1);
    world.cutscene.push_back(true);
    load_sections(&mut world, 1);
    assert_eq!(world.sections().loaded, 0);
}

#[test]
fn the_load_makes_the_textures_of_every_section_and_asks_the_cutscene_last() {
    let mut world = Rec::with_sections(2);
    world.models.extend([10, 11]);
    load_sections(&mut world, 0);
    let log = world.take();
    assert!(has(&log, "cached(10)") && has(&log, "cached(11)"));
    assert_eq!(log.last().unwrap(), "in_cutscene");
}

#[test]
fn streaming_holds_the_models_that_arrive_and_hides_those_that_do_not() {
    let mut world = Rec::with_sections(3);
    for i in 0..3 {
        world.sections().records[i].flags =
            SectionFlags(SectionFlags::DRAWN | SectionFlags::HOLDS_POINT | SectionFlags::WANTED);
    }
    world.sections().records[2]
        .flags
        .set(SectionFlags::WANTED, false);
    world.in_cache.insert(12);
    world.stream_done.insert(10);
    stream_sections(&mut world);
    let log = world.take();
    assert_eq!(
        log,
        [
            "in_cache(10)",
            "step(10)",
            "cached(10)",
            "holds(10,true)",
            "in_cache(11)",
            "step(11)"
        ]
    );
    assert!(world.flags(0).has(SectionFlags::MODEL_HELD));
    assert!(
        world.flags(0).has(SectionFlags::DRAWN) && world.flags(0).has(SectionFlags::HOLDS_POINT)
    );
    assert!(
        !world.flags(1).has(SectionFlags::DRAWN) && !world.flags(1).has(SectionFlags::HOLDS_POINT)
    );
    assert!(world.flags(1).has(SectionFlags::WANTED));
    assert!(world.flags(2).has(SectionFlags::DRAWN));
}

// ------------------------------------------------------------------ the vertex sets

#[test]
fn without_a_model_the_vertex_sets_are_freed_and_cleared() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].vertex_sets = [Some(MeshGroupsRef(5)), None];
    sync_vertex_sets(&mut world, 0, None);
    assert_eq!(world.take(), ["remove_fx(5)", "free_groups(5)"]);
    assert_eq!(world.sections().records[0].vertex_sets, [None, None]);
}

#[test]
fn a_layer_with_a_model_and_a_mask_bit_gets_a_vertex_set_with_effects() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 11];
    world.sections().vertex_set_mask = 0b11;
    world.models.insert(11);
    world.mesh_models.extend([5000, 5011]);
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
    let log = world.take();
    assert_eq!(
        log,
        [
            "has_mesh(5000)",
            "new_groups(10,0)",
            "create_fx(1001,2)",
            "cached(11)",
            "has_mesh(5011)",
            "new_groups(11,0)",
            "create_fx(1002,2)",
            "vertices(5000)",
            "bind(1001,5002)",
            "cached(11)",
            "vertices(5011)",
            "bind(1002,5013)",
        ]
    );
}

#[test]
fn the_mask_bit_and_the_model_decide_which_layers_get_a_set() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 11];
    world.sections().vertex_set_mask = 0b10;
    world.models.insert(11);
    world.mesh_models.extend([5000, 5011]);
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
    assert!(!has(&world.log, "new_groups(10,0)"));
    assert!(has(&world.log, "new_groups(11,0)"));
    world.sections().records[0].vertex_sets = [None, None];
    world.sections().records[0].models = [10, 0];
    world.take();
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
    assert!(!world.log.iter().any(|l| l.starts_with("new_groups")));
    world.sections().vertex_set_mask = 0b01;
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
    assert!(has(&world.log, "new_groups(10,0)"));
}

#[test]
fn a_model_without_a_mesh_group_section_leaves_the_layer_without_a_set() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 0];
    world.sections().vertex_set_mask = 1;
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
    assert_eq!(world.take(), ["has_mesh(5000)"]);
    assert_eq!(world.sections().records[0].vertex_sets, [None, None]);
}

#[test]
fn a_layer_that_has_its_set_is_not_given_another() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 0];
    world.sections().records[0].vertex_sets = [Some(MeshGroupsRef(9)), None];
    world.sections().vertex_set_mask = 1;
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
    assert_eq!(world.take(), ["vertices(5000)", "bind(9,5002)"]);
}

#[test]
#[should_panic(expected = "map sections: model 11 of section 0 not in the cache")]
fn the_translucent_layer_without_a_cached_model_panics_in_the_sync() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 11];
    world.sections().vertex_set_mask = 0b10;
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
}

#[test]
#[should_panic(expected = "map sections: model 11 of section 0 not in the cache")]
fn binding_the_translucent_set_without_a_cached_model_panics() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].models = [10, 11];
    world.sections().records[0].vertex_sets = [None, Some(MeshGroupsRef(9))];
    sync_vertex_sets(&mut world, 0, Some(AssetRef(5000)));
}

// ------------------------------------------------------------------ the placement

#[test]
fn the_box_test_draws_the_section_and_its_neighbours() {
    let mut world = Rec::with_sections(3);
    world.sections().records[0].neighbours = [1, 0xFF, 2, 0xFF];
    let inside = Vec3::new(5.0, 5.0, 5.0);
    assert_eq!(enter_section_box(&mut world, 0, &inside), Some(0));
    assert!(
        world
            .flags(0)
            .has(SectionFlags::DRAWN | SectionFlags::HOLDS_POINT | SectionFlags::WANTED)
    );
    // the neighbour list ends at the first free slot
    assert!(world.flags(1).has(SectionFlags::DRAWN) && world.flags(1).has(SectionFlags::WANTED));
    assert!(!world.flags(1).has(SectionFlags::HOLDS_POINT));
    assert!(!world.flags(2).has(SectionFlags::DRAWN) && !world.flags(2).has(SectionFlags::WANTED));
}

#[test]
fn the_box_test_fails_outside_the_box_or_the_sphere() {
    let mut world = Rec::with_sections(1);
    world.sections().records[0].flags = SectionFlags(0);
    assert_eq!(
        enter_section_box(&mut world, 0, &Vec3::new(500.0, 5.0, 5.0)),
        None
    );
    assert_eq!(world.flags(0).0, 0);
    // inside the box but outside a shrunken sphere
    world.sections().records[0].radius = 1.0;
    assert_eq!(
        enter_section_box(&mut world, 0, &Vec3::new(45.0, 5.0, 5.0)),
        None
    );
    assert_eq!(world.flags(0).0, 0);
    // on the box's face: the test is strict
    world.sections().records[0].radius = 1000.0;
    let low = world.sections().records[0].low;
    assert_eq!(
        enter_section_box(&mut world, 0, &Vec3::new(low.x, 0.0, 0.0)),
        None
    );
}

#[test]
fn the_sky_and_translucent_wishes_of_an_entered_section_are_raised() {
    let mut world = Rec::with_sections(1);
    world.sections().sky_wanted = 0;
    world.sections().translucent_visible = 0;
    world.sections().records[0].flags = SectionFlags(0);
    enter_section_box(&mut world, 0, &Vec3::new(5.0, 5.0, 5.0));
    assert_eq!(
        (
            world.sections().sky_wanted,
            world.sections().translucent_visible
        ),
        (0, 0)
    );
    world.sections().records[0].flags = SectionFlags(SectionFlags::WANTS_SKY);
    enter_section_box(&mut world, 0, &Vec3::new(5.0, 5.0, 5.0));
    assert_eq!(
        (
            world.sections().sky_wanted,
            world.sections().translucent_visible
        ),
        (1, 0)
    );
    world.sections().sky_wanted = 0;
    world.sections().records[0].flags = SectionFlags(SectionFlags::SHOWS_TRANSLUCENT);
    enter_section_box(&mut world, 0, &Vec3::new(5.0, 5.0, 5.0));
    assert_eq!(
        (
            world.sections().sky_wanted,
            world.sections().translucent_visible
        ),
        (0, 1)
    );
}

#[test]
fn the_sphere_test_holds_the_point_and_wants_the_section() {
    let mut world = Rec::with_sections(2);
    world.sections().records[0].flags = SectionFlags(0);
    assert!(enter_section_sphere(
        &mut world,
        0,
        &Vec3::new(5.0, 5.0, 5.0)
    ));
    assert_eq!(
        world.flags(0).0,
        SectionFlags::WANTED | SectionFlags::HOLDS_POINT
    );
    // already holding: no more tests
    world.sections().records[1].flags = SectionFlags(SectionFlags::HOLDS_POINT);
    assert!(enter_section_sphere(
        &mut world,
        1,
        &Vec3::new(9999.0, 0.0, 0.0)
    ));
    assert_eq!(world.flags(1).0, SectionFlags::HOLDS_POINT);
    world.sections().records[1].flags = SectionFlags(0);
    assert!(!enter_section_sphere(
        &mut world,
        1,
        &Vec3::new(9999.0, 0.0, 0.0)
    ));
    assert_eq!(world.flags(1).0, 0);
}

#[test]
fn the_view_test_draws_a_visible_section_once() {
    let mut world = Rec::with_sections(3);
    world.sections().records[0].neighbours = [2, 0xFF, 0xFF, 0xFF];
    world.sections().records[0].flags = SectionFlags(SectionFlags::WANTS_SKY);
    world.sections().sky_wanted = 0;
    // both the sphere and the box must be seen
    world.visible_spheres.insert(0);
    assert!(!show_section_if_visible(&mut world, 0));
    assert_eq!(world.take(), ["sphere_visible(0)", "box_visible(0)"]);
    world.visible_boxes.insert(0);
    assert!(show_section_if_visible(&mut world, 0));
    assert_eq!(
        world.flags(0).0,
        SectionFlags::DRAWN | SectionFlags::WANTED | SectionFlags::WANTS_SKY
    );
    assert_eq!(world.sections().sky_wanted, 1);
    assert!(world.flags(2).has(SectionFlags::DRAWN) && world.flags(2).has(SectionFlags::WANTED));
    // already drawn: no tests
    world.take();
    assert!(show_section_if_visible(&mut world, 0));
    assert!(world.take().is_empty());
    // a section whose sphere is not seen does not test its box
    assert!(!show_section_if_visible(&mut world, 1));
    assert_eq!(world.take(), ["sphere_visible(1)"]);
}

#[test]
fn hiding_linked_sections_needs_a_section_that_holds_the_point() {
    let mut world = Rec::with_sections(3);
    for i in 0..3 {
        world.sections().records[i].flags = SectionFlags(SectionFlags::DRAWN);
    }
    world.sections().records[0].hidden_links = [1, 0xFF, 2, 0xFF];
    hide_linked_sections(&mut world, 0);
    assert!(world.flags(1).has(SectionFlags::DRAWN) && world.flags(2).has(SectionFlags::DRAWN));
    world.sections().records[0].flags = SectionFlags(SectionFlags::HOLDS_POINT);
    hide_linked_sections(&mut world, 0);
    assert!(!world.flags(1).has(SectionFlags::DRAWN));
    // the list ends at the first free slot
    assert!(world.flags(2).has(SectionFlags::DRAWN));
}

#[test]
fn the_player_is_placed_in_the_last_section_found() {
    let mut world = Rec::with_sections(3);
    for i in 0..3 {
        // the same box around the point for 0 and 2
        world.sections().records[i].low = Vec3::new(-10.0, -10.0, -10.0);
        world.sections().records[i].high = Vec3::new(10.0, 10.0, 10.0);
        world.sections().records[i].centre = Vec3::ZERO;
        world.sections().records[i].radius = 100.0;
    }
    world.sections().records[1].low = Vec3::new(50.0, 50.0, 50.0);
    world.sections().records[1].high = Vec3::new(60.0, 60.0, 60.0);
    world.player_present = true;
    world.player = Vec3::new(1.0, 1.0, 1.0);
    place_player(&mut world);
    assert_eq!(world.sections().current, 2);
    assert_eq!(world.sections().player_placed, 1);
    assert_eq!(world.take()[..2], ["player_position", "player_present"]);
}

#[test]
fn a_player_in_no_section_is_placed_nowhere() {
    let mut world = Rec::with_sections(2);
    world.player_present = true;
    world.player = Vec3::new(9999.0, 0.0, 0.0);
    world.sections().current = 1;
    place_player(&mut world);
    assert_eq!(world.sections().current, -1);
    assert_eq!(world.sections().player_placed, 1);
    assert!(sections_lost_player(&world));
}

#[test]
fn without_the_main_player_nothing_is_placed() {
    let mut world = Rec::with_sections(2);
    world.player = Vec3::new(5.0, 5.0, 5.0);
    world.sections().current = 1;
    place_player(&mut world);
    assert_eq!(world.sections().current, 1);
    assert_eq!(world.sections().player_placed, 0);
    // the position is read anyway, as the original does
    assert_eq!(world.take(), ["player_position", "player_present"]);
}

#[test]
fn the_point_mode_places_the_player_by_spheres() {
    let mut world = Rec::with_sections(2);
    world.sections().point_mode = 1;
    world.player_present = true;
    world.player = Vec3::new(5.0, 5.0, 5.0);
    world.sections().current = 1;
    for i in 0..2 {
        world.sections().records[i].flags = SectionFlags(0);
    }
    place_player(&mut world);
    assert!(world.flags(0).has(SectionFlags::HOLDS_POINT));
    assert!(!world.flags(1).has(SectionFlags::HOLDS_POINT));
    // neither the current section nor the placement flag changes
    assert_eq!(world.sections().current, 1);
    assert_eq!(world.sections().player_placed, 0);
}

#[test]
fn the_camera_is_placed_by_boxes_or_by_view_and_spheres() {
    let mut world = Rec::with_sections(2);
    world.camera = Vec3::new(5.0, 5.0, 5.0);
    place_camera(&mut world);
    assert_eq!(world.take(), ["camera_position"]);
    assert!(
        world
            .flags(0)
            .has(SectionFlags::DRAWN | SectionFlags::HOLDS_POINT)
    );
    world.sections().point_mode = 1;
    for i in 0..2 {
        world.sections().records[i].flags = SectionFlags(0);
    }
    world.visible_spheres.insert(1);
    world.visible_boxes.insert(1);
    place_camera(&mut world);
    assert_eq!(
        world.take(),
        [
            "camera_position",
            "sphere_visible(0)",
            "sphere_visible(1)",
            "box_visible(1)"
        ]
    );
    assert!(world.flags(0).has(SectionFlags::HOLDS_POINT));
    assert!(world.flags(1).has(SectionFlags::DRAWN));
    assert!(!world.flags(1).has(SectionFlags::HOLDS_POINT));
}

#[test]
fn the_view_mode_hides_the_linked_sections_after_all_were_shown() {
    let mut world = Rec::with_sections(2);
    world.sections().point_mode = 1;
    world.camera = Vec3::new(5.0, 5.0, 5.0);
    world.visible_spheres.insert(1);
    world.visible_boxes.insert(1);
    world.sections().records[0].hidden_links = [1, 0xFF, 0xFF, 0xFF];
    place_camera(&mut world);
    // section 0 holds the camera and hides section 1, which the loop had drawn before
    assert!(world.flags(0).has(SectionFlags::HOLDS_POINT));
    assert!(!world.flags(1).has(SectionFlags::DRAWN));
}

#[test]
fn the_lost_player_needs_a_placed_player_without_a_section() {
    let mut world = Rec::new();
    assert!(!sections_lost_player(&world));
    world.sections().current = -1;
    assert!(!sections_lost_player(&world));
    world.sections().player_placed = 1;
    assert!(sections_lost_player(&world));
    world.sections().current = 0;
    assert!(!sections_lost_player(&world));
    world.sections().current = 2;
    assert!(!sections_lost_player(&world));
}

// ------------------------------------------------------------------ the draw

#[test]
fn the_prepare_places_the_camera_and_follows_the_sky_wish() {
    let mut world = Rec::with_sections(1);
    world.sections().point_mode = 0;
    world.camera = Vec3::new(500.0, 0.0, 0.0);
    world.sections().sky_shown = 1;
    world.sections().sky_wanted = 1;
    world.sections().translucent_visible = 1;
    prepare_sections_for_draw(&mut world);
    assert_eq!(
        world.take(),
        ["camera_position", "layer_visible(Translucent,1)"]
    );
    world.sections().sky_wanted = 0;
    world.sections().translucent_visible = 0;
    prepare_sections_for_draw(&mut world);
    assert_eq!(
        world.take(),
        [
            "camera_position",
            "free_sky",
            "layer_visible(Translucent,0)"
        ]
    );
    assert_eq!(world.sections().sky_shown, 0);
    prepare_sections_for_draw(&mut world);
    assert_eq!(
        world.take(),
        ["camera_position", "layer_visible(Translucent,0)"]
    );
    world.sections().sky_wanted = 1;
    prepare_sections_for_draw(&mut world);
    assert_eq!(
        world.take(),
        [
            "camera_position",
            "load_sky",
            "layer_visible(Translucent,0)"
        ]
    );
    assert_eq!(world.sections().sky_shown, 1);
}

#[test]
fn the_sky_bytes_are_compared_as_they_are() {
    let mut world = Rec::new();
    world.sections().sky_shown = 2;
    world.sections().sky_wanted = 1;
    prepare_sections_for_draw(&mut world);
    assert!(has(&world.log, "load_sky"));
    assert_eq!(world.sections().sky_shown, 1);
    world.sections().sky_shown = 1;
    world.sections().sky_wanted = 2;
    world.take();
    prepare_sections_for_draw(&mut world);
    assert!(has(&world.log, "load_sky"));
    assert_eq!(world.sections().sky_shown, 2);
}

fn drawn_world() -> Rec {
    let mut world = Rec::with_sections(3);
    for i in 0..3 {
        world.sections().records[i].models = [10 + i as u16, 20 + i as u16];
        world.sections().records[i].textures = [
            Some(TextureBlockRef(100 + i as u32)),
            Some(TextureBlockRef(200 + i as u32)),
        ];
        world.sections().records[i]
            .flags
            .set(SectionFlags::DRAWN, true);
        world.models.insert(10 + i as u16);
        world.models.insert(20 + i as u16);
    }
    world
}

#[test]
fn the_opaque_pass_sets_the_draw_state_in_the_originals_order() {
    let mut world = drawn_world();
    world.sections().records[1]
        .flags
        .set(SectionFlags::DRAWN, false);
    world.sections().records[2]
        .flags
        .set(SectionFlags::DRAWN, false);
    draw_opaque_sections(&mut world, &mut DisplayList::default());
    assert_eq!(
        world.take(),
        [
            "cached(10)",
            "vertices(5010)",
            "selectors",
            "render_mode(1)",
            "slot(10)",
            "anim_slot(2)",
            "tex_block(Some(100))",
            "vtx_block(5012)",
            "frustum(false)",
            "distance(29999)",
            "table(2)",
            "draw(0,5010)",
        ]
    );
}

#[test]
fn the_opaque_pass_skips_texture_slot_zero_and_ends_the_use_of_an_undrawn_model() {
    let mut world = drawn_world();
    world.sections().records[0].models[0] = 12;
    world.draw_answers.insert(0, false);
    world.sections().records[1]
        .flags
        .set(SectionFlags::DRAWN, false);
    world.sections().records[2]
        .flags
        .set(SectionFlags::DRAWN, false);
    draw_opaque_sections(&mut world, &mut DisplayList::default());
    assert!(has(&world.log, "slot(12)"));
    assert!(!world.log.iter().any(|l| l.starts_with("anim_slot")));
    assert_eq!(world.log.last().unwrap(), "end_use(12)");
}

#[test]
fn the_opaque_pass_skips_sections_without_a_model_or_a_cached_one() {
    let mut world = drawn_world();
    world.sections().records[0].models[0] = 0;
    world.models.remove(&11);
    draw_opaque_sections(&mut world, &mut DisplayList::default());
    let log = world.take();
    assert_eq!(log[0], "cached(11)");
    assert_eq!(log[1], "cached(12)");
    assert!(!has(&log, "draw(0,5010)") && !has(&log, "draw(1,5011)"));
    assert!(has(&log, "draw(2,5012)"));
}

#[test]
fn the_translucent_pass_sets_the_draw_state_in_its_own_order() {
    let mut world = drawn_world();
    world.sections().records[1]
        .flags
        .set(SectionFlags::DRAWN, false);
    world.sections().records[2]
        .flags
        .set(SectionFlags::DRAWN, false);
    draw_translucent_sections(&mut world, &mut DisplayList::default());
    assert_eq!(
        world.take(),
        [
            "cached(20)",
            "vertices(5020)",
            "selectors",
            "render_mode(2)",
            "frustum(false)",
            "distance(29999)",
            "tex_block(Some(200))",
            "vtx_block(5022)",
            "table(2)",
            "draw(0,5020)",
        ]
    );
}

#[test]
fn the_translucent_pass_ends_the_use_of_a_model_that_is_not_drawn_and_skips_the_missing() {
    let mut world = drawn_world();
    world.draw_answers.insert(0, false);
    world.sections().records[1].models[1] = 0;
    world.models.remove(&22);
    draw_translucent_sections(&mut world, &mut DisplayList::default());
    assert!(has(&world.log, "end_use(20)"));
    assert!(!has(&world.log, "draw(1,5021)") && !has(&world.log, "draw(2,5022)"));
    assert!(!has(&world.log, "cached(0)"));
    assert!(!has(&world.log, "end_use(21)"));
}

#[test]
fn ending_the_use_of_a_drawn_section_needs_the_model_in_the_cache() {
    let mut world = Rec::new();
    assert!(!end_drawn_section_use(&mut world, 5));
    let mut world = drawn_world();
    world.sections().records[1]
        .flags
        .set(SectionFlags::DRAWN, false);
    assert!(end_drawn_section_use(&mut world, 0));
    assert_eq!(world.take(), ["if_cached(10)", "end_use(10)"]);
    assert!(!end_drawn_section_use(&mut world, 1));
    assert!(world.take().is_empty());
    world.models.remove(&12);
    assert!(!end_drawn_section_use(&mut world, 2));
    assert_eq!(world.take(), ["if_cached(12)"]);
}
