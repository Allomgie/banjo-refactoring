# Plan: `actors::enemies::{hillbilly, baddy_2d, hillbilly::burrowing}` (from `ch/hillbilly.c`, `ch/2dbaddy.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-1 (2026-12-22):** the callees, messages, flag accessors and module paths are aligned with main (`main` at `3c78a01`); the record of every change, the items main lacks (M1–M7) and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-1.md`. By the standing placement rule (author, 2026-12-19: shared code goes below a mapped kind, never into an unmapped module) `ai::common` is `ai::walker::common` and `enemies::burrowing` is `enemies::hillbilly::burrowing`; The author's provisional answers of 2026-12-22 (D-W5-55 to D-W5-61) are applied: one file per kind as the mapping has them, `HandlersRef` places 9 to 13, `impl KindState for Motion` and `BehaviourFlags::burning` in the core.

Read `walker.md` §0 first, and its §5 and §8 (the library's functions,
states and reasons).

## 1. Summary

Two members of the walker that hide and come out. The **hillbilly**
waits burrowed (its second model), rises when it sights the player,
chases, walks back to its hideout and ducks; its hand kicks up dust and
it bursts out of the ground when beaten. The **2D baddy** waits
invisible at its hideout, emerges with one of three models, chases,
walks back and sinks. Both veto and redirect the walker's state changes
in their message hooks, and both can be driven.

The two TUs are **copies that differ** (5-0 §6): the same skeleton
(update with four own states, message hook, request handler, own
`enter` function), other states and conditions. Two functions are the
same statements and become one each in `enemies::hillbilly::burrowing` with both
aliases; the rest stays two modules.

Shape: each kind has a host state (`Hillbilly`, `Baddy2d`: the walker's
part and the member's words behind it), an update that runs the
walker's and then its own states, and `on_state_request`, which gets
the walker's `StateRequest` and answers whether the walker may enter
the state.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `h:` rows are the hillbilly's,
`b:` the 2D baddy's, `s:` shared. "Driven" is `player_driven()`.
"Hideout", "hand", "model" are the member's fields.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chhillbilly_entrypoint_0`, `ch2dbaddy_entrypoint_0` | – | – | – | the descriptors' hooks (§6.1) |
| C2 | h `func_8080000C_chhillbilly`; first update | hideout, then hand | `walker::start::<W, Hillbilly>`; when true: `float_to_short` twice | **Stop:** each `float_to_short` converts and stores by component (O9: position x = 3e9 stores nothing; z = 3e9 stores x and y of the hideout) | – |
| C3 | h `func_80800064_chhillbilly`; update hook | `suspended`, state, hand, `Motion::speed`, target yaw | `walker::update`; nothing more while suspended; `skeleton::drawn_point_or_position(marker, HAND_BONE)`, `float_to_short` into the hand; then by state (§6.2) | **Stop:** the hand's conversion (after the walker's whole frame). The walker's and the kit's draws | all 64 states |
| C4 | h `func_80800298_chhillbilly`; draw hook | the marker's `part_dropped` | `ModelSettings::set_part_selector(3, 0 when dropped, else 1)`, `common::draw` | – | [D] the selector call gets a third argument it does not read |
| C5 | h `func_808002F0_chhillbilly`, b `func_808003C4_ch2dbaddy` | hideout, position | `short_to_float`, `distance_squared_xz` | – | the reach on both sides; two entry points over `burrowing::is_near` |
| C6 | h `func_80800348_chhillbilly`; C12 | state, hand, scale | at the position when HIDDEN, else at the hand: `create_from_script(point, none, the scale, 1, burst_particle)` | – | [D] the scale is passed as its bits in an integer parameter |
| C7 | h `func_808003C8_chhillbilly` | driven, `burning` | driven: `joy::button_frames(actor, 0) == 1`; burning: true; else `walker::look_for_target == Noticed` | – | – |
| C8 | s `func_8080042C_chhillbilly`, `func_80800468_ch2dbaddy` | driven | `joy::button_frames(actor, 0) == 1` only when driven; else false | – | identical bodies: one function, two aliases |
| C9 | h `func_8080046C_chhillbilly` | state | RETREAT: `walker::enter_state(STROLL)`; HIDDEN: C14 (standing), `enter_state(RISE)` | – | – |
| C10 | s `func_808004D0_chhillbilly`, `func_808004F4_ch2dbaddy` | state | only from IDLE, STROLL, CHASE: `refresh_territory_volume`; `walker::set_target_speed(RETREAT_SPEED)`; `walker::enter_state(RETREAT if it held, else LEAVE)` | `walker::C9`'s | identical bodies ([D] both pass a third argument to the speed setter that it does not read) |
| C11 | h `func_80800540_chhillbilly`; message hook | §6.3 | §6.3 | – | every message of §6.3 and one other |
| C12 | h `func_808006B4_chhillbilly`, `func_80800894_chhillbilly` | §6.4 | §6.4 | **Draw:** one in `set_target_yaw_randomly` (reason TOUCHED) | every reason 0 to 9 and 255; every state the walker requests |
| C13 | h `func_80800944_chhillbilly`; RISE | `drawn_this_frame`, hand | drawn this frame and `FrameCounter::masked(1) == 0`: `create_from_script(hand, a point below it, 1.0, 3, dust_particle)` | – | – |
| C14 | h `func_808009D8_chhillbilly` | the marker's animation | `model::set_model_keeping_animation` or `model::set_model` (main's free functions, bound `ResourceWorld`: services methods of the unit) with the marker's animation; then `set_collision_scale` by the model (standing, burrowed; nothing for another) | – | the two models and one other |
| C15 | b `func_8080000C_ch2dbaddy`; first update | hideout, model, `visible` | `walker::start::<W, Baddy2d>`; when true: `set_collision_scale`, `set_scale`, C22, `float_to_short` into the hideout, `visible` cleared, `set_collidable(false)` | **Stop:** the hideout's conversion, after the model is stored. **Draw:** C22's | – |
| C16 | b `func_808000A0_ch2dbaddy`; update hook | `suspended`, state, `Motion::speed`, `was_collidable`, target yaw | `walker::update`; nothing more while suspended; by state (§6.2) | the walker's | all 64 states; the sink's safe time on both sides |
| C17 | b `func_808002A8_ch2dbaddy`; message hook | §6.3 | §6.3 | – | – |
| C18 | b `func_8080041C_ch2dbaddy` | driven | driven: `button_frames(actor, 0) == 1`; else `look_for_target == Noticed` | – | – |
| C19 | b `func_808004A8_ch2dbaddy` | state | HIDDEN: C21 (EMERGE); RETREAT: `walker::enter_state(STROLL)` | – | – |
| C20 | b `func_80800564_ch2dbaddy` | §6.4 | §6.4 | as C12 | as C12 |
| C21 | b `func_80800700_ch2dbaddy` | §6.4 | §6.4 | **Draw:** C22's when it hides and is not driven | the four states and one other (nothing) |
| C22 | b `func_80800850_ch2dbaddy`; C15, C21 | model | one `next_int_in` over the model table's three entries; the entry is stored as 16 bits | **Draw:** one | [D] the C calls the member accessor without the actor (it passes through) |
| C23 | b `func_80800820_ch2dbaddy`; EMERGE | – | `audio::play_one_shot_at(actor, position, emerge_voice, the voice's time)` | – | – |

