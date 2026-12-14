//! Unit tests of the props' functions: the call order, the animation's modes and rules at their boundaries, the
//! stores, the draws' arguments. The values are the tests' own.

use super::*;
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::CubePropFlags;
use crate::actors::framework::world::Framework;
use bt_core::math::vec3::ShortVec3;

const PROP: CubePropRef = CubePropRef(0);

/// A world with one prop; the services log their calls and answer from the fields.
#[derive(Default)]
struct World {
    framework: Framework,
    log: Vec<String>,
    model_id: i32,
    sprite_id: i32,
    sprite: Option<AssetRef>,
    marker_sprite: Option<AssetRef>,
    animation: SpriteAnimation,
    extent: i32,
    radius: f32,
    frames: i32,
    model_draws: Vec<(Vec3, Vec3, f32, u16)>,
    sprite_draws: Vec<SpritePropDraw>,
}

impl World {
    fn with(prop: CubeProp) -> World {
        let mut world = World {
            sprite: Some(AssetRef(0x40)),
            marker_sprite: Some(AssetRef(0x44)),
            ..World::default()
        };
        world.framework.props.init();
        world.framework.props.set_prop(PROP, &prop);
        world
    }

    fn prop(&self) -> CubeProp {
        self.framework.props.prop(PROP)
    }

