//! Test-only: the traits of the rest helpers' bound (`AttackServices`, `WalkServices`, `StateAnswers`,
//! `RestServices`) for worlds whose tests never reach them. A world opts in with
//! `impl UnreachableRestWorld for MyWorld {}`; every method panics.

#![allow(unused_variables)]

use super::super::answers::StateAnswers;
use super::super::beak_barge::AttackServices;
use super::super::rest::RestServices;
use super::super::walk::WalkServices;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::state_machine::form_data::{AnimationTable, StateAnimation};
use crate::actors::player::*;
use crate::subsystems::camera::CameraRef;
use bt_assets::anim::AnimationSettings;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;

/// The marker of a test world whose rest bound is never reached. The interrupt answers are
/// provided methods so that a marker world can override one (for example to log it); the
/// blanket `StateAnswers` impl below forwards to them.
pub(crate) trait UnreachableRestWorld {
    fn answer_interrupt(&mut self, player: PlayerSlot) {
        unreachable!("StateAnswers")
    }
    fn answer_interrupt_later(&mut self, player: PlayerSlot) {
        unreachable!("StateAnswers")
    }
    fn answer_interrupt_carrying(&mut self, player: PlayerSlot) {
        unreachable!("StateAnswers")
    }
    fn drone_state(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId {
        unreachable!("StateAnswers")
    }
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
        unreachable!("StateAnswers")
    }
    fn attack_state(
        &mut self,
        player: PlayerSlot,
        state: PlayerStateId,
        in_air: bool,
    ) -> PlayerStateId {
        unreachable!("StateAnswers")
    }
}

impl<W: UnreachableRestWorld> AttackServices for W {
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool {
        unreachable!("AttackServices")
    }
    fn ability_learned(&mut self, ability: AbilityId) -> bool {
        unreachable!("AttackServices")
    }
    fn apply_walk_speed(&mut self, player: PlayerSlot) {
        unreachable!("AttackServices")
    }
    fn reset_gravity(&mut self, player: PlayerSlot) {
        unreachable!("AttackServices")
    }
    fn reset_terminal_velocity(&mut self, player: PlayerSlot) {
        unreachable!("AttackServices")
    }
    fn impact_shake_quiet(&mut self, player: PlayerSlot, strength: i32, duration: i32) {
        unreachable!("AttackServices")
    }
    fn step(&mut self, player: PlayerSlot, kind: i8) {
        unreachable!("AttackServices")
    }
    fn landing_rings(&mut self, player: PlayerSlot, height: f32) {
        unreachable!("AttackServices")
    }
    fn about_to_land(&mut self, player: PlayerSlot, max_height: i32) -> bool {
        unreachable!("AttackServices")
    }
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32) {
        unreachable!("AttackServices")
    }
    fn rumble(&mut self, player: PlayerSlot, request: RumbleRequest) {
        unreachable!("AttackServices")
    }
    fn fall_damage(&mut self, player: PlayerSlot) -> (i32, i32) {
        unreachable!("AttackServices")
    }
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool {
        unreachable!("AttackServices")
    }
    fn jump_state(&mut self, player: PlayerSlot) -> PlayerStateId {
        unreachable!("AttackServices")
    }
    fn refresh_footsteps(&mut self, player: PlayerSlot) {
        unreachable!("AttackServices")
    }
    fn set_expression(&mut self, player: PlayerSlot, expression: i32) {
        unreachable!("AttackServices")
    }
    fn set_dust_mode(&mut self, player: PlayerSlot, mode: i32) {
        unreachable!("AttackServices")
    }
    fn save_hit_spheres(&mut self, player: PlayerSlot) {
        unreachable!("AttackServices")
    }
    fn restore_hit_spheres(&mut self, player: PlayerSlot) {
        unreachable!("AttackServices")
    }
    fn set_hit_radius(&mut self, player: PlayerSlot, sphere: i32, radius: f32) {
        unreachable!("AttackServices")
    }
    fn set_hit_bone(&mut self, player: PlayerSlot, sphere: i32, bone: i32) {
        unreachable!("AttackServices")
    }
    fn set_hit_height(&mut self, player: PlayerSlot, sphere: i32, height: f32) {
        unreachable!("AttackServices")
    }
    fn set_hit_orbit(
        &mut self,
        player: PlayerSlot,
        sphere: i32,
        pitch: f32,
        angle: f32,
        radius: f32,
    ) {
        unreachable!("AttackServices")
    }
    fn clear_hit_anchor(&mut self, player: PlayerSlot, sphere: i32) {
        unreachable!("AttackServices")
    }
    fn previous_state(&mut self, player: PlayerSlot) -> PlayerStateId {
        unreachable!("AttackServices")
    }
    fn fall_mode(&mut self, player: PlayerSlot) -> i32 {
        unreachable!("AttackServices")
    }
    fn set_fall_mode(&mut self, player: PlayerSlot, mode: i32) {
        unreachable!("AttackServices")
    }
    fn displacement(&mut self, player: PlayerSlot) -> Vec3 {
        unreachable!("AttackServices")
    }
    fn invulnerability_state(&mut self, player: PlayerSlot) -> u8 {
        unreachable!("AttackServices")
    }
    fn make_invulnerable(&mut self, player: PlayerSlot, time: f32) {
        unreachable!("AttackServices")
    }
    fn position(&mut self, player: PlayerSlot) -> Vec3 {
        unreachable!("AttackServices")
    }
    fn button_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool {
        unreachable!("AttackServices")
    }
    fn frame_delta(&mut self) -> f32 {
        unreachable!("AttackServices")
    }
    fn animation_settings(&mut self) -> AnimationSettings {
        unreachable!("AttackServices")
    }
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        unreachable!("AttackServices")
    }
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId) {
        unreachable!("AttackServices")
    }
    fn is_stable(&mut self, player: PlayerSlot) -> bool {
        unreachable!("AttackServices")
    }
    fn in_water(&mut self, player: PlayerSlot) -> bool {
        unreachable!("AttackServices")
    }
    fn use_ability(&mut self, ability: AbilityId) {
        unreachable!("AttackServices")
    }
    fn play_squawk(&mut self, player: PlayerSlot) {
        unreachable!("AttackServices")
    }
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        unreachable!("AttackServices")
    }
    fn play_effect_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
        unreachable!("AttackServices")
    }
    fn area_hit_at_player(&mut self, player: PlayerSlot, radius: f32) {
        unreachable!("AttackServices")
    }
}

