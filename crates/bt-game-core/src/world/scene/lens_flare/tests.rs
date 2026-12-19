//! Unit tests of the lens flare: what the oracle cannot say alone (the order of the calls, the fade's branches at
//! their boundaries, the latch, the table's loader, the descriptor's hooks). The values are the tests' own.

use super::*;
use crate::actors::framework::array::Actors;
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorHook, ActorId, KindRef, MessageHook};
use crate::actors::framework::local::KindBlock;
use crate::actors::framework::world::Framework;
use crate::world::scene::Scene;
use std::ptr::fn_addr_eq;

const FLARE: ActorIndex = ActorIndex(0);

/// One drawn sprite.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sprite {
    frame: i32,
    position: Vec3,
    scale: Vec3,
    alpha: i32,
}

/// A world with one flare actor; the services log their calls and answer from the fields.
#[derive(Default)]
struct World {
    framework: Framework,
    scene: Scene,
    log: Vec<String>,
    sprites: Vec<Sprite>,
    map: u16,
    sky: bool,
    sun: Option<Vec3>,
    probe: u8,
    seen: (i32, [f32; 2]),
    unprojected: Vec3,
    camera: Vec3,
}

impl World {
    fn new() -> World {
        let mut world = World {
            map: 7,
            sky: true,
            sun: Some(Vec3::new(10.0, 20.0, 30.0)),
            probe: 5,
            seen: (1, [152.0, 114.0]),
            unprojected: Vec3::new(10.0, 20.0, 130.0),
            camera: Vec3::new(0.0, 0.0, 0.0),
            ..World::default()
        };
        world.scene.flare_table = table();
        world.framework.actors = Actors::from_actors(vec![Actor::default()]);
        world
    }

    fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(FLARE)
    }

    fn local(&mut self) -> FlareLocal {
        FlareLocal::of(self.actor())
    }

    /// The flare is shown with `fade` and the row `index`, the probe 5.
    fn shown(&mut self, index: i32, fade: f32) {
        FlareLocal { index, fade }.store(self.actor());
        set_probe(self.actor(), 5);
    }

    fn calls(&self) -> Vec<&str> {
        self.log.iter().map(String::as_str).collect()
    }
}

fn element(colour: [u8; 3], alpha: u8, scale: f32, offset: f32, kind: u8) -> FlareElement {
    FlareElement {
        colour,
        alpha,
        scale,
        offset,
        kind,
    }
}

/// The tests' table: map 7 with four elements and a glare row, map 9 with a glare row of colour 0 only.
fn table() -> FlareTable {
    FlareTable {
        maps: vec![
            FlareMap {
                map: 7,
                elements: vec![
                    element([10, 20, 30], 200, 0.5, 0.25, 1),
                    element([40, 50, 60], 200, 1.0, 0.5, 2),
                    element([70, 80, 90], 100, 1.5, 0.75, 3),
                    element([1, 2, 3], 100, 2.0, 1.0, 1),
                    element([200, 100, 50], 128, 0.0, 0.0, 0),
                ],
            },
            FlareMap {
                map: 9,
                elements: vec![element([0, 9, 9], 255, 0.0, 0.0, 0)],
            },
        ],
    }
}

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        unreachable!("the tests make no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the tests make no kind")
    }
}

impl SceneState for World {
    fn scene(&self) -> &Scene {
        &self.scene
    }
    fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
}

