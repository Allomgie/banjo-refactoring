//! `actors::player::states::kazooie::jump` (TU `bs/kaz/jump.c`): Kazooie alone in the air. The
//! jump (0xBD), the fall (0xDF), the uncontrolled drop (0xE1) and the pitch-spinning tumble (0xE0)
//! with their state tables.
//!
//! Equivalence decisions:
//! - The scratch words are views: the jump's and the fall's phase (word 0, [`AirPhase`]), the
//!   jump's spring-pad flag (word 2), and the fall's "came from the leg spring" word (word 3).
//! - Two `if`/`else` pairs of the jump's enter (the vertical velocity, the voice) have equal
//!   branches in the original ("needed for the match"); each is one call here.
//! - The jump's update reads the vertical velocity from a vector it fills, through a second name
//!   of the same stack slot in the C; it is the vertical component of the velocity.
//! - The state tables (`D_80800C40`, `D_80800C50`, `D_80800C60`, `D_80800C70`) are the getters
//!   [`kazooie_jump_hook`], [`kazooie_fall_hook`], [`kazooie_drop_hook`] and
//!   [`kazooie_tumble_hook`].

use super::walk::apply_kazooie_walk_speed;
use super::{
    AirPhase, KazooieBounds, KazooieMovesWorld, flag, hook_of, ids, kazooie_interrupt,
    kazooie_state_exit, leave_kazooie_state, pressed, released, scratch_word, set_scratch_word,
    wants,
};
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::vitals::fall_damage::FallMode;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The phase of the jump, the fall, the drop and the tumble (+0x15C).
const PHASE: usize = 0;
/// The jump's flag "started on a spring pad" (+0x164).
const SPRING_PAD: usize = 2;
/// The fall's word "the state before was the leg spring" (+0x168).
const FROM_LEG_SPRING: usize = 3;

/// The ability the jump's gravity and its exit ask (`func_800C6E38(0xA)`).
const ABILITY_JUMP_GRAVITY: AbilityId = AbilityId(0x0A);
/// The ability the jump's exit uses (`func_800C6DA0(0x3C)`).
const ABILITY_USED_BY_JUMP: AbilityId = AbilityId(0x3C);

/// The animation of the jump, the fall's landing and the drop (`ASSET_A9_…`).
const JUMP_ANIMATION: i16 = 0xA9;
/// The fall's looping animation.
const FALL_ANIMATION: i32 = 0x13B;
/// The tumble's looping animation.
const TUMBLE_ANIMATION: i32 = 0x13C;

/// The tumble's timers.
const TUMBLE_TIMER_0: StepTimerId = StepTimerId(0);
const TUMBLE_TIMER_1: StepTimerId = StepTimerId(1);

/// The phase as the scratch holds it; `None` for a word that is no phase.
fn phase<W: KazooieBounds>(world: &W, player: PlayerSlot) -> Option<AirPhase> {
    AirPhase::from_word(scratch_word(world, player, PHASE))
}

/// The jump's enter hook (`bskazjump_entrypoint_0`, F28): the rise of a jump (velocity 610, gravity
/// -1000), the take-off voice and the flags of the flap and the peck cleared.
#[doc(alias = "bskazjump_entrypoint_0")]
pub fn kazooie_jump_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    let on_pad = world.player(player).flags.get(PlayerFlagId::ON_SPRING_PAD);
    set_scratch_word(world, player, SPRING_PAD, u32::from(on_pad));
    set_scratch_word(world, player, 1, 0);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_duration(1.9);
    controller.set_transition_duration(0.134);
    controller.set_start(0.3);
    controller.set_subrange(0.0, 0.5042);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_kazooie_walk_speed(world, player);
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
    this.physics.set_vertical_velocity(610.0);
    this.physics.set_gravity(-1000.0);
    world.play_voice(player, 0x4432, 1.0);
    let flags = &mut world.player_mut(player).flags;
    flags.clear(PlayerFlagId::HAS_FLAPPED);
    flags.clear(PlayerFlagId::HAS_PECKED);
    set_scratch_word(world, player, PHASE, AirPhase::Rise.word());
}

