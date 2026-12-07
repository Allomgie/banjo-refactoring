//! `actors::player::states::kazooie` (TU `bs/kaz.c`): the part every state of Kazooie alone shares.
//! Wave 4d's step 4d-0 declared the module empty so that no unit edits a root; the plan
//! `plans/4d/s4/kazooie.md` (unit s4/kazooie) fills it, with [`walk`] (TU `bs/kaz/move.c`),
//! [`idle`] (`bs/kaz/still.c`) and [`jump`] (`bs/kaz/jump.c`). The other modules of the family are
//! later units' (`plans/4d/s4/kazooie_moves.md`, `talon_torpedo.md`).
//!
//! What is here: the session of a state ([`enter_kazooie_state`], [`leave_kazooie_state`]: the
//! shoes' state and hooks, the stick's three zones, flag 3, the shadow's scale), the shoes' change
//! hook ([`kazooie_shoes_changed`]), the two decisions every state asks ([`kazooie_jump_state`],
//! [`kazooie_attack_state`]) and the exit hook three tables share ([`kazooie_state_exit`]).
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; a hook takes the world and the
//!   slot. The bound is [`KazooieBounds`], one aggregate for the whole family (Q-4dS4-2).
//! - [`enter_kazooie_state`] and [`kazooie_jump_state`] call the shoes' and the move checks without
//!   an argument in the C (K&R): the register still holds the player, so the port passes it
//!   (category D of the plan).
//! - The state ids the family hands over to are the constants of [`ids`] (4c-3 declares only some
//!   of them yet; the table is completed with each unit, plan §8).
//! - The fidget table (`D_808008A0_bskazstill`) is ROM content: [`KazooieTables`], reached through
//!   the narrow trait [`KazooieTablesWorld`] (the plan's `StateTablesWorld` of group S1 is not on
//!   main; the first person's tables do the same). No value of it is written in the code.
//! - Two calls into the group's second unit (`kazooie_moves`, not on main) are the narrow trait
//!   [`KazooieMovesWorld`]: the claw clamber's interrupt hook, which the walk, the run, the jump and
//!   the fall name in their tables, and the shock jump's sparks (`_bskazshock_entrypoint_0`), which
//!   the jump's update calls. The unit that ports them replaces the methods by direct names.

pub mod claw_clamber_boots;
pub mod crouch;
pub mod die;
pub mod egg_fire;
pub mod feathery_flap;
pub mod flamethrower;
pub mod fly;
pub mod glide;
pub mod hatch;
pub mod idle;
pub mod jump;
pub mod leg_spring;
pub mod ow;
pub mod shock_jump;
pub mod springy_step_shoes;
pub mod swim;
pub mod talon_torpedo;
pub mod wading_boots;
pub mod walk;
pub mod wing_whack;

#[cfg(test)]
mod hook_tests;

use crate::actors::player::appearance::face::BlinkSequence;
use crate::actors::player::input::{Intent, MoveCheck};
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState,
    ShoesMode, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use bt_assets::anim::AnimationSettings;
use bt_input::mapping::ControllerButton;

