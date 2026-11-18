# Plan: `bt_game_core::world::scene::lens_flare` (from `ch/lensflare.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-40 to Q-4dL7-43.

## 1. Summary

The sun's lens flare. The scene asks whether the current map has a
flare (the map is in the flare table and has a sky, which is always
true); the auto-spawn then spawns the flare actor. Its first update
finds the map's row (or marks the actor for deletion) and starts hidden;
message 0x95 registers an occlusion probe; its draw moves the probe to
the sun's point (point 4 of sky layer 0), eases the fade towards the
sun's distance from the screen's centre while the probe sees it (or
towards hidden), and while shown draws the map's glare tint and the
flare's elements (one sprite asset) along the line from the sun through
the screen's centre. Shape: an actor kind of `world::scene` (K2: the
descriptor, private hooks over the kind's local block, R-local) and a
free query reached through `SceneWorld::map_has_lens_flare` (4b-1). The
flare table is ROM content, the leaf's state `FlareTable`, a field of
`Scene` (Q-4dL7-7).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chlensflare_entrypoint_0` (`SceneWorld::map_has_lens_flare`; the auto-spawn) | r the table's maps until −1 | `current_map`; `map_has_sky` (`sky.md` C5) first | none | 1 when the map has a row (and a sky); else 0 | none | – | `D_808008F0_chlensflare` (rom) | – |
| C2 | `_1` (the kinds' table) | – | – (update: the standard alternative update `func_80105834`; draw C4; first update C3; spawn: the standard `func_80107C2C`; message C5) | none | the descriptor's address | none | – | K2 | – |
| C3 | `func_80800084_chlensflare` (first update +0x34) | w `index` (the row of the current map), then `fade` (the hidden value); no row: the actor marked for deletion, nothing written | `current_map`; `mark_for_deletion(actor)` | none | – | none | – | the local block | – |
| C4 | `func_808000FC_chlensflare` (draw +0x14) | rw `fade`; r `index`, the probe, lifecycle bit 20; w lifecycle bit 20 (cleared at the end of a full draw) | `sky_point(0, 4)` (none: return); `set_probe_position`; `probe_visibility` (1 or bit 20: the visible branch; `abs` twice); the hidden branch may return; then `unproject(mirrored screen point)`; the axis (`sub`); the glare row (the list's terminator): its colour ≠ 0 → `set_int`, `draw_screen_tint(gfx, alpha, colour)`; `set_sprite_combine_mode(0)`, `set_sprite_colour` (the first element's), `begin_sprites(gfx, cached_asset(FLARE_SPRITE))`; per element: `set_sprite_colour`, the scale vector, the position (copy, `add_scaled`), `camera_position`, `sub`, `length_squared`, beyond `FAR_SQUARED`: `set_length(FAR)`, `add`; kind 1: `set_sprite_roll(0)`, kind 2: `set_sprite_roll(45)`, then `draw_sprite(gfx, 0, 0, position, scale, alpha)`; kind 3: `draw_sprite(gfx, 1, …)`; `end_sprites(gfx)` | the alphas' truncations (X1; unreachable: fade in 0..=1, alpha ≤ 255) | – | none | – | `D_808008F4_chlensflare` (rom, O14) | – |
| C5 | `func_80800634_chlensflare` (message +0x40) | 0x95: w the probe (`new_occlusion_probe(0)`), 1; others 0 | `new_occlusion_probe` | none | 0, 1 | none | every message | – | the argument |

**Exceptions.** None (O6, O7, O9). C4 writes `fade` before its calls as
the original; its helpers return what they compute and C4 stores it in
the original's place (the fade is stored on each branch before the
returns).

**[D] forms.**

- C4's mapping partial follows the asm with dead locals; the vector
  steps were checked against the asm's field accesses (the local block's
  +0x24, +0x34, the actor's +0x50 and bit 20 of +0x64).
- C4's glare alpha and element alphas are `alpha · (1 − fade)` truncated
  to an `i32`; an element alpha equal to the one before is raised by 1
  (the original's anti-repeat; the first comparison is with 0).
- Kind 3 keeps the roll the last kind 1 or 2 set (the original sets
  none).

**G rows.** None: every read is guarded (C3's search ends at −1; C4's
lists end with their terminator row).

## 3. State (ids T)

- `FlareTable` (T1): the leaf's state, ROM content, a field of `Scene`
  (demand on 4b-1, Q-4dL7-7).
- Per actor (R-local; 4a's actor table): the local block `FlareLocal`
  (T4: +0x24 `index`, +0x34 `fade`; the block's other bytes are not read:
  O10); the actor's byte +0x50 (the probe; 4a's `unknown_50`, Q-4dL7-41);
  lifecycle bit 20 (4a's `LifecycleFlags`, Q-4dL7-41).

## 4. Types (ids T)

```rust
pub struct FlareTable { pub maps: Vec<FlareMap> }   // D_808008F0 (rom), terminator dropped
pub struct FlareMap { pub map: i32, pub elements: Vec<FlareElement> }  // O14
pub struct FlareElement {                            // 16 bytes
    pub colour: [u8; 3], pub alpha: u8,
    pub scale: f32, pub offset: f32, pub kind: u8,  // kind 0: the glare row, last
}
pub struct FlareLocal { pub index: i32, pub fade: f32 }   // R-local
```

- T1 to T3 [fixed]; the glare row stays the list's last element (C4
  reads it as the terminator).
- T4 [preferred] (R-local; 4a's `KindStates` access, as L9's kinds).
- Code constants [fixed] (the TU's late rodata and literals; named, the
  plan does not restate them): `SCREEN_CENTRE` (the two coordinates of
  the fade's distance), `SCREEN_SIZE` (the mirror), `FADE_SCALE` (the
  divisor), `FADE_RATE` (the factor per frame), `HIDDEN` (the start and
  the hidden value), `FAR_SQUARED`, `FAR`, `FLARE_SPRITE` (the sprite
  asset id), `PROBE_MESSAGE` (0x95, `Message`).

Catalogue: `FlareTable`, `FlareMap`, `FlareElement`, `FlareLocal`, the
constants above.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chlensflare_entrypoint_0` | `map_has_lens_flare<W: SceneState + ManagerWorld>(world) -> bool`; `SceneWorld::map_has_lens_flare` (4b F21); helper `FlareTable::index_of(&self, map: MapId) -> Option<usize>` (shared with F3) | ported | C1 | fixed |
| F2 | `chlensflare_entrypoint_1` + descriptor | `lens_flare_info<W: FlareEnv>() -> ActorInfo<W>` (and L9's `KindEntry` form if the kinds' table wants it) | ported (K2) | C2 | fixed |
| F3 | `func_80800084_chlensflare` | `fn flare_first_update<W: FlareEnv>(world, actor: ActorIndex)` (private hook) | ported | C3 | fixed |
| F4 | `func_808000FC_chlensflare` | `fn flare_draw<W: FlareEnv>(world, actor, gfx: &mut DisplayList)` (private hook); helpers `fn flare_fade<W>(world, actor) -> Option<(f32, Vec3, [f32; 2])>` (the sun, the probe, the fade: the first 40 lines), `fn draw_flare_elements<W>(world, gfx, elements, fade, sun, axis)` (the element loop) | ported, split (102 lines) | C4 | fixed |
| F5 | `func_80800634_chlensflare` | `fn flare_on_message<W: FlareEnv>(world, actor, message: Message, argument: i32) -> i32` (private hook) | ported | C5 | fixed |