/// The jump's update hook (`bskazjump_entrypoint_1`, F29): the speed, the gravity of the held
/// button, the phases of the animation, then the exit state (the flap, the wing whack, the glide,
/// the landing, the water).
#[doc(alias = "bskazjump_entrypoint_1")]
pub fn kazooie_jump_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if scratch_word(world, player, SPRING_PAD) != 0 {
        <W as KazooieMovesWorld>::shock_sparks(world, player);
    }
    if !world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::FALL_HANDLED)
    {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_kazooie_walk_speed(world, player);
    }
    let vertical = world.player(player).physics.velocity().y;
    let a_up = released(world, player, ControllerButton::A);
    if (a_up && vertical > 0.0 && scratch_word(world, player, SPRING_PAD) == 0)
        || !world.ability_learned(ABILITY_JUMP_GRAVITY)
    {
        world.reset_gravity(player);
    }
    match phase(world, player) {
        Some(AirPhase::Land) => {}
        Some(AirPhase::Rise) => {
            if world.player(player).animation.controller().is_stopped() {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(0.6667, 4.0);
                set_scratch_word(world, player, PHASE, AirPhase::Fall.word());
            }
            if world.about_to_land(player, 130) {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 1.4);
                set_scratch_word(world, player, PHASE, AirPhase::Land.word());
            }
        }
        Some(AirPhase::Fall) => {
            if world.player(player).animation.is_stopped() {
                next = ids::KAZOOIE_FALL;
            }
            if scratch_word(world, player, SPRING_PAD) != 0 {
                set_scratch_word(world, player, SPRING_PAD, 0);
                next = ids::KAZOOIE_SHOCK_BOUNCE;
            }
            if world.about_to_land(player, 90) {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 2.0);
                set_scratch_word(world, player, PHASE, AirPhase::Land.word());
            }
        }
        None => {}
    }
    // The original asks the button a second time.
    if released(world, player, ControllerButton::A) {
        set_scratch_word(world, player, SPRING_PAD, 0);
    }
    if wants(world, player, Intent::FeatheryFlap) {
        next = ids::FEATHERY_FLAP;
    }
    if wants(world, player, Intent::WingWhack) {
        next = ids::KAZOOIE_AIR_WING_WHACK;
    }
    if wants(world, player, Intent::Glide) && world.player(player).physics.vertical_velocity() < 0.0
    {
        next = ids::KAZOOIE_GLIDE;
    }
    if world.is_stable(player) {
        world.refresh_footsteps(player);
        next = landing_state(world, player);
    }
    if vertical < 0.0 && world.in_water(player) {
        next = ids::FALL_INTO_WATER;
    }
    world.set_state(player, next);
}

/// The state a landing goes on to: the idle from the dead zone, the run in shoes, else the walk.
fn landing_state<W: KazooieBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let this = world.player(player);
    if this.stick.zone() == StickZone::Dead {
        ids::KAZOOIE_LAND
    } else if this.wears_shoes() {
        ids::KAZOOIE_RUN
    } else {
        ids::KAZOOIE_WALK
    }
}

/// The jump's exit hook (`bskazjump_entrypoint_2`, F30 with the table's getter): the gravity
/// ability's use, the gravity back to the default, the common exit.
#[doc(alias = "bskazjump_entrypoint_2")]
pub fn kazooie_jump_exit<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    if world.ability_learned(ABILITY_JUMP_GRAVITY) {
        world.use_ability(ABILITY_USED_BY_JUMP);
    }
    world.reset_gravity(player);
    leave_kazooie_state(world, player);
}

/// The jump's state table (`D_80800C40_bskazjump`, `bskazjump_entrypoint_3`).
#[doc(alias = "bskazjump_entrypoint_3")]
#[must_use]
pub fn kazooie_jump_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_jump_exit::<W>,
        kazooie_jump_enter::<W>,
        kazooie_jump_update::<W>,
        <W as KazooieMovesWorld>::claw_clamber_interrupt,
    )
}

/// Sets the fall's phase (`func_808004C4_bskazjump`): 1 loops the falling animation, 2 starts the
/// landing's from its point; any other value is only stored.
#[doc(alias = "func_808004C4_bskazjump")]
pub fn set_fall_phase<W: KazooieBounds>(world: &mut W, player: PlayerSlot, phase: AirPhase) {
    let settings = world.animation_settings();
    let animation = &mut world.player_mut(player).animation;
    match phase {
        AirPhase::Fall => animation.play_loop_smooth(&settings, FALL_ANIMATION, 0.4),
        AirPhase::Land => {
            let controller = animation.controller_mut();
            controller.reset(&settings);
            controller.set_animation_index(JUMP_ANIMATION);
            controller.set_start(0.6922);
            controller.set_duration(2.0);
            controller.set_playback_type(PlaybackType::Once);
            controller.start();
        }
        AirPhase::Rise => {}
    }
    set_scratch_word(world, player, PHASE, phase.word());
}

