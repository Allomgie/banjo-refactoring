//! `actors::player::states::drone::bitten` (TU `bs/drone/bitten.c`): the drone's modes "bitten"
//! (row 6) and "dragged" (row 7) (the plan `plans/4d/s1/drone_walks.md`, C7 to C10).
//!
//! Bitten: the player is snapped up and held in the air, steering a little with the stick, until it
//! lands or may grip a ledge. Dragged: the player is carried to the drone's destination, in a timed
//! line or along an arc, lands hard and either dies or gets up.
//!
//! Equivalence decisions:
//! - The scratch bytes (+0x190 the stage of the dragged mode, +0x191 its drag kind) are views of
//!   [`DroneScratch`](crate::actors::player::states::drone::DroneScratch): [`DragStage`] for byte 0
//!   (a byte that is neither 0 nor 1 matches no `case` and changes nothing), the kind as the byte.
//! - The two goto hooks [`drag_easing`] and [`drag_arc`] are passed to the movement as functions
//!   (the original passes their addresses); the arc's position is the movement's own point
//!   (`&mut Vec3`, as the movement's step hook of 4c-4).
//! - Everything the modes ask of other owners' code is a method of [`DroneWalkServices`](super::DroneWalkServices); the
//!   player's own blocks (the drone block, the scratch) are used directly.
//! - `func_80800478_bsdronebitten` has a second argument it never reads: [`rest_after_drag`]
//!   drops it. `func_808004C4_bsdronebitten` is an `int` function without `return`, and
//!   `_6` is an `s32` function without `return`: their results are not used.
//! - `_1` and `_3` pass the player to services whose originals take no argument
//!   (`func_8008E95C`, `func_8008E944` in `_0` and `_1`): the player in the register is the
//!   hook's own, so every service takes it.
//! - `bsdronebitten_entrypoint_2` and `_8` are the thin hook [`super::drone_answer_interrupt_later`]
//!   of the family's root.

use super::DroneWalkBounds;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, TransformationId,
    TransformationMask, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{Vec3, distance};

/// The byte of the dragged mode's stage in the scratch.
const STAGE_BYTE: usize = 0;
/// The byte of the dragged mode's drag kind in the scratch.
const KIND_BYTE: usize = 1;

/// The drag kind that goes by speed (the others go by time).
const KIND_BY_SPEED: u8 = 1;
/// The drag kind that eases out and flies along an arc.
const KIND_ARC: u8 = 2;

/// The speed of a drag by speed.
const DRAG_SPEED: f32 = 2400.0;

/// The vertical velocity of the bitten player's snap.
const SNAP_VELOCITY: f32 = 900.0;
/// The gravity of the bitten player.
const BITTEN_GRAVITY: f32 = -1200.0;
/// The upper end of the stick's first zone and of the second while bitten.
const FIRST_ZONE_MAX: f32 = 0.12;
const SECOND_ZONE_MAX: f32 = 1.0;
/// The bounds of the speed the stick gives (by the position inside its zone).
const STEER_SPEED_MIN: f32 = 30.0;
const STEER_SPEED_MAX: f32 = 500.0;

/// The transformations that may grip a ledge while bitten (the pair and Banjo).
const GRIPPING: TransformationMask = TransformationMask(0x201);
/// The state of the grip grab (row 0xA8).
const GRIP_GRAB_STATE: PlayerStateId = PlayerStateId(0xA8);
/// The height the player is about to land within.
const LANDING_HEIGHT: i32 = 0x96;

/// The sound of the landing, its pitch and its volume.
const LANDING_SOUND: i32 = 0x417;
const LANDING_PITCH: f32 = 0.8;
const LANDING_VOLUME: i32 = 0x4650;
/// The strength and the duration of the landing's shake.
const LANDING_SHAKE: (i32, i32) = (3, 1);

/// The get-up of the pair and Banjo (the animation and its duration).
const GET_UP_BANJO: (i32, f32) = (0xD2, 2.25);
/// The get-up of Kazooie.
const GET_UP_KAZOOIE: (i32, f32) = (0x11E, 1.6);

