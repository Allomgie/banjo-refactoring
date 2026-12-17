//! A world for the unit tests of the six small modes and the dispatcher: a roster with two
//! players, a log of every service call and scripted answers (test support, not part of the port).

use super::{DroneModeServices, DroneSharedServices};
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::movement::physics::{GotoEasing, GotoStepHook};
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::state_machine::form_data::{
    AnimationTable, FallDieProfile, JumpProfile, StateAnimation,
};
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    FirstPersonMode, InterruptId, InterruptReply, Player, PlayerAnimUpdateMode, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, Players, PlayersState, TransformationId, TurnMode, YawUpdateMode,
};
use bt_assets::anim::AnimationSettings;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::pose_cache::PoseCache;
use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
use std::collections::BTreeMap;

/// The player the modes run for.
pub(crate) const SLOT: PlayerSlot = PlayerSlot(1);

#[derive(Default)]
pub(crate) struct ModeProbe {
    pub(crate) players: Players<ModeProbe>,
    pub(crate) log: Vec<String>,
    ints: BTreeMap<&'static str, i64>,
    floats: BTreeMap<&'static str, f32>,
    vecs: BTreeMap<&'static str, Vec3>,
    /// The step hook the last `goto_set_hooks` stored.
    pub(crate) on_step: Option<GotoStepHook<ModeProbe>>,
    /// The velocity the last `set_velocity` stored (`None` stops).
    pub(crate) velocity: Option<Option<Vec3>>,
}

impl ModeProbe {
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
        let mut probe = ModeProbe::default();
        let mut player = Player::new(SLOT);
        player.animation.controller = Some(AnimationController::new(
            &mut PoseCache::new(),
            &AnimationSettings::new(0),
        ));
        probe.players.slots[SLOT.index()] = Some(Box::new(player));
        probe.set_float("frame_delta", 0.05);
        probe.set("clockwork_slot", -1);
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

    pub(crate) fn me(&mut self) -> &mut Player<ModeProbe> {
        self.player_mut(SLOT)
    }
}

impl PoseBuffers for ModeProbe {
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

impl AnimationEvaluator for ModeProbe {
    type Asset = ();
    fn animation_asset(&mut self, _: i16) -> Self::Asset {
        unreachable!()
    }
    fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
        unreachable!()
    }
}

impl PlayersState for ModeProbe {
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

impl DroneModeServices for ModeProbe {
    fn set_velocity(&mut self, _: PlayerSlot, velocity: Option<Vec3>) {
        self.log(format!("set_velocity{:?}", (velocity,)));
        self.velocity = Some(velocity);
    }

    fn first_person_mode(&mut self, _: PlayerSlot) -> FirstPersonMode {
        self.log("first_person_mode".to_string());
        FirstPersonMode(self.int("first_person_mode") as u8)
    }
    logged!(allow_first_person(allowed: i32));
    flag!(first_person_allowed);
    call!(leave_first_person_camera);
    call!(leave_first_person);
    call!(enter_first_person_camera);
    logged!(set_first_person_options(first: i32, second: i32));
    logged!(set_first_person_mode(mode: FirstPersonMode));
    flag!(first_person_by_interrupt);

    float!(ideal_yaw);
    call!(apply_ideal_yaw);
    logged!(start_knockback(mode: i32));
    call!(end_knockback);
    flag!(knockback_landed);
    float!(step_pitch_offset);

    fn clockwork_slot(&mut self) -> PlayerSlot {
        self.log("clockwork_slot".to_string());
        PlayerSlot(self.int("clockwork_slot") as _)
    }
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) {
        self.log(format!("send_interrupt{:?}", (player, interrupt)));
    }

    call!(trigger_death);
    call!(announce_death);
    fn fall_die_profile(&mut self, _: PlayerSlot) -> FallDieProfile {
        self.log("fall_die_profile".to_string());
        FallDieProfile {
            state: 0,
            animation: self.int("animation") as i16,
            values: [
                self.float("duration"),
                self.float("range_start"),
                self.float("range_end"),
            ],
        }
    }
    logged!(play_range_once(animation: i32, duration: f32, start: f32, end: f32));
    logged!(play_range_loop(animation: i32, duration: f32, start: f32, end: f32));

    call!(play_death_music);
    logged!(set_state_camera(mode: i32));
    logged!(set_bounds_check(enabled: i32));
    logged!(set_shadow_enabled(enabled: i32));
    fn track_is_playing(&mut self, track: i32) -> bool {
        self.log(format!("track_is_playing{:?}", (track,)));
        self.flag("track_is_playing")
    }

    fn jump_profile(&mut self, _: PlayerSlot) -> JumpProfile {
        self.log("jump_profile".to_string());
        JumpProfile {
            animation: self.int("animation") as i16,
            values: [self.float("range_start"), self.float("range_end")],
        }
    }
    logged!(set_animation_timer(timer: f32));
    logged!(play_loop_starting_at(animation: i32, duration: f32, start: f32));
    fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
        self.log("player_position".to_string());
        self.vecs
            .get("player_position")
            .copied()
            .unwrap_or(Vec3::ZERO)
    }
}
impl DroneSharedServices for ModeProbe {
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
        self.on_step = on_step;
    }
    call!(goto_start);
    flag!(goto_arrived);
    float!(goto_distance_left);
    logged!(play_voice_with_volume(sound: i32, pitch: f32, volume: i32));
    logged!(set_collision_mode(mode: CollisionMode));
    fn reload_model(&mut self, _: PlayerSlot) {
        unreachable!("DroneSharedServices::reload_model is not reached by this file's tests")
    }
}

impl StateAnswers for ModeProbe {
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
