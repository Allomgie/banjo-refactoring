# Findings: bt_render::effects (from core2/1E93280.c, core2/1EAC200.c, overlays/su/fade.c)

Worker w5, wave 3b layer C. **Partly ported**: 12 of about 64 functions. The module is
`crates/bt-render/src/effects.rs` with the submodules `effects/tint.rs`, `effects/fog.rs` and
`effects/screen_flash.rs`; the specifications are `verification/specs/bt_render/effects/*.toml`;
the adapter and the test are `port_tests/src/render_effects.rs` and
`port_tests/tests/render_effects.rs` of the runner.

## What is ported, and what is not

| Part | Original | Rust | Functions |
|---|---|---|---|
| screen tint | `core2/1E93280.c` | `effects::tint` | 3 of 3 |
| fog | `core2/1EAC200.c` (the fog; the cube grid's layer counts of the file are another module) | `effects::fog` | 6 of 6 |
| screen flash queue | `overlays/su/fade.c` | `effects::screen_flash` | 3 of 3 |

**Not started** (the context of this run ran out, not a blocker): the cinematic letterbox
(`core2/1E9E480.c`, 4), the underwater view (`core2/1EEE770.c`, 2), the screen transition objects
(`core2/1EA1DA0.c`, 19) with the transition overlay (`overlays/gc/transitionDll.c`, 13, submodule
`transition`), the bubble (`overlays/ch/bubble.c`, 1, submodule `bubble`), the planar mirror
(`core2/1E95F80.c`, 7) and the player's shadows (`core2/1E7F6A0.c`, 6): 52 functions. Their
mapping entries stay `planned`; `deferred.toml` gets nothing (nothing waits for anything: the work
has not been done). The skeleton specifications for these parts (`effects.toml`,
`effects/bubble.toml`, `effects/transition.toml`) are removed from the worker's copy; the
skeleton tool writes them again from the mapping.

The three finished parts are what the later parts call: the letterbox and the underwater view
draw with the tint, the tint clears the fog's colour flag, the transition overlay draws with the
tint as well. The design of the later parts, as far as it follows from this run:

- the fog's colour flag lives in `FogState`, which the tint functions take as `&mut`; whoever calls
  them (the frame state of the effects) owns one `FogState`;
- `FogEnvironment` is the model for the questions of the rest of the game (methods name the
  originals in their docs, no `doc(alias)`);
- the vector of `core2/vector.c` is `Vec<T>` wherever the original's vector grows without bound.

## Foundation additions

Two commands in `gfx/display_list.rs` and `gfx/gbi.rs`, with unit tests of the bit layout
(every field alone at its largest value, and the wrap), and one static name:

| Addition | Original |
|---|---|
| `Command::SetFogColor(Rgba8)` | `gDPSetFogColor` (`G_SETFOGCOLOR`, 0xF8) |
| `Command::SetFogFactor { multiplier: i16, offset: i16 }` | `gSPFogFactor` (`G_MOVEWORD`, `G_MW_FOG`) |
| `StaticData::TintSetup` | `D_8011A6E0`, symbol in `port_tests/src/display_list.rs` |

No existing variant or encoding is changed. The fog factor of `func_800D2A44` is the word
`0xDB080000` + the two halves, which the mapping calls `gSPFogFactor`.

## Verification

All 12 functions have at least one entry; the oracle test runs three specifications, 0
mismatches, 0 undefined cases.

| Function | Rust | Entries | Cases | Traps |
|---|---|---|---|---|
| `func_800B9990` | `call_tint_setup` | 1 | 500 | 0 |
| `func_800B99CC` | `tint_active_scissor` | 1 | 525 | 0 |
| `func_800B9A24` | `tint_rectangle` | 1 | 7700 | 0 |
| `func_800D2910` | `FogState::enable_range` | 1 | 502 | 0 |
| `func_800D2970` | `FogState::reset` | 1 | 500 | 0 |
| `func_800D298C` | `FogState::load_map` | 1 | 500 | 0 |
| `func_800D2A44` | `FogState::emit_fog_factor` | 5 (no player; player above water; player underwater; equal clip distances; far plane nearer than the near plane) | 500 each | 17, 21, 21, 0, 17 |
| `func_800D2C54` | `FogState::emit_fog_color` | 1 | 500 | 0 |
| `func_800D2CC4` | `FogState::invalidate_color` | 1 | 500 | 0 |
| `sufade_entrypoint_0` | `ScreenFlashQueue::push` | 1 | 525 + 1500 populated | 0 |
| `sufade_entrypoint_1` | `ScreenFlashQueue::draw_and_clear` | 1 | 1500 populated only | 0 |
| `sufade_entrypoint_2` | `ScreenFlashQueue::free` | 1 | 500 + 1500 populated | 0 |

- **The tint** runs `func_800E7FCC` and `func_800D2CC4` for real. The cursor input has five
  commands at most.
- **The fog's stubs**: the current map, the chain pane, player, in-use, camera and underwater flag, and
  the camera's clip range (`func_800E3CB8`, two out-parameters). The clip range is a stub, not
  `View::clip_range` run for real, because the original's function reads the *current view*
  of the camera module and the fog's case would have to build that state too; the port
  asks through `FogEnvironment::clip_range` [A]. The traps are the float conversions of the factor
  (infinite quotients for a distance of 0 or equal near and far distances); the port panics where the
  console stops, and the state written before the stop (the chosen colour) is compared.
- **The screen flash queue** is a vector of the heap. The standard generator can only make a NULL
  pointer, so the test adds populated cases like `tests/time.rs`: 0 to 8 flashes in a vector with
  room for 0 to 8 more, over random stale bytes, full one case in three. The adapter models the heap
  block of the original's vector (creation with room for one entry, an append in the room, the move of a
  full block to room for five more entries and the free of the old one) and the overlay's scratch array
  `B_80800160_sufade`; the heap records are compared, so the adapter's model is checked
  against `vector_new` and `vector_push_back`, and the port's contribution is the entries (the bytes and
  their order) and the draw. `sufade_entrypoint_1` has no standard case: with a NULL queue the original reads
  address 0, which the runner reads and the console does not (see the finding below); the port
  panics.

