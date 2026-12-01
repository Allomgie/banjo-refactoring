//! The intents (`ActionInput`).
//!
//! Provenance: `core2/bainput.c`, plan `4c/g2/input.md` F14 to F18 (I1 to I8). The block holds
//! the intents that are switched on, the latches of the two held intents and the dive's
//! cooldown ([`ActionInput`]); [`wants`] asks one of the 19 intents ([`Intent`]): a button and a
//! move check, in the original's order; [`tapped_r`] and [`holds_r`] read the R button.
//!
//! Equivalence decisions:
//! - The 19 `bainput_should_…` functions (and `bainput_func_80097DF4`, `…97E74`, `…97EC8`,
//!   `…97F08`, `…97FB8`, `…8009803C`) are one function with the intent as its argument
//!   (the interface plan fixes the enum, input.md §10); each intent is a private function of its
//!   own, in the original's order of tests (`&&` cuts the later tests off). The bounds of the
//!   world are the union of the intents' ([`IntentBounds`]).
//! - Every `should_…` returns 0 or 1 in the original except three that hand a word through:
//!   `should_rotate_camera_right` returns the latch's bit (0 or 2), `…_left` 0 or 1, the talon
//!   torpedo the word the inventory's take wrote. The port returns a `bool` (the callers only
//!   test it).
//! - The static `__bainput_isEnabled`, `__bainput_enable` (the latches, the word +0x04) and
//!   `__bainput_func_800979D8` have no symbol of their own: they are [`ActionInput::is_armed`],
//!   [`ActionInput::arm`] and the private `held_intent`.
//! - An intent id is a bit number: [`ActionInput::is_enabled`], [`ActionInput::enable`],
//!   [`ActionInput::is_armed`] and [`ActionInput::arm`] panic for an id of 32 or more (the
//!   original's shift takes the count modulo 32; the ids 0 to 6 are used, no caller passes
//!   more, I3).
//! - `bainput_func_80097B28` and `…97B4C` are one function with the frame count as its argument
//!   ([`holds_r`], the count compared as `s32`, I7); `…97C7C` and `…97D28` are [`tapped_r`] with
//!   the tap that decides (I8).
//! - The talon torpedo's take of the inventory (`_suinv_entrypoint_0(&result, 0, 1, 70, 5)`) asks
//!   [`TorpedoInventory::torpedo_take`]; its answer word is the result of the intent. The two
//!   narrow traits ([`TorpedoInventory`], [`TapChecks`]) hold one method per callee that the wide
//!   traits ([`AbilitiesWorld`], [`PlayerWorld`]) answer for them (blanket impls below): a world
//!   of the oracle implements the narrow trait without the wide one.

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::abilities::AbilitiesWorld;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::input::Intent;
use crate::actors::player::input::buttons::Buttons;
use crate::actors::player::input::conditions::{
    FirstPersonEntryWorld, can_air_flap, can_dive, can_enter_first_person, can_pack_whack,
    can_rat_a_tat_rap, can_talon_torpedo, can_use_eggs, learned_and_together,
};
use crate::actors::player::party::PartyWorld;
use crate::actors::player::{AbilityId, PlayerFlagId, PlayerIntentId, PlayerSlot, PlayersState};
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::progress::ProgressWorld;
use crate::world::manager::ManagerWorld;
use bt_core::math::scalar::max_f32;
use bt_input::mapping::ControllerButton;

/// The intents' block (`BaInput`, +0xA4, 0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ActionInput {
    /// +0x00: the intents that are switched on, one bit per `PlayerIntentId` \[O3\].
    pub enabled: u32,
    /// +0x04: the latches of the two held intents (camera left and right) \[O3\].
    pub armed: u32,
    /// +0x08: the time until the next dive.
    pub dive_cooldown: f32,
}

/// The bit of an intent id.
///
/// # Panics
///
/// "bainput: the intent {id} is none of 0 to 31" for an id of 32 or more.
fn bit(id: PlayerIntentId) -> u32 {
    1u32.checked_shl(u32::from(id.0))
        .unwrap_or_else(|| panic!("bainput: the intent {} is none of 0 to 31", id.0))
}

impl ActionInput {
    /// The block of a new player (`bainput_init`): every intent on, every latch armed, no
    /// cooldown.
    #[doc(alias = "bainput_init")]
    pub fn new() -> ActionInput {
        ActionInput {
            enabled: u32::MAX,
            armed: u32::MAX,
            dive_cooldown: 0.0,
        }
    }