impl<W: UnreachableRestWorld> WalkServices for W {
    fn set_footsteps_volume(&mut self, player: PlayerSlot, volume: f32) {
        unreachable!("WalkServices")
    }
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8) {
        unreachable!("WalkServices")
    }
    fn puff_at(&mut self, player: PlayerSlot, yaw: f32, speed: f32) {
        unreachable!("WalkServices")
    }
    fn align_to_floor_scaled(&mut self, player: PlayerSlot, reversed: bool, scale: f32) {
        unreachable!("WalkServices")
    }
    fn apart_and_backpack_free(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn set_backpack_pose(&mut self, player: PlayerSlot, pose: u32) {
        unreachable!("WalkServices")
    }
    fn wants_first_person(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn is_falling_far(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn on_sticky_material(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn slip_requested(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn on_surface_kind(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn duo_meeting_and_together(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn ready_for_duo(&mut self, player: PlayerSlot) -> bool {
        unreachable!("WalkServices")
    }
    fn take_off_shoes_and_swap(&mut self, player: PlayerSlot) {
        unreachable!("WalkServices")
    }
}

impl<W: UnreachableRestWorld> StateAnswers for W {
    fn answer_interrupt(&mut self, player: PlayerSlot) {
        UnreachableRestWorld::answer_interrupt(self, player)
    }
    fn answer_interrupt_later(&mut self, player: PlayerSlot) {
        UnreachableRestWorld::answer_interrupt_later(self, player)
    }
    fn answer_interrupt_carrying(&mut self, player: PlayerSlot) {
        UnreachableRestWorld::answer_interrupt_carrying(self, player)
    }
    fn drone_state(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId {
        UnreachableRestWorld::drone_state(self, player, request)
    }
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
        UnreachableRestWorld::state_from_flags(self, player, state)
    }
    fn attack_state(
        &mut self,
        player: PlayerSlot,
        state: PlayerStateId,
        in_air: bool,
    ) -> PlayerStateId {
        UnreachableRestWorld::attack_state(self, player, state, in_air)
    }
}

impl<W: UnreachableRestWorld> RestServices for W {
    fn control_lock_top(&mut self, player: PlayerSlot) -> ControlLock {
        unreachable!("RestServices")
    }
    fn lock_target(&mut self, player: PlayerSlot) -> Option<Vec3> {
        unreachable!("RestServices")
    }
    fn dynamic_camera(&mut self, player: PlayerSlot) -> Option<CameraRef> {
        unreachable!("RestServices")
    }
    fn set_camera_override(&mut self, camera: CameraRef, value: i32) {
        unreachable!("RestServices")
    }
    fn enter_first_person(&mut self, camera: CameraRef) {
        unreachable!("RestServices")
    }
    fn leave_first_person(&mut self, camera: CameraRef) {
        unreachable!("RestServices")
    }
    fn set_first_person_position(&mut self, camera: CameraRef, position: &Vec3) {
        unreachable!("RestServices")
    }
    fn set_first_person_angles(&mut self, camera: CameraRef, angles: &Vec3) {
        unreachable!("RestServices")
    }
    fn head_anchor(&mut self, player: PlayerSlot) -> Vec3 {
        unreachable!("RestServices")
    }
    fn rest_animation(&mut self, player: PlayerSlot, table: AnimationTable) -> StateAnimation {
        unreachable!("RestServices")
    }
    fn turns_in_rest(&mut self, player: PlayerSlot) -> bool {
        unreachable!("RestServices")
    }
    fn resting_state(&mut self, player: PlayerSlot) -> PlayerStateId {
        unreachable!("RestServices")
    }
    fn first_person_mode(&mut self, player: PlayerSlot) -> FirstPersonMode {
        unreachable!("RestServices")
    }
    fn expression(&mut self, player: PlayerSlot) -> i32 {
        unreachable!("RestServices")
    }
    fn set_expression_after(&mut self, player: PlayerSlot, expression: i32, delay: f32) {
        unreachable!("RestServices")
    }
    fn set_pitch_ideal(&mut self, player: PlayerSlot, pitch: f32) {
        unreachable!("RestServices")
    }
    fn set_roll_ideal(&mut self, player: PlayerSlot, roll: f32) {
        unreachable!("RestServices")
    }
    fn align_to_floor(&mut self, player: PlayerSlot, reversed: bool) {
        unreachable!("RestServices")
    }
}
