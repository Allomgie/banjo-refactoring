# Plan: bt_game::session::bottles_revenge (from overlays/ch/evilspirit.c, unit U1; decomp dd255b2)

> **Answers applied (2026-12-19):** the author answered Q-63-1 to Q-63-5; each question of the group carries its answer line.

> **Progress note (group 6-3).** State 2026-12-19: complete. Three unit
> plans written: U1 this file (22 functions), U2 `possession.md` (8),
> U3 `radar.md` (4); 34 of 34 functions planned. Declarations in
> `workers/p6/g6_3/src/bottles_revenge/` (`mod.rs`, `possession.rs`,
> `radar.rs`) and `src/stand_ins_63.rs` compile (`cargo check`,
> CARGO_BUILD_JOBS=2, no warnings). Receivers of messages 1, 2, 0x46 and
> 0x97 checked against the C (§11, Q-63-1 to Q-63-3). Open questions:
> Q-63-1 to Q-63-5 (all in §11 here). The group report is the last
> section of this file.

Shared names, the bundle and the group's questions are in this file;
`possession.md` and `radar.md` refer here.

## 1. Summary

The evil spirit of Bottles the mole (kind `EVIL_SPIRIT`, the actor id
that `su/autobaddies.c` spawns): player 2 of the cut mode Bottles'
revenge (ARCHITECTURE §4.18, DEVIATIONS cut content). It follows player
1, looks for a possessable actor near player 1 (lifecycle bit 24), flies
to it, takes it over (steering bit and controller, then `POSSESSED`),
sits on it at the point the host gives (`ATTACH_POINT`) and lets it go
(`RELEASE_REQUEST`, then `RELEASED`) when the host is lost, too far,
player 1 is busy or a transition covers the screen; player 2's shoulder
button switches between candidates, which sparkle. A radar (U3) shows
the candidates around player 1. A pulsing light follows the spirit.

**Not only Bottles' revenge** (a finding against Q-6-5's reason; the
module name stays): in story play the spirit also appears in Spiral
Mountain (spawned by `su/autobaddies.c` there), taunts player 1 with one
of four lines until the Tower of Tragedy flag is set, and, in maps with
map option 16, shows itself once (Digger Tunnel: a first-sight cutscene
line) and leaves. In Bottles' revenge, Spiral Mountain holds the two
intro talks. The module doc says so.

