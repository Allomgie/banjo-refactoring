//! A world for the unit tests of the four walking modes: a roster with two players, a log of every
//! service call and scripted answers (test support, not part of the port).

use super::{DroneSharedServices, DroneWalkServices};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::movement::physics::{GotoEasing, GotoStepHook};
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::state_machine::form_data::{AnimationTable, StateAnimation};
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    ControlMask, InterruptId, InterruptReply, Player, PlayerAnimUpdateMode, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, Players, PlayersState, TransformationId, TransformationMask,
    TurnMode, YawUpdateMode,
};
use bt_assets::anim::AnimationSettings;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
use std::collections::BTreeMap;

/// The player the modes run for.
pub(crate) const SLOT: PlayerSlot = PlayerSlot(1);

#[derive(Default)]
pub(crate) struct WalkProbe {
    pub(crate) players: Players<WalkProbe>,
    pub(crate) log: Vec<String>,
    ints: BTreeMap<&'static str, i64>,
    floats: BTreeMap<&'static str, f32>,
    vecs: BTreeMap<&'static str, Vec3>,
    /// The hooks the last `goto_set_hooks` stored.
    pub(crate) easing: Option<GotoEasing<WalkProbe>>,
    pub(crate) on_step: Option<GotoStepHook<WalkProbe>>,
}

impl WalkProbe {
    /// The synthetic sine table of the tests of `bt_core::math` (not the game's, D-18).
    fn install_test_table() {
        use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).unwrap().install();
    }

    pub(crate) fn new() -> Self {
        Self::install_test_table();
        let mut probe = WalkProbe::default();
        let mut player = Player::new(SLOT);
        player.animation.controller = Some(AnimationController::new(
            &mut PoseCache::new(),
            &AnimationSettings::new(0),
        ));
        probe.players.slots[SLOT.index()] = Some(Box::new(player));
        probe.set_float("frame_delta", 0.05);
        probe
    }

    /// Scripts an integer answer (also a bool: 0 or 1) by the method's name.
    pub(crate) fn set(&mut self, key: &'static str, value: i64) {
        self.ints.insert(key, value);
    }

    /// Scripts a float answer by the method's name.
    pub(crate) fn set_float(&mut self, key: &'static str, value: f32) {
        self.floats.insert(key, value);
    }

    /// Scripts a vector answer by the method's name.
    pub(crate) fn set_vec(&mut self, key: &'static str, value: Vec3) {
        self.vecs.insert(key, value);
    }

    fn int(&self, key: &'static str) -> i64 {
        self.ints.get(key).copied().unwrap_or(0)
    }

    fn flag(&self, key: &'static str) -> bool {
        self.int(key) != 0
    }

    fn float(&self, key: &'static str) -> f32 {
        self.floats.get(key).copied().unwrap_or(0.0)
    }

    fn state(&self, key: &'static str) -> PlayerStateId {
        PlayerStateId(self.int(key) as i32)
    }

    fn log(&mut self, text: String) {
        self.log.push(text);
    }

    /// The calls whose log line starts with `name`.
    pub(crate) fn calls(&self, name: &str) -> Vec<&str> {
        self.log
            .iter()
            .filter(|line| line.starts_with(name))
            .map(String::as_str)
            .collect()
    }

    pub(crate) fn me(&mut self) -> &mut Player<WalkProbe> {
        self.player_mut(SLOT)
    }
}

impl PoseBuffers for WalkProbe {
    type Buffer = ();
    fn allocate_pose(&mut self) -> PoseHandle {
        unreachable!()
    }
    fn release_pose(&mut self, _: PoseHandle) {
        unreachable!()
    }
    fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
        unreachable!()
    }
    fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
        unreachable!()
    }
    fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
        unreachable!()
    }
}

impl AnimationEvaluator for WalkProbe {
    type Asset = ();
    fn animation_asset(&mut self, _: i16) -> Self::Asset {
        unreachable!()
    }
    fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
        unreachable!()
    }
}

impl PlayersState for WalkProbe {
    fn players(&self) -> &Players<Self> {
        &self.players
    }
    fn players_mut(&mut self) -> &mut Players<Self> {
        &mut self.players
    }
}

/// A method that logs its arguments and answers nothing.
macro_rules! logged {
    ($name:ident($($arg:ident: $ty:ty),*)) => {
        fn $name(&mut self, _: PlayerSlot, $($arg: $ty),*) {
            self.log(format!(concat!(stringify!($name), "{:?}"), ($($arg,)*)));
        }
    };
}

