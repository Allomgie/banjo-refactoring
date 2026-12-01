//! The egg fire (`EggFire`, `ba/egg/fire.c`): the fire rate's state machine per egg kind, the
//! queue of follow-up shots and their sounds, the shot's ray from the cursor through the camera,
//! the egg's spawn, the shot's sound and the use of the ability.
//!
//! Equivalence decisions:
//! - The `u8` queues of sounds wrap at 256 (`wrapping_add`, `wrapping_sub`), as the C's byte
//!   arithmetic does.
//! - `func_80800008_baeggfire` is declared with two parameters and called with three: the
//!   third is ignored.
//! - The timed callbacks (`baeggfire_entrypoint_1` and `_2`) are called with the slot; the
//!   original fetches the player with `func_800F53D0` without an argument, which takes the slot
//!   from the register.

use crate::actors::player::abilities::eggs::cursor::{EggCursorMode, pulse_egg_cursor};
use crate::actors::player::abilities::eggs::spawn::{
    fire_egg_from, play_kind_sound, play_launch_sound,
};
use crate::actors::player::abilities::first_person::{FirstPersonBounds, FirstPersonServices};
use crate::actors::player::{AbilityId, EggKind, PlayerSlot, PlayersState};
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::TimedCall;

/// The seconds a launch sound's follow-up waits.
const LAUNCH_SOUND_WAIT: f32 = 0.25;
/// The seconds a kind's sound's follow-up waits.
const KIND_SOUND_WAIT: f32 = 0.17;
/// The ability the game counts a shot with.
const ABILITY_SHOT: AbilityId = AbilityId(0x43);
/// The depth the shot's ray is unprojected at.
const RAY_DEPTH: f32 = 100.0;
/// How far from the origin a shot starts.
const SPAWN_DISTANCE: f32 = 100.0;
/// The golden egg's speed.
const GOLDEN_SPEED: f32 = 5000.0;
/// The other eggs' speed.
const SPEED: f32 = 3000.0;
/// The screen's centre, where the ray goes when the cursor is idle.
const SCREEN_CENTRE: (f32, f32) = (152.0, 114.0);

/// U3 T4. +0x6C (0x14 bytes).
#[derive(Default)]
pub struct EggFire {
    pub cooldown: f32,
    pub burst_count: i32,
    pub state: EggFireState,
    pub requested: bool,
    pub kind: EggKind,
    pub kind_sounds: u8,
    pub launch_sounds: u8,
    pub sound_timer_running: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EggFireState(pub i32);

impl EggFire {
    /// Whether a shot is under way: the fire state is 2 or more.
    #[must_use]
    #[doc(alias = "baeggfire_entrypoint_8")]
    pub fn shot_pending(&self) -> bool {
        self.state.0 >= 2
    }

    /// Asks for a shot (`baeggfire_entrypoint_7`).
    #[doc(alias = "baeggfire_entrypoint_7")]
    pub fn request(&mut self) {
        self.requested = true;
    }

    /// Queues one follow-up sound: of the launch when `launch`, else of the kind
    /// (`func_80800008_baeggfire`).
    #[doc(alias = "func_80800008_baeggfire")]
    pub fn queue_sound(&mut self, launch: bool) {
        if launch {
            self.launch_sounds = self.launch_sounds.wrapping_add(1);
        } else {
            self.kind_sounds = self.kind_sounds.wrapping_add(1);
        }
    }

