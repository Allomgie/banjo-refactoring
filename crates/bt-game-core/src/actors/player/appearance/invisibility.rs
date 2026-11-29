//! The invisibility (`Invisibility`, `overlays/ba/invisible.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/invisibility.md` fills it in. Step K0-c ported
//! the alpha reader `bainvisible_entrypoint_2` (level 0) as a method of the block; the rest of the
//! overlay (wave 4c, the rest of the plan) is here: the state changes (`set_part_state`), the
//! activity (`update_activity`), the ease, the readers and limits of the block, the three entries
//! that start and end the fade (`fade_in`, `make_visible`, `make_invisible`), the per-frame
//! update and the forced fade. The size function `bainvisible_entrypoint_0` is dropped (D-20).
//!
//! The original keeps one block, `InvisibleState` (0x7C bytes at `+0xA8` of the player), and
//! passes a part's address to its helpers; the port keeps the block as [`Invisibility`] and
//! names a part by its index (`part == 0` is the original's compare with the first part's
//! address).
//!
//! Equivalence decisions:
//! - The original indexes the block's two 0x30-byte parts with an `int` and no test; a part
//!   beyond the two reads beside the block. Its callers pass 0 or 1 (glitch candidate): the
//!   port panics with a message of its own.
//! - `func_808001BC_bainvisible` (the activity) is called by the update without its argument
//!   (`$a0` still holds the player; \[D\]); the port passes the player.
//! - The activity divides by the frame's time. A time of 0 is outside the domain: the original
//!   then traps at 0 times infinity on the console (category A), Rust yields NaN
//!   ([`Invisibility::advance_activity`] has a unit test).
//! - `func_808007CC_bainvisible` and `bainvisible_entrypoint_8` have no `return` in the
//!   original (\[D\]); no caller reads one.

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::effects::PlayerEffectsWorld;
use crate::actors::player::{OptionalComponent, PlayerSlot, PlayerStateTimerId, PlayersState};
use bt_core::math::scalar::{abs_f32, zero_if_small};
use bt_core::math::trig::normalize_degrees_signed;
use bt_core::math::vec3::{Vec3, distance_squared_xz, distance_xz};

/// T1. The invisibility (0x7C bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Invisibility {
    /// +0x00, +0x0C: the position and the yaw at the last update of the activity.
    pub last_position: Vec3,
    pub last_yaw: f32,
    /// +0x10: how much the player moves or turns, 0 to 1.
    pub activity: f32,
    /// +0x14, +0x18: the speed and the turn rate at which the activity is full.
    pub full_speed: f32,
    pub full_turn_rate: f32,
    /// +0x1C, +0x4C: the model's two parts (the first is the one that sounds).
    pub parts: [InvisiblePart; 2],
}

/// T2. One part's fade (0x30 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct InvisiblePart {
    pub state: FadeState, // +0x00 [O2]
    /// +0x04: the time before the fade out starts.
    pub delay: f32,
    pub target_alpha: f32, // +0x08
    pub alpha: f32,        // +0x0C
    pub min_alpha: f32,    // +0x10
    pub max_alpha: f32,    // +0x14
    /// +0x18: the time the limits hold.
    pub limit_time: f32,
    /// +0x1C: the limits hold \[O1: 0 and 1\].
    pub limited: bool,
    /// +0x20 to +0x2C: the forced fade: its alpha, where it started, its timer, its duration.
    pub forced_alpha: f32,
    pub forced_from: f32,
    pub forced_timer: f32,
    pub forced_duration: f32,
}

/// T3. A part's state \[O2: 0 to 4 are written, all literals\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct FadeState(pub u8);
impl FadeState {
    pub const VISIBLE: Self = Self(0);
    pub const FADING_IN: Self = Self(1);
    pub const STARTING: Self = Self(2);
    pub const INVISIBLE: Self = Self(3);
    pub const FORCED: Self = Self(4);
}

/// T4. The parts a call applies to: bit 0 the first part (Banjo), bit 1 the second \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PartMask(pub u32);
impl PartMask {
    pub const NONE: Self = Self(0);
    pub const FIRST: Self = Self(1);
    pub const SECOND: Self = Self(2);
    pub const BOTH: Self = Self(3);

    /// Whether the mask holds the part (0 or 1).
    fn has(self, part: usize) -> bool {
        self.0 & (1 << part) != 0
    }
}

