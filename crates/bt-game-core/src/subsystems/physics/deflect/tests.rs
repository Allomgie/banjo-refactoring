// A test sets up its world field by field over the default one: that reads best here.
#![allow(clippy::field_reassign_with_default)]

use super::*;
use crate::actors::framework::props::cube_prop::CubePropFlags;
use bt_core::math::vec3::ShortVec3;

/// A world of eight players and a few markers (marker `i` belongs to actor `i`), logging what the
/// keep-out asks.
#[derive(Default)]
struct World {
    physics: crate::subsystems::physics::Physics,
    present: [bool; 8],
    pushes: [bool; 8],
    cubes: Vec<Vec<CubeProp>>,
    kinds: Vec<u32>,
    eggs: Vec<bool>,
    positions: Vec<Vec3>,
    deleted: Vec<bool>,
    first_person: [bool; 8],
    transformations: [u8; 8],
    attacks: [i32; 8],
    log: Vec<String>,
}

fn prop(marker: u8, flags: u16) -> CubeProp {
    CubeProp {
        head: u32::from(marker) + 1,
        position: ShortVec3::default(),
        flags: CubePropFlags(flags),
    }
}

impl PhysicsState for World {
    fn physics(&self) -> &crate::subsystems::physics::Physics {
        &self.physics
    }
    fn physics_mut(&mut self) -> &mut crate::subsystems::physics::Physics {
        &mut self.physics
    }
}

impl DeflectWorld for World {
    fn is_present(&mut self, player: PlayerSlot) -> bool {
        self.present[player.0 as usize]
    }
    fn push_out_of_sphere(
        &mut self,
        player: PlayerSlot,
        _: &Vec3,
        height: f32,
        radius: f32,
    ) -> bool {
        self.log
            .push(format!("sphere {} {height} {radius}", player.0));
        self.pushes[player.0 as usize]
    }
    fn push_out_of_cylinder(
        &mut self,
        player: PlayerSlot,
        _: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool {
        self.log
            .push(format!("cylinder {} {top} {bottom} {radius}", player.0));
        self.pushes[player.0 as usize]
    }
    fn push_out_of_box(&mut self, player: PlayerSlot, min: &Vec3, max: &Vec3) -> bool {
        self.log
            .push(format!("box {} {} {}", player.0, min.x, max.x));
        self.pushes[player.0 as usize]
    }
    fn push_out_of_turned_box(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        rotation: &Vec3,
        min: &Vec3,
        max: &Vec3,
    ) -> bool {
        self.log.push(format!(
            "turned {} {} {} {} {}",
            player.0, position.x, rotation.x, min.x, max.x
        ));
        self.pushes[player.0 as usize]
    }
    fn deflect_camera_from_sphere(&mut self, _: &Vec3, height: f32, radius: f32) {
        self.log.push(format!("camera sphere {height} {radius}"));
    }
    fn deflect_camera_from_cylinder(&mut self, _: &Vec3, top: f32, bottom: f32, radius: f32) {
        self.log
            .push(format!("camera cylinder {top} {bottom} {radius}"));
    }
    fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef> {
        self.log.push(format!(
            "cubes {} {} {}",
            position.x, position.y, position.z
        ));
        (0..self.cubes.len() as i32).map(CubeRef).collect()
    }
    fn cube_props(&mut self, cube: CubeRef) -> Vec<CubeProp> {
        self.cubes[cube.0 as usize].clone()
    }
    fn is_egg(&mut self, marker: MarkerId) -> bool {
        self.eggs[usize::from(marker.0)]
    }
    fn marker_kind(&mut self, marker: MarkerId) -> u32 {
        self.kinds[usize::from(marker.0)]
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        ActorIndex(usize::from(marker.0))
    }
    fn is_pending_delete(&mut self, actor: ActorIndex) -> bool {
        self.deleted[actor.0]
    }
    fn actor_position(&mut self, actor: ActorIndex) -> Vec3 {
        self.positions[actor.0]
    }
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32) {
        self.log
            .push(format!("message {} {} {argument}", actor.0, message.0));
    }
    fn in_first_person_family(&mut self, player: PlayerSlot) -> bool {
        self.first_person[player.0 as usize]
    }
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId {
        TransformationId(self.transformations[player.0 as usize])
    }
    fn attack_on_nothing(&mut self, player: PlayerSlot) -> AttackKind {
        AttackKind(self.attacks[player.0 as usize])
    }
    fn push_from_point(&mut self, player: PlayerSlot, kind: i32, from: &Vec3) {
        self.log
            .push(format!("push {} {kind} {}", player.0, from.x));
    }
}

