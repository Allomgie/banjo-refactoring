# Plan: bt_game::subsystems::timers (from the timer part of core2/1EA78C0.c; decomp FORK HEAD)

Group-wide questions: `collision.md` §11.

## 1. Summary

Nine countdowns of the game (slot 1 is the air meter of
`actors::player::vitals`). A timer runs while its enable count is above
0, it is not paused, not held for this frame and its slot's gates allow
it (a cutscene, a locked player, frozen input, a walking drone, by the
slot's gate bits). It counts the game's frame time down to 0, then calls
its expiry hook once and stops; its displayed value (whole steps of a
maximum) goes to the HUD counter of the slot. Timers with tick sounds
play a rising tick between 5 and 1 seconds and an alarm below 1. Shape:
the state struct `Timers` (S9), free functions generic over the
world.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800CE3E0` [D] | – | – | **a slot outside 0 to 8: panic (G16)** | – | none | slot 0 to 8 | – | – |
| C2 | `func_800CE3F4`, `func_800CEBD8` | r the slot's HUD item and gates (ROM), display | 4b-4 `show_counter`, `hide_counter` (Q-4b4-8); C4's gate calls | none | – | none | – | the table `D_8011AA30` from ROM | – |
| C3 | `func_800CE438` [D], `func_800CE49C`, `func_800CE980` [D], `func_800CE9E8` | rw time, display, maxima | bt_core `remap_clamped`; C2 | the float-to-int of the display (a NaN time) | the display truncated after subtracting 0.0001 | none | – | – | – |
| C4 | `func_800CE59C` | r gates (ROM) | – | none | – | none | – | as C2 | – |
| C5 | `func_800CE628` | rw every timer; w the sound state | 4b-1 `world_state`, 4c `main_player`, `game_frame_time`, `in_cutscene`, 4c `is_locked`, `input_frozen`, `is_walking_as_drone`; C4, the expiry hook, C3, C6 | the hook's | – | none | – | – | – |
| C6 | `func_800CEC94` [D], `func_800CE7DC` | rw the two sound bytes, `sounds_active` | the loop sound (start, stop, pitch), the handle sound (start, keep, stop) | none | the tick's pitch from the time (a float-to-int) | none | – | the alarm's preset `D_8011AA68` from ROM | – |
| C7 | `func_800CE524`, `func_800CE83C`, `func_800CE864` [D], `func_800CE88C`, `func_800CE8D8`, `func_800CE928`, `func_800CEA38` | w the timer's fields | – | none | – | the enable count is an `i8` (+1 wraps at 127: G17) | – | – | the expiry argument while there is no hook |
| C8 | `func_800CE95C` [D], `func_800CEA60` [D], `func_800CEA84` [D], `func_800CEAA8` [D], `func_800CEAD0` [D], `func_800CEB08`, `func_800CEB54` [D], `func_800CEB80` | r the timer | – | none | – | none | – | – | – |

**Exceptions.** O6: C8's queries return; the setters write state.
O7: C5 stores `previous_time`, `previous_display`, then the time; at
expiry the time (0), the hook cleared (with its argument), the call,
then the enable count 0 (the hook can see the cleared slot); then C3.
O8: none. O9: none (no stop between stores in C5 except the hook's own).

**[D] forms.** `func_800CE3E0`, `func_800CE438`, `func_800CEC94` are K&R
(the latter two missed by the function list; both called in this TU).
`func_800CE864`, `func_800CE95C`, `func_800CE980`, `func_800CEA60`,
`func_800CEA84`, `func_800CEAA8` and `func_800CEAD0` call the slot getter
(or `func_800CEA60`) without an argument: the slot is still in the first
argument register; the port passes it. `func_800CEB54` is `int` without
a `return`: it leaves `func_800CEB08`'s answer in the return register
(checked in the oracle's assembly) and three callers test it: the port
returns `bool`. `func_800CE980` and `func_800CE9E8` are `int` without a
`return` and no caller uses a result.

**G rows.** G16: a slot outside 0 to 8 addresses past the table (the
sound bytes or beyond): panic ("timers: no timer <slot>"), a glitch
candidate. G17: enabling a timer 128 times wraps its count negative
(the timer stops): reproduced (`wrapping_add`).

## 3. State (ids T)

| Id | Original | Rust | Rule |
|---|---|---|---|
| T1 | `D_8012B030` (9 × 0x20) | `Timers::slots` | interface S9, row 199 |
| T2 | `D_8012B030` +0x120, +0x121 | `Timers::alarm_sound`, `Timers::tick_sound_on` | interface row 199 ("two sound bytes") |
| T3 | `D_8011AA30` (9 × 6 bytes, ROM) | `Timers::config` | ROM content, loaded by the adapter (as `collision_resolve.md`'s `SurfaceKinds`) |
| T4 | `D_8011AA68` (ROM) | the alarm's sound preset, passed to the sound call | ROM content (`TIMER_ALARM_PRESET` names the address) |

**The `TimerExpiry` ids (2026-11-18, APPLY_DECISIONS #15).** One number
per function the original stores as a timer's expiry hook: the callers of
F13 (`func_800CE928`) that pass a function, found by grep in the decomp
(the other calls pass none). The plan that ports the function declares
the constant with this number (`pub const AIR_RAN_OUT: TimerExpiry =
TimerExpiry(1);`) and `bt_game`'s `run_timer_expiry` maps it back; 0 is
not used (no hook is `None`). The names are (P), from the kinds' files.

| Id | Function | Caller of F13 | Name (P) | Owner |
|---|---|---|---|---|
| 1 | `func_800CF734` | `core2/1EA78C0.c:786`, `:926` | `AIR_RAN_OUT` (named) | 4c-2 `air.md` F13 |
| 2 | `_chdinoswitches_entrypoint_4` | `ch/dino/switches.c:204`, `:211` | `DINO_SWITCH` | the plan of the dino switches |
| 3 | `_chwaspstatue_entrypoint_0` | `ch/waspstatue.c:82` | `WASP_STATUE` | the plan of the wasp statue |
| 4 | `_chpotogoldgame_entrypoint_0` | `ch/potogoldgame.c:250` | `POT_O_GOLD_GAME` | the plan of the pot-of-gold game |
| 5 | `_chpotogoldbits_entrypoint_1` | `ch/potogoldbits.c:218` | `POT_O_GOLD_BITS` | the plan of the pot-of-gold bits |
| 6 | `_chfactorymagnet_entrypoint_0` | `ch/factory/magnet.c:452` | `FACTORY_MAGNET` | the plan of the factory magnet |
| 7 | `_chfactoryempspell_entrypoint_0` | `ch/factory/empspell.c:554` | `FACTORY_EMP_SPELL` | the plan of the factory's spell |
| 8 | `_chdiggerboss_entrypoint_2` | `ch/digger/boss.c:2167` | `DIGGER_BOSS` | the plan of the digger boss |
| 9 | `_chwaterfallgrill_entrypoint_0` | `ch/waterfall/grill.c:61`, `:67` | `WATERFALL_GRILL` | 5a-1 `arch_grill.md` C14, C15 |

(Paths under the decomp's `src/overlays/` for `ch/`, `src/` for
`core2/`.)

```rust
//! `bt_game::subsystems::timers` (plan `timers.md`).
use crate::iface::types::{HudItem, TimerSlot};
use crate::standins2::*;

/// T5 [fixed, Q-4b2-29, P3-21: §E Q-5a1-9 (b)]. The expiry hook as an id:
/// the core stores it, `bt_game` maps it to its function (as the kinds'
/// registry does) through `TimerWorld::run_timer_expiry`, and a kind
/// compares ids, not `fn` pointers. The owners of the functions declare
/// the ids (4c-2's `air_ran_out`, 5a-1's waterfall grill) with the
/// numbers of the plan's id table (APPLY_DECISIONS #15; 0 is not used).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimerExpiry(pub u16);

/// The expiry and its argument (+0x18, +0x1C).
pub type TimerExpiryCall = (TimerExpiry, i32);

/// The call of an expiry (R-up on `TimerWorld`; `bt_game` implements it).
pub trait TimerExpiryWorld {
    fn run_timer_expiry(&mut self, expiry: TimerExpiry, slot: TimerSlot, argument: i32);
}

/// S9 [fixed: the interface's slots and two sound bytes; the ROM table;
/// no longer generic, the hook being an id (P3-21)].
pub struct Timers {
    /// T1.
    pub slots: [Timer; 9],
    /// T2: the handle of the alarm sound (0 none).
    pub alarm_sound: u8,
    /// T2: the tick loop plays.
    pub tick_sound_on: bool,
    /// T3.
    pub config: [TimerConfig; 9],
}

/// T6 [fixed]. One timer (0x20 bytes).
pub struct Timer {
    /// +0x00, +0x04: seconds left, and before this frame's step.
    pub time: f32,
    pub previous_time: f32,
    /// +0x08, +0x0A: the displayed value before this step, and now.
    pub previous_display: i16,
    pub display: i16,
    /// +0x0C, +0x10: the time and the display that are full.
    pub max_time: f32,
    pub max_display: i16,
    /// +0x12: runs while above 0 (G17).
    pub enable_count: i8,
    /// +0x13: a caller's pause (the setter stores its argument, O1).
    pub paused: u8,
    /// +0x14: held for one frame (cleared by every update).
    pub held: u8,
    /// +0x15: the sounds play even when the gates stop the timer.
    pub sounds_when_gated: u8,
    /// +0x16: a tick or the alarm played in the last update.
    pub sounds_active: bool,
    /// +0x18, +0x1C.
    pub on_expiry: Option<TimerExpiryCall>,
}

/// T7 [fixed]. A slot's row of `D_8011AA30`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerConfig {
    /// The HUD counter that shows the timer.
    pub hud_item: HudItem,
    /// Ticks and alarm (C6).
    pub has_sounds: bool,
    /// What stops the timer (T8).
    pub gates: TimerGates,
}