/// The fall's enter hook (`bskazjump_entrypoint_5`, F31).
#[doc(alias = "bskazjump_entrypoint_5")]
pub fn kazooie_fall_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    let from_spring = world.player(player).state.previous() == ids::KAZOOIE_LEG_SPRING;
    set_scratch_word(world, player, FROM_LEG_SPRING, u32::from(from_spring));
    let this = world.player_mut(player);
    if !this.flags.is_clear(flag::RISING) && this.physics.vertical_velocity() > 700.0 {
        this.physics.set_vertical_velocity(700.0);
    }
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    set_scratch_word(world, player, PHASE, AirPhase::Rise.word());
    if world.about_to_land(player, 100) {
        set_fall_phase(world, player, AirPhase::Land);
    } else {
        set_fall_phase(world, player, AirPhase::Fall);
    }
}

/// The fall's update hook (`bskazjump_entrypoint_6`, F31): the speed, the damage ahead, the glide,
/// the flap, the landing's animation, then the wing whack, the water and the landing.
#[doc(alias = "bskazjump_entrypoint_6")]
pub fn kazooie_fall_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let handled = !world
        .player(player)
        .flags
        .is_clear(PlayerFlagId::FALL_HANDLED);
    if handled {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_kazooie_walk_speed(world, player);
    }
    if phase(world, player) == Some(AirPhase::Fall) {
        if world.will_take_fall_damage(player) {
            next = ids::KAZOOIE_TUMBLE;
        }
        if wants(world, player, Intent::Glide)
            && (scratch_word(world, player, FROM_LEG_SPRING) == 0
                || pressed(world, player, ControllerButton::Z))
        {
            next = ids::KAZOOIE_GLIDE;
        }
        if wants(world, player, Intent::FeatheryFlap) {
            next = ids::FEATHERY_FLAP;
        }
        if world.about_to_land(player, 100) {
            set_fall_phase(world, player, AirPhase::Land);
        }
    }
    if !handled {
        if !world.is_stable(player) && wants(world, player, Intent::WingWhack) {
            next = ids::KAZOOIE_AIR_WING_WHACK;
        }
        if world.in_water(player) {
            next = ids::FALL_INTO_WATER;
        }
    } else if world.in_water(player) {
        world.cancel_held_jiggy_dance(player);
    }
    if world.is_stable(player) {
        world.refresh_footsteps(player);
        next = landing_state(world, player);
    }
    world.set_state(player, next);
}

/// The fall's state table (`D_80800C50_bskazjump`, `bskazjump_entrypoint_7`).
#[doc(alias = "bskazjump_entrypoint_7")]
#[must_use]
pub fn kazooie_fall_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_state_exit::<W>,
        kazooie_fall_enter::<W>,
        kazooie_fall_update::<W>,
        <W as KazooieMovesWorld>::claw_clamber_interrupt,
    )
}

/// The drop's enter hook (`bskazjump_entrypoint_8`, F32): the landing animation held still, the
/// yaw towards the view, no velocity, the marker not collidable.
#[doc(alias = "bskazjump_entrypoint_8")]
pub fn kazooie_drop_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_transition_duration(0.3);
    controller.set_duration(1.9);
    controller.set_start(0.6667);
    controller.set_playback_type(PlaybackType::Stopped);
    controller.start();
    let yaw = world.yaw_to_view(player);
    world.player_mut(player).yaw.set_ideal(yaw);
    // The original sets the four modes one by one here (not through `func_8009FFD8`).
    let this = world.player_mut(player);
    // `func_8008CA4C(self, 1)` stores the dual update (the oracle shows 4).
    this.animation.mode = PlayerAnimUpdateMode::DUAL;
    this.yaw.set_update_mode(YawUpdateMode(1));
    this.turn_control.mode = TurnMode(3);
    set_physics_mode(world, player, PlayerPhysicsMode(6));
    let this = world.player_mut(player);
    this.physics.set_target_speed(0.0);
    this.physics.set_velocity(None);
    set_scratch_word(world, player, PHASE, AirPhase::Fall.word());
    world.disable_marker_collision(player);
}

