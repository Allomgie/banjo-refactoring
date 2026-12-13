//! Unit tests of the dialog pictures: the record's three setters and the order and arguments of the two draws.

use super::*;
use crate::subsystems::ui::Hud;

/// A world with a HUD and a log of the callees' calls.
#[derive(Default)]
struct World {
    hud: Hud,
    log: Vec<String>,
}

impl UiState for World {
    fn hud(&self) -> &Hud {
        &self.hud
    }
    fn hud_mut(&mut self) -> &mut Hud {
        &mut self.hud
    }
}

impl DialogDrawServices for World {
    fn model_pose(&mut self, _: &mut DisplayList) -> DialogPose {
        self.log.push("pose".into());
        DialogPose(7)
    }
    fn set_bone_translation(&mut self, pose: DialogPose, bone: i32, translation: &Vec3) {
        self.log
            .push(format!("bone({}, {bone}, {translation:?})", pose.0));
    }
    fn apply_pose(&mut self, pose: DialogPose) {
        self.log.push(format!("apply({})", pose.0));
    }
    fn set_model_alpha(&mut self, alpha: i32) {
        self.log.push(format!("alpha({alpha})"));
    }
    fn cached_asset(&mut self, id: i32) -> i32 {
        self.log.push(format!("asset({id:#x})"));
        id + 1
    }
    fn draw_model(
        &mut self,
        _: &mut DisplayList,
        position: [f32; 3],
        yaw: f32,
        scale: f32,
        offset: [f32; 2],
        flag: i32,
        asset: i32,
    ) {
        self.log.push(format!(
            "model({:?}, {yaw}, {scale}, {offset:?}, {flag}, {asset:#x})",
            [position[0], position[1]]
        ));
    }
    fn set_sprite_scale(&mut self, x: f32, y: f32) {
        self.log.push(format!("sprite_scale({x}, {y})"));
    }
    fn set_sprite_alpha(&mut self, alpha: i32) {
        self.log.push(format!("sprite_alpha({alpha})"));
    }
    fn draw_sprite_frame(
        &mut self,
        _: &mut DisplayList,
        asset: i32,
        frame: i32,
        position: [i32; 2],
    ) {
        self.log
            .push(format!("sprite({asset}, {frame}, {position:?})"));
    }
}

#[test]
fn reset_sets_origin_zero_and_scale_one_and_keeps_the_inverse() {
    let mut pictures = DialogPictures {
        origin: [3.0, 4.0],
        origin_quarter: [12, 16],
        scale: 2.0,
        inverse_scale: 0.5,
    };
    pictures.reset();
    assert_eq!(pictures.origin, [0.0, 0.0]);
    assert_eq!(pictures.origin_quarter, [0, 0]);
    assert_eq!(pictures.scale, 1.0);
    assert_eq!(
        pictures.inverse_scale, 0.5,
        "G: the inverse is left as it was"
    );
}

#[test]
fn the_origin_is_stored_in_pixels_and_in_quarter_pixels() {
    let mut pictures = DialogPictures::default();
    pictures.set_origin(5, -3);
    assert_eq!(pictures.origin, [5.0, -3.0]);
    assert_eq!(pictures.origin_quarter, [20, -12]);
}

#[test]
fn a_scale_of_zero_or_less_changes_nothing() {
    let mut pictures = DialogPictures::default();
    pictures.set_scale(4.0);
    assert_eq!((pictures.scale, pictures.inverse_scale), (4.0, 0.25));
    for scale in [0.0, -1.0, f32::NAN] {
        pictures.set_scale(scale);
        assert_eq!((pictures.scale, pictures.inverse_scale), (4.0, 0.25));
    }
}

#[test]
fn the_position_words_end_with_the_first_quarter_integer_as_a_float() {
    let mut pictures = DialogPictures::default();
    pictures.set_origin(2, 9);
    assert_eq!(pictures.position_words()[..2], [2.0, 9.0]);
    assert_eq!(pictures.position_words()[2].to_bits(), 8);
}

#[test]
fn the_model_is_posed_then_drawn_with_the_cached_asset() {
    let mut world = World::default();
    world.hud.dialog_pictures.set_origin(10, 20);
    world.hud.dialog_pictures.set_scale(2.0);
    draw_dialog_model(&mut world, &mut DisplayList::default(), 48.0, 3, 200);
    let translation = Vec3::new(48.0 * 0.041_666_667 * 0.5 - 2.0, 0.0, 0.0);
    assert_eq!(
        world.log,
        [
            "pose".to_string(),
            format!("bone(7, 42, {translation:?})"),
            "apply(7)".to_string(),
            "alpha(200)".to_string(),
            "asset(0x9f1)".to_string(),
            "model([10.0, 20.0], 270, 2, [0.0, -24.0], 0, 0x9f2)".to_string(),
        ]
    );
}

#[test]
fn the_sprite_is_mirrored_by_a_negative_x_scale_and_placed_in_quarter_pixels() {
    let mut world = World::default();
    world.hud.dialog_pictures.set_origin(10, 20);
    world.hud.dialog_pictures.set_scale(2.0);
    draw_dialog_sprite(
        &mut world,
        &mut DisplayList::default(),
        6,
        3,
        1.5,
        -2.0,
        99,
        true,
    );
    assert_eq!(
        world.log,
        [
            "sprite_scale(-2, 2)",
            "sprite_alpha(99)",
            "asset(0x6)",
            "sprite(7, 3, [28, 64])",
        ]
    );
    world.log.clear();
    draw_dialog_sprite(
        &mut world,
        &mut DisplayList::default(),
        6,
        3,
        1.5,
        -2.0,
        99,
        false,
    );
    assert_eq!(world.log[0], "sprite_scale(2, 2)");
    assert_eq!(world.log[3], "sprite(7, 3, [52, 64])");
}

#[test]
fn the_pictures_start_as_the_zeroed_bss() {
    let pictures = DialogPictures::default();
    assert_eq!(pictures.origin, [0.0, 0.0]);
    assert_eq!(pictures.origin_quarter, [0, 0]);
    assert_eq!(pictures.scale, 0.0);
    assert_eq!(pictures.inverse_scale, 0.0);
}
