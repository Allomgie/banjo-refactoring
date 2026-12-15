//! `actors::player::states::swim_underwater` (TU `bs/wim.c`): Banjo and Kazooie swimming under water.
//!
//! Fifteen states share the dive session (state class 11, [`StateClass::DIVE`]): the idle tread, the
//! paddle, the fast stroke, the glide, the hurt, the spin, the bounce, the dive from the surface, the
//! drowning, the locked state, the plunge from a fall, the drone, the underwater split-up, the wait
//! after it and a pose. This module holds the session ([`enter_dive_session`],
//! [`leave_dive_session`]), the helpers the strokes share, the thin interrupt hooks and the
//! services; each state's submodule holds its hooks and its getter.
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; every hook takes the world and the
//!   slot. The bound is [`DiveBounds`]: Kazooie's moves' bound ([`KazooieMovesBounds`], which
//!   already names the generic helpers of the state family: the state, the modes, the sounds, the
//!   buttons, the camera, the death, the knockbacks, the drone's hooks) and the narrow trait
//!   [`DiveServices`], one method per original callee the others do not have: the swimming's
//!   entrypoints (`_baswim_entrypoint_1` to `_13`, 4c-4's code), the breath, the model's height and
//!   the services of other owners. The player's own blocks (the animation, the physics, the
//!   angles, the timers, the state and the scratch) are used directly.
//! - The K&R calls without an argument (`baanim_getAnimCtrlPtr()`, the session's calls,
//!   `func_8009BD88()`, `_baspin_entrypoint_1()`, `_babounce_entrypoint_3()`, `_babounce_entrypoint_9()`,
//!   `func_800A0024()`, `_badrone_entrypoint_30()`, `_bsdrone_entrypoint_2()`, `func_8009E6EC()`,
//!   `baanim_isStopped()`) still find the player in the argument register (the decomp declares them without arguments; the oracle compares the stub calls with their arguments): the port
//!   passes it (category D).
//! - Float bit patterns the original passes as integer words to K&R callees (the roll's rate, the
//!   terminal velocity, the decays 300 and 600, the dive's rates, the spin's and the bounce's
//!   values, the bubble trail's size) are the floats they name.
//! - The dive's `raise_speed` gets a `double` zero: its high word lands in the float argument's
//!   register, a zero either way.
//! - The scratch bytes +0x164 to +0x167 are bytes 8 to 11 of the scratch ([`scratch`]); the drown's
//!   word is word 0.
//! - The merged functions: the exits that only end the session ([`session_exit`]: `func_808001A8`,
//!   `func_80801084`, `func_808017F8`, `func_80801D30`) and the strokes' exit ([`stroke_exit`]:
//!   `func_808005F4`, `func_808008CC`, `func_80800AD0`) are one item each.
//! - The state tables (`D_80801E60_bsbswim` to `D_80801F98_bsbswim`) are the fifteen getters of the
//!   submodules; the pose's table has two empty words more, which no script reaches.

pub mod bounce;
pub mod dive;
pub mod drone;
pub mod drown;
pub mod fast;
pub mod glide;
pub mod hurt;
pub mod idle;
pub mod locked;
pub mod paddle;
pub mod plunge;
pub mod pose;
pub mod spin;
pub mod split_up;
pub mod wait;