/// The drop's update hook (`bskazjump_entrypoint_9`): the animation runs on near the floor, the
/// idle on the ground.
#[doc(alias = "bskazjump_entrypoint_9")]
pub fn kazooie_drop_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if phase(world, player) == Some(AirPhase::Fall) && world.about_to_land(player, 90) {
        let controller = world.player_mut(player).animation.controller_mut();
        controller.set_subrange(0.0, 1.0);
        controller.set_duration(2.0);
        controller.set_playback_type(PlaybackType::Once);
        set_scratch_word(world, player, PHASE, AirPhase::Land.word());
    }
    if world.is_stable(player) {
        next = ids::KAZOOIE_IDLE;
    }
    world.set_state(player, next);
}

/// The drop's exit hook (`bskazjump_entrypoint_10`): the marker collidable again, the common exit.
#[doc(alias = "bskazjump_entrypoint_10")]
pub fn kazooie_drop_exit<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    world.enable_marker_collision(player);
    leave_kazooie_state(world, player);
}

/// The drop's state table (`D_80800C60_bskazjump`, `bskazjump_entrypoint_11`).
#[doc(alias = "bskazjump_entrypoint_11")]
#[must_use]
pub fn kazooie_drop_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_drop_exit::<W>,
        kazooie_drop_enter::<W>,
        kazooie_drop_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The tumble's exit hook (`bskazjump_entrypoint_12`): pitch and roll level, the model's height
/// back, the step source stopped, the common exit.
#[doc(alias = "bskazjump_entrypoint_12")]
pub fn kazooie_tumble_exit<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.level_out();
    this.model.set_offset_height(0.0);
    world.stop_voice(player);
    leave_kazooie_state(world, player);
}

/// The tumble's enter hook (`bskazjump_entrypoint_13`): the looping animation, the timers by the
/// fall's mode, the voice of a tracked fall.
#[doc(alias = "bskazjump_entrypoint_13")]
pub fn kazooie_tumble_enter<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    super::enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop(&settings, TUMBLE_ANIMATION, 0.4);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let this = world.player_mut(player);
    this.model.set_offset_height(60.0);
    if this.fall_damage.mode() == FallMode::TRACKING {
        this.step_timers.set(TUMBLE_TIMER_0, 0.5);
        this.step_timers.set(TUMBLE_TIMER_1, 0.41);
        world.play_voice_with_volume(player, 0x4668, 1.0, 22000);
    } else {
        this.step_timers.set(TUMBLE_TIMER_0, 0.0);
        this.step_timers.set(TUMBLE_TIMER_1, 0.01);
    }
    set_scratch_word(world, player, PHASE, AirPhase::Fall.word());
}

/// The tumble's update hook (`bskazjump_entrypoint_14`): the pitch spins 20 degrees each frame
/// once the timer ran out; the water or the floor ends it.
#[doc(alias = "bskazjump_entrypoint_14")]
pub fn kazooie_tumble_update<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let delta = world.frame_delta();
    let timers = &mut world.player_mut(player).step_timers;
    let ended = timers.count_down(TUMBLE_TIMER_1, delta);
    timers.count_down(TUMBLE_TIMER_0, delta);
    if ended {
        world.play_voice_with_volume(player, 0x4667, 1.0, 32000);
    }
    apply_kazooie_walk_speed(world, player);
    let this = world.player_mut(player);
    if this.step_timers.is_zero(TUMBLE_TIMER_1) {
        let ideal = this.pitch.ideal();
        this.pitch.set_ideal(ideal + 20.0);
    }
    if world.in_water(player) {
        next = ids::FALL_INTO_WATER;
    }
    if world.is_stable(player) {
        next = ids::AFTER_TUMBLE;
    }
    world.set_state(player, next);
}

/// The tumble's state table (`D_80800C70_bskazjump`, `bskazjump_entrypoint_15`).
#[doc(alias = "bskazjump_entrypoint_15")]
#[must_use]
pub fn kazooie_tumble_hook<W: KazooieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_tumble_exit::<W>,
        kazooie_tumble_enter::<W>,
        kazooie_tumble_update::<W>,
        kazooie_interrupt::<W>,
    )
}
