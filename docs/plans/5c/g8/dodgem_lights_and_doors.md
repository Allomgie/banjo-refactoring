# Plan: `bt_game_content::subsystems::minigame::dodgems::{target_light, lobby_doors, dome_doors}` (from `ch/dodgemcontrol.c` part 3 of 3, `ch/dodgemdoors.c`, `ch/powerhutwity.c` part; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-8 (2026-12-22):** heading's module given in full
> (tool fix); §2 names in full (tool 13 = plan 13: 6 + 4 + 3); §2.1
> gives main's items of the calls (where a row's word differs, §2.1
> wins); 5a-4's `coin_box::messages::PAID` is not on main yet: the first
> of this unit and 5a-4 U5 to land adds it (D-W5-78, D-W5-97); this unit
> lands after U4 + U5 (Q-PC8-3); record `claude-workspace/wave5/coord/plancheck/PC_5c-8.md`.

Group 5c-8, unit U6. Progress note, group report and all open questions:
`canary_mary_race.md`. U4's types and bundle (`dodgems.md`).

## 1. Summary

Three small modules around the dodgems:

- **The target light** (actor 0x37F, `dodgems::target_light`): spawned by
  the controller (U4 C7) into a slot, it fades in with a coloured point
  light, stays lit for 6, 5 or 4 seconds by its slot, fades out and
  frees its slot; a light the controller marks collected bursts into
  particles with a sound, a taken one just goes.
- **The lobby doors** (actor 0x307, `dodgems::lobby_doors`,
  `ch/dodgemdoors.c`): three doors, one per dome; a door rises when the
  lobby is paid and the previous dome is won (door 0: when the coin box
  is paid), with a node camera and a replay entry; after the third
  dome's win the third door spawns the dodgem jiggy.
