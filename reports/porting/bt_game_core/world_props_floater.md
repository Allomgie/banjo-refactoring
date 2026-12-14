## Findings: bt_game_core::world::props::floater, plan l8/floater (wave 4d, TU `overlays/ch/floater.c`)

### Functions

All three functions of the TU (656 bytes, 0x290); the TU becomes `ported`. The 8-byte jump stub `_chfloater_entrypoint_0` at 80085e78 is not part of it.

| Original | Address | Bytes | Rust |
|---|---|---|---|
| `chfloater_entrypoint_0` | 80800000 | 0xC | `floater_kind` |
| `func_8080000C_chfloater` | 8080000C | 0xB4 | `floater_update` |
| `func_808000C0_chfloater` | 808000C0 | 0x1D0 | `floater_first_update` |

Every function carries `#[doc(alias)]`.

### Design

The kind's three functions as free functions, in `world/props/floater.rs` (`world/props.rs` already holds `pub mod floater;`, so no root edit). Three types: `FloaterWaves` (T1, the block's three `Wave`s with `read`/`write` over the block's big-endian bytes and `ZEROED`), the narrow service trait `FloaterServices` and the bound `FloaterWorld`.

- `FloaterServices: ActorWorld` has one method per use of an original callee outside the framework: `waves` (`func_80100094(actor, 0)`, logged), `set_waves` (the stores through that pointer) and `frame_delta` (`func_800D8FF8`, which the original's wave step reads once per wave).
- `floater_update<W: FloaterServices>` steps the three waves in the order pitch, roll, height and stores each step at once (as the original writes through the pointer, so a stop in a later wave leaves the earlier ones advanced), then sets roll, pitch (both wrapped) and height.
- `floater_first_update<W: FloaterServices + ResourceWorld + SpatialWorld>` fetches the block first (the original's first statement), searches the nearest kind-2 prop within 500, marks it replaced and disabled, takes position, yaw, pitch, scale and model, stores the three bases, makes the three waves, draws their phases, sets draw layer 2 and probes the floor. With no prop nothing else happens.
- `floater_kind<W: FloaterWorld>` holds the hooks: the update, the alternative update (a thin hook `idle` for `func_80102EC0`), the standard draw, the first update and the generic spawn hook. The descriptor's data words are ROM content that the registration fills in (as for the prop lighter).
- The state is the actor's own: the three bases at +0x10, +0x14 and +0x18 of `Actor::local` (big-endian floats) and block 0.

### Deviations from the plan

- **Services (§3, §7).** The plan names no service trait. The block and the frame time are reached through `FloaterServices` instead of `Actor::local_data` and `ControllerTiming::frame_delta`: the block call must be a logged call to compare with the original's `func_80100094` stub, and the oracle's world (the prop lighter's `OverlayWorld`) already implements `ControllerTiming` as an unreachable stub. The root implements `FloaterServices` over `Actor::local_data_mut` + `FloaterWaves::read/write` and `FrameTime::delta`. Evidence: the oracle world; the other kinds with a data block use the same pattern (`AppearBlocks`).
- **`TargetClass` (§2 C3).** The plan names 4a's `TargetClass(2)`; main holds the same function as `set_draw_layer(..., DrawLayer(2))` (`func_8010A800`), which the port calls.

### C lookups

`floater.c` once, whole (101 lines), and `func_80100094` in `core2/1ED8C80.c`: the plan is silent on the order of the first statement (the block is fetched before the position is converted, so the stub call is logged also when the search finds nothing); the port calls `waves` first. The sizes of the three functions from the symbol table.

### Glitch candidates / narrowed domains

- The T-trap of the plan: an update on a floater whose first update found no prop works on three zeroed waves (period 0); the original stops on the remainder's float-to-int, `Wave::update` panics the same way (the oracle compares it as `traps = "float_to_int"`).
- `floater_update`'s B-10 values are off: a base angle or a wave sample just above the smallest normal float makes the wrap's product subnormal, which the console flushes and the port's truncation panics on (the trig helpers' known effect, DEVIATIONS §5). With the values on 4 of 600 cases differed, with them off none. Latent: the bases are wrapped angles and a wave sample is a sine mapped into whole-angle ranges.
- A prop type past the model table panics in `prop_model`; the spec draws the type in 0..=89.

### Helpers

None: the adapter `world_props_floater` has `SPEC` and `candidate` (the `pub mod` line is in `lib_rs.txt`). It implements `FloaterServices`, `ExpressionWorld` and `PosedModelDrawing` for the prop lighter's `OverlayWorld` (the last two are never reached; they complete `FloaterWorld`'s draw bound).

### Declarations

Public: `FloaterWaves`, `FloaterServices`, `FloaterWorld`, `floater_kind`, `floater_update`, `floater_first_update`. Private: the constants, `idle`, `read_wave`, `write_wave`, `word`, `local_float`, `set_local_float`.

Root edits: none.

### Deferred

Nothing.

### Unit tests

5 tests in `floater/tests.rs` (a logging test world): block layout and round trip, `ZEROED`, the update's order of asks and stores (one ask and one store per wave, pitch first), roll/pitch/height from their own waves, the angles wrapped into degrees with the other axes untouched, and the stop on zeroed waves. The first update and the descriptor are compared by the oracle (the first update needs the whole resource world); the descriptor's hooks are checked in the adapter by `fn_addr_eq` (update, first update, draw, spawn; the alternative update is neither of the kind's own).

### Oracle and gate runs

Oracle: 7 runs (`w3-o0001` to `w3-o0007`); the last passed with 0 mismatches over 6020 cases (3000 per function, 20 for the descriptor). The earlier runs found: allow lists (`func_800136D0`, `func_8010A800`), the adapter's start values of rotation, the partial store when a wave steps and a later one stops, and the b10 effect above; all in the specification and adapter or the port's store order, none a divergence of the port's arithmetic.

Gate: `gate_full.sh 3 --no-stamp`, one full run after the last source edit (result in the final message).

### Mutation check

Job file: `w3/scripts/mutants.toml` (the worker's, outside the repository); 96 mutants, `f001` to `f096`, frozen from round 1 (95 over `floater.rs`: constants, block offsets and byte order, the descriptor's rows, the wave steps and stores, roll/pitch/height, the search, the flags, the bases, scale, model, the waves' parameters and phase ranges, the draw layer and the floor probe; 1 of the adapter's block-slot routing).

- Round 1 (`w3-0001`, all 96): 95 caught, 1 survivor (`f049`).
- `f049` (the hook `idle` without its call to `do_nothing`) is marked `expect = "equivalent"`: the real callee `do_nothing` (`func_80102EC0`) is an empty function; with or without the call no state changes and no stub call is made.
- Last round: `f049` rerun with the flag after the last edit (see the final message).
