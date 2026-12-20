# Unit plan 5a-2 U6: the move pads, the split-up pads and Swappy (`interactables::{move_pads, split_up_pads, swappy}`) (from `ch/shockjump.c`, `ch/podiumbankaz.c`, `ch/swappy.c`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/pads.rs`.

## 1. Summary

Three TUs (592 lines, 26 functions) of pads a player stands on to start
a move:

- `ch/shockjump.c` (7): the Shock Spring pad and the Flight pad: standing
  on them (`STOOD_ON_TALK`) sends the player interrupt 0x49 / 0x4A; they glow
  when the move is learned; `entrypoint_2` shatters a pad (called by
  5d-2's Hell Ter Skelter).
- `ch/podiumbankaz.c` (11): the two Split Up pads (Banjo's, Kazooie's):
  with ability 0x1C learned and their flag set, stepping on one sends the
  split interrupt (0x3A / 0x3B); the pad waits until the player is back
  (interrupt 4 / 5 accepted).
- `ch/swappy.c` (8): the swap pad that exists while the party is split
  (party mode 2): a touch of a split character sends interrupt 0x40, the
  pad waits for 0x41; it sparkles; `entrypoint_0` (the sparkle trail) is
  called by 5c-1's Jamjars dummy.

Planned 26 of 26: merged 2 (the split-up pads' two updates into one
function with the interrupt as a parameter, two thin hooks; the same for
their message hooks); split 0; deferred 0; dropped 0.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800018_chshockjump` (shock pad message), `func_808000AC_…` (flight pad message) | – | 0x90: `of_marker` of main's reply pointer (`MessageReplies::pointer()` → `ReplyRef::Marker`; `func_80101080`; formerly reply_marker()), 4d `set_exploder_speed(400, 600)`, `set_exploder_gravity(-600, -400)` → 1; `STOOD_ON_TALK`: `send_interrupt(argument, 0x49 / 0x4A)` → 1; others 0 | none | – | – | 0x90 after a reply that names an exploder | – | **[D]** `func_80101080` gets the argument it does not take |
| C2 | `chshockjump_entrypoint_2` (shatter) | r the pad's position, yaw, scale | `of_marker(pad)`, 4d `explode_model(pad, 0x756, position, yaw, scale, 0xC)`, `play_one_shot` (ROM) | none | – | – | a live pad's marker | **[D]** the C declares no parameter and reads the marker from the first argument register: `shatter(pad: MarkerId)` | – |
| C3 | `func_80800148_chshockjump` (draw) | r alpha, the actor id | `ability_learned(13 for id 0x210, else 9)`, `has_transformation_in(main, 0x401)`, `approach(alpha, 255 / 90, 5)`, `set_alpha_clamped`, `standard_draw` | **the approached alpha's truncation to a whole number** (O9) | – | – | – | – | – |
| C4 | `func_80800228_chshockjump` (first update) | w local word 4 (section) | `section_of`; −1: variant ≠ 0x33 → `align_to_floor`; else `probe_section_floor(section, variant ≠ 0x33)`; `markers::replace_prop_flag(progress_flag(0x661))` | none | – | – | – | – | – |
| C5 | `func_80800000_chpodiumbankaz` (first update), `func_808003C4` (ability) | – | `ability_learned(0x1C)` → `set_alpha_and_stop_fade(0xFF)`, else 0x87; on `ABILITY_LEARNED` with 0x1C: 0xFF | none | – | – | – | – | – |
| C6 | `func_80800044_chpodiumbankaz` (first visit) | – | flag 0x4F4 clear, `kit::talk::can_talk(position, 250, 0)`, `say(own, 0xD82, 0xE, position, 0)` → `set_progress_flag(0x4F4)` | none | – | – | – | – | – |
| C7 | `func_808000B8`, `func_80800170` (the two updates) | r state, presentation bits 23..20 (the player) | 1: C6; 2: state 3; 3: `!PlayerWorld::is_present(player)` or `send_interrupt(player, 4 / 5) == 2` → state 1 | none | – | – | – | – | – |
| C8 | `func_80800228_chpodiumbankaz` (Banjo's pad stepped on) | w presentation bits | `ability_learned(0x1C)`, `transformation_of` (1 or 10), state 3 or `send_interrupt_at_with_value(player, 0x3A, position, yaw) == 2`; 10: `player_position_of`, 4d `physics::deflect::keep_out_of_cylinder(…, 125, 0, 40, 0x1C)`; bits = player, state 2 | none | – | – | – | – | – |
| C9 | `func_80800318_chpodiumbankaz` (Kazooie's) | w presentation bits | as C8 with transformation 0xB and `send_interrupt_at(player, 0x3B, position)` | none | – | – | – | – | – |
| C10 | `func_808003EC`, `func_80800464` (messages) | – | `ABILITY_LEARNED` (0x1A): C5 → 1; `STOOD_ON_TALK`: flag 0xA84 / 0xAC2 → C8 / C9 → 1; others 0 | none | – | – | – | – | `x \| x` |
| C11 | `func_80800000_chswappy` (first update), `func_808000B0` (enter a state) | w scale, alpha, active | `set_scale(scale × 0.6)`, `party_mode() == 2` → alpha 255, active, collidable on; else alpha 0, inactive, off; state 1. Enter: `start_animation(state)`; 1 → `reset_activity_radius(false)` | none | – | – | – | – | **[D]** the enter function calls `start_animation` with no argument: the registers hold the actor and the state (§9) |
| C12 | `func_80800108_chswappy` (update) | r/w state, presentation bits 23..20; w activity bit 14 (cleared last) | 1: `slot_of(10)` → its position within 100 → `physics::deflect::keep_out_of_cylinder(…, 125, 0, 40, 28)`; 2: state 3; 3: `!is_present` or `send_interrupt(player, 0x41) == 2` → state 1; party mode 2 → C15 (touched: state 2 at the start) | none | – | – | – | – | – |
| C13 | `func_80800234_chswappy` (touch), `func_80800300` (message) | w presentation bits | `TOUCHED`: the contact's marker kind 0, its player (actor slot field), `has_transformation_in(player, 0x600)`, variant ≠ 0x32 or `standing_on(player)`, state 3 or `send_interrupt_at(player, 0x40, position) == 2` → bits, state 2; `ACTIVATED`: state 1; 0x16: state 1, active, collidable, `start_fade_in`; 0x17: state 1, inactive, not collidable, `start_fade_out` → 1; others 0 | none | – | – | – | `TOUCHED`'s argument is the contact's marker | – |
| C14 | `func_808003DC_chswappy` (draw) | w activity bits 12, 14 | `sphere_is_visible(position, 300)`, 4a's draw (`func_8010A73C`), party mode 2: `camera_position`, `distance_squared < 6,250,000` → bit 12; bit 14 | none | – | – | – | – | – |
| C15 | `chswappy_entrypoint_0` (sparkle trail) | r activity bit 12 | `slot_emitter(0x1D)` + asset 0x9DE when touched, else `random_int_in(0, 3)` → `slot_emitter(0x1E + i)` + the ROM asset; `camera_position`, `pitch_and_yaw_between_points`, twice: `Rng::next_float_in` (`func_800DC178`; formerly random_f32_in) (the yaw ±90, the height 0..100), `run_emitter_script(…, 1.0, ROM)` | none | – | – | – | – | the C's result |
| C16 | the five getters | – | – | none | – | – | – | descriptors | – |

## 3. State

- **T1 `MovePad`** (local block): word 4 `section: i32` (−1 none).
- **Views:** presentation bits 23..20 (P3-19) view `player` on the split-up pads and Swappy (the player slot, four bits; main's `PresentationFlags` has no accessor for these bits: plan check 5a-2 missing item); activity bits 12 (main's `ActivityFlags::drawn_this_frame`) and 14 (`active`), read and written by Swappy;
  `variant`; the actor id (`ids`); alpha (4a's accessors).

## 4. Types

- **T2 `SplitUpSide { return_interrupt: InterruptId, enabled: GameFlag }`**
  (`BANJO`: 4, 0xA84; `KAZOOIE`: 5, 0xAC2).
- Bundles: `PadsWorld` (K3) over main's `ActorWorld + ProgressWorld + PlayerWorld + PartyWorld + StateMachineWorld + PhysicsWorld + EffectsWorld + TalkWorld + SoundWorld + EngineWorld`.
- Messages used: `STOOD_ON_TALK`, `TOUCHED`, `ACTIVATED`, 0x90 `EXPLODED`
  (4d L5's: the exploder's message to its source; C1 reads the reply
  marker as the exploder; P1-03); on main (P1-03): 0x1A `ABILITY_LEARNED` (argument: the ability), 0x16 `DUO_SPLIT_UP`, 0x17 `DUO_REJOINED` (formerly the working names PARTY_SPLIT / PARTY_JOINED; plan check 5a-2).

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chshockjump_entrypoint_0`, `_1` | `move_pads::shock_spring_entry`/`_info`, `flight_entry`/`_info` | pub | C16 | fixed |
| F2 | `func_80800018_chshockjump`, `func_808000AC_…` | `shock_spring_on_message`, `flight_on_message` | hooks | C1 | fixed |
| F3 | `chshockjump_entrypoint_2` | `move_pads::shatter(world, pad: MarkerId)` | pub (5d-2) | C2 | fixed |
| F4 | `func_80800148_chshockjump` | `draw` (both kinds) | draw hook | C3 | fixed |
| F5 | `func_80800228_chshockjump` | `first_update` (both kinds) | hook | C4 | fixed |
| F6 | `func_80800000_chpodiumbankaz` | `split_up_pads::first_update` (both) | hook | C5 | fixed |
| F7 | `func_80800044_…` | `first_visit_text(world, actor)` | private | C6 | preferred |
| F8 | `func_808000B8_…`, `func_80800170_…` | `update(world, actor, side: &SplitUpSide)` with `banjo_update`, `kazooie_update` | private fn + thin hooks (merged: copies up to the interrupt) | C7 | preferred |
| F9 | `func_80800228_…` | `banjo_stepped_on(world, actor, player)` | private | C8 | preferred |
| F10 | `func_80800318_…` | `kazooie_stepped_on(world, actor, player)` | private | C9 | preferred |
| F11 | `func_808003C4_…` | `on_ability_learned(world, actor, ability)` | private | C5 | preferred |
| F12 | `func_808003EC_…`, `func_80800464_…` | `on_message(world, actor, message, argument, side, stepped_on: fn(…))` with `banjo_on_message`, `kazooie_on_message` | private fn + thin hooks (merged) | C10 | preferred |
| F13 | `chpodiumbankaz_entrypoint_0`, `_1` | `banjo_entry`/`_info`, `kazooie_entry`/`_info` | pub | C16 | fixed |
| F14 | `func_80800000_chswappy` | `swappy::first_update` | hook | C11 | fixed |
| F15 | `func_808000B0_chswappy` | `enter_state(world, actor, state: u32)` | private | C11 | preferred |
| F16 | `func_80800108_chswappy` | `update` | hook | C12 | fixed |
| F17 | `func_80800234_chswappy` | `on_touched(world, actor, contact: MarkerId)` | private | C13 | preferred |
| F18 | `func_80800300_chswappy` | `on_message` | hook | C13 | fixed |
| F19 | `func_808003DC_chswappy` | `draw` | draw hook | C14 | fixed |
| F20 | `chswappy_entrypoint_0` | `swappy::sparkle_trail(world, actor, touched: bool)` | pub (5c-1) | C15 | fixed |
| F21 | `chswappy_entrypoint_1` | `swappy::entry`/`info` | pub | C16 | fixed |

Counting: F1 2, F2 2, F3..F7 5, F8 2, F9..F11 3, F12 2, F13 2, F14..F21
8: 26.

## 6. The cut

| Module (mapping) | Functions | C lines |
|---|---|---|
| `interactables::move_pads` | 7 | 150 |
| `interactables::split_up_pads` | 11 | 211 |
| `interactables::swappy` | 8 | 234 |

## 7. Idioms

- The split-up pads' sides are R-param (`SplitUpSide` constants); the
  steps differ (two transformations, the deflection, the yaw value) and
  stay two functions.
- Swappy keeps itself active only while drawn: the update clears
  activity bit 14 and the draw sets it (and the frame flag) again; the
  port keeps both stores in their hooks.
- C15 runs in the update (party mode 2) and for 5c-1's Jamjars dummy.

## 8. Names

`move_pads` (`shock_spring`, `flight`), `MovePad` (`section`), `shatter`;
`split_up_pads` (`banjo`, `kazooie`), `SplitUpSide`, `first_visit_text`;
`swappy` (`enter_state`, `on_touched`, `sparkle_trail`); view `player`.

## 9. For spec and adapter

- **Assembly checks:** C1's `func_80101080` call, C2's parameter, C11's
  `start_animation` without arguments.
- **Oracle trials:** a split-up pad with Banjo-Kazooie, Banjo alone and
  Kazooie; Swappy touched by a split Banjo; a shock pad's draw with the
  move learned and not.
- **Adapter:** word 4 ↔ `MovePad`; the presentation bits as their word.

## 10. Considered and rejected

- **One step function for both split-up pads:** the Banjo side tests two
  transformations, sends an interrupt with a value and deflects Banjo
  alone; the Kazooie side does none of that.
- **0x90 as a message of its own (`SHATTER`):** the receivers here and
  Area 51's gate read the exploder through the reply marker, which is
  4d L5's `EXPLODED` (P1-03).
- **Swappy's activity bits through `set_active`:** the C writes bit 14
  and bit 12 directly in the update and the draw; stage F's accessors on
  the word keep that.

## 11. Open questions

- Q-5a2-5 (0x90, 0x1A, 0x16, 0x17): in `switch_sets.md`.
  **Answered (2026-12-12, P1-03):** 0x90 is 4d L5's `EXPLODED`; 0x1A,
  0x16, 0x17 go into stage F's `Message` as named here.

## 12. Checks

Read in full: the three TUs; the callers of `chshockjump_entrypoint_2`
(`hellterskelter`) and `chswappy_entrypoint_0` (`jamjarsdummy`). L1:
named (word 4, presentation bits 23..20, activity bits 12, 14, the
contact marker's kind and slot). O7: F8, F12. O9: C3. Compiled (`cargo
check`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, PS-1.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
