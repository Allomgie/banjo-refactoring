# Plan: `actors::bosses::mr_patch::{arena_door, balloon_bomb, spotlight}` (from `ch/inflatablebossdoor.c`, `ch/balloonbomb.c`, `ch/spotlight.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-8 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (`main` at `beda6cd`); the record of every change (old → new), the items main lacks (M1–M8) and the questions PC-5b8-1 to PC-5b8-9 (answered provisionally by D-W5-76 to D-W5-79, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-8.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins; `mr_patch.md` §0.6 maps every callee to main's item. Bounds follow rule 19a as `mr_patch.md` §0.1 states it (no group base trait); the shared boss shot is `actors::bosses::mr_patch::boss_shot` (PC-5b8-1, D-W5-76).

Read with `mr_patch.md` §0 (the group's pattern, fields, messages,
questions).

## 1. Summary

Three kinds of Mr. Patch's arena. **§A the arena door** (0x46E): a
sliding door of 5a-1's library; Conga opens it, Mr. Patch closes it
when the player arrives and opens it when he is beaten; the flag
`MR_PATCH_BEATEN` (P2-27) keeps it open. **§B the balloon bomb** (0x13D): thrown at the
player's predicted position, spins, falls, bursts on a wall, a shot,
or when all patches are gone; big ones (thrown late) shake the camera.
**§C the spotlight** (0x34D): waits for its switch-on flag, flickers,
then aims its cone and point light at Mr. Patch's head with two wobble
angles; turns back to rest when he is deflated.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| **§A** | | | | | |
| C1 | `chinflatablebossdoor_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_8080000C_chinflatablebossdoor`; first update | state, scale, target class | flag `RETRY`, Banjo-Kazooie in the party, the replay, the parade; parade → animation 1; not retry and replay → 4; retry and in the party → 1; scale × 1.4; target class 0; `make_sliding` (0, 90, 600, `CLOSES \| KEEPS_FLAG \| SOLID_PROP`, `MR_PATCH_BEATEN` (P2-27)) → move time 4.0, open delay | – | each branch; [D] the open delay's float passed as int bits (§7) |
| **§B** | | | | | |
| C3 | `chballoonbomb_entrypoint_0` | – | – | – | the descriptor |
| C4 | `func_8080000C_chballoonbomb`; first update | block, local velocity, yaw | the main player's position and velocity over the timer (`func_8010D09C`), 250 · t up; the velocity to reach it in the timer; spin sign by chance 0.5, size 300..400 | – | timer > 0 (set by Mr. Patch, `mr_patch.md` C19); chance both ways |
| C5 | `func_80800118`; update | yaw, scale | `pending_delete` → nothing; flag `ALL_PATCHES_BURST` → C8; else not `GameFlag::CUTSCENE_STORAGE_ACTIVE` (0x641) and the main player's control lock `ControlLock::NONE` (`main_player_control_lock`, `func_8008FF18`; main's names for P2-26's (P) items, Q-5b8-13) → yaw += spin · dt normalised, C7, scale towards 1.4 at 1.5/s | – | flags both ways; scale 1.39 / 1.41 |
| C6 | `func_808001F8`; message hook | – | `SHOT` → C8 | – | reply 1 for `SHOT`, else 0 |
| C7 | `func_80800230`; C5 | local velocity y | velocity y −= 500 · dt; `move_actor` (0x500007); `MoveResult::HIT_WALL` → C8 | – | wall both ways |
| C8 | `func_80800294`; C5, C6, C7 | `kind_latch` | not latched: C12, the explosion script (`generic_presets::explosion_script`, `_fxgenlist_2`, through `ParticleWorld::create_from_script`), the sound; `kind_value` ≥ 4 → `start_shake_at` (0, 30, 0.9), `request_constant` (0, 2, 0.15); latch; delete | – | latch both ways; ids 3 / 4; [D] callers pass no actor (§7) |
| C9 | `func_80800354`; C12 | – | 8 particles (dust) at the position, the scale | – | – |
| C10 | `func_80800394`; C12 | – | the slot's emitter, the asset, a stream at the position with the scale, the emitter released to the slot | – | the three rows of `SHREDS` |
| C11 | `func_80800400`; C12 | – | one puff at the position | – | – |
| C12 | `func_80800440`; C8 | – | C10 × 3 (`SHREDS`), C11, C9 | – | [D] the C's `int` has no return |
| **§C** | | | | | |
| C14 | `chspotlight_entrypoint_0` | – | – | – | the descriptor |
| C15 | `func_8080000C_chspotlight`; first update | block, yaw, `target_yaw` | `light_position` := position; flag `BEATEN` or C24 finds no Mr. Patch → animation 5, (no light); else C23 → `light_position` := his position, yaw := `target_yaw` := yaw to him; variant < 0x34 → new light, radii, colour (ROM), position, unlit; else none; the two wobble angles and speeds (chance sign × 20..60), distance 525 | – | variant 0x33 / 0x34; found / not; chances |
| C16 | `func_80800210`; update | block, state | `keep_out_of_cylinder` (200 · scale, 0, 125 · scale, `KeepOutMask` 10); S 1: flag `ARRIVED` (variant 0x33) or `LIGHTS_ON` (others) → S 2, lit, the light lit; S 2: brightness + 0.06, over 1 → 1, S 3; else below 0.9 and chance 0.6 → the level × 0.25..0.5, unlit, otherwise lit; C22 at the level; S 3: C22 (1.0); S 4: yaw and pitch turn 60/s; facing in both → rest yaw, pitch 0, S 5; `_ => {}` | – | each S; brightness 0.94 → over 1, 0.89 / 0.91 |
| C17 | `func_8080047C`; C25 (`PRE_DRAW`) | – | standard pre-draw; bone 1's override (pitch + 90 as a rotation); part selector 1 := lit | – | lit both ways |
| C18 | `func_80800518`; draw | – | the drawn rotation's pitch 0; draw with the pre-draw message; the cone model with override 0 | **Draws** the model | [D] the C's `int` has no return |
| C19 | `func_80800580`; C22 | angles | angles += speed · dt; distance := Mr. Patch's `body_radius` × 1500 (R-other) | – | – |
| C20 | `func_80800600`; C22 | `light_position` | the point at the distance from the position to `target`, along the actor's pitch (negated) and yaw, added to the position; with a light: the colour lerp dark → bright by the level (ROM), the light's colour and position | – | level 0, 1; light none / some |
| C21 | `func_808006B8`; C22 | – | with a light: the ROM radii × Mr. Patch's `body_radius` (partner, R-other) | – | light none / some |
| C22 | `func_808007F4`; C16 | block, state, target angles | not C23 → S 4, target pitch 0, target yaw rest, unlit, brightness 0, the light off; else C19, `aim`, C20, C21 | – | tracking both ways |
| C23 | `func_808008A4`; C15, C22 | – | a partner and not `DEFLATED` | – | each case |
| C24 | `func_808008EC`; C15 | partner | `kit::find::nearest_to_point` (0x13C) → partner := his marker | – | found / not |
| C25 | `func_80800934`; message hook | – | `PRE_DRAW` → C17 | – | reply 1, else 0 |
| C26 | `func_80800730`; C22 | `target`, target angles | not `ALL_PATCHES_BURST`: `TARGET_STAND_POINT` (argument 4) to the partner → the reply vector into `target`; `LIGHTS_ON` → offset by the angles and the distance; the target pitch and yaw towards it; turn by 2 | – | flags both ways |