`FlareEnv` [preferred]: `ActorWorld + SceneState + SceneWorld +
ManagerWorld + ModelWorld` + `OcclusionWorld` (4a's
`bt_render::occlusion`), `ViewWorld`, `SpriteWorld`, the screen tint
(`bt_render::effects`) and the kind's state access (stand-ins in the
scratch crate). Every function once: 5 ported, F4 split into three.

## 6. The cut

One unit (5 functions, 153 lines).

## 7. Idioms

- F4 = `flare_fade` (returns `None` where the original returns early,
  after storing the fade), the glare, the sprite batch set-up, then
  `draw_flare_elements`, then bit 20 cleared. The batch's begin and end
  stay in F4 (one pair per draw).
- The fade's two branches keep the original's comparisons (`<` both
  ways, the stored and the returned value as the original picks them).
- The elements are a slice of the row; the glare row is
  `elements.last()` (the terminator).
- `map_has_sky` is asked before the table (the call order).

## 8. Names (ids N)

N1 (4b's): `map_has_lens_flare`. N2 (P): `lens_flare_info`,
`flare_first_update`, `flare_draw`, `flare_fade`, `draw_flare_elements`,
`flare_on_message`, the types and constants of §4.

## 9. For the specification and the adapter

- `overlay = "chlensflare"`; the table and the element lists `[[rom]]`;
  the actor as an `Actor*` object with the local block, +0x50 and the
  flag word +0x64.
- Stubs: `sky_point` (with and without a point), the probe (visible,
  hidden; bit 20 set and clear), `unproject`, the camera position (near
  and beyond `FAR`), the sprite calls (logged), the screen tint; maps
  with rows, without, and the first update's deletion.
- C4 needs several frames per case (the fade eases): a sequence of
  probe answers per case.

## 10. Considered and rejected

- **Moving the element drawing to `bt_render::effects`** (the mapping's
  open design choice): the draw reads the scene's sky and the kind's
  block; one place for the flare; the sprite calls are `bt_render`'s
  already.
- **Keeping the table's terminator row:** C1 and C3 stop at it; a
  `Vec` without it and `index_of` say the same.

## 11. Open questions

- **Q-4dL7-40 (the auto-spawn's call).** `chlensflare_entrypoint_0` is
  called by `actors::framework::auto_spawn` (`su/autobaddies`) through
  `SceneWorld::map_has_lens_flare` (4b-1's name).
  **Answered (2026-11-18, P2-138):** accepted: the lens flare through `SceneWorld`.
- **Q-4dL7-41 (against 4a: the actor's byte +0x50 and bit 20 of
  +0x64).** The flare keeps its probe in the actor's byte +0x50 (inside
  4a's placeholder `unknown_50`) and reads and clears lifecycle bit 20.
  Demand on 4a: name both (R-bit for bit 20); proposed: `probe: u8` as a
  kind's view of the byte and `LifecycleFlags::bit_20` (P).
  **Settled (2026-11-18, P3-19):** §E, Q-5c6-7 (a): 4a's neutral accessor per storage field (the byte +0x50; lifecycle bit 20 is `kind_latch`), wrapped by the flare in private views (`probe` and its bit).
- **Q-4dL7-42 (the probe's slot).** `new_occlusion_probe(0)`: the
  argument is the original's literal; 4a's `register` names it: 4a's
  `OcclusionWorld::register(0)`.
  **Answered (2026-11-18, P2-138):** accepted: `new_occlusion_probe(0)` as 4a's `register`.
- **Q-4dL7-43 (G-L7-14's effect).** With "has a sky" always true, the
  flare appears on every map of its own table; nothing to decide here
  (Q-4dL7-37 decides).
  **Settled (2026-11-18, P3-26):** the note stands; Q-4dL7-37 (P1-23) reproduces the always-true test.

## 12. Checks

- [x] Every function once (5); the descriptor's hooks read from the
  data's references (names only).
- [x] O5: the actor from the framework; the message from the sender;
  the elements from the table.
- [x] Declarations compile (`src/lens_flare.rs`).
- [ ] Not checked: 4a's names for the probe calls and the sprite batch
  (Q-4dL7-28's rule); the auto-spawn's caller side.