/// The distances and the durations of a drag by time.
const NEAR_DISTANCE: f32 = 100.0;
const FAR_DISTANCE: f32 = 5000.0;
const NEAR_DURATION: f32 = 0.4;
const FAR_DURATION: f32 = 4.5;

/// The arc's height over the distance left, and the angle its sine runs over.
const ARC_SCALE: f32 = 0.5;
const ARC_DEGREES: f32 = 180.0;

/// T2. Dragged scratch byte 0 \[O2: literals 0, 1\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DragStage {
    /// The player is carried to the destination.
    Flying = 0,
    /// The player has landed and gets up.
    GettingUp = 1,
}

/// The stage the scratch holds; none for a byte that is neither of the two.
fn drag_stage<W: DroneWalkBounds>(world: &W, player: PlayerSlot) -> Option<DragStage> {
    match world.player(player).drone_scratch.byte(STAGE_BYTE) {
        0 => Some(DragStage::Flying),
        1 => Some(DragStage::GettingUp),
        _ => None,
    }
}

/// Steers the bitten player: the speed the stick gives inside its zone, none in the first zone
/// (`func_80800000_bsdronebitten`).
#[doc(alias = "func_80800000_bsdronebitten")]
pub fn steer_while_bitten<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.stick_zone_position(player);
    if world.stick_zone(player) == StickZone::Dead {
        world.set_target_speed(player, 0.0);
    } else {
        let speed = lerp(position, STEER_SPEED_MIN, STEER_SPEED_MAX);
        world.set_target_speed(player, speed);
    }
}

/// The exit hook of the bitten mode: the marker is collidable again and the stick's zones come
/// back (`bsdronebitten_entrypoint_0`).
#[doc(alias = "bsdronebitten_entrypoint_0")]
pub fn drone_bitten_exit<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
    world.pop_stick_zones(player);
}

/// The enter hook of the bitten mode: the player is snapped up in place, the stick has two zones
/// (`bsdronebitten_entrypoint_1`).
#[doc(alias = "bsdronebitten_entrypoint_1")]
pub fn drone_bitten_enter<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let bitten = world.state_animation(player, AnimationTable::Bitten);
    world.play_loop_smooth(player, i32::from(bitten.animation), bitten.duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    world.set_vertical_velocity(player, SNAP_VELOCITY);
    world.set_gravity(player, BITTEN_GRAVITY);
    world.push_stick_zones(player);
    world.set_stick_zone_max(player, 0, FIRST_ZONE_MAX);
    world.set_stick_zone_max(player, 1, SECOND_ZONE_MAX);
    world.disable_marker_collision(player);
    world.play_step_sound(player);
}

/// The update hook of the bitten mode: steers, and changes to the grip grab, or to the falling
/// state when the player lands (or falls into water) (`bsdronebitten_entrypoint_3`).
#[doc(alias = "bsdronebitten_entrypoint_3")]
pub fn drone_bitten_update<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next_state = PlayerStateId::NONE;
    steer_while_bitten(world, player);
    if world.has_transformation_in(player, GRIPPING) && world.can_grip_grab(player) {
        next_state = GRIP_GRAB_STATE;
    }
    let falling = world.vertical_velocity(player) < 0.0;
    if world.about_to_land(player, LANDING_HEIGHT) || (falling && world.in_water(player)) {
        next_state = world.falling_state(player);
    }
    world.set_state(player, next_state);
}

/// The easing of the drag: a drag of kind 2 slows down towards the end, the others are linear
/// (`bsdronebitten_entrypoint_4`; a hook of the goto movement).
#[doc(alias = "bsdronebitten_entrypoint_4")]
pub fn drag_easing<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot, progress: f32) -> f32 {
    match world.player(player).drone_scratch.byte(KIND_BYTE) {
        KIND_ARC => {
            let remaining = 1.0 - progress;
            1.0 - remaining * remaining
        }
        _ => progress,
    }
}