/// The state ids the family sets, hands over to or tests (the numbers are the original's; 4c-3's
/// `PlayerStateId` declares only some of them, plan §8 N6).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x8F: the rest state of Kazooie alone.
    pub const KAZOOIE_REST: PlayerStateId = PlayerStateId(0x8F);
    /// 0x93: the drone state of Kazooie alone.
    pub const KAZOOIE_DRONE: PlayerStateId = PlayerStateId(0x93);
    /// 0xBB: the idle.
    pub const KAZOOIE_IDLE: PlayerStateId = PlayerStateId(0xBB);
    /// 0xBC: the walk.
    pub const KAZOOIE_WALK: PlayerStateId = PlayerStateId(0xBC);
    /// 0xBD: the jump.
    pub const KAZOOIE_JUMP: PlayerStateId = PlayerStateId(0xBD);
    /// 0xBE: the glide.
    pub const KAZOOIE_GLIDE: PlayerStateId = PlayerStateId(0xBE);
    /// 0xC2: the wing whack.
    pub const KAZOOIE_WING_WHACK: PlayerStateId = PlayerStateId(0xC2);
    /// 0xC3: the bounce on a shock spring pad.
    pub const KAZOOIE_SHOCK_BOUNCE: PlayerStateId = PlayerStateId(0xC3);
    /// 0xC4: the wing whack in the air.
    pub const KAZOOIE_AIR_WING_WHACK: PlayerStateId = PlayerStateId(0xC4);
    /// 0xC6: the leg spring.
    pub const KAZOOIE_LEG_SPRING: PlayerStateId = PlayerStateId(0xC6);
    /// 0xC7: the run.
    pub const KAZOOIE_RUN: PlayerStateId = PlayerStateId(0xC7);
    /// 0xDD: the state Z asks for without shoes.
    pub const KAZOOIE_Z_STATE: PlayerStateId = PlayerStateId(0xDD);
    /// 0xDE: the landing.
    pub const KAZOOIE_LAND: PlayerStateId = PlayerStateId(0xDE);
    /// 0xDF: the fall.
    pub const KAZOOIE_FALL: PlayerStateId = PlayerStateId(0xDF);
    /// 0xE0: the tumble.
    pub const KAZOOIE_TUMBLE: PlayerStateId = PlayerStateId(0xE0);
    /// 0xE1: the drop.
    pub const KAZOOIE_DROP: PlayerStateId = PlayerStateId(0xE1);
    /// 0x15C: the feathery flap.
    pub const FEATHERY_FLAP: PlayerStateId = PlayerStateId(0x15C);
    /// 0x15D: the state in water.
    pub const IN_WATER: PlayerStateId = PlayerStateId(0x15D);
    /// 0x160: the state falling into water.
    pub const FALL_INTO_WATER: PlayerStateId = PlayerStateId(0x160);
    /// 0x161: the take-off (Kazooie's).
    pub const KAZOOIE_TAKE_OFF: PlayerStateId = PlayerStateId(0x161);
    /// 0x176: the state after a tumble.
    pub const AFTER_TUMBLE: PlayerStateId = PlayerStateId(0x176);
    /// 0x186: the springy step shoes' jump.
    pub const KAZOOIE_SPRINGY_STEP_JUMP: PlayerStateId = PlayerStateId(0x186);
    /// 0x18B: the flamethrower of the dragon Kazooie.
    pub const KAZOOIE_DRAGON_FLAMETHROWER: PlayerStateId = PlayerStateId(0x18B);
}

/// The scratch's flags the family names (the numbers are the original's).
pub(crate) mod flag {
    use crate::actors::player::PlayerFlagId;

    /// Flag 3: set while a state of Kazooie alone runs.
    pub const IN_KAZOOIE_STATE: PlayerFlagId = PlayerFlagId(0x03);
    /// Flag 7: the player may leave the ground while it still flies up.
    pub const RISING: PlayerFlagId = PlayerFlagId(0x07);
}

/// The ability the leg spring and the springy step shoes ask (`func_800C6E38(0x24)`).
pub(crate) const ABILITY_LEG_SPRING: AbilityId = AbilityId(0x24);

/// T1. The idle's word 0: the mode the idle plays \[O2: a newtype; the word is stored from literals
/// and from the fidget table's bytes, so any value can be in it\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdleMode(pub u32);

impl IdleMode {
    /// No mode: the idle has not been set up.
    pub const NONE: Self = Self(0);
    /// The standing animation.
    pub const STAND: Self = Self(1);
    /// The mode with six voice calls (the plan's name, preferred).
    pub const CHATTER: Self = Self(2);
    /// A fidget.
    pub const FIDGET: Self = Self(3);
    /// The long fidget (the plan's name, preferred).
    pub const FIDGET_LONG: Self = Self(4);
    /// The idle with the shoes on.
    pub const ON_SHOES: Self = Self(5);
}

/// T2. The phase of the jump, the fall and the drop (the word stays raw \[O3\]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AirPhase {
    /// The rise.
    Rise = 0,
    /// The fall.
    Fall = 1,
    /// The landing part.
    Land = 2,
}

impl AirPhase {
    /// The phase a word names; `None` for any other word (the original's `switch` has no arm).
    #[must_use]
    pub fn from_word(word: u32) -> Option<AirPhase> {
        match word {
            0 => Some(AirPhase::Rise),
            1 => Some(AirPhase::Fall),
            2 => Some(AirPhase::Land),
            _ => None,
        }
    }

    /// The word of the phase.
    #[must_use]
    pub fn word(self) -> u32 {
        self as u32
    }
}