/// T8 [fixed]. The gate bits of a slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimerGates(pub u16);

impl TimerGates {
    /// Bit 0: a locked main player.
    pub const LOCKED: u16 = 0x1;
    /// Bit 1: frozen input.
    pub const INPUT_FROZEN: u16 = 0x2;
    /// Bit 2: a cutscene.
    pub const CUTSCENE: u16 = 0x4;
    /// Bit 3: a drone walking to its target.
    pub const DRONE_WALK: u16 = 0x8;
}

/// T4: names the ROM preset of the alarm (the adapter's address; the
/// porter reads it from the data).
pub struct TimerAlarmPreset;

/// The tick loop's sound id (a literal of the code).
pub const TICK_SOUND: u32 = 0x92;
```

## 4. Types (ids T)

`TimerSlot` (T27) is the interface's; the gates' four conditions are a
local value of C5 (T9 below).

```rust
/// T9 [preferred]. What the gates test, asked once per update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GateConditions {
    pub cutscene: bool,
    pub locked: bool,
    pub input_frozen: bool,
    pub drone_walk: bool,
}
```

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_800CE3E0` [D] | `timer`, `timer_mut` | ported (G16) | C1 | fixed |
| F2 | `func_800CE3F4` | `show_timer_value` | ported | C2 | fixed |
| F3 | `func_800CE438` [D] | `time_from_display` | ported | C3 | fixed |
| F4 | `func_800CE49C` | `update_display` | ported | C3 | fixed |
| F5 | `func_800CE524` | `clear_timers` | ported | C7 | fixed |
| F6 | `func_800CE59C` | `timer_allowed` | ported | C4 | fixed |
| F7 | `func_800CE628` | `update_timers` (`TimerWorld`) | ported | C5 | fixed |
| F8 | `func_800CE7DC` | `stop_timer_sounds` | ported | C6 | fixed |
| F9 | `func_800CE83C` | `set_timer_paused` | ported | C7 | fixed |
| F10 | `func_800CE864` [D] | `hold_timer` (`TimerWorld`) | ported | C7 | fixed |
| F11 | `func_800CE88C` | `enable_timer` | ported | C7 | fixed |
| F12 | `func_800CE8D8` | `start_timer` | ported | C7 | fixed |
| F13 | `func_800CE928` | `set_timer_expiry` | ported | C7 | fixed |
| F14 | `func_800CE95C` [D] | `timer_expiry` | ported | C8 | fixed |
| F15 | `func_800CE980` [D] | `set_timer_time` | ported | C3 | fixed |
| F16 | `func_800CE9E8` | `set_timer_display` | ported | C3 | fixed |
| F17 | `func_800CEA38` | `set_timer_sounds_when_gated` | ported | C7 | fixed |
| F18 | `func_800CEA60` [D] | `timer_time` | ported | C8 | fixed |
| F19 | `func_800CEA84` [D] | `timer_display` | ported | C8 | fixed |
| F20 | `func_800CEAA8` [D] | `timer_running` | ported | C8 | fixed |
| F21 | `func_800CEAD0` [D] | `timer_expired` | ported | C8 | fixed |
| F22 | `func_800CEB08` | `crossed_time` | ported | C8 | fixed |
| F23 | `func_800CEB54` [D] | `timer_crossed_time` | ported, returns the result | C8 | fixed |
| F24 | `func_800CEB80` | `timer_crossed_display` | ported | C8 | fixed |
| F25 | `func_800CEBD8` | `show_timer` | ported | C2 | fixed |
| F26 | `func_800CEC94` [D] | `update_timer_sounds` | ported | C6 | fixed |
| F27 | – | `gate_conditions` | helper: the four asks of F7 and F25 | C4 | preferred |