/// The arc of the drag: a drag of kind 2 lifts the point by half the distance left, times the sine
/// of the progress over half a turn (`bsdronebitten_entrypoint_5`; the step hook of the goto
/// movement).
#[doc(alias = "bsdronebitten_entrypoint_5")]
pub fn drag_arc<W: DroneWalkBounds>(
    world: &mut W,
    player: PlayerSlot,
    position: &mut Vec3,
    progress: f32,
) {
    if world.player(player).drone_scratch.byte(KIND_BYTE) == KIND_ARC {
        let left = world.goto_distance_left(player);
        position.y += left * (sin_degrees(progress * ARC_DEGREES) * 1.0) * ARC_SCALE;
    }
}

/// The exit hook of the dragged mode: the player keeps its position no more, the marker is
/// collidable again and the first person is left (`bsdronebitten_entrypoint_6`).
#[doc(alias = "bsdronebitten_entrypoint_6")]
pub fn drone_dragged_exit<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    world.set_keep_position(player, 0);
    world.enable_marker_collision(player);
    world.first_person_off_if_active(player);
}

/// The enter hook of the dragged mode: the goto movement carries the player to the drone's
/// destination, by speed or by a time that grows with the distance (`bsdronebitten_entrypoint_7`).
#[doc(alias = "bsdronebitten_entrypoint_7")]
pub fn drone_dragged_enter<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let bitten = world.state_animation(player, AnimationTable::Bitten);
    world.play_loop_smooth(player, i32::from(bitten.animation), bitten.duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    let start = world.player_position(player);
    let destination = world.player(player).drone.destination;
    let length = distance(&start, &destination);
    let kind = world.player(player).drone.drag_kind;
    world
        .player_mut(player)
        .drone_scratch
        .set_byte(KIND_BYTE, kind);
    world.goto_reset(player);
    if kind == KIND_BY_SPEED {
        world.goto_set_speed(player, DRAG_SPEED);
    } else {
        let duration = remap_clamped(
            length,
            NEAR_DISTANCE,
            FAR_DISTANCE,
            NEAR_DURATION,
            FAR_DURATION,
        );
        world.goto_set_duration(player, duration);
    }
    world.goto_set_destination(player, &destination);
    world.goto_set_hooks(player, Some(drag_easing::<W>), Some(drag_arc::<W>));
    world.goto_start(player);
    world.set_keep_position(player, 1);
    world.disable_marker_collision(player);
    world.play_step_sound(player);
    world
        .player_mut(player)
        .drone_scratch
        .set_byte(STAGE_BYTE, DragStage::Flying as u8);
}

/// The state the player rests in after the drag: the locked one under a control lock
/// (`func_80800478_bsdronebitten`; the original's second argument is not read).
#[doc(alias = "func_80800478_bsdronebitten")]
pub fn rest_after_drag<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    if world.is_locked(player) {
        world.locked_rest_state(player)
    } else {
        world.resting_state(player)
    }
}

/// Starts the get-up: an animation played once, from the start; the stage is "getting up"
/// (`func_808004C4_bsdronebitten`).
#[doc(alias = "func_808004C4_bsdronebitten")]
pub fn start_get_up<W: DroneWalkBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    world.start_animation_once(player, animation, duration);
    world
        .player_mut(player)
        .drone_scratch
        .set_byte(STAGE_BYTE, DragStage::GettingUp as u8);
}

/// The update hook of the dragged mode: when the movement has arrived the player lands (sound,
/// shake, dust) and dies or gets up; once up it rests (`bsdronebitten_entrypoint_9`).
#[doc(alias = "bsdronebitten_entrypoint_9")]
pub fn drone_dragged_update<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next_state = PlayerStateId::NONE;
    match drag_stage(world, player) {
        Some(DragStage::Flying) => {
            if world.goto_arrived(player) {
                world.play_step_sound(player);
                world.play_sound(player, LANDING_SOUND, LANDING_PITCH, LANDING_VOLUME);
                world.impact_shake(player, LANDING_SHAKE.0, LANDING_SHAKE.1);
                world.puff_burst(player);
                if world.health(player) == 0 {
                    next_state = world.death_state(player);
                } else {
                    match world.transformation(player) {
                        TransformationId::BANJO_KAZOOIE | TransformationId::BANJO => {
                            start_get_up(world, player, GET_UP_BANJO.0, GET_UP_BANJO.1);
                        }
                        TransformationId::KAZOOIE => {
                            start_get_up(world, player, GET_UP_KAZOOIE.0, GET_UP_KAZOOIE.1);
                        }
                        _ => next_state = rest_after_drag(world, player),
                    }
                }
            }
        }
        Some(DragStage::GettingUp) if world.animation_is_stopped(player) => {
            next_state = rest_after_drag(world, player);
        }
        Some(DragStage::GettingUp) | None => {}
    }
    world.set_state(player, next_state);
}