/// T3. The overlay tables of the group that are data (ROM content, R-1.10): here the order of the
/// idle's fidget modes (`D_808008A0_bskazstill`, four bytes). The loader of `bt_game` fills it
/// from the ROM; no value is written in the code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KazooieTables {
    /// `D_808008A0_bskazstill` (four bytes): the idle mode of each step of the fidget cycle.
    pub fidgets: [u8; 4],
}

/// Where the world keeps the group's ROM tables (the plan's `StateTablesWorld` of group S1 owns
/// them once it is ported, and this trait's one method moves there).
pub trait KazooieTablesWorld {
    /// The group's tables.
    fn kazooie_tables(&self) -> &KazooieTables;
}

/// The two functions of the group's second unit that this unit's tables and the jump name
/// (`kazooie_moves`, not on main yet): a method each, with the plan's names.
pub trait KazooieMovesWorld {
    /// `_bskazshoessuckspline_entrypoint_0`. The claw clamber boots' interrupt hook: the interrupt
    /// hook of the walk, the run, the jump and the fall.
    fn claw_clamber_interrupt(&mut self, player: PlayerSlot);
    /// `_bskazshock_entrypoint_0`. The shock jump's sparks, which the jump's update makes while the
    /// jump started on a spring pad.
    fn shock_sparks(&mut self, player: PlayerSlot);
}

