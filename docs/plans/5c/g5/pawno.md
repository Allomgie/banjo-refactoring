# Plan: `actors::npc::pawno` with `pawno::{shop_item, prop}` (from `ch/pawnbroker.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; the group's shared sections are §0 of `jolly_roger.md`
(conventions §0.2, flag views §0.3, messages §0.4, the helper
`dialog_shot` §0.5, demand §0.6).

## 1. Summary

Pawno's shop in JRL: **Pawno** (the TU's first kind) sells a jiggy for
20 doubloons and then a Cheato page for 5; his **shop item** (second
kind) stands on the counter over the real collectible until it is sold;
his **prop** (third kind) plays one animation with sounds when a sale
ends. 23 functions; four of them are entries of the group's
`dialog_shot` helper (§0.5, checked here against the C).

## 2. Contract (ids C)

Pawno's local block: the counter point (+0x18, `Vec3`) and the shot
phase (word 4, +0x28). Data block 0 is `ItemExchange` (4a g3), data
block 1 the expression. `kind_latch` (lifecycle bit 20) is "the sale is
the jiggy" (§0.3). `partner` (+0x3C) is the prop for Pawno and the
collectible for the shop item. The jiggy is `CollectibleRef(0x27, 1)`
and the page `CollectibleRef(10, 4)` (code literals; category 1 the
jiggies, 4 the Cheato pages, by 5a-5's categories). `D0B68` and `D0A9C`
are called by 5a-5's names `collected_state` and `is_spawned`; this TU
reads them as **collected** (`D0B68`) and **spawned** (`D0A9C`), as
decided (P1-24). No row has a stop
point, a wrap or a random draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chpawnbroker_entrypoint_0`, `chpawnbroker_entrypoint_1`, `chpawnbroker_entrypoint_2` | – | – | the descriptors: Pawno (update F2, alternative update `follow_path`, standard draw, on-remove F4, first update F3, spawn hook, message F5); the shop item (F17, `follow_path`, standard draw, first update F18, spawn hook, message F19); the prop (F21, `follow_path`, standard draw, first update F22, spawn hook, no message hook) | – | the registry's rows | – |
| C2 | `func_80800024_chpawnbroker` (Pawno's update) | state, block 1 | `add_items(DOUBLOONS, 0)` (the show form, P2-01); `keep_out_of_cylinder(counter_point, 60, 0, 60, 2)`; `keep_out_of_cylinder(position, 250, 0, 100, 10)` (4d L9 F2); `update_expression(None)`; animation ≠ 0x115 or not `timer_within(0.55, 0.99)` → `set_look_pause(1)`. By state: 2: C7, then F9(first offer, flag 0x6A5) → F13(shot 3, variant 0); 6: C7, F9(second offer, 0x6A6) → F13(3, 0); 5 and 8: C7, F9(waiting, flag 0) → F13(5, 1); 4: C6; stopped → `play_animation(5)`, `send_to_actor_id(SHOP_ITEM, SOLD, 0)`, set flag 0xB4; 7: the same with 8 and flag 0xB5; 3: C7, `model_centre`, `ItemExchange::update(actor, centre)` → `start_dialog(marker, 0xFE8, 14, position, 0x53)`, `play_animation(1)`; others: C7 | flag 0 means "no first flag" (4a g3 T3) | states 2..8, others | – | – |
| C3 | `func_80800320_chpawnbroker` (Pawno's first update) | counter point, state, block 0 | counter := the position of prop 0x154 near the actor (`first_prop_with_id_near_actor`, `short_to_float`). Jiggy and page collected → 8; jiggy collected: near := the nearest player is found and closer than 250 to the counter (`nearest_to`, `distance`); flag 0xB5 → page not spawned → `spawn_collectible(page, counter, 3, None)`; 8; else not near → the same spawn, 6; else 5; else flag 0xB4 → 5; else 2. State not 5 or 8 → `defer_message(actor, SHOP_ITEM)`. `ItemExchange::init(DOUBLOON_MODEL, -1, 3)`, `set_count(0xB4 ? 5 : 20)`; `start_animation(state)`; `set_collision_scale(0.8)` | no prop 0x154: the original reads through null [port: panic] | the flag and collectible combinations; player found or not | – | – |
| C4 | `func_80800514_chpawnbroker` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C5 | `func_80800534_chpawnbroker` (message hook) | – | `DIALOG_ENDED` → F10(high half, low half, both `i16`); `AFTER_LOOP` → F8(argument); `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`; `DIALOG_FRAME_SHOT` → F11(low half, high half **unsigned**), its reply; `SHOT_END` → F12, reply 4; `ACTIVATED` → `acquire_expression(1, model 0x53)`, look limits (70, 30), range 1000, `defer_message(actor, PROP)`. Handled: 1; others: 0 | – | messages handled and not | – | – |
| C6 | `func_80800664_chpawnbroker` | – | `play_one_shot_at(position, handing sound, 0.52)` | K&R with the actor as a word; declared `int` without a return [D] | – | – | the result |
| C7 | `func_80800694_chpawnbroker` | – | `play_one_shot_at_any(position, idle sound, times)`; `play_one_shot_at(position, idle sound b, 0.0)`; the same with idle sound c | – | – | – | the results |
| C8 | `func_808006FC_chpawnbroker` (after loop) | partner | 0x136: `spawn_at_point(0x136, counter, 10)`; `SHOP_ITEM`: `spawn_at_point(SHOP_ITEM, counter, 0)`; `PROP`: `spawn_at_actor(PROP, actor)`, then the new actor's scale := Pawno's, `copy_lighting_options(new, actor)`, partner := the new actor's marker | **stop points**: the spawns convert the position (4a g2 C4, C5); the reads and the store after them stay after them [O9]. No new actor: the original reads through null [port: panic]. 0x136 has no sender in this TU [kept] | the three ids, others (nothing) | – | – |
| C9 | `func_808007BC_chpawnbroker` (approach) | `Content` rules' `first_flag` (state) | first_flag := the argument; `approach_by_form(position, rules, texts)`; none → false; `role_of_dialog(dialog, texts)` ≠ `OTHER_FORM` → true, else false | the flag stored as `u16` | dialog none, each role | the rules record is state | – |
| C10 | `func_8080083C_chpawnbroker` (dialog ended) | latch, block 0, state | 0xFE4, 0xFE6, 0x105B → `start_dialog(marker, 0xFEA, 0x4E, position, 0x53)`. 0xFEA: flag 0xB4 → F15(5, answer), `start_dialog(…, it, 14, …)`, 0x1040 → latch false; else F15(20, answer), the same, 0x1040 → latch true. 0x1040: `ItemExchange::begin`, `play_animation(3)`. 0xFE8: `play_animation(latch ? 4 : 7)`, `play_animation(partner's actor, 2)`, F14(3, 0x30). Others: state := 0xB5 → 8; 0xB4 → (jiggy collected and page spawned → 6, else 5); else 2; F12; `play_animation(state)` | K&R; F12 gets a second argument it does not read [D] | the dialogs listed, others | – | – |
| C11 | `func_80800A50_chpawnbroker` | phase | F-S5 (§0.5) | – | phase 2 and not | – | – |
| C12 | `func_80800AA8_chpawnbroker` | phase | F-S1 | – | – | – | – |
| C13 | `func_80800AE4_chpawnbroker` | phase | F-S2 with Pawno's framing and position | the copy has no arm for phase 3 (§0.5¹) | phases 0..2 | phase 3 excluded | phase 3 (never stored) |
| C14 | `func_80800B88_chpawnbroker` | phase | F-S3 with `speaker: None` (P1-04) | as C13 | phases 0..2 | as C13 | as C13 |
| C15 | `func_80800C00_chpawnbroker` (price dialog) | – | answer > 0: `item_count(DOUBLOONS) ≥ price` → `has_transformation_in(main_player, 0x201)` → 0x1040, else 0x1225; fewer → 0xFE9; answer ≤ 0 → 0xFE7 | – | answers ≤ 0, > 0; counts below, at, above | – | – |
| C16 | `func_80800C70_chpawnbroker` (shop item's update) | state | state 1 → F18 (K&R without arguments: the actor is still the first argument; the port passes it); others: nothing | – | states 1, 2, others | – | – |
| C17 | `func_80800CB4_chpawnbroker` (shop item's first update) | position y, partner, state | y −= 40; jiggy not collected → the item := the actor of `collectible_marker(jiggy)`; else page not collected → the item := the nearest actor 0x136 to the position (`kit::find::nearest_to_point`); partner := the item's marker; `set_collidable(item, false)`; `play_animation(2)` | both collected: the original reads an uninitialised item [port: panic, outside the domain]; no actor found: the original reads through null [port: panic] | the two collectibles' states | both collected excluded | – |
| C18 | `func_80800D5C_chpawnbroker` (shop item's message hook) | – | `SOLD` → `create_from_script(position, position, scale, 40, sparkles)`, `play_one_shot(position, vanish sound)`, `set_collidable(partner's actor, true)`, `mark_for_deletion`, reply 1; others 0 | – | – | – | – |
| C19 | `func_80800DE8_chpawnbroker` (prop's update) | state | state 2 → C20; stopped → `play_animation(1)` | – | states 2, others | – | – |
| C20 | `func_80800E34_chpawnbroker` (prop's first update) | – | nothing | – | – | – | – |
| C21 | `func_80800E3C_chpawnbroker` | – | `play_one_shot_at_any(position, prop sound, times)`; `play_one_shot_at(position, prop sound b, 0.5)`; the same at 0.87 | – | – | – | the results |

Exceptions to O6/O7: none. O9: C8.

## 3. State (ids T)

- **T1 `PawnoContent`** (`Content::npc.pawno`): `rules: ApproachRules` —
  the approach rules record (`D_808010A8`) whose `first_flag` C9 writes
  before each use; initial value from the ROM by the loader.
- Tables (`PawnoData`, read-only): the three text tables (`[FormDialog;
  7]`, `[FormDialog; 7]`, `[FormDialog; 4]`), the framing (`[f32; 4]`),
  the counter's deflection point (`Vec3`), Pawno's four sound rows and
  the times row, the shop item's sparkle script and vanish sound, the
  prop's two sound rows and its times row.

## 4. Types (ids T)

```rust
/// T2. Pawno's local block (R-local).
pub struct PawnoLocal { pub counter: Vec3, pub unread_24: u32, pub shot: ShotPhase }
impl KindState for PawnoLocal {}
pub const PAWNO_SHOT: ShotParams = ShotParams { owner: PodOwner(0x11) };
/// F9's tables.
pub enum PawnoTexts { FirstOffer, SecondOffer, Waiting }
pub mod states { // AnimationIndex
    // PAID 1, FIRST_OFFER 2, TAKING_DOUBLOONS 3, HANDING_JIGGY 4,
    // WAITING 5, SECOND_OFFER 6, HANDING_PAGE 7, SOLD_OUT 8
}
pub mod messages { pub const SOLD: Message = Message(0x05); } // the sender's module constant (P1-01, P1-03)
```

Catalogue: `PawnoContent`, `PawnoData`, `PawnoLocal`, `PawnoTexts`,
`PAWNO_SHOT`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chpawnbroker_entrypoint_0` | `pawno::pawno_info` (with `pawno_entry`) | ported | C1 | fixed |
| F2 | `80800024` | `pawno::update` | ported | C2 | fixed |
| F3 | `80800320` | `pawno::first_update` | ported | C3 | fixed |
| F4 | `80800514` | `pawno::release_expression_on_remove` | ported | C4 | fixed |
| F5 | `80800534` | `pawno::on_message` | ported | C5 | fixed |
| F6 | `80800664` | `pawno::play_handing_sound` | ported | C6 | preferred |
| F7 | `80800694` | `pawno::play_idle_sounds` | ported | C7 | preferred |
| F8 | `808006FC` | `pawno::after_loop(world, actor, actor_id: ActorId)` | ported | C8 | fixed |
| F9 | `808007BC` | `pawno::approach_with_first_flag(world, actor, texts: PawnoTexts, first_flag: GameFlag) -> bool` | ported | C9 | preferred |
| F10 | `8080083C` | `pawno::dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C10 | fixed |
| F11 | `80800A50` | `pawno::answer_dialog_shot` → F-S5 | merged (§0.5) | C11 | fixed |
| F12 | `80800AA8` | `pawno::end_shot` → F-S1 | merged | C12 | fixed |
| F13 | `80800AE4` | `pawno::frame_for_dialog` → F-S2 | merged (phase 3 unobservable) | C13 | fixed |
| F14 | `80800B88` | `pawno::start_node_shot` → F-S3 | merged (as F13) | C14 | fixed |
| F15 | `80800C00` | `pawno::price_dialog(world, price: i32, answer: i32) -> TextId` | ported | C15 | preferred |
| F16 | `chpawnbroker_entrypoint_1` | `pawno::shop_item::shop_item_info` | ported | C1 | fixed |
| F17 | `80800C70` | `shop_item::update` | ported | C16 | fixed |
| F18 | `80800CB4` | `shop_item::first_update` | ported | C17 | fixed |
| F19 | `80800D5C` | `shop_item::on_message` | ported | C18 | fixed |
| F20 | `chpawnbroker_entrypoint_2` | `pawno::prop::prop_info` | ported | C1 | fixed |
| F21 | `80800DE8` | `prop::update` | ported | C19 | fixed |
| F22 | `80800E34` | `prop::first_update` (empty) | ported | C20 | fixed |
| F23 | `80800E3C` | `prop::play_sounds` | ported | C21 | preferred |

23 originals, 23 entry points; F11 to F14 are thin wrappers carrying the
alias (read the phase, call the shared function, write the phase).
Bundle: `PawnoWorld` over `ActorWorld`, `ContentWorld`, `ProgressWorld`,
`PlayerWorld`, `CollectiblesWorld`, `SpatialWorld`, `ApproachWorld`,
`ExchangeWorld`, `ExpressionWorld`, `DialogWorld`, `DeflectWorld`,
`DialogShotServices`, `FrameworkWorld`, `RenderWorld`, `SoundWorld`.

## 6. The cut

`pawno.rs` (F1 to F15), `pawno/shop_item.rs` (F16 to F19),
`pawno/prop.rs` (F20 to F23): the mapping's three targets.

## 7. Idioms

- C2's arms 2, 6, 5 and 8 differ only in F9's arguments and F13's shot:
  one `match` arm per state as in the C (no table; four arms).
- C3's state choice as one `let state = if … else …` expression, the
  calls in the C's order (the player search before flag 0xB5).
- C10's latch: `set_kind_latch(world, actor, true)` (jiggy) or `false`
  (page), only when the price dialog is 0x1040.

## 8. Names (ids N)

N1 `DOUBLOONS` (item 0x4E), `DOUBLOON_MODEL` (0x4E4), `SHOP_ITEM`
(actor 0x353), `PROP` (0x354), `PAGE_ACTOR` (0x136), `COUNTER_PROP`
(prop 0x154), `TALK_ANIMATION` (0x115). N2 flags: `JIGGY_SOLD` (0xB4),
`PAGE_SOLD` (0xB5), `FIRST_OFFER_SEEN` (0x6A5), `SECOND_OFFER_SEEN`
(0x6A6). N3 `JIGGY` (`CollectibleRef(0x27, 1)`), `PAGE`
(`CollectibleRef(10, 4)`). N4 texts: `OFFER` 0xFEA, `PAYMENT_DONE`
0xFE8, `BUY` 0x1040, `WRONG_FORM` 0x1225, `TOO_FEW` 0xFE9, `DECLINED`
0xFE7.

## 9. For the specification and the adapter

- The rules record is a `[[state]]` block (written field `first_flag`,
  +0x00); the tables are `[[rom]]`.
- F13, F14: phase 3 is outside the domain (§0.5¹).
- F18: the case "both collected" is outside the domain (the original
  reads an uninitialised value).
- C5: `DIALOG_FRAME_SHOT` arguments with bit 31 set (the unsigned shift).
- F8: the spawn's conversion (O9) with positions outside the `i32`
  range.

## 10. Considered and rejected

- Merging F9 with jolly's `approach_with_animation` and bill's approach:
  the copies write different fields of the record (first flag,
  animation) and jolly's frames the camera; copies that differ stay
  apart (REVIEW_CRITERIA §5).
- Merging F22 into the framework's empty hook: the alias would go onto
  another unit's item; an empty function of the module is cheaper.
- `Option` results for F18's two failure cases: no caller can act on
  them; outside the domain, the port panics as 5-0 §3 says for reads
  through null.

## 11. Open questions

- Q-5c5-4 gains message 0x05 (`SOLD`, Pawno to his shop item).
  **Answered (2026-12-12, P1-01):** a module constant of the sender,
  `pawno::messages::SOLD` (the global 0x05 is 4d T1's
  `TARGET_DETONATE`; P1-03).
  **Answered (provisional, D-W5-81, 2026-12-22):** the module constant stays beside the
  catalogue's `TARGET_DETONATE` (meanings differ), its doc naming the shared
  id (PC-5c5-3).
- Q-5a5-1 (5a-5's): this TU's use of `D0B68` and `D0A9C` fits 5a-5's
  reading (collected and spawned); listed in the group report as
  support, no new question. **Answered (2026-12-12, P1-24):**
  `is_spawned` (`D0A9C`) and `collected_state` (`D0B68`), as this plan
  reads them.

## 12. Checks

- [x] every function has a row and an F id (23)
- [x] stop points: C8 (O9)
- [x] raw values named (the unsigned shift, the K&R calls, flag 0)
- [x] state named (the rules record)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/pawno.rs`); `cargo
      check` passed