Counts: 26 originals; planned 26, merged 0, split 0, deferred 0,
dropped 0; one helper.

```rust
pub use crate::iface::traits::TimerState; // interface F9

/// What this unit needs.
pub trait TimersEnv: TimerState + TimerCalls + TimerExpiryWorld {}

/// F1. G16 outside 0 to 8.
pub fn timer<W: TimerState>(world: &W, slot: TimerSlot) -> &Timer { todo!() }
pub fn timer_mut<W: TimerState>(world: &mut W, slot: TimerSlot) -> &mut Timer { todo!() }
/// F2. The display on the slot's counter.
pub fn show_timer_value<W: TimersEnv>(world: &mut W, slot: TimerSlot) { todo!() }
/// F3. The time that the display stands for (linear in the maxima).
pub fn time_from_display<W: TimersEnv>(world: &mut W, slot: TimerSlot) { todo!() }
/// F4. The display from the time (1 to the maximum plus 1, less a
/// little, truncated); shown if asked.
pub fn update_display<W: TimersEnv>(world: &mut W, slot: TimerSlot, show: bool) { todo!() }
/// F5. Everything but the maxima and the config cleared.
pub fn clear_timers<W: TimerState>(world: &mut W) { todo!() }
/// F6. False if a gate of the slot meets its condition.
pub fn timer_allowed<W: TimerState>(world: &W, slot: TimerSlot, conditions: GateConditions) -> bool { todo!() }
/// F7. While the game is played: each slot steps (C5), sounds, hold cleared.
pub fn update_timers<W: TimersEnv>(world: &mut W) { todo!() }
/// F8.
pub fn stop_timer_sounds<W: TimersEnv>(world: &mut W) { todo!() }
/// F9, F10.
pub fn set_timer_paused<W: TimerState>(world: &mut W, slot: TimerSlot, paused: u8) { todo!() }
pub fn hold_timer<W: TimerState>(world: &mut W, slot: TimerSlot) { todo!() }
/// F11. The count up by one, or down by one unless 0.
pub fn enable_timer<W: TimerState>(world: &mut W, slot: TimerSlot, enable: bool) { todo!() }
/// F12. Time, previous and maximum time; the three displays; no hook; no gated sounds.
pub fn start_timer<W: TimerState>(world: &mut W, slot: TimerSlot, time: f32, display: i16) { todo!() }
/// F13, F14.
pub fn set_timer_expiry<W: TimerState>(world: &mut W, slot: TimerSlot, expiry: Option<TimerExpiryCall>) { todo!() }
pub fn timer_expiry<W: TimerState>(world: &W, slot: TimerSlot) -> Option<TimerExpiry> { todo!() }
/// F15. Time and previous time (the maximum raised to it), then F4.
pub fn set_timer_time<W: TimersEnv>(world: &mut W, slot: TimerSlot, time: f32, skip_hud: bool) { todo!() }
/// F16. Both displays (the maximum raised to it), then F3.
pub fn set_timer_display<W: TimersEnv>(world: &mut W, slot: TimerSlot, display: i16) { todo!() }
/// F17.
pub fn set_timer_sounds_when_gated<W: TimerState>(world: &mut W, slot: TimerSlot, on: u8) { todo!() }
/// F18 to F21.
pub fn timer_time<W: TimerState>(world: &W, slot: TimerSlot) -> f32 { todo!() }
pub fn timer_display<W: TimerState>(world: &W, slot: TimerSlot) -> i16 { todo!() }
pub fn timer_running<W: TimerState>(world: &W, slot: TimerSlot) -> bool { todo!() }
pub fn timer_expired<W: TimerState>(world: &W, slot: TimerSlot) -> bool { todo!() }
/// F22. Enabled and the time went from at least `threshold` to below it this step.
pub fn crossed_time(timer: &Timer, threshold: f32) -> bool { todo!() }
/// F23.
pub fn timer_crossed_time<W: TimerState>(world: &W, slot: TimerSlot, threshold: f32) -> bool { todo!() }
/// F24. Enabled and the display went from above `value` to `value` or below.
pub fn timer_crossed_display<W: TimerState>(world: &W, slot: TimerSlot, value: i16) -> bool { todo!() }
/// F25. Shown (F2) if asked and allowed; otherwise the counter hidden.
pub fn show_timer<W: TimersEnv>(world: &mut W, slot: TimerSlot, show: bool) { todo!() }
/// F26. The tick between 1 and 5 seconds (pitch rising with the time),
/// the alarm between 0 and 1, both only for a running timer that is
/// allowed or sounds when gated.
pub fn update_timer_sounds<W: TimersEnv>(world: &mut W, slot: TimerSlot, allowed: bool) { todo!() }
/// F27.
fn gate_conditions<W: TimersEnv>(world: &mut W) -> GateConditions { todo!() }
```