Exceptions: **O6 / O7, C2, C3, C15 [O9]:** the three `ShortVec3` fields
are written in place by `bt_core`'s `float_to_short` (a stop between
components); stopping inputs in the rows.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the 0xC bytes behind the walker's part (hillbilly) | game state | `Hillbilly::hand`, `hideout` |
| the 10 bytes behind the part (2D baddy; 8 used) | game state | `Baddy2d::hideout`, `model`; the last two bytes have no reader (O10) |
| `D_80800B54_chhillbilly`, `D_80800A3C_ch2dbaddy` (ice chunks, 7 and 8 rows) | initialised data | `HillbillyData::ice_chunks`, `Baddy2dData::ice_chunks` |
| `D_80800CA8` (sound), `D_80800CB4`, `D_80800CF0_chhillbilly` (particle scripts) | initialised data | `HillbillyData::{rise_sound, burst_particle, dust_particle}` |
| `D_80800AE4`, `D_80800AF4` (sounds), `D_80800B00_ch2dbaddy` (model ids) | initialised data | `Baddy2dData::{emerge_sound, emerge_voice, models}` |
| `D_80800B40_chhillbilly`, `D_80800970_ch2dbaddy` (the respawn tables, descriptor +0x44), the descriptors, the animation tables | initialised data | the descriptor's data from the ROM (4a group 2's respawn table type) |

## 4. Types

Declarations: `workers/p5/g5b1/src/members.rs` (`hillbilly`, `baddy_2d`,
`burrowing`; compiled).