- **The dome doors** (actors 0x39E and 0x39F, `dodgems::dome_doors`, three
  functions of 5d-2's `ch/powerhutwity.c`): two sliding doors of 5a-1's
  library bound to the dome's power hut flag; the power hut (5d-2) opens
  them with `door::OPEN`.

## 2. Contract (ids C…)

The light's controller is `of_marker(partner)` without a test (G11); its
slot is `kind_value`; its handle is the word +0x50 (T26). A door's index
is its variant after C7.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80801B94` (C3) | – | `add_emitter(12)`, `model_centre`, `run_emitter_script(emitter, centre, centre, 1.0, burst script)`, `set_emitter_asset(asset)`, `spawn_particles(12)`, `play_one_shot(own, centre, collect)` | none | – | none | – | – | – |
| C2 | `func_80801C18` (C3) [D: K&R, the second argument unused] | – | `play_animation(state)`; `FADING_OUT`: `start_fade_out` | none | – | none | – | – | – |
| C3 | `func_80801C60` (kind: update) | r/w timer, the controller's slot; r colour | see F3 | none | the handle is used without a test (K9) | none | – | – | – |
| C4 | `func_80801F00` (kind: on remove) [K&R: the handle passed twice] | r handle | handle not 0: `free_light` | none | – | none | – | – | – |
| C5 | `func_80801F2C` (kind: first update) | w scale, handle, timer; the controller's `intro_done`, `intro_shot` | scale 0.8; `set_model_keeping_animation(light_models[colour], the marker's animation)`; `allocate_light` (main's; was `new_light`); `set_light_radii_pair(scale × 500, scale × 800)`; `set_light_channels` with three zero integers (`func_800C8FB0`; main's `LightServices` name, was `set_light_color`); `set_light_position`; `start_fade_in`; timer by slot 0, 1, 2: 6, 5, 4; both controller flags false | none | other slots keep the timer as constructed | none | slot below the capacity (3) | the handle as the word | – |
| C6 | `chdodgemcontrol_entrypoint_1` (4a's kind table) | – | – | none | – | – | – | the descriptor (5-0 K2): update C3, draw `standard_draw`, on remove C4, first update C5; no message hook | – |
| C7 | `func_80800000_chdodgemdoors` (kind: first update) | w variant, position | variant := variant − 0x32; z := −645; `set_model(0x767 + index, the marker's animation)`; `set_prop_flag`; flag 0xAB + index set → `start_animation(OPEN)`, y := 275 | none | – | the variant's nine bits (a variant below 0x32 wraps: Q-5c8-12) | variants 0x32 to 0x34 | – | `set_model`'s answer |
| C8 | `func_808000A0_chdodgemdoors` (kind: message) | r flags, index | see F8 | none | other messages 0; door 1 and 2 answer `PAID` with 1 and do nothing | none | – | – | – |
| C9 | `func_8080026C_chdodgemdoors` (kind: update) | r/w y, behaviour bit 30 | `RISING`: not started → `play_one_shot(own, position, rise)`, started; y below 275 → y += 175 × frame time; else `start_animation(OPEN)`, set flag 0xAB + index | none | – | none | – | – | – |
| C10 | `chdodgemdoors_entrypoint_0` (4a's kind table) | – | – | none | – | – | – | the descriptor: update C9, follow path, draw `standard_draw`, first update C7, message C8 | – |
| C11 | `chpowerhutwitchy_entrypoint_2` (4a's kind table) | – | – | none | – | – | – | the descriptor of 0x39E: update and message 5a-1's `door::update`, `door::on_message`; draw `standard_draw`; first update C13 | – |
| C12 | `chpowerhutwitchy_entrypoint_3` | – | – | none | – | – | – | the same for 0x39F | – |
| C13 | `func_80800A58_chpowerhutwitchy` (kind: first update of both) | r actor id | `make_sliding(own, ±90, 0, 100, DELETE_WHEN_OPEN, Some(POWERED))` (0x39E: +90, else −90); the door exists → `set_open_delay(0.75)`; 0x39E: `use_sound_preset(0x10)` | none | – | none | – | – | – |

**F3 (light update):** by state: `FADING_IN`: `add_fade_alpha(7)`;
alpha 255 → C2(`LIT`). `LIT`: timer above 0 → − frame time; else
C2(`FADING_OUT`). `FADING_OUT`: `add_fade_alpha(−7)`. Then by the state
now: `FADING_OUT`: a ROM triple (`D_80804EB4`) with the colour's channel
:= alpha, `set_light_colour` (`func_800C8E84`, `&IntRgb`; main's name, was `set_light_color`); alpha 0 → slot `Free`,
`mark_for_deletion`. `FADING_IN`: the same with `D_80804EC0`. Then, the
state below `FADING_OUT`: slot `Collected` → C1(`burst_assets[colour]`),
slot `Free`, delete; `Taken` → slot `Free`, delete.

**F8 (lobby door message):** `MAP_LOADED` (0x49, Q-5c8-10, P1-02): flag
0xA5, flag 0xA8 + index set and flag 0xAB + index clear →
`start_animation(RISING)`, `main_enter_pod_with_node_camera(own marker,
none, index × 2 + 3, 0x2010)`, set flag 0xAB + index, index 0 to 2:
`unlock_frontend_entry(0x64 + index)` (main's `SessionWorld` name; was `unlock_replay_entry`). Then (any state) index 2, flag 0xB0
set and the dodgem jiggy (0x16, 1) not collected → `spawn_collectible_now`
(`func_800D10D4`; was `spawn_collectible`; jiggy, no position, mode 1, no parent), the pod with node camera (own
marker, none, 1, 0x10). → 1. `interactables::coin_box::messages::PAID` (0x0A, 5a-4's module constant, imported; Q-5c8-9, P1-01) at door 0: set flag
0xAB, `start_animation(RISING)`, the pod (node 3, 0x2010),
`unlock_frontend_entry(0x64)` (this order) → 1.

### 2.1 Main items of the calls (plan check 5c-8, 2026-12-22)

Reach as U4 §2.1 (rule 19a). The target light uses U4's
`DodgemsServices`; the lobby doors `LobbyDoorServices` (T16); the dome
doors 5a-1's `DoorWorld`.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the burst (C1) | `func_800B53A4`, `func_800BABB8`, `func_800BA3FC`, `func_800BA22C` | `ParticleWorld::{add_emitter(capacity) -> EmitterId, run_particle_script(emitter, position, point, scale, script: ParticleScriptRef) -> EmitterId, set_emitter_asset(emitter, asset: u16), spawn_particles(emitter, count)}` | `ParticleWorld` methods (the plan's `run_emitter_script` is `run_particle_script`) |
| `model_centre` (C1) | `func_80103DFC` | `actors::framework::metrics::model_centre(world, actor) -> Vec3` (`ActorWorld + ModelWorld`) | services |
| sounds (C1, C9) | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot` | services |
| animation (C2, C7 to C9) | `func_80102424`, `func_80101FDC` | `animation::playback::{play_animation, start_animation}` | services of those names |
| the fade (C2, C3, C5) | `_subaddiefade_entrypoint_0`, `_2`, `_5`, `_6` | `Actor::{alpha, start_fade_in, start_fade_out, add_alpha(delta: i32)}` (`kit::fade`) | direct (the plan's `add_fade_alpha` is `add_alpha`) |
| controller, slot, delete (C3, C5) | `func_80106790`, `func_80100094`, `func_800FFAB0` | `Actors::of_marker`, `Actor::local_data`, `Framework::mark_for_deletion` | direct |
| frame time (C3, C9) | `func_800D8FF8` | `FrameTime::delta` | services `frame_delta` |
| the point light (C3 to C5) | `func_800C8A98`, `func_800C8E54`, `func_800C8FB0`, `func_800C8E84`, `func_800C8CB8`, `func_800C8B84` | `subsystems::effects::lights::LightServices::{allocate_light() -> LightId, set_light_radii_pair(light, inner, outer), set_light_channels(light, red, green, blue), set_light_colour(light, &IntRgb), set_light_position(light, &Vec3), free_light(light)}` | `LightServices` methods (a supertrait); the plan's `new_light` is `allocate_light`, C5's `set_light_color` with three integers is `set_light_channels` (`func_800C8FB0`), F3's with the ROM triple `set_light_colour` (`func_800C8E84`) |
| models, prop flag (C5, C7) | `func_801032B0`, `func_80103140`, `func_8010A63C` | `model::{set_model_keeping_animation, set_model}` (`ResourceWorld`); `markers::set_prop_flag(world, actor)` | the models services; `set_prop_flag` direct |
| flags (C7 to C9) | `func_800DA298`, `func_800DA544` | `GameFlags::{get, set}` | services `progress_flag`, `set_progress_flag` |
| the node camera (C8) | `_capod_entrypoint_13` | `pod::main_enter_pod_with_node_camera(track, target, node, flags: PodFlags) -> bool` | services |
| `unlock_replay_entry(0x64 + index)` (C8) | `_gcfrontend_entrypoint_9` | `SessionWorld::unlock_frontend_entry(entry: i32)` (PS-2, D-W5-19) | `SessionWorld` method |
| the dodgem jiggy (C8) | `func_800D0A9C`, `func_800D10D4` | `collectibles::registry::{is_spawned, spawn_collectible_now(world, item, position, mode, parent) -> Option<MarkerId>}` (`CollectibleServices`) | services; the original is the immediate spawn, main's `spawn_collectible_now` (the plan's `spawn_collectible` is `func_800D1000`) |
| the dome doors (C11 to C13) | `_chdoormake_entrypoint_3`, `_6`, `_8`; the hooks | `interactables::door::build::{make_sliding(world, actor, yaw, pitch, distance, options: DoorOptions, flag: Option<GameFlag>) -> DoorStart, set_open_delay(world, actor, seconds), use_sound_preset(world, actor, preset: usize)}`; `interactables::door::{update, on_message}` | direct over `DoorWorld` |
| the light's handle (T26, O4) | – | `bt_render::lighting::light_list::LightId`; `actors::framework::deferred::{word_of, float_of_word}` | direct; the handle is `Option<LightId>` |
| the door's variant (C7, §3) | – | `BehaviourFlags::{placement_value, set_placement_value}` (bits 15..7, nine bits) | direct |
| the rise sound's latch (C9, §3) | – | `BehaviourFlags::talk_latched` (bit 30), view `rise_sound_started` | direct |
| messages (C8, N6) | – | `Message::MAP_LOADED`; `interactables::coin_box::messages::PAID` (5a-4 U5, not on main yet; if this unit lands first it adds `interactables/coin_box.rs` with only `pub mod messages { PAID }`, D-W5-97); the power hut's `interactables::door::messages::OPEN` | direct |

## 3. State (ids T…)

- **Light:** state 1 to 3 (T14); timer +0x58; the handle in the word
  +0x50 (T26, `handle()` / `set_handle()`); `kind_value` the slot;
  partner the controller; the fade (4a g1's `kit::fade`); scale. The
  slot, colour and position live in the controller's block (U4 T4).
- **Lobby door:** state 1 to 3 (T15); the variant (behaviour bits 15..7,
  `BehaviourFlags::placement_value`, rewritten to the index); behaviour
  bit 30 (`BehaviourFlags::talk_latched`, view `rise_sound_started`); y. Flags 0xA5, 0xA8 + i, 0xAB + i, 0xB0; the
  jiggy (0x16, 1); replay entries 0x64 to 0x66.
- **Dome door:** the door library's block (5a-1); flag 0xEC.

## 4. Types (ids T…)

| Id | Type | Notes |
|---|---|---|
| T14 | `target_light::state` (`FADING_IN` 1, `LIT` 2, `FADING_OUT` 3) | `AnimationIndex` constants |
| T15 | `lobby_doors::state` (`CLOSED` 1, `RISING` 2, `OPEN` 3) | as 5a-1's `GI_CLOSED` … |
| T16 | `trait LobbyDoorServices: ActorWorld + SessionWorld` (narrow, erratum 2026-12-20; was the bundle `LobbyDoorWorld`) | its methods are §2.1's; the dome doors use 5a-1's `DoorWorld` |

O4: the light's handle is `Option<LightId>` (main's `bt_render` id) (one test, C4's `!= 0`). O5:
the door's variant stays the field's nine bits (Q-5c8-12). O14: the ROM
rows by their aliases (U4 T6).

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80801B94_chdodgemcontrol` | `target_light::burst(world, light, asset: u16)` | fn | C1 | fixed |
| F2 | `func_80801C18_chdodgemcontrol` | `set_light_state(world, light, AnimationIndex)` | fn | C2 | fixed |
| F3 | `func_80801C60_chdodgemcontrol` | `light_update` (hook) | hook | C3 | fixed signature |
| F4 | `func_80801F00_chdodgemcontrol` | `light_on_remove` (hook) | hook | C4 | fixed signature |
| F5 | `func_80801F2C_chdodgemcontrol` | `light_first_update` (hook) | hook | C5 | fixed signature |
| F6 | `chdodgemcontrol_entrypoint_1` | `light_entry()`, `light_info()` | kind | C6 | fixed |
| F7 | `func_80800000_chdodgemdoors` | `lobby_doors::lobby_door_first_update` (hook) | hook | C7 | fixed signature |
| F8 | `func_808000A0_chdodgemdoors` | `lobby_door_message` (hook); helper `open(world, door, index)` | hook | C8 | fixed signature |
| F9 | `func_8080026C_chdodgemdoors` | `lobby_door_update` (hook) | hook | C9 | fixed signature |
| F10 | `chdodgemdoors_entrypoint_0` | `lobby_door_entry()`, `lobby_door_info()` | kind | C10 | fixed |
| F11 | `chpowerhutwitchy_entrypoint_2` | `dome_doors::first_dome_door_entry()`, `…_info()` | kind | C11 | fixed |
| F12 | `chpowerhutwitchy_entrypoint_3` | `second_dome_door_entry()`, `…_info()` | kind | C12 | fixed |
| F13 | `func_80800A58_chpowerhutwitchy` | `dome_door_first_update` (hook) | hook | C13 | fixed signature |

## 6. The cut

- The three dome-door functions are in 5d-2's TU (the power huts): the
  mapping puts them in `dodgems::dome_doors`; 5d-2 plans the hut, which
  sends `door::OPEN` to the two ids (U6 names them: `FIRST_DOOR`,
  `SECOND_DOOR`, `POWERED`). No table of the TU is shared: the doors'
  descriptors are theirs.
- F8's two openings share the helper `open` only for the calls they have
  in the same order (the pod and the replay entry); the flag's place
  differs.

## 7. Idioms

- 5a-1's builders and the door hooks by their names (`door.md`); the
  dome door is a "member" of the library as 5a-1's other doors.
- The light's handle through T26's `word_of` / `float_of_word` (a word in
  a float field).
- The light's colour: `LightServices::set_light_channels` (three integers,
  `func_800C8FB0`) in C5 and `set_light_colour(&IntRgb)` (`func_800C8E84`)
  in F3 (main's names; was one `set_light_color` for both); 5a-4's float
  form is not used.

## 8. Names (ids N…)

| Id | Item | Name |
|---|---|---|
| N1 | modules | `dodgems::target_light`, `dodgems::lobby_doors`, `dodgems::dome_doors` (mapping) |
| N5 | lobby flags | `LOBBY_PAID` 0xA5 (5a-4's coin box), `MAY_OPEN` 0xA8 (+ index), `OPEN` 0xAB (+ index) |
| N6 | messages | `PAID` 0x0A (5a-4's `interactables::coin_box` declares it as its module constant; the lobby doors import it, Q-5c8-9, P1-01), `MAP_LOADED` 0x49 (4a g2, P1-02) |
| N7 | dome doors | `FIRST_DOOR` 0x39E, `SECOND_DOOR` 0x39F, `POWERED` 0xEC |

## 9. For the specification and the adapter

- The light's handle: the adapter writes the handle's word into +0x50;
  0 for none.
- C7 stores the variant less 0x32 in its nine bits: the specification
  wraps (only 0x32 to 0x34 occur).
- O5 (Q-5c8-12, P2-09): the variant is data-driven, so its domain 0x32
  to 0x34 rests on the placement evidence (the ROM walk of the lobby
  doors' placements, Q-5-9), not on callers; outside it the port panics.
- C9 has no "else" arm for the closed and open states; the rise passes
  275 by up to one frame's step, then stops at that height.

## 10. Considered and rejected

- **The lobby door as a member of 5a-1's door library:** its motion (a
  rise at a fixed speed with a one-shot sound), its flags and the jiggy
  are its own; 5a-1's `station_doors` keeps the Grunty Industries door
  (a similar rise) as its own kind for the same reason.
- **Merging the two dome-door kinds:** two actor ids with one first
  update already; the two getters stay (5-0 K2).

## 11. Open questions

All in `canary_mary_race.md` §11; this unit raises Q-5c8-9, Q-5c8-10 and
Q-5c8-12; the plan check's Q-PC8-3 (order, `PAID`, D-W5-97) concerns it.

## 12. Checks

- K9: the light with no handle (`allocate_light` none): the C passes 0 to
  `set_light_channels` / `set_light_colour`; the porter confirms bt_render's behaviour for 0 and keeps
  it.
- `cargo check` (`workers/p5/g5c8`).
