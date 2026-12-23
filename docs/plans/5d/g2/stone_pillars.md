# Plan: `bt_game_content::world::environments::mayahem_temple::stone_pillars` (from `ch/stonepillar.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-2 (2026-12-22):** tool 32 = plan 32, names in full; §2.1 gives main's items (the
> group's map is `power_huts.md` §0.4; where a row's word differs, they
> win); D9 is on main; no dependency beyond the 5a libraries' order; record `claude-workspace/wave5/coord/plancheck/PC_5d-2.md`.

Group 5d-2; shared sections in `power_huts.md` §0.

## 1. Summary

The Prison Compound's pillar puzzle. Five **switch pillars** (kind
0x12F, marker 0x1A0) are struck in order; five **jiggy pillars** (0x12E,
marker 0x19F) stand at sinking heights (200 units per index) and the
Jiggy (collectible 8, 1) hops from one to the next each time the due
switch pillar is struck. The index comes from the placed yaw (1..5).
The due index is the progress counter 0x9CD (3 bits). Striking pillar 0
starts a 45-second timer; striking the wrong pillar or the timer running
out fails the round, a node shot shows the reset and the Jiggy goes back
to pillar 0. Each struck pillar shakes and rumbles; a grinding loop
sound plays while it moves. Both kinds share most functions, telling
themselves apart by the marker id. 32 functions.

## 2. Contract (ids C)

