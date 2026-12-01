## Findings: bt_game_core::subsystems::dialog::zoombox_data (wave 4d, unit `l3/zoombox_data`; plan `l3/zoombox_data.md`; from `overlays/gc/zoomboxdata.c`, overlay `gczoomboxdata`)

The unit has **7 functions (960 bytes of code, 8-byte syscall stubs left out); 7 ported and compared, none
deferred, none dropped.** The overlay's initialised data (`D_80800AA8_gczoomboxdata`, 210 rows of 12 bytes,
and the voice point arrays the rows point to) is ROM content: the port holds it as a
`PortraitTable` that `bt_game`'s loader fills (R-1.10, R-4.8); the adapter reads it from the machine, which
holds the developer's build, and no value of it is in the module, the specification, the unit tests, the adapter
or this report.

Oracle: one specification (`verification/specs/bt_game_core/subsystems/dialog_zoombox_data.toml`, overlay
`gczoomboxdata`, 2000 random cases after the 210 specials), adapter
`port_tests/src/subsystems_dialog_zoombox_data.rs` (no helper module), test
`port_tests/tests/subsystems_dialog_zoombox_data.rs`: 10 entries, 0 mismatches. The numbers of oracle and gate
runs, and the mutation result, are in the final message to the coordinator (a result written here would change the
hashed tree after the mutation job).

### Functions

| Original | Rust | Cases | Traps / special | Mismatches |
|---|---|---|---|---|
| `gczoomboxdata_entrypoint_0` | `play_portrait_voice` | 2210 | every portrait 0 to 209 (so the first and last row, the portrait NONE 0x44, rows without points, jingle rows) times six seeds (0, 1, all ones, the sign bit and the two seeds whose next unit float is the largest below 1 and 0); the secondary random stream runs for real, the music and the six to nine sound source calls are stubs; the source answers 0 or 1 | 0 |
| `gczoomboxdata_entrypoint_1` | `PortraitTable::asset` | 2210 | every row | 0 |
| `gczoomboxdata_entrypoint_2` | `PortraitTable::offset` | 2000 | every row; the two out-pointers are one-element arrays | 0 |
| `gczoomboxdata_entrypoint_3` | `PortraitTable::voice_count` | 2210 | every row | 0 |
| `gczoomboxdata_entrypoint_4` | `PortraitTable::voice_point` | 2000 (1707 undefined) | portrait 0 to 209 with the index 0 to 8; a row without points and an index from the row's count on are undefined (the original reads through NULL or beside the array; the port panics: glitch candidate); the three out-pointers are one-element arrays | 0 |
| `gczoomboxdata_entrypoint_5` | `portrait_asset` | 3 x 2210 | three entries that differ in the asset type the stub answers (4, 0, random); the portrait NONE; every row | 0 |
| `gczoomboxdata_entrypoint_6` | `has_portrait` | 2 x 2210 | two entries (asset type 4 and 0); the blank asset is reached through the table | 0 |

Unit tests (`subsystems::dialog::zoombox_data::tests`, 15, on a made-up table): the four getters, the three
panics (a portrait past the table, a negative portrait, a point of a row without voices, a point past the points),
`portrait_asset` for NONE, no asset and the non-picture type, `has_portrait` for the blank asset, a portrait without
points (silent), the jingle (started only when the track is not playing), the voice's order of calls with a silent
point drawn again and the draws between the source's calls, and no draws without a free source; the pitch range at the floor, at the ceiling and where the lowered pitch
reaches it exactly, and the volume range clamped at 0 (also for a negative volume, which is not redrawn).

### Deviations from the plan

| Plan id | What I did instead | Why | Evidence |
|---|---|---|---|
| §5 "World" (`ZoomboxDataWorld`, one call `play_voice_sound`) | `ZoomboxDataWorld` has one method per original callee (16 methods; `SourceId`, `ReleasePolicy`, `ListenerMode` of `bt_audio::sfx`), and the volume and pitch draws are made by the port between the calls | In the original the volume and pitch draws are the arguments of `func_800C3058` and `func_800C31DC`, so they happen after `func_800C2E04` returned a source, and not at all when it returned none; one call that takes the drawn values would draw the secondary stream when no source is free. The order of draws is behaviour (plan §2 O7, INTERFACE §9) | C lookup of `gczoomboxdata_entrypoint_0` (kind: unverifiable by the plan alone); unit test `voice_with_no_free_source_draws_no_more`; the oracle compares the log of stubs |
| T1 `Portrait` | `Portrait` is declared in `subsystems::dialog` (4d-0), so `Portrait::NONE` is an inherent `impl` in `zoombox_data.rs` | The newtype is not the unit's to move; an inherent impl in another module of the crate is allowed | compiles |