/// The part's alpha at the start and while it shows, as the fade out begins.
const START_ALPHA: f32 = 1.0;
/// The delay before the fade out starts, in seconds.
const START_DELAY: f32 = 0.67;
/// The speed (units per second) and the turn rate (degrees per second) at which the activity is full.
const FULL_SPEED: f32 = 750.0;
const FULL_TURN_RATE: f32 = 135.0;
/// The target alpha of the first part: a fraction of the activity plus a base.
const FIRST_TARGET_SLOPE: f32 = 0.255;
const FIRST_TARGET_BASE: f32 = 0.074_999_995;
/// The same for the second part.
const SECOND_TARGET_SLOPE: f32 = 0.199_999_99;
const SECOND_TARGET_BASE: f32 = 0.399_999_98;
/// The ease's share of the rest per update, and the rest under which it has arrived.
const EASE_SHARE: f32 = 0.25;
const EASE_REST: f32 = 0.01;
/// The sounds of the first part turning invisible and of the fade back in.
const INVISIBLE_SOUND: i32 = 0x65E;
const VISIBLE_SOUND: i32 = 0x65D;

impl InvisiblePart {
    /// Eases the alpha a quarter of the way to its target; true when the rest was under 0.01
    /// (`func_808003AC_bainvisible`).
    #[doc(alias = "func_808003AC_bainvisible")]
    pub fn ease(&mut self) -> bool {
        let rest = self.target_alpha - self.alpha;
        self.alpha += rest * EASE_SHARE;
        zero_if_small(rest, EASE_REST) == 0.0
    }
}

impl Invisibility {
    /// Sets the speed and the turn rate at which the activity is full
    /// (`bainvisible_entrypoint_1`, `_bainvisible_entrypoint_1`).
    #[doc(alias = "bainvisible_entrypoint_1")]
    #[doc(alias = "_bainvisible_entrypoint_1")]
    pub fn set_full_activity(&mut self, speed: f32, turn_rate: f32) {
        self.full_speed = speed;
        self.full_turn_rate = turn_rate;
    }

    /// Sets the alpha limits of the parts in the mask; they hold for `time` seconds, and not at
    /// all when `time` is 0 (`bainvisible_entrypoint_7`, `_bainvisible_entrypoint_7`).
    #[doc(alias = "bainvisible_entrypoint_7")]
    #[doc(alias = "_bainvisible_entrypoint_7")]
    pub fn set_alpha_limits(&mut self, parts: PartMask, min_alpha: f32, max_alpha: f32, time: f32) {
        let limited = time != 0.0;
        for (index, part) in self.parts.iter_mut().enumerate() {
            if parts.has(index) {
                part.limited = limited;
                part.limit_time = time;
                part.min_alpha = min_alpha;
                part.max_alpha = max_alpha;
            }
        }
    }

    /// The activity of a frame (`func_808001BC_bainvisible` after its reads of the player): how
    /// far the player moved and turned since the last call, as fractions of the full speed and
    /// turn rate (each 1 above its full value, the larger one is the activity), then the
    /// targets of the parts that are invisible, and each limited part's target clamped into its
    /// limits. `position` and `yaw` are the player's now; they become the last ones.
    ///
    /// A `delta` of 0 is outside the domain: the inverse is infinite and the products NaN (the
    /// console traps at 0 times infinity; category A).
    pub fn advance_activity(&mut self, position: &Vec3, yaw: f32, delta: f32) {
        let inverse_delta = 1.0 / delta;
        let mut speed_fraction = distance_xz(position, &self.last_position) * inverse_delta;
        self.last_position = *position;
        if self.full_speed < speed_fraction {
            speed_fraction = 1.0;
        } else {
            speed_fraction /= self.full_speed;
        }
        let turn = abs_f32(normalize_degrees_signed(yaw - self.last_yaw));
        self.last_yaw = yaw;
        let turn_rate = turn * inverse_delta;
        let turn_fraction = if self.full_turn_rate < turn_rate {
            1.0
        } else {
            turn_rate / self.full_turn_rate
        };
        let activity = if turn_fraction < speed_fraction {
            speed_fraction
        } else {
            turn_fraction
        };
        self.activity = activity;
        if self.parts[0].state == FadeState::INVISIBLE {
            self.parts[0].target_alpha = FIRST_TARGET_SLOPE * activity + FIRST_TARGET_BASE;
        }
        if self.parts[1].state == FadeState::INVISIBLE {
            self.parts[1].target_alpha = SECOND_TARGET_SLOPE * activity + SECOND_TARGET_BASE;
        }
        for part in &mut self.parts {
            if part.limited {
                if part.target_alpha < part.min_alpha {
                    part.target_alpha = part.min_alpha;
                }
                if part.max_alpha < part.target_alpha {
                    part.target_alpha = part.max_alpha;
                }
            }
        }
    }

