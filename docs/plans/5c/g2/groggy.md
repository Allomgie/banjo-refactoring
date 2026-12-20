# Plan: `actors::npc::boggy_kids::groggy` (from `ch/boggy/fatboy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-2, unit 5 of 7. Group conventions: `alien_family.md` §0; the
family's shared items: `boggy_kids.md` §0.

## 1. Summary

Groggy (actor id 0x142), Boggy's fat son, lost in Witchyworld: he
wants food (item 0x3CA), eats it, then rides home with the player as a
taxi passenger (4c g6's taxi pack, slot 1) and reports to Mrs Boggy.
20 functions; four of them are `boggy_kids::common`'s copies.

## 2. Contract (ids C)

Data block 0 is `GroggyState` (T1): the home point and path (taken from
Mrs Boggy when he has eaten), the "eaten" bit, the item exchange, a
sound timer. Local word 3 is the walking speed. `partner` is Mrs
Boggy's marker. The taxi pack calls use slot 1.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chboggyfatboy_entrypoint_0` | – | – | the passenger handlers: pick C14, place C13 (4c g6 `PassengerHandlers`) | – | the table's two words | – |
| C2 | `chboggyfatboy_entrypoint_1` | – | – | the descriptor (no first update; the spawn hook `func_80107C2C`) | – | registry row | – |
| C3 | `80800018` (exists?) | local speed | `is_chosen_spot` false → delete, → false; speed 270; → not flag 0x8E | – | – | – | – |
| C4 | `80800078` | block exchange | `item_exchange_set(block exchange, 0x3CA, 400, 1)` | – | – | – | – |
| C5 | `808000AC` (update) | state, block, behaviour bit 30, latch, target yaw | deflect := true; expression → `update_expression(None)`. **1** flag 0xBA: flag 0xBB → bit 30 := true; else `can_give(0x3CA)` and not `player_within(position, 800)` → bit 30 := false; `approach_by_form(rules, texts, 4)`. **5** `step_to_home_point`. **6** `step_home`. **9** deflect := false. **10** target yaw := `yaw_towards(partner's position)`; `turn_yaw(0.2, 30, 180)`; deflect := false; `fly(1)` → set 0x8E, state 12. **11** `drop(1)` and `restore(1)` → `start_fade_in(1)`, state 13; deflect := `landed(1)`. **12** face the partner as 10; not latch and `send_message(partner's actor, ARRIVED, actor id)` > 0 → latch. **13** `fade_in(1)` → state 1, `set_collidable(true)`. **14** C16; stopped → C10, state 5, reset true. **15** `item_exchange_step` → dialog := `has_transformation_in(main, 0x200)` ? 0x1111 : 0x1095; set 0xBB; `say(dialog, 0xE, position, 0x3B)`; state 4. Tail: eaten and `count_down_repeating(sound timer, 1.4)` → `play_one_shot`; C17; `store_position(1)`; deflect → `deflect_projectiles(position, 100, 0, 70, 10)` | the partner read without a check in 10, 12 (panic "Groggy: no Mrs Boggy") | states listed | – | – |
| C6 | `8080052C` (alternative update) | – | `follow_path` [D: called without the actor]; `play_footsteps(0)`; `deflect_cylinder(100, 50, 10)` [D bits]; `at_path_end` → count ≠ 3 → `send_to_actor_id(MRS_BOGGY, DISMISS, 0)`; delete | K&R; a dead test of the actor [D] | – | – | – |
| C7 | `808005AC` (message) | behaviour bit 30 | `TOUCHED` → C12. `TAXI_EVENT` → C15. `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)`. `RESOURCES_ACQUIRED` → C18. `ACTIVATED` → C11, bit 30 := flag 0xBA. `DIALOG_ENDED` → C8. `RESOLVE_DIALOG` low half 1: flag 0xBA → C20 ? 0x1093 : 0x1092; else form 0x200 ? 0x110F : 0x1091; 2: flag 0xBB → 0x1096; else C20 ? 0x1093 : 0x1092; others → 1. `ITEM_RECEIVED` → `play_one_shot`, `play_delayed_sound` (as the boy). `DIALOG_CHOICE` → 3 − count. `RESOURCES_RELEASED` → C19. Others 0; handled 1 | K&R | – | – | – |
| C8 | `80800808` (dialog ended) | state | 0x1093 → `say(0x108B, 0x4E, position, 0x3D)`. 0x1095, 0x1111 → state 1. 0x108B → answer > 0: state 0xF, `item_exchange_start`; else `say(0x1094, 0xE, …, 0x3D)`. Else `role_of_dialog(texts, 4)` = 1 → set 0xBA; C20 → `say(0x1093, …)`; else `set_dialog_camera_shot(100, 0)`, 4b g4 F103, state 1; else state 1 | – | – | – | – |
| C9 | `80800978` (on remove) | – | C19 | – | – | – | – |
| C10 | `80800998` (take Mrs Boggy's path) | block | the partner's actor; (path, point) := `mrs_boggy::home_path(world, partner)` (P2-21); block path := path (as `i16`); block home := `float_to_short(point)` | the cross-kind read of her local block goes through her module's `pub fn home_path` (Q-5c2-9) | – | – | – |
| C11 | `808009E0` (activation) | block, scale, partner | C3 false → delete, return. `claim(1, passenger: GROGGY_PASSENGER, events 7)` → C4, `set_scale(1)`; else presentation bit 5 → delete, return; else C4, `set_scale(1)`. partner := `first_of_id(MRS_BOGGY)`'s marker or none. `can_give(0x3CA)` and not 0xBB → clear 0xBA. `reset_lighting_options(0x10002000, None)` | presentation bit 5: stage F keeps its value, the neutral view is named in 4a's plan check (P1-18; Q-5c2-4, Q-5b1-5) | claimed or not | – | – |
| C12 | `80800AF0` (touched) | state | flag 0xBB and `can_pick_up(1)` → state 9 | `s32` without `return` | – | – | – |
| C13 | `80800B38` (passenger: place) | – | flag 0x8E clear → `defer(spawn_passenger, [slot, the three words of the point, a, b])` | K&R words | – | the taxi's call shape (4c g6) | – |
| C14 | `80800BA0` (passenger: pick) | – | (`PassengerHandlers::pick` takes `out: &mut Vec3`, P2-28) Mrs Boggy found and `territory_group_at(where) + 1` = her `territory_group()` → out := her position + xz(her yaw − 45, 180), → 2; else 4b g4's text call (0x1097, mode 1), → 1 | – | – | – | – |
| C15 | `80800C5C` (taxi event) | state, latch | `set_scale(1)`; `TaxiPack::state(argument)` (4c g6 F1, P4-02): 1 → state 1, `set_collidable(true)`; 3 → `start_drop(argument, 11)`; 4 → point := Mrs Boggy's position + xz(yaw − 45, 180), `set_collidable(false)`, `start_flight(argument, point, 10)`; 6 → `first_of_id(MRS_BOGGY)` (unused), state 12, `set_collidable(false)`, latch := true | Mrs Boggy unchecked in 4 (panic) | events 1, 3, 4, 6; others nothing | – | – |
| C16 | `80800D84` (eating) | block eaten bit | `has_passed(0.8)` → eaten := true; `play_one_shot_at_any(rows, times)` **or** `play_one_shot_at(row, 0.64)` (short-circuit) → `emit_particles(position + 120 up, that − 30, 1, 8, ROM)` | – | – | – | – |
| C17 | `80800E80` → `common::play_walk_sounds(GROGGY rows)` | – | as `boggy_kids.md` C28 | – | – | – | – |
| C18 | `80800F40` → `common::acquire_expression(0x3D)` | – | as `boggy_kids.md` C11 | – | – | – | – |
| C19 | `80800FAC` → `common::release_expression` | – | as C12 there | – | – | – | – |
| C20 | `80800FE0` → `common::can_give` | – | as C21 there | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C17 (one draw).

## 3. State

None in `Content`.

## 4. Types

```rust
/// T1. Data block 0 (R-block).
pub struct GroggyState {
    pub home: ShortVec3,           // +0x00
    pub path: i16,                 // +0x06
    pub eaten: bool,               // +0x08 bit 7 (read as the word's top bit [D])
    pub unread_09: [u8; 3],
    pub exchange: ItemExchange,    // +0x0C (4a g3)
    pub sound_timer: f32,          // +0x20
}
pub mod groggy_states { /* WAITING 1, TO_HOME_POINT 5, WALK_HOME 6, ON_PATH 7, PICKED_UP 9, FLYING 10,
    DROPPING 11, ARRIVED 12, FADING_IN 13, EATING 14, GIVEN 15 */ }
pub fn groggy_passenger_handlers<W: GroggyWorld>() -> PassengerHandlers<W>;   // C1 (4c g6)
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chboggyfatboy_entrypoint_0` | `groggy_passenger_handlers` | ported | C1 | fixed |
| F2 | `chboggyfatboy_entrypoint_1` | `groggy_info` (with `groggy_entry`) | ported | C2 | fixed |
| F3 | `80800018` | `may_exist -> bool` | ported | C3 | preferred |
| F4 | `80800078` | `init_exchange` | ported | C4 | preferred |
| F5 | `808000AC` | `update` | ported | C5 | fixed |
| F6 | `8080052C` | `alternative_update` | ported | C6 | fixed |
| F7 | `808005AC` | `on_message` | ported | C7 | fixed |
| F8 | `80800808` | `dialog_ended` | ported | C8 | fixed |
| F9 | `80800978` | `on_remove` | ported | C9 | fixed |
| F10 | `80800998` | `take_mrs_boggys_path` | ported | C10 | preferred |
| F11 | `808009E0` | `activate` | ported | C11 | fixed |
| F12 | `80800AF0` | `touched` | ported | C12 | preferred |
| F13 | `80800B38` | `place_passenger` | ported | C13 | fixed |
| F14 | `80800BA0` | `pick_passenger_point` | ported | C14 | fixed |
| F15 | `80800C5C` | `taxi_event` | ported | C15 | fixed |
| F16 | `80800D84` | `eat` | ported | C16 | preferred |
| F17 | `80800E80` | `play_walk_sounds` → common | merged | C17 | fixed |
| F18 | `80800F40` | `acquire_expression` → common (0x3D) | merged | C18 | fixed |
| F19 | `80800FAC` | `release_expression` → common | merged | C19 | fixed |
| F20 | `80800FE0` | `can_give` → common | merged | C20 | fixed |

20 originals, 20 items. Bundle `GroggyWorld` = the boy's bundle plus
`TaxiWorld` (4c g6) and `PlayerWorld` (forms).

## 6. The cut

One file `boggy_kids/groggy.rs`.

## 7. Idioms

- C5's `deflect` flag as a local `bool`; state 11 assigns `landed(1)`.
- C13: the taxi's place hook defers 4c g6's `spawn_passenger` through
  `defer` with the hook's words in the original order (5c-5's `defer`
  form).

## 8. Names

N1 `GROGGY` (0x142), `MRS_BOGGY` (0x13F) from `boggy_kids::ids`. N2 flags
0xBA (`GROGGY_FOUND`), 0xBB (`GROGGY_FED`), 0x8E (`GROGGY_HOME`). N3 the
taxi slot `GROGGY_SLOT` (1), events mask 7. N4 dialogs by meaning
(`ASK_FOOD` 0x1091, …). N5 C5's `ARRIVED` (0x31) is
`boggy_kids::messages::ARRIVED` (P1-01); C6's `DISMISS` is the global
(W4, P1-03 0x4F).

## 9. For the specification and the adapter

- C1: the handler table's words are function addresses; the adapter
  maps them to `PassengerHandlers` (4c g6's convention).
- C10: Mrs Boggy's local block read by Groggy through
  `mrs_boggy::home_path`; the adapter reads her block through the partner.

## 10. Considered and rejected

- Planning Groggy inside `boggy_kids.md`: the taxi pack and the eating
  make him half the size of the other two together; one file of his
  own, the shared items in `common`.

## 11. Open questions

- **Q-5c2-9** (R-local, 5-0 §5): C10 reads another kind's local block
  (Mrs Boggy's path and point) through the partner. (a) Mrs Boggy's
  module exposes a `pub fn home_path(world, actor) -> (i16, Vec3)`
  reading her `MrsBoggyLocal` (recommended: the owner reads her own
  block); (b) a typed read of `MrsBoggyLocal` from Groggy's module.
  Assumed (a).
  **Answered (2026-12-12, P2-21):** (a): `pub fn home_path(world, actor)
  -> (i16, Vec3)` in Mrs Boggy's module reads her `MrsBoggyLocal`; Groggy
  calls it (C10).

## 12. Checks

- [x] 20 functions, 20 items
- [x] no stop points; no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/boggy_kids.rs`, module `groggy`; `mrs_boggy::home_path` for Q-5c2-9); `cargo check` passes