use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::movement::swim::SwimStroke;
use crate::actors::player::states::kazooie::die::KazooieMovesBounds;
use crate::actors::player::states::kazooie::hook_of;
use crate::actors::player::{
    ControlLock, DuoState, InterruptId, PartyMode, PlayerAnimUpdateMode, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, StateClass, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;

/// The states the module sets, hands over to or tests, and the interrupts it matches (the numbers
/// are the original's; 4c-3 declares only the first few).
pub mod ids {
    use crate::actors::player::{InterruptId, PlayerStateId};

    /// 0x01: the state a leaving the water ends in.
    pub const OUT_OF_WATER: PlayerStateId = PlayerStateId(0x01);
    /// 0x19: the fast stroke.
    pub const DIVE_FAST: PlayerStateId = PlayerStateId(0x19);
    /// 0x2C: the paddle.
    pub const DIVE_PADDLE: PlayerStateId = PlayerStateId(0x2C);
    /// 0x39: the glide.
    pub const DIVE_GLIDE: PlayerStateId = PlayerStateId(0x39);
    /// 0x4C: the plunge from a fall.
    pub const DIVE_PLUNGE: PlayerStateId = PlayerStateId(0x4C);
    /// 0x81: Banjo's paddle (the pair is apart).
    pub const BANJO_DIVE_PADDLE: PlayerStateId = PlayerStateId(0x81);
    /// 0xBB: the drone's state a look on land starts.
    pub const DRONE_LOOK: PlayerStateId = PlayerStateId(0xBB);
    /// 0xED: the wait after the split-up.
    pub const DIVE_WAIT: PlayerStateId = PlayerStateId(0xED);
    /// 0x157: the underwater split-up.
    pub const DIVE_SPLIT_UP: PlayerStateId = PlayerStateId(0x157);
    /// 0x0F: the state the plunge reads as the previous one (a high fall).
    pub const SUBMARINE_PLUNGE: PlayerStateId = PlayerStateId(0x0F);
    /// 0x71: the wait is told to stay split up.
    pub const HOLD_SPLIT_UP: InterruptId = InterruptId(0x71);
}

/// The class of the states of the session.
const DIVE_CLASS: StateClass = StateClass::DIVE;

/// T2. The scratch views of the family: the bytes +0x164 to +0x167 (the third word's) and the
/// drown's word at +0x15C.
pub mod scratch {
    use crate::actors::player::state_machine::StateScratch;

    /// The dive's phase (+0x164).
    #[must_use]
    pub fn dive_phase(scratch: &StateScratch) -> u8 {
        scratch.byte(8)
    }

    /// Stores the dive's phase.
    pub fn set_dive_phase(scratch: &mut StateScratch, phase: u8) {
        scratch.set_byte(8, phase);
    }

    /// Whether the split-up launched the partner (+0x165).
    #[must_use]
    pub fn partner_launched(scratch: &StateScratch) -> u8 {
        scratch.byte(9)
    }

    /// Stores whether the split-up launched the partner.
    pub fn set_partner_launched(scratch: &mut StateScratch, value: u8) {
        scratch.set_byte(9, value);
    }

    /// Whether the fast stroke's point has passed, so that it may change the stroke (+0x166).
    #[must_use]
    pub fn stroke_ready(scratch: &StateScratch) -> u8 {
        scratch.byte(10)
    }

    /// Stores whether the fast stroke may change the stroke.
    pub fn set_stroke_ready(scratch: &mut StateScratch, value: u8) {
        scratch.set_byte(10, value);
    }

    /// Whether the wait was told to stay split up (+0x167).
    #[must_use]
    pub fn hold_split_up(scratch: &StateScratch) -> u8 {
        scratch.byte(11)
    }

    /// Stores whether the wait stays split up.
    pub fn set_hold_split_up(scratch: &mut StateScratch, value: u8) {
        scratch.set_byte(11, value);
    }

    /// The drown's quick end (word at +0x15C): no death music and half a second.
    #[must_use]
    pub fn quick_death(scratch: &StateScratch) -> u32 {
        scratch.words[0]
    }

    /// Stores the drown's quick end.
    pub fn set_quick_death(scratch: &mut StateScratch, value: u32) {
        scratch.words[0] = value;
    }
}

/// What the family asks of other units besides [`KazooieMovesBounds`]: one method
/// per original callee (the oracle stubs each at its address). A new narrow trait (note 12): the
/// concrete world forwards each method to its owner's function. The player's own blocks, the
/// roster and the state's scratch are used directly.
pub trait DiveServices {
    /// `_baairbar_entrypoint_0`. Shows (1) or drains (2) the air bar of a swimming state.
    fn swim_air(&mut self, player: PlayerSlot, change: i32);
    /// `func_800961AC`. The collision's mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `func_8009BC34`. The fall's limits back to their defaults.
    fn reset_fall_limits(&mut self, player: PlayerSlot);
    /// `func_800F8B88`. The party's mode.
    fn party_mode(&mut self) -> PartyMode;
    /// `func_8008E23C`. Whether Banjo and Kazooie are apart.
    fn pair_apart(&mut self) -> bool;
    /// `func_800F8B64`. The party's byte of the death.
    fn party_byte_death(&mut self) -> bool;
    /// `_baduo_entrypoint_21`. Launches the partner as the talon torpedo.
    fn launch_torpedo_partner(&mut self, player: PlayerSlot);
    /// `_baduo_entrypoint_7`. Sets the pair's state.
    fn set_duo_state(&mut self, player: PlayerSlot, state: DuoState);
    /// `func_800F9BC4`. Asks the pair to regroup.
    fn request_regroup(&mut self, player: PlayerSlot);
    /// `_baspin_entrypoint_2`. Starts the model's spin.
    fn start_spin_out(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        turns: i32,
        first_person: i32,
    );
    /// `_baspin_entrypoint_3`. A frame of the spin; the step it is in.
    fn spin_out_step(&mut self, player: PlayerSlot) -> i32;
    /// `_baspin_entrypoint_1`. Ends the spin.
    fn end_spin_out(&mut self, player: PlayerSlot);
    /// `_babounce_entrypoint_5`. Plays the knockback's animation up to a point.
    fn play_knockback_animation(&mut self, player: PlayerSlot, animation: i32, range_end: f32);
    /// `func_800914FC`. The bubble trail at a speed (`wide` the wide one).
    fn bubble_trail_default(&mut self, player: PlayerSlot, speed: f32, wide: bool);
    /// `func_8009D89C`. The step sounds' cycle at a pitch.
    fn play_step_cycle(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_8009D874`. The squawk.
    fn play_squawk(&mut self, player: PlayerSlot);
    /// `func_8009DE74`. A sound on the voice at a pitch drawn between two.
    fn play_voice_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
    );
    /// `func_8009FBB0`. An emitter of air bubbles at a point, of a half size.
    fn air_bubbles_at(&mut self, player: PlayerSlot, point: &Vec3, half_size: f32) -> EmitterId;
    /// `func_800BA930`. The velocity box of an emitter's particles.
    fn set_bubble_velocity_box(&mut self, emitter: EmitterId, low: [i32; 3], high: [i32; 3]);
    /// `func_800BA22C`. Spawns particles of an emitter.
    fn spawn_bubbles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800BABB8`. Runs a particle script (ROM content, a place in the world's table) on an
    /// emitter from a point to a point.
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        from: &Vec3,
        to: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    );
    /// `func_800A0E64`. The splash of a dive.
    fn splash(&mut self, player: PlayerSlot);
    /// `_bareact_entrypoint_1`. Picks the reaction table's first entry of a hit kind.
    fn select_hit_reaction(&mut self, player: PlayerSlot, kind: i32);
    /// `_bareact_entrypoint_4`. The horizontal speed of the picked reaction.
    fn hit_reaction_speed(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A0CF4`. Sets the expression at once.
    fn set_expression(&mut self, player: PlayerSlot, expression: i32);
    /// `func_800A3410`. Changes the player's form.
    fn set_transformation(&mut self, player: PlayerSlot, id: i32);
    /// `func_8009BD88`. The brief invulnerability after a hit.
    fn make_invulnerable_briefly(&mut self, player: PlayerSlot);
    /// `func_800A0024`. Turns the player to the target of the control lock.
    fn face_control_lock_target(&mut self, player: PlayerSlot);
    /// `func_800A3298`. The height above the water.
    fn height_above_water(&mut self, player: PlayerSlot) -> f32;
    /// `baphysics_set_type`. Sets the physics mode.
    fn set_physics_type(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
    /// `_baswim_entrypoint_5`. Starts the swimming's block.
    fn enter_swim(&mut self, player: PlayerSlot);
    /// `_baswim_entrypoint_4`. Ends the swimming's block.
    fn leave_swim(&mut self, player: PlayerSlot);
    /// `_baswim_entrypoint_6`. Sets the first person's mode of the swimming (`on`).
    fn swim_first_person(&mut self, player: PlayerSlot, on: bool);
    /// `_baswim_entrypoint_7`. The same, keeping Banjo or not.
    fn swim_first_person_with(&mut self, player: PlayerSlot, on: bool, keep_banjo: i32);
    /// `_baswim_entrypoint_8`. Sets the speed decay.
    fn set_swim_decay(&mut self, player: PlayerSlot, decay: f32);
    /// `_baswim_entrypoint_9`. Sets the forward speed.
    fn set_swim_speed(&mut self, player: PlayerSlot, speed: f32);
    /// `_baswim_entrypoint_10`. Raises the forward speed to at least a value.
    fn raise_swim_speed(&mut self, player: PlayerSlot, speed: f32);
    /// `_baswim_entrypoint_11`. Steers.
    fn steer_swim(&mut self, player: PlayerSlot);
    /// `_baswim_entrypoint_12`. Pitches.
    fn pitch_swim(&mut self, player: PlayerSlot);
    /// `_baswim_entrypoint_13`. Pushes by the frame's time step.
    fn push_swim(&mut self, player: PlayerSlot);
    /// `_baswim_entrypoint_1`. Whether the player is near the surface.
    fn near_surface(&mut self, player: PlayerSlot) -> bool;
    /// `_baswim_entrypoint_2`. Whether the player swims high enough to be on the surface.
    fn swimming_high(&mut self, player: PlayerSlot) -> bool;
    /// `_baswim_entrypoint_3`. The stroke the paddle buttons ask for.
    fn swim_stroke(&mut self, player: PlayerSlot) -> SwimStroke;
    /// `func_80093360`. The model's height offset.
    fn set_model_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_800910BC`. The breath's mode.
    fn set_breath_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_80091104`. The breath's sounds on or off.
    fn set_breath_sounds(&mut self, player: PlayerSlot, sounds_on: i32);
    /// `func_8009679C`. The collision searches again.
    fn search_collision_again(&mut self, player: PlayerSlot);
    /// `func_8009CC68`. The kind of the top control lock.
    fn control_lock_top(&mut self, player: PlayerSlot) -> ControlLock;
    /// `_badrone_entrypoint_30`. Whether the drone looks on land.
    fn looks_on_land(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_func_8009803C`. Whether the talon torpedo's intent holds.
    fn wants_talon_torpedo(&mut self, player: PlayerSlot) -> bool;
    /// `func_8001210C`. The frame counter masked.
    fn frame_masked(&mut self, mask: i32) -> i32;
}

/// The bound of the fifteen states.
pub trait DiveBounds: KazooieMovesBounds + DiveServices {}

impl<W> DiveBounds for W where W: KazooieMovesBounds + DiveServices {}

/// T3. The velocity box of an emitter's particles (code literals).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BubbleBox {
    pub low: [i32; 3],
    pub high: [i32; 3],
}

impl BubbleBox {
    /// The bubbles that rise (fast, hurt, drown).
    pub const RISING: Self = Self {
        low: [-60, -50, -60],
        high: [60, 100, 60],
    };
    /// The plunge's small bubbles.
    pub const SMALL: Self = Self {
        low: [-30, -30, -30],
        high: [30, 30, 30],
    };
}

/// T6. The literals in which the two dives from the surface differ (the pair's here; Banjo's alone
/// in the other unit): the descent's end point, the speed and the decay it swims on with, and the
/// swim's end point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceDive {
    pub descend_until: f32,
    pub raise_speed: f32,
    pub decay: f32,
    pub swim_until: f32,
}

impl SurfaceDive {
    /// The pair's dive.
    pub const PAIR: Self = Self {
        descend_until: 0.2916,
        raise_speed: 400.0,
        decay: 300.0,
        swim_until: 0.58,
    };
}

/// The modes every state of the family sets (`func_80800000`, `func_8009FFD8` with 1, 3, 3, 9).
#[doc(alias = "func_80800000_bsbswim")]
#[doc(alias = "func_80800000_bsbanswim")]
pub fn set_swim_modes<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(9),
    );
}