impl FlareServices for World {
    fn current_map(&mut self) -> MapId {
        self.log.push("current_map".into());
        MapId(self.map)
    }
    fn sky_present(&mut self) -> bool {
        self.log.push("sky_present".into());
        self.sky
    }
    fn mark_for_deletion(&mut self, actor: ActorIndex) {
        self.log.push(format!("mark_for_deletion {}", actor.0));
    }
    fn register_probe(&mut self) -> u8 {
        self.log.push("register_probe".into());
        self.probe
    }
    fn sky_point(&mut self, layer: i32, point: i32) -> Option<Vec3> {
        self.log.push(format!("sky_point {layer} {point}"));
        self.sun
    }
    fn set_probe_position(&mut self, probe: u8, position: &Vec3) {
        self.log.push(format!(
            "set_probe_position {probe} {} {} {}",
            position.x, position.y, position.z
        ));
    }
    fn probe_screen(&mut self, probe: u8) -> (i32, [f32; 2]) {
        self.log.push(format!("probe_screen {probe}"));
        self.seen
    }
    fn unproject(&mut self, x: f32, y: f32) -> Vec3 {
        self.log.push(format!("unproject {x} {y}"));
        self.unprojected
    }
    fn camera_position(&mut self) -> Vec3 {
        self.log.push("camera_position".into());
        self.camera
    }
    fn draw_screen_tint(&mut self, _: &mut DisplayList, alpha: i32, colour: [i32; 3]) {
        self.log.push(format!("tint {alpha} {colour:?}"));
    }
    fn set_sprite_combine_mode(&mut self, mode: i32) {
        self.log.push(format!("combine {mode}"));
    }
    fn set_sprite_colour(&mut self, red: i32, green: i32, blue: i32) {
        self.log.push(format!("colour {red} {green} {blue}"));
    }
    fn cached_asset(&mut self, id: i32) -> AssetRef {
        self.log.push(format!("cached_asset {id:#X}"));
        AssetRef(0xA0)
    }
    fn begin_sprites(&mut self, _: &mut DisplayList, sprite: AssetRef) {
        self.log.push(format!("begin {:#X}", sprite.0));
    }
    fn set_sprite_roll(&mut self, roll: f32) {
        self.log.push(format!("roll {roll}"));
    }
    fn draw_sprite(
        &mut self,
        _: &mut DisplayList,
        frame: i32,
        position: &Vec3,
        scale: &Vec3,
        alpha: i32,
    ) {
        self.log.push(format!("sprite {frame}"));
        self.sprites.push(Sprite {
            frame,
            position: *position,
            scale: *scale,
            alpha,
        });
    }
    fn end_sprites(&mut self, _: &mut DisplayList) {
        self.log.push("end".into());
    }
}

fn draw(world: &mut World) {
    flare_draw(world, FLARE, &mut DisplayList::default());
}

// ---- the table ----

#[test]
fn an_element_is_read_from_sixteen_big_endian_bytes() {
    let mut bytes = [0u8; 16];
    bytes[..4].copy_from_slice(&[1, 2, 3, 4]);
    bytes[4..8].copy_from_slice(&1.5f32.to_be_bytes());
    bytes[8..12].copy_from_slice(&(-0.25f32).to_be_bytes());
    bytes[12] = 2;
    assert_eq!(
        FlareElement::from_bytes(&bytes),
        element([1, 2, 3], 4, 1.5, -0.25, 2)
    );
}

#[test]
fn a_list_ends_with_its_first_glare_row() {
    let mut bytes = Vec::new();
    for kind in [1u8, 3, 0, 2] {
        let mut chunk = [0u8; 16];
        chunk[0] = kind;
        chunk[12] = kind;
        bytes.extend_from_slice(&chunk);
    }
    let list = FlareElement::list_from_bytes(&bytes);
    assert_eq!(list.iter().map(|e| e.kind).collect::<Vec<_>>(), [1, 3, 0]);
}

#[test]
#[should_panic(expected = "an element list without a glare row")]
fn a_list_without_a_glare_row_panics() {
    let mut chunk = [0u8; 16];
    chunk[12] = 1;
    let _ = FlareElement::list_from_bytes(&chunk);
}

#[test]
fn the_table_stops_at_the_terminator_row_and_drops_it() {
    let rows = [(7, 0x100), (9, 0x200), (-1, 0x300), (11, 0x400)];
    let mut asked = Vec::new();
    let table = FlareTable::from_rows(&rows, |address| {
        asked.push(address);
        vec![element([address as u8, 0, 0], 0, 0.0, 0.0, 0)]
    });
    assert_eq!(asked, [0x100, 0x200]);
    assert_eq!(table.maps.len(), 2);
    assert_eq!(table.maps[1].map, 9);
}

#[test]
#[should_panic(expected = "the table has no terminator row")]
fn a_table_without_a_terminator_panics() {
    let _ = FlareTable::from_rows(&[(7, 0), (9, 0)], |_| Vec::new());
}