#[cfg(test)]
mod tests {
    use super::super::walk_probe::{SLOT, WalkProbe};
    use super::*;
    use crate::actors::player::PlayersState;
    use crate::actors::player::movement::physics::{GotoEasing, GotoStepHook};
    use bt_core::math::vec3::Vec3;

    fn set_kind(probe: &mut WalkProbe, kind: u8) {
        probe.me().drone_scratch.set_byte(KIND_BYTE, kind);
    }

    #[test]
    fn the_stick_steers_the_speed_by_the_position_in_its_zone() {
        let mut probe = WalkProbe::new();
        probe.set_float("stick_zone_position", 0.5);
        steer_while_bitten(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "stick_zone_position",
                "stick_zone",
                "set_target_speed(0.0,)"
            ]
        );
        probe.log.clear();
        probe.set("stick_zone", 1);
        steer_while_bitten(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_target_speed"),
            ["set_target_speed(265.0,)"]
        );
    }

    #[test]
    fn the_bitten_enter_snaps_the_player_up() {
        let mut probe = WalkProbe::new();
        probe.set("animation", 40);
        probe.set_float("duration", 1.5);
        drone_bitten_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Bitten,)",
                "play_loop_smooth(40, 1.5)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(6))",
                "set_vertical_velocity(900.0,)",
                "set_gravity(-1200.0,)",
                "push_stick_zones",
                "set_stick_zone_max(0, 0.12)",
                "set_stick_zone_max(1, 1.0)",
                "disable_marker_collision",
                "play_step_sound",
            ]
        );
    }

    #[test]
    fn the_bitten_exit_gives_the_marker_and_the_zones_back() {
        let mut probe = WalkProbe::new();
        drone_bitten_exit(&mut probe, SLOT);
        assert_eq!(probe.log, ["enable_marker_collision", "pop_stick_zones"]);
    }

    #[test]
    fn the_bitten_update_changes_state_by_grip_landing_and_water() {
        // (gripping transformation, can grip, falls, about to land, in water) -> state
        let rows = [
            ((0, 0, 0, 0, 0), 0),
            ((1, 1, 0, 0, 0), 0xA8),
            ((1, 0, 0, 0, 0), 0),
            ((0, 1, 0, 0, 0), 0),
            ((1, 1, 0, 1, 0), 55),
            ((0, 0, 1, 0, 1), 55),
            ((0, 0, 1, 0, 0), 0),
            ((0, 0, 0, 0, 1), 0),
            ((1, 1, 1, 0, 1), 55),
        ];
        for ((mask, grip, falls, landing, water), state) in rows {
            let mut probe = WalkProbe::new();
            probe.set("has_transformation_in", mask);
            probe.set("can_grip_grab", grip);
            probe.set_float("vertical_velocity", if falls == 1 { -1.0 } else { 0.0 });
            probe.set("about_to_land", landing);
            probe.set("in_water", water);
            probe.set("falling_state", 55);
            drone_bitten_update(&mut probe, SLOT);
            let last = format!("set_state(PlayerStateId({state}),)");
            assert_eq!(
                probe.log.last().unwrap(),
                &last,
                "{mask} {grip} {falls} {landing} {water}"
            );
        }
    }

    #[test]
    fn the_bitten_update_asks_the_ledge_and_the_water_only_when_it_needs_them() {
        let mut probe = WalkProbe::new();
        drone_bitten_update(&mut probe, SLOT);
        assert!(probe.calls("can_grip_grab").is_empty());
        assert!(probe.calls("in_water").is_empty());
        assert_eq!(
            probe.calls("has_transformation_in"),
            ["has_transformation_in(TransformationMask(513),)"]
        );
        assert_eq!(probe.calls("about_to_land"), ["about_to_land(150,)"]);
    }

    #[test]
    fn the_easing_slows_a_kind_two_drag_towards_its_end() {
        let mut probe = WalkProbe::new();
        for kind in [0, 1, 3] {
            set_kind(&mut probe, kind);
            assert_eq!(drag_easing(&mut probe, SLOT, 0.25), 0.25);
        }
        set_kind(&mut probe, 2);
        assert_eq!(drag_easing(&mut probe, SLOT, 0.25), 1.0 - 0.75 * 0.75);
        assert_eq!(drag_easing(&mut probe, SLOT, 1.0), 1.0);
        assert_eq!(drag_easing(&mut probe, SLOT, 0.0), 0.0);
    }

    #[test]
    fn the_arc_lifts_a_kind_two_drag_by_half_the_distance_left() {
        let mut probe = WalkProbe::new();
        probe.set_float("goto_distance_left", 100.0);
        let mut point = Vec3::new(1.0, 2.0, 3.0);
        for kind in [0, 1, 3] {
            set_kind(&mut probe, kind);
            drag_arc(&mut probe, SLOT, &mut point, 0.5);
            assert_eq!(point, Vec3::new(1.0, 2.0, 3.0));
        }
        assert!(
            probe.log.is_empty(),
            "the distance is asked for the arc only"
        );
        set_kind(&mut probe, 2);
        drag_arc(&mut probe, SLOT, &mut point, 0.0);
        assert_eq!(point.y, 2.0, "no lift at the start");
        drag_arc(&mut probe, SLOT, &mut point, 0.5);
        assert!((point.y - 52.0).abs() < 1.0e-3, "{}", point.y);
        assert_eq!((point.x, point.z), (1.0, 3.0));
    }

    #[test]
    fn the_dragged_enter_by_speed_sets_the_speed_and_the_hooks() {
        let mut probe = WalkProbe::new();
        probe.set("animation", 41);
        probe.set_float("duration", 2.5);
        probe.set_vec("player_position", Vec3::new(0.0, 0.0, 0.0));
        {
            let drone = &mut probe.me().drone;
            drone.drag_kind = 1;
            drone.destination = Vec3::new(30.0, 40.0, 0.0);
        }
        probe.me().drone_scratch.set_byte(STAGE_BYTE, 1);
        drone_dragged_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Bitten,)",
                "play_loop_smooth(41, 2.5)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(2))",
                "player_position",
                "goto_reset",
                "goto_set_speed(2400.0,)",
                "goto_set_destination(Vec3 { x: 30.0, y: 40.0, z: 0.0 },)",
                "goto_set_hooks(true, true)",
                "goto_start",
                "set_keep_position(1,)",
                "disable_marker_collision",
                "play_step_sound",
            ]
        );
        assert_eq!(probe.player(SLOT).drone_scratch.byte(KIND_BYTE), 1);
        assert_eq!(probe.player(SLOT).drone_scratch.byte(STAGE_BYTE), 0);
        let easing = probe.easing.unwrap();
        let arc = probe.on_step.unwrap();
        assert!(std::ptr::fn_addr_eq(
            easing,
            drag_easing::<WalkProbe> as GotoEasing<WalkProbe>
        ));
        assert!(std::ptr::fn_addr_eq(
            arc,
            drag_arc::<WalkProbe> as GotoStepHook<WalkProbe>
        ));
    }

    #[test]
    fn the_dragged_enter_by_time_grows_with_the_distance() {
        for (far, duration) in [(100.0, 0.4), (5000.0, 4.5), (1.0, 0.4), (9000.0, 4.5)] {
            let mut probe = WalkProbe::new();
            probe.set_vec("player_position", Vec3::new(far, 0.0, 0.0));
            probe.me().drone.drag_kind = 2;
            drone_dragged_enter(&mut probe, SLOT);
            assert_eq!(
                probe.calls("goto_set_duration"),
                [format!("goto_set_duration({duration:?},)")]
            );
            assert!(probe.calls("goto_set_speed").is_empty());
            assert_eq!(probe.player(SLOT).drone_scratch.byte(KIND_BYTE), 2);
        }
    }

    #[test]
    fn the_dragged_exit_frees_the_player() {
        let mut probe = WalkProbe::new();
        drone_dragged_exit(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "set_keep_position(0,)",
                "enable_marker_collision",
                "first_person_off_if_active"
            ]
        );
    }

    #[test]
    fn the_player_rests_in_the_locked_state_under_a_control_lock() {
        let mut probe = WalkProbe::new();
        probe.set("resting_state", 5);
        probe.set("locked_rest_state", 6);
        assert_eq!(rest_after_drag(&mut probe, SLOT), PlayerStateId(5));
        probe.set("is_locked", 1);
        assert_eq!(rest_after_drag(&mut probe, SLOT), PlayerStateId(6));
    }

    #[test]
    fn the_get_up_plays_the_animation_once_and_marks_the_stage() {
        let mut probe = WalkProbe::new();
        start_get_up(&mut probe, SLOT, 7, 1.5);
        assert_eq!(probe.log, ["start_animation_once(7, 1.5)"]);
        assert_eq!(probe.player(SLOT).drone_scratch.byte(STAGE_BYTE), 1);
    }

    #[test]
    fn the_dragged_update_waits_for_the_arrival() {
        let mut probe = WalkProbe::new();
        drone_dragged_update(&mut probe, SLOT);
        assert_eq!(probe.log, ["goto_arrived", "set_state(PlayerStateId(0),)"]);
    }

    #[test]
    fn the_landing_makes_noise_and_dies_or_gets_up_by_transformation() {
        // (health, transformation) -> (get-up animation and duration | state)
        type Row<'a> = (i64, i64, Option<(&'a str, &'a str)>, i64);
        let rows: [Row; 7] = [
            (0, 1, None, 70),
            (3, 1, Some(("210", "2.25")), 0),
            (3, 10, Some(("210", "2.25")), 0),
            (3, 11, Some(("286", "1.6")), 0),
            (3, 2, None, 11),
            (3, 12, None, 11),
            (3, 0, None, 11),
        ];
        for (health, transformation, get_up, state) in rows {
            let mut probe = WalkProbe::new();
            probe.set("goto_arrived", 1);
            probe.set("health", health);
            probe.set("transformation", transformation);
            probe.set("resting_state", 11);
            probe.set("death_state", 70);
            drone_dragged_update(&mut probe, SLOT);
            assert_eq!(probe.calls("play_step_sound").len(), 1);
            assert_eq!(probe.calls("play_sound"), ["play_sound(1047, 0.8, 18000)"]);
            assert_eq!(probe.calls("impact_shake"), ["impact_shake(3, 1)"]);
            assert_eq!(probe.calls("puff_burst").len(), 1);
            let want = get_up.map(|(a, d)| format!("start_animation_once({a}, {d})"));
            assert_eq!(
                probe
                    .calls("start_animation_once")
                    .first()
                    .map(|s| s.to_string()),
                want
            );
            let state = if get_up.is_some() { 0 } else { state };
            let last = format!("set_state(PlayerStateId({state}),)");
            assert_eq!(
                probe.log.last().unwrap(),
                &last,
                "{health} {transformation}"
            );
            assert_eq!(
                probe.player(SLOT).drone_scratch.byte(STAGE_BYTE),
                u8::from(get_up.is_some())
            );
        }
    }

    #[test]
    fn the_get_up_ends_when_the_animation_stops() {
        let mut probe = WalkProbe::new();
        probe.me().drone_scratch.set_byte(STAGE_BYTE, 1);
        probe.set("resting_state", 11);
        drone_dragged_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            ["animation_is_stopped", "set_state(PlayerStateId(0),)"]
        );
        probe.log.clear();
        probe.set("animation_is_stopped", 1);
        drone_dragged_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "animation_is_stopped",
                "is_locked",
                "resting_state",
                "set_state(PlayerStateId(11),)"
            ]
        );
    }

    #[test]
    fn an_unknown_stage_does_nothing_but_the_state_change() {
        let mut probe = WalkProbe::new();
        probe.me().drone_scratch.set_byte(STAGE_BYTE, 2);
        drone_dragged_update(&mut probe, SLOT);
        assert_eq!(probe.log, ["set_state(PlayerStateId(0),)"]);
    }
}