fn origin() -> Vec3 {
    Vec3::ZERO
}

#[test]
fn the_players_pushed_are_remembered_in_slot_order() {
    let mut world = World::default();
    world.present = [true, false, true, true, false, true, true, false];
    world.pushes = [false, true, true, false, true, true, false, true];
    world.physics.deflect.caught = [PlayerSlot(7); 8];
    let hit = keep_out_of_sphere(&mut world, &origin(), 2.0, 9.0, KeepOutMask::PLAYERS);
    assert_eq!(hit, KeepOutMask::PLAYERS);
    assert_eq!(world.physics.deflect.caught_count, 2);
    // The older entry after the count stays.
    assert_eq!(
        world.physics.deflect.caught[..3],
        [PlayerSlot(2), PlayerSlot(5), PlayerSlot(7)]
    );
}

#[test]
fn a_mask_without_a_part_asks_nothing_of_it() {
    let mut world = World::default();
    world.present = [true; 8];
    world.pushes = [true; 8];
    let hit = keep_out_of_cylinder(&mut world, &origin(), 5.0, -5.0, 3.0, KeepOutMask(0x4));
    assert_eq!(hit, KeepOutMask(0));
    assert_eq!(world.log, ["camera cylinder 5 -5 3"]);
    assert_eq!(world.physics.deflect.caught_count, 0);
}

#[test]
fn the_box_has_no_camera_and_searches_from_its_middle() {
    let mut world = World::default();
    world.present[3] = true;
    world.pushes[3] = true;
    let min = Vec3::new(-2.0, 0.0, 4.0);
    let max = Vec3::new(6.0, 8.0, 10.0);
    let hit = keep_out_of_box(&mut world, &min, &max, KeepOutMask(0x1E));
    assert_eq!(hit, KeepOutMask::PLAYERS);
    assert_eq!(world.log, ["cubes 2 4 7", "box 3 -2 6"]);
}

#[test]
fn eggs_and_projectiles_get_message_five_with_their_arguments() {
    let mut world = World::default();
    world.cubes = vec![vec![prop(0, 1), prop(1, 1), prop(2, 0), prop(3, 1)]];
    world.kinds = vec![0, PROJECTILE_MARKER_KIND, PROJECTILE_MARKER_KIND, 7];
    world.eggs = vec![true, false, false, true];
    world.positions = vec![origin(); 4];
    world.deleted = vec![false, false, false, true];
    let hit = keep_out_of_sphere(&mut world, &origin(), 0.0, 5.0, KeepOutMask(0x18));
    assert_eq!(hit, KeepOutMask(0x18));
    assert_eq!(
        world.log,
        ["cubes 0 0 0", "message 0 5 0", "message 1 5 -1"]
    );
}

#[test]
fn the_turned_box_reads_only_the_players() {
    let mut world = World::default();
    world.present = [true; 8];
    world.pushes[1] = true;
    let hit = keep_out_of_turned_box(
        &mut world,
        &origin(),
        &origin(),
        &origin(),
        &origin(),
        KeepOutMask(0x1C),
    );
    assert_eq!(hit, KeepOutMask(0));
    assert!(world.log.is_empty());
    let hit = keep_out_of_turned_box(
        &mut world,
        &origin(),
        &origin(),
        &origin(),
        &origin(),
        KeepOutMask(0x3),
    );
    assert_eq!(hit, KeepOutMask::PLAYERS);
    assert_eq!(world.physics.deflect.caught[0], PlayerSlot(1));
}