    /// Whether the intent is switched on (`bainput_isEnabled`).
    ///
    /// # Panics
    ///
    /// For an id of 32 or more.
    #[doc(alias = "bainput_isEnabled")]
    pub fn is_enabled(&self, id: PlayerIntentId) -> bool {
        self.enabled & bit(id) != 0
    }

    /// Switches the intent on or off (`bainput_enable`).
    ///
    /// # Panics
    ///
    /// For an id of 32 or more.
    #[doc(alias = "bainput_enable")]
    pub fn enable(&mut self, id: PlayerIntentId, on: bool) {
        if on {
            self.enabled |= bit(id);
        } else {
            self.enabled &= !bit(id);
        }
    }

    /// Whether the held intent's latch is armed (`__bainput_isEnabled`).
    ///
    /// # Panics
    ///
    /// For an id of 32 or more.
    #[doc(alias = "__bainput_isEnabled")]
    pub fn is_armed(&self, id: PlayerIntentId) -> bool {
        self.armed & bit(id) != 0
    }

    /// Arms or disarms the held intent's latch (`__bainput_enable`).
    ///
    /// # Panics
    ///
    /// For an id of 32 or more.
    #[doc(alias = "__bainput_enable")]
    pub fn arm(&mut self, id: PlayerIntentId, armed: bool) {
        if armed {
            self.armed |= bit(id);
        } else {
            self.armed &= !bit(id);
        }
    }

    /// Sets the time until the next dive (`bainput_setDiveCooldown`; the original's second
    /// argument is unused).
    #[doc(alias = "bainput_setDiveCooldown")]
    pub fn set_dive_cooldown(&mut self, cooldown: f32) {
        self.dive_cooldown = cooldown;
    }
}

/// One frame of the intents (`bainput_update`): a running dive cooldown counts down by the
/// frame's time, not below 0; the R taps' intent (bit 6) is switched off.
#[doc(alias = "bainput_update")]
pub fn update_intents<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    if world.player(player).action_input.dive_cooldown != 0.0 {
        let time = world.frame_time().delta();
        let input = &mut world.player_mut(player).action_input;
        input.dive_cooldown = max_f32(input.dive_cooldown - time, 0.0);
    }
    world
        .player_mut(player)
        .action_input
        .enable(PlayerIntentId::R_TAP_BLOCKED, false);
}

/// The inventory's take of the talon torpedo (`_suinv_entrypoint_0`).
pub trait TorpedoInventory {
    /// `_suinv_entrypoint_0(&state, 0, 1, item, amount)`: spends `amount` of `item` for a state
    /// machine of a kind; `state` becomes the success value 1 or the failure value 0.
    fn torpedo_take(&mut self, state: &mut i32, item: i32, amount: i32);
}

impl<W: AbilitiesWorld> TorpedoInventory for W {
    fn torpedo_take(&mut self, state: &mut i32, item: i32, amount: i32) {
        self.spend_item(state, 0, 1, item, amount);
    }
}