#[test]
fn the_index_is_the_first_row_of_the_map() {
    let mut table = table();
    table.maps.push(FlareMap {
        map: 7,
        elements: Vec::new(),
    });
    assert_eq!(table.index_of(MapId(7)), Some(0));
    assert_eq!(table.index_of(MapId(9)), Some(1));
    assert_eq!(table.index_of(MapId(8)), None);
    assert_eq!(FlareTable::default().index_of(MapId(7)), None);
}

// ---- the query ----

#[test]
fn the_query_asks_the_map_then_the_sky() {
    let mut world = World::new();
    assert!(map_has_lens_flare(&mut world));
    assert_eq!(world.calls(), ["current_map", "sky_present"]);
}

#[test]
fn the_query_is_false_without_a_sky_or_without_a_row() {
    let mut world = World::new();
    world.sky = false;
    assert!(!map_has_lens_flare(&mut world));
    world.sky = true;
    world.map = 8;
    assert!(!map_has_lens_flare(&mut world));
}

// ---- the first update and the message ----

#[test]
fn the_first_update_stores_the_row_and_the_hidden_fade_and_nothing_else() {
    let mut world = World::new();
    world.map = 9;
    world.actor().local = KindBlock::raw(&[0xAA; Actor::LOCAL_SIZE]);
    flare_first_update(&mut world, FLARE);
    assert_eq!(
        world.local(),
        FlareLocal {
            index: 1,
            fade: HIDDEN
        }
    );
    let local = world.actor().local_raw().to_vec();
    assert!(local[..12].iter().all(|b| *b == 0xAA));
    assert!(local[16..28].iter().all(|b| *b == 0xAA));
    assert_eq!(world.calls(), ["current_map"]);
}

#[test]
fn a_map_without_a_row_marks_the_actor_for_deletion_and_writes_nothing() {
    let mut world = World::new();
    world.map = 8;
    world.actor().local = KindBlock::raw(&[0x55; Actor::LOCAL_SIZE]);
    flare_first_update(&mut world, FLARE);
    assert_eq!(world.actor().local_raw(), &[0x55; Actor::LOCAL_SIZE]);
    assert_eq!(world.calls(), ["current_map", "mark_for_deletion 0"]);
}

#[test]
fn message_0x95_registers_the_probe_in_the_byte_at_0x50() {
    let mut world = World::new();
    world.probe = 0x2B;
    world.actor().target_pitch = f32::from_bits(0x1234_5678);
    assert_eq!(flare_on_message(&mut world, FLARE, Message(0x95), 99), 1);
    assert_eq!(world.actor().target_pitch.to_bits(), 0x2B34_5678);
    assert_eq!(probe_of(world.actor()), 0x2B);
    assert_eq!(world.calls(), ["register_probe"]);
}

#[test]
fn other_messages_are_not_handled() {
    let mut world = World::new();
    for message in [0, 0x94, 0x96, 0x4F] {
        assert_eq!(flare_on_message(&mut world, FLARE, Message(message), 0), 0);
    }
    assert!(world.log.is_empty());
}

// ---- the draw ----

#[test]
fn a_sky_without_the_sun_point_draws_nothing_and_stores_nothing() {
    let mut world = World::new();
    world.shown(0, 0.5);
    world.sun = None;
    let before = world.actor().clone();
    draw(&mut world);
    assert_eq!(world.calls(), ["sky_point 0 4"]);
    assert_eq!(*world.actor(), before);
}

#[test]
fn the_probe_moves_to_the_sun_and_is_asked_by_its_handle() {
    let mut world = World::new();
    world.shown(0, 0.5);
    draw(&mut world);
    assert_eq!(
        &world.calls()[..3],
        [
            "sky_point 0 4",
            "set_probe_position 5 10 20 30",
            "probe_screen 5"
        ]
    );
}

#[test]
fn a_seen_sun_eases_the_fade_up_by_the_rate_and_stops_at_the_target() {
    // 99 and 99 from the centre: the squared distance is the divisor, the target 1.
    let mut world = World::new();
    world.seen = (1, [152.0 + 99.0, 114.0 + 99.0]);
    world.shown(0, 0.5);
    draw(&mut world);
    assert_eq!(world.local().fade, 0.5 * FADE_RATE);
    world.shown(0, 0.9);
    draw(&mut world);
    assert_eq!(
        world.local().fade,
        1.0,
        "0.9 * 1.35 is above the target and is cut to it"
    );
}