    /// The current alpha of a part, 0 to 1 (`bainvisible_entrypoint_2`,
    /// `_bainvisible_entrypoint_2`).
    ///
    /// # Panics
    ///
    /// For a part other than 0 and 1, where the original reads beside the block (glitch
    /// candidate; its callers pass 0 or 1).
    #[doc(alias = "bainvisible_entrypoint_2")]
    #[doc(alias = "_bainvisible_entrypoint_2")]
    pub fn alpha(&self, part: i32) -> f32 {
        let part = usize::try_from(part)
            .ok()
            .and_then(|part| self.parts.get(part))
            .unwrap_or_else(|| {
                panic!("Invisibility::alpha: the part {part} is not one of the two parts (0 or 1)")
            });
        part.alpha
    }
}

/// What the invisibility needs of the world: the players, the frame's time and the sounds.
pub trait InvisibilityBounds: PlayersState + EngineWorld + PlayerEffectsWorld {}
impl<W: PlayersState + EngineWorld + PlayerEffectsWorld> InvisibilityBounds for W {}

/// Sets a part's state (`func_80800000_bainvisible`): the state is stored first, then by state.
/// VISIBLE turns the invisibility's component off when both parts are visible. STARTING (when the
/// component is off) turns it on and starts the activity: the full speed and turn rate, the last
/// position and yaw, both parts at alpha one with their delay and no limits, the activity
/// cleared, and its first update. INVISIBLE of the first part sounds. FORCED turns the component
/// on (both alphas one) if it is off, and starts the part's forced fade from its alpha. FADING_IN
/// lifts the limits and aims at one. Any other state is only stored.
///
/// # Panics
///
/// For a part other than 0 and 1.
#[doc(alias = "func_80800000_bainvisible")]
pub fn set_part_state<W: InvisibilityBounds>(
    world: &mut W,
    slot: PlayerSlot,
    part: usize,
    state: FadeState,
) {
    world.player_mut(slot).invisibility.parts[part].state = state;
    match state {
        FadeState::VISIBLE => {
            let player = world.player_mut(slot);
            let parts = &player.invisibility.parts;
            if parts[0].state == FadeState::VISIBLE && parts[1].state == FadeState::VISIBLE {
                player.switches.set(OptionalComponent::Invisibility, 0);
            }
        }
        FadeState::STARTING => {
            if world
                .player(slot)
                .switches
                .get(OptionalComponent::Invisibility)
                != 0
            {
                return;
            }
            let position = world.player(slot).physics.work_position();
            let yaw = world.player(slot).yaw.get();
            let player = world.player_mut(slot);
            player.switches.set(OptionalComponent::Invisibility, 1);
            let block = &mut player.invisibility;
            block.set_full_activity(FULL_SPEED, FULL_TURN_RATE);
            block.last_position = position;
            block.last_yaw = yaw;
            for part in block.parts.iter_mut().rev() {
                part.limited = false;
                part.alpha = START_ALPHA;
                part.delay = START_DELAY;
            }
            block.activity = 0.0;
            update_activity(world, slot);
        }
        FadeState::INVISIBLE => {
            if part == 0 {
                world.play_sound_plain(slot, INVISIBLE_SOUND, 1.0);
            }
        }
        FadeState::FORCED => {
            let player = world.player_mut(slot);
            if player.switches.get(OptionalComponent::Invisibility) == 0 {
                player.switches.set(OptionalComponent::Invisibility, 1);
                player.invisibility.parts[1].alpha = START_ALPHA;
                player.invisibility.parts[0].alpha = START_ALPHA;
            }
            let part = &mut player.invisibility.parts[part];
            part.forced_from = part.alpha;
            part.forced_timer = 0.0;
        }
        FadeState::FADING_IN => {
            let part = &mut world.player_mut(slot).invisibility.parts[part];
            part.limited = false;
            part.target_alpha = 1.0;
        }
        _ => {}
    }
}