#[test]
fn the_caught_players_are_pushed_unless_their_state_forbids_it() {
    let mut world = World::default();
    world.physics.deflect.caught_count = 5;
    world.physics.deflect.caught = [0, 1, 2, 3, 4, 5, 6, 7].map(PlayerSlot);
    world.first_person[0] = true;
    world.transformations[1] = 0x11;
    world.attacks[2] = 1;
    world.attacks[3] = 0xB;
    world.attacks[4] = 0xA;
    push_caught_players(&mut world, 9, &Vec3::new(3.0, 0.0, 0.0));
    assert_eq!(
        world.log,
        ["push 0 9 3", "push 1 9 3", "push 2 9 3", "push 3 9 3"]
    );
}

#[test]
fn the_cylinder_edges_include_the_band_and_exclude_the_circle() {
    let cylinder = KeepOutVolume::Cylinder {
        centre: origin(),
        y_max: 20.0,
        y_min: -20.0,
        radius: 10.0,
    };
    assert!(cylinder.holds(&Vec3::new(0.0, 60.0, 0.0), 40.0));
    assert!(!cylinder.holds(&Vec3::new(0.0, 61.0, 0.0), 40.0));
    assert!(cylinder.holds(&Vec3::new(0.0, -60.0, 0.0), 40.0));
    assert!(!cylinder.holds(&Vec3::new(0.0, -61.0, 0.0), 40.0));
    assert!(!cylinder.holds(&Vec3::new(50.0, 0.0, 0.0), 40.0));
    assert!(cylinder.holds(&Vec3::new(49.0, 0.0, 0.0), 40.0));
}

#[test]
fn the_box_faces_exclude_on_equality() {
    let volume = KeepOutVolume::Box {
        min: Vec3::new(-10.0, -10.0, -10.0),
        max: Vec3::new(10.0, 10.0, 10.0),
    };
    for axis in 0..3 {
        for (sign, edge) in [(1.0, 48.0), (-1.0, -48.0)] {
            let mut at = origin();
            let mut inside = origin();
            let (a, b) = match axis {
                0 => (&mut at.x, &mut inside.x),
                1 => (&mut at.y, &mut inside.y),
                _ => (&mut at.z, &mut inside.z),
            };
            *a = edge;
            *b = edge - sign;
            assert!(!volume.holds(&at, 38.0));
            assert!(volume.holds(&inside, 38.0));
        }
    }
}

#[test]
fn the_sphere_edge_counts_and_the_offset_lifts_the_centre() {
    let sphere = KeepOutVolume::Sphere {
        centre: origin(),
        y_offset: 3.0,
        radius: 10.0,
    };
    assert!(sphere.holds(&Vec3::new(48.0, 3.0, 0.0), 38.0));
    assert!(!sphere.holds(&Vec3::new(49.0, 3.0, 0.0), 38.0));
    assert!(sphere.holds(&Vec3::new(0.0, 51.0, 0.0), 38.0));
    assert!(!sphere.holds(&Vec3::new(0.0, 52.0, 0.0), 38.0));
}

#[test]
fn the_walk_counts_each_actor_it_deflects() {
    let mut world = World {
        cubes: vec![vec![prop(0, 1), prop(1, 1)]],
        kinds: vec![0, 0],
        eggs: vec![true, true],
        positions: vec![origin(); 2],
        deleted: vec![false; 2],
        ..World::default()
    };
    let sphere = KeepOutVolume::Sphere {
        centre: origin(),
        y_offset: 0.0,
        radius: 5.0,
    };
    assert_eq!(
        deflect_in_cubes(&mut world, &[CubeRef(0)], &sphere, true),
        2
    );
}
