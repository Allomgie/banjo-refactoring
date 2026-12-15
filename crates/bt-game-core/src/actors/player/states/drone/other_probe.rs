//! The services of the other modes for the mode tests' world: never reached (test support,
//! generated from the traits' declarations).

use super::mode_probe::ModeProbe;
use super::transform::DronePoseHook;
use super::transform::DroneTransformServices;
use super::vanish::DroneVanishServices;
use super::*;
use crate::actors::player::collision::CollisionMode;
use bt_render::animation::PoseBuffers;
use bt_render::gfx::split_screen::ViewHandle;

impl DroneWalkServices for ModeProbe {
    fn transformation(&mut self, _: PlayerSlot) -> TransformationId {
        unreachable!("DroneWalkServices::transformation is not reached by the mode tests")
    }
    fn in_water(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::in_water is not reached by the mode tests")
    }
    fn state_animation(&mut self, _: PlayerSlot, _: AnimationTable) -> StateAnimation {
        unreachable!("DroneWalkServices::state_animation is not reached by the mode tests")
    }
    fn play_loop_smooth(&mut self, _: PlayerSlot, _: i32, _: f32) {
        unreachable!("DroneWalkServices::play_loop_smooth is not reached by the mode tests")
    }
    fn set_modes(
        &mut self,
        _: PlayerSlot,
        _: PlayerAnimUpdateMode,
        _: YawUpdateMode,
        _: TurnMode,
        _: PlayerPhysicsMode,
    ) {
        unreachable!("DroneWalkServices::set_modes is not reached by the mode tests")
    }
    fn set_state(&mut self, _: PlayerSlot, _: PlayerStateId) {
        unreachable!("DroneWalkServices::set_state is not reached by the mode tests")
    }
    fn resting_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        unreachable!("DroneWalkServices::resting_state is not reached by the mode tests")
    }
    fn falling_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        unreachable!("DroneWalkServices::falling_state is not reached by the mode tests")
    }
    fn play_step_sound(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::play_step_sound is not reached by the mode tests")
    }
    fn set_target_speed(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::set_target_speed is not reached by the mode tests")
    }
    fn set_keep_position(&mut self, _: PlayerSlot, _: i32) {
        unreachable!("DroneWalkServices::set_keep_position is not reached by the mode tests")
    }
    fn frame_delta(&mut self) -> f32 {
        unreachable!("DroneWalkServices::frame_delta is not reached by the mode tests")
    }
    fn set_ideal_yaw(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::set_ideal_yaw is not reached by the mode tests")
    }
    fn interrupt_code(&mut self, _: PlayerSlot) -> InterruptId {
        unreachable!("DroneWalkServices::interrupt_code is not reached by the mode tests")
    }
    fn set_reply(&mut self, _: PlayerSlot, _: InterruptReply) {
        unreachable!("DroneWalkServices::set_reply is not reached by the mode tests")
    }
    fn is_locked(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::is_locked is not reached by the mode tests")
    }
    fn locked_rest_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        unreachable!("DroneWalkServices::locked_rest_state is not reached by the mode tests")
    }
    fn disable_marker_collision(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::disable_marker_collision is not reached by the mode tests")
    }
    fn enable_marker_collision(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::enable_marker_collision is not reached by the mode tests")
    }
    fn is_stable(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::is_stable is not reached by the mode tests")
    }
    fn walks_on_ground(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::walks_on_ground is not reached by the mode tests")
    }
    fn stop_horizontal(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::stop_horizontal is not reached by the mode tests")
    }
    fn velocity(&mut self, _: PlayerSlot) -> Vec3 {
        unreachable!("DroneWalkServices::velocity is not reached by the mode tests")
    }
    fn update_speed_animation(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::update_speed_animation is not reached by the mode tests")
    }
    fn keep_position(&mut self, _: PlayerSlot) -> i32 {
        unreachable!("DroneWalkServices::keep_position is not reached by the mode tests")
    }
    fn set_warp_lock(&mut self, _: i32) {
        unreachable!("DroneWalkServices::set_warp_lock is not reached by the mode tests")
    }
    fn push_control_mask(&mut self, _: PlayerSlot, _: ControlMask) {
        unreachable!("DroneWalkServices::push_control_mask is not reached by the mode tests")
    }
    fn pop_control_mask(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::pop_control_mask is not reached by the mode tests")
    }
    fn call_on_arrival(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::call_on_arrival is not reached by the mode tests")
    }
    fn goto_reset(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::goto_reset is not reached by the mode tests")
    }
    fn goto_set_destination(&mut self, _: PlayerSlot, _: &Vec3) {
        unreachable!("DroneWalkServices::goto_set_destination is not reached by the mode tests")
    }
    fn goto_set_timed(&mut self, _: PlayerSlot, _: u8) {
        unreachable!("DroneWalkServices::goto_set_timed is not reached by the mode tests")
    }
    fn goto_set_duration(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::goto_set_duration is not reached by the mode tests")
    }
    fn goto_set_speed(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::goto_set_speed is not reached by the mode tests")
    }
    fn goto_set_gravity(&mut self, _: PlayerSlot, _: u8) {
        unreachable!("DroneWalkServices::goto_set_gravity is not reached by the mode tests")
    }
    fn goto_start(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::goto_start is not reached by the mode tests")
    }
    fn goto_arrive(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::goto_arrive is not reached by the mode tests")
    }
    fn goto_arrived(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::goto_arrived is not reached by the mode tests")
    }
    fn goto_distance_left(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneWalkServices::goto_distance_left is not reached by the mode tests")
    }
    fn goto_set_hooks(
        &mut self,
        _: PlayerSlot,
        _: Option<GotoEasing<Self>>,
        _: Option<GotoStepHook<Self>>,
    ) {
        unreachable!("DroneWalkServices::goto_set_hooks is not reached by the mode tests")
    }
    fn stick_zone_position(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneWalkServices::stick_zone_position is not reached by the mode tests")
    }
    fn stick_zone(&mut self, _: PlayerSlot) -> StickZone {
        unreachable!("DroneWalkServices::stick_zone is not reached by the mode tests")
    }
    fn push_stick_zones(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::push_stick_zones is not reached by the mode tests")
    }
    fn pop_stick_zones(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::pop_stick_zones is not reached by the mode tests")
    }
    fn set_stick_zone_max(&mut self, _: PlayerSlot, _: i32, _: f32) {
        unreachable!("DroneWalkServices::set_stick_zone_max is not reached by the mode tests")
    }
    fn set_vertical_velocity(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::set_vertical_velocity is not reached by the mode tests")
    }
    fn vertical_velocity(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneWalkServices::vertical_velocity is not reached by the mode tests")
    }
    fn set_gravity(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::set_gravity is not reached by the mode tests")
    }
    fn has_transformation_in(&mut self, _: PlayerSlot, _: TransformationMask) -> bool {
        unreachable!("DroneWalkServices::has_transformation_in is not reached by the mode tests")
    }
    fn can_grip_grab(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::can_grip_grab is not reached by the mode tests")
    }
    fn about_to_land(&mut self, _: PlayerSlot, _: i32) -> bool {
        unreachable!("DroneWalkServices::about_to_land is not reached by the mode tests")
    }
    fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
        unreachable!("DroneWalkServices::player_position is not reached by the mode tests")
    }
    fn play_sound(&mut self, _: PlayerSlot, _: i32, _: f32, _: i32) {
        unreachable!("DroneWalkServices::play_sound is not reached by the mode tests")
    }
    fn impact_shake(&mut self, _: PlayerSlot, _: i32, _: i32) {
        unreachable!("DroneWalkServices::impact_shake is not reached by the mode tests")
    }
    fn puff_burst(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::puff_burst is not reached by the mode tests")
    }
    fn health(&mut self, _: PlayerSlot) -> i32 {
        unreachable!("DroneWalkServices::health is not reached by the mode tests")
    }
    fn death_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        unreachable!("DroneWalkServices::death_state is not reached by the mode tests")
    }
    fn animation_is_stopped(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::animation_is_stopped is not reached by the mode tests")
    }
    fn start_animation_once(&mut self, _: PlayerSlot, _: i32, _: f32) {
        unreachable!("DroneWalkServices::start_animation_once is not reached by the mode tests")
    }
    fn first_person_off_if_active(&mut self, _: PlayerSlot) {
        unreachable!(
            "DroneWalkServices::first_person_off_if_active is not reached by the mode tests"
        )
    }
    fn slide_animation(&mut self, _: PlayerSlot, _: bool) -> StateAnimation {
        unreachable!("DroneWalkServices::slide_animation is not reached by the mode tests")
    }
    fn set_pitch_rate(&mut self, _: PlayerSlot, _: f32, _: f32) {
        unreachable!("DroneWalkServices::set_pitch_rate is not reached by the mode tests")
    }
    fn play_slide_loop(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::play_slide_loop is not reached by the mode tests")
    }
    fn slip_requested(&mut self, _: PlayerSlot) -> bool {
        unreachable!("DroneWalkServices::slip_requested is not reached by the mode tests")
    }
    fn floor_normal(&mut self, _: PlayerSlot) -> Vec3 {
        unreachable!("DroneWalkServices::floor_normal is not reached by the mode tests")
    }
    fn player_yaw(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneWalkServices::player_yaw is not reached by the mode tests")
    }
    fn set_target_yaw(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::set_target_yaw is not reached by the mode tests")
    }
    fn target_yaw(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneWalkServices::target_yaw is not reached by the mode tests")
    }
    fn stick_distance(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneWalkServices::stick_distance is not reached by the mode tests")
    }
    fn stick_angle_in_view(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneWalkServices::stick_angle_in_view is not reached by the mode tests")
    }
    fn set_ideal_pitch(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::set_ideal_pitch is not reached by the mode tests")
    }
    fn skid_puff(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::skid_puff is not reached by the mode tests")
    }
    fn button_pressed(&mut self, _: PlayerSlot, _: ControllerButton) -> bool {
        unreachable!("DroneWalkServices::button_pressed is not reached by the mode tests")
    }
    fn jumping_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        unreachable!("DroneWalkServices::jumping_state is not reached by the mode tests")
    }
    fn force_camera(&mut self, _: PlayerSlot, _: u8) {
        unreachable!("DroneWalkServices::force_camera is not reached by the mode tests")
    }
    fn clear_forced_camera(&mut self, _: PlayerSlot) {
        unreachable!("DroneWalkServices::clear_forced_camera is not reached by the mode tests")
    }
    fn send_to_marker(&mut self, _: MarkerId, _: Message, _: i32) {
        unreachable!("DroneWalkServices::send_to_marker is not reached by the mode tests")
    }
    fn set_animation_duration(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneWalkServices::set_animation_duration is not reached by the mode tests")
    }
}

