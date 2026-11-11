## Findings: bt_render::particles::{flame, weather::leaves, weather::rain} (from overlays/su/flamefx.c, overlays/fx/leaves.c, overlays/fx/rain.c)

**Ported**: 8 of the 9 functions of `overlays/su/flamefx.c` (the mapping counts 9; `suflamefx_entrypoint_0` is a K&R definition the dossier and the skeleton miss, the brief said 8), all 10 of `overlays/fx/leaves.c`, all 12 of `overlays/fx/rain.c`: 30 ported, 1 deferred. `suflamefx_entrypoint_3` (the draw) is in the deferred fragment: it writes commands through the sprite renderer, which is ported and runs for real, but the oracle's world for it (the renderer's settings block, a view, the matrix stack and pool) was not built in this unit.

**Shape.** `FlameParticles` is a component the caller owns; the actor framework's local data (`func_80100074`, `func_80100094`) is the trait `ActorComponents`. Leaves and rain are objects (`LeafEmitter`, `RainSystem`) whose methods are the overlay's entry points; the dispatcher keeps handles and reaches them through `WeatherOverlays` (glue not part of this unit). The vector of `core2/vector.c` is a `SlotVector<T>` (a block of slots) in `leaves.rs`, used by `rain.rs` too. The rain reaches the sound sources through a trait with plain numbers (bt_render does not depend on bt_audio); the oracle answers those calls with stubs, because a world of sources does not fit a case about drops (the sources have their own unit).

**Foundation additions**: none (the functions write no command). Changes to shared code of the port: `particles.rs` (the `flame` module and two table rows), `particles/weather.rs` (the two `mod` lines and a sentence in the module doc), nothing else.

**Verification** (specs `verification/specs/bt_render/particles/flame.toml`, `weather/leaves.toml`, `weather/rain.toml`; adapter `port_tests/src/render_particle_effects.rs`, test `tests/render_particle_effects.rs`; 0 mismatches, 0 undefined in every entry). Kind confirmed as `snapshot` where the mapping said `command_list`: the ported functions write no command; the draws of leaves and rain hand each element to the model renderer (`func_800DE448`, a stub whose arguments are compared); a callee that writes into the list on the original's side is a stub here, which is a finding, not something modelled. The vectors hold pointers into themselves, which the generator cannot build, so the test replaces the emitter's vector by a populated one (`populate`: empty, one below the maximum, full, and in between; random bytes in the slots past the live count) for the functions that touch it, as `bt_core::time` does for its queue.

| Function | Entries | Cases (each) | Traps | Mismatches |
|---|---|---|---|---|
| `suflamefx_entrypoint_0` / `_1` create / free | 1 / 1 | 500 | 0 | 0 |
| `suflamefx_entrypoint_2` update | 3 (3 particles fixed / cycling, 15 fixed) | 500 | 0 | 0 |
| `_4`, `_6` stop, shrink rate | 1 / 1 | 500 | 0 | 0 |
| `_5` rise range | 1 | 621 | 79 (float to int) | 0 |
| `_7` start | 4 (3 and 15 particles, fixed / cycling) | 530 to 560 | 0 | 0 |
| `func_80800428_suflamefx` spawn | 1 | 500 | 0 | 0 |
| leaves `func_80800000` spawn | 2 (open ground, ground below) | 1500 | 0 | 0 |
| leaves `func_80800288`, `_5`, `_6`, `_4` | 1 each | 500 | 0 | 0 |
| leaves `_0`, `_1`, `_2`, `_3` clear, draw, finished, free | 1 each | 1500 | 0 | 0 |
| leaves `_7` update | 3 (open ground, ground below, held back) | 1500 | 0 | 0 |
| rain `func_80800000` spawn | 2 | 1500 | 0 | 0 |
| rain `func_808001E8`, `_3`, `_6`, `_7`, `_8`, `_5` | 1 each | 500 to 1125 | 0 | 0 |
| rain `_0`, `_1`, `_2`, `_4` | 1 each | 1500 | 0 | 0 |
| rain `_9` update | 3 (source 7, source 0 + ground, held back) | 1500 | 0 | 0 |