Data block 0: T1 `PillarBlock` (own point +0x0, next point +0xC (its y
the hop's floor +0x10), home +0x18, shake time +0x24, index word +0x28,
index +0x2C (`i16`, −1 when the Jiggy is out), index byte +0x2E,
bounced +0x2F, hop yaw +0x30, hop speed +0x34, hop vy +0x38). Local
block T2 `PillarLocal` (home). The timer; the state; the loop sound
+0x5F; the marker's id (bits 31..22 of the marker word +0x24, D9).
"Jiggy out" below is 5-0's `collected_state(JIGGY)` (`func_800D0B68`;
P1-24, was `spawned_state`).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chstonepillar_entrypoint_0`, `chstonepillar_entrypoint_1` | – | – | – | – | descriptors: jiggy pillar (update C3, `follow_path`, draw C8, first update C10, spawn hook, message C6); switch pillar (C5, `follow_path`, standard draw, handlers `func_80108ED0`, C4, spawn hook, C7) | – | registry rows | – |
| C2 | (the block view) | – | `data_block(actor, 0)` | – | – | – | – | – | – |
| C3 | `func_80800018_chstonepillar` (jiggy pillar: update) | state; block; flags | before := state; C26; index 4 or Jiggy out → cutscene 0xB runs and before `HOPPING` → C16(false). Else `FAILED` or C28 → C32(`SHAKING`); `IDLE`: `FAILED` and index 0 → C29, C17, shake 0.5, clear `FAILED`, `RESET_SHOT_SEEN` clear → pod (own, node 0xC, cutscene 0xB runs ? 0x910 : 0x810), set `RESET_SHOT_SEEN`; else C9 → C30(`SHAKING`, 1, 1). `SHAKING`: not C31 → `start_animation(HOPPING)`. `HOPPING`: not C15 → C16(true) | none | – | none | states 1..3; index 0..4, −1 | – | – |
| C4 | `func_808001FC_chstonepillar` (switch pillar: first update) | – | `set_tint_from_ambient`; C25 | none | K&R | none | – | – | – |
| C5 | `func_80800224_chstonepillar` (switch pillar: update) | block; flags | C26; C32(`SHAKING`); state `SHAKING` → C19(position), and not C31 → `start_animation(IDLE)`, and Jiggy not out → `SEEN_FIRST` clear and index 0 → set it; `SEEN_FIRST` → C28 and index ≠ 4 → C24; else C22 | none | the C's comma chain: the dust and the shake only run in `SHAKING` | none | – | – | – |
| C6 | `func_8080031C_chstonepillar` (jiggy pillar: message hook) | – | `ACTIVATED` → C13; cutscene 0xB runs and index 0 → C12. 1; others 0 | none | – | none | – | – | – |
| C7 | `func_80800390_chstonepillar` (switch pillar: message hook) | – | `STRUCK` → C21; `ACTIVATED` → C20. 1; others 0 | none | the argument unread | none | – | – | – |
| C8 | `func_808003F4_chstonepillar` (jiggy pillar: draw) | – | part selectors 1..5 := 0; selector (index byte + 1) := 1; `draw_with_hook(actor, standard_pre_draw)` | none | the C passes two arguments (the hook in the list's place, K&R); the port forwards the draw's list [D] | none | index byte 0..4 | – | – |
| C9 | `func_80800474_chstonepillar` (`start_hop`) | block | not C28 or `HOP_PENDING` clear → false. dist := `distance_xz(position, next point)`; hop yaw := `yaw_towards(actor, next point)`; speed := 0.3 × dist / 0.5; vy := the C's literal (822.00006 as written); true | none | – | none | – | – | – |
| C10 | `func_80800520_chstonepillar` (jiggy pillar: first update) | block; position; local | C25 (K&R: called without arguments, the actor passes through); own point := C11(index word); next point := C11(index word + 1); y −= index word × 200; local home y := y | none | – | none | – | – | – |
| C11 | `func_808005B4_chstonepillar` (`point_of_index`) | – | base := `scaled_model_height(actor)`; first jiggy pillar (`first_of_id`/`next_of_id` 0x12E) with that index → its block home, y + base − index × 200; none → own home, the same | none | K&R, untyped return; the point written through the out pointer (O6: returned) | none | index found or not | – | – |
| C12 | `func_808006AC_chstonepillar` (`show_due_pillar`) | – | `HOP_PENDING` → pod (own, node := the ROM camera row at `progress_counter(NEXT_PILLAR)`, 0x810) | none | the row read as a halfword | none | counter 0..5 (6, 7 outside the table: outside the domain) | – | – |
| C13 | `func_80800704_chstonepillar` (`activate`) | block | bounced 0; C14; `start_animation(IDLE)`; Jiggy out → index −1; else index 0 → `move_collectible(JIGGY, C11(counter))`; `FAILED` → C29, set `FAILED` | none | K&R | none | – | – | – |
| C14 | `func_808007C8_chstonepillar` (`link_next`) | block | every actor of own id but self: its index = own + 1 → next point := its own point | none | – | none | – | – | – |
| C15 | `func_80800870_chstonepillar` (`hop_step`) | block | item := `collectible_position(JIGGY)`; `spawn_sparkle(item, 0x12)`. Not bounced: item y < floor → y := floor, vy × −0.54, speed × 0.08, `move_collectible`, bounced, `play(3, 0, item, thud)`, true. Else vy −= 1200 dt, y += vy dt; vy turned negative → hop yaw := `yaw_between_points(item, next point)`; item moves speed × dt along the hop yaw. Bounced: vy −= 1200 dt; y += vy dt; along the hop yaw; vy < 0 and y < floor → y := floor, vy × −0.6, thud; vy < 2 × 1200 × dt → move, **false**. `move_collectible(JIGGY, item)`; true | none | – | none | the bands; dt | dt stub | – |
| C16 | `func_80800ADC_chstonepillar` (`finish_hop`) | flags | clear `HOP_PENDING`; advance → `set_progress_counter(NEXT_PILLAR, index + 1, 3)`; `start_animation(IDLE)`; cutscene 0xB runs → `end_cutscene` | none | K&R | none | – | – | – |
| C17 | `func_80800B58_chstonepillar` (`burst`) | – | pos := `collectible_position(JIGGY)`; `create_from_script(pos, pos, 1.0, 0xE, pillar_debris_script())`; y + 40; C18(pos); `move_collectible(JIGGY, own point)`; returns 0 | none | the block's address passed as the position (its own point) | none | – | – | – |
| C18 | `func_80800BDC_chstonepillar` (`sparkle_at`) | – | `create_from_script(pos, None, 1.0, 1, sparkle)` | none | K&R | none | – | – | – |
| C19 | `func_80800C10_chstonepillar` (`dust_at`) | – | `create_from_script(pos, pos, 1.0, 3, dust)` | none | K&R | none | – | – | – |
| C20 | `func_80800C44_chstonepillar` (switch pillar: `activate`) | yaw; block | yaw := `normalize_degrees((3 − index) × 72)`; Jiggy out → index −1; position := local home | none | – | none | – | – | – |
| C21 | `func_80800CC8_chstonepillar` (`struck`) | flags; timer slot 0 | state ≠ `SHAKING`: index 0, `TIMER_STARTED` clear, Jiggy not out → `start_timer(0, 45, 45)`, `enable_timer(0, true)`, set `TIMER_STARTED`; C23 → `set_input_frozen_of(main, true)`; `play_packed_sound(the code's packed sound word)`; C30(`SHAKING`, 1, 1) | none | – | none | – | – | – |
| C22 | `func_80800DA4_chstonepillar` (`mark_seen`) | flag | `SEEN_FIRST` clear → set | none | untyped return | none | – | – | – |
| C23 | `func_80800DD8_chstonepillar` (`due_and_open`) | – | counter = index and `PILLAR_DONE + index` clear | none | – | none | – | – | – |
| C24 | `func_80800E30_chstonepillar` (`check_order`) | flags | not C23 → clear `HOP_PENDING`, counter := index + 1. Else `set_input_frozen_of(main, false)`; main not `is_busy` → set `HOP_PENDING`, set `PILLAR_DONE + index`, `start_cutscene(PRISON_COMPOUND, 0xB)` | none | – | none | – | – | – |
| C25 | `func_80800EE0_chstonepillar` (`init_block`) | block; yaw; local | index := (yaw as i32) − 1; shake 0; bounced 0; index word := index; index byte := (yaw as i32) − 1; marker id `JIGGY_PILLAR_MARKER` → yaw := `normalize_degrees(yaw − index × 18)`, else yaw 0; local home := position; block home := position; Jiggy out → index −1 | **O9**: the yaw's conversions (the placed yaw holds 1..5) | – | none | – | – | – |
| C26 | `func_80800FE0_chstonepillar` (`check_timer`) | flags; timer slot 0 | `TIMER_STARTED`, `FAILED` clear, C28 and (`timer_expired(0)` or Jiggy out) → `timer_running(0)` → `enable_timer(0, false)`; set `FAILED`; `RESET_SHOT_SEEN` → C29, marker not the jiggy pillar's → clear `FAILED`; Jiggy not out → C27, `start_track(0x17)` | none | – | none | – | – | – |
| C27 | `func_808010CC_chstonepillar` (`start_reset_cutscene`) | – | `RESET_SHOT_SEEN` clear, map ≠ `PRISON_COMPOUND`, main not `is_busy` → `start_cutscene(PRISON_COMPOUND, 0xB)` | none | untyped return | none | – | – | – |
| C28 | `func_8080112C_chstonepillar` (`is_due`) | – | counter = index | none | – | none | – | – | – |
| C29 | `func_80801174_chstonepillar` (`reset`) | flags | counter := 0 (twice); clear `TIMER_STARTED`, `HOP_PENDING`; `start_animation(IDLE)` | none | – | none | – | – | the second store |
| C30 | `func_808011CC_chstonepillar` (`shake_into`) | state; block; timer | new ≠ state → `start_animation(new)`, shake := shake, timer 0.3, `request_constant(0, 3.0, rumble)` | none | – | none | – | – | – |
| C31 | `func_80801238_chstonepillar` (`shake_step`) | block; position | `step_timer` expired, marker not the jiggy pillar's, Jiggy not out, index ≠ 4, C28 → `start_track(0xE)`. Shake > 0 → shake −= dt; position := home + (`next_float_in(−7.5, 7.5)` in x, then in z); true. Else position := home; false | none | – | none | – | RNG stub | – |
| C32 | `func_80801374_chstonepillar` (`grind_sound`) | loop sound | match := state = argument; match or a loop sound → `update_loop_sound(None, match, grind)` (it takes `Option<&Vec3>`, D-W5-104: the first of this unit and 5d-3's `volcano` widens it in `kit/audio.rs` and changes main's callers in the same commit) | none | the position passed as null [D] | none | – | – | – |

O6: C11 (the out point returned). O9: C25.

### 2.1 Main items of the calls (plan check 5d-2, 2026-12-22)

Trait `StonePillarsServices: ActorWorld`. The rest is `power_huts.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the Jiggy (C3, C5, C13, C15, C17, C21, C26, C31) | `func_800D0B68`, `func_800D1218`, `func_800D1254` | `collected_state`, `collectible_position -> Option<Vec3>`, `move_collectible` with `CollectibleRef { index: 8, category: JIGGIES }` | S |
| the round's timer (C21, C26) | `func_800CE8D8`, `func_800CE88C`, `func_800CEAA8`, `func_800CEAD0` | `subsystems::timers::{start_timer(TimerSlot, f32, i16), enable_timer(TimerSlot, bool), timer_running, timer_expired}` | S |
| the thud (C15) | `func_8010D930` | `ChannelPool::play(category, pan_mode, position, script)`: no world method; main's kinds each have their own services method for it | S |
| the debris (C17) | `_fxgenlist_entrypoint_0` | `subsystems::effects::generic_presets::pillar_debris_script() -> ParticleScriptRef` | S |
| the sparkle (C15) | `_fxsparkle_entrypoint_1` | `subsystems::effects::sparkle::spawn_sparkle(&Vec3, SparkleKind(0x12))` | S |
| the frozen player (C21, C24, C27) | `func_800F7F98`, `func_800F6CC8` | `api::actions::set_input_frozen_of(player, bool)`, `api::state::is_busy(player)` | S |
| the draw (C8) | `func_80101808`, `func_800DF744` | `model_draw::draw_with_hook`, `set_part_selector` | S |
| the tint (C4) | `_subaddiefade_entrypoint_14` | `kit::fade::set_tint_from_ambient(actor)` | S |

## 3. State (ids T)

ROM: `StonePillarsData { camera_nodes: [i16; 6], thud, sparkle, dust,
grind }` (O14). No content state.

## 4. Types (ids T)

```rust
/// T1. Data block 0.
pub struct PillarBlock { pub own_point: Vec3, pub next_point: Vec3, pub home: Vec3, pub shake: f32,
    pub index_word: i32, pub index: i16, pub index_byte: u8, pub bounced: u8,
    pub hop_yaw: f32, pub hop_speed: f32, pub hop_vy: f32 }
/// T2. The local block (R-local).
pub struct PillarLocal { pub home: Vec3, pub unread_24: [u32; 5] }
pub mod states { /* IDLE 1, SHAKING 2, HOPPING 3 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chstonepillar_entrypoint_0`, `chstonepillar_entrypoint_1` | `jiggy_pillar_info`, `switch_pillar_info` | kind | C1 | fixed |
| F2 | `func_80800018_chstonepillar` | `jiggy_pillar_update` | hook | C3 | fixed |
| F3 | `func_808001FC_chstonepillar` | `switch_pillar_first_update` | hook | C4 | fixed |
| F4 | `func_80800224_chstonepillar` | `switch_pillar_update` | hook | C5 | fixed |
| F5 | `func_8080031C_chstonepillar` | `jiggy_pillar_on_message` | hook | C6 | fixed |
| F6 | `func_80800390_chstonepillar` | `switch_pillar_on_message` | hook | C7 | fixed |
| F7 | `func_808003F4_chstonepillar` | `jiggy_pillar_draw` | draw hook | C8 | fixed |
| F8 | `func_80800474_chstonepillar` | `start_hop -> bool` | private | C9 | preferred |
| F9 | `func_80800520_chstonepillar` | `jiggy_pillar_first_update` | hook | C10 | fixed |
| F10 | `func_808005B4_chstonepillar` | `point_of_index -> Vec3` | private | C11 | preferred |
| F11 | `func_808006AC_chstonepillar` | `show_due_pillar` | private | C12 | preferred |
| F12 | `func_80800704_chstonepillar` | `activate_jiggy_pillar` | private | C13 | preferred |
| F13 | `func_808007C8_chstonepillar` | `link_next` | private | C14 | preferred |
| F14 | `func_80800870_chstonepillar` | `hop_step -> bool` | private | C15 | preferred |
| F15 | `func_80800ADC_chstonepillar` | `finish_hop(advance)` | private | C16 | preferred |
| F16 | `func_80800B58_chstonepillar` | `burst` | private | C17 | preferred |
| F17 | `func_80800BDC_chstonepillar` | `sparkle_at` | private | C18 | preferred |
| F18 | `func_80800C10_chstonepillar` | `dust_at` | private | C19 | preferred |
| F19 | `func_80800C44_chstonepillar` | `activate_switch_pillar` | private | C20 | preferred |
| F20 | `func_80800CC8_chstonepillar` | `struck` | private | C21 | preferred |
| F21 | `func_80800DA4_chstonepillar` | `mark_seen` | private | C22 | preferred |
| F22 | `func_80800DD8_chstonepillar` | `due_and_open -> bool` | private | C23 | preferred |
| F23 | `func_80800E30_chstonepillar` | `check_order` | private | C24 | preferred |
| F24 | `func_80800EE0_chstonepillar` | `init_block` | private | C25 | preferred |
| F25 | `func_80800FE0_chstonepillar` | `check_timer` | private | C26 | preferred |
| F26 | `func_808010CC_chstonepillar` | `start_reset_cutscene` | private | C27 | preferred |
| F27 | `func_8080112C_chstonepillar` | `is_due -> bool` | private | C28 | preferred |
| F28 | `func_80801174_chstonepillar` | `reset` | private | C29 | preferred |
| F29 | `func_808011CC_chstonepillar` | `shake_into(state, shake, rumble)` | private | C30 | preferred |
| F30 | `func_80801238_chstonepillar` | `shake_step -> bool` | private | C31 | preferred |
| F31 | `func_80801374_chstonepillar` | `grind_sound(state)` | private | C32 | preferred |

32 originals. Trait `StonePillarsServices` (§2.1), over: 4a g1 (animation, model
height, part selectors, draw with hook, presentation, loop sound), 4a g3
(find), 4b progress and counters, timers (4b iface), music, packed
sound, channel pool, input rumble, 4c main player (frozen, busy), 4d L2
director, L5 sparkles, pod, 5a-5 collectibles, particles.

**Demand:** D9 the marker's id (bits 31..22 of marker word +0x24) is
main's `MarkerPacked::kind()`.

## 6. The cut

One file `mayahem_temple/stone_pillars.rs`.

## 7. Idioms

- Two kinds share one file and tell themselves apart by the marker id
  (C25, C26, C31).
- The Jiggy is moved as a collectible (`move_collectible`), not as an
  actor.

## 8. Names (ids N)

N1 kinds `JIGGY_PILLAR` 0x12E (marker 0x19F), `SWITCH_PILLAR` 0x12F
(marker 0x1A0) (provisional names). N2 counter `NEXT_PILLAR` 0x9CD (3
bits); flags `HOP_PENDING` 0x9D5, `TIMER_STARTED` 0x9D6, `FAILED` 0x9D7,
`SEEN_FIRST` 0x9D8, `RESET_SHOT_SEEN` 0x9D9, `PILLAR_DONE` 0x65C (+
index). N3 `JIGGY` (collectible 8, 1); map `PRISON_COMPOUND` 0xB9 (5c-5's
name); cutscene 0xB; tracks 0x17, 0xE. N4 message 0x3F `STRUCK` (the
written plans' name).

## 9. For the specification and the adapter

- C15: the hop with dt; C31 the RNG order (x, then z).
- C25: placed yaws 1..5 only.

## 10. Considered and rejected

- One kind state per kind: the two kinds share the block layout and
  most functions; one `PillarBlock`.

## 11. Open questions

- D9 joins Q-5d2-6. Answered (2026-12-12, P1-17): `kind_id()` (§5).

## 12. Checks

- [x] 32 functions; O9 row C25; no data values; no quoted C
- [x] declarations: `workers/p5/g5d2/src/mayahem_temple/stone_pillars.rs`; compiled (group report)