Shape: one kind of `bt_game` in the 5-0 pattern (as 6-1's banner):
descriptor, private hooks generic over the bundle, the state machine
over `kind_state`, local block and data block 0 as typed records
(R-local, R-block), ROM tables as a part of `SessionData` (K6).

## 2. Contract (ids C1…)

"L" is the local block (T1), "B" data block 0 (T2). The spirit's state
is `kind_state` (territory bits 15..10). Wraps: none. Stop points: none
in U1 (U3 has one, C-R2).

| C | Original → callers | r / w | Calls (in order) | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C1 | ep0 → the registry (`markersDll` row) | – | – | – | – | `evil_spirit_info`: update C3, alternative update the standard path hook (`func_80105834`), draw C6, on remove C4, first update C2, spawn the standard (`func_80107C2C`), message C5; the rest of the descriptor from ROM (K6) |
| C2 | `func_8080000C` → first update | w L (all but the phase, the cursor, the height), timer, B.host | `local_data(0)`; C11; [plays] `leave_cube_grid`, `set_target_classes(9)`; C14; position := L.glide_target; timer := `next_float_in(5, 8)`; `B.host.clear()`; L.light := none; [`map_has(16)`] `current_map`, [Digger Tunnel] `get(FIRST_SIGHT_SEEN)`: Digger Tunnel and unseen → `play_animation(FIRST_SIGHT)`, timer 3; else `play_animation(LEAVING)`, timer 2 | – | – | K&R `int` without a return: no result |
| C3 | `func_80800104` → update | r/w L, B, timer, position, target yaw | by state (§6 helpers): FOLLOWING: C14, U2 `look_for_host`. FIRST_SIGHT: C14; [`in_cutscene`] `set(FIRST_SIGHT_SEEN)`, `start_dialog(marker, TEXT_FIRST_SIGHT, 0x44, none, 0xBB)`, `play_animation(LEAVING)`. LEAVING: C14; [`step_timer(timer)`] [light] L.light := `fade_out_light(light, 1, 2)`; C21(sounds.leave); `start_fade_out_and_delete`; `set_target_classes(0xC)`; `play_animation(VANISHING)`; `clear(SPIRIT_SPAWNED)`. VANISHING: burst. APPROACHING: [`main_covers_screen`] U2 `release(TRANSITION)`; else [not U2 `host_held` or not C18] `play_animation(RETURNING)`; else C17. POSSESSING: `set_sway_reference(dynamic(main_player_camera), position)`; then the first of: covers screen → `release(TRANSITION)`; not `host_held` → `play_animation(ADRIFT)`, L.adrift_timer := 1.5; not C18 and `release(PLAYER_BUSY)` → lose host; not U2 `keep_in_range` → lose host; else U2 `switch_host`, C15. ADRIFT: [not `masked(7)`] `set_target_yaw_randomly(target yaw, 40, 60)`; `turn_yaw(0.2, 15, 1200)`; [`step_timer(L.adrift_timer)`] C21(sounds.lose_host), `play_animation(RETURNING)`; `look_for_host`. RETURNING: C16; `look_for_host`. FADING_OUT: burst; [`alpha` = 0] C21(sounds.reappear), `set_model(MODEL_REAPPEARED, marker's animation)`, `play_animation(FADING_IN)`, `start_fade_in`. FADING_IN: burst; [`alpha` = 255] `play_animation(INTRO_REPLY)`, `start_dialog(marker, TEXT_INTRO_REPLY, 6, position, 0xBB)`. TAUNTING: done := `step_timer_or_expire(timer)`; face player; [done and `player_within(position, 500)`] `start_dialog(marker, TEXT_TAUNT_FIRST + next_int_in(0, TAUNT_COUNT), 0x44, position, 0xBB)`, `play_animation(TAUNT_TALK)`. TAUNT_TALK: face player. Others: nothing. Then C19, C22 | "lose host" = C21(sounds.lose_host), `play_animation(RETURNING)`, L.adrift_timer := 1.5; "face player" = [`present`] target yaw := `yaw_to_player`, `turn_yaw(0.2, 15, 1200)`; "burst" = `emit_burst_with` over B.burst_cursor | states 1..14, other | the light's word comes back from the fader (always 0: none); the `&&` of POSSESSING's third case: a refused release falls through to the range test |
| C4 | `func_808005B4` → on remove | r/w L.light | [light] `free(light)`, L.light := none | – | – | K&R `int`, no result |
| C5 | `func_808005EC` → message | r B | `DIALOG_ENDED` → C20(high half, low half); `DIALOG_STEP` → C23(high, low); `ACTIVATED` → C13; `PRE_DRAW` → `standard_pre_draw`; `DIALOG_SHOT` → answers 5c-6 `show_intro(B.sub_game, actor, low half, high half)`; `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)`; answers 1; others 0 | ended/step: the halves as signed 16 bits; shot: as unsigned 16 bits (O1) | messages | the reply is the hook's return |
| C6 | `func_80800718` → draw | r/w the marker's stamp bit 0 | by `current_draw_layer`: 0, 2 → b := stamp bit 0 (`outside_cubes`, the C's low bit of the word at +0x10); clear it; `draw_with_hook(the framework's standard hook, func_801017D0)`; restore b. 3 → U3 `draw_radar`. Others nothing | – | layers 0..3, other | the model draw writes the list: runs for real |
| C11 | `func_80800F8C` → C2, U3 none | – | `current_map`; `in_bottles_revenge`; false unless in the mode; the map in `no_play_maps` → false; else true | – | – | the map is asked before the mode (call order) |
| C12 | `func_80800FF8` → C13 | – | `current_map`; in `no_light_maps` → true | – | – | the unread argument dropped |
| C14 | `func_80801344` → C2, C3 | w L.glide_target, target yaw, position, yaw | `main_player_anchor(5)` into the glide target; its y += 100; target yaw := `main_player_yaw`; C25 | – | – | – |
| C15 | `func_80801398` → C3 | – | [`B.host.actor()`] C24, C25 | – | – | – |
| C16 | `func_80801534` → C3 | w L, state | anchor 5, y += 100; [C26(25)] C21(sounds.back_home), `play_animation(FOLLOWING)` | – | – | K&R `int`, no result |
| C17 | `func_808015A4` → C3 | state | C24 [D: called without arguments; the actor is still the first argument]; [C26(100)] `play_animation(POSSESSING)` | – | – | – |
| C13 | `func_80801C04` → C5 | w B.sub_game, state, position, yaw, model, L.light, L.light_phase | 5c-6 `start(B.sub_game, NONE)` (the C's actor argument is not read); `set_view(framing)`; [not `B.host.rebind()` and state not 1, 2, 3] `play_animation(RETURNING)`; [Spiral Mountain] p := the first of `props_of_id_and_selector(0x154, 0x32)` (G1); [not `in_bottles_revenge`] [`get(TOWER_OF_TRAGEDY_DONE)`] `mark_for_deletion`, return; position := p's point, yaw := p's yaw, `set_model(MODEL_VISIBLE, marker's animation)`, `play_animation(TAUNTING)`; [else, `get(INTRO_TALK_DONE)` clear] the same placement and model, `play_animation(INTRO_TALK)`, `set_control_lock(main, 1)`, `run_shot(B.sub_game, actor, 8, 0x20, none)`, `start_dialog(marker, TEXT_INTRO, 6, position, 0xBB)`. Then [`map_light_state` ≠ 0 and not C12] L.light_phase := 0, L.light := `allocate()`, `set_radii_pair(150, 450)`, C19; else L.light := none | the prop's yaw is its fifth float | – | B.sub_game borrowed out and back (K5) |
| C19 | `func_80801E18` → C3, C13 | w L.light_phase | [light] phase := `fraction_of_period(L.light_phase, 0.5)`; blend := `evaluate(phase, light_curve, 3)`; c := `model_centre`; colour := `lerp_int_rgb(light_dim, light_bright, blend)`; `set_position(light, c)`; `set_color(light, colour)`; L.light_phase += `delta` | the colour tables are integer RGB in float-typed C arrays | – | – |
| C18 | `func_80801EC4` → C3, U2 | – | m := `roster::main`; [`is_locked(m)`] false; [`input_frozen(m)`] false; true | – | – | the unread argument dropped |
| C20 | `func_80801F1C` → C5 | w state, timer, B.sub_game; flags | TEXT_INTRO → C21(sounds.intro_end), `play_animation(FADING_OUT)`, `start_fade_out`; TEXT_INTRO_REPLY → `play_animation(RETURNING)`, `close(B.sub_game)`, `set_control_lock(main, 0)`, `place_player_camera_behind(main)` (main asked twice), `set(INTRO_TALK_DONE)`; the four taunts → `play_animation(TAUNTING)`, timer := `next_float_in(5, 8)`; others nothing | text as the C's signed half | texts | the argument is not read |
| C23 | `func_80802024` → C5 | B.sub_game | `side_bit` first; [false, TEXT_INTRO, argument 1] `run_shot(B.sub_game, actor, 5, 0x20, none)` | – | – | – |
| C21 | `func_80802090` → C3, C16, C20, U2 | r/w loop_sound | [none] loop_sound := `new_one_shot(position)`, `set_policy(it, 3)` (G2); `set_volume(0x55F0)`, `set_pitch(1)`, `run_script(position, script)`, `play` | the policy and the volume as the C's literals | scripts of T4 | – |
| C22 | `func_80802118` → C3 | r/w loop_sound | [some and not `is_playing`] `finish`, loop_sound := none | – | – | the C passes the handle twice; `is_playing` takes it once |
| C24 | `func_80801458` → C15, C17 | w L.glide_target, target yaw | h := `B.host.actor()` (G3); `set_value(yaw_to_player)`; r := `send_message(h, ATTACH_POINT, 0)`; [r ≤ 0] glide target := h's position, y += h's scale × h's `vertex_draw_radius` + L.attach_height; else glide target := `vector()` scaled by h's scale plus h's position; target yaw := `value()` | – | – | h looked up again after the send (K5) |
| C25 | `func_808013DC` → C14, C15 | w position | each axis moves 0.3 of the way to L.glide_target; `turn_yaw(0.2, 15, 1200)` | – | – | – |
| C26 | `func_808015E0(step)` → C16, C17 | w position, target yaw | [`distance_squared(position, glide target)` < step²] true; (pitch, yaw) := `pitch_and_yaw_between_points`; `add_assign_direction(position, pitch, yaw, step)`; target yaw := yaw; `turn_yaw(0.2, 15, 1200)`; false | – | – | – |

G rows (each a panic with a unique message, P1-12's form):
- **G1** C13: no prop 0x154/0x32 in Spiral Mountain (the C reads its
  stack buffer unset): "evil spirit: no placement prop".
- **G2** C21: `new_one_shot` gives no source (the C goes on with source
  0): follow 4a `kit::audio`'s form for the failed creation, as every
  kind with a one-shot source does; panic "evil spirit: no sound source"
  only if 4a has none.
- **G3** C24: no host (the C reads through NULL; unreachable: both
  callers test the link first): "evil spirit: no host to aim at".

**Exceptions.** O6: none. O7: C2's stores in the C's order (link clear
before the light); C3's POSSESSING timer store after the state. O9:
none in U1. [D]: C17 (and U2's `release`) call a K&R function without
arguments; the actor is passed.

## 3. State

| Original | Rust | Rule |
|---|---|---|
| actor +0x18..+0x37 | `SpiritLocal` (T1) | R-local; every word named (L1) |
| data block 0, 0x58 bytes | `SpiritBlock` (T2) | R-block; `SubGame` embedded (R-embed) |
| actor +0x58, +0x54, +0x5F, +0x9B | `timer`, `target_yaw`, `loop_sound`, `alpha` | 5-0 fact table |
| actor +0x64 bits 29, 28..27, 24 | `player_driven`, `controller` (setter R-up, N8), bit 24 (Q-63-4) | P1-17 |
| overlay `.data` tables | `BottlesRevengeData` (T4) in `SessionData` | K6; no values here |
| the descriptor and the animation table | `KindData` of the registry walk | 5-0 K2/K7 |

## 4. Types (ids T)

Compiled in `workers/p6/g6_3/src/bottles_revenge/mod.rs` (the
declaration of record):

```rust
pub const EVIL_SPIRIT: ActorId = ActorId(0x153);               // N1
pub struct SpiritLocal {                                       // T1, +0x18
    pub glide_target: Vec3, pub light: Option<LightId>,        // +0x18, +0x24 (O4)
    pub adrift_timer: f32, pub attach_height: f32,             // +0x28, +0x2C (O1: only 0 written)
    pub sparkle_cursor: i32, pub light_phase: f32 }            // +0x30, +0x34
