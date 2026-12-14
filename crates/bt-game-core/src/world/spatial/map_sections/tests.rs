//! Unit tests of the sections' queries: a recording world with a scripted
//! cache, collision sections and hit answers.

use super::*;
use crate::world::scene::Scene;
use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Default)]
struct World {
    scene: Scene,
    /// The ids the cache has, with the model they give.
    cached: Vec<(u16, u32)>,
    /// The models without a collision section.
    bare: Vec<u32>,
    /// The answers of the placed queries, in order; an empty queue is a miss.
    hits: VecDeque<u32>,
    log: Vec<String>,
}

impl SceneState for World {
    fn scene(&self) -> &Scene {
        &self.scene
    }
    fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
}

fn hit_of(word: u32) -> Option<TriangleHit> {
    (word != 0).then(|| TriangleHit {
        index: word,
        ..TriangleHit::default()
    })
}

impl World {
    fn answer(
        &mut self,
        what: &str,
        section: usize,
        model: &PlacedModel<'_>,
    ) -> Option<TriangleHit> {
        self.log.push(format!(
            "{what} {section} {} {} {:?} {:?} {}",
            model.collision.0, model.vertices.0, model.position, model.rotation, model.scale
        ));
        hit_of(self.hits.pop_front().unwrap_or(0))
    }
}

impl SectionQueryServices for World {
    fn cached_model(&mut self, id: u16) -> Option<AssetRef> {
        self.log.push(format!("cached {id}"));
        self.cached
            .iter()
            .find(|entry| entry.0 == id)
            .map(|entry| AssetRef(entry.1))
    }
    fn end_model_use(&mut self, id: u16) {
        self.log.push(format!("end {id}"));
    }
    fn model_collision(&mut self, model: AssetRef) -> Option<ModelSectionRef> {
        self.log.push(format!("collision {}", model.0));
        (!self.bare.contains(&model.0)).then_some(ModelSectionRef(model.0 + 1000))
    }
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef {
        self.log.push(format!("vertices {}", model.0));
        VertexBufferRef(model.0 + 2000)
    }
    fn set_hit_model(&mut self, model: Option<AssetRef>) {
        self.log.push(format!("hit model {:?}", model.map(|m| m.0)));
    }
    fn placed_floor_triangles(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        _from: &Vec3,
        _to: &Vec3,
        _found: &mut Vec<FloorTriangle>,
        limit: i32,
        _min_normal_y: f32,
    ) -> i32 {
        self.answer("floor", section, model);
        limit
    }
    fn placed_path_is_clear(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        _from: &Vec3,
        _to: &Vec3,
        _direction: &Vec3,
        _normal_y_limit: f32,
    ) -> bool {
        self.answer("path", section, model);
        true
    }
    fn placed_segment_hit(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        _from: &Vec3,
        to: &mut Vec3,
        _normal: &mut Vec3,
        _skip: SurfaceFlags,
    ) -> Option<TriangleHit> {
        to.x += 1.0;
        self.answer("segment", section, model)
    }
    fn placed_sweep_hit(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        _from: &Vec3,
        _to: &mut Vec3,
        _radius: f32,
        _normal: &mut Vec3,
        _steps: i32,
        _skip: SurfaceFlags,
    ) -> Option<TriangleHit> {
        self.answer("sweep", section, model)
    }
    fn placed_sphere_hit(
        &mut self,
        section: usize,
        model: &PlacedModel<'_>,
        _centre: &mut Vec3,
        _radius: f32,
        _normal: &mut Vec3,
        _skip: SurfaceFlags,
    ) -> Option<TriangleHit> {
        self.answer("sphere", section, model)
    }
}

