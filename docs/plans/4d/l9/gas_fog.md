# Plan: bt_game_core::actors::hazards::gas_fog (from overlays/ch/fog.c, decomp dd255b2)

Group-wide questions: `combat.md` §11 (this unit: Q-4dL9-23 to Q-4dL9-26).
Progress note: top of `combat.md`.

## 1. Summary

The gas fog: one actor kind, placed on five kinds of map, that drains
the player's air while it exists and draws a drifting fog layer over the
screen. Its first update records the camera's position, starts the
drift, and pushes an air-drain type through 4c's `enter_water` (the
type depends on the map; on Quality Control only when progress flag
0x1BD is set, else the fog removes itself). Its removal hook and its
dismiss message pop the drain again (`leave_water`). Each frame the fog
drifts its two screen offsets randomly between -200 and 200, pushes them
against the camera's motion (four yaw sectors from the camera's
displacement, or the angle changes in the first-person family), and in
state 1 fades its alpha out over a timer. Its draw selects a model part
per map, draws a companion actor first on two maps (the standard draw on
Quality Control; on Canary Cave a draw message with the frame's display
list), then draws its model under a fixed view and restores the view.
Shape: one core kind in stage F's form (K2) with five hooks; the drift
and the camera sway are free functions over the kind's local block; no
module state.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chfog_entrypoint_0` + the descriptor (`ge/markersDll`'s table) | – | – (update C5, the standard alternative update `func_80105834`, draw C4, on_remove C2, first update C3, the standard spawn `func_80107C2C`, message C6) | none | the descriptor's address | none | – | K2 | – |
| C2 | `func_80800000_chfog` (on_remove +0x28) [D: K&R, the actor argument is not read] | – | 4c `leave_water` | none | – | none | – | – | – |
| C3 | `func_80800020_chfog` (first update +0x34) | w `rotation` (the camera's position), `position` cleared, local: speed cleared, direction (1, 1), on map 0x10D: `timer` 0 (when the drain starts), the word +0x24 := 0, lifecycle bit 19 := 1; on map 0x19A: behaviour bit 17 cleared; r presentation bit 5 (0x10D only) | 4b `View::position`; bt_core `clear` ×2; 4b `current_map`; 0x10D: `progress_flag(0x1BD)`, clear → `mark_for_deletion`; else presentation bit 5 and `is_present(main_player())` → `enter_water(4)`; 0x138: `enter_water(6)`; 0x162 and 0x19A: `start_animation(actor, 2)`, `start_fade_in`, `enter_water(7)` / `(8)`; others: `enter_water(2)` | none | the water types 2, 4, 6, 7, 8 (4c's `WaterType`) | none | every map (the default branch) | – | – |
| C4 | `func_80800174_chfog` (draw +0x14) | r the marker, `position`, the alpha | `current_map`; 0x10D: `first_of_id(0x416)`, found → 4a g1 `set_standard_draw(companion, gfx)`; 0xDB: `first_of_id(0x176)`, found → `MessageReplies::set_pointer(gfx)`, `send_to_marker(its marker, 0xAB, 0)`; bt_render `set_part_selector(3, 1 / 2 / 3)` by map; 4b view `save`; `set` (0, 0, 300), `clear`; `set_position_from`, `set_rotation_from`, `rebuild`, `load_perspective(gfx)`; 4a g1 `alpha`; `set_env_alpha`; `set_render_mode(0)`; 4a g1 `prepare_model_override(marker)` (returns `None`); bt_render `draw(position, rotation (-90, 0, 0), 0.2, no pointer, None)`; view `restore`; `load_perspective(gfx)` | none | the part values 1, 2, 3; the message 0xAB | none | companion present and not | the display list in the pointer register (Q-4dL9-24) | – |
| C5 | `func_8080032C_chfog` (update +0x0C) | rw local: direction, speed, `timer`; `position.x`, `.y` (the offsets); `rotation` (the previous camera position); `target_pitch`, `target_yaw` (the previous camera angles, first-person family only); r behaviour bits 15..10 (state), lifecycle bit 19 | bt_core `next_unit` ×2 (always both); 4b view `rotation`, `View::position`; `subtract`; 4c `main_player`, `has_flag_17`; `copy`; state 1 and bit 19: `step_timer_or_expire(timer)`, not expired → `set_alpha_and_stop_fade(remap_clamped(timer, 0, 8, 255, 0) as i32)` | none: the conversion's value lies in 0..255 (the remap clamps) | direction exactly ±1 (tested with `==`) | none | yaw on a sector border (45, 135, 225, 315: no sector); speed exactly 0.15 (G21); state 0, 1, 2, others | – | – |
| C6 | `func_808009F0_chfog` (message +0x40) | – | 0x4F: `start_fade_out_and_delete`, `leave_water`, 1; others 0 | none | 0, 1 | none | every message | – | the argument |

**Exceptions.** None of O6 or O7: the hooks take the actor and the
world; the drift writes the local block through `&mut FogLocal` (the
kind's own state, not an output of a value).

**[D] forms.** C2 is K&R: the original declares a parameter it never
reads; the port's hook is stage F's `ActorHook` (the actor is passed and
not read).

**G rows.**

- **G21.** C5's horizontal damping tests "above 0.15 or below 0.15": the
  speed is damped unless it is exactly 0.15 (a negative speed is damped
  too). Reproduced as the original tests.
- **G22.** C5's vertical fallback (no vertical camera motion) damps the
  horizontal speed by 0.3 again under the same test, not the vertical
  speed. Reproduced.
- **G23.** The drain is popped without a matching push: on Quality
  Control with the flag set but the main player absent or bit 5 clear
  (no `enter_water`, yet removal calls `leave_water`), and after the
  dismiss message (C6 pops, then the removal pops again). Reproduced;
  4c's `leave_water` (air.md C10: `pending_leaves`) defines the effect.

## 3. State (ids T)

No module state. Per actor (R-local; 4a's actor table):

| Where | Field | Use here |
|---|---|---|
| +0x04, +0x08 | `position.x`, `.y` | the fog's screen offsets (the draw's position) |
| +0x18..+0x37 | the local block | `FogLocal` (T34) |
| +0x44 | `rotation` | the camera's position of the last frame |
| +0x50, +0x54 | `target_pitch`, `target_yaw` | the camera's angles of the last frame (5-0 §4.1: the kind's floats keep 4a's names) |
| +0x64 bit 19 | lifecycle bit 19 | `fading_armed` (P): set on Quality Control; the fade runs only with it (Q-4dL9-26) |
| +0x74 bits 15..10 | the top six bits of `instance_number` | the fog's `state` (placement: 1 fades) (Q-4dL9-26) |
| +0x75 bit 1 | behaviour bit 17 | cleared on map 0x19A (the constructor sets it; unnamed) (Q-4dL9-26) |
| +0x78 bit 5 | presentation bit 5 | read on Quality Control as a condition of the drain (Q-4dL9-26) |

## 4. Types (ids T)

```rust
pub trait FogEnv: ActorWorld + PlayerWorld + SceneWorld + CameraWorld + EngineWorld + ProgressWorld + VitalsWorld {}