/// The activity of a frame (`func_808001BC_bainvisible`): reads the player's position and yaw and
/// the frame's time, and advances the block's activity ([`Invisibility::advance_activity`]).
///
/// The original's caller (the update) leaves out the argument; the player is still in `$a0` (\[D\]).
#[doc(alias = "func_808001BC_bainvisible")]
pub fn update_activity<W: InvisibilityBounds>(world: &mut W, slot: PlayerSlot) {
    let delta = world.frame_time().delta();
    let position = world.player(slot).physics.work_position();
    let yaw = world.player(slot).yaw.get();
    world
        .player_mut(slot)
        .invisibility
        .advance_activity(&position, yaw, delta);
}

/// Fades both parts in and clears the invisibility's state timer
/// (`bainvisible_entrypoint_3`, the init).
#[doc(alias = "bainvisible_entrypoint_3")]
#[doc(alias = "_bainvisible_entrypoint_3")]
pub fn fade_in<W: InvisibilityBounds>(world: &mut W, slot: PlayerSlot) {
    set_part_state(world, slot, 0, FadeState::FADING_IN);
    set_part_state(world, slot, 1, FadeState::FADING_IN);
    world
        .player_mut(slot)
        .state_timers
        .clear(PlayerStateTimerId::INVISIBILITY);
}

/// Makes both parts visible and clears the state timer (`bainvisible_entrypoint_4`, the free).
#[doc(alias = "bainvisible_entrypoint_4")]
#[doc(alias = "_bainvisible_entrypoint_4")]
pub fn make_visible<W: InvisibilityBounds>(world: &mut W, slot: PlayerSlot) {
    set_part_state(world, slot, 0, FadeState::VISIBLE);
    set_part_state(world, slot, 1, FadeState::VISIBLE);
    world
        .player_mut(slot)
        .state_timers
        .clear(PlayerStateTimerId::INVISIBILITY);
}

/// Starts both parts' fade out and sets the state timer to `time`
/// (`bainvisible_entrypoint_5`; `AppearanceWorld::make_invisible` is the interface's name).
#[doc(alias = "bainvisible_entrypoint_5")]
#[doc(alias = "_bainvisible_entrypoint_5")]
pub fn make_invisible<W: InvisibilityBounds>(world: &mut W, slot: PlayerSlot, time: f32) {
    set_part_state(world, slot, 0, FadeState::STARTING);
    set_part_state(world, slot, 1, FadeState::STARTING);
    world
        .player_mut(slot)
        .state_timers
        .set(PlayerStateTimerId::INVISIBILITY, time);
}

/// The update, every frame (`bainvisible_entrypoint_6`): the activity while the first part is
/// invisible, then each part by state. STARTING counts its delay down and turns invisible below
/// 0. INVISIBLE eases, fades back in with a sound when the state timer is done, and counts the
/// limits' time down (the limits end at 0 or below). FORCED steps its timer and moves the alpha
/// between where it started and the forced alpha. FADING_IN eases and turns visible on arrival.
/// The frame's time is read at each use, as the original does.
#[doc(alias = "bainvisible_entrypoint_6")]
#[doc(alias = "_bainvisible_entrypoint_6")]
pub fn update_invisibility<W: InvisibilityBounds>(world: &mut W, slot: PlayerSlot) {
    if world.player(slot).invisibility.parts[0].state == FadeState::INVISIBLE {
        update_activity(world, slot);
    }
    for index in 0..2 {
        match world.player(slot).invisibility.parts[index].state {
            FadeState::STARTING => {
                let delta = world.frame_time().delta();
                let part = &mut world.player_mut(slot).invisibility.parts[index];
                part.delay -= delta;
                if part.delay < 0.0 {
                    set_part_state(world, slot, index, FadeState::INVISIBLE);
                }
            }
            FadeState::INVISIBLE => {
                world.player_mut(slot).invisibility.parts[index].ease();
                if world
                    .player(slot)
                    .state_timers
                    .is_done(PlayerStateTimerId::INVISIBILITY)
                {
                    set_part_state(world, slot, index, FadeState::FADING_IN);
                    world.play_sound_plain(slot, VISIBLE_SOUND, 1.0);
                }
                if world.player(slot).invisibility.parts[index].limited {
                    let delta = world.frame_time().delta();
                    let part = &mut world.player_mut(slot).invisibility.parts[index];
                    part.limit_time -= delta;
                    if part.limit_time <= 0.0 {
                        part.limited = false;
                    }
                }
            }
            FadeState::FORCED => {
                let delta = world.frame_time().delta();
                let part = &mut world.player_mut(slot).invisibility.parts[index];
                part.forced_timer += delta;
                let progress = if part.forced_timer < part.forced_duration {
                    part.forced_timer / part.forced_duration
                } else {
                    1.0
                };
                part.alpha = (part.forced_alpha - part.forced_from) * progress + part.forced_from;
            }
            FadeState::FADING_IN => {
                let arrived = world.player_mut(slot).invisibility.parts[index].ease();
                if arrived {
                    set_part_state(world, slot, index, FadeState::VISIBLE);
                }
            }
            _ => {}
        }
    }
}

