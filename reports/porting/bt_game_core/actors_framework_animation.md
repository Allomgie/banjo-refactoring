## Findings: bt_game_core::actors::framework::animation (from core2/1EDB4D0.c, 1EDDA60.c, 1EDD9C0.c; wave 4a, step K0-g1)

Specification: `verification/specs/bt_game_core/actors/framework/animation.toml`. Adapter: `port_tests/src/actors_framework_animation.rs`, oracle test `port_tests/tests/actors_framework_animation.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80102190` | `Actor::freeze_animation` | 400 | 0 | 0 | the behaviour word random, the flag both ways |
| `func_8010262C` | `bone_overrides_of` | 405 | 0 | 0 | no matrices / capacity 0 (no call), an existing list, a new one |
| `func_80104200` | `ActorAnimations::get` | 403 | 0 | 0 | handle 0, 1 and the last slot; every slot holds a controller |
| `func_80104268` | `ActorAnimations::acquire` | 401 | 0 | 0 | free chain, an empty chain (growth by ten slots), the pose cache of bt_render's controller_pool |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/animation.md` 6 (`animation/{pool,playback,posing,shared}.rs`) | the cut is made (K0-D had kept one file) | the mapping names the four child modules as targets in `integration/mapping_targets.toml`; on a scratch copy of the mapping with them `check_mapping.py tree` and `coverage` report 0 problems; the raw worktree's `tree` reports the four files until the targets are applied | `check_mapping.py tree` |
| `g1/animation.md` F12 (`func_80102394`) | not ported; a `deferred.toml` entry | the function reads the reply pointer as a table, which needs `ReplyRef::AnimationTable` in `messages.rs`, a shared file the step may not edit | the brief (shared files); `integration/pending_func_80102394.md` has the code |
| `g1/animation.md` F38 (`func_8010413C`) | the alias is on `KitState` itself, not on a field | the block `D_80136D10` is the list group 3's search returns as a `Vec` (`search_links.md`); the struct has no field for it | `search_links.md` C12, T-table |
| `g1/animation.md` F4 (`get`) | a slot without a controller answers `None` | the plan leaves it open; the pool's element is an `Option`; a slot in use always holds `Some` | the plan's T5 |
| `g1/animation.md` F6 (`acquire`) | the callback argument and the span flag of the old slot bytes are not kept | `func_8008B518` leaves them; nothing reads them before a setter writes them (\[A\]); the adapter keeps them | `animation.toml` header |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80102190` | plan unclear (the parameter's polarity) | the parameter clears the animates bit when non-zero, sets it otherwise: `freeze = clear`, as F35 says |
| `func_8010262C` | unverifiable (rendering) | the lookup, the existing list, the creation and the two setters in the plan's order; `func_800AE080` is called once and its block is used by the creation (the adapter keeps it) |
| `func_80104200`, `func_80104268` | unverifiable (the pool) | `freelist_at` for a non-zero handle; `freelist_next` then `func_8008B518(ctrl, 0)`, the handle stored through the argument last |
| `func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C` | [D] site | each returns the address of a static block (or, `func_80104124`, `D_80124400` itself) |
| `func_80102394` | [D] site | `uses_message` bit then `func_8010108C(actor, 0x99, 0)` and `func_80101080()`, else the descriptor's table |

### Findings

- **[Q]** `func_80102394` is not ported (`ReplyRef::AnimationTable` is needed in `messages.rs`): the coordinator
  adds the variant; the code is in `integration/pending_func_80102394.md`; a `deferred.toml` entry waits for it.
- **[A]** A slot without a controller (a free slot) answers `None` from `get`; the original answers the pointer of the
  element. A slot in use always holds a controller, and the callers hold the ids they were given.
- **[A]** The callback argument and the span flag of a recycled slot keep their old bytes in the original and are 0 and
  `false` in the port (nothing reads them before they are set); the adapter keeps the old bytes.
- **[G, latent]** `func_80104200` with a handle beyond the pool reads behind the block: the port panics ("animation handle
  N lies beyond the pool of M slots"), DEVIATIONS §1 (glitch candidate).
- **[E]** The four accessors of static blocks (`func_80104118`, `func_80104124`, `func_80104130`, `func_8010413C`) and the
  two route accessors (`func_801015B0`, `func_801015BC`, model_draw) are merged into fields of `BodyState` and `KitState`; they
  have no Rust function and no oracle entry. \[A\]: nothing else reads the raw storage.
- **[E]** The pool's growth is `FreeListPool::take_slot` (ten slots); the adapter lays the old and the new block out as the
  original's `heap_realloc` leaves them.
- **[D]** The accessors return addresses; `func_80102190` is a matching artifact for a bit set and clear (decomp notes).

### Deferred entries

None closed; one added (`func_80102394`, above).


## Step K1 (wave 4a)

Ported (all written from the plan and the C; **no oracle entry yet**, unit tests only for the pure helpers): `func_80104248` (`ActorAnimations::of_actor`), `func_801042B8` (`acquire_animation`), `func_801042D8` (`release_controller`), `func_80104328` (`release_animation`), `func_80101E14` (`has_passed`), `func_80101F64` (`animation_differs`), `func_80101BE0` (`load_animation`), `func_80101FDC` (`start_animation`), `func_80102424` (`play_animation`) and the K0-blocked `func_80102394` (`animation_table_of`, from the prepared draft, now with the variant on main). Helpers: `with_controller` (F10), `update_animation` (F11, the manager's per-frame call), `apply_entry_flags`.

C lookups: `func_80104248`, `func_80104328`, `func_80101BE0`, `func_80101F64`, `func_80101FDC`, `func_80102424` (plan unclear: the orders; the C and the plan agree). Note: `func_80101F64` compares the controller's index (`s16`) with the entry's `u16`; the port compares as `i32` of both, as C's promotion does.

**Bridge:** `PendingFramework::update_animation` and `release_animation` are **not** removed in this step (see the final report); `update_animation` and `release_animation` exist as the ports the manager will call.


## Step K1-c1 (wave 4a): oracle entries for the K1 functions

Specifications: `animation.toml` (TU `core2/1EDDA60.c`: `func_80104248`, `func_801042B8`, `func_801042D8`, `func_80104328` added) and the new `animation_playback.toml` (TU `core2/1EDB4D0.c`: `func_80102394`, `func_80101BE0`, `func_80101F64`, `func_80101FDC`, `func_80102424`, `func_80101E14`). Adapter `port_tests/src/actors_framework_animation.rs` (`SPECS` lists both), test `tests/actors_framework_animation.rs`.

| Original | Rust | Cases | Traps | Mismatches | Cases, traps, notes |
|---|---|---|---|---|---|
| `func_80104248` | `ActorAnimations::of_actor` | 400 | 0 | 0 | handle 0, 1, 8 and random in the pool |
| `func_801042B8` | `acquire_animation` | 400 | 0 | 0 | pool growth; the recycled slot keeps its callback argument and span flag |
| `func_801042D8` | `release_controller` | 403 | 0 | 0 | handles 0, 1, 8; the handle is cleared by the adapter |
| `func_80104328` | `release_animation` | 400 | 0 | 0 | |
| `func_80102394` | `animation_table_of` | 600 | 0 | 0 | descriptor table (nullable), message path (bit 19 of +0x78, bit 28 of +0x74), reply pointer nullable; the kind is a callback, the hook a callback |
| `func_80101BE0` | `load_animation` | 607 | 0 | 0 | index 0..3 and the specials 63, 64, 65 (the six low bits are stored, the entry is read with the whole index); entries with and without an animation; playback type 3 |
| `func_80101F64` | `animation_differs` | 607 | 0 | 0 | **mismatch found and fixed** (below) |
| `func_80101FDC` | `start_animation` | 607 | 0 | 0 | the pool's free chain may pass an in-use slot (random case): the adapter keeps the controller's bytes unless the call moved the link |
| `func_80102424` | `play_animation` | 607 | 0 | 0 | every flag alone and together (entries 0..3, 63..65); a controller without a table stops the original with a NULL read at the entry's flags: the adapter maps the port's panic to that stop text; the original's freed controller keeps the smooth-transition write made before the release (the adapter lays the block out so) |
| `func_80101E14` | `has_passed` | 607 | 0 | 0 | time 0, 0.5, 0.999, 1 |

### Mismatches found and fixed

- **`func_80101F64` (`animation_differs`)**: K1's draft compared the controller's *index* (`animation_index`, the one `start` plays) with the entry's animation. The original's `anctrl_getIndex` reads the *animation object's* id (`func_8008C0C0`), which is `AnimationController::animation_id`. Fixed in `animation/playback.rs` (81 of 607 cases differed before).

### C lookups (K1-c1)

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80101F64` | mismatch | `anctrl_getIndex(ctrl)` is `func_8008C0C0(ctrl + 0x1C)`, the animation object's id, not the controller's own index word |
| `anctrl_getIndex` | mismatch | returns `AssetId`; the oracle compares it with the entry's `u16` as `i32` of both (the layouts keep the ids in 0..5, so the signedness of `AssetId` is [A]) |
