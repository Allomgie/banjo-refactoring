## Findings: bt_game_core::actors::player::lifecycle, wave 4c rest (the rest of `g2/spawn`: overlays/ba/setup.c, overlays/ba/attach.c)

### Wave 4c rest

The eighteen functions of the plan `4c/g2/spawn.md` that the lifecycle's two empty steps left (layer L6):
twelve of the overlay `basetup` (`overlays/ba/setup.c`, 2840 bytes) and six of `baattach`
(`overlays/ba/attach.c`, 200 bytes). `basetup_entrypoint_3`/`_4` (the steps `SpawnFree` and `SpawnInit`)
were on main already; `basetup_entrypoint_0` and `baattach_entrypoint_0` (8-byte size getters) are dropped
(D-20). With these, both TUs are fully ported (or dropped).

Files: `actors/player/lifecycle/spawn.rs` (the setup functions, `SpawnServices`, `SpawnBounds`) and
`actors/player/lifecycle/attach.rs` (the attachment block's methods and the two event senders).
Specs: `verification/specs/bt_game_core/actors/player/spawn.toml` (no primary `overlay`: `overlays = ["basetup", "bashoes", "gemarkersDll"]`, all relocated, because
`enter_map` and the shoes' fix call into the other two and the i20 sweep loads only a primary overlay
relocated, like `sounds_alarm.toml`) `spawn_swap.toml` (finish_spawn, spawn_settled, enter_map with the party mode answered 3 = swapping: the stub of a getter with `values` answers its first value in the first call of every case, so the main file never sees the swap), `spawn_trex.toml` (fix_small_trex over the maps 0x112 to 0x116, entrances 0 to 16, forms 16 to 20: its two entrances are a rare conjunction in the main file), `spawn_enter_trex.toml` (`enter_map` at the map 0x116, entrance 2, form 0x12), `spawn_enter_switch.toml` (`enter_map` with the hand-over's Banjo-Kazooie, no mark and no ride actor, 30000 cases: the stubs that let the spawn go on past the settled test answer so rarely together that 8000 cases showed the branch about once; the switch makes the first person and the mark test then falls back to the hand-over's form), `spawn_enter_first.toml` (`enter_map` with the first person's form 9, no mark and the arrival turned: the conjunction behind three branches of `enter_map`) and `spawn_attach.toml` (overlay `baattach`). The main file draws 12000 cases per entry, with narrowed integer ranges (maps 0x112 to 0x13A, entrances 0 to 42, forms 0 to 20 and so on) beside the special values, and its random stubs (`random_bool`, `random`) draw anew in each of their first four calls (`per_call = 4`): with one value per case the map option tests of `choose_transformation` were all the same answer. Oracle test:
`actors_player_spawn` (adapter `port_tests/src/actors_player_spawn.rs`).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800008_basetup` | `fix_cloud_cuckooland` | 2500 | 0 | 0 |
| `func_80800080_basetup` | `take_off_shoes_in_water` | 2500 | 0 | 0 |
| `func_80800140_basetup` | `drop_to_floor` | 2500 | 0 | 0 |
| `func_80800194_basetup` | `fix_small_trex` | 2500 | 0 | 0 |
| `func_808006F0_basetup` | `find_entrance_marker` | 2512 | 0 | 0 |
| `func_8080071C_basetup` | `find_entrance_prop` | 2512 | 0 | 0 |
| `func_80800778_basetup` | `choose_transformation` | 2500 | 0 | 0 |
| `func_808002D4_basetup` | `start_state` | 2500 | 0 | 0 |
| `func_80800394_basetup` | `finish_spawn` | 2500 | 0 | 0 |
| `func_80800534_basetup` | `spawn_settled` | 2500 | 0 | 0 |
| `basetup_entrypoint_1` | `arrive` (the drone's arrival hook) | 2512 | 0 | 0 |
| `basetup_entrypoint_2` | `enter_map` | 2500 | 0 | 0 |
| `baattach_entrypoint_1` | `PlayerAttach::is_attached` | 800 | 0 | 0 |
| `baattach_entrypoint_2` | `PlayerAttach::attach` | 812 | 0 | 0 |
| `baattach_entrypoint_3` | `release_attach` | 800 | 0 | 0 |
| `baattach_entrypoint_4` | `PlayerAttach::clear` | 800 | 0 | 0 |
| `baattach_entrypoint_5` | `PlayerAttach::detach` | 803 | 0 | 0 |
| `baattach_entrypoint_6` | `send_attach_event` | 836 | 0 | 0 |

The counts are those of the oracle run that first came out green (`w3-o0003`); the oracle runs and the
gate runs are listed at the end.

### Cases, traps and mismatches by function

| Function | Cases drawn | Traps | Mismatches found |
|---|---|---|---|
| `fix_cloud_cuckooland` | both maps (0x13A entrance 14, 0x136 entrance 27) and their neighbours, flag 0x327 both ways, cutscene both ways, a water state with every field set | none | none |
| `take_off_shoes_in_water` | both forms (Banjo-Kazooie, Kazooie) and others, every shoes mode 0 to 6 (the edges 1, 2, 3, 5, 6 special), the medium class 0 and not 0 | none | none |
| `drop_to_floor` | the point's three floats (0, -0, 1000, 1 special), the stub's answer hit or miss with the end point written through the pointer | none | one: the adapter (the ray's end lies in the caller's array; arrays of the oracle lie unnormalised in the arena, so the point became a layout block `PointBlock*`) |
| `fix_small_trex` | the two map/entrance pairs and their neighbours, the form 0x12 and others, cutscene both ways, two points | none | none |
| `find_entrance_marker`, `find_entrance_prop` | entrances 0 to 0x29 and the special values (-1, 0x7F to 0x87, the integer limits), special sequence both ways, the cube search's answer NULL or a pointer | none | none |
| `choose_transformation` | every hand-over transformation, the clockwork-switch map and ability both ways, the maps 0x116, 0x182, 0x188 and others, the death-match option both ways | none | none |
| `start_state` | the ride actor, the Mumbo casting flag, the timers, the shoes' fix, the states of the stubs | none | none |
| `finish_spawn` | state 0 and not, controlled and not, each form of the table, the party apart or not, swapping or not, the clockwork Kazooie as main player, a parked member | none | none |
| `spawn_settled` | cutscene or director, controlled or not, the swap's end and running, the party's byte and split, the ride actor | none | none |
| `arrive` | Banjo-Kazooie and the first person (9) and others, the switch's map and ability both ways, the interrupt flag | none | none |
| `enter_map` | the form 4 and the level feature, the settled cases, the marker or the death-match point or neither, every form (9 with its mark both ways), the arrival `TURNED` with and without the switch, a prop or not, the walk factor from the prop | none | none |
| `PlayerAttach::*`, `release_attach`, `send_attach_event` | id 0 and not (-1, 1, 0x7FFFFFFF special), the hook, event and arguments over their ranges | none | one: the spec (`release_attach` leaves to `baattach_entrypoint_6`, which had to be in `allow`) |

### Deviations from the plan

- **S11 (`find_entrance_marker`) takes the entrance.** The plan lists it as unused; the assembly hands the
  caller's argument register on to the marker lookup (K&R), so the entrance is the parameter.
- **S13 (`choose_transformation`) keeps its `_player` parameter** (plan F12), unused as in the original.
- **The services.** The plan counts 16 world services for `enter_map`. The port bundles them in
  `SpawnBounds` (a blanket trait) and puts the ten things no ported item or service serves in the new
  narrow trait `SpawnServices` (11 methods: the death-match's spawn point, the camera's turn, the node
  prop's place, yaw and scale, the two states of the form data, the party's three getters) rather than
  widening a trait many worlds implement.
- **`drop_to_floor` returns the point** instead of writing through its pointer; `fix_small_trex` takes
  both points by `&mut`.
- **The hook** `arrive` is registered by `PlayerWorld::set_drone_on_arrival(player, Some(arrive::<W>), slot)`
  (the original passes the resident address of `_basetup_entrypoint_1`).
- **`PlayerAttach::attach` takes a hook that is not optional** and returns nothing (its return value 1 is
  read by nobody, O13).
- The decision helpers `shoes_under_water`, `entrance_prop_kind` and `hook_state` are private functions
  of `spawn.rs` that carry the small decisions of three functions, so that unit tests need no world.

### Glitch candidates and narrowed domains

| Function | Candidate | Port | Domain |
|---|---|---|---|
| `baattach_entrypoint_6` (`send_attach_event`) | an id set and a NULL hook: the original jumps to address 0 | panics: "send_attach_event: the id N has no hook" | the hook of `baattach_entrypoint_2` in the spec has the range 1 to 4294967295 (the DEVIATIONS row is in `integration/deviations.md`) |

The spawn's functions have no panic: a slot without a player panics in the world's own accessors, as
everywhere in the lifecycle.

### C lookups

`overlays/ba/setup.c` and `overlays/ba/attach.c` of the decomp were read for the shape of the functions;
every decision was taken from the assembly of `banjotooie_decompressed.elf` (`func_808006F0` and the
`int` functions without `return`, see `decomp_notes.md`).

### Declarations added

- `lifecycle/attach.rs`: `ATTACH_EVENT_RELEASE` (3), `PlayerAttach::{is_attached, attach, clear, detach}`,
  `release_attach`, `send_attach_event`.
- `lifecycle/spawn.rs`: `SpawnServices`, `SpawnBounds`, and the twelve functions of the table.

### Helpers

Modules of `port_tests` without `pub const SPEC: `: `actors_player_spawn_worlds` (generated by
`scripts/gen_worlds.py`: the unreachable stubs of the service traits' required methods, one macro per
trait). `actors_player_spawn` exposes `SPEC`, `SPEC_ATTACH` and `SPECS`.

### Unit tests

`attach.rs`: 7 tests with a one-player world (a fresh block, attach/clear/detach, the event's arguments, no
event without an id, the release as event 3, the panic message). `spawn.rs`: 6 tests of the pure decisions
(shoes under water, the entrance prop's kind, the hook's state). The functions over many services
(`enter_map` and the others) are checked by the oracle only: a unit-test world for them would be the
adapter's world again.

### Oracle and gate runs

Oracle runs of `actors_player_spawn`: 13 (`w3-o0001` to `w3-o0013`; 18 entries in 2 files at first, 25 entries in 7 files at the end, 0 mismatches). The first five led to the adapter and spec fixes
(`drop_to_floor`'s pointer: arrays of the oracle lie unnormalised in the arena, so the point inputs became the layout
`PointBlock*`; `release_attach` leaves to `baattach_entrypoint_6`, which had to be in `allow`; the spec has no primary
overlay, see above). Then the mutation check showed what the domain missed (40 survivors of 155 in the first round), and the
domain was widened: o0006 found 31 mismatches of `enter_map` (the overlay function `bashoes_entrypoint_6` is reached through
its loader stub, so the stub of the spec is named by the function, not by the stub), o0007 one (below), o0008 to o0013 green (o0011 after the adapter's hook word of `baattach_entrypoint_2` came to follow the port's state, and the first two `enter_map` variants; o0012 after the third and the tighter T-rex variant, o0013 after the switch variant lost its ride actor).

One B-10 divergence (`b10` on `spawn_settled` and `enter_map`, DEVIATIONS §5, fragment `deviations_sec5.md`): a yaw angle just
above the smallest normal float is subnormal, the console flushes it, the port's yaw conversion stops on it.

Gate (`gate_full.sh 3 --no-stamp`): see the coordinator message for the last run; earlier ones were red in
`i20_further_overlays` (the sweep loads only a primary overlay relocated, the spec lists the overlays instead) and in
`cargo fmt --check` of the generated file `actors_player_spawn_worlds.rs` (formatted now; `gen_worlds.py` says so).

### Mutation check

`scripts/gen_mutants.py` generates `scripts/mutants.toml`: 155 mutants of `spawn.rs` and `attach.rs`, each
tried against its function's own oracle entry first and then its callers' entries (`enter_map` reaches the
helpers), then the unit tests: inverted tests, `&&` and `||` swapped, every constant changed by one, calls
dropped, arguments swapped. Round 1 (`w3-0001`): 109 caught, 6 by unit tests only, 40 survived: the oracle's domain
was too wide (a conjunction such as map 0x13A, entrance 27, flag and no cutscene came up once or never in 2500
cases) and its stubs too uniform (a `random_bool` stub answered the same in every call of a case; a stub with `values`
answers its first value in the first call of every case: the party mode was always 0, the medium class always 0).
The fixes are above (12000 cases, narrowed ranges, `per_call`, the variant files). Round 2 (`w3-0002`): 12 survivors.
Round 3 (`w3-0003`): 149 caught, 1 by a unit test only, 3 survivors, 2 expected equivalent. Round 4 (`w3-0004`, `--only`):
`m126` and `m146` caught, `m113` and `m136` survived (the variants above are for them). Round 5 (`w3-0005`): `m136` caught,
`m113` survived again (too rare). The last round is run with `--only` on `m113`; the ticket, the result path and the verdict counts are in the coordinator message.

Equivalent (`expect = "equivalent"` in `mutants.toml`):
- `m032` (`entrance >= 0`): the kind for the entrance 0 is 0x52 + 0, the base kind.
- `m127` (`yaw -= TURN_AROUND`): 180 either way is the same yaw; the real `yaw_setIdeal` reduces the angle by whole turns.

Only a unit test sees `m146` before the adapter change (the hook is a function pointer the port cannot hand back); the
adapter's word for the hook now follows the port's state (0 when the port holds no hook).
