# Plan: the small kinds: `bt_game_content::world::environments::witchyworld::crazy_castle_pump_room`, `bt_game_content::world::environments::witchyworld::tents`, `bt_game_content::world::environments::cutscenes::grunty_lair_tower_window` (from `ch/pumproomgrill.c`, `ch/pumproomswit.c`, `ch/witchy/tents.c`, `ch/grunty/lairexttowerwindow.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-2 (2026-12-22):** tool 19 = plan 19, names in full, the third module's full path;
> §2.1 gives main's items (the group's map is `power_huts.md` §0.4;
> where a row's word differs, they win); depends on `bouncy_castle`
> (`CASTLE_INFLATED`, `CRAZY_CASTLE`); record `claude-workspace/wave5/coord/plancheck/PC_5d-2.md`.

Group 5d-2; shared sections in `power_huts.md` §0. One plan for four
small TUs (19 functions) in three modules.

## 1. Summary

- **Pump room** (Crazy Castle's pump room, map 0xE3): a **grill** (0x34A)
  that the exploder blows back when shot and that sets flag 0x162 when
  destroyed; two **split switches** (0x34B, variant 0x32 Kazooie's, else
  Banjo's) bound to flags 0x9E6 / 0x9E7, each pressable only by its
  bird or bear; the **pump** (0x3D2) starts when both are set (node
  shot, a slowing pump sound) and on the shot's end starts the castle
  cutscene that inflates the bouncy castle (`CASTLE_INFLATED` 0xB2,
  `bouncy_castle.md`). 12 functions.
- **Tents** (0x4C4, 0x4C5): static props; in the Saucer of Peril map
  their marker loses its collision flag. 3 functions.
- **Tower window** outside Grunty's lair (0x38B): shot → the exploder;
  exploded → a particle burst and a sound. 4 functions.

## 2. Contract (ids C)

Pump: the timer, the state, the loop sound +0x5F. Switches: 5a-2's
`Switch` part; the variant. Grill, tents, window: no state of their own.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chpumproomgrill_entrypoint_0`, `chpumproomswitch_entrypoint_0`, `chpumproomswitch_entrypoint_1`, `chwitchytents_entrypoint_0`, `chwitchytents_entrypoint_1`, `chgruntylairexttowerwindow_entrypoint_0` | – | – | – | – | descriptors: grill (empty hook update, `follow_path`, standard draw, handlers `func_80108ED0`, C2, spawn hook, C3); switches (`switch::update`, C5, C6); pump (C9, `follow_path`, `draw_nothing`, C8, C10); tents (empty hook twice, standard draw, C11); window (empty hook, `follow_path`, standard draw, handlers, C12, spawn hook, C13) | the grill's flag word (descriptor slot 15) is written in the decomp as the address of `_bsbtrot_entrypoint_10` (a symbol that happens to have the word's value); the port reads it as the flag word (Q-5d2-8) | registry rows | – |
| C2 | `func_8080000C_chpumproomgrill` (grill: first update) | – | nothing | none | – | none | – | – | – |
| C3 | `func_80800014_chpumproomgrill` (grill: message hook) | – | `SHOT` → point := position − 400 along the yaw; `explode(actor, Some(point), ExploderOptions(0xF))`. `EXPLODED` → C4. 1; others 0 | none | – | none | – | – | – |
| C4 | `func_808000AC_chpumproomgrill` (`destroyed`) | – | `play_one_shot(position, crash)`; set `GRILL_DESTROYED` 0x162 | none | K&R | none | – | – | – |
| C5 | `func_80800018_chpumproomswitch` (switch: first update) | switch part | `CASTLE_INFLATED` → set C7's flag; `bind_flag(C7)`; `set_pressers(KAZOOIE 0x400 : BANJO 0x200)` by the variant; `CASTLE_INFLATED` → `deactivate_when_pressed`, `set_active(false)` | none | K&R | none | variant 0x32 or not; flag | – | the result of `bind_flag` |
| C6 | `func_808000BC_chpumproomswitch` (switch: message hook) | – | `ACTIVATED` → `set_model_keeping_animation(variant 0x32 ? 0x7B9 : 0x7B8, `Marker::animation`)`, `CASTLE_INFLATED` → `set_active(false)`. `switch::messages::SWITCH_PRESSED` → `send_to_actor_id(PUMP, messages::SWITCH_REPORTED, 0)`. Then always `switch::on_message` | none | declared `void`: the reply is what `switch::on_message` left in the return register (= its reply) [D]; the port returns it (P1-23, checked against the assembly at port time) | none | – | – | – |
| C7 | `func_8080016C_chpumproomswitch` (`own_flag`) | – | variant 0x32 → `KAZOOIE_SWITCH` 0x9E6, else `BANJO_SWITCH` 0x9E7 | none | K&R, untyped return | none | – | – | – |
| C8 | `func_80800194_chpumproomswitch` (pump: first update) | timer | timer := 0; `CASTLE_INFLATED` or `cutscene_runs(0x20)` → `start_animation(RUNNING)` | none | – | none | – | – | – |
| C9 | `func_808001E4_chpumproomswitch` (pump: update) | loop sound; timer | `RUNNING`: no loop sound → loop sound := `run_sound_script(none, position, map PUMP_ROOM ? inside : outside)`; `step_timer(timer)`; `set_source_pitch(sound, remap_cosine_eased(timer, 0, 3.5, 1.0, 0.3))`; `run_sound_script(sound, None, None)` | none | – | none | states; maps | sound stub | – |
| C10 | `func_808002A0_chpumproomswitch` (pump: message hook) | state; timer | `messages::SWITCH_REPORTED`: state `IDLE` and both switch flags → timer 3.5, `start_animation(RUNNING)`, `main_enter_pod_with_node_camera(own, None, 0, 0x10)`; 1. `SHOT_END` → `main_release_pod(false)`, `start_cutscene(CRAZY_CASTLE, 0x20)`; reply 4. Others 0 | none | the pod reply 4 | none | flags | – | – |
| C11 | `func_80800000_chwitchytents` (tents: first update, shared) | – | map `SAUCER_OF_PERIL` → `clear_prop_flag` | none | K&R, untyped return | none | map | – | – |
| C12 | `func_80800000_chgruntylairexttowerwindow` (window: first update) | – | nothing | none | – | none | – | – | – |
| C13 | `func_80800008_chgruntylairexttowerwindow` (window: message hook) | – | `SHOT` → `explode(actor, Some(position), ExploderOptions(0xC))`. `EXPLODED` → C14. 1; others 0 | none | – | none | – | – | – |
| C14 | `func_80800070_chgruntylairexttowerwindow` (`burst`) | – | `run_particle_script(None, position, Some(position), scale, burst)`; `play_sound_script(position, glass)` | none | the scale passed as its word [D] | none | – | – | – |

O6, O7, O9: none.

### 2.1 Main items of the calls (plan check 5d-2, 2026-12-22)

Traits: `PumpRoomServices: ActorWorld` (the switches add `SwitchWorld`),
`TentsServices: ActorWorld` (`current_map` only), `TowerWindowServices:
ActorWorld`. The rest is `power_huts.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the exploder (C3, C13) | `_chexploder_entrypoint_3` | `subsystems::effects::exploder::explode(world, source, Option<&Vec3>, ExploderOptions)` (0xF: `RUMBLE`, `SHAKE`, `DETACH_SOURCE`, `REMOVE_SOURCE`; 0xC: the last two) | S |
| the switches (C5, C6) | `_chswitch_entrypoint_7`, `_8`, `_9`, `_10` | `switch::{bind_flag, set_pressers(TransformationMask), deactivate_when_pressed, on_message}` | `SwitchWorld` |
| the model (C6) | `func_801032B0` | `model::set_model_keeping_animation(actor, model: u16, animation: u16) -> u16`; `Marker::animation` | S |
| the pump's sound (C9) | `func_800C4350`, `func_800C31DC` | `SoundWorld::{run_sound_script, set_source_pitch}` | S |
| the window's burst (C14) | `func_800BABB8`, `func_800C4AF0` | `run_particle_script`, `play_sound_script` | S |
| the switches' descriptor (C1) | – | the library's animation table and `switch::update`; no handler entry | – |

## 3. State (ids T)

ROM: `PumpRoomData { crash, inside, outside }`, `TowerWindowData {
burst, glass }` (O14). No content state.

## 4. Types (ids T)

```rust
pub mod pump_states { /* IDLE 1, RUNNING 2 */ }
```

The switches embed 5a-2's `Switch` (their default kind state).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chpumproomgrill_entrypoint_0` | `crazy_castle_pump_room::grill_info` | kind | C1 | fixed |
| F2 | `chpumproomswitch_entrypoint_0`, `chpumproomswitch_entrypoint_1` | `split_switch_info`, `pump_info` | kind | C1 | fixed |
| F3 | `func_8080000C_chpumproomgrill` | `grill_first_update` | hook | C2 | fixed |
| F4 | `func_80800014_chpumproomgrill` | `grill_on_message` | hook | C3 | fixed |
| F5 | `func_808000AC_chpumproomgrill` | `grill_destroyed` | private | C4 | preferred |
| F6 | `func_80800018_chpumproomswitch` | `split_switch_first_update` | hook | C5 | fixed |
| F7 | `func_808000BC_chpumproomswitch` | `split_switch_on_message` | hook | C6 | fixed |
| F8 | `func_8080016C_chpumproomswitch` | `own_flag -> GameFlag` | private | C7 | preferred |
| F9 | `func_80800194_chpumproomswitch` | `pump_first_update` | hook | C8 | fixed |
| F10 | `func_808001E4_chpumproomswitch` | `pump_update` | hook | C9 | fixed |
| F11 | `func_808002A0_chpumproomswitch` | `pump_on_message` | hook | C10 | fixed |
| F12 | `chwitchytents_entrypoint_0`, `chwitchytents_entrypoint_1` | `tents::{small_tent_info, large_tent_info}` | kind | C1 | fixed |
| F13 | `func_80800000_chwitchytents` | `tents::first_update` | hook | C11 | fixed |
| F14 | `chgruntylairexttowerwindow_entrypoint_0` | `grunty_lair_tower_window::window_info` | kind | C1 | fixed |
| F15 | `func_80800000_chgruntylairexttowerwindow` | `first_update` | hook | C12 | fixed |
| F16 | `func_80800008_chgruntylairexttowerwindow` | `on_message` | hook | C13 | fixed |
| F17 | `func_80800070_chgruntylairexttowerwindow` | `burst` | private | C14 | preferred |

19 originals. Traits (§2.1): `PumpRoomServices` (4a g1, g2, 4b progress, sound,
4d L2 director, L5 exploder, pod, 5a-2 switch), `TentsServices` (4a g3
marker options, map), `TowerWindowServices` (4d L5, particles, sound).

## 6. The cut

`witchyworld/crazy_castle_pump_room.rs`, `witchyworld/tents.rs`,
`world/environments/cutscenes/grunty_lair_tower_window.rs` (the mapping's
module, `world::environments::cutscenes::grunty_lair_tower_window`).

## 7. Idioms

- The split switches use the variant both for their flag and for the
  presser (bird or bear) and model.
- C6 forwards every message to `switch::on_message` after its own work.

## 8. Names (ids N)

N1 kinds `GRILL` 0x34A, `SPLIT_SWITCH` 0x34B, `PUMP` 0x3D2, the tents
0x4C4 (`small_tent`), 0x4C5 (`large_tent`; the names are provisional:
the C does not tell the two apart), `TOWER_WINDOW` 0x38B. N2 flags
`GRILL_DESTROYED` 0x162, `KAZOOIE_SWITCH` 0x9E6, `BANJO_SWITCH` 0x9E7,
`GameFlag::CASTLE_INFLATED` (0xB2, added by `bouncy_castle`, D-W5-100). N3 maps `PUMP_ROOM` 0xE3,
`CRAZY_CASTLE` (`bouncy_castle`), `SAUCER_OF_PERIL` (`food_stands`).
N4 message 0x0A from the pump room's switch to the pump:
`messages::SWITCH_REPORTED` (P), this module's constant (P1-01 rule 2;
D-W5-100).

## 9. For the specification and the adapter

- C9: the pitch curve over the timer.

## 10. Considered and rejected

- Four plan files: the TUs are too small; one plan, three modules.

## 11. Open questions

- **Q-5d2-8** (decomp, no code effect): the grill descriptor's slot 15 is
  symbolised as a function address. Recommendation: record it for the
  descriptor reader (4a g2) as a flag word; no port change.
  **Answered (2026-12-12, P2-24):** as recommended: 4a's descriptor
  block records slot 15 as a flag word (P); no port change here
  (wave-4 change: work item W-6).

- **Q-PC5d2-2** (plan check): this module's 0x0A constant had the name of
  the switch library's `switch::messages::SWITCH_PRESSED` (0x07), and the
  switch's hook uses both.
  **Answered (provisional, D-W5-100, 2026-12-22):** the 0x0A constant is
  `messages::SWITCH_REPORTED` (replaces the name of APPLY_ROUND2 D5; for
  the author); the value and P1-01 rule 2 stay.
- **Q-PC5d2-4** (plan check): the owner of flag 0xB2's name (see
  `bouncy_castle.md` §11).
  **Answered (provisional, D-W5-100, 2026-12-22):** `GameFlag::CASTLE_INFLATED`,
  imported here; `bouncy_castle` adds it.

## 12. Checks

- [x] 19 functions; no stop points; no data values; no quoted C
- [x] declarations: `crazy_castle_pump_room.rs`, `tents.rs`, `cutscenes/grunty_lair_tower_window.rs`; compiled (group report)