Exceptions: none. O5: none (the props and variants are read as the C
reads them).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| door: the door library's block | game state | 5a-1's (`door`) |
| balloon block 0 (4) | game state | `BalloonBomb` (T-B1) |
| balloon local | game state | `Motion` (R-motion; `velocity`; `impl KindState for Motion`, M4) |
| spotlight block 0 (0x3C) | game state | `Spotlight` (T-S2) |
| spotlight `target_pitch`, `target_yaw`, partner | game state | 4a's fields, 5-0's partner |
| the three descriptors, sounds, particle scripts, light radii and colours | initialised data | descriptors; `BalloonBombData`, `SpotlightData` |

Offsets checked (spotlight): light +0x00, target +0x04, light position
+0x10, rest yaw +0x1C, brightness +0x20, lit +0x24, wobble +0x28..+0x37,
distance +0x38.

## 4. Types

Declarations: `workers/p5/g5b8/src/mr_patch/{arena_door, balloon_bomb,
spotlight}.rs` (compiled).

- **T-B1 `BalloonBomb`** (`spin: f32`); **T-B2 `BalloonBombLocal`** =
  `Motion`; **T-B3 `BalloonBombData`**; `SHREDS` (asset, slot) × 3 (code
  literals, not ROM).
- **T-S1 `spotlight::states`**; `FIRST_UNLIT_VARIANT` 0x34,
  `EARLY_VARIANT` 0x33.