fn point(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A section with a box around `x` +- 10, a sphere of radius 100 and models.
fn section(x: f32, models: [u16; 2], holds: bool) -> MapSection {
    let mut section = MapSection {
        origin: point(x, 5.0, 6.0),
        low: point(x - 10.0, -10.0, -10.0),
        high: point(x + 10.0, 10.0, 10.0),
        centre: point(x, 0.0, 0.0),
        radius: 100.0,
        water_level: -1.0,
        models,
        ..MapSection::default()
    };
    section.flags.set(SectionFlags::HOLDS_POINT, holds);
    section
}

fn world(records: Vec<MapSection>) -> World {
    let mut world = World::default();
    world.scene.map.sections.records = records;
    world.scene.map.sections.current = -1;
    world
}

fn panics<R>(run: impl FnOnce() -> R) -> bool {
    catch_unwind(AssertUnwindSafe(run)).is_err()
}

#[test]
fn the_first_section_whose_box_holds_the_point_is_found() {
    let world = world(vec![
        section(0.0, [1, 0], false),
        section(100.0, [1, 0], false),
        section(105.0, [1, 0], false),
    ]);
    assert_eq!(section_at(&world, &point(0.0, 0.0, 0.0)), 0);
    assert_eq!(section_at(&world, &point(104.0, 0.0, 0.0)), 1);
    assert_eq!(section_at(&world, &point(50.0, 0.0, 0.0)), -1);
    assert_eq!(section_at(&World::default(), &point(0.0, 0.0, 0.0)), -1);
}

#[test]
fn a_section_holds_the_point_by_its_flag_and_minus_one_and_no_sections_always_do() {
    let world = world(vec![
        section(0.0, [1, 0], true),
        section(0.0, [1, 0], false),
    ]);
    assert!(section_holds_point(&world, -1));
    assert!(section_holds_point(&world, 0));
    assert!(!section_holds_point(&world, 1));
    assert!(section_holds_point(&World::default(), 5));
    assert!(panics(|| section_holds_point(&world, 2)));
    assert!(panics(|| section_holds_point(&world, -2)));
}

#[test]
fn the_message_of_an_index_past_the_count_names_both() {
    let world = world(vec![section(0.0, [1, 0], true)]);
    let message = catch_unwind(AssertUnwindSafe(|| section_holds_point(&world, 3)))
        .unwrap_err()
        .downcast::<String>()
        .unwrap();
    assert_eq!(*message, "map sections: section 3 of 1");
    let message = catch_unwind(AssertUnwindSafe(|| section_holds_point(&world, 1)))
        .unwrap_err()
        .downcast::<String>()
        .unwrap();
    assert_eq!(*message, "map sections: section 1 of 1");
    assert!(!panics(|| section_holds_point(&world, 0)));
}

#[test]
fn the_messages_of_an_opaque_model_outside_the_cache_or_without_collision_name_it_and_its_section()
{
    let from = point(1.0, 2.0, 3.0);
    let message = |world: &mut World| {
        catch_unwind(AssertUnwindSafe(|| {
            gather_section_floor_triangles(world, &from, &from, &mut Vec::new(), 1, 0.0)
        }))
        .unwrap_err()
        .downcast::<String>()
        .unwrap()
    };
    let mut world = queried();
    world.bare.push(13);
    assert_eq!(
        *message(&mut world),
        "map sections: model 3 of section 1 has no collision section"
    );
    let mut world = queried();
    world.cached.retain(|entry| entry.0 != 3);
    assert_eq!(
        *message(&mut world),
        "map sections: model 3 of section 1 not in the cache"
    );
}

fn with_levels(levels: [f32; 3]) -> World {
    let mut world = world(vec![
        section(0.0, [1, 0], false),
        section(5.0, [1, 0], false),
        section(200.0, [1, 0], false),
    ]);
    for (record, level) in world.scene.map.sections.records.iter_mut().zip(levels) {
        record.water_level = level;
    }
    world
}

#[test]
fn the_water_level_is_the_highest_of_the_sections_around_the_point() {
    let world = with_levels([3000.0, 4000.0, 9000.0]);
    assert_eq!(
        section_water_level_at(&world, &point(6.0, 0.0, 0.0)),
        Some(4000.0)
    );
    assert_eq!(
        section_water_level_at(&world, &point(-8.0, 0.0, 0.0)),
        Some(3000.0)
    );
    assert_eq!(
        section_water_level_at(&world, &point(5.0, 0.0, 0.0)),
        Some(4000.0)
    );
    let negative = with_levels([-5000.0, -4000.0, 0.0]);
    assert_eq!(
        section_water_level_at(&negative, &point(6.0, 0.0, 0.0)),
        Some(-4000.0)
    );
}

#[test]
fn a_level_of_minus_one_is_no_level_and_the_band_around_it_is_not_below_it() {
    let world = with_levels([-1.0, -1.0, -1.0]);
    assert_eq!(section_water_level_at(&world, &point(0.0, 0.0, 0.0)), None);
    assert_eq!(section_water_level_at(&world, &point(0.0, 9.0, 0.0)), None);
    let mut far = with_levels([-1.0, -1.0, -1.0]);
    far.scene.map.sections.records[0].low.y = -9000.0;
    far.scene.map.sections.records[0].high.y = 9000.0;
    far.scene.map.sections.records[0].radius = 20000.0;
    assert_eq!(section_water_level_at(&far, &point(0.0, 5000.0, 0.0)), None);
    let world = with_levels([1500.0, -1.0, -1.0]);
    assert_eq!(section_water_level_at(&world, &point(0.0, 0.0, 0.0)), None);
    let world = with_levels([2500.0, -1.0, -1.0]);
    assert_eq!(
        section_water_level_at(&world, &point(0.0, 0.0, 0.0)),
        Some(2500.0)
    );
    let world = with_levels([2000.0, -1.0, -1.0]);
    assert_eq!(
        section_water_level_at(&world, &point(0.0, 0.0, 0.0)),
        Some(2000.0)
    );
    let mut world = with_levels([3000.0, -1.0, -1.0]);
    world.scene.map.sections.records[0].radius = 10000.0;
    world.scene.map.sections.records[0].low.y = -6000.0;
    world.scene.map.sections.records[0].high.y = 6000.0;
    for (y, level) in [
        (1000.0, Some(3000.0)),
        (1000.5, None),
        (4999.5, None),
        (5000.0, Some(3000.0)),
        (-4999.0, Some(3000.0)),
    ] {
        assert_eq!(section_water_level_at(&world, &point(0.0, y, 0.0)), level);
    }
}

#[test]
fn the_current_section_alone_answers_when_its_box_holds_the_point() {
    let mut world = with_levels([3000.0, 4000.0, 9000.0]);
    world.scene.map.sections.current = 0;
    assert_eq!(
        section_water_level_at(&world, &point(6.0, 0.0, 0.0)),
        Some(3000.0)
    );
    world.scene.map.sections.current = 2;
    assert_eq!(
        section_water_level_at(&world, &point(6.0, 0.0, 0.0)),
        Some(4000.0)
    );
    world.scene.map.sections.current = 3;
    assert!(panics(|| section_water_level_at(
        &world,
        &point(6.0, 0.0, 0.0)
    )));
}

#[test]
fn the_current_section_comes_first_in_the_search_by_index() {
    let mut world = world(vec![
        section(0.0, [1, 0], false),
        section(5.0, [1, 0], false),
    ]);
    assert_eq!(section_at_cached(&world, &point(12.0, 0.0, 0.0)), 1);
    assert_eq!(section_at_cached(&world, &point(0.0, 0.0, 0.0)), 0);
    world.scene.map.sections.current = 1;
    assert_eq!(section_at_cached(&world, &point(5.0, 0.0, 0.0)), 1);
    assert_eq!(section_at_cached(&world, &point(0.0, 0.0, 0.0)), 1);
    assert_eq!(section_at_cached(&world, &point(-8.0, 0.0, 0.0)), 0);
    assert_eq!(section_at_cached(&world, &point(500.0, 0.0, 0.0)), -1);
    world.scene.map.sections.records[0].radius = 1.0;
    assert_eq!(section_at_cached(&world, &point(-9.0, 0.0, 0.0)), -1);
    world.scene.map.sections.current = 2;
    assert!(panics(|| section_at_cached(&world, &point(0.0, 0.0, 0.0))));
}

fn queried() -> World {
    let mut world = world(vec![
        section(0.0, [1, 2], false),
        section(10.0, [3, 4], true),
        section(20.0, [5, 6], true),
    ]);
    world.cached = vec![(1, 11), (2, 12), (3, 13), (4, 14), (5, 15), (6, 16)];
    world
}

#[test]
fn the_floor_triangles_and_the_path_use_the_first_holding_section_only() {
    let mut world = queried();
    let (from, to, direction) = (
        point(1.0, 2.0, 3.0),
        point(4.0, 5.0, 6.0),
        point(7.0, 8.0, 9.0),
    );
    let mut found = Vec::new();
    assert_eq!(
        gather_section_floor_triangles(&mut world, &from, &to, &mut found, 7, 0.5),
        7
    );
    assert_eq!(
        world.log,
        [
            "cached 3",
            "collision 13",
            "vertices 13",
            "floor 1 1013 2013 Vec3 { x: 10.0, y: 5.0, z: 6.0 } Vec3 { x: 0.0, y: 0.0, z: 0.0 } 1"
        ]
    );
    world.log.clear();
    assert!(sections_path_is_clear(
        &mut world, &from, &to, &direction, 0.5
    ));
    assert_eq!(world.log[0..3], ["cached 3", "collision 13", "vertices 13"]);
    assert!(world.log[3].starts_with("path 1 1013 2013"));
    let mut none = World::default();
    assert_eq!(
        gather_section_floor_triangles(&mut none, &from, &to, &mut found, 7, 0.5),
        0
    );
    assert!(!sections_path_is_clear(
        &mut none, &from, &to, &direction, 0.5
    ));
    assert!(none.log.is_empty());
}

#[test]
fn an_opaque_model_outside_the_cache_or_without_collision_stops_the_floor_and_path_queries() {
    let (from, to, direction) = (
        point(1.0, 2.0, 3.0),
        point(4.0, 5.0, 6.0),
        point(7.0, 8.0, 9.0),
    );
    let mut world = queried();
    world.cached.retain(|entry| entry.0 != 3);
    assert!(panics(|| gather_section_floor_triangles(
        &mut world,
        &from,
        &to,
        &mut Vec::new(),
        1,
        0.0
    )));
    assert!(panics(|| sections_path_is_clear(
        &mut world, &from, &to, &direction, 0.0
    )));
    let mut world = queried();
    world.bare.push(13);
    assert!(panics(|| gather_section_floor_triangles(
        &mut world,
        &from,
        &to,
        &mut Vec::new(),
        1,
        0.0
    )));
    assert!(panics(|| sections_path_is_clear(
        &mut world, &from, &to, &direction, 0.0
    )));
}

#[test]
fn a_segment_without_sections_asks_nothing_and_without_holding_ones_clears_the_hit_model() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut none = World::default();
    assert_eq!(
        sections_segment_hit(&mut none, &from, &mut to, &mut normal, SurfaceFlags(0)),
        None
    );
    assert!(none.log.is_empty());
    let mut world = world(vec![section(0.0, [1, 0], false)]);
    assert_eq!(
        sections_segment_hit(&mut world, &from, &mut to, &mut normal, SurfaceFlags(0)),
        None
    );
    assert_eq!(world.log, ["hit model None"]);
}