/// The dive session's start, unless the previous state is of the class (`func_80800030`): the
/// swim's block, the roll's rate, no gravity, the terminal velocity, the expression (unless the
/// party swaps), the collision's mode, the model's height, the approach rate, the first person's
/// aim and the air bar (except in the plunge).
#[doc(alias = "func_80800030_bsbswim")]
#[doc(alias = "func_80800030_bsbanswim")]
pub fn enter_dive_session<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world.player(player).state.previous_is(table, DIVE_CLASS) {
        return;
    }
    world.enter_swim(player);
    let this = world.player_mut(player);
    this.roll.set_rate(130.0, 0.9);
    this.physics.set_gravity(0.0);
    this.physics
        .set_terminal_velocity(f32::from_bits(0xC3C7_FEB8));
    if world.party_mode() != PartyMode::SWAPPING {
        world.set_expression(player, 1);
    }
    world.set_collision_mode(player, CollisionMode(3));
    world.set_model_height(player, 60.0);
    world.player_mut(player).physics.set_approach_rate(2.0);
    world.swim_first_person(player, true);
    if world.player(player).state.current() != ids::DIVE_PLUNGE {
        world.swim_air(player, 2);
    }
}

/// The dive session's end, unless the next state is of the class (`func_80800104`).
#[doc(alias = "func_80800104_bsbswim")]
#[doc(alias = "func_80800104_bsbanswim")]
pub fn leave_dive_session<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world.player(player).state.next_is(table, DIVE_CLASS) {
        return;
    }
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    world.reset_fall_limits(player);
    world.set_expression(player, 0);
    world.set_collision_mode(player, CollisionMode(1));
    world.set_model_height(player, 0.0);
    world.swim_first_person(player, false);
    if world.player(player).state.current() != ids::DIVE_PLUNGE {
        world.swim_air(player, 1);
    }
    world.leave_swim(player);
}