## 6. The cut

File `subsystems/timers.rs`. The rest of `1EA78C0.c` (the prop triggers,
`world::triggers`; the air meter, 4c) calls these functions.

## 7. Idioms

- The four gate conditions are asked once per update and once per
  `show_timer`; F6 takes them as a value (the original passes four
  `int`s).
- The two sound bytes lie behind the nine slots in the same symbol.
- `func_800CE628` copies the hook and its argument to locals and clears
  both before the call.

## 8. Names (ids N)

| Id | Field | Name | Owner |
|---|---|---|---|
| N1 | timer +0x04, +0x08 | `previous_time`, `previous_display` | this unit |
| N2 | timer +0x0C, +0x10 | `max_time`, `max_display` | this unit |
| N3 | timer +0x15, +0x16 | `sounds_when_gated`, `sounds_active` | this unit |
| N4 | `D_8011AA30` | `TimerConfig` (`hud_item`, `has_sounds`, `gates`) | this unit |
| N5 | +0x120, +0x121 | `alarm_sound`, `tick_sound_on` | this unit |

## 9. For the specification and the adapter

- Thresholds: C5 (`time < 0` after the subtraction: expiry; exactly 0
  does not expire); F21 (`time == 0`); F22 (`threshold <= previous` and
  `time < threshold`); F24 (`value < previous_display` and `value >=
  display`); F26 (`1 < time < 5` tick, `0 < time < 1` alarm; 1 and 5
  neither); F15, F16 (the maxima raised only when exceeded).