#[test]
fn a_seen_sun_eases_the_fade_down_towards_a_smaller_target() {
    let mut world = World::new();
    world.seen = (1, [152.0, 114.0]);
    world.shown(0, 0.54);
    draw(&mut world);
    assert_eq!(world.local().fade, 0.54 / FADE_RATE);
    // the quotient is cut to the target where it falls below it: the target 0.5 here
    world.seen = (
        1,
        [152.0 + 99.0 * 0.5f32.sqrt(), 114.0 + 99.0 * 0.5f32.sqrt()],
    );
    world.shown(0, 0.54);
    draw(&mut world);
    let fade = world.local().fade;
    assert!((0.54 / FADE_RATE - 1e-6..0.54).contains(&fade), "{fade}");
}

#[test]
fn only_a_return_of_exactly_one_or_the_latch_counts_as_seen() {
    // The sample is at the centre (target 0): a seen sun lowers the fade, a hidden one raises it.
    for (returned, latch, lowers) in [
        (1, false, true),
        (0, true, true),
        (2, false, false),
        (0, false, false),
    ] {
        let mut world = World::new();
        world.seen = (returned, [152.0, 114.0]);
        world.shown(0, 0.5);
        if latch {
            world.actor().lifecycle.0 |= LATCH;
        }
        draw(&mut world);
        let fade = world.local().fade;
        assert_eq!(fade < 0.5, lowers, "{returned} {latch}");
    }
}

#[test]
fn a_hidden_sun_raises_the_fade_by_the_rate_until_it_is_hidden() {
    let mut world = World::new();
    world.seen = (0, [0.0, 0.0]);
    world.shown(0, 0.5);
    draw(&mut world);
    assert_eq!(
        world.local().fade,
        0.5 * FADE_RATE,
        "still drawn: 0.675 is not above one"
    );
    assert!(world.calls().contains(&"begin 0xA0"));
    world.log.clear();
    world.shown(0, 0.8);
    draw(&mut world);
    assert_eq!(
        world.local().fade,
        HIDDEN,
        "0.8 * 1.35 is above one: hidden"
    );
    assert_eq!(world.calls().last(), Some(&"probe_screen 5"));
}

#[test]
fn a_raised_fade_of_exactly_one_still_draws() {
    let mut world = World::new();
    world.seen = (0, [0.0, 0.0]);
    // The one float whose product with the rate is exactly 1.0: not above one, so the flare shows.
    let start = f32::from_bits(0x3F3D_A12F);
    assert_eq!(start * FADE_RATE, 1.0);
    world.shown(0, start);
    draw(&mut world);
    assert_eq!(world.local().fade, 1.0);
    assert!(world.calls().contains(&"begin 0xA0"));
}

#[test]
fn a_fade_at_the_hidden_value_is_not_raised_and_stays_hidden() {
    let mut world = World::new();
    world.seen = (0, [0.0, 0.0]);
    world.shown(0, HIDDEN);
    draw(&mut world);
    assert_eq!(world.local().fade, HIDDEN);
    assert_eq!(world.calls().len(), 3);
}

#[test]
fn a_fade_above_one_draws_nothing_and_keeps_the_latch() {
    let mut world = World::new();
    world.seen = (1, [0.0, 0.0]);
    world.shown(0, 3.0);
    world.actor().lifecycle.0 |= LATCH;
    draw(&mut world);
    assert!(world.local().fade > 1.0);
    assert_eq!(world.calls().len(), 3);
    assert_ne!(world.actor().lifecycle.0 & LATCH, 0);
}

#[test]
fn a_full_draw_clears_the_latch_and_leaves_the_other_bits() {
    let mut world = World::new();
    world.shown(0, 0.5);
    world.actor().lifecycle.0 = 0xFFFF_FFFF;
    draw(&mut world);
    assert_eq!(world.actor().lifecycle.0, !LATCH);
}

#[test]
fn the_draw_mirrors_the_sample_and_unprojects_it() {
    let mut world = World::new();
    world.seen = (1, [100.0, 50.0]);
    world.shown(0, 0.5);
    draw(&mut world);
    assert!(world.calls().contains(&"unproject 204 178"));
}