## Mutation check

One change at a time to the port (every comparison, boundary, constant, order and write that came to
mind in each part), each run against the oracle test (the list is the script `scripts/mutate.py` of the
worker). 55 mutations were run: 54 caught, 1 survived (equivalent).

| Part | Run | Caught |
|---|---|---|
| tint | 15 | 15 (texture step, colour order, alpha, quarter scale, each edge, tile, s, dt/dy, the fog flag in both functions, scissor x/y and width/height) |
| fog | 32 | 31 (flag bits, table end, map test, count, near/far, colour, reset, count test, slot tests, depth test, the 2.0, 256, sign of the offset, the limit, halves of the command, the flag, the order of the stubs' answers) |
| screen flash | 8 | 8 (reverse order, no clear, alpha, colour order, free) |

Two rounds were needed:

- The first round let eight survive. Six were gaps of the test: the populated cases of the draw
  compared the objects and the heap but not the display lists, and the adapter wrote the vector's `end`
  and the free without asking the port's queue; both are fixed (the comparison now includes
  `Observation::lists` and `overruns`; the adapter reads the port's queue after the call), and the draw
  and free mutants are caught.
- Two were gaps of the specification: the camera's clip range never had its far plane equal to a fog
  distance or nearer than its near plane. The specification has the special value 500 for the far plane
  and the near distance, and a fifth entry of `func_800D2A44` with the planes reversed; both mutants
  (`far < near` and `far == near` as `<=`) are caught.

The survivor is equivalent for the ranges of the specification: the multiplier converted with a saturating
`as i32` instead of `truncate_to_i32`. The conversion differs only for a multiplier beyond the `i32` range,
which needs `fog_at_far - fog_at_near` below about 2^-23 (fog distances that differ in the 7th digit);
then the offset, converted next with the same `far_z`, stops the game as well unless `fog_at_near` is exactly
0. No fog table of the game is that close, and the random cases do not reach it [A].


## Findings

### G (bugs of the game)

- **[G, unknown]** `sufade_entrypoint_1`: the draw reads the queue's vector without a NULL check; the queue
  is created by the first flash. The port panics. (Fragment: deviations.)
- **[G, latent]** `func_800D2910`: the index of the range selects 0x14 bytes of the fog block without a
  bounds check. The only caller passes 0 and 1; the port takes a two-valued `FogRangeSlot`. (Fragment:
  deviations.)

### D (decomp artefacts)

- **[D]** `func_800D2A44`: `func_800A9478` and `func_800A93E4` are declared `void *`; the chain passes a pane
  index, a player index and a camera handle (integers).
- **[D]** `func_800B9A24`: the word `0xF8…` is `G_SETFOGCOLOR`, not a prim colour (the mapping said "prim/blend
  colour"; the mapping fragment corrects its evidence). A tint is drawn in the RDP's fog colour, which is why
  it clears the fog's colour flag.
- **[D]** `sufade_entrypoint_0` passes a third argument to the two-argument `vector_new`;
  `sufade_entrypoint_2` is declared `s32` without a `return`; the cursor of `func_800B9990`, `func_800B99CC`
  is declared `u8 **`, `s32`. (Fragment: decomp_notes.)

### Q (open questions)

- **[Q]** Which fog range is which: `FogRangeSlot::Surface` and `::Submerged` follow the likely use (the
  camera's underwater flag chooses the second range, and so does having no player). The flag is
  `state[0xC]` of the effect of `core2/1EEE770.c`, whose port is still to do.
- **[Q]** The task text asks to keep the capacities of "the screen flash queue and the transition objects".
  The flash queue is a growing vector (five more entries when full), not a pool; it is `Vec<T>` with no
  capacity ([E] below). The transition objects (a pool of five) are not ported yet.

### E (equivalence decisions)

- **[E]** The vector of the flash queue is a `Vec` (`core2/vector.c` is replaced as a whole, `bt_core::collections`).
- **[E]** The fog's colour flag and the `enabled` byte of a range are `bool`; the specification keeps them
  to 0 and 1, as the original only stores those.
- **[E]** The index of a range is an enum of two values (see the G finding).
- **[E]** `sufade_entrypoint_2` returns nothing (the original has no `return`, its callers ignore the value).

### A (assumptions)

- **[A]** The adapter's model of `vector_new`/`vector_push_back` (the heap block's layout and the growth by five) is
  checked by the oracle on the original's side only through the compared heap records; the port itself has no
  vector code.
- **[A]** The camera's clip range is a stub (see Verification).
- **[A]** A flash is only drawn through `tint_active_scissor`, and the scissor is the frame state's; its
  value is taken from the block `D_8012D5D0` (the same assumption as in `bt_render::gfx::fill`).

## For the integration

- `lib_rs.txt`: `pub mod render_effects;` (the one adapter; it exposes `SPEC` and `candidate`; the
  specification of the registry entry is `tint.toml`, the test runs `SPECS`).
- Types: `FogState`, `FogRange`, `FogMapEntry`, `ScreenFlash` (`integration/types.toml`; checked on a scratch
  copy with `types_classify.py --check`, 0 problems).
- Mapping: `core2/1E93280.c` and `overlays/su/fade.c` ported; `core2/1EAC200.c` stays in progress (the cube
  grid functions of the file belong to another module).