    fn calls(&self) -> Vec<&str> {
        self.log.iter().map(String::as_str).collect()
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

impl PropServices for World {
    fn prop_model_id(&mut self, _: &CubeProp) -> i32 {
        self.log.push("model_id".into());
        self.model_id
    }
    fn prop_sprite_id(&mut self, _: &CubeProp) -> i32 {
        self.log.push("sprite_id".into());
        self.sprite_id
    }
    fn model_asset(&mut self, id: i32) -> AssetRef {
        self.log.push(format!("model_asset {id}"));
        AssetRef(0x30)
    }
    fn sprite_asset(&mut self, id: i32) -> Option<AssetRef> {
        self.log.push(format!("sprite_asset {id}"));
        self.sprite
    }
    fn marker_asset(&mut self, marker: MarkerId) -> Option<AssetRef> {
        self.log.push(format!("marker_asset {}", marker.0));
        self.marker_sprite
    }
    fn billboard_extent(&mut self, sprite: Option<AssetRef>) -> i32 {
        self.log.push(format!("extent {:?}", sprite.map(|s| s.0)));
        self.extent
    }
    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef {
        self.log.push(format!("vertices {:#X}", model.0));
        VertexBufferRef(0x50)
    }
    fn draw_radius(&mut self, vertices: VertexBufferRef) -> f32 {
        self.log.push(format!("radius {:#X}", vertices.0));
        self.radius
    }
    fn sprite_animation(&mut self, sprite: AssetRef) -> SpriteAnimation {
        self.log.push(format!("animation {:#X}", sprite.0));
        self.animation
    }
    fn counted_frames(&mut self) -> i32 {
        self.log.push("frames".into());
        self.frames
    }
    fn draw_model_prop(&mut self, _: &mut DisplayList, p: &Vec3, r: &Vec3, scale: f32, model: u16) {
        self.log.push("draw_model".into());
        self.model_draws.push((*p, *r, scale, model));
    }
    fn draw_sprite_prop(&mut self, _: &mut DisplayList, sprite: &SpritePropDraw) {
        self.log.push("draw_sprite".into());
        self.sprite_draws.push(*sprite);
    }
}

/// A plain sprite prop: the first word `head`, the flag halfword `flags`.
fn prop(head: u32, flags: u16) -> CubeProp {
    CubeProp {
        head,
        position: ShortVec3::new(-3, 400, 7),
        flags: CubePropFlags(flags),
    }
}

fn animation(frames: i16, step: u8, mode: u8, offset_rule: u8, mirror_rule: u8) -> SpriteAnimation {
    SpriteAnimation {
        frame_count: frames,
        frames_per_step: step,
        mode,
        offset_rule,
        mirror_rule,
    }
}

fn frame_of(animation: &SpriteAnimation, phase: u32, counter: i32) -> SpriteFrame {
    sprite_frame(animation, phase, false, false, counter).expect("no trap")
}

#[test]
fn the_header_words_are_split_into_the_animation() {
    let word = 0xA << 28 | 0b101 << 25 | 3 << 23 | 1 << 21;
    let parsed = SpriteAnimation::from_words(-7, word);
    assert_eq!(parsed, animation(-7, 0xA, 0b101, 3, 1));
    let other = SpriteAnimation::from_words(5, 1 << 28 | 0b010 << 25 | 2 << 23 | 3 << 21);
    assert_eq!(other, animation(5, 1, 2, 2, 3));
}

#[test]
fn the_position_is_widened_per_axis() {
    let position = prop_position(&prop(0, 0));
    assert_eq!((position.x, position.y, position.z), (-3, 400, 7));
}

#[test]
fn the_sprite_extent_asks_the_lookup_then_the_cache_then_the_extent() {
    let mut world = World::with(prop(0, 0));
    world.sprite_id = 12;
    world.extent = 90;
    assert_eq!(sprite_prop_extent(&mut world, PROP), 90.0);
    assert_eq!(
        world.calls(),
        ["sprite_id", "sprite_asset 12", "extent Some(64)"]
    );
    world.log.clear();
    world.sprite = None;
    sprite_prop_extent(&mut world, PROP);
    assert_eq!(world.calls()[2], "extent None");
}

#[test]
fn the_model_extent_is_the_vertex_list_s_radius() {
    let mut world = World::with(prop(0, 0b10));
    world.model_id = 9;
    world.radius = 123.5;
    assert_eq!(model_prop_extent(&mut world, PROP), 123.5);
    assert_eq!(
        world.calls(),
        ["model_id", "model_asset 9", "vertices 0x30", "radius 0x50"]
    );
}

#[test]
fn a_model_prop_s_radius_is_half_the_radius_times_its_percent() {
    let mut world = World::with(prop(0, 0b10 | 50 << 8));
    world.radius = 200.0;
    assert_eq!(prop_radius(&mut world, PROP), 200.0 * 0.5 * 50.0 * 0.01);
    assert_eq!(world.calls()[0], "model_id");
}

#[test]
fn a_sprite_prop_s_radius_is_half_the_extent_times_the_word_s_percent() {
    let mut world = World::with(prop(75 << 2, 0));
    world.extent = 64;
    assert_eq!(prop_radius(&mut world, PROP), 64.0 * 0.5 * 75.0 * 0.01);
    assert_eq!(world.calls()[0], "sprite_id");
    let mut world = World::with(prop(0xFFFF_FC03 | 200 << 2, 0));
    world.extent = 10;
    assert_eq!(prop_radius(&mut world, PROP), 10.0 * 0.5 * 200.0 * 0.01);
}

#[test]
fn a_loop_runs_through_the_frames_at_its_step() {
    let looping = animation(4, 2, 3, 0, 0);
    let frames: Vec<i32> = (0..10).map(|c| frame_of(&looping, 0, c).frame).collect();
    assert_eq!(frames, [0, 0, 1, 1, 2, 2, 3, 3, 0, 0]);
    assert!(!frame_of(&looping, 0, 5).mirrored);
}

#[test]
fn the_phase_shifts_the_cycle_by_its_thirty_seconds() {
    let looping = animation(8, 1, 3, 0, 0);
    assert_eq!(frame_of(&looping, 16, 0).frame, 4);
    assert_eq!(frame_of(&looping, 16, 5).frame, 1);
    assert_eq!(frame_of(&looping, 31, 0).frame, 7);
    assert_eq!(frame_of(&looping, 3, 0).frame, 0, "3 * 8 / 32 is 0");
}

#[test]
fn a_back_and_forth_sprite_mirrors_on_the_way_back() {
    let there_and_back = animation(4, 1, 1, 0, 0);
    let seen: Vec<(i32, bool)> = (0..6)
        .map(|c| {
            let f = frame_of(&there_and_back, 0, c);
            (f.frame, f.mirrored)
        })
        .collect();
    assert_eq!(
        seen,
        [
            (0, false),
            (1, false),
            (2, false),
            (3, false),
            (2, true),
            (1, true)
        ],
        "mode 1: the cycle is 6 frames long; the way back is mirrored and counts down"
    );
}

#[test]
fn a_frame_below_zero_wraps_by_the_frame_count_and_a_large_one_by_modulo() {
    let looping = animation(4, 1, 3, 2, 0);
    // offset rule 2 is always on and reverses the frame (cycle - frame); a loop then moves it by minus the offset.
    assert_eq!(frame_of(&looping, 0, 0).frame, 3, "4 - 0 - 1");
    assert_eq!(frame_of(&looping, 0, 1).frame, 2, "4 - 1 - 1");
    let fresh = animation(4, 1, 3, 0, 0);
    assert_eq!(frame_of(&fresh, 31, 0).frame, 3, "start 31 * 4 / 32 is 3");
    assert_eq!(frame_of(&fresh, 31, 2).frame, 1, "3 + 2 wraps by the cycle");
}

#[test]
fn mode_two_reverses_by_the_flip_and_mode_four_mirrors_with_it() {
    let two = animation(3, 1, 2, 0, 2);
    // cycle 4; mirror rule 2 always on: the frame is reversed once it passes the count, and the mirror stays on.
    let seen: Vec<(i32, bool)> = (0..4)
        .map(|c| {
            let f = frame_of(&two, 0, c);
            (f.frame, f.mirrored)
        })
        .collect();
    assert_eq!(seen, [(1, true), (0, true), (2, true), (0, true)]);
    let four = animation(3, 1, 4, 0, 0);
    let seen: Vec<(i32, bool)> = (0..6)
        .map(|c| {
            let f = frame_of(&four, 0, c);
            (f.frame, f.mirrored)
        })
        .collect();
    assert_eq!(
        seen,
        [
            (0, false),
            (1, false),
            (2, false),
            (0, true),
            (1, true),
            (2, true)
        ],
    );
}

#[test]
fn the_offset_rules_pick_the_phase_the_prop_bit_or_always() {
    let one = animation(8, 1, 3, 1, 0);
    assert_eq!(
        frame_of(&one, 2, 0).frame,
        7,
        "phase bit 1: start 0, offset 1 -> 0 - 1 wraps"
    );
    assert_eq!(
        frame_of(&one, 1, 0).frame,
        0,
        "phase bit 1 clear: start 0, no offset"
    );
    let three = animation(8, 1, 3, 3, 0);
    assert_eq!(sprite_frame(&three, 0, true, false, 0).unwrap().frame, 7);
    assert_eq!(sprite_frame(&three, 0, false, false, 0).unwrap().frame, 0);
}

#[test]
fn the_mirror_rules_pick_the_phase_the_bit_or_always() {
    let mut rule = animation(8, 1, 3, 0, 1);
    assert!(sprite_frame(&rule, 1, false, false, 0).unwrap().mirrored);
    assert!(!sprite_frame(&rule, 2, false, true, 0).unwrap().mirrored);
    rule.mirror_rule = 2;
    assert!(sprite_frame(&rule, 0, false, false, 0).unwrap().mirrored);
    rule.mirror_rule = 0;
    assert!(sprite_frame(&rule, 0, false, true, 0).unwrap().mirrored);
    assert!(!sprite_frame(&rule, 0, false, false, 0).unwrap().mirrored);
}

#[test]
fn a_mirrored_xor_offset_reverses_the_frame() {
    let looping = animation(8, 1, 3, 0, 2);
    // mirror always on, no offset: the frame is cycle - frame.
    assert_eq!(frame_of(&looping, 0, 3).frame, 5);
    assert_eq!(
        frame_of(&looping, 0, 0).frame,
        0,
        "8 - 0 wraps by the count"
    );
}

#[test]
fn a_zero_step_cycle_or_frame_count_traps() {
    assert_eq!(
        sprite_frame(&animation(4, 0, 3, 0, 0), 0, false, false, 1),
        None
    );
    assert_eq!(
        sprite_frame(&animation(0, 1, 3, 0, 0), 0, false, false, 1),
        None
    );
    assert_eq!(
        sprite_frame(&animation(1, 1, 1, 0, 0), 0, false, false, 1),
        None,
        "mode 1 with one frame has no cycle"
    );
}

#[test]
fn advancing_asks_the_lookup_the_cache_the_header_and_the_counter() {
    let mut world = World::with(prop(0, 0));
    world.sprite_id = 4;
    world.animation = animation(4, 1, 3, 0, 0);
    world.frames = 2;
    advance_sprite_prop(&mut world, PROP);
    assert_eq!(
        world.calls(),
        ["sprite_id", "sprite_asset 4", "animation 0x40", "frames"]
    );
    assert_eq!(world.prop().flags.frame(), 2);
}

#[test]
fn a_still_sprite_and_a_missing_sprite_leave_the_prop_alone() {
    let mut world = World::with(prop(0, 0));
    world.animation = animation(4, 1, 0, 0, 0);
    advance_sprite_prop(&mut world, PROP);
    assert_eq!(world.calls().last(), Some(&"animation 0x40"));
    assert_eq!(world.prop(), prop(0, 0));
    let mut world = World::with(prop(0, 0));
    world.sprite = None;
    advance_sprite_prop(&mut world, PROP);
    assert_eq!(world.calls(), ["sprite_id", "sprite_asset 0"]);
    assert_eq!(world.prop(), prop(0, 0));
}

#[test]
fn a_plain_prop_stores_the_frame_then_the_mirror_bit_in_its_word() {
    let mut world = World::with(prop(0b10_0000_0000, 0b0000_0100_0000));
    world.animation = animation(4, 1, 1, 0, 2);
    world.frames = 4;
    advance_sprite_prop(&mut world, PROP);
    let stored = world.prop();
    assert!(
        stored.sprite_mirrored(),
        "mirror rule 2 sets bit 1 of the first word"
    );
    assert_eq!(stored.head & !2, 0b10_0000_0000, "the other bits stay");
    assert_eq!(stored.flags.phase(), 1);
    assert!(!stored.flags.marker_mirrored());
}

#[test]
fn a_marker_s_prop_uses_its_marker_s_sprite_and_its_flag_bit() {
    let mut marker_prop = prop(3, 1);
    marker_prop.flags.set_phase(0);
    let mut world = World::with(marker_prop);
    world.animation = animation(4, 1, 3, 0, 2);
    advance_sprite_prop(&mut world, PROP);
    assert_eq!(
        world.calls(),
        ["marker_asset 2", "animation 0x44", "frames"]
    );
    let stored = world.prop();
    assert!(stored.flags.marker_mirrored());
    assert_eq!(stored.head, 3, "a marker's prop keeps its first word");
    assert!(stored.flags.is_marker());
}

#[test]
fn a_marker_s_prop_reads_its_mirror_bit_from_the_flags_not_the_word() {
    let mut world = World::with(prop(1, 1 | 1 << 5));
    world.animation = animation(4, 1, 3, 0, 0);
    advance_sprite_prop(&mut world, PROP);
    assert!(
        world.prop().flags.marker_mirrored(),
        "rule 0: the flag bit 5 is kept"
    );
    let mut world = World::with(prop(1 | 2, 1));
    world.animation = animation(4, 1, 3, 0, 0);
    advance_sprite_prop(&mut world, PROP);
    assert!(
        !world.prop().flags.marker_mirrored(),
        "the word's bit 1 is not a marker's mirror"
    );
}

#[test]
#[should_panic(expected = "props: sprite 0x40 with a zero step or cycle")]
fn a_zero_step_panics_with_the_sprite() {
    let mut world = World::with(prop(0, 0));
    world.animation = animation(4, 0, 3, 0, 0);
    advance_sprite_prop(&mut world, PROP);
}

#[test]
#[should_panic(expected = "props: a marker's prop holds its marker")]
fn a_marker_prop_without_a_marker_panics() {
    let mut world = World::with(prop(0, 1));
    advance_sprite_prop(&mut world, PROP);
}

#[test]
fn a_model_prop_is_drawn_with_its_rotation_bytes_and_scale() {
    let head = 0x0003_0000 | 21 << 8 | 7;
    let mut world = World::with(prop(head, 0b10 | 150 << 8));
    world.model_id = 0x1_0005;
    draw_plain_prop(&mut world, PROP, &mut DisplayList::default());
    assert_eq!(world.calls(), ["model_id", "draw_model"]);
    let (position, rotation, scale, model) = world.model_draws[0];
    assert_eq!(position, Vec3::new(-3.0, 400.0, 7.0));
    assert_eq!(rotation, Vec3::new(0.0, 42.0, 14.0));
    assert_eq!(scale, 150.0 * 0.01);
    assert_eq!(model, 5, "the id's low halfword");
}

#[test]
fn a_sprite_prop_is_drawn_with_its_fields() {
    let head: u32 = 0b101 << 16 | 0b011 << 13 | 0b110 << 10 | 90 << 2 | 0b10;
    let mut world = World::with(prop(head, 0b1_0110 << 11));
    world.sprite_id = 0x2_0007;
    draw_plain_prop(&mut world, PROP, &mut DisplayList::default());
    assert_eq!(world.calls(), ["sprite_id", "draw_sprite"]);
    assert_eq!(
        world.sprite_draws[0],
        SpritePropDraw {
            position: Vec3::new(-3.0, 400.0, 7.0),
            scale: 90.0 * 0.01,
            sprite: 7,
            darkening: [5, 3, 6],
            flip: true,
            frame: 0b1_0110,
        }
    );
}