**What the oracle showed (all fixed or recorded):**
- `suflamefx_entrypoint_5`: the compiler converts both floats before it stores either; a stop of the second conversion leaves `rise_min` as it was. The first port stored the minimum first (36 of 621 cases differed).
- `RainSystem::free`: the original clears the sound byte of the block before it frees it; the case's object shows it, the adapter writes it (the freed block is not part of the port).
- `fxleaves_entrypoint_2` falls off its end with mode 1; the register holds 0, as the port returns.
- With the B-10 special values on, `FlameParticles::update`, `start` and `spawn_particle` differ for a position component just above the smallest normal float (the yaw of `func_800F1DF4`, as listed in DEVIATIONS section 5): switched off for these three entries with the reason in the specification. Leaves and rain have no B-10 case.

**Findings**
- **[G, reachable]** a new leaf or drop does not write its state byte; it inherits the byte of its slot (reproduced; the vector is a block of slots). Row in the deviations fragment.
- **[G, reachable in principle]** rain: source 0 means none, so a full pool makes every update allocate again (reproduced).
- **[G, latent]** rain: the phase byte indexes the phase lengths unchecked (port panics); flame: the count byte is not compared with the block's size (port panics).
- **[D]** `suflamefx_entrypoint_0` missing from dossier and skeleton; `fxleaves_entrypoint_2` no return on one path; `int` functions without return; `func_800C316C` called with the integer `0x40A00000` (reads as 5.0); `func_800C2FDC` called with three arguments; `func_800E3958` called and never read; component passed as `u8 *`, `s32 *`, `Actor *`. Rows in the decomp-notes fragment.
- **[E]** the vector is a `SlotVector` with the elements' padding bytes in the slot, so that the block after an erase is the original's; a new emitter or rain system has its block zeroed except the written fields (the heap block of the original holds whatever was there; the phase fields are read only after `fxrain_entrypoint_6`).
- **[E]** the three models of a leaf cycle through the ids kept in the emitter (as the original keeps them); `LeafMode` and `RainMode` keep any stored value.
- **[A]** growth of the vector (`+5` slots) is not ported: `push_back` panics on a full vector; the oracle keeps the capacity at least the maximum count, which the game's creations guarantee.
- **[A]** the check index of the rain is a byte that never reaches 256 (at most 30 drops); a negative check index of the leaves is not reachable.
- **[A]** the model asset: the stub hands out one object for every asset id (the runner has no stub keyed by value), so the four leaf models are the same bytes in the oracle; the ids themselves are compared in the log. The model renderer, the camera getters, the held-back test, the player position and the sound sources are stubs.
- **[A]** the floats of the draw (`1.0` scale, NULL rotation and fourth argument for the rain) are compared as stub arguments.
- **[Q]** whether `suflamefx_entrypoint_3` should get its oracle world in this adapter or wait for a shared helper of the sprite renderer's adapter (private functions in `render_sprite.rs`).

**Mutation check** (driver `workers/w7/scripts/mutate.py`: one textual change at a time in `flame.rs`, `leaves.rs` and `rain.rs`, each run against the whole specification of its module; baseline green before; sources touched and rebuilt for every mutant). 149 mutants: comparisons and boundaries, constants, loop bounds, writes and call orders of the three modules, the vector (`erase` unordered, a stale slot overwritten), the sound calls and their constants, the cycle of the rain.
- First pass: 133 caught, 16 survived. These were gaps of the first specification; 13 are closed and rerun, all caught: the limit of the still test (`<=` at squared speed 25: the test now puts the movement exactly on (5, 0, 0)), the removal limits (`<=` at the lowest height, the distance limits 1320 and 2200 and `>=`: new entries called `boundaries` put an element exactly on each limit, for a player or camera at the origin), the end of a phase (`<` when the time reaches the length: the boundary entry sets the time to 0 and the length to the time step), the nine tenths of the ramp down (new entry `is_raining (ramp down)` with a time of 0.9 of the length), and the drawn byte (`as u8` against a flag: the draw entries answer 258 and 0).
- Survivors left, 3. **`ground distance <=`** in the leaves (600) and the rain (1000): the distance is a random float that equals the limit with a probability near zero; the oracle cannot hit it (category A). **`interval floor <`** in the rain: when the interval equals 0.01 the assignment writes 0.01, so the mutant is equivalent.
- The mutant that stores the minimum of the rise range before it converts the maximum is caught by the 79 trap cases; that order was the one the oracle corrected.