pub struct SpiritBlock {                                       // T2, block 0
    pub host: TrackedActor, pub candidate_count: i16,          // +0x00, +0x08
    pub candidate_cursor: i16,                                 // +0x0A
    pub candidates: [Option<MarkerId>; CANDIDATE_CAPACITY],    // +0x0C (12, F-C1)
    pub burst_cursor: i32, pub sub_game: SubGame }             // +0x3C, +0x40
pub mod state { /* T3: FOLLOWING 1 … TAUNT_TALK 14 as AnimationIndex */ }
pub struct BottlesRevengeData { /* T4: framing, sounds (six scripts), three blip
    colours, no_play_maps (1), no_light_maps (2), sparkle_script, light_dim,
    light_bright ([u32; 3]), light_curve ([f32; 6]) */ }
```

- T3 names: FOLLOWING, FIRST_SIGHT, LEAVING, VANISHING, APPROACHING,
  POSSESSING, ADRIFT, RETURNING, INTRO_TALK, FADING_OUT, FADING_IN,
  INTRO_REPLY, TAUNTING, TAUNT_TALK (1..14). States 9 and 12 have no arm
  in the update (they wait for the dialog's end).
- The candidates keep stale entries beyond the count (the C never clears
  them; U3 can read one, `radar.md` C-R1).
- `SessionData::bottles_revenge: BottlesRevengeData` (6-1 declares the
  struct, this group adds the field).

## 5. Functions (ids F)

| F | Original | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F1 | – | `bottles_revenge_kinds<W>() -> Vec<(ActorId, KindEntry<W>)>` | new (K7) | – | fixed |
| F2 | ep0 | `evil_spirit_entry`, `evil_spirit_info` | ported | C1 | fixed |
| F3 | `8080000C` | `first_update` (private hook) | ported | C2 | fixed |
| F4 | `80800104` | `update` | ported | C3 | fixed |
| F5 | `808005B4` | `on_remove` | ported | C4 | fixed |
| F6 | `808005EC` | `on_message(world, actor, message, argument) -> i32` | ported | C5 | fixed |
| F7 | `80800718` | `draw(world, actor, list)` | ported | C6 | fixed |
| F8 | `80800F8C` | `plays_here(world) -> bool` | ported | C11 | fixed |
| F9 | `80800FF8` | `light_excluded(world) -> bool` | ported | C12 | fixed |
| F10 | `80801344` | `follow_player` | ported | C14 | fixed |
| F11 | `80801398` | `follow_host` | ported | C15 | fixed |
| F12 | `808013DC` | `glide` | ported | C25 | fixed |
| F13 | `80801458` | `aim_at_host` | ported | C24 | fixed |
| F14 | `80801534` | `return_to_player` | ported | C16 | fixed |
| F15 | `808015A4` | `approach_host` | ported | C17 | fixed |
| F16 | `808015E0` | `fly_towards(world, actor, step) -> bool` | ported | C26 | fixed |
| F17 | `80801C04` | `activate` | ported | C13 | fixed |
| F18 | `80801E18` | `update_light` | ported | C19 | fixed |
| F19 | `80801EC4` | `player_free(world) -> bool` | ported | C18 | fixed |
| F20 | `80801F1C` | `dialog_ended(world, actor, text: i16, argument: i16)` | ported | C20 | fixed |
| F21 | `80802024` | `dialog_step(world, actor, text: i16, argument: i16)` | ported | C23 | fixed |
| F22 | `80802090` | `play_sound(world, actor, script: SoundScriptRef)` | ported | C21 | fixed |
| F23 | `80802118` | `release_finished_sound` | ported | C22 | fixed |

22 originals (F2..F23), none merged, split, deferred or dropped. Hooks
private with the original's alias; F8, F19, F22 `pub(crate)` (U2, U3
call them). **Bundle F-B1** `BottlesRevengeWorld` (blanket impl, K3):
`ActorWorld` + `SessionWorld` (6-0 F2) + the 4a/4b/4c/5c-6 service
traits the calls name (framework, engine, progress, scene, cutscene,
dialog, dialog camera, sound, particles, lighting, light fader, player,
camera, spatial, transition, resources, sprites, input, `SubGameBounds`).

## 6. The cut

- `session/bottles_revenge/mod.rs` (U1), `possession.rs` (U2),
  `radar.rs` (U3).
- C3's update is 120 lines of C: private helpers per arm of more than a
  few calls: `leave_step` (LEAVING), `approach_step`, `possessing_step`,
  `adrift_step`, `fade_step(reappear)` (FADING_OUT and FADING_IN share
  the burst and the alpha test), `face_player`, `lose_host` (the three
  identical tails of POSSESSING and ADRIFT's end without the timer).
  The `match` stays in `update`, its last arm does nothing (O2).
- C13 (`activate`) keeps one helper for the shared placement (position,
  yaw, model).

## 7. Idioms

- K5 everywhere a send or a spawn intervenes: C24 and U2 look the host
  up again by its marker after `ATTACH_POINT`, `RELEASE_REQUEST`.
- L and B through short borrows (`local`/`set_local`, `block`/
  `set_block`, R-local/R-block); B.sub_game passed to 5c-6 by copying
  out and back around the call (or R-embed's accessor), never held
  across another world call.
- The burst: `emit_burst_with(world, actor, fill)` whose fill reads
  B.burst_cursor, calls `surface_points` and stores the cursor back
  before the particles (4a X2).
- The dialog's halves: `i16` from the argument's high and low half (C5).
- `start_dialog`'s camera target is `Option<&Vec3>` (P2-24); C3's first
  sight passes `None`.

## 8. Names (ids N)

N1 `EVIL_SPIRIT`. N2 flags `FIRST_SIGHT_SEEN` 0x38,
`TOWER_OF_TRAGEDY_DONE` 0x3B, `INTRO_TALK_DONE` 0xCA, `SPIRIT_SPAWNED`
0x6A7 (set by 4a `auto_spawn`, cleared here). N3 maps `DIGGER_TUNNEL`,
`SPIRAL_MOUNTAIN`; map option 16 (4b names it; provisional
`SHOWS_SPIRIT`). N4 texts `TEXT_FIRST_SIGHT`, `TEXT_INTRO`,
`TEXT_INTRO_REPLY`, `TEXT_TAUNT_FIRST` + `TAUNT_COUNT` (4), dialog
options 0x44 and 6 and the argument 0xBB (4a `kit::talk`'s raw words).
N5 models `MODEL_VISIBLE`, `MODEL_REAPPEARED`; prop 0x154 selector 0x32
(the spirit's placement in Spiral Mountain). N8 `LifecycleFlags::
set_controller` (R-up beside the live getter). N9 the speeds and
distances of C14..C26 (100 above the anchor, glide 0.3, turn
0.2/15/1200, steps 25 and 100, taunt radius 500, light radii 150/450,
adrift 1.5 s, random yaw 40..60): module constants by meaning. Data
symbols: `D_808021D0` framing; `D_808021E0`, `21EC`, `22B8`, `22C8`,
`22E8`, `2350` sounds possess, lose_host, leave, reappear, back_home,
intro_end; `D_808022D4/D8/DC` blip colours self, selected, other;
`D_808022E0`, `22E4` no-play and no-light maps; `D_808022F4` sparkle
script; `D_80802320`, `232C` light dim, bright; `D_80802338` light
curve; `D_80802270`, `D_808021F8` descriptor and animation table.
Glossary: N10 of 6-0 (Bottles' revenge, evil spirit); "host" = the
possessed actor; "candidate" = a possessable actor in range.

## 9. For the specification and the adapter

- Snapshot tests (6-0 §6.1): each hook one call with a set-up actor, L,
  B and the stubs of 4a/4b/4c/5c-6; C3 once per state (1..14 and one
  other), POSSESSING once per case of its chain.
- Bands: C26's step test (strictly below step²); C3 TAUNTING's radius;
  the timer ends (`step_timer` at 0).
- Call order: C11 (map before mode), C20 (main asked twice), C23
  (`side_bit` first), C3's tail (light, then sound).
- C5's halves: signed for ended/step, unsigned for the shot.
- The light word after `fade_out_light` (0).

## 10. Considered and rejected

- `actors::enemies::evil_spirit` (the asm review's home): rejected by
  Q-6-5; the story-play appearances (§1) do not change it (the actor
  belongs to the mode's code).
- A `Possessable` trait in `framework::kit` (ARCHITECTURE §4.18): the
  receivers answer plain messages and read the steering bit; a trait
  would add a dispatch the original lacks. The global message names
  (Q-63-1..3) and the bit's name (Q-63-4) are the interface.
- Dropping `attach_height` (only 0 is written): kept, the C reads it
  (O1, L1).
- U2's `take_over` sound switch: always 0 at both call sites, dropped
  (the sound always plays; no behaviour change).

## 11. Open questions (Q-63-…)

- **Q-63-1 (messages 1 and 2, P4-09).** The spirit is their only sender
  (a script over every send with literal messages: no other sender of
  1 or 2). Receivers checked against the C, all consistent with "taken
  over" / "let go": 5b-1 walker (`su/coaster.c`: both re-read the
  steering bit; `su/coaster/fly.c`: 1 steers, 2 respawns or fades and
  clears bit 24), 5a-4 battery (1: steering state from three states;
  2: respawn cycle), 5c-4 transparent fish (1: animation 1; 2: respawn),
  5c-7 kickers (1: binds controller bits 28..27), 5c-6 quiz contestants
  (both: set player), 5b-2 and 5b-3 kinds using the walker's names.
  Planned: global `Message::POSSESSED` (1) and `Message::RELEASED` (2)
  in stage F's `Message` (P1-01: one sender, one meaning, the sender's
  name; the author's intended names). Options: (a) the receivers' module
  constants (`walker::messages::{WOKEN, LEFT_BEHIND}`, battery Q-5a4-5,
  `transparent_fish::messages::{RESUME, RESPAWN}`, 5c-7
  `BIND_CONTROLLER`, 5c-6 `TAKEN_OVER`/`LET_GO`) are dropped, the
  receivers use the global names (errata in those plans); (b) they stay
  as aliases (`pub const WOKEN: Message = Message::POSSESSED`).
  Recommendation (a): they were provisional "until the sender names
  them" (P1-03). Meanwhile: (a).
  **Answered (2026-12-19):** (a): global `Message::POSSESSED` (1) and `Message::RELEASED` (2); the receivers' provisional names are dropped (errata in the wave-5 plans, `d7d7321`).
- **Q-63-2 (message 0x46).** Sent only by the spirit before it lets go
  (argument: `ReleaseReason` 0..3; a reply above 0 refuses). No message
  hook answers it (the two `case 0x46` in the decomp are a player-state
  interrupt and an animation table), so every release succeeds in the
  game. Planned: global `Message::RELEASE_REQUEST`. Options: (a) as
  planned; (b) a module constant of `bottles_revenge`. Recommendation
  (a) (P1-01; mods can answer it). Meanwhile (a).
  **Answered (2026-12-19):** (a), global `Message::RELEASE_REQUEST`.
- **Q-63-3 (message 0x97).** Sent only by the spirit (C24); nine
  receivers answer with an attach point (oil drum, flower baddie, eel,
  wall snake, toxic cloud, lava hand, gargoyle, quiz contestants, cable
  spark). P1-03 kept it a module constant per receiver "until one sender
  is shown": the sender is shown. Planned: global
  `Message::ATTACH_POINT`. Options: (a) as planned, 5b-2's
  `oil_drum::messages::OFFSET_QUERY`, 5d-2's
  `cable_spark::messages::POINT_QUERY` and 5c-6's provisional
  `HEAD_OFFSET` dropped (errata in 5b-2, 5b-3, 5d-2, 5c-6); (b) keep
  them as aliases. Recommendation (a). Meanwhile (a).
  **Answered (2026-12-19):** (a): global `Message::ATTACH_POINT`; the receivers' provisional names are dropped (errata, `d7d7321`).
- **Q-63-4 (lifecycle bit 24, against 4a).** The spirit is the only
  reader (C, U2, U3); fifteen kinds write it when they may be possessed.
  P1-17 gives it a neutral accessor by position. Options: (a) 4a names
  it `possessable` / `set_possessable` (the owner's meaning name,
  P1-17's allowance); (b) neutral accessor, each kind a private view.
  Recommendation (a). Meanwhile: U2 holds a private view
  `possessable(world, actor)` over the neutral accessor.
  **Answered (2026-12-19):** (a). The bit is today the live `LifecycleFlags::lifecycle_bit_24` (PS-1); U2's porter renames it to `possessable` / `set_possessable` at every call site (R-up in 4a); the wave-5 plans say so (`d7d7321`).
- **Q-63-5 (map option 16).** C2 shows the spirit once in maps with map
  option 16 (4b `MapOptions`). 4b has no name for the bit. Planned:
  provisional `SHOWS_SPIRIT` in this module until 4b names it.
  Recommendation: as planned. Meanwhile as planned.
  **Answered (2026-12-19):** as planned, provisional `SHOWS_SPIRIT` until 4b names the bit.

Decided by the rules, not questions:
- **F-C1 [fixed] (the candidate list's room).** U2 writes the candidates
  without a bound into 12 slots (+0x0C..+0x3C); a 13th would overwrite
  the burst cursor and the sub game block. PORTING_GUIDE §6.2 (fixed
  capacities, the original does not check): `CANDIDATE_CAPACITY` 12, the
  port panics at the 13th ("evil spirit: more than twelve candidates"),
  category G, a DEVIATIONS §1 row "deviation (the port panics when
  full)"; reachability: more than twelve possessable actors within a
  cube's size of player 1 (unknown, judged rare).
- **F-C2 [fixed] (the radar's read past the list).** U3 reads the slot
  at the cursor, which can equal the count (stale slot: reproduced, the
  slots keep their old markers) or 12 (the word behind the array):
  PORTING_GUIDE §6.5, the 13th slot panics ("evil spirit radar: cursor
  past the candidates"), category G, DEVIATIONS §1, `radar.md` C-R1.

## 12. Checks

- [x] Every function of `ch/evilspirit.c` in a contract row (34: U1 22,
  U2 8, U3 4).
- [x] Every placeholder touched named: L words 0..7, B +0x00..+0x58.
- [x] Declarations compile (`cargo check`).
- [ ] Not checked: 4a `kit::audio`'s form for a failed one-shot (G2);
  the live `FoundProp`'s field for the prop's yaw; whether the dialog
  system passes C5's halves in the order the C reads (4b-4's owner).

## Group report (6-3)

**Units.**

| Unit | Plan | Rust | Functions | Merged / split / deferred / dropped | O6/O7 | Questions | Compiled |
|---|---|---|---|---|---|---|---|
| U1 | `wave6/plans/6-3/bottles_revenge.md` | `session/bottles_revenge/mod.rs` | 22 (+ F1 new) | 0 / 0 / 0 / 0 | O7: C2, C3 | Q-63-1..5 | yes |
| U2 | `wave6/plans/6-3/possession.md` | `session/bottles_revenge/possession.rs` | 8 | 0 / 0 / 0 / 0 (a constant parameter dropped) | O7: the bit, link and send orders | – (uses Q-63-1, 2, 4; F-C1) | yes |
| U3 | `wave6/plans/6-3/radar.md` | `session/bottles_revenge/radar.rs` | 4 | 0 / 0 / 0 / 0 | O8 noted (not observable) | – (F-C2) | yes |

Open questions, one line each:
- Q-63-1: messages 1/2 as global `POSSESSED`/`RELEASED`; receivers' provisional names dropped (rec. a).
- Q-63-2: 0x46 as global `RELEASE_REQUEST` (no receiver answers it) (rec. a).
- Q-63-3: 0x97 as global `ATTACH_POINT`; 5b-2/5b-3/5d-2/5c-6 module names dropped (rec. a).
- Q-63-4: 4a names lifecycle bit 24 `possessable` (rec. a).
- Q-63-5: map option 16 provisional `SHOWS_SPIRIT` until 4b names it.

Two G findings for DEVIATIONS §1 (decided by PORTING_GUIDE, F-C1, F-C2):
more than twelve candidates; the radar's cursor one past a full list.

**For the group.** Shared types: T1..T4 here, T5 `ReleaseReason` (U2),
T6 `RadarCentre` (U3); the bundle F-B1. Questions against interface
plans: Q-63-4 (4a), Q-63-5 (4b), Q-63-1/3 (errata in wave-5 plans); no
question against 6-0, 6-1, 6-W or 6-2. 6-0's Q-6-5 reason ("exists only
in that mode") is not quite right (§1); the name stays.

**What other wave-6 groups must know.**
- 6-W: `bottles_revenge_kinds<W: BottlesRevengeWorld>()`, one row
  (`EVIL_SPIRIT`, 5-0 K7 form, no deviation); 6-3 adds no world method,
  so W3e has nothing of 6-3's to forward; `World` must implement the
  bundle's traits (all lower-crate traits plus `SessionWorld`).
- 6-1: `SessionData` gets the field `bottles_revenge:
  BottlesRevengeData` (T4); 6-3 calls `in_bottles_revenge` (6-0 F2,
  renamed by 6-1).
- R-up in 4a's files by U1/U2's porter: four `Message` constants
  (POSSESSED, RELEASED, RELEASE_REQUEST, ATTACH_POINT),
  `LifecycleFlags::set_controller`, and the bit-24 accessor (Q-63-4).

**Cut.** One TU, `ch/evilspirit.c` (34 functions, about 850 lines of C)
into three units: U1 the kind and its states (22), U2 possession (8),
U3 the radar (4). `su/autobaddies.c` (the mapping's `merge_with`) is 4a
`auto_spawn`, committed; its spawn id matches `EVIL_SPIRIT`.

**Documents read in full (planner brief §3).** Both briefs and the
planner brief below its first `---`; 6-0 `INTERFACE.md`;
`PLANNER_NOTES.md`; 6-1 `session.md`, `attract.md` (and
`session_setup.md`'s F-S7); 6-W `registry.md`, `forwarding.md`,
`world.md`; 6-2 `controller.md`; 5-0 `INTERFACE.md` §1–§12 with the
answers; `QUESTIONS_W5.md` P1-01..P1-03, P1-17, P1-18, P2-02, P4-06..
P4-10 and Q-5b5-11 (P2-24); 5c-6 `sub_game.md` (types and functions);
5c-4 `transparent_fish.md`; STAGE_F_RECORD §2, §4, §8–§11; ARCHITECTURE
§4.12–§4.14, §4.18, §4.19 (decision log D-27 through STAGE_F §8);
PORTING_GUIDE §3, §6–§8; VERIFICATION §3, §4; REVIEW_CRITERIA §4, §5;
`ch/evilspirit.c` and `su/autobaddies.c` in full; the receivers'
message hooks named in Q-63-1..3; the live framework files the calls
reach (array, flags, markers, messages, kind, kit link/volume/talk,
respawn, light fader).

**Not done.** The errata of Q-63-1/3 in the wave-5 plans are the
coordinator's after the answers; ARCHITECTURE's family pattern table and
§2 were not re-read beyond PORTING_GUIDE §3's summary of them; no runner
specification was written (planning only).