#[test]
fn an_opaque_hit_ends_the_segment_query_and_sets_the_hit_model() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.hits = VecDeque::from([0, 0, 7]);
    let hit = sections_segment_hit(&mut world, &from, &mut to, &mut normal, SurfaceFlags(0));
    assert_eq!(hit.map(|hit| hit.index), Some(7));
    assert_eq!(
        world
            .log
            .iter()
            .map(|line| line.split(' ').take(2).collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>(),
        [
            "hit model",
            "cached 3",
            "end 3",
            "collision 13",
            "vertices 13",
            "segment 1",
            "cached 4",
            "end 4",
            "collision 14",
            "vertices 14",
            "segment 1",
            "cached 5",
            "end 5",
            "collision 15",
            "vertices 15",
            "segment 2",
            "hit model"
        ]
    );
    assert_eq!(world.log.last().unwrap(), "hit model Some(15)");
    assert_eq!(to.x, 3.0);
}

#[test]
fn a_translucent_hit_is_kept_while_the_loop_goes_on_and_a_later_opaque_miss_overwrites_it() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.hits = VecDeque::from([0, 9, 0, 0]);
    let hit = sections_segment_hit(&mut world, &from, &mut to, &mut normal, SurfaceFlags(0));
    assert_eq!(hit, None);
    assert!(
        !world
            .log
            .iter()
            .any(|line| line.starts_with("hit model Some"))
    );
    let mut world = queried();
    world.hits = VecDeque::from([0, 9]);
    world.cached.retain(|entry| entry.0 != 5);
    let hit = sections_segment_hit(&mut world, &from, &mut to, &mut normal, SurfaceFlags(0));
    assert_eq!(hit.map(|hit| hit.index), Some(9));
    assert!(
        !world
            .log
            .iter()
            .any(|line| line.starts_with("hit model Some"))
    );
}