Otherwise none: the types T2 to T4, the names, the panic messages and `PortraitTable::row` are the plan's.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `gczoomboxdata_entrypoint_0` | unverifiable (random draws, sound) | The volume and pitch draws are arguments of the source's setter calls and so come after `func_800C2E04` (see the deviation); `pitch_up` is a local that is 0.0, so the upper pitch bound is the point's pitch capped at 2.0; the lower volume bound of the draw is the volume minus 6000, and both bounds are clamped at 0 |
| the other six | none | |

### Glitch candidates and narrowed domains

- `PortraitTable::row` (all functions): a portrait beside the table (negative or from 210 on) panics with
  "portrait beside the table"; DEVIATIONS row (fragment `deviations.md`).
- `PortraitTable::voice_point`: a row without voice points panics with "voice point of a portrait without voices"
  (the original reads through NULL), an index from the row's count on with "voice point beside the portrait's
  points"; DEVIATIONS row. The plan's C1 glitch candidate, listed as a candidate, not as a fix.
- `play_portrait_voice`: the draw loop has no bound, as in the original; no row of the shipped table with points has
  all volumes 0 (plan §2, counts only); DEVIATIONS row, reproduced.

No narrowed domain beyond the two panics.

### Mutation check

61 mutants over the voice, the four getters, `portrait_asset` and `has_portrait` (`scripts/mutants.toml`).
**The entry of `gczoomboxdata_entrypoint_4` is not in any mutation target:** about 85% of its random cases are
undefined (rows without voice points are decided by the table's data), and `mut_tool.py` takes any entry line with
undefined cases for a red baseline. `PortraitTable::voice_point` is covered through the voice entry
(`gczoomboxdata_entrypoint_0` calls it for real on the build's table): mutants of the index are in the job. The ep4
entry itself stays in the oracle test, with its 293 defined cases per run.

The first job's survivors were all in the voice's clamps (the pitch floor 0.1, the ceiling 2.0, the limit 1.99, the
volume clamps at 0) and in the redraw of a silent point: **the oracle's cases cannot reach them because the only
table it has is the build's own** (the cases draw the portrait, not the table; no drawn point of the build's table
lies on a clamp or has a volume of 0). They are closed by four unit tests on a made-up table
(`pitch_range_*`, `volume_range_is_clamped_at_zero`) and the redraw test (`caught-unit`: the redraw of a silent point
is seen by the unit test only). Three survivors are equivalent: `floor-le`, `ceiling-max-le` and `floor-max-ge` only
change which branch produces a value that is equal in both (a lowered pitch exactly at the floor is the floor; a pitch
exactly at the ceiling is the ceiling; an upper bound exactly at the floor is the floor).

### Helpers

None: the one new `port_tests` module (`subsystems_dialog_zoombox_data`) has `SPEC` and `candidate`.

### Declarations added or missing

None missing. Added: the module's items (`VoicePoint`, `PortraitEntry`, `PortraitTable`, `ZoomboxDataWorld`,
`BLANK_PORTRAIT_ASSET`, `NON_PICTURE_ASSET_TYPE`, `Portrait::NONE`); catalogue entries `VoicePoint`,
`PortraitEntry`, `PortraitTable` (fragment `types.toml`; `Portrait` was declared by 4d-0).

### Deferred entries closed

None (the unit had none).

### Fragments

`mapping.toml` (TU `overlays/gc/zoomboxdata.c`: `ported`, verification confirmed), `types.toml`, `deviations.md`
(three rows), `lib_rs.txt` (`pub mod subsystems_dialog_zoombox_data;`). No `deferred.toml`, `decomp_notes.md` or
`cargo_deps.txt`.