/// The questions about the player that an R tap asks beside its own blocks: the two services of
/// the player's world and the two reads of the button history (a world whose history is not the
/// player's own, the oracle's, answers them at the point the tap asks).
pub trait TapChecks {
    /// `func_800F424C`. Whether the actors may notice the player.
    fn tap_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F8004`. Whether the player's input is frozen (the original asks it with the
    /// player's slot number, the word +0x184).
    fn tap_input_frozen(&mut self, player: PlayerSlot) -> bool;
    /// `bakey_newlyReleased(player, R)`. Whether R went up in the last update.
    fn tap_released_now(&mut self, player: PlayerSlot) -> bool;
    /// `bakey_func_80091940(player, R, 1)`. For how many frames R was down before its last
    /// change.
    fn tap_held_before(&mut self, player: PlayerSlot) -> u32;
}

impl<W: PlayerWorld + PlayersState> TapChecks for W {
    fn tap_noticeable(&mut self, player: PlayerSlot) -> bool {
        PlayerWorld::is_noticeable(self, player)
    }

    fn tap_input_frozen(&mut self, player: PlayerSlot) -> bool {
        PlayerWorld::input_frozen(self, player)
    }

    fn tap_released_now(&mut self, player: PlayerSlot) -> bool {
        r_released_now(buttons(self, player))
    }

    fn tap_held_before(&mut self, player: PlayerSlot) -> u32 {
        r_held_before(buttons(self, player))
    }
}

/// Whether R went up in the last update (`bakey_newlyReleased(player, R)`).
fn r_released_now(buttons: &Buttons) -> bool {
    buttons.just_released(ControllerButton::R)
}

/// For how many frames R was down before its last change (`bakey_func_80091940(player, R, 1)`).
fn r_held_before(buttons: &Buttons) -> u32 {
    buttons.state_frames(ControllerButton::R, 1)
}

/// What a world must answer for the 19 intents: the players, the progress, the party, the
/// manager's map, the camera, the first person's entry, the inventory's take.
pub trait IntentBounds:
    PlayersState
    + ProgressWorld
    + PartyWorld
    + ManagerWorld
    + CameraWorld
    + FirstPersonEntryWorld
    + TorpedoInventory
{
}

impl<W> IntentBounds for W where
    W: PlayersState
        + ProgressWorld
        + PartyWorld
        + ManagerWorld
        + CameraWorld
        + FirstPersonEntryWorld
        + TorpedoInventory
{
}

/// Which R tap: let go within fewer frames than the original's two functions allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RTap {
    /// Fewer than 9 frames (`bainput_func_80097C7C`); also refused while the input is frozen or
    /// the control mask has no R-tap bit.
    Nine,
    /// Fewer than 7 frames (`bainput_func_80097D28`).
    Seven,
}

/// Whether the player wants the intent (the `bainput_should_…` functions and their unnamed
/// neighbours): the button's press or hold and the move's check, in the original's order.
///
/// # Panics
///
/// As the checks: a missing slot ([`PlayersState::player`]), a flag beyond the block, the
/// first-person entry's camera.
#[doc(alias = "bainput_should_beak_barge")]
#[doc(alias = "bainput_should_beak_bust")]
#[doc(alias = "bainput_should_enter_first_person")]
#[doc(alias = "bainput_should_exit_first_person")]
#[doc(alias = "bainput_should_rotate_camera_left")]
#[doc(alias = "bainput_should_rotate_camera_right")]
#[doc(alias = "bainput_should_poop_egg")]
#[doc(alias = "bainput_should_shoot_egg")]
#[doc(alias = "bainput_should_feathery_flap")]
#[doc(alias = "bainput_func_80097DF4")]
#[doc(alias = "bainput_should_flap_flip")]
#[doc(alias = "bainput_func_80097E74")]
#[doc(alias = "bainput_func_80097EC8")]
#[doc(alias = "bainput_func_80097F08")]
#[doc(alias = "bainput_should_dive")]
#[doc(alias = "bainput_func_80097FB8")]
#[doc(alias = "bainput_func_8009803C")]
#[doc(alias = "bainput_should_trot")]
#[doc(alias = "bainput_should_wonderwing")]
pub fn wants<W: IntentBounds>(world: &mut W, player: PlayerSlot, intent: Intent) -> bool {
    match intent {
        Intent::BeakBarge => beak_barge(world, player),
        Intent::BeakBuster => beak_buster(world, player),
        Intent::EnterFirstPerson => enter_first_person(world, player),
        Intent::ExitFirstPerson => exit_first_person(world, player),
        Intent::RotateCameraLeft => held_intent(
            world,
            player,
            ControllerButton::CLeft,
            PlayerIntentId::ROTATE_CAMERA_LEFT,
        ),
        Intent::RotateCameraRight => held_intent(
            world,
            player,
            ControllerButton::CRight,
            PlayerIntentId::ROTATE_CAMERA_RIGHT,
        ),
        Intent::PoopEgg => poop_egg(world, player),
        Intent::ShootEgg => shoot_egg(world, player),
        Intent::FeatheryFlap => feathery_flap(world, player),
        Intent::AirFlap => air_flap(world, player),
        Intent::FlapFlip => flap_flip(world, player),
        Intent::Glide => glide(world, player),
        Intent::PackWhack => pack_whack(world, player),
        Intent::RatATatRap => rat_a_tat_rap(world, player),
        Intent::Dive => dive(world, player),
        Intent::WingWhack => wing_whack(world, player),
        Intent::TalonTorpedo => talon_torpedo(world, player),
        Intent::TalonTrot => talon_trot(world, player),
        Intent::Wonderwing => wonderwing(world, player),
    }
}

/// The player's buttons.
fn buttons<W: PlayersState>(world: &W, player: PlayerSlot) -> &Buttons {
    &world.player(player).buttons
}

fn beak_barge<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::B)
        && learned_and_together(world, AbilityId::BEAK_BARGE)
}

fn beak_buster<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::Z)
        && learned_and_together(world, AbilityId::BEAK_BUSTER)
}

fn enter_first_person<W: PlayersState + CameraWorld + FirstPersonEntryWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::CUp)
        && can_enter_first_person(world, player)
        && world
            .player(player)
            .action_input
            .is_enabled(PlayerIntentId::ENTER_FIRST_PERSON)
}

fn exit_first_person<W: PlayersState>(world: &mut W, player: PlayerSlot) -> bool {
    buttons(world, player).pressed(ControllerButton::CDown)
        && world
            .player(player)
            .action_input
            .is_enabled(PlayerIntentId::EXIT_FIRST_PERSON)
}

/// The two held intents (`__bainput_func_800979D8`): while the button is held, the intent's
/// switch off disarms the latch, and the latch is the answer; while it is not held, the latch
/// is armed and the answer is no.
fn held_intent<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
    button: ControllerButton,
    id: PlayerIntentId,
) -> bool {
    if buttons(world, player).held(button) {
        let input = &mut world.player_mut(player).action_input;
        if !input.is_enabled(id) {
            input.arm(id, false);
        }
        input.is_armed(id)
    } else {
        world.player_mut(player).action_input.arm(id, true);
        false
    }
}

fn poop_egg<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::CDown) && can_use_eggs(world, player)
}

fn shoot_egg<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::CUp) && can_use_eggs(world, player)
}

fn feathery_flap<W: PlayersState>(world: &mut W, player: PlayerSlot) -> bool {
    buttons(world, player).pressed(ControllerButton::A)
        && !world.player(player).wears_shoes()
        && world
            .player(player)
            .flags
            .is_clear(PlayerFlagId::HAS_FLAPPED)
}

fn air_flap<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::A) && can_air_flap(world, player)
}

fn flap_flip<W: ProgressWorld + PartyWorld + PlayersState>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::A)
        && learned_and_together(world, AbilityId::FLAP_FLIP)
}

fn glide<W: PlayersState + ProgressWorld>(world: &mut W, player: PlayerSlot) -> bool {
    buttons(world, player).held(ControllerButton::Z)
        && world.ability_learned(AbilityId::GLIDE)
        && !world.player(player).wears_shoes()
}

fn pack_whack<W: PlayersState + ProgressWorld>(world: &mut W, player: PlayerSlot) -> bool {
    buttons(world, player).pressed(ControllerButton::B) && can_pack_whack(world, player)
}

fn rat_a_tat_rap<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::B) && can_rat_a_tat_rap(world, player)
}

fn dive<W: PlayersState + ProgressWorld>(world: &mut W, player: PlayerSlot) -> bool {
    buttons(world, player).pressed(ControllerButton::B)
        && world.player(player).action_input.dive_cooldown == 0.0
        && can_dive(world, player)
}

fn wing_whack<W: PlayersState + ProgressWorld>(world: &mut W, player: PlayerSlot) -> bool {
    buttons(world, player).pressed(ControllerButton::B)
        && world.ability_learned(AbilityId::WING_WHACK)
        && world
            .player(player)
            .flags
            .is_clear(PlayerFlagId::HAS_PECKED)
        && !world.player(player).wears_shoes()
}

fn talon_torpedo<W: PlayersState + ProgressWorld + PartyWorld + ManagerWorld + TorpedoInventory>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    if !buttons(world, player).pressed(ControllerButton::Z) || !can_talon_torpedo(world, player) {
        return false;
    }
    // The item 70, five of it, for the state machine of a kind: 1 on success, else 0.
    let mut state = 0;
    world.torpedo_take(&mut state, TORPEDO_ITEM, TORPEDO_AMOUNT);
    state != 0
}

/// The item the talon torpedo costs (`_suinv_entrypoint_0`'s item 70).
const TORPEDO_ITEM: i32 = 70;
/// How much of it.
const TORPEDO_AMOUNT: i32 = 5;

fn talon_trot<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::CLeft)
        && learned_and_together(world, AbilityId::TALON_TROT)
}

fn wonderwing<W: PlayersState + ProgressWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    buttons(world, player).pressed(ControllerButton::CRight)
        && learned_and_together(world, AbilityId::WONDERWING)
}

/// Whether the R button has been held for `frames` frames or more (`bainput_func_80097B28` for 7,
/// `bainput_func_80097B4C` for 9; the count compared as a signed word).
#[doc(alias = "bainput_func_80097B28")]
#[doc(alias = "bainput_func_80097B4C")]
pub fn holds_r<W: PlayersState>(world: &mut W, player: PlayerSlot, frames: u32) -> bool {
    buttons(world, player).held_frames(ControllerButton::R) as i32 >= frames as i32
}

/// Whether the R button was tapped (`bainput_func_80097C7C`, `bainput_func_80097D28`): the actors
/// may notice the player, the intent 6 is off, for the nine-frame tap the input is not frozen
/// and the control mask has the R-tap bit, then the button went up in the last update after
/// fewer frames (as a signed word) than the tap allows.
///
/// # Panics
///
/// As [`PlayersState::player`], and for the nine-frame tap as
/// [`crate::actors::player::state_machine::control_mask::ControlMaskStack::allows`].
#[doc(alias = "bainput_func_80097C7C")]
#[doc(alias = "bainput_func_80097D28")]
pub fn tapped_r<W: PlayersState + TapChecks>(world: &mut W, player: PlayerSlot, tap: RTap) -> bool {
    use crate::actors::player::ControlMask;
    if !world.tap_noticeable(player) {
        return false;
    }
    if world
        .player(player)
        .action_input
        .is_enabled(PlayerIntentId::R_TAP_BLOCKED)
    {
        return false;
    }
    if tap == RTap::Nine {
        if world.tap_input_frozen(player) {
            return false;
        }
        if !world
            .player(player)
            .control_mask
            .allows(ControlMask::R_TAPS)
        {
            return false;
        }
    }
    if !world.tap_released_now(player) {
        return false;
    }
    let limit = match tap {
        RTap::Nine => 9,
        RTap::Seven => 7,
    };
    (world.tap_held_before(player) as i32) < limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_block_has_every_intent_on_and_no_cooldown() {
        let input = ActionInput::new();
        assert!(input.is_enabled(PlayerIntentId(31)) && input.is_armed(PlayerIntentId(0)));
        assert_eq!(input.dive_cooldown, 0.0);
    }

    #[test]
    fn the_switches_are_one_bit_per_id() {
        let mut input = ActionInput::new();
        input.enable(PlayerIntentId::R_TAP_BLOCKED, false);
        assert_eq!(input.enabled, !(1 << 6));
        input.enable(PlayerIntentId::R_TAP_BLOCKED, true);
        input.arm(PlayerIntentId(31), false);
        assert_eq!(input.armed, !(1 << 31));
        assert!(input.is_enabled(PlayerIntentId::R_TAP_BLOCKED));
    }

    #[test]
    #[should_panic(expected = "the intent 32 is none of 0 to 31")]
    fn an_id_past_the_word_panics() {
        ActionInput::new().is_enabled(PlayerIntentId(32));
    }

    #[test]
    fn the_tap_reads_ask_the_r_button_and_the_state_before_the_last_change() {
        use bt_input::mapping::ButtonState;
        let mut buttons = Buttons::new();
        buttons.history.counter = 120;
        let (r, z) = (ControllerButton::R.index(), ControllerButton::Z.index());
        buttons.history.ring[1][r] = ButtonState::new(100, true);
        buttons.history.ring[0][r] = ButtonState::new(119, false);
        buttons.history.ring[1][z] = ButtonState::new(100, true);
        buttons.history.ring[0][z] = ButtonState::new(50, false);
        assert!(r_released_now(&buttons));
        assert_eq!(r_held_before(&buttons), 19);
        buttons.history.ring[0][r] = ButtonState::new(118, false);
        assert!(!r_released_now(&buttons));
        assert_eq!(r_held_before(&buttons), 18);
    }

    #[test]
    fn the_cooldown_is_set_as_given() {
        let mut input = ActionInput::new();
        input.set_dive_cooldown(-0.0);
        assert!(input.dive_cooldown.is_sign_negative());
    }
}