#[test]
fn all_material_bits_skip_the_opaque_test_but_not_the_translucent_one() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.scene.map.sections.records[2]
        .flags
        .set(SectionFlags::HOLDS_POINT, false);
    world.hits = VecDeque::from([5]);
    let hit = sections_segment_hit(
        &mut world,
        &from,
        &mut to,
        &mut normal,
        SurfaceFlags(0x1F00),
    );
    assert_eq!(hit.map(|hit| hit.index), Some(5));
    assert!(
        world
            .log
            .iter()
            .all(|line| !line.starts_with("collision 13"))
    );
    assert!(
        world
            .log
            .iter()
            .any(|line| line.starts_with("collision 14"))
    );
    let mut world = queried();
    let _ = sections_segment_hit(
        &mut world,
        &from,
        &mut to,
        &mut normal,
        SurfaceFlags(0x1E00),
    );
    assert!(
        world
            .log
            .iter()
            .any(|line| line.starts_with("collision 13"))
    );
}

#[test]
fn an_uncached_opaque_model_is_skipped_and_an_uncached_translucent_one_stops_the_query() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.cached.retain(|entry| entry.0 != 3);
    let _ = sections_segment_hit(&mut world, &from, &mut to, &mut normal, SurfaceFlags(0));
    assert!(world.log.iter().any(|line| line.starts_with("segment 2")));
    let mut world = queried();
    world.cached.retain(|entry| entry.0 != 4);
    assert!(panics(|| sections_segment_hit(
        &mut world,
        &from,
        &mut to,
        &mut normal,
        SurfaceFlags(0)
    )));
}

