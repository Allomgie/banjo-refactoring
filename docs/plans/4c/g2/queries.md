# Plan: `actors::player::lifecycle::queries`, what others ask of a player (from `core2/1ECD170.c`, 13 functions `func_800F38A8` to `func_800F424C`; decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).

## 1. Summary

The questions the rest of the game asks about a player: may it talk now
(and on the button), where is one of its points (a hit sphere, an anchor,
the position, the next position), how is it turned, how does it move (the
movement class 0 to 0x10, the medium class 0 to 2), is it in play, and may
the actors notice it.

Shape: free functions over the world for the queries that ask other
blocks or groups; `Player<W>` methods for the four that read the header or
one block. The interface's `LifecycleWorld` methods (F7) are these items.

## 2. Contract (ids C…)

No stop point except C5's index (a read beside 4c-4's array panics there,
not here) and the empty slot of `player()`. No wrap except C5's int→float
conversion (`as f32`, named). No random draw.

| Id | Original, callers | Reads / writes | Calls (in order) | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_800F38A8` (C2, C3) | – | the medium class (bit 4: 2; bit 2: 1), then the movement class (bit 1: 0xA); each asked only if its bit is set, in this order, stopping at the first match | the bits as the caller passes them | each bit alone; all three; none |
| C2 | `func_800F3930` (api ×1; C3) | – | C1 first (always), then in order: party `talk_allowed` (`func_800F9184`), api `func_800F6774`, api `func_800F6CC8`, 4c-6's attack (`func_8008EF3C(player, 0)` = 0x13), `is_stable`, `has_transformation_in(0x12000)`, `has_transformation_in(allowed)`, `PlayerFlags::get(NO_TALK)`, `state_has(current, 0x20)`, `in_special_sequence`; false at the first refusal | the transformation mask as it comes (T3) | each refusal once; not stable with and without a class match |
| C3 | `func_800F3A78` (api ×1) | – | C2 with the classes (the original passes them through a2, K&R: **D**), then the trait 0x8000 (`func_8009E674`), C1, `Stick::distance`, api `func_800F5FA8`, `in_special_sequence` | the stick's distance compared with 0.0 | distance 0, -0.0 and above |
| C4 | `func_800F3B3C`, `func_800F3B90` (api ×2) | – | 4c-4's sphere (`func_8009E154(player, index, &vector)`), then 4c-4's array (`func_8008E9B8`) | the radius is an integer of the array converted to `f32` (`as f32`); `3B90` is index 0 and hands `3B3C`'s result through (**D**: `void`; the assembly leaves f0) | index 0 to 2 (the callers); the radius 0, negative, large |
| C5 | `func_800F3BB0` (api ×3) | the position | `Position::get` (K&R: both arguments pass through) | – | – |
| C6 | `func_800F3BD0` (api ×1; `bs/kaz/wingwhack` with 7, 9) | – | by the anchor: 4c-5's points (1, 2, 3, 4, 6, 7, 9), 4c-4's `func_8009C188` (8), the position plus a head height by the transformation (5; for Banjo-Kazooie under water or when api `func_800F6720` holds, the lower one), the position (0 and every other id) | the heights are code literals | every anchor 0 to 9, one above; anchor 5 for every transformation id 0 to 0x13 |
| C7 | `func_800F3E84` (api; `ba/egg/setup` ×2) | – | pitch (`func_8009BFCC`), yaw, roll, in this order | – | – |
| C8 | `func_800F3ED0` (api; 4b camera; 4c-2 vitals, K&R) | – | the state, then in order: flag 0x1B (0xD), flag 0x17 (4), the state's class 9, 0x12, 0x13, 8, 0xA (0xA, 0xC, 0xE, 9, 5), flag 9 (1), the trait 0x80 with the shoes' mode 3, 4, 5 (6, 0x10, 0xF), the state switch (1, 3, 6 or 8 by the state timer 3, 2), else 4c-6's attack ≠ 0 (0xB) or 0 | the class asked once per test, as the original (five calls of `func_8009CBDC`) | each branch once; the shoes' modes 0 to 5 under the trait |
| C9 | `func_800F40EC` (api; 4b camera, K&R; 4c-2) | – | the state (K&R: the player passes through); the submarine (0xC): the water test and the depth below 50 → 0; the traits 1 or 0x40000 → 1; state 5 → the jump's answer (`_bsjump_entrypoint_16`, 4d); the trait 2 → 2; else 0 | the depth compared with 50.0 | depth 50 exactly, either side; the submarine out of water |
| C10 | `func_800F4200` (api ×2; `1E78BF0`) | – | the position, the displacement, the sum (`func_800EE780`) | **D**: `int` without `return`; no caller reads the word | – |
| C11 | `func_800F4244` (api) | `active` | – | the word as it is | – |
| C12 | `func_800F424C` (api; `bainput` ×2) | `active` | in order: `active` 0 → false; the traits 4 and 0x2000; `is_locked`; 4c-4's `func_8008E974`; `input_frozen`; then for a player that is not controlled: the main player (not `NONE`) as the clockwork Kazooie (0x11) and locked → false | – | each refusal; the main player `NONE` |

Exceptions: O6 for C4 (the vector and the radius returned as a pair), C5,
C6, C7, C10 (the output vectors returned). O7: none.

## 3. State (ids T…)

None of its own: the queries read the header (`active`) and the blocks of
other units and groups.

## 4. Types (ids T…)

- **T1 [preferred]** `TalkClasses(u32)` with `FLYING` 1, `AIR` 2,
  `UNDERWATER` 4 [O3: bits of one argument]. The interface's
  `LifecycleWorld::can_talk(.., classes: u32)` keeps `u32` at the door
  (REVIEW_CRITERIA §5: the entry point); the free function takes the type.
- **T16, T17 [fixed]** `MovementClass`, `MediumClass`, `AnchorId`: the
  interface's newtypes; the constants of `types.rs` are this plan's (§8).
- **T2 [preferred]** `QueryBounds`: the bounds trait.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_800F38A8` | `in_talk_class(world, player, classes)` (private) | ported | C1 | fixed |
| F2 | `func_800F3930` | `can_talk(world, player, transformations, classes) -> bool` | ported | C2 | fixed |
| F3 | `func_800F3A78` | `can_talk_on_button(world, player, transformations, classes) -> bool` | ported | C3 | fixed |
| F4 | `func_800F3B3C`, `func_800F3B90` | `hit_sphere(world, player, index) -> (Vec3, f32)` | merged (`3B90` is index 0) | C4 | fixed |
| F5 | `func_800F3BB0` | `Player::position() -> Vec3` | merged with `Position::get` (interface §5.4.1) | C5 | fixed |
| F6 | `func_800F3BD0` | `anchor_position(world, player, anchor) -> Vec3` | ported | C6 | fixed |
| F7 | `func_800F3E84` | `Player::rotation() -> Vec3` | ported | C7 | fixed |
| F8 | `func_800F3ED0` | `movement_class(world, player) -> MovementClass` | ported | C8 | fixed |
| F9 | `func_800F40EC` | `medium_class(world, player) -> MediumClass` | ported | C9 | fixed |
| F10 | `func_800F4200` | `Player::next_position() -> Vec3` | ported | C10 | fixed |
| F11 | `func_800F4244` | `Player::active() -> i32` | ported | C11 | fixed |
| F12 | `func_800F424C` | `is_noticeable(world, player) -> bool` | ported | C12 | fixed |