- **T1 `Hillbilly { walker: Walker, hand: ShortVec3, hideout:
  ShortVec3 }`**, `impl Embeds<Walker>`; the member's words at +0x1C and
  +0x22 of block 0. **T2 `Baddy2d { walker: Walker, hideout: ShortVec3,
  model: u16 }`** (+0x1C, +0x22), `impl Embeds<Walker>`. `Default` is
  the zeroed block.
- **T3 states.** `burrowing::RETREAT` (21, the same number and meaning
  in both); `hillbilly::{RISE 19, DUCK 20, HIDDEN 22}`;
  `baddy_2d::{HIDDEN 19, EMERGE 20, SINK 22}`.
- **T4 private views.** The hillbilly: the marker's `part_dropped`
  (walker.md §0.2). The 2D baddy: `was_collidable` over
  `lifecycle.kind_latch`; `visible` is group 3's.
- **T5 the data structs** of §3. **Constants** (literals of the code):
  `hillbilly::{STANDING_MODEL, BURROWED_MODEL, HAND_BONE}`, the two
  collision scales, the turn's three numbers and the sound's time;
  `baddy_2d::SINK_SAFE_TIME`, its scales; `burrowing::{RETREAT_SPEED,
  HIDEOUT_REACH_SQUARED}`.

## 5. Functions (ids F…)