#[test]
fn the_glare_tints_by_the_faded_alpha_and_the_batch_follows_in_order() {
    let mut world = World::new();
    world.seen = (1, [152.0 + 99.0, 114.0 + 99.0]);
    world.shown(0, 0.5);
    draw(&mut world);
    // the fade after the frame is 0.675; alpha 128 * (1 - 0.675) = 41.6
    let calls = world.calls();
    let tint = calls
        .iter()
        .position(|c| c.starts_with("tint"))
        .expect("a tint");
    assert_eq!(calls[tint], "tint 41 [200, 100, 50]");
    assert_eq!(
        &calls[tint + 1..tint + 5],
        [
            "combine 0",
            "colour 10 20 30",
            "cached_asset 0x9D2",
            "begin 0xA0"
        ]
    );
    assert_eq!(*calls.last().expect("calls"), "end");
}

#[test]
fn a_glare_without_a_red_part_tints_nothing() {
    let mut world = World::new();
    world.shown(1, 0.5);
    draw(&mut world);
    assert!(!world.calls().iter().any(|c| c.starts_with("tint")));
    // the list is the glare row only: the batch opens with its colour and closes
    assert!(world.calls().contains(&"colour 0 9 9"));
    assert!(world.sprites.is_empty());
    assert_eq!(world.calls().last(), Some(&"end"));
}

#[test]
fn the_elements_draw_by_kind() {
    let mut world = World::new();
    world.seen = (1, [152.0, 114.0]);
    world.shown(0, 0.0);
    draw(&mut world);
    let steps: Vec<&str> = world
        .calls()
        .into_iter()
        .filter(|c| c.starts_with("sprite") || c.starts_with("roll"))
        .collect();
    assert_eq!(
        steps,
        [
            "roll 0", "sprite 0", "roll 45", "sprite 0", "sprite 1", "roll 0", "sprite 0"
        ],
        "kinds 1, 2, 3 and 1; the kind 3 sets no roll"
    );
}

#[test]
fn an_element_whose_alpha_equals_the_one_before_gets_one_more() {
    let mut world = World::new();
    world.seen = (1, [152.0, 114.0]);
    world.shown(0, 0.0);
    draw(&mut world);
    // the fade is 0: the alphas are 200, 200 (+1), 100, 100 (+1)
    let alphas: Vec<i32> = world.sprites.iter().map(|s| s.alpha).collect();
    assert_eq!(alphas, [200, 201, 100, 101]);
}

#[test]
fn the_first_element_is_compared_with_zero() {
    let mut world = World::new();
    world.scene.flare_table.maps[0].elements = vec![
        element([1, 1, 1], 0, 1.0, 0.0, 1),
        element([0, 0, 0], 0, 0.0, 0.0, 0),
    ];
    world.seen = (1, [152.0, 114.0]);
    world.shown(0, 0.0);
    draw(&mut world);
    assert_eq!(world.sprites[0].alpha, 1);
}

#[test]
fn an_element_sits_on_the_axis_and_is_scaled_by_the_fade() {
    let mut world = World::new();
    world.scene.flare_table.maps[0].elements = vec![
        element([1, 1, 1], 100, 2.0, 0.5, 1),
        element([0, 0, 0], 0, 0.0, 0.0, 0),
    ];
    world.seen = (1, [152.0, 114.0]);
    world.shown(0, 0.0);
    draw(&mut world);
    // the axis is the unprojected point minus the sun: (0, 0, 100); the element is the sun plus half of it
    assert_eq!(
        world.sprites,
        [Sprite {
            frame: 0,
            position: Vec3::new(10.0, 20.0, 80.0),
            scale: Vec3::new(2.0, 2.0, 2.0),
            alpha: 100
        }]
    );
}

#[test]
fn the_fade_is_added_to_the_size() {
    let mut world = World::new();
    world.scene.flare_table.maps[0].elements = vec![
        element([1, 1, 1], 100, 2.0, 0.5, 1),
        element([0, 0, 0], 0, 0.0, 0.0, 0),
    ];
    world.seen = (1, [152.0 + 99.0, 114.0 + 99.0]);
    world.shown(0, 0.5);
    draw(&mut world);
    let size = 2.0 + 0.5 * FADE_RATE;
    assert_eq!(world.sprites[0].scale, Vec3::new(size, size, size));
}