Signatures: `queries.rs`. `LifecycleWorld::{can_talk, can_talk_on_button,
hit_sphere, anchor_position, movement_class, medium_class, is_noticeable}`
are these items (interface F7).

## 6. The cut

One file, `lifecycle/queries.rs`. F6 (82 lines) is one switch with a
nested one; its helper is `head_height(world, player) -> f32` (preferred;
the anchor 5's inner switch).

## 7. Idioms

- C8 asks the state's class up to five times; the stub log has each call.
  Do not hoist it into one local.
- C2 calls C1 before every test, also when the first test refuses.

## 8. Names (ids N…)

- **N1** `MovementClass`: `NONE` 0, `FLAG_9` 1 (P: the flag's meaning is
  4c-3's), `FIRST_PERSON` 4, `CLIMBING` 5, `SHOES_3` 6, `WADING_BOOTS` 9,
  `FLYING` 0xA, `ATTACKING` 0xB, `SACK_PACK` 0xC, `TRANSFORMING` 0xD,
  `SHACK_PACK` 0xE, `SHOES_5` 0xF, `SHOES_4` 0x10 (the shoes' modes are
  group 6's; 2, 3 and 8 come from state lists and stay unnamed until 4d
  names the states) (P).
- **N2** `MediumClass`: `GROUND`, `AIR`, `UNDERWATER`.
- **N3** `AnchorId::HEAD` (5); the others wait for 4c-5's names of its
  points (Q-4c2-12).
- **N4** `TalkClasses`.

## 9. For the specification and the adapter

- C2: every refusal reached once, each with the others passing.
- C6: every anchor; anchor 5 for each transformation; Banjo-Kazooie with
  the medium 2 and with api `func_800F6720` true.
- C8: every branch; the state switch's lists (each state id once).
- C9: depth 50.0 and one ulp either side.
- C12: the main player `NONE` (-1) and the clockwork Kazooie locked.
- Adapter: nothing derived.

## 10. Considered and rejected

- One `movement_class` table instead of the test chain: the order of the
  tests and their stub calls are observable.
- `hit_sphere` writing through `&mut Vec3`: O6.

## 11. Open questions (ids Q…)

- Q-4c2-12 (names, P).
- Demand on 4c-1: `api_by_slot.md` §5.1 lists `5794→hit_sphere` and
  `57F0→first_hit_sphere` under 4c-4; `hit_sphere` is this unit's
  `LifecycleWorld` item (interface F7). The alias goes here.

## 12. Checks

- [x] C read in full; the 13 functions appear once (12 rows; F4 merges two).
- [x] Stop points, wraps filled.
- [x] Specials in §9.
- [x] O3/O6 cited.
- [x] No duplicate type (grep `workers/p4c/g{1,3,4,6}`).
- [x] Declarations compile.
- [ ] Not checked: 4c-5's names of the anchor points.