#[test]
fn a_translucent_model_without_collision_is_not_queried() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.bare.push(14);
    let _ = sections_segment_hit(&mut world, &from, &mut to, &mut normal, SurfaceFlags(0));
    assert!(
        world
            .log
            .iter()
            .all(|line| !line.starts_with("vertices 14"))
    );
}

#[test]
fn the_sweep_and_the_sphere_query_the_opaque_models_and_keep_the_first_hit() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.cached.retain(|entry| entry.0 != 3);
    world.hits = VecDeque::from([6]);
    let hit = sections_sweep_hit(
        &mut world,
        &from,
        &mut to,
        3.0,
        &mut normal,
        2,
        SurfaceFlags(0),
    );
    assert_eq!(hit.map(|hit| hit.index), Some(6));
    assert_eq!(world.log.last().unwrap(), "hit model Some(15)");
    assert_eq!(
        world
            .log
            .iter()
            .filter(|line| line.starts_with("sweep"))
            .count(),
        1
    );
    let mut world = queried();
    world.hits = VecDeque::from([0, 0, 0]);
    let mut centre = Vec3::ZERO;
    assert_eq!(
        sections_sphere_hit(&mut world, &mut centre, 3.0, &mut normal, SurfaceFlags(0)),
        None
    );
    assert_eq!(
        world
            .log
            .iter()
            .filter(|line| line.starts_with("sphere"))
            .count(),
        2
    );
    assert_eq!(world.log[0], "hit model None");
    let mut none = World::default();
    assert_eq!(
        sections_sphere_hit(&mut none, &mut centre, 3.0, &mut normal, SurfaceFlags(0)),
        None
    );
    assert_eq!(
        sections_sweep_hit(
            &mut none,
            &from,
            &mut to,
            3.0,
            &mut normal,
            2,
            SurfaceFlags(0)
        ),
        None
    );
    assert!(none.log.is_empty());
}