    /// Clears the queues of follow-up sounds and the running flag (`func_80800040_baeggfire`).
    #[doc(alias = "func_80800040_baeggfire")]
    pub fn clear_queues(&mut self) {
        self.launch_sounds = 0;
        self.kind_sounds = 0;
        self.sound_timer_running = false;
    }
}

/// The shot's ray: the cursor (the screen's centre while the cursor is idle) unprojected through
/// the camera; where it starts and which way it goes (`baeggfire_entrypoint_3`).
#[doc(alias = "baeggfire_entrypoint_3")]
pub fn shot_ray<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> (Vec3, Vec3) {
    let cursor = &world.player(player).egg_cursor;
    let (x, y) = if cursor.mode() == EggCursorMode::Idle {
        SCREEN_CENTRE
    } else {
        cursor.position()
    };
    let (flat_x, flat_y) = world.scale_to_viewport(player, x, y);
    let mut point = Vec3::ZERO;
    vec3::set(&mut point, flat_x, flat_y, RAY_DEPTH);
    let target = world.unproject_to_world(player, &point);
    let origin = world.view_position(player);
    let mut direction = Vec3::ZERO;
    vec3::subtract(&mut direction, &target, &origin);
    vec3::set_length(&mut direction, 1.0);
    (origin, direction)
}

/// Leaves the firing: the sound goes positional (`baeggfire_entrypoint_4`).
#[doc(alias = "baeggfire_entrypoint_4")]
pub fn leave_firing<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).sounds.set_positional(1);
}

/// Enters the firing: the cooldown, the request and the state reset, the state ready, the sound
/// not positional, the queues cleared (`baeggfire_entrypoint_5`).
#[doc(alias = "baeggfire_entrypoint_5")]
pub fn enter_firing<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let fire = &mut world.player_mut(player).egg_fire;
    fire.cooldown = 0.0;
    fire.requested = false;
    fire.state = EggFireState(0);
    set_fire_state(world, player, EggFireState(1));
    let block = world.player_mut(player);
    block.sounds.set_positional(0);
    block.egg_fire.clear_queues();
}

/// Starts the next queued follow-up sound and schedules the call that frees the way for the next
/// (`func_808000B8_baeggfire`).
#[doc(alias = "func_808000B8_baeggfire")]
pub fn pump_sounds<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let fire = &world.player(player).egg_fire;
    if fire.sound_timer_running {
        return;
    }
    let slot = player.0 as u32;
    if fire.launch_sounds != 0 {
        world.timed_calls_mut().schedule(
            LAUNCH_SOUND_WAIT,
            TimedCall::OneArg(launch_sound_done::<W>, slot),
        );
        world.player_mut(player).egg_fire.sound_timer_running = true;
        play_launch_sound(world, player);
        let fire = &mut world.player_mut(player).egg_fire;
        fire.launch_sounds = fire.launch_sounds.wrapping_sub(1);
    } else if fire.kind_sounds != 0 {
        world.timed_calls_mut().schedule(
            KIND_SOUND_WAIT,
            TimedCall::OneArg(kind_sound_done::<W>, slot),
        );
        world.player_mut(player).egg_fire.sound_timer_running = true;
        let kind = world.player(player).egg_fire.kind;
        play_kind_sound(world, player, kind);
        let fire = &mut world.player_mut(player).egg_fire;
        fire.kind_sounds = fire.kind_sounds.wrapping_sub(1);
    }
}

/// Sets the fire state and its cooldown (`func_80800180_baeggfire`).
#[doc(alias = "func_80800180_baeggfire")]
pub fn set_fire_state<W: FirstPersonBounds>(
    world: &mut W,
    player: PlayerSlot,
    state: EggFireState,
) {
    world.player_mut(player).egg_fire.state = state;
    match state.0 {
        1 => {
            let fire = &mut world.player_mut(player).egg_fire;
            fire.cooldown = 0.0;
            fire.burst_count = 0;
            fire.requested = false;
        }
        2 => {
            let kind = world.player(player).egg_fire.kind;
            let rapid = world.egg_rapid(player, kind);
            world.player_mut(player).egg_fire.cooldown = if rapid != 0 { 0.15 } else { 0.28 };
        }
        3 => world.player_mut(player).egg_fire.cooldown = 0.2,
        4 => world.player_mut(player).egg_fire.cooldown = 0.5,
        _ => {}
    }
}