- The adapter loads `config` from `D_8011AA30` (ROM) and passes the
  alarm preset's address; it does not compare the expiry argument
  while the hook is null.
- G16: a unit test with slot 9.

## 10. Considered and rejected

- `Vec<Timer>`: the count is fixed (nine).
- A `fn` hook compared by address (Q-4b2-29 (a)): rejected by P3-21 (§E
  Q-5a1-9 (b)); the id of T5.
- One state for `paused` and `held`: they are separate bytes with
  separate setters and lifetimes.

## 11. Open questions

- **Q-4b2-29 (against Q-5a1-9 and the interface's `on_expiry`).**
  `timer_expiry` hands the stored hook to a kind that compares it with
  its own function (the waterfall grill). Comparing `fn` pointers in
  Rust is not reliable (one function can have two addresses, two can
  share one). Options: (a) keep the interface's `fn` hook and compare
  with `std::ptr::fn_addr_eq`; (b) a `TimerExpiry` id the content maps
  to its function (5a-1's recommendation). Recommended (b) for the
  identity, with the call through the content's registry; the interface
  owner decides.
  **Settled (2026-11-18, P3-21):** covered by §E's answer to Q-5a1-9 (b):
  the `TimerExpiry` id of T5, mapped by `bt_game` to its function
  (`TimerExpiryWorld::run_timer_expiry`); `Timer` and `Timers` lose their
  `W`; 4c-2's air timer uses it (`air_ran_out`). The adapter maps the
  hook's address to the id (the table of the expiry functions).
- **Q-4b2-30 (names, demand on 4b-4).** `func_800D284C` is used here to
  hide the counter (Q-4b4-8's `hide_counter`); this plan calls it so.
  **Answered (2026-11-18, P2-28):** (a): the interface renames
  `counter_shown` to `hide_counter`; this plan calls it so.

**Demands applied (2026-11-18, P4-05: Q-4dT3-9).** `TimerSlot::GOLIATH`
(2) is added to the interface's `TimerSlot` (4d T3's Golden Goliath);
`TimerWorld` gets by R-up `enable_timer`, `start_timer`,
`timer_display`, `timer_running`, `timer_expired` (F11, F12, F19 to
F21 with the world as `self`).

## 12. Checks

- [x] The C of all 26 functions read in full (two K&R definitions
      outside the function list's extraction); each appears once in §5.
- [x] Contract complete; stop points and wraps named (G16, G17).
- [x] Thresholds with specials.
- [x] Pointers into tables: the ROM config (T3), the preset (T4).
- [x] Closed sets: `TimerGates`, `TimerSlot`.
- [x] `&mut` outputs: none besides the state.
- [x] No duplicate type (`TimerSlot` the interface's).
- [x] One representation per concept.
- [x] No function over 80 lines.
- [x] Repeated blocks: F27.
- [x] No placeholder name.
- [x] No initialised data.
- [x] No body, formula or quoted C.
- [x] Ids, fixed/preferred, rejected forms.
- [x] Questions have options and a recommendation.
- [x] Declarations compile (scratch crate).