`<W>` is `WalkerWorld` (with `ModelRenderWorld` for the hillbilly's
draw). Hooks and helpers are private. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chhillbilly_entrypoint_0` | `hillbilly::info<W>() -> ActorInfo<W>` (and `entry`) | ported | C1 |
| F2 | `func_8080000C_chhillbilly` | `hillbilly::first_update` | ported | C2 |
| F3 | `func_80800064_chhillbilly` | `hillbilly::update` | ported | C3 |
| F4 | `func_80800298_chhillbilly` | `hillbilly::draw<W>(world, actor, list: &mut DisplayList)` | ported | C4 |
| F5 | `func_808002F0_chhillbilly` | `hillbilly::near_hideout<W>(world: &W, actor) -> bool` over `burrowing::is_near` | ported | C5 |
| F6 | `func_80800348_chhillbilly` | `hillbilly::emit_burst` | ported | C6 |
| F7 | `func_808003C8_chhillbilly` | `hillbilly::should_rise<W>(world, actor) -> bool` | ported | C7 |
| F8 | `func_8080042C_chhillbilly`, `func_80800468_ch2dbaddy` | `burrowing::driver_presses_action<W>(world, actor) -> bool` | merged (two aliases) | C8 |
| F9 | `func_8080046C_chhillbilly` | `hillbilly::on_activity_while_driven` | ported | C9 |
| F10 | `func_808004D0_chhillbilly`, `func_808004F4_ch2dbaddy` | `burrowing::retreat_or_leave<W, S: WalkerHost>(world, actor)` | merged (two aliases) | C10 |
| F11 | `func_80800540_chhillbilly` | `hillbilly::on_message<W>(world, actor, message: Message, argument: i32) -> i32` | ported | C11 |
| F12 | `func_808006B4_chhillbilly` | `hillbilly::on_state_request<W>(world, actor, request: StateRequest) -> bool` | ported | C12 |
| F13 | `func_80800894_chhillbilly` | `hillbilly::enter_own_state<W>(world, actor, state: AnimationIndex)` | ported | C12 |
| F14 | `func_80800944_chhillbilly` | `hillbilly::emit_hand_dust` | ported | C13 |
| F15 | `func_808009D8_chhillbilly` | `hillbilly::change_model<W>(world, actor, model: u16, keep_animation: bool)` | ported | C14 |
| F16 | `ch2dbaddy_entrypoint_0` | `baddy_2d::info` (and `entry`) | ported | C1 |
| F17 | `func_8080000C_ch2dbaddy` | `baddy_2d::first_update` | ported | C15 |
| F18 | `func_808000A0_ch2dbaddy` | `baddy_2d::update` | ported | C16 |
| F19 | `func_808002A8_ch2dbaddy` | `baddy_2d::on_message` | ported | C17 |
| F20 | `func_808003C4_ch2dbaddy` | `baddy_2d::near_hideout` over `burrowing::is_near` | ported | C5 |
| F21 | `func_8080041C_ch2dbaddy` | `baddy_2d::should_emerge` | ported | C18 |
| F22 | `func_808004A8_ch2dbaddy` | `baddy_2d::on_activity_while_driven` | ported | C19 |
| F23 | `func_80800564_ch2dbaddy` | `baddy_2d::on_state_request` | ported | C20 |
| F24 | `func_80800700_ch2dbaddy` | `baddy_2d::enter_own_state` | ported | C21 |
| F25 | `func_80800820_ch2dbaddy` | `baddy_2d::play_emerge_voice` | ported | C23 |
| F26 | `func_80800850_ch2dbaddy` | `baddy_2d::pick_model` | ported | C22 |
| F27 | – | `burrowing::is_near<W>(world: &W, actor, point: &ShortVec3) -> bool` | helper of F5 and F20 (they differ in the field) | C5 |

28 originals: 24 ported, 4 merged into two items (F8, F10). F15's
`keep_animation: bool` [O1: the original only tests it]. F12 and F23
return `bool` [O13: every path answers the literal 0 or 1]; the message
hook turns it into the reply.

## 6. The cut

### 6.1 The descriptors

| Kind | update | draw | remove | handlers | first update | message |
|---|---|---|---|---|---|---|
| hillbilly | own | own | `common::on_remove` | `walker::hit::hit_handlers::<W, Hillbilly>` at `handlers::HILLBILLY_HIT` (10) | own | own |
| 2D baddy | own | `common::draw` | `common::on_remove` | `…::<W, Baddy2d>` at `handlers::BADDY_2D_HIT` (11) | own | own |

Both name a respawn table (data) at +0x44; the standard alternative
update and spawn.

### 6.2 The updates' own states

Hillbilly, after the hand's refresh: IDLE, STROLL, CHASE: C8 →
`walker::enter_state(DUCK)`, speed 0. RISE: C13, the target yaw to the
player, `turn_yaw`, `audio::play_one_shot_at` (the rise sound), and when
the animation stopped `enter_state` (BURNING while burning, else IDLE
when driven, else CHASE). DUCK: `hold_gaze`; stopped: C14 (burrowed),
`enter_state(HIDDEN)`. RETREAT: `hold_gaze`; when
`walker::look_for_target` found nothing: at the hideout
`enter_state(DUCK)`, speed 0, **and no step this frame**; else on a turn
frame the target yaw to the hideout; then `walker::step` (the chase's
options, the walker's acceleration). HIDDEN: C7 → C14 (standing),
`enter_state(RISE)`.

2D baddy: IDLE, STROLL, CHASE: C8 → `enter_state(SINK)`, speed 0.
HIDDEN: `hold_gaze`; C18 → C21 (EMERGE). EMERGE: C23, the target yaw,
`turn_yaw`, `set_collidable(was_collidable)` and then `was_collidable`
set (so the baddy becomes collidable on the second frame of the state),
stopped: `enter_state(IDLE when driven, else CHASE)`. SINK: `hold_gaze`;
past the safe time `set_collidable(false)`; stopped: C21 (HIDDEN).
RETREAT: as the hillbilly's with SINK.

The two RETREAT arms are the same statements up to the state and the
field; they stay in their modules (two sites; the brief's rule is three)
and use F27.

### 6.3 The message hooks

Both: `WOKEN`, `LEFT_BEHIND` (sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)): the walker's hook first; unless
suspended: driven → `on_activity_while_driven`, else F10; the reply is
1 (suspended: the walker's reply). `STATE_REQUEST`:
`on_state_request(StateRequest::from_argument(argument))`. Any other
message: the walker's hook. Hillbilly: `RESPAWN_STATE` with argument 0
or 4: C14 (burrowed), `part_dropped` cleared; reply 1 for every
argument, **the walker's hook is not called**. `ACTIVATED`: C14 keeping
the animation (burrowed in HIDDEN or AWAY, else standing), then the
walker's. `ICE_CHUNKS`: the pointer reply with its list; the count. 2D
baddy: `ACTIVATED`: `set_model_keeping_animation(model, 0)`, then the
walker's; `ICE_CHUNKS` likewise.

### 6.4 The request handlers and `enter_own_state`

`on_state_request` is a `match` on the reason; "enters X" means
`enter_own_state(X)` and the answer `false` (the walker does not enter
what it asked for).

| Reason | Hillbilly | 2D baddy |
|---|---|---|
| OWN | `false` while HIDDEN. Asked IDLE or STROLL: enters HIDDEN when its model is the burrowed one, else RETREAT. Asked WALK: enters RETREAT. Asked NOTICE, CHASE, ATTACK, BURNING: `true`. Asked ALERT: `walker::enter_state(CHASE)`, `false`. Other: `false` | the same with: `false` while HIDDEN; IDLE, STROLL, WALK all enter RETREAT |
| TURNED_BACK, WOKEN | enters RETREAT | the same |
| TOUCHED | `notice_delay` (2 s), `Actor::set_target_yaw_randomly`, from CHASE enters RETREAT; `false` | the same |
| STRUCK | `true` only with the standing model | `true` unless HIDDEN |
| BLOCKED, DRIVEN | `true` | `true` |
| BEATEN | enters DIE | enters DIE |
| RESPAWNED | asked FROZEN: C14 (burrowed), `set_smooth_transition(false)`; always `part_dropped` cleared; `true` | asked FROZEN: `set_smooth_transition(false)`; `true` |
| RECOVERED | driven: `walker::enter_state(IDLE)`, `false`; else `true` | the same |
| other | `false` | `false` |

`enter_own_state`: hillbilly: DIE: C6, C14 (standing),
`set_collidable(false)`, `walker::enter_state(DIE)`, `part_dropped`
set; RETREAT: `enter_state`, the retreat speed; HIDDEN: `enter_state`.
2D baddy: DIE: `set_collidable(false)`, `enter_state`; RETREAT: as the
hillbilly's; HIDDEN: `enter_state`, `set_collidable(false)`, unless
driven C22 and `set_model_keeping_animation`, `visible` cleared; EMERGE:
`enter_state`, `visible` set, `was_collidable` cleared,
`set_collidable(false)`, `audio::play_one_shot` (the emerge sound).
Other states: nothing.

## 7. Idioms

- The request handlers get the typed `StateRequest`; the C's casts of
  the argument's halves are `from_argument`.
- The hillbilly's "which model" tests read the marker's `model`, not a
  copy in its state.
- The matching C's `is_null` and copy tricks (F13) have no meaning.

## 8. Names

| Original | Name |
|---|---|
| "2D baddy" | the **2D baddy** (the mapping's name; what it is in the game is open) |
| member data +0, +6 (hillbilly) | **hand**, **hideout**; (2D baddy) **hideout**, **model** |
| states 19 to 22 | T3 |
| `unk64_20`, `unk64_16` in the 2D baddy | **was collidable**, group 3's **visible** |
| marker +0x2A bit 5 | **part dropped**: a private view over main's `MarkerPacked::marker_bit_13` (D-W5-9) |
| models 0x789, 0x78A | **standing**, **burrowed** |

## 9. For the specification and the adapter

- **State:** block 0 with the member's state (the adapter: the walker's
  model plus the member's fields at +0x1C); the marker with its model
  and animation; `Motion`.
- **The handlers' cases** (C12, C20): every reason with every state the
  walker asks for in it (the table above is the list), in HIDDEN and
  out of it, with both models, driven and not.
- **Thresholds:** C5's reach; C16's safe time; C13's frame parity.
- **Stops (O9):** C2, C3, C15.
- **Stubs:** the walker's functions run under `allow` with their own
  stubs; `set_model` and its twin are stubs of the services trait;
  `button_frames` a drawn count; `look_for_target`'s inner stubs decide
  its result.
- **Unit tests:** the descriptors' slots; `is_near` on the bound.

## 10. Considered and rejected

- **One parameterised "burrower" module:** the request handlers, the
  own states and the `enter` functions differ in conditions and order
  (the model tests, the visibility, the collidable latch); 5-0's rule
  for copies that differ.
- **`enum` for the member's states:** they are values of the actor's
  state number beside the walker's.
- **A `hidden: bool` in the member's state:** the state number says it.

## 11. Open questions

- **Q-5b1-18. The request "RESPAWNED with state FROZEN"** (both
  handlers test the asked state against 17): no code of the group asks
  for it (the walker asks IDLE on respawn). Planned as written; if the
  porter finds the sender (5b-4, 5b-8 or the freeze), the state's name
  follows.
  **Answered (2026-11-16, W4 §E):** no decision; a note for the porter.
- **Q-5b1-19. What the 2D baddy is** (the mapping's open question):
  nothing in the C says; the names here do not depend on it.
  **Answered (2026-11-16, W4 §E):** no decision; a note for the porter.

## 12. Checks

- [x] All 28 functions read in full; each once in §5.
- [x] Stops C2, C3, C15; draws C12, C20, C21, C22; the rest "none".
- [x] O1, O6, O9, O13 cited; the two shared functions are word for word
      the same (compared statement by statement); the two `near_hideout`
      differ in the field only.
- [x] No function over 80 lines needs a cut beyond §6.2 to §6.4 (the
      longest, `on_state_request`, is a `match` of ten arms).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: any function against the assembly ([D] at C4, C6,
      C10, C22); `next_int_in`'s upper bound for C22 against the model
      table's three entries (the porter reads the ported function).
