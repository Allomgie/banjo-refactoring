# Plan: `actors::player::effects` — `shadow`, `freeze`, `feather_use` (from `core2/1E7F6A0.c` (9), `overlays/ch/1pfreeze.c`, `overlays/ch/usefeather.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

Three actor kinds that belong to the player's effects, each a descriptor
for the actor framework and its hooks:

- **The shadow** (`1E7F6A0.c`, the mapping's nine): an actor that follows
  its owner's position and floor and draws a blob or projected shadow
  (`bt_render::effects::shadow`) when allowed; the model spawns and
  despawns it (`model` C13, C11) and sets its scale and switch by marker.
- **The freeze** (`ch/1pfreeze.c`, actor 0x2C5): the block of ice of the
  multiplayer first-person game: it grows, holds, shatters; in the frozen
  player's own pane a screen tint instead.
- **The feather** (`ch/usefeather.c`, actors 0x26A and 0x26B): a red or
  gold feather that falls and drifts beside the player who spent one,
  sparkling while young, fading by its life.

Shape: the actor's data are typed views the framework hands out
(`ShadowFields`, `FreezeData`, `FeatherMotion`) through the bound traits;
the hooks are world functions over an `ActorIndex`; the descriptors are
`ActorInfo<W>` constructors.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps; draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_800A6DAC` (the shadow's draw hook) | the fields | the owner by slot (group 1's api), its model's drawn and shown bytes, the party's mode, the clockwork's case; then the owner's position and floor, the blob or the projected shadows (the list passed on) | – | owner present / absent; each test |
| C2 | `func_800A6EF4` (first update) | the fields | draw layer 5, scale one, `blocked` from the map list (S2), the special sequence, the mirror, multiplayer, two panes or more | the map list ends at -1 [O14] | each condition |
| C3 | `func_800A6FF0` (update) | the fields | the owner's position and floor; `blob` from `blocked`; `owner_drawn` from the model | – | – |
| C4 | `func_800A7088` (on remove), `func_800A70B0` | the owner's shadow link | the owner forgets its shadow (`func_800F7364`, group 1, which calls `model`'s `forget_shadow`); the marker's deletion | [D] `A7088` declared `int`, no `return`; `A70B0` declared without parameters, its caller's marker in `$a0` reaches the deletion: the port takes the marker | – |
| C5 | `func_800A70D0`, `A7108`, `A7130`; `model` | the fields by marker | the actor of the marker | `A7108` [D] no `return`, none read; the switch takes the argument's low bit [O1] | – |
| C6 | `func_800A7168` (`world::transit::entrances`) | – | – | the descriptor's draw hook is `ActorInfo::draw` (4a group 3's `DrawHook`, `g3/damage_targets.md`), set to F1 | – |
| C7 | `ch1pfreeze_entrypoint_0`, `func_8080000C`, `_14`, `_54`, `_14C`, `_294`, `_2D0`; the framework | `FreezeData`, the actor's state | first update (empty); on remove: before the shatter, `notify_unfrozen` (group 1); update: the fade in (then HOLDING), the fade out (then removed), the alpha; draw: in other panes the ice in three passes (the player's size per pass, the yaw), in the player's own pane the screen tint; message 4 shatters (reply 1), others reply 0 (`MessageHook`, stage F A4); the states' entries (the shatter's pieces, 4d `su/freezy`) | the fade divides by the duration: a duration of 0 with a timer of 0 is 0/0, which the console traps after the timer's store, while Rust yields NaN [category A, `PORTING_GUIDE` §6.1]; no writer stores a duration of 0. The alpha (a lerp of a fade in 0–1) is converted with `truncate_to_i32` and cannot stop | each state; own pane and other; messages 4 and another |
| C8 | `ch1pfreeze_entrypoint_1`; 4d | – | the spawn of 0x2C5 at the player, its data | – [O6: the marker returned] | – |
| C9 | `func_80800000_chusefeather` (update) | `FeatherMotion`, the actor | the frame's delta, the drift and the fall, the sparkles while young (the particles, the generator), the alpha by the life, the removal at the end | draws: the sparkles (three draws of the generator each, while the life is above 0.5); the alpha is `remap_clamped` into 0–255, then converted: no stop point | the life at its end; young and old |
| C10 | `chusefeather_entrypoint_0`, `_1`, `_2`, `_3`; 4d, `world::transit::entrances` | – | `_1`: outside multiplayer, a push through 4a group 2's `DeferredWorld` (`_chbaddiesetup_entrypoint_2`) of `_0` (a `DeferredHook`) with the words [player, actor id]; `_0`: the side from one draw of the generator (above 0.5), the spawn beside the player (position, yaw; the yaw's conversion of the offset plus the yaw cannot stop), the motion's start | the deferred function is a hook word [O5 evidence: the only spawn path] | red (0) and gold; multiplayer |

Exceptions: O6 — C8 returns the marker. O7: none (the three kinds share
no block).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the shadow actor's fields (flag bits in the actor record) | game state (the framework's record) | `ShadowFields` (T1), O3: the bits named |
| `D_8011A2E0` (maps without a projected shadow) | initialised data | `ShadowTables` in S2 (T2) |
| `D_8011A3A0`, `D_80800420_ch1pfreeze`, the feathers' descriptors | initialised data (descriptors with function pointers) | `shadow_info`, `freeze_info`, `red_feather_info`, `gold_feather_info` (code, R-4.3) |
| the freeze actor's data block (0x20) | game state | `FreezeData` (T3) |
| the feather's data words and life | game state | `FeatherMotion` (T5) |
| `D_80800340_chusefeather` (the sparkles' particle script) | initialised data | `EffectsData::sparkle_script` (S2) |

## 4. Types (ids T…)

- **T1 `ShadowFields`**: `position: Vec3`, `floor_height`, `scale: f32`,
  `blob`, `enabled`, `owner_drawn`, `blocked: bool` [O1, O3], `owner: u16`
  (nine bits).
- **T2 `ShadowTables { blob_only_maps: Vec<i16> }`**.
- **T3 `FreezeData`**: `player: u32`, `tint: [f32; 3]`, `alpha: i32`,
  `timer`, `duration`, `fade: f32`.
- **T4 `FreezeState(i32)`** [O2]: `GROWING` 2, `HOLDING` 3, `SHATTERING` 4.
- **T5 `FeatherMotion { fall_speed, drift_speed, life: f32 }`**.
- Bounds (stand-ins of the framework's actor world, 4a): `ShadowBounds`,
  `FreezeBounds`, `FeatherBounds` with the accessors of the typed views
  and the group 1 queries by slot; `EffectActorWorld` (`up.rs`);
  `FeatherBounds` adds 4a group 2's `DeferredWorld`.
- Hooks: stage F's `ActorHook<W>`, `MessageHook<W>` (with `Message`);
  4a group 3's `DrawHook<W> = fn(&mut W, ActorIndex, &mut DisplayList)`
  (a stand-in in `up.rs` until the field is in the snapshot); 4a group
  2's `DeferredHook<W> = fn(&mut W, &[u32])`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800A6DAC` | `draw_shadow(world, actor, list)` | ported (`DrawHook`) | C1 | fixed |
| F2 | `func_800A6EF4` | `init_shadow(world, actor)` | ported (first update) | C2 | fixed |
| F3 | `func_800A6FF0` | `update_shadow(world, actor)` | ported | C3 | fixed |
| F4 | `func_800A7088`, `func_800A70B0` | `remove_shadow(world, actor)`, `despawn_shadow(world, marker)` | ported | C4 | fixed |
| F5 | `func_800A70D0`, `A7108`, `A7130` | `set_shadow_owner(…, marker, owner)`, `set_shadow_scale(…, marker, scale)`, `set_shadow_enabled(…, marker, i32)` | ported | C5 | fixed |
| F6 | `func_800A7168` | `shadow_info() -> ActorInfo<W>` (`draw: Some(draw_shadow)`) | ported | C6 | fixed |
| F7 | `ch1pfreeze_entrypoint_0`, `func_8080000C_ch1pfreeze`, `_14`, `_54`, `_14C`, `_294`, `_2D0` | `freeze_info`, private `first_update` (empty), `on_remove`, `update`, `draw` (`DrawHook`), `on_message(world, actor, Message, i32) -> i32` (`MessageHook`), `enter_state` | ported | C7 | fixed |
| F8 | `ch1pfreeze_entrypoint_1` | `freeze_player(world, player: u32) -> MarkerId` (EW, new) | ported | C8 | fixed |
| F9 | `func_80800000_chusefeather` | private `update(world, actor)` | ported | C9 | fixed |
| F10 | `chusefeather_entrypoint_0`, `_1`, `_2`, `_3` | `spawn_feather(world, words: &[u32])` (`DeferredHook`), `use_feather(world, player, kind)` (EW, new), `red_feather_info`, `gold_feather_info` | ported | C10 | fixed |

22 originals: 22 ported. None dropped.

## 6. The cut

Three files in `effects/`: `shadow.rs` (a leaf), `freeze.rs`,
`feather_use.rs` (the mapping's modules). The shadow's drawing helpers
are `bt_render::effects::shadow` (outside the group; reached through
`draw_blob_shadow`, `draw_projected_shadows`). All functions are short;
C7's draw (about 50 lines) loops over three passes.

## 7. Idioms

- The actor's data are reached through the bound's accessor each time
  (`world.freeze_data_mut(actor)`), never held across a world call.
- The descriptors are constructors returning `ActorInfo<W>` with the
  hooks as `fn` items (R-4.3: a table of function pointers is code).
- C10's deferred spawn pushes `spawn_feather` with the words [player,
  actor id] through `DeferredWorld`; `spawn_feather` reads them back in
  that order.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the shadow's flag bits (+0x64 bit 20, +0x65 bit 0, +0x74 bits 29, 30, +0x76) | `blob`, `enabled`, `blocked`, `owner_drawn`, `owner` |
| the freeze's data block | `FreezeData` (`player`, `tint`, `alpha`, `timer`, `duration`, `fade`) |
| the feather's words 1, 3 and +0x58 | `fall_speed`, `drift_speed`, `life` |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: one actor of each kind with its record; the owner player; S2;
  the generator's seed.
- Run for real: the generator (the feather's side and sparkles), the
  remaps, 4a group 2's deferred push (C10).
- Stubs: the framework's calls (spawn, remove, state, scale, alpha),
  group 1's queries by slot, the drawing of `bt_render` (the blob and
  projected shadows, the actor's model, the screen tint; the call log,
  Q-4c5-18 (a)), the shatter (4d), the particles.
- The hooks are the cases' entry points; `on_message` with message 4 and
  another; `spawn_feather` with its two words.
- Thresholds: C7's and C9's timers at their ends; C2's map list.
- C7's duration of 0: outside the specification's domain (no writer
  stores it); a unit test shows the NaN path (category A).

## 10. Considered and rejected

- **The shadow's fields as raw flag words:** O3 names the bits; the
  framework's record keeps them, the view converts.
- **The feather spawned at once:** the original defers it to the setup's
  time; the order of actors is observable.

## 11. Open questions (this unit's)

None. Q-4c5-16 is withdrawn (**Settled (2026-11-18, P3-01):** withdrawn; nothing to decide): 4a group 3 plans `ActorInfo::draw:
Option<DrawHook<W>>` at +0x14 (`g3/damage_targets.md`); the shadow's and
the freeze's descriptors set it. The draws' verification: Q-4c5-18
(`animation.md`).

## 12. Checks

- [x] The C of all 22 functions read in full; each once in §5.
- [x] Stop points: none in Rust (C7's 0/0 is category A; C9's alpha is
      clamped by the remap); wraps: C5's bit.
- [x] Thresholds: C2, C7, C9 (§9).
- [x] Pointers into tables: the map list [O14]; the deferred spawn's
      hook word [O5 evidence].
- [x] Flags and closed sets: O1, O2, O3.
- [x] No `&mut` output (C8 returns).
- [x] Grep: `ActorInfo`, `ActorIndex`, `MarkerId` in
      `bt_game_core::actors::framework` (used); no shadow, freeze or
      feather type.
- [x] Declarations compile.
- [ ] Not checked: the framework's plan for the actor's typed data views
      (the bound's accessors are stand-ins).