- **T-S2 `Spotlight`** (`light: Option<LightId>`, O1: the C's 0 is
  none); **T-S3 `SpotlightData`**.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chinflatablebossdoor_entrypoint_0` | `arena_door::arena_door_info`, `_entry` | ported | C1 |
| F2 | `func_8080000C_chinflatablebossdoor` | `arena_door::first_update` | ported | C2 |
| F3 | `chballoonbomb_entrypoint_0` | `balloon_bomb::balloon_bomb_info`, `_entry` | ported | C3 |
| F4 | `func_8080000C_chballoonbomb` | `first_update` | ported | C4 |
| F5 | `func_80800118_chballoonbomb` | `update` | ported | C5 |
| F6 | `func_808001F8_chballoonbomb` | `on_message` | ported | C6 |
| F7 | `func_80800230_chballoonbomb` | `fall` | ported | C7 |
| F8 | `func_80800294_chballoonbomb` | `burst` | ported | C8 |
| F9 | `func_80800354_chballoonbomb` | `burst_dust` | ported | C9 |
| F10 | `func_80800394_chballoonbomb` | `burst_shred(world, actor, asset, slot)` | ported | C10 |
| F11 | `func_80800400_chballoonbomb` | `burst_puff` | ported | C11 |
| F12 | `func_80800440_chballoonbomb` | `burst_shreds` | ported | C12 |
| F13 | `chspotlight_entrypoint_0` | `spotlight::spotlight_info`, `_entry` | ported | C14 |
| F14 | `func_8080000C_chspotlight` | `first_update` | ported | C15 |
| F15 | `func_80800210_chspotlight` | `update` | ported | C16 |
| F16 | `func_8080047C_chspotlight` | `pre_draw` | ported | C17 |
| F17 | `func_80800518_chspotlight` | `draw` | ported | C18 |
| F18 | `func_80800580_chspotlight` | `wobble` | ported | C19 |
| F19 | `func_80800600_chspotlight` | `place_light(world, actor, level)` | ported | C20 |
| F20 | `func_808006B8_chspotlight` | `set_radii` | ported | C21 |
| F21 | `func_80800730_chspotlight` | `aim` | ported | C26 |
| F22 | `func_808007F4_chspotlight` | `track(world, actor, level)` | ported | C22 |
| F23 | `func_808008A4_chspotlight` | `tracking -> bool` | ported | C23 |
| F24 | `func_808008EC_chspotlight` | `find_boss -> Option<ActorIndex>` | ported | C24 |
| F25 | `func_80800934_chspotlight` | `on_message` | ported | C25 |

25 originals, all ported.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|---|
| door 0x46E | `door::update` | `follow_path` (hook) | std (hook) | `None` | `None` | F2 | std | `door::on_message` | the door's |
| balloon 0x13D | F5 | `follow_path` (hook) | std (hook) | `None` | `Some(HandlersRef::DAMAGEABLE)` | F4 | std | F6 | `BalloonBomb` |
| spotlight 0x34D | F15 | `follow_path` (hook) | F17 | `None` | `None` | F14 | std | F25 | `Spotlight` |

### 6.2 Files

One file per mapping module; the balloon's burst helpers stay five
functions (the C's own cut; each is an entry, §6.8). Services (rule
19a, `mr_patch.md` §0.1): `MrPatchArenaDoorServices: DoorWorld`,
`BalloonBombServices: ActorWorld + ContentWorld`, `SpotlightServices:
ActorWorld + ContentWorld`, each with its bundle and blanket impl;
the spotlight reads Mr. Patch's `body_radius` through his module's view
(`pub(super)`).

## 7. Idioms

- C2 [D]: the open delay is passed as the bits of a float in an int
  argument (K&R); the port passes 0.8 seconds as 5a-1's
  `set_open_delay` takes it; the porter confirms from the assembly that
  the callee reads a float register.
- C8, C12 [D]: K&R calls without the balloon as argument; the port
  passes the balloon (the register holds it).
- The spotlight's light is optional (variants from 0x34 have none); the
  C tests the handle before each light call (C16, C20, C21, C22), the
  port matches on `Option<LightId>` at the same places.

## 8. Names

- N1 **wobble**: the two angles the spotlight adds to its aim.
- N2 **rest yaw**: the spotlight's yaw at spawn.
- N3 **shred**: one of the balloon's three burst streams.

## 9. For the specification and the adapter

- Stub results: flags `RETRY`, `MR_PATCH_BEATEN`, `ARRIVED`, `LIGHTS_ON`,
  `DEFLATED`, `ALL_PATCHES_BURST` both ways; the replay, the parade;
  `nearest_to_point` found / none; chance both ways;
  `CUTSCENE_STORAGE_ACTIVE` both ways; the control lock `NONE` / other.
- Bands: brightness 0.9 and 1.0; the balloon's scale 1.4; ids 8..0 at 4.
- `TARGET_STAND_POINT`'s reply vector from the partner's stub.

## 10. Considered and rejected

- **One function for the balloon's burst effects**: rejected; five
  originals with their own entries (§6.8).
- **A spotlight state for "no light"**: rejected; `Option<LightId>`
  (O1).

## 11. Open questions

- **Q-5b8-13 (this unit, against 4b-4's flag table and 4b).** The
  balloon stops (no spin, no fall, no growth) while flag 0x641 is set
  or `func_8008FF18` answers true; neither has a name in the plans read
  (0x641 is read nowhere else in the group). Options: (a) the owners
  name both; (b) a local constant by use. Recommendation: (a); planned
  as `balloon_bomb::HOLD_FLAG` (p) and the stand-in's call by its
  address until 4b names it.
  **Answered (2026-12-12, P2-26):** (a): the balloon's hold flag and
  test go into 4b's blocks as (P) (wave-4 change, part A's work item);
  4b's names win at port time; until then `HOLD_FLAG` and the
  stand-in's call by its address.
  *Plan check 5b-8:* both have main's names: 0x641 is
  `GameFlag::CUTSCENE_STORAGE_ACTIVE`, `func_8008FF18` is
  `main_player_control_lock() -> ControlLock` (the test: not
  `ControlLock::NONE`); `HOLD_FLAG` goes (C5).

## 12. Checks

- [x] The C of every function read in full; all 25 in §5 once.
- [x] Contract complete; stops and wraps "none" unless said.
- [x] Bands in §9.
- [x] Closed sets: states, variants (constants), the light (O1).
- [x] No values of initialised data; no quoted C.
- [x] `cargo check` passes.
- [ ] Not checked: the assembly of C2, C8, C12 ([D]).