impl DroneSparkleServices for ModeProbe {
    fn frame_delta(&mut self) -> f32 {
        unreachable!("DroneSparkleServices::frame_delta is not reached by the mode tests")
    }
    fn add_emitter(&mut self, _: i32) -> EmitterId {
        unreachable!("DroneSparkleServices::add_emitter is not reached by the mode tests")
    }
    fn remove_emitter(&mut self, _: EmitterId) {
        unreachable!("DroneSparkleServices::remove_emitter is not reached by the mode tests")
    }
    fn run_particle_script(
        &mut self,
        _: Option<EmitterId>,
        _: Option<&Vec3>,
        _: f32,
        _: &[i16],
    ) -> Option<EmitterId> {
        unreachable!("DroneSparkleServices::run_particle_script is not reached by the mode tests")
    }
    fn set_emitter_asset(&mut self, _: EmitterId, _: i32) {
        unreachable!("DroneSparkleServices::set_emitter_asset is not reached by the mode tests")
    }
}

impl DroneSparkleTablesWorld for ModeProbe {
    fn drone_sparkle_scripts(&self) -> &DroneSparkleScripts {
        unreachable!(
            "DroneSparkleTablesWorld::drone_sparkle_scripts is not reached by the mode tests"
        )
    }
}

impl DroneTransformServices for ModeProbe {
    fn player_own_position(&mut self, _: PlayerSlot) -> Vec3 {
        unreachable!("DroneTransformServices::player_own_position is not reached by the mode tests")
    }
    fn own_height(&mut self, _: PlayerSlot) -> f32 {
        unreachable!("DroneTransformServices::own_height is not reached by the mode tests")
    }
    fn set_own_height(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneTransformServices::set_own_height is not reached by the mode tests")
    }
    fn player_position(&mut self) -> Vec3 {
        unreachable!("DroneTransformServices::player_position is not reached by the mode tests")
    }
    fn set_velocity_box(&mut self, _: EmitterId, _: [i16; 3], _: [i16; 3]) {
        unreachable!("DroneTransformServices::set_velocity_box is not reached by the mode tests")
    }
    fn set_emitter_origin(&mut self, _: EmitterId, _: &Vec3) {
        unreachable!("DroneTransformServices::set_emitter_origin is not reached by the mode tests")
    }
    fn set_start_size_range(&mut self, _: EmitterId, _: f32, _: f32) {
        unreachable!(
            "DroneTransformServices::set_start_size_range is not reached by the mode tests"
        )
    }
    fn spawn_particles(&mut self, _: EmitterId, _: i32) {
        unreachable!("DroneTransformServices::spawn_particles is not reached by the mode tests")
    }
    fn set_screen_tint(&mut self, _: i32, _: i32, _: i32) {
        unreachable!("DroneTransformServices::set_screen_tint is not reached by the mode tests")
    }
    fn set_bone_scale(&mut self, _: <Self as PoseBuffers>::Buffer, _: i32, _: &Vec3) {
        unreachable!("DroneTransformServices::set_bone_scale is not reached by the mode tests")
    }
    fn set_pose_hook(&mut self, _: PlayerSlot, _: Option<DronePoseHook<Self>>) {
        unreachable!("DroneTransformServices::set_pose_hook is not reached by the mode tests")
    }
    fn state_animation(&mut self, _: PlayerSlot, _: AnimationTable) -> StateAnimation {
        unreachable!("DroneTransformServices::state_animation is not reached by the mode tests")
    }
    fn play_loop_smooth(&mut self, _: PlayerSlot, _: i32, _: f32) {
        unreachable!("DroneTransformServices::play_loop_smooth is not reached by the mode tests")
    }
    fn set_modes(
        &mut self,
        _: PlayerSlot,
        _: PlayerAnimUpdateMode,
        _: YawUpdateMode,
        _: TurnMode,
        _: PlayerPhysicsMode,
    ) {
        unreachable!("DroneTransformServices::set_modes is not reached by the mode tests")
    }
    fn clear_velocity(&mut self, _: PlayerSlot) {
        unreachable!("DroneTransformServices::clear_velocity is not reached by the mode tests")
    }
    fn clear_target_velocity(&mut self, _: PlayerSlot) {
        unreachable!(
            "DroneTransformServices::clear_target_velocity is not reached by the mode tests"
        )
    }
    fn set_pitch_ideal(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneTransformServices::set_pitch_ideal is not reached by the mode tests")
    }
    fn set_roll_ideal(&mut self, _: PlayerSlot, _: f32) {
        unreachable!("DroneTransformServices::set_roll_ideal is not reached by the mode tests")
    }
    fn set_collision_mode(&mut self, _: PlayerSlot, _: CollisionMode) {
        unreachable!("DroneTransformServices::set_collision_mode is not reached by the mode tests")
    }
    fn set_physics_mode(&mut self, _: PlayerSlot, _: PlayerPhysicsMode) {
        unreachable!("DroneTransformServices::set_physics_mode is not reached by the mode tests")
    }
    fn transformation(&mut self, _: PlayerSlot) -> TransformationId {
        unreachable!("DroneTransformServices::transformation is not reached by the mode tests")
    }
    fn wanted_transformation(&mut self, _: PlayerSlot) -> u8 {
        unreachable!(
            "DroneTransformServices::wanted_transformation is not reached by the mode tests"
        )
    }
    fn set_transformation(&mut self, _: PlayerSlot, _: TransformationId) {
        unreachable!("DroneTransformServices::set_transformation is not reached by the mode tests")
    }
    fn refill_on_change(&mut self, _: TransformationId, _: TransformationId) {
        unreachable!("DroneTransformServices::refill_on_change is not reached by the mode tests")
    }
    fn reload_model(&mut self, _: PlayerSlot) {
        unreachable!("DroneTransformServices::reload_model is not reached by the mode tests")
    }
    fn play_voice(&mut self, _: PlayerSlot, _: i32, _: f32) {
        unreachable!("DroneTransformServices::play_voice is not reached by the mode tests")
    }
    fn play_voice_with_volume(&mut self, _: PlayerSlot, _: i32, _: f32, _: i32) {
        unreachable!(
            "DroneTransformServices::play_voice_with_volume is not reached by the mode tests"
        )
    }
    fn player_view(&mut self, _: PlayerSlot) -> Option<ViewHandle> {
        unreachable!("DroneTransformServices::player_view is not reached by the mode tests")
    }
    fn move_towards_view(&mut self, _: Option<ViewHandle>, _: &mut Vec3, _: f32) {
        unreachable!("DroneTransformServices::move_towards_view is not reached by the mode tests")
    }
    fn start_shake_at(&mut self, _: i32, _: f32, _: f32, _: &Vec3) {
        unreachable!("DroneTransformServices::start_shake_at is not reached by the mode tests")
    }
    fn announce_again(&mut self, _: PlayerSlot) {
        unreachable!("DroneTransformServices::announce_again is not reached by the mode tests")
    }
    fn resting_state(&mut self, _: PlayerSlot) -> PlayerStateId {
        unreachable!("DroneTransformServices::resting_state is not reached by the mode tests")
    }
    fn set_state(&mut self, _: PlayerSlot, _: PlayerStateId) {
        unreachable!("DroneTransformServices::set_state is not reached by the mode tests")
    }
}

impl DroneVanishServices for ModeProbe {
    fn player_position_of(&mut self, _: PlayerSlot) -> Vec3 {
        unreachable!("DroneVanishServices::player_position_of is not reached by the mode tests")
    }
    fn set_model_alpha(&mut self, _: PlayerSlot, _: i32) {
        unreachable!("DroneVanishServices::set_model_alpha is not reached by the mode tests")
    }
    fn set_model_shown(&mut self, _: PlayerSlot, _: i32) {
        unreachable!("DroneVanishServices::set_model_shown is not reached by the mode tests")
    }
    fn start_music_track(&mut self, _: i32, _: i32) {
        unreachable!("DroneVanishServices::start_music_track is not reached by the mode tests")
    }
    fn stop_music_track_at_zero(&mut self, _: i32) {
        unreachable!(
            "DroneVanishServices::stop_music_track_at_zero is not reached by the mode tests"
        )
    }
    fn fade_music_track(&mut self, _: i32, _: i32, _: i32) {
        unreachable!("DroneVanishServices::fade_music_track is not reached by the mode tests")
    }
}