/// Forces one part to an alpha over a duration (`func_808007CC_bainvisible`): the part goes
/// FORCED, and the forced alpha and duration are set. The original has no `return` (\[D\]).
///
/// # Panics
///
/// For a part other than 0 and 1.
#[doc(alias = "func_808007CC_bainvisible")]
pub fn force_part_alpha<W: InvisibilityBounds>(
    world: &mut W,
    slot: PlayerSlot,
    part: usize,
    alpha: f32,
    duration: f32,
) {
    set_part_state(world, slot, part, FadeState::FORCED);
    let part = &mut world.player_mut(slot).invisibility.parts[part];
    part.forced_alpha = alpha;
    part.forced_duration = duration;
}

/// Forces the parts in the mask to an alpha over a duration (`bainvisible_entrypoint_8`; no
/// `return` in the original, \[D\]).
#[doc(alias = "bainvisible_entrypoint_8")]
#[doc(alias = "_bainvisible_entrypoint_8")]
pub fn force_alpha<W: InvisibilityBounds>(
    world: &mut W,
    slot: PlayerSlot,
    parts: PartMask,
    alpha: f32,
    duration: f32,
) {
    for index in 0..2 {
        if parts.has(index) {
            force_part_alpha(world, slot, index, alpha, duration);
        }
    }
}

/// The most players the sort holds: the original keeps their distances in an array of eight.
const SORT_CAPACITY: usize = 8;

