## Findings: bt_core::memory (core1/heap.c, tidy.c, defrag.c, 1E32FE0.c, 1E33860.c, 1E36310.c, 1E389F0.c; core2/1E83680.c; parts of core2/1E80A70.c and 1ED9D70.c)

Replaced, not ported (D-20, ARCHITECTURE section 5), as `core2/vector.c` was
replaced by `Vec<T>`. 67 functions are accounted for, each in a table row of
the module doc of `crates/bt-core/src/memory.rs`: what replaces it, or that it
is dropped and why. Code remains only for what game code reads:
`MAIN_HEAP_SIZE` (0x2C8800), `heap_bytes_free()` and `largest_free_block()`
(both answer `MAIN_HEAP_SIZE`; `const fn`, with doc aliases).

There is no specification, no adapter, no oracle test and no mutation check:
nothing in this module is a port of an original function that could be
compared. The skeleton `verification/specs/bt_core/memory.toml` (63 entries)
was deleted. The callers of the allocator are verified with the runner's
served heap (I11). One unit test checks that the fixed answers clear the
callers' thresholds.

Gate (port repo): `cargo fmt --check`, `cargo clippy --all-targets -D
warnings`, `cargo test -p bt_core memory` (1 test), `cargo doc` with
`-Dwarnings`, `check_mapping.py tree` and `coverage`, `lint_port.py`: all
clean. The runner repo is untouched.

### Which functions game code reads

| Function | Callers | Decision |
|---|---|---|
| `heap_bytes_free` | `core1/1E33860.c` `func_8001BD50`; `overlays/gz/reg.c` (a debug print) | fixed answer |
| `heap_largest_free` / `func_8001BDAC` (`count = 1`) | `func_800942D0` (`core2/1E6B900.c`: model variant fits if `largest + allowance >= 0x32001`); `func_800A9F30` (`core2/1E837B0.c`: `threshold < largest`, thresholds 256,000 or 358,400) used by `func_8008160C` (overlays) and `func_800D6E54` (asset cache trim) | fixed answer, **value is the author's decision** |
| `func_8001BD50(0.4f)` | `func_800A7840` (draw): runs `do_tidy` when true | answer is false; the `if` is dropped with `do_tidy` |
| `func_80013474` | `func_800151BC` (`core1/1E2C940.c`): waits while a stop message is pending | no message is sent; the wait does not run |
| `has_free_block_after`, `func_800A9D90` | allocator only | never runs |
| `func_800A8178` (reads the "purged" word set by `func_800A8168` in the eviction) | `core2/1E99980.c` (before the pause screen) | always 0 |
| `heap_get_allocation_size`, `func_8001B7B8` | `core2/overlays.c` (dropped), `core2/1ED8C80.c`, `overlays/su/baddie/store.c` | `Vec::len` (the header keeps the slack, so the original returns the size asked for) |
| `func_800D58CC` (first call of `func_800A71E0`) | not a defragmentation: releases deferred assets | stays as a call of the asset module at the two call sites of `func_800A71E0` |

### Findings

- DEVIATIONS section 1 (`integration/deviations.md`): `func_8001C070` calls
  `func_8001BF80` without its argument (no caller); `func_8001B7B8` has no
  `return` and its callers read `$v0`; `func_8001B668` reads past the handle
  table when it is full.
- DEVIATIONS section 4 (`integration/deviations_sec4.md`, the coordinator's
  README has no file for this section): the fixed free-space answers, the
  dropped fragmentation test and `do_tidy`, the out-of-memory path, the raised
  handle capacity.
- The first call of `func_800A71E0`, `func_800D58CC`, is not a
  defragmentation (it calls `func_8001A2B0` and drains the deferred asset
  release queue twice, `func_800D55DC`) and
  the TU of `core2/1E80A70.c` must keep it; the rust_notes of that TU say so.
  This is easy to lose when the 15-pass loop is deleted.
- All callees of `do_tidy` (`func_800A7FD4`) were read: every one is a
  `defrag` wrapper, a pointer re-store after one, or empty
  (`func_801015C8`, `func_800A9D00`), except `func_80017840` (assembly, not
  read) [A].
- The "memory purged" word `D_80127630.unk4` has a single writer
  (`func_800A8168`, only called by the eviction). It is never set in the port.
- The scratch buffers (`core2/1ED9D70.c`) have users for slots 1, 2 and 4
  only (`core2/1EE8860.c`, `overlays/db/anim.c`, `overlays/db/morph.c`); each
  fills a buffer before reading it [A].

### Mapping

Fragment `integration/mapping.toml`: status `ported`, `verification =
"manual"` for the seven TUs that are wholly this module (the same as
`core2/vector.c`); `core2/1E80A70.c` and `core2/1ED9D70.c` get new
`rust_notes` only. The header comment lists the target splits the fragment
cannot express (what stays in `bt_core::memory` and what moves to
`none::replaced_by_std`). `types.toml`: no new type. The catalogue entries
`HeapBlockHeader`, `FreeHeapBlock`, `HeapBlockState` and the private views of
`types_local.toml` for these TUs have no Rust counterpart (mark them replaced,
like `GrowableArray`).

### Placement

- `core1/1E389F0.c` (libultra `alHeapInit`/`alHeapDBAlloc`) belongs to the
  audio port by content; it is in the table here.
- The scratch buffers of `core2/1ED9D70.c` are scratch space of the model
  animation code (`db/anim`, `db/morph`, the environment map) by content.
- `heap_bytes_free`'s only non-game caller is the gz debugger overlay.

### Open points for the author

1. The fixed value of the free-space answers. `MAIN_HEAP_SIZE` makes the
   high-detail player model always fit and the cache trim run only when the
   cache is over 85 % full. A smaller typical value (for example a value
   below 358,400, the threshold) would make the original's low-memory path
   the normal one; a per-map value would reproduce more of the original's
   behaviour but needs data from running the game.
2. Whether the module of `core2/1E80A70.c` keeps `func_800A8178` (always 0).
3. Whether `bt_core::memory` should keep `heap_bytes_free` (its only
   non-debug reader is the fragmentation test, which is dropped).