/// Every call the four translation units of Kazooie alone make into another unit, one method per
/// original callee (the oracle stubs each at its address; 4d plan s4/kazooie §9). A new narrow
/// trait (note 12): the concrete world forwards each method to its owner's function. The player's
/// own blocks, the roster and the state's scratch words are used directly.
pub trait KazooieServices {
    /// `_bashoes_entrypoint_15`. The shoes' state of the common enter (the player in a0).
    fn enter_shoes_state(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_14`. The shoes' state of the common exit.
    fn leave_shoes_state(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_6`. Puts the shoes on or off.
    fn set_shoes(&mut self, player: PlayerSlot, mode: ShoesMode);
    /// `_bashoes_entrypoint_20`. The turbo trainers' dust.
    fn turbo_dust(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_18`. The springy step shoes' left foot's puff.
    fn left_foot_puff(&mut self, player: PlayerSlot);
    /// `_bashoes_entrypoint_19`. The springy step shoes' right foot's puff.
    fn right_foot_puff(&mut self, player: PlayerSlot);
    /// `func_800A2CE8`. A step of a kind at an animation frame.
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_800A2D2C`. A step variant of a kind at an animation frame.
    fn step_variant_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `badust_entrypoint_3`: a puff of dust along a yaw at a speed.
    fn puff_at(&mut self, player: PlayerSlot, yaw: f32, speed: f32);
    /// A puff of dust that alternates the feet.
    fn puff_alternating(&mut self, player: PlayerSlot);
    /// `func_8009DE38`. A sound on the voice source.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DF18`. A sound on the voice source at a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009E0DC`. Stops the voice.
    fn stop_voice(&mut self, player: PlayerSlot);
    /// `func_8009FE58`. The footsteps' refresh on landing.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `func_800A02DC`. The state the player's flags ask for instead of `state`.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_8009FFD8`. The animation's, the yaw's, the turn's and the physics' mode.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `func_800962B0`. Sets the floor the collision tracker treats as wading.
    fn set_wading_floor(&mut self, player: PlayerSlot, value: u8);
    /// `bs_setState`. Asks for a state; `NONE` stays.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `badrone_entrypoint_24` and `_25`: the drone state for a request.
    fn drone_state(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
    /// `func_8009F308`. The yaw from the player to its camera's view.
    fn yaw_to_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A046C`. Cancels the held jiggy's dance.
    fn cancel_held_jiggy_dance(&mut self, player: PlayerSlot);
    /// `func_8008E260`. Whether the fall ahead does damage.
    fn will_take_fall_damage(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008D790`. Whether the pair is ready for the duo's swap.
    fn ready_for_duo(&mut self, player: PlayerSlot) -> bool;
    /// The duo's swap that takes the shoes off first.
    fn take_off_shoes_and_swap(&mut self, player: PlayerSlot);
    /// `baphysics_reset_gravity`. The gravity back to the default.
    fn reset_gravity(&mut self, player: PlayerSlot);
    /// `func_8008E944`. The player's marker not collidable.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. The player's marker collidable.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_800C6E38`. Whether an ability is learned.
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `func_800C6DA0`. Uses an ability.
    fn use_ability(&mut self, ability: AbilityId);
    /// The move check of the take-off.
    fn move_ready(&mut self, player: PlayerSlot, which: MoveCheck) -> bool;
    /// Whether the main player is the dragon Kazooie.
    fn is_dragon_kazooie(&mut self) -> bool;
    /// `bakey_held`.
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_pressed`.
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_released`.
    fn button_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// The move the player's intent asks for (`bainput_…`).
    fn wants(&mut self, player: PlayerSlot, intent: Intent) -> bool;
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle in the camera's view.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `_bsdrone_entrypoint_0`. The drone state's enter hook.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone state's update hook.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone state's exit hook.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone state's interrupt hook.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_16`. The rest state's enter.
    fn enter_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_14`. The rest state's end.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// The rest state's update; true once the control lock is out.
    fn update_rest(&mut self, player: PlayerSlot) -> bool;
    /// The state the rest ends in.
    fn state_after_rest(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_80099B94`. The default answer of an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `func_8009AB78`. The answer of an interrupt of a state that can carry.
    fn answer_interrupt_carrying(&mut self, player: PlayerSlot);
    /// `func_8009097C` and its neighbours. Starts a blink sequence of the face.
    fn start_blink_sequence(&mut self, player: PlayerSlot, sequence: BlinkSequence);
    /// `func_80090A2C`. Stops the blink sequence.
    fn stop_blink_sequence(&mut self, player: PlayerSlot);
    /// `func_800951B4`. Opens both eyes at once.
    fn open_eyes(&mut self, player: PlayerSlot);
    /// `player_isStable`, `func_800F6C5C`. Whether the player stands on a stable floor.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `player_inWater`. Whether the player is in water.
    fn in_water(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DF8C`. Whether the player is about to land: stable, or falling less than the
    /// height above the floor.
    fn about_to_land(&mut self, player: PlayerSlot, max_height: i32) -> bool;
    /// `func_8008DD04`. Whether the player is falling far.
    fn is_falling_far(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DF18`. Whether the player slides on a steep floor.
    fn sliding_on_steep(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009D2F0`. The pitch and roll aligned to the floor at a scale.
    fn align_to_floor_scaled(&mut self, player: PlayerSlot, reversed: bool, scale: f32);
    /// The animation settings (`EngineWorld::animation_settings`, a copy).
    fn animation_settings(&mut self) -> AnimationSettings;
    /// `func_800D9004`. The frame's time step.
    fn frame_delta(&mut self) -> f32;
}

/// The bound of the whole family of Kazooie's states (Q-4dS4-2): the roster, the services and the
/// two groups of ROM and of the second unit.
pub trait KazooieBounds:
    PlayersState + KazooieServices + KazooieTablesWorld + KazooieMovesWorld
{
}

impl<W> KazooieBounds for W where
    W: PlayersState + KazooieServices + KazooieTablesWorld + KazooieMovesWorld
{
}

/// The shoes' change hook (`bskaz_entrypoint_0`): the turbo trainers leave the player, so the
/// floor the tracker treats as wading is cleared. Nothing when the mode did not change.
#[doc(alias = "bskaz_entrypoint_0")]
pub fn kazooie_shoes_changed<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    old: ShoesMode,
    new: ShoesMode,
) {
    if old != new && old == ShoesMode::TURBO_TRAINERS {
        world.set_wading_floor(player, 0);
    }
}

/// The common enter of Kazooie's states (`bskaz_entrypoint_1`; 4d §5.2.1): the shoes' state, then
/// the shoes' two hooks, the stick's three zones, flag 3 and the shadow's scale (the order is the
/// original's, O7).
#[doc(alias = "bskaz_entrypoint_1")]
pub fn enter_kazooie_state<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    world.enter_shoes_state(player);
    let this = world.player_mut(player);
    this.shoes.set_on_change(Some(kazooie_shoes_changed::<W>));
    this.shoes
        .set_on_update(Some(walk::kazooie_shoes_update::<W>));
    this.stick.set_three_zones();
    this.flags.set(flag::IN_KAZOOIE_STATE);
    this.model.set_shadow_scale(0.8999939);
}

/// The common exit of Kazooie's states (`bskaz_entrypoint_2`): flag 3 cleared, the shoes' state
/// left, the shadow's scale back to 1.
#[doc(alias = "bskaz_entrypoint_2")]
pub fn leave_kazooie_state<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).flags.clear(flag::IN_KAZOOIE_STATE);
    world.leave_shoes_state(player);
    world.player_mut(player).model.set_shadow_scale(1.0);
}

/// The state a jump of Kazooie alone starts in (`bskaz_entrypoint_3`): the first that holds of the
/// springy step shoes' jump, the take-off, the leg spring (Z held and the ability learned), else
/// the plain jump.
#[doc(alias = "bskaz_entrypoint_3")]
pub fn kazooie_jump_state<W: KazooieBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    if crate::actors::player::input::conditions::shoes_mode_is(
        world,
        player,
        ShoesMode::SPRINGY_STEP_SHOES,
    ) {
        return ids::KAZOOIE_SPRINGY_STEP_JUMP;
    }
    if world.move_ready(player, MoveCheck::TakeOff) {
        return ids::KAZOOIE_TAKE_OFF;
    }
    if held(world, player, ControllerButton::Z) && world.ability_learned(ABILITY_LEG_SPRING) {
        return ids::KAZOOIE_LEG_SPRING;
    }
    ids::KAZOOIE_JUMP
}

/// The state B asks for (`bskaz_entrypoint_4`): the flamethrower as the dragon, else the wing
/// whack.
#[doc(alias = "bskaz_entrypoint_4")]
pub fn kazooie_attack_state<W: KazooieBounds>(world: &mut W, _player: PlayerSlot) -> PlayerStateId {
    if world.is_dragon_kazooie() {
        ids::KAZOOIE_DRAGON_FLAMETHROWER
    } else {
        ids::KAZOOIE_WING_WHACK
    }
}

/// The exit hook whose whole body is [`leave_kazooie_state`]: the walk's, the idle's and the fall's
/// (`bskazmove_entrypoint_1`, `bskazstill_entrypoint_5`, `bskazjump_entrypoint_4`).
#[doc(alias = "bskazmove_entrypoint_1")]
#[doc(alias = "bskazstill_entrypoint_5")]
#[doc(alias = "bskazjump_entrypoint_4")]
pub fn kazooie_state_exit<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    leave_kazooie_state(world, player);
}

/// The interrupt hook of the states that can carry (the table's `func_8009AB78`): the world's
/// default answer.
pub fn kazooie_carrying_interrupt<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_carrying(player);
}

/// The interrupt hook most states give (the table's `func_80099B94`): the world's default answer.
pub fn kazooie_interrupt<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

/// The drone state's interrupt hook (the table's `_bsdrone_entrypoint_3`).
pub fn kazooie_drone_interrupt<W: KazooieBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

/// The four hooks of a state for a script, as the state table's getter hands them out: the exit,
/// the enter, the update and the interrupt hook (the original's tables of four words).
pub(crate) fn hook_of<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> StateHook<W> {
    match script {
        StateScript::Exit => exit,
        StateScript::Enter => enter,
        StateScript::Update => update,
        StateScript::Interrupt => interrupt,
    }
}

/// A word of the player's scratch block (the four words at +0x15C), as the states use it.
pub(crate) fn scratch_word<W: PlayersState>(world: &W, player: PlayerSlot, index: usize) -> u32 {
    world.player(player).scratch.words[index]
}

/// Stores a word of the player's scratch block.
pub(crate) fn set_scratch_word<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
    index: usize,
    value: u32,
) {
    world.player_mut(player).scratch.words[index] = value;
}

/// Whether a button is held (`bakey_held`); the input's own method, since the helpers' trait has
/// one of the same name.
pub(crate) fn held<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    button: ControllerButton,
) -> bool {
    world.button_held(player, button)
}

/// Whether a button is up (`bakey_released`).
pub(crate) fn released<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    button: ControllerButton,
) -> bool {
    world.button_released(player, button)
}

/// Whether a button went down in this frame (`bakey_pressed`).
pub(crate) fn pressed<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    button: ControllerButton,
) -> bool {
    world.button_pressed(player, button)
}

/// Whether the player's intent is asked for (`bainput_…`).
pub(crate) fn wants<W: KazooieBounds>(
    world: &mut W,
    player: PlayerSlot,
    intent: crate::actors::player::input::Intent,
) -> bool {
    world.wants(player, intent)
}