/// A method that logs its call and answers a scripted flag.
macro_rules! flag {
    ($name:ident) => {
        fn $name(&mut self, _: PlayerSlot) -> bool {
            self.log(stringify!($name).to_string());
            self.flag(stringify!($name))
        }
    };
}

/// A method that logs its call and answers a scripted state.
macro_rules! state {
    ($name:ident) => {
        fn $name(&mut self, _: PlayerSlot) -> PlayerStateId {
            self.log(stringify!($name).to_string());
            self.state(stringify!($name))
        }
    };
}

/// A method that logs its call and answers a scripted float.
macro_rules! float {
    ($name:ident) => {
        fn $name(&mut self, _: PlayerSlot) -> f32 {
            self.log(stringify!($name).to_string());
            self.float(stringify!($name))
        }
    };
}

/// A method that logs its call only.
macro_rules! call {
    ($name:ident) => {
        fn $name(&mut self, _: PlayerSlot) {
            self.log(stringify!($name).to_string());
        }
    };
}

impl DroneWalkServices for WalkProbe {
    flag!(in_water);

    call!(play_step_sound);

    flag!(is_locked);
    state!(locked_rest_state);
    call!(disable_marker_collision);
    call!(enable_marker_collision);

    flag!(is_stable);
    flag!(walks_on_ground);
    call!(stop_horizontal);
    fn velocity(&mut self, _: PlayerSlot) -> Vec3 {
        self.log("velocity".to_string());
        self.vecs.get("velocity").copied().unwrap_or(Vec3::ZERO)
    }
    call!(update_speed_animation);
    fn keep_position(&mut self, _: PlayerSlot) -> i32 {
        self.log("keep_position".to_string());
        self.int("keep_position") as i32
    }
    fn set_warp_lock(&mut self, locked: i32) {
        self.log(format!("set_warp_lock{:?}", (locked,)));
    }
    logged!(push_control_mask(mask: ControlMask));
    call!(pop_control_mask);
    call!(call_on_arrival);

    logged!(goto_set_timed(timed: u8));

    logged!(goto_set_speed(speed: f32));
    logged!(goto_set_gravity(gravity: u8));

    call!(goto_arrive);