/// The exits that only end the session: the idle's, the dive's, the plunge's and the pose's
/// (`func_808001A8`, `func_80801084`, `func_808017F8`, `func_80801D30`).
#[doc(alias = "func_808001A8_bsbswim")]
#[doc(alias = "func_808001A8_bsbanswim")]
#[doc(alias = "func_80801084_bsbswim")]
#[doc(alias = "func_808017F8_bsbswim")]
#[doc(alias = "func_80801D30_bsbswim")]
pub fn session_exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    leave_dive_session(world, player);
}

/// The strokes' exit: the breath's mode back to 1, then the session's end (`func_808005F4`,
/// `func_808008CC`, `func_80800AD0`).
#[doc(alias = "func_808005F4_bsbswim")]
#[doc(alias = "func_808008CC_bsbswim")]
#[doc(alias = "func_80800AD0_bsbswim")]
pub fn stroke_exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.set_breath_mode(player, 1);
    leave_dive_session(world, player);
}

/// The first three calls of the strokes' updates (`_baswim_entrypoint_11`, `_12`, `_13`): steer,
/// pitch and push by the frame's time step.
pub fn steer_swim<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.steer_swim(player);
    world.pitch_swim(player);
    world.push_swim(player);
}

/// The last three tests of the strokes' updates, in order: the talon torpedo's intent, swimming
/// high (the swim state), out of water (state 1); `next` when none holds.
pub fn stroke_ends<W: DiveBounds>(
    world: &mut W,
    player: PlayerSlot,
    mut next: PlayerStateId,
) -> PlayerStateId {
    if world.wants_talon_torpedo(player) {
        next = ids::DIVE_SPLIT_UP;
    }
    if world.swimming_high(player) {
        next = PlayerStateId::SWIM;
    }
    if !world.in_water(player) {
        next = ids::OUT_OF_WATER;
    }
    next
}

