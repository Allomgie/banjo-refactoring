# Port report: `subsystems::effects::fire` (L5)

## Wave 4d unit l5/fire — the fire, its sound limiter, the flamer and the static torch

Worker w6, session W4_P02. Status: **34 of 34 functions ported and verified** (the 34 originals of `overlays/ch/fire/fx.c`
(15), `overlays/ch/flamer.c` (12) and `overlays/ch/statictor.c` (7); the plan's F1 to F35, F16 being the helper
`age_flames`, which is not an original). Port in `crates/bt-game-core/src/subsystems/effects/fire.rs` (types, traits,
shared helpers) and `fire/{fire,limiter,flamer,static_torch}.rs`; unit tests in `fire/tests.rs` (28) with `fire/test_world.rs`.
Every function carries its `#[doc(alias)]`.

### Findings and function table

| Original | Rust item |
|---|---|
| `chfirefx_entrypoint_0` / `_1` | `fire::fire_entry` / `limiter::fire_sound_limiter_entry` |
| `func_80800018_chfirefx` | `fire::fire_first_update` |
| `chfirefx_entrypoint_2` | `fire::init_fire` |
| `chfirefx_entrypoint_3` | `fire::update_fire` |
| `chfirefx_entrypoint_4` | `fire::draw_fire` |
| `chfirefx_entrypoint_5` | `fire::fire_on_message` |
| `chfirefx_entrypoint_6` | `fire::set_fire_sound_range` |
| `func_80800884_chfirefx` | `fire::spawn_fire_flames` |
| `func_80800AA8_chfirefx` | `fire::update_fire_sound` |
| `func_80800C18_chfirefx` | `fire::update_fire_light` |
| `func_80800E9C_chfirefx` | `fire::route_fire_sound` |
| `func_80800F00_chfirefx` / `func_80800F7C_chfirefx` | `limiter::limiter_first_update` / `limiter_update` |
| `func_8080116C_chfirefx` | `limiter::register_with_limiter` |
| `chflamer_entrypoint_0` | `flamer::flamer_entry` |
| `chflamer_entrypoint_1` | `flamer::set_on_fire` |
| `chflamer_entrypoint_2` | `flamer::spawn_flamer` |
| `func_8080000C_chflamer` | `flamer::flamer_first_update` |
| `func_80800050_chflamer` | `flamer::flamer_update` |
| `func_80800434_chflamer` | `flamer::flamer_draw` |
| `func_80800594_chflamer` | `flamer::flamer_on_message` |
| `func_80800738_chflamer` | `flamer::extinguish` |
| `func_808007A8_chflamer` | `flamer::spawn_flamer_flames` |
| `func_808008C0_chflamer` | `flamer::add_flamer_flame` |
| `func_8080098C_chflamer` | `flamer::update_flamer_sound` |
| `func_808009C0_chflamer` | `flamer::update_flamer_light` |
| `chstatictorch_entrypoint_0` | `static_torch::static_torch_entry` |
| `func_80800000_chstatictorch` | `static_torch::torch_draw` |
| `func_80800090_chstatictorch` | `static_torch::torch_update` |
| `func_808000E4_chstatictorch` | `static_torch::torch_first_update` |
| `func_808000EC_chstatictorch` | `static_torch::torch_remove` |
| `func_80800140_chstatictorch` | `static_torch::update_torch_sound` |
| `func_80800180_chstatictorch` | `static_torch::torch_on_message` |
| (F16, helper) | `age_flames` |

Design. The fire, the flamer and the torch are R-objects with data blocks. The unit declares its own narrow traits,
one method per original callee: `FireBlocks` (typed block access), `FireServices`, `FlamerServices`, `TorchServices`
and the `*Bounds` supertraits with blanket impls; the descriptors are generic getters (`fire_entry::<W>()`). The
random generator, the frame time, the vector maths, the data-block lookup (`func_80100094` over the handle table) and
the actor links (`subaddielink_entrypoint_0..4`) run for real in the oracle; the rest is stubbed and the order of its
calls compared. `FireState` and `FlamerState` hold the flames as a `Vec` (the count is its length).

Findings of the unit:

- **The ageing leaves residue behind the count.** The original removes a flame by copying the last flame over it and
  lowering the count, so the slots behind the count keep stale data (the moved-from last flame, or the aged copy when
  the removed one was the last). The oracle compares the whole block, so `age_flames` returns those `(slot, flame)`
  pairs (`#[must_use]`), stored in `FireState::retired` / `FlamerState::retired` and written back by the adapter
  behind the count. The game never reads them (the count bounds every read); the port keeps them for the comparison only.
- **The flame's unused halfword (+14) moves with a struct copy** in the original, so it is not zero after a removal.
  The port has no such field; the fx test zeroes the halfword on both sides for `update_fire` (`forget_flame_padding`).
- **`add_flamer_flame` makes its caller's point relative in place** (it subtracts the actor's position from the vector
  it was handed). The port takes `&mut Vec3`; `spawn_flamer_flames` iterates `iter_mut()`, so later readers of the
  point see the relative value as in the original. The early return leaves the point as it was.
- **The torch's flame is the bt_render flame (`_suflamefx_*`)**: the torch only decides when to start, update, draw
  and free it; its sound table (`D_80800230`) is ROM content of the world.
- **The flamer's state 3** tests `count == 0` nested inside `timer <= 0` (unit test), and `extinguish` re-fetches the
  victim from the link as the original does.
- **The first oracle rounds were blind to every stub with a drawn answer.** `decode_case` leaves stub values at zero and
  the populate steps of the fx and flamer tests (which place blocks, links and handed-out objects themselves) did not
  call `stub_outputs`, so each `random` and `random_bool` stub answered 0 (visibility, light handles, sound sources,
  the fader's result, the volume's point counts). The first mutation round (w6-0001, 415 mutants: 334 caught, 25
  caught-unit, 55 survived, 1 build-error) showed it: the whole draw path and the light and sound branches survived.
  The populate steps now start with `stub_outputs`; the allocation's handed-out block is filled with random leftovers
  (the original must set every field it keeps), the limit, the limiter's count and the flamer's timer reach below
  zero, and flamer points sit on both sides of the push bound (distance squared 1600). That found the flamer's
  discarded light (see C lookups). The first round's result is not the unit's result: the round is run again in full.
- **Hooks.** The descriptors' hooks are checked by unit tests (`fn_addr_eq`) and by the mutation check; the oracle
  cannot see a hook's pointer identity.

### Deviations from the plan

- **The limiter is found through a service**, `FireServices::find_limiter` (the original's
  `_subaddiefind_entrypoint_2(0x289, 0)`, "first actor of id"), not through the kit's `first_of_id`: the actor ids
  are not mirrored in the oracle's actor array, and the stub is the original's one call. The plan (C-row of
  `init_fire`) named the kit call. Evidence: the real `subaddiefind` code could not be run over the case's actors
  (oracle setup), the result is identical.
- **`age_flames` returns the retired slots** (plan F16 returned nothing) and `FireState` / `FlamerState` gained
  `retired`. Evidence: the oracle mismatch of the stale slots behind the count (block compare after `update_fire` and
  `flamer_update`, cases with a removal of the last flame), see Findings.