    float!(stick_zone_position);
    fn stick_zone(&mut self, _: PlayerSlot) -> StickZone {
        self.log("stick_zone".to_string());
        if self.flag("stick_zone") {
            StickZone::First
        } else {
            StickZone::Dead
        }
    }
    call!(push_stick_zones);
    call!(pop_stick_zones);
    logged!(set_stick_zone_max(zone: i32, value: f32));
    logged!(set_vertical_velocity(velocity: f32));
    float!(vertical_velocity);
    logged!(set_gravity(gravity: f32));
    fn has_transformation_in(&mut self, _: PlayerSlot, mask: TransformationMask) -> bool {
        self.log(format!("has_transformation_in{:?}", (mask,)));
        self.flag("has_transformation_in")
    }
    flag!(can_grip_grab);
    fn about_to_land(&mut self, _: PlayerSlot, height: i32) -> bool {
        self.log(format!("about_to_land{:?}", (height,)));
        self.flag("about_to_land")
    }
    fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
        self.log("player_position".to_string());
        self.vecs
            .get("player_position")
            .copied()
            .unwrap_or(Vec3::ZERO)
    }
    logged!(play_sound(sound: i32, pitch: f32, volume: i32));
    logged!(impact_shake(strength: i32, duration: i32));
    call!(puff_burst);
    fn health(&mut self, _: PlayerSlot) -> i32 {
        self.log("health".to_string());
        self.int("health") as i32
    }
    state!(death_state);
    flag!(animation_is_stopped);
    logged!(start_animation_once(animation: i32, duration: f32));
    call!(first_person_off_if_active);

    fn slide_animation(&mut self, _: PlayerSlot, downhill: bool) -> StateAnimation {
        self.log(format!("slide_animation{:?}", (downhill,)));
        StateAnimation {
            state: 0,
            animation: self.int("animation") as i16,
            duration: self.float("duration"),
        }
    }
    logged!(set_pitch_rate(limit: f32, rate: f32));
    call!(play_slide_loop);
    flag!(slip_requested);
    fn floor_normal(&mut self, _: PlayerSlot) -> Vec3 {
        self.log("floor_normal".to_string());
        self.vecs.get("floor_normal").copied().unwrap_or(Vec3::ZERO)
    }
    float!(player_yaw);
    logged!(set_target_yaw(yaw: f32));
    float!(target_yaw);
    float!(stick_distance);
    float!(stick_angle_in_view);
    logged!(set_ideal_pitch(pitch: f32));
    call!(skid_puff);
    fn button_pressed(&mut self, _: PlayerSlot, button: ControllerButton) -> bool {
        self.log(format!("button_pressed{:?}", (button,)));
        self.flag("button_pressed")
    }
    state!(jumping_state);
    logged!(force_camera(mode: u8));
    call!(clear_forced_camera);

    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) {
        self.log(format!("send_to_marker{:?}", (marker, message, argument)));
    }
    logged!(set_animation_duration(duration: f32));
}
impl DroneSharedServices for WalkProbe {
    fn transformation(&mut self, _: PlayerSlot) -> TransformationId {
        self.log("transformation".to_string());
        TransformationId(self.int("transformation") as u8)
    }
    fn state_animation(&mut self, _: PlayerSlot, table: AnimationTable) -> StateAnimation {
        self.log(format!("state_animation{:?}", (table,)));
        StateAnimation {
            state: 0,
            animation: self.int("animation") as i16,
            duration: self.float("duration"),
        }
    }
    logged!(play_loop_smooth(animation: i32, duration: f32));
    fn set_modes(
        &mut self,
        _: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    ) {
        self.log(format!("set_modes{:?}", (animation, yaw, turn, physics)));
    }
    logged!(set_state(state: PlayerStateId));
    state!(resting_state);
    state!(falling_state);
    fn frame_delta(&mut self) -> f32 {
        self.log("frame_delta".to_string());
        self.float("frame_delta")
    }
    logged!(set_keep_position(value: i32));
    logged!(set_target_speed(speed: f32));
    logged!(set_ideal_yaw(yaw: f32));
    fn interrupt_code(&mut self, _: PlayerSlot) -> InterruptId {
        self.log("interrupt_code".to_string());
        InterruptId(self.int("interrupt_code") as i32)
    }
    logged!(set_reply(reply: InterruptReply));
    call!(goto_reset);
    fn goto_set_destination(&mut self, _: PlayerSlot, point: &Vec3) {
        self.log(format!("goto_set_destination{:?}", (point,)));
    }
    logged!(goto_set_duration(duration: f32));
    fn goto_set_hooks(
        &mut self,
        _: PlayerSlot,
        easing: Option<GotoEasing<Self>>,
        on_step: Option<GotoStepHook<Self>>,
    ) {
        self.log(format!(
            "goto_set_hooks{:?}",
            (easing.is_some(), on_step.is_some())
        ));
        self.easing = easing;
        self.on_step = on_step;
    }
    call!(goto_start);
    flag!(goto_arrived);
    float!(goto_distance_left);
    fn play_voice_with_volume(&mut self, _: PlayerSlot, _: i32, _: f32, _: i32) {
        unreachable!(
            "DroneSharedServices::play_voice_with_volume is not reached by this file's tests"
        )
    }
    fn set_collision_mode(&mut self, _: PlayerSlot, _: CollisionMode) {
        unreachable!("DroneSharedServices::set_collision_mode is not reached by this file's tests")
    }
    fn reload_model(&mut self, _: PlayerSlot) {
        unreachable!("DroneSharedServices::reload_model is not reached by this file's tests")
    }
}

impl StateAnswers for WalkProbe {
    fn answer_interrupt(&mut self, _: PlayerSlot) {
        self.log("answer_interrupt".to_string());
    }
    fn answer_interrupt_later(&mut self, _: PlayerSlot) {
        self.log("answer_interrupt_later".to_string());
    }
    fn answer_interrupt_carrying(&mut self, _: PlayerSlot) {
        unreachable!("StateAnswers::answer_interrupt_carrying is not reached by this file's tests")
    }
    fn drone_state(&mut self, _: PlayerSlot, _: DroneRequest<'_>) -> PlayerStateId {
        unreachable!("StateAnswers::drone_state is not reached by this file's tests")
    }
    fn state_from_flags(&mut self, _: PlayerSlot, _: PlayerStateId) -> PlayerStateId {
        unreachable!("StateAnswers::state_from_flags is not reached by this file's tests")
    }
    fn attack_state(&mut self, _: PlayerSlot, _: PlayerStateId, _: bool) -> PlayerStateId {
        unreachable!("StateAnswers::attack_state is not reached by this file's tests")
    }
}