#[test]
fn one_section_is_queried_opaque_first_and_the_translucent_collision_is_asked_twice() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.hits = VecDeque::from([0, 8]);
    let hit = section_segment_hit(&mut world, 0, &from, &mut to, &mut normal, SurfaceFlags(0));
    assert_eq!(hit.map(|hit| hit.index), Some(8));
    let words: Vec<_> = world
        .log
        .iter()
        .map(|line| line.split(' ').take(2).collect::<Vec<_>>().join(" "))
        .collect();
    assert_eq!(
        words,
        [
            "hit model",
            "cached 1",
            "end 1",
            "collision 11",
            "vertices 11",
            "segment 0",
            "cached 2",
            "end 2",
            "collision 12",
            "collision 12",
            "vertices 12",
            "segment 0"
        ]
    );
    let mut world = queried();
    world.hits = VecDeque::from([4]);
    let hit = section_segment_hit(&mut world, 1, &from, &mut to, &mut normal, SurfaceFlags(0));
    assert_eq!(hit.map(|hit| hit.index), Some(4));
    assert_eq!(world.log.last().unwrap(), "hit model Some(13)");
}

#[test]
fn one_section_without_a_cached_opaque_model_or_with_a_bare_translucent_one_gives_no_hit() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    world.cached.retain(|entry| entry.0 != 1);
    assert_eq!(
        section_segment_hit(&mut world, 0, &from, &mut to, &mut normal, SurfaceFlags(0)),
        None
    );
    assert_eq!(world.log, ["hit model None", "cached 1"]);
    let mut world = queried();
    world.bare.push(12);
    assert_eq!(
        section_segment_hit(&mut world, 0, &from, &mut to, &mut normal, SurfaceFlags(0)),
        None
    );
    assert!(
        world
            .log
            .iter()
            .all(|line| !line.starts_with("vertices 12"))
    );
    let mut world = queried();
    world.cached.retain(|entry| entry.0 != 2);
    assert!(panics(|| section_segment_hit(
        &mut world,
        0,
        &from,
        &mut to,
        &mut normal,
        SurfaceFlags(0)
    )));
    let mut world = queried();
    assert!(panics(|| section_segment_hit(
        &mut world,
        3,
        &from,
        &mut to,
        &mut normal,
        SurfaceFlags(0)
    )));
    assert!(panics(|| section_segment_hit(
        &mut world,
        -1,
        &from,
        &mut to,
        &mut normal,
        SurfaceFlags(0)
    )));
    let mut none = World::default();
    assert_eq!(
        section_segment_hit(&mut none, 9, &from, &mut to, &mut normal, SurfaceFlags(0)),
        None
    );
    assert!(none.log.is_empty());
}

#[test]
fn a_section_with_all_material_bits_skips_the_opaque_test_in_the_single_query() {
    let (from, mut to, mut normal) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
    let mut world = queried();
    let _ = section_segment_hit(
        &mut world,
        0,
        &from,
        &mut to,
        &mut normal,
        SurfaceFlags(0x1F00),
    );
    assert!(
        world
            .log
            .iter()
            .all(|line| !line.starts_with("collision 11"))
    );
    assert!(
        world
            .log
            .iter()
            .any(|line| line.starts_with("collision 12"))
    );
}