/// A burst of air bubbles 60 above the player with the given half size and velocity box.
pub fn spawn_bubbles_above<W: DiveBounds>(
    world: &mut W,
    player: PlayerSlot,
    half_size: f32,
    velocity_box: &BubbleBox,
) {
    let mut point = world.player(player).position.get();
    point.y += 60.0;
    let emitter = world.air_bubbles_at(player, &point, half_size);
    world.set_bubble_velocity_box(emitter, velocity_box.low, velocity_box.high);
    world.spawn_bubbles(emitter, 1);
}

/// A frame of a dive from the surface (the body of the two dives' updates): the descent until its
/// point (the splash when near the surface, the swim's speed and decay, the next phase), then the
/// swim until its point.
pub fn surface_dive_step<W: DiveBounds>(
    world: &mut W,
    player: PlayerSlot,
    dive: &SurfaceDive,
) -> PlayerStateId {
    let mut next = PlayerStateId::NONE;
    match scratch::dive_phase(&world.player(player).scratch) {
        0 => {
            world.player_mut(player).pitch.set_ideal(50.0);
            if world
                .player(player)
                .animation
                .controller()
                .has_passed(dive.descend_until)
            {
                if world.near_surface(player) {
                    world.splash(player);
                }
                world.raise_swim_speed(player, dive.raise_speed);
                world.set_swim_decay(player, dive.decay);
                scratch::set_dive_phase(&mut world.player_mut(player).scratch, 1);
            }
        }
        1 => {
            world.steer_swim(player);
            world.push_swim(player);
            if world
                .player(player)
                .animation
                .controller()
                .has_passed(dive.swim_until)
            {
                next = PlayerStateId::DIVE_IDLE;
            }
        }
        _ => {}
    }
    next
}

/// The default interrupt answer as a hook (the table's `func_80099B94`).
pub fn answer_interrupt_hook<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

/// The deferring interrupt answer as a hook (the table's `func_80099AA8`).
pub fn answer_interrupt_later_hook<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_later(player);
}

/// The row of a state of the table: the exit, the enter, the update and the interrupt hook.
pub(crate) fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    Some(hook_of(script, exit, enter, update, interrupt))
}

/// The stroke the paddle buttons ask for, as the strokes' updates switch on it.
pub(crate) fn stroke_of<W: DiveBounds>(world: &mut W, player: PlayerSlot) -> SwimStroke {
    world.swim_stroke(player)
}

/// Whether the player's animation has passed a point (`anctrl_isAt` of the player's controller).
pub(crate) fn at<W: DiveBounds>(world: &W, player: PlayerSlot, point: f32) -> bool {
    world
        .player(player)
        .animation
        .controller()
        .has_passed(point)
}

/// Whether the interrupt a state's hook runs for is `code`.
pub(crate) fn interrupt_is<W: DiveBounds>(
    world: &W,
    player: PlayerSlot,
    code: InterruptId,
) -> bool {
    world.player(player).state.interrupt() == code
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod world;