#[test]
fn an_element_beyond_the_far_distance_is_pulled_in_to_it() {
    let mut world = World::new();
    world.scene.flare_table.maps[0].elements = vec![
        element([1, 1, 1], 100, 1.0, 1000.0, 1),
        element([0, 0, 0], 0, 0.0, 0.0, 0),
    ];
    world.sun = Some(Vec3::new(0.0, 0.0, 0.0));
    world.unprojected = Vec3::new(0.0, 0.0, 100.0);
    world.camera = Vec3::new(0.0, 0.0, 5.0);
    world.seen = (1, [152.0, 114.0]);
    world.shown(0, 0.0);
    draw(&mut world);
    // 100000 on z is beyond 20000 squared-wise; the element is 20000 from the camera along the same line
    let position = world.sprites[0].position;
    assert!((position.z - 20005.0).abs() < 0.01, "{position:?}");
    assert!(position.x.abs() < 1e-3 && position.y.abs() < 1e-3);
}

#[test]
fn an_element_exactly_at_the_far_distance_stays() {
    let mut world = World::new();
    world.scene.flare_table.maps[0].elements = vec![
        element([1, 1, 1], 100, 1.0, 1.0, 1),
        element([0, 0, 0], 0, 0.0, 0.0, 0),
    ];
    world.sun = Some(Vec3::new(0.0, 0.0, 0.0));
    world.unprojected = Vec3::new(0.0, 0.0, 20000.0);
    world.seen = (1, [152.0, 114.0]);
    world.shown(0, 0.0);
    draw(&mut world);
    assert_eq!(world.sprites[0].position, Vec3::new(0.0, 0.0, 20000.0));
}

#[test]
#[should_panic(expected = "lens flare: the row 5 is not in the table")]
fn a_row_beyond_the_table_panics() {
    let mut world = World::new();
    world.shown(5, 0.5);
    draw(&mut world);
}

#[test]
#[should_panic(expected = "lens flare: the row -1 is not in the table")]
fn a_negative_row_panics() {
    let mut world = World::new();
    world.shown(-1, 0.5);
    draw(&mut world);
}

// ---- the descriptor ----

#[test]
fn the_descriptor_names_the_three_hooks() {
    let info = lens_flare_info::<World>();
    assert!(fn_addr_eq(
        info.draw.expect("draw"),
        flare_draw::<World> as DrawHook<World>
    ));
    assert!(fn_addr_eq(
        info.first_update.expect("first update"),
        flare_first_update::<World> as ActorHook<World>
    ));
    assert!(fn_addr_eq(
        info.on_message.expect("message"),
        flare_on_message::<World> as MessageHook<World>
    ));
    assert!(info.update.is_none() && info.on_remove.is_none() && info.spawn.is_none());
}

// ---- the block and the probe's byte ----

#[test]
fn the_block_keeps_the_bytes_beside_its_two_words() {
    let mut actor = Actor {
        local: KindBlock::raw(&[0x77; Actor::LOCAL_SIZE]),
        ..Actor::default()
    };
    FlareLocal {
        index: -2,
        fade: 0.25,
    }
    .store(&mut actor);
    assert_eq!(
        FlareLocal::of(&actor),
        FlareLocal {
            index: -2,
            fade: 0.25
        }
    );
    assert_eq!(&actor.local_raw()[12..16], (-2i32).to_be_bytes());
    assert_eq!(&actor.local_raw()[28..32], 0.25f32.to_be_bytes());
    assert!(
        actor.local_raw()[..12]
            .iter()
            .chain(&actor.local_raw()[16..28])
            .all(|b| *b == 0x77)
    );
}

#[test]
fn the_probe_byte_is_the_high_byte_of_the_word_and_keeps_the_rest() {
    let mut actor = Actor {
        target_pitch: f32::from_bits(0x00AB_CDEF),
        ..Actor::default()
    };
    set_probe(&mut actor, 0xFF);
    assert_eq!(actor.target_pitch.to_bits(), 0xFFAB_CDEF);
    assert_eq!(probe_of(&actor), 0xFF);
    set_probe(&mut actor, 0);
    assert_eq!(actor.target_pitch.to_bits(), 0x00AB_CDEF);
}
