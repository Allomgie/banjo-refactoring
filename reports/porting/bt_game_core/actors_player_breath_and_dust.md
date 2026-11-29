# Port report: `actors::player` — plan `breath_and_dust`

## Wave 4c rest

Plan `g5/breath_and_dust`, the rest: 25 functions (`core2/1E6A730.c`: 10, `overlays/ba/dust.c`: 15; 4924 bytes). The size functions `func_80090E40` and `badust_entrypoint_0` are dropped (D-20), the resident 8-byte stubs `_badust_entrypoint_N` are aliases.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_80090E48` | `puff` | 500 | 0 | 0 | 0 |
| `func_80090F38` | `roll_burst` | 500 | 0 | 0 | 0 |
| `func_80091030` | `BreathBubbles::set_single_burst` | 500 | 0 | 0 | 0 |
| `func_80091054` | `free_breath_bubbles` | 500 | 0 | 0 | 0 |
| `func_8009105C` | `init_breath_bubbles` | 500 | 0 | 0 | 0 |
| `func_800910BC` | `BreathBubbles::set_mode` | 509 | 0 | 0 | 0 |
| `func_80091104` | `BreathBubbles::set_sounds_on` | 509 | 0 | 0 | 0 |
| `func_80091110` | `update_breath_bubbles` (medium 2 and 0) | 500 + 500 | 0 | 0 | 0 |
| `func_80091290` | `bubble_trail` | 716 | 119 | 0 | 0 |
| `func_800914FC` | `bubble_trail_default` | 536 | 85 | 0 | 0 |
| `badust_entrypoint_1` | `puff_alternating` | 500 | 0 | 0 | 0 |
| `badust_entrypoint_2` | `spawn_puff` | 10868 | 1201 | 0 | 0 |
| `badust_entrypoint_3` | `puff_at` | 536 | 0 | 0 | 0 |
| `badust_entrypoint_4` | `puff_behind` | 530 | 0 | 0 | 0 |
| `badust_entrypoint_5` | `puff_low` | 536 | 0 | 0 | 0 |
| `badust_entrypoint_6` | `ring_puff` | 932 | 0 | 0 | 0 |
| `badust_entrypoint_7` | `skid_puff` | 500 | 0 | 0 | 0 |
| `badust_entrypoint_8` | `puff_burst` | 500 | 0 | 0 | 0 |
| `badust_entrypoint_9` | `puff_cycle` | 500 | 0 | 0 | 0 |
| `badust_entrypoint_10` | `landing_rings` | 509 | 0 | 0 | 0 |
| `badust_entrypoint_11` | `init_dust` | 500 | 0 | 0 | 0 |
| `badust_entrypoint_12` | `Player::set_dust_mode` | 506 | 0 | 0 | 0 |
| `badust_entrypoint_13` | `update_dust` | 500 | 0 | 0 | 0 |
| `func_80800008_badust` | `update_idle` | 500 | 0 | 0 | 0 |
| `func_80800010_badust` | `update_trail` | 500 | 0 | 0 | 0 |

### Deviations from the plan

* The private helpers `puff`, `roll_burst` and `BreathBubbles::set_single_burst`, and the dust's thin functions, are `pub`: the oracle calls each original.
* `update_breath_bubbles` asks the medium class of the lifecycle's `LifecycleWorld::medium_class` (a service; the original's `func_800F40EC` is a stub in the spec) instead of the free query.
* Specifications: `breath_bubbles.toml`, `dust.toml` (overlay `badust`, in the relocation sweep) and `dust_timers.toml` (overlays `badust` and `batimer`: the entries that call the step timers).

### C lookups

None beyond the two sources. Assembly lookups (see `out/lookups.log`): the draw order of `badust_entrypoint_7`, the blocks `func_8009ADF0` (switch byte +3 of the block at +0xC4), `func_8009BB18` (physics +0x40), `func_8009BB5C` (physics +0x10, +0x18), `yaw_get` (+0xF8), `func_800C670C` (tracker +0x74, +0x8F), `func_800F5410`/`func_800F54E4` (the roster's main slot).

### Glitch candidates and narrowed domains

* `bubble_trail`, `bubble_trail_default` and `puff_at`, `puff_behind`, `puff_low`, `ring_puff`: B-10 (the harness's values just above the smallest normal float switched off for these entries; DEVIATIONS §5 rows in the fragment `deviations_sec5.md`).
* A float-to-int conversion out of range stops the game in the original and panics in the port (`truncate_to_i32`): the trail's counts, the velocity halfwords (`traps = "float_to_int"` in the entries).
* The phase of `puff_cycle` wraps at 2^31 as the original's `addiu` does.
* The special values of the trail's remainders stop short of 2^31 - 1: a count that large would loop the particle spawn 2·10^9 times in both sides.

### Declarations added or missing

New narrow traits (D-4b-5): `TrailEmitterWorld::set_spawn_box` (`func_800BA6B0`, owner `bt_render`), `PuffEmitterWorld::smoke_emitter` (`_fxdlsmoke_entrypoint_0`, owner 4d `fx/dlsmoke`) and `PuffEmitterWorld::set_acceleration_range` (`func_800BA450`, owner `bt_render`). Test worlds implement them with explicit stubs in the adapter.