/// T34 [preferred]. The fog's local block (+0x18 of the actor, 0x20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FogLocal {
    /// +0x18, +0x1C: the drift's direction on x and y, +1 or -1.
    pub direction: [f32; 2],
    pub unused_20: f32,
    /// +0x24: cleared on Quality Control, never read.
    pub cleared_24: f32,
    /// +0x28: the drift's speed on x and y; z is cleared with them and not read.
    pub speed: Vec3,
    /// +0x34: the fade's timer.
    pub timer: f32,
}

/// T35 [preferred]. C5's camera response (`move_dir`: 0, 1, -1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FogSway { Still, Plus, Minus }

/// The companions drawn before the fog (actor ids, code constants).
pub const QUALITY_CONTROL_COMPANION: ActorId = ActorId(0x416);
pub const CANARY_CAVE_COMPANION: ActorId = ActorId(0x176);
/// The part selector's index the fog sets (the value depends on the map).
pub const FOG_PART: i32 = 3;
pub const DRIFT_BOUND: f32 = 200.0;
```

Messages: `Message::DISMISS` (0x4F, provisional, Q-4dL9-25) and
`Message::DRAW_NOW` (0xAB, L5's name). Catalogue: `FogLocal`,
`FogSway`, `FogEnv`. The map ids are 4b's map
constants (the decomp's names: `MAP_10D_GI_FLOOR_4_QUALITY_CONTROL`,
`0xDB` GGM Canary Cave, `0x138` CCL Cheese Wedge, `0x162` GI Clinker's
Cavern, `0x19A` CK Hag 1); the porter takes the shared ones.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfog_entrypoint_0` + descriptor | `gas_fog_info<W: FogEnv>() -> ActorInfo<W>`, `gas_fog_entry<W>() -> KindEntry<W>` | ported (K2) | C1 | fixed |
| F2 | `func_80800000_chfog` | `fn fog_on_remove<W: FogEnv>(world: &mut W, actor: ActorIndex)` (private hook) | ported [D] | C2 | fixed |
| F3 | `func_80800020_chfog` | `fn fog_first_update<W: FogEnv>(world: &mut W, actor: ActorIndex)` (private hook) | ported | C3 | fixed |
| F4 | `func_80800174_chfog` | `fn fog_draw<W: FogEnv>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList)` (private hook); helper `fn draw_companion<W>(world, gfx) -> i32` (the map's companion and the part value) | ported, split | C4 | fixed |
| F5 | `func_8080032C_chfog` | `fn fog_update<W: FogEnv>(world: &mut W, actor: ActorIndex)` (private hook); helpers `fn drift(local: &mut FogLocal, offsets: &mut [f32; 2], draws: [f32; 2])`, `fn camera_sway<W>(world, actor) -> (FogSway, f32)` (the sway and the vertical motion), `fn follow_camera(local: &mut FogLocal, sway: FogSway, vertical: f32)` | ported, split | C5 | fixed |
| F6 | `func_808009F0_chfog` | `fn fog_on_message<W: FogEnv>(world: &mut W, actor: ActorIndex, message: Message, argument: i32) -> i32` (private hook) | ported | C6 | fixed |

Counts: 6 originals; 6 items; merged 0; split 2 (F4, F5); deferred 0;
dropped 0.

```rust
/// F5's drift. The two random draws come first (both taken every frame).
#[doc(alias = "func_8080032C_chfog")]
fn drift(local: &mut FogLocal, offsets: &mut [f32; 2], draws: [f32; 2]);
```

## 6. The cut

One file `actors/hazards/gas_fog.rs` and the root `actors/hazards.rs`
(Q-4dL9-23). F5 keeps the original's order: both random draws, the
speeds, the bounds (the reversal frame does not move the offset), the
camera reads, the sway, the previous position stored, the follow, the
fade. `camera_sway` updates `target_pitch` / `target_yaw` only in the
first-person family (the original does). F4 calls `draw_companion` before
the view is saved.

## 7. Idioms

- The direction tests compare with `1.0` exactly (the values are only
  ever ±1).
- The sector tests are strict on both sides (border yaws match none).
- The alpha: `remap_clamped(...) as i32`, then the fade setter (4a g1's
  `set_alpha_and_stop_fade`, which keeps the low byte).
- The state: `instance_number() >> 3` (the top six of the nine bits).

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N50 | `FogState`'s fields | `FogLocal::{direction, speed, timer}`; the offsets are `position.x/.y` |
| N51 | `move_dir` | `FogSway` |
| N52 | lifecycle bit 19 (`active` in the decomp's struct) | `fading_armed` (P) |
| N53 | message 0x4F | `Message::DISMISS` (P) |
| N54 | the six functions | `gas_fog_info`, `fog_on_remove`, `fog_first_update`, `fog_draw`, `fog_update`, `fog_on_message` |

## 9. For the specification and the adapter

- **Inputs:** the fog as an `Actor*` object (position, rotation, the
  target angles, the flag words, the local block as a `FogLocal` layout
  of 0x20 bytes); C4 also a `display_list` input (the cursor the
  companions' calls and the load of the perspective receive).
- **State:** the current map's global, read by `current_map`, which runs
  for real (`allow`), with `special` values 0x10D, 0x138, 0x162, 0x19A,
  0xDB and another map (a stub's return takes no set of values in §4);
  the rng's four seed words, with `next_unit` running for real (two
  draws per frame, which a stub's one value per case would make equal);
  the frame time that `step_timer_or_expire` reads (it runs for real).
- **Raw values:** the camera yaw on and beside each sector border; the
  displacement ±5 and just inside; the vertical ±2.5; the speed exactly
  ±0.15, 0; the offsets ±200 and beyond; the timer above 8, 0..8, expired;
  states 0, 1, 2, 3.
- **Stubs:** the view's rotation (`func_800E3B50`: three `{ out = "f32"
  }` with the range 0 to 360 and the borders 45, 135, 225, 315 and their
  neighbours as `special`) and position (`{ out = "f32[3]" }`);
  `has_flag_17`, `is_present` and `progress_flag` (`random_bool`, the
  flag 0x1BD logged); `main_player` (`random`); `enter_water` /
  `leave_water` (logged: the drain type); `mark_for_deletion`,
  `start_animation`, the fade entries (logged, entry 0 `random` for the
  alpha); `first_of_id` (`returns = "ptr"`, `object = { type =
  "Actor*", nullable = true }`, per id with `per_arg = 0`, `keyed =
  true`); the standard draw (logged with the companion and the cursor);
  `set_pointer` (logged: the cursor, as the original stores it) and
  `send_to_marker` (logged); the view's save, set, rebuild, restore and
  the perspective load (logged); the render calls (logged);
  `prepare_model_override` (returns 0, `value = 0`).
- **Callbacks:** none in the fog (its hooks are functions of the spec;
  K2's getter returns the descriptor's address, `call.address_of`).
- **G cases:** G21, G22 ordinary; G23 by the call log.

## 10. Considered and rejected

- **The offsets in the local block:** the original keeps them in the
  actor's position, which the draw passes; the port keeps them there.
- **One update without helpers:** 115 lines with four steps; split.
- **Passing the display list as a plain message argument:** the argument
  is an `i32`; Q-4dL9-24 asks stage F for a channel.
- **The push and pop as a guard (the rust note's RAII form):** the
  original pops without a push and pops twice (G23); a guard would pair
  them and change what 4c's air stack sees.
- **The map switch as per-map configuration data (the rust note):** the
  arms call different things (a deletion, a flag test, an animation, a
  fade, a companion's draw); a table would hold code (R-hook). The
  `match` on the map stays, with the drain types and part values as
  literals of the code.

The mapping's entry of `ch/fog.c` (read in full 2026-11-17), answered:
"what the 0xDB fog does with actor 0x176 and message 0xAB" — it hands
the frame's display list to the companion and asks it to draw now (L5's
`DRAW_NOW`, which L5's exploder answers with the standard draw; the
0x176 kind itself is wave 5's), so the companion is drawn before the
fog layer (C4, Q-4dL9-24); whether the
Canary Cave fog is dust is not settled (its drain type is the default,
2). "The meaning of flag 0x1BD": it gates the Quality Control fog (C3);
naming it is the owner's of the progress flags (4b), not L9's. The
rust note's quirks (both damping tests at +0.15, the fallback damps the
horizontal speed): G21 and G22.

## 11. Open questions

- **Q-4dL9-23 (the root `actors::hazards`).** Neither the 4a plans nor
  the wave-5 plans name an owner of `actors::hazards` (grep: no hits);
  the committed tree has the empty placeholder
  `bt_game_content::actors::hazards`, and `bt_game_core::actors` has
  no `hazards`. The 4d interface places the fog in `bt_game_core`.
  Options: (a) L9 creates `bt_game_core::actors::hazards` (a root file
  with `pub mod gas_fog;`) and the fog is a core kind (joins
  Q-4dL9-12's list); the content's placeholder stays for wave 5's
  hazards; (b) the fog moves into `bt_game_content::actors::hazards`
  (against the interface's cut). Recommended (a).
  **Answered (2026-11-18, P1-19):** (a): L9 creates `bt_game_core::actors::hazards` with `pub mod gas_fog;`; the fog is a core kind (P1-17); the content placeholder stays for wave 5's hazards.
- **Q-4dL9-24 (against stage F's `MessageReplies`; with L5's
  `DRAW_NOW`).** On Canary Cave the fog hands the frame's display list
  to the companion through the pointer register and sends 0xAB; L5's
  exploder reads it back. `ReplyRef` cannot hold a `&mut DisplayList`.
  Options: (a) `MessageReplies::lend_display_list(DisplayList)` /
  `take_display_list() -> Option<DisplayList>`: the sender moves the
  list in (`std::mem::take`), sends, and takes it back; the receiver
  takes, draws and puts it back; (b) the draw message as a draw hook
  call on the companion (`DrawHook`) instead of a message (changes the
  receiver's dispatch). Recommended (a).
  **Settled (2026-11-18, P3-20):** §E's typed `ReplyRef` variants: stage F adds a display-list variant for this lend (with L5's `DRAW_NOW`).
- **Q-4dL9-25 (names).** Message 0x4F `DISMISS` (P; the fog fades out
  and pops its drain, the proximity egg removes itself on it).
  **Answered (2026-11-18, P2-18):** (a): `DISMISS` goes into stage F's `Message` as (P); the wave-5 receivers use it.
- **Q-4dL9-26 (joins Q-4dL9-13 and Q-4dL9-12).** The fog's fields under
  other meanings: lifecycle bit 19 (`fading_armed`; L8 reads it as a
  talk request), the top six bits of `instance_number` (the state),
  behaviour bit 17 (cleared), presentation bit 5 (read as a condition;
  stage F knows it as the overlay's residency). Views over the
  framework's neutral accessors as in Q-4dL9-13 (a); the fog is a core
  kind in Q-4dL9-12's list (`hazards::hazard_kinds<W>()`).
  **Answered (2026-11-18, P1-17):** the fog is a core kind in the core's lists (`hazard_kinds<W>()`); its fields use 4a's neutral accessors with private views (P3-19; presentation bit 5 waits for the 4a plan check, Q-5b1-5).

## 12. Checks

- [x] The C of the 6 functions read in full; each once in §5.
- [x] Stop points: one conversion, bounded.
- [x] Wraps: none (the alpha's low byte holds 0..255).
- [x] Thresholds with specials (§9).
- [x] No table pointers.
- [x] Closed sets: `FogSway`.
- [x] No duplicate type.
- [x] One representation.
- [x] No long function (F4, F5 split).
- [x] Repeated blocks: the two axes of the drift share `drift`'s loop
      over `[x, y]`.
- [x] Names (provisional: N52, N53).
- [x] No initialised data (the descriptor is K2's).
- [x] No body or quoted C.
- [x] Ids, rejected forms.
- [x] Questions.
- [x] Declarations compiled: `workers/p4d/l9/src/actors/hazards/{mod,gas_fog}.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: the companion kinds 0x416 and 0x176 (wave 5); which
  placements set the state (ROM content).