- **`add_flamer_flame` takes `point: &mut Vec3`** (plan: `&Vec3`). Evidence: the oracle mismatch of the points in
  `func_808007A8_chflamer` (the original made the caller's vectors relative).
- **`ramp_fire_limit` is `pub(super)`** (plan: private): the unit test of the steam burst calls it from `tests.rs`.
- **The unused `position` local of `flamer_update` is left out.**
- None of the plan's **fixed** decisions is changed.

### C lookups

- `func_80800050_chflamer` (`flamer_update`, mismatch): the state 3 test of `count == 0` is nested inside the timer test
  (the plan's table has them as two sibling tests); the port was written that way, and a unit test pins it.
- `func_80800738_chflamer` (`extinguish`, plan unclear): the victim is fetched again from the link in the function, not
  passed in.
- `func_80800884_chfirefx` / `chfirefx_entrypoint_3` (mismatch): the order of the slot writes at a removal (which
  flame is copied where), for the `retired` residue above.
- `func_80800050_chflamer` (`flamer_update`, mismatch, state 3): the light the fader returns is stored back into the
  block (`w0 = _chlightfader_entrypoint_1(w0, 1.0, 2)`); the port had discarded it. Found when the oracle's populate
  steps drew the stubs' answers (see Findings); fixed, with a mutant (`fire_flamer-B0`, `-B1`).
- `chfirefx_entrypoint_3` (mismatch, fx oracle): with the camera at the origin the arcsine of 0/0 traps in the
  original mid-flame while the port builds the flame whole. The oracle's populate step moves the actor off x = z = 0
  (a domain narrowing, see below).

### Glitch candidates and narrowed domains

Rows in `integration/deviations.md` (three, none a behaviour of the game for its callers; the port panics or returns):

- `register_with_limiter` (`func_8080116C_chfirefx`): the 17th fire of a frame writes past the limiter's 16 links into
  its own count. Panic **"fire sound limiter holds 16 fires"** (`LIMITER_FULL`). The domain was walked in the plan
  (Q-4dL5-13): at most 10 fires on the limiter's map.
- `init_fire` (`chfirefx_entrypoint_2`): a negative capacity goes straight into the allocation size. Panic
  **"fire: a negative capacity"**; every caller passes a placed fire's non-negative capacity.
- `spawn_flamer` (`chflamer_entrypoint_2`): the original reads the victim's lifecycle word through a lookup that may be
  NULL (the victim is gone when the queue runs) and writes through the spawn's answer unchecked. The port returns.

Narrowed domains of the oracle:

- The fx camera stub answers the origin and populate moves the fire off x = z = 0 (the arcsine of 0/0 at the exact
  camera point traps in the original; a fire exactly there is not placeable).
- The flamer's optional inputs (the source marker of `set_on_fire`, the victim of `spawn_flamer_flames` and
  `update_flamer_light`) are set NULL by the populate step in a share of the cases (the spec language has no
  `nullable` on function inputs).
- B-10 is switched off for `func_808007A8_chflamer` and `func_80800050_chflamer`: a point or a position just above the
  smallest normal float gives a subnormal relative point, which the console flushes and the port's conversion to a
  halfword traps on (row in `integration/deviations_sec5.md`; unreachable: surface samples and world coordinates).
- A negative limit, count or timer is drawn where the function only reads it (the spawn, the limiter's update, the
  flamer's `add_flamer_flame`); a fire registers only in a frame's count of 0 to 15 (16 is the glitch candidate).
- The limiter holds 0 to 16 fires in the cases; the 17th is the unit test's (panic).

### Declarations added or missing

`FireFlame`, `FireFlags`, `FireState`, `FireSoundLimiter`, `FlamerState` are added to the type table
(`integration/types.toml`, module `bt_game::subsystems::effects::fire`); `ShortVec3`, `TrackedActor` and the
bt_render flame are taken from main. Missing: none. The up-call of the steam burst is `HotPoolWorld::steam_burst`
(Q-4dL5-12, answered P1-16) and is declared by its owner. **ambient_kit duplicates of w3's callees: none declared in
this unit**; the kit calls the fire uses (`subaddielink_entrypoint_0..4`, `_subaddiefind_entrypoint_2`,
`func_80100094`) are the framework's `TrackedActor` and the world's block access on main, or a narrow service
(`find_limiter`, see Deviations); w3's `ambient_kit` is not on main and is not depended on.

### Deferred entries closed

None. No function waits for a unit that is not on main.

### Oracle, unit tests, gates

- Three oracle tests: `subsystems_effects_fire_torch` (7 entries), `subsystems_effects_fire_flamer` (12 entries, 4800
  cases per run) and `subsystems_effects_fire` (15 entries, 6000 cases per run); the specifications
  `verification/specs/bt_game_core/subsystems/effects_fire_{torch,flamer,fx}.toml` (the flamer's and the fx's generated
  by `scripts/gen_flamer_spec.py` and `scripts/gen_fire_spec.py`). The descriptors are covered by unit tests.
- Oracle runs until green: **40** (w6-o0001 to o0040; o0001 to o0032 until green with the stubs answering 0, o0033 a debug run, o0034 to o0040 after the stubs were drawn; the torch needed 2, the flamer and the fx the rest across the
  mismatch classes in the lessons: stub objects, pointer fields, allow lists, retired slots, in-place points).
- Unit tests: 30 in `fire/tests.rs` (clippy clean).
- Gate runs: see the final report.

### Mutation check

`scripts/mutants.toml` was generated once by `scripts/make_mutants.py` (frozen) for every `.rs` file of the unit (past
`#[cfg(test)]`), plus hand-written mutants for the match arms, stores, delegation arguments and hook pointers: 415
mutants, 32 targets (unit `fire-unit`), and two appended (`fire_flamer-B0`, `-B1`, the flamer's light store).

- **w6-0001** (first full round, 415): 334 caught, 25 caught-unit, 55 survived, 1 build-error. Not the unit's result:
  the populate steps had not drawn the stubs' answers (see Findings). Fixed, then the round was run again in full.
- **w6-0002** (full round, 417): 376 caught, 27 caught-unit, 12 survived, 2 build-error (`A190`, `A284`: "call removed"
  of a statement that now binds a value; zero mutants).
- **w6-0003** (`--only`, 22): 13 caught, 1 caught-unit, 8 survived; the survivors below. **w6-0004** (`--only`, `fire_fire-A189`): caught-unit by
  `the_source_the_lookup_answers_is_kept_unless_it_is_zero`.

After the gate's `lint_port` (R-4.5b) the halfword stores of seven lines were rewritten (`halfword`,
`unsigned_halfword`), so `A40` to `A43` and `A114` to `A116` no longer apply (zero mutants); their replacements are
`fire_fire-C0` to `-C6` (same changes, the new text), run in the last `--only` round.

Classification of what is not `caught`:

- **caught-unit, expected:** the hook-pointer and hook-removal mutants of the four descriptors (the oracle sees the
  descriptor's address, not the identity of its hooks; the `fn_addr_eq` unit tests per hook kill them); the actor ids
  `A0` (0x3AC) and `A377` (0x2AE) (ROM content of the descriptor: the unit tests check the ids as literals);
  `A178` (`<` to `<=` at a distance exactly the far radius: chance does not draw equality; the unit test does);
  `A226` (the stable sort: `the_nearest_first_sort_is_stable_and_leaves_a_nan`).
- **Equivalent** (each carries `expect = "equivalent"` and a reason in `mutants.toml`; run again as `--only`, expected-equivalent): `A39` (`slow_spawn = false` in `init_fire` is overwritten by `slow_spawn = slow` before any read);
  `A63` (`>=` to `>` in the limit's clamp: at equality the clamp assigns the same value); `A70`, `A71` (`<0` to `<=0`,
  `<1`: at 0 the clamp assigns 0); `A111` (`unwrap_or(0)` of the limit inside the spawn loop: the first test of the
  function returns for every negative limit, so the conversion never fails there); `A311` (`unwrap_or(0)` of
  `found`: `found <= 0` breaks just above, so it is positive); `A303` (the default of `i32::try_from(FLAMER_FLAMES).unwrap_or(20)` is never used: the constant 20 always fits an `i32`).
- **A189** (`filter(id != 0)` to `!= 1`): a gap, the oracle's stub answers a random word and the answer 1 is
  1 in 256; closed by the unit test above (answers 0, 1 and 200); w6-0004 caught-unit.
- **Gaps closed by the oracle:** the steam path (`A21`, `A22`, `A23`, `A65`, `A66`), the loop-sound source
  (`A183`, `A185`, `A187`, `A188`, `A192`) and the dying flamer's timer (`A276`) needed cases chance reaches rarely;
  the populate steps favour them now (`favour_burning`, the dying frame).

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

- `subsystems_effects_fire_world` — the world of the fx and flamer adapters (`FireWorld`): implements `FireBlocks`,
  `FireServices`, `FlamerServices` and `TorchServices` over the case's stubs, with the data blocks, the links and the
  frame state of the original running for real.

### Files and fragments

Port: `fire.rs`, `fire/{fire,flamer,limiter,static_torch}.rs`, `fire/{test_world,tests}.rs`. Specifications: the three
files above. Adapters: `subsystems_effects_fire.rs`, `subsystems_effects_fire_flamer.rs`,
`subsystems_effects_fire_torch.rs` and the helper; tests `tests/subsystems_effects_fire{,_flamer,_torch}.rs`.
Fragments (`integration/`): `mapping.toml` (three TUs, ported), `types.toml`, `deviations.md`, `deviations_sec5.md`, `lib_rs.txt`.