/// Sorts the players by their distance in the XZ plane to a point, farthest first
/// (`bainvisible_entrypoint_9`): a stable insertion sort of the slots, in place.
///
/// # Panics
///
/// "sort_by_distance: more than eight players" for a longer list (the original writes beside its
/// eight distances; glitch candidate, the count is the roster's drawn-last count).
#[doc(alias = "bainvisible_entrypoint_9")]
#[doc(alias = "_bainvisible_entrypoint_9")]
pub fn sort_by_distance<W: PlayersState>(world: &W, slots: &mut [PlayerSlot], from: &Vec3) {
    assert!(
        slots.len() <= SORT_CAPACITY,
        "sort_by_distance: more than eight players"
    );
    let mut distances = [0.0_f32; SORT_CAPACITY];
    for i in 0..slots.len() {
        let current = slots[i];
        let distance = distance_squared_xz(&world.player(current).physics.work_position(), from);
        let mut j = i;
        while j > 0 && distances[j - 1] < distance {
            slots[j] = slots[j - 1];
            distances[j] = distances[j - 1];
            j -= 1;
        }
        slots[j] = current;
        distances[j] = distance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(alpha: f32) -> InvisiblePart {
        InvisiblePart {
            state: FadeState::VISIBLE,
            delay: 0.0,
            target_alpha: 0.0,
            alpha,
            min_alpha: 0.0,
            max_alpha: 0.0,
            limit_time: 0.0,
            limited: false,
            forced_alpha: 0.0,
            forced_from: 0.0,
            forced_timer: 0.0,
            forced_duration: 0.0,
        }
    }

    fn block() -> Invisibility {
        Invisibility {
            last_position: Vec3::ZERO,
            last_yaw: 0.0,
            activity: 0.0,
            full_speed: 0.0,
            full_turn_rate: 0.0,
            parts: [part(0.25), part(0.75)],
        }
    }

    #[test]
    fn the_ease_moves_a_quarter_and_reports_a_small_rest() {
        let mut p = part(0.0);
        p.target_alpha = 1.0;
        assert!(!p.ease());
        assert_eq!(p.alpha, 0.25);
        p.alpha = 0.995;
        assert!(p.ease(), "the rest of 0.005 is under 0.01");
        p.alpha = 0.0;
        p.target_alpha = 0.01;
        assert!(!p.ease(), "a rest of exactly 0.01 is not under 0.01");
    }

    #[test]
    fn the_limits_are_set_for_the_parts_in_the_mask_and_hold_with_a_time() {
        let mut b = block();
        b.set_alpha_limits(PartMask::SECOND, 0.1, 0.9, 2.0);
        assert!(!b.parts[0].limited);
        assert_eq!((b.parts[1].min_alpha, b.parts[1].max_alpha), (0.1, 0.9));
        assert!(b.parts[1].limited);
        b.set_alpha_limits(PartMask::BOTH, 0.2, 0.8, 0.0);
        assert!(!b.parts[0].limited && !b.parts[1].limited);
        assert_eq!(b.parts[0].limit_time, 0.0);
        b.set_alpha_limits(PartMask(4), 0.0, 0.0, 1.0);
        assert_eq!(b.parts[0].min_alpha, 0.2, "bit 2 names no part");
    }

    #[test]
    fn the_activity_is_the_larger_fraction_and_sets_the_invisible_targets() {
        let mut b = block();
        b.set_full_activity(750.0, 135.0);
        b.parts[0].state = FadeState::INVISIBLE;
        b.parts[1].state = FadeState::INVISIBLE;
        // Half the full speed (375 units per second) and no turn.
        b.advance_activity(&Vec3::new(6.25, 0.0, 0.0), 0.0, 1.0 / 60.0);
        assert!((b.activity - 0.5).abs() < 1e-6, "{}", b.activity);
        assert!((b.parts[0].target_alpha - (0.255 * b.activity + 0.075)).abs() < 1e-6);
        assert_eq!(b.last_position, Vec3::new(6.25, 0.0, 0.0));
        // Above the full speed the fraction is 1; a turn of 90 degrees in a second is two thirds.
        b.advance_activity(&Vec3::new(1000.0, 0.0, 0.0), 90.0, 1.0);
        assert_eq!(b.activity, 1.0);
        b.advance_activity(&Vec3::new(1000.0, 0.0, 0.0), 180.0, 1.0);
        assert!((b.activity - 90.0 / 135.0).abs() < 1e-6);
        assert_eq!(b.last_yaw, 180.0);
    }

    #[test]
    fn a_limited_target_is_clamped_into_its_limits() {
        let mut b = block();
        b.parts[0].state = FadeState::INVISIBLE;
        b.set_full_activity(750.0, 135.0);
        b.set_alpha_limits(PartMask::FIRST, 0.5, 0.6, 1.0);
        b.advance_activity(&Vec3::ZERO, 0.0, 1.0);
        assert_eq!(
            b.parts[0].target_alpha, 0.5,
            "the target 0.075 is lifted to the minimum"
        );
    }

    #[test]
    fn a_frame_time_of_zero_gives_not_a_number_where_the_console_traps() {
        // Category A: 0 times infinity (the console raises the invalid operation).
        let mut b = block();
        b.set_full_activity(750.0, 135.0);
        b.advance_activity(&Vec3::ZERO, 0.0, 0.0);
        assert!(b.activity.is_nan());
    }

    #[test]
    fn the_part_mask_names_the_parts_by_bit() {
        assert!(PartMask::FIRST.has(0) && !PartMask::FIRST.has(1));
        assert!(!PartMask::SECOND.has(0) && PartMask::SECOND.has(1));
        assert!(PartMask::BOTH.has(0) && PartMask::BOTH.has(1));
        assert!(!PartMask::NONE.has(0));
    }

    #[test]
    fn alpha_reads_the_part() {
        assert_eq!(block().alpha(0), 0.25);
        assert_eq!(block().alpha(1), 0.75);
    }

    #[test]
    #[should_panic(expected = "the part 2 is not one of the two parts")]
    fn a_third_part_panics() {
        block().alpha(2);
    }

    #[test]
    #[should_panic(expected = "the part -1 is not one of the two parts")]
    fn a_negative_part_panics() {
        block().alpha(-1);
    }
}
