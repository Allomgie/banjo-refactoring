# actors::player::states::taxi_pack (wave 4d, s4/taxi_pack)

Port of the 46 functions of `overlays/bs/taxi.c` (7640 bytes): Banjo's nine taxi pack states (hover, open, walk, pick-up, idle,
jump, close, drop-off, unload) in `crates/bt-game-core/src/actors/player/states/taxi_pack.rs`. Every original carries a
`#[doc(alias)]`; the four leave hooks `bstaxi_entrypoint_0/_7/_19/_23` are one function (F3, `leave_taxi_pack_session`).

## Design
- Free functions over the world, `TaxiPackBounds: PlayersState + AttackServices + TaxiPackServices + TaxiPackTablesWorld`
  (blanket impl); the nine hook tables are `*_hook` getters built with `hook_of`.
- The sub-states (+0x15C) are the enums `TaxiUnloadStep` and `TaxiPickUpStep` (`from_byte`); the passenger word (+0x160, marker + 1)
  and slot (+0x164) stay in the state's scratch and are read as `Option<MarkerId>`.
- New narrow trait `TaxiPackServices` (44 methods: backpack, sounds, particles, HUD counter, passenger hand-over, sphere test, idle
  sequence, floor alignment...) and `TaxiPackTablesWorld` (the ROM records: three drop sounds, the hover's particle script).

## Verification
Oracle `actors_player_states_taxi_pack` (five specs `taxi_pack_{core,drop_off,unload,pick_up,moves}.toml`, five `#[test]`s, each
under 60 s): 46 entries, 3000 cases each, 0 mismatches (final run w3-o0004; 4 oracle runs in all, the first three found: the
closing update's call order, the hover update's `traps` key and NaN timers). 33 unit tests (a `fn_addr_eq` check per hook of all nine
tables, the interrupt arms, the step stores, the hover counter, the ground tail).

| original | Rust | cases | traps | mismatches |
|---|---|---|---|---|
| `bstaxi_entrypoint_0` | `leave_taxi_pack_session` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_1` | `enter_taxi_pack_session` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_10` | `taxi_pack_open_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_11` | `taxi_pack_unload_exit` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_12` | `taxi_pack_unload_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_13` | `taxi_pack_unload_update` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_14` | `taxi_pack_unload_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_15` | `taxi_pack_jump_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_16` | `taxi_pack_jump_update` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_17` | `taxi_pack_jump_exit` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_18` | `taxi_pack_jump_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_19` | `leave_taxi_pack_session` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_2` | `taxi_pack_drop_off_exit` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_20` | `taxi_pack_walk_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_21` | `taxi_pack_walk_update` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_22` | `taxi_pack_walk_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_23` | `leave_taxi_pack_session` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_24` | `taxi_pack_close_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_25` | `taxi_pack_close_update` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_26` | `taxi_pack_close_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_27` | `taxi_pack_pick_up_exit` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_28` | `taxi_pack_pick_up_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_29` | `taxi_pick_up_interrupt` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_3` | `taxi_pack_drop_off_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_30` | `taxi_pack_pick_up_update` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_31` | `taxi_pack_pick_up_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_32` | `taxi_pack_idle_exit` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_33` | `taxi_pack_idle_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_34` | `taxi_pack_idle_update` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_35` | `taxi_pack_idle_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_4` | `taxi_pack_drop_off_update` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_5` | `taxi_pack_drop_off_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_6` | `taxi_pack_hover_hook` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_7` | `leave_taxi_pack_session` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_8` | `taxi_pack_open_enter` | 3000 | 0 | 0 |
| `bstaxi_entrypoint_9` | `taxi_pack_open_update` | 3000 | 0 | 0 |
| `func_80800000_bstaxi` | `taxi_walk_speed` | 3000 | 0 | 0 |
| `func_80800064_bstaxi` | `taxi_button_state` | 3000 | 0 | 0 |
| `func_80800420_bstaxi` | `drop_off_here` | 3000 | 0 | 0 |
| `func_808004A8_bstaxi` | `taxi_hover_interrupt` | 3000 | 0 | 0 |
| `func_80800524_bstaxi` | `steer_hover` | 3000 | 0 | 0 |
| `func_808005B8_bstaxi` | `taxi_pack_hover_exit` | 3000 | 0 | 0 |
| `func_808005F0_bstaxi` | `taxi_pack_hover_enter` | 3000 | 0 | 0 |
| `func_808006F4_bstaxi` | `taxi_pack_hover_update` | 3000 | 214 | 0 |
| `func_80800A18_bstaxi` | `set_unload_step` | 3000 | 0 | 0 |
| `func_80801600_bstaxi` | `set_pick_up_step` | 3000 | 0 | 0 |

## Findings
- A NaN hover time (+0x16C) or step timer stops the console at a `c.lt.s` comparison; the port's comparisons do not trap. The specs
  therefore leave NaN out of those two fields (the hover's conversion limit 2147483648 / NaN at the HUD counter stays: `traps =
  "float_to_int"`).
- `vec3::length_xz` keeps denormal squares where the console flushes them to zero (|component| < 1e-19): the oracle test zeroes
  velocity components below 1e-15 (a draw gap, not a result).
- The closing update (`_25`) and the unload's closing step (`_13`, step 4) are NOT the same: the order of the voice (0.48) and the
  backpack (0.5053) is swapped; the port has both.

## Deviations from the plan
- `TaxiPackTables` is an own record instead of `SoloStateTables` (the drop sounds and the hover's particle script are this
  overlay's data).
- Service arguments for the passenger are `Option<MarkerId>` (the original passes a possibly NULL handle).
- `taxi_ground_tail` (the slide / fall damage / water / `state_from_flags` tail of idle and walk) also does the `set_state`.
- Helpers `open_backpack`, `close_backpack`, `play_once`, `play_loop`, `modes`, `stand_still` are private.

## Mutation
Job file `scripts/mutants.toml` (frozen after the first generation; later ids appended): generator mutants `taxi_pack-N` (686),
hook-pointer swaps `hook-N` (42, the hooks with the default interrupt), helper mutants `helper-N` (the unaliased helpers, attributed
to the aliased functions that reach them), and `pat-N` (fixed versions of the interrupt-code pattern mutants that did not build).
Round 1 (w3-0001, 811 mutants): 725 caught, 79 build errors (interrupt-code patterns, replaced by `pat-0..41`; one `|` in a match arm
has no meaningful mutant), 7 survivors, all equivalent:
- `taxi_pack-143..145` (`steer_hover`, start values of the vector): `set_xz_direction` overwrites x, y and z.
- `taxi_pack-317` (`taxi_pack_jump_enter`, `set_subrange(0.0 -> 1.0)`): the subrange keeps the start's fractional part, 1.0 stores 0.0.
- `taxi_pack-361` (`taxi_pack_jump_update`, end `0.472 -> 1.472`): the subrange keeps the fractional part of an end other than 1.
- `taxi_pack-521/522` (`taxi_pack_pick_up_enter`, the byte store before `set_pick_up_step(Open)`): the step stores the byte last and
  reads the old one nowhere.
After round 1 the hover update's two branches were merged into one `||` condition (clippy); `taxi_pack-194/196/197/396` no longer apply
(`mut.sh check` says so; their ids stay in the file) and are replaced by `fix-0..2` (`taxi_pack-195` and `-277` cover the rest).
Round 2 (`--only pat-*`, `fix-*` and the seven equivalents): see the result file named in the final message.

## C lookups
`bs/taxi.c` has no C bodies (all functions are GLOBAL_ASM); the behaviour was read from the disassembly of the overlay.

## Glitch candidates
None beyond the NaN compare traps above.