/// Fires one egg: the burst's state, the shot along the cursor's ray, the cursor's pulse and the
/// ability's use (`func_80800250_baeggfire`).
#[doc(alias = "func_80800250_baeggfire")]
pub fn fire_egg<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let rapid = {
        let kind = world.player(player).egg_fire.kind;
        world.egg_rapid(player, kind) != 0
    };
    if world.player(player).egg_fire.burst_count == 0 {
        let selected = world.selected_egg(player);
        world.player_mut(player).egg_fire.kind = selected;
    }
    let burst_size = {
        let kind = world.player(player).egg_fire.kind;
        world.egg_burst(player, kind)
    };
    let count = world.player(player).egg_fire.burst_count;
    if count == 0 {
        world.player_mut(player).egg_fire.queue_sound(true);
        set_fire_state(
            world,
            player,
            EggFireState(if burst_size == 1 { 4 } else { 2 }),
        );
    } else if rapid || count < burst_size - 1 {
        world.player_mut(player).egg_fire.queue_sound(false);
        set_fire_state(world, player, EggFireState(2));
    } else {
        world.player_mut(player).egg_fire.queue_sound(false);
        set_fire_state(world, player, EggFireState(4));
    }
    let fire = &mut world.player_mut(player).egg_fire;
    if rapid {
        fire.burst_count = 1;
    } else {
        fire.burst_count += 1;
    }
    fire.requested = false;
    let kind = fire.kind;
    let (origin, mut direction) = shot_ray(world, player);
    vec3::set_length(&mut direction, SPAWN_DISTANCE);
    let mut spawn_point = Vec3::ZERO;
    vec3::add(&mut spawn_point, &origin, &direction);
    let speed = if kind == EggKind::GOLDEN {
        GOLDEN_SPEED
    } else {
        SPEED
    };
    vec3::set_length(&mut direction, speed);
    fire_egg_from(world, player, kind, &origin, &spawn_point, &direction);
    pulse_egg_cursor(world, player);
    FirstPersonServices::use_ability(world, ABILITY_SHOT);
}

/// The frame's update of the fire state machine (`baeggfire_entrypoint_6`).
#[doc(alias = "baeggfire_entrypoint_6")]
#[allow(clippy::collapsible_match)] // the tests have side effects: a guard would hide them
pub fn update_firing<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    pump_sounds(world, player);
    match world.player(player).egg_fire.state.0 {
        1 => {
            if world.player(player).egg_fire.requested {
                fire_egg(world, player);
            }
        }
        2 => {
            if step_cooldown(world, player) {
                set_fire_state(world, player, EggFireState(3));
            }
        }
        3 => {
            if step_cooldown(world, player) {
                set_fire_state(world, player, EggFireState(1));
            }
            if world.player(player).egg_fire.requested {
                fire_egg(world, player);
            }
        }
        4 => {
            if step_cooldown(world, player) {
                set_fire_state(world, player, EggFireState(1));
            }
        }
        _ => {}
    }
}

/// Counts the cooldown down by the frame's time; whether it ran out (`func_800D9078`).
fn step_cooldown<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let mut cooldown = world.player(player).egg_fire.cooldown;
    let done = world.frame_time().step_timer(&mut cooldown);
    world.player_mut(player).egg_fire.cooldown = cooldown;
    done
}

/// The timed call after a launch sound: the way is free and a kind sound is queued
/// (`baeggfire_entrypoint_1`).
#[doc(alias = "baeggfire_entrypoint_1")]
pub fn launch_sound_done<W: FirstPersonBounds>(world: &mut W, slot: u32) {
    let fire = &mut world.player_mut(PlayerSlot(slot as i32)).egg_fire;
    fire.sound_timer_running = false;
    fire.queue_sound(false);
}

/// The timed call after a kind sound: the way is free (`baeggfire_entrypoint_2`).
#[doc(alias = "baeggfire_entrypoint_2")]
pub fn kind_sound_done<W: FirstPersonBounds>(world: &mut W, slot: u32) {
    world
        .player_mut(PlayerSlot(slot as i32))
        .egg_fire
        .sound_timer_running = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_is_pending_from_state_two_on() {
        let fire = |state| EggFire {
            cooldown: 0.0,
            burst_count: 0,
            state: EggFireState(state),
            requested: false,
            kind: EggKind::NONE,
            kind_sounds: 0,
            launch_sounds: 0,
            sound_timer_running: false,
        };
        assert!(!fire(1).shot_pending());
        assert!(fire(2).shot_pending());
        assert!(!fire(-5).shot_pending());
        assert!(fire(i32::MAX).shot_pending());
    }
}
