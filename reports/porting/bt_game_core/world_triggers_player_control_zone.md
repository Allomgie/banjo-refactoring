## Findings: bt_game_core::world::triggers::player_control_zone (wave 4d, l8/player_control_zone, TU `overlays/ch/banjoctrl.c`)

The 29 functions (4628 bytes, overlay `chbanjoctrl`) of the map-placed player control zone: one actor kind (id 0x14D) whose mode (the state number, bits 15 to 10 of the word at +0x70) selects one of twelve behaviours: the kill plane, the hot water's launch and splash, the box that keeps the player in, the cube that throws the player out, the ceiling, the sink, the ledge launch, the music by height and the sphere's push. They become 29 Rust items plus one private helper (`ledge_busy`) and the loader `load_zone_tables`.

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `chbanjoctrl_entrypoint_0` (descriptor getter) | `zone_kind` | descriptor test | 0 | 0 |
| `func_8080000C` / `func_80800160` / `func_8080012C` | `zone_first_update` / `zone_update` / `zone_removed` | 300 each | 0 | 0 |
| `func_80800ADC` (mode 6) and the mode functions | `bounded`, `kill_plane`, `cube_throw`, `ceiling`, `sink`, `ledge_launch`, `sphere_push`, `music_by_height`, `end_music`, `end_music_on_remove` | 300 each | 0 (`ledge_launch`: 2 float-to-int traps in the original, expected) | 0 |
| `func_808002A4` / `func_80800360` | `angle_is_clear` / `nearest_clear_angle` | 300 each | 0 | 0 (subnormal angles removed from the domain) |
| the hot water and the cooldown | `hot_water_launch`, `hot_water_floor_effect`, `splash`, `high_above_water_effect`, `set_phase`, `start_cooldown`, `cooldown_condition`, `cooldown_step`, `in_zone` | 300 each | 0 | 0 |
| the box | `floor_guard`, `add_xz`, `keep_in_bounds`, `enter_mode` | 300 each | 0 | 0 |

All 29 entries of `triggers_player_control_zone.toml` plus the descriptor spec: 0 mismatches at 300 cases each (8700 cases per run).

### Design

A leaf-own narrow service trait `ControlZoneServices` (one method per original callee that the oracle stubs, in the manner of `FireServices`) with a blanket supertrait `ControlZoneBounds: ActorWorld + ControlZoneServices + ControlZoneData`; free functions over the bounds. The zone's mode is stage F's state read through `ZoneMode(i32)` with twelve named constants. The actor's local block is `ZoneLocal` over `Actor.local`: the player's position (+0x18), the rule (+0x24), the timer (+0x28), the cooldown (+0x2C) and the phase byte (+0x30). The two function-pointer words of the original (+0x24, +0x50) are the closed set `CooldownRule` (the hot pool's floor with its steam, high above the water with a hit and a splash). `zone_kind()` is the `ActorInfo` (id 0x14D, update, remove and first-update hooks). The ROM content is `ZoneTables` (the centre of the hot water's cylinder, the ledge origin and three sound scripts); the type is defined in this leaf and re-exported by the root (`world::triggers::ZoneTables`, `Triggers::zone_tables`); the world hands it out through `ControlZoneData`, and `load_zone_tables` builds it from the bytes of the five symbols.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| tables as the root's empty `ZoneTables` | the struct is defined here and re-exported by `triggers.rs` (coordinator's instruction); `ZoneTables` has `hot_water_centre`, `ledge_origin`, `scripts` | the root's declaration was provisional; the owner is this leaf | root edit below |
| the descriptor `D_80801270` in `ZoneTables` | it is the `ActorInfo` built by `zone_kind()` | the descriptor belongs to the kind | descriptor spec |
| function-pointer words as closures | `CooldownRule` (closed enum) in `ZoneLocal::rule` | only two pairs are ever stored; an enum can be compared and saved | oracle (pointers map to the two pairs) |

Root edit (announced as P04 did for `PathLoader`): `crates/bt-game-core/src/world/triggers.rs`: the empty `pub struct ZoneTables {}` is replaced by `pub use player_control_zone::ZoneTables;`, and the module doc names the leaf; the field `Triggers::zone_tables` is unchanged.

### C lookups

The decomp's `banjoctrl.c` is the source (read-only); orders of calls and argument values were taken from it and from the disassembly of the build (`mips-linux-gnu-objdump -d` of the overlay): the order of the tests of `ledge_busy` (shoes, classes a/8/12/13, medium 0x14, climb, standing, noticeable, present, stable), the cube's face tests (lower faces closed, upper faces open, the top 100 short), the box's inset (1200) and push kind (10), the splash's three scripts and the order `set_xz_direction_keep_y`, y := 0.0 of the launch (R2). The ROM tables `D_808012B8` (3 words), `D_808012F4` (12 bytes), `D_808012C4`, `D_808012D4`, `D_808012E4` (16 bytes each) are read by symbol at run time (in the oracle the first two are drawn words written to the symbols); no value appears in code, specs, tests or this report.

### Glitch candidates and narrowed domains

- G1: a zone in mode 4 or 5 whose rule was never set calls through a zeroed pointer (a jump to address 0) in the original. The port panics ("a cooldown zone without a rule"). Unit test `a_cooldown_zone_without_a_rule_stops_where_the_original_calls_a_null_pointer`. Unreachable in play (the rule is set at the first update from the same state), the spec's rule words are the two known pointers or both zero with phase 0.
- R2: the launch target's y is 0.0 (x and z by `set_xz_direction_keep_y`): kept.
- Denormal angles for `angle_is_clear` / `nearest_clear_angle` and denormal vectors for `add_xz` are removed from the oracle's domain (the port's traps differ from the console's flush); a NaN angle never returns in either (documented in `integration/deviations.md`).

### Helpers

`ledge_busy` (private, the original's inlined tests of `ledge_launch`), `add_xz` (pure helper of the box, F19), `local_of`/`radius_of` (private accessors).

### Declarations

`integration/mapping.toml`: `overlays/ch/banjoctrl.c` set to ported (all 29 functions on main after the merge), the `rust_notes` updated. `integration/types.toml`: `ZoneMode`, `CooldownRule`, `ZoneLocal`, `SplashSound`, `ZoneTables`. `integration/lib_rs.txt`: the adapter modules `world_triggers_player_control_zone` and `…_world`. `integration/deviations.md` (G1, NaN), `integration/deviations_sec5.md` (one B-10 row). Specs: `triggers_player_control_zone.toml` and `…_descriptor.toml`. Root edit: `triggers.rs` (above).

### Deferred (what other units replace)

`ControlZoneServices`' methods that repeat a callee of another family (the player queries `is_stable`, `in_class_*`, `shoes_worn`, the interrupts, the sound and duck calls, `floor_height_between`, `territory_volume_at`) fold into the owners' traits when those are written. The generic framework hooks (`start_state`, `assign_territory_here`) are stage F's. Filling `Triggers::zone_tables` from the ROM (`load_zone_tables`) is the loader's call in `bt_game`.

### Unit tests

27 under `player_control_zone::tests` (a logging test world implementing `ActorWorld`, `ControlZoneServices`, `ControlZoneData`): `fn_addr_eq` of the three hooks and the actor id (literal 0x14D), `ZoneMode` values, `angle_is_clear` at 6/7 degrees and the axes, `nearest_clear_angle`'s search order, G1 (both functions), the modes 4/5 entry, the cooldown wait/count/test at exactly the timer's zero and the fall back to waiting, the cooldown's condition order and blockers, the box (clamping of every corner, push, exact bounds, the top), the floor guard (band top and the height), the cube (nearer axis, the faces' open/closed edges, the centre axis), the ceiling, the sink, the music (duck once, fade by height, removal in mode 11 only), the kill plane (height, territory), the first update (the splash flag and Chilli Billi), the update's dispatch, the sphere, `add_xz`, the ledge window (strict edges) and the loader (big-endian floats and halfwords in order, the phase byte at +0x30).

### Oracle and gate runs

Oracle runs `w3-o0001` to `w3-o0010` while the spec was built up (first the callees `"tu"`, the allow entries `func_800EF334`/`func_800F1574`, the float traps, the denormal tames); the last full run (`o0010`): 29 entries plus the descriptor, 0 mismatches, 300 cases per entry (8700), store 96.6 % emulated. Oracle `w3-o0013` after the spec change (centre and origin as drawn state words): 29 entries, 0 mismatches. Gate: `gate_full.sh 3 --no-stamp` after the last edit, see the final message.

### Mutation check

`scratch/gen_zone_mutants.py` generated 501 mutants once (319 of the module, 29 of the adapter, 88 of the adapter's world, 48 of the oracle test's populate, 17 hand-written `h001`-`h017` for the hooks, the descriptor and operator-less bodies); `L001`-`L006` were appended for the loader. Every generated mutant has the full targets (the oracle test without `ONLY`, plus the unit tests of the module).

Rounds: `w3-0001` (c001-c046) 60: 55 caught, 1 caught-unit, 4 survivors; `w3-0002` (c047-c190) 144: 138 caught, 1 caught-unit, 4 build errors, 1 survivor; `w3-0003` (c191-c319, h001-h017) 146: 7 survivors at float edges and the actor id, 3 caught-unit, 2 build errors; `w3-0004` (adapter, world and populate, 165): 99 caught, 2 caught-panic, 18 build errors, 46 survivors (all in the verification harness, below). The survivors of the module were then killed by new unit tests (`the_box_leaves_a_player_exactly_on_its_bounds_alone`, `the_floor_guard_tells_a_player_exactly_at_the_band_s_top_and_voids_one_at_the_height`, `the_cube_throws_a_player_on_its_centre_axis_to_the_top_corner`, `the_ledge_launch_accepts_a_floor_only_strictly_inside_its_window`, `the_kind_is_actor_0x14d_and_mode_one_is_nothing`, `the_local_block_keeps_its_phase_in_the_byte_at_0x30`); `w3-0005` (19: the module's survivors and `L001`-`L006`, on the tree before the last test edit): 17 caught-unit, 2 survivors: `c237` and `L006`. `L006` (the loader's last float byte) survived because the test's floats had zero low bytes; the test now uses floats with all four bytes set. The last round `w3-0006` (`c237`, `L006`) ran on the final tree: `L006` caught-unit.

Equivalent, with the reason for the exact site: `c237` (`if radius < dx` to `<=`): the branch differs only for `dx == radius`, where `dx` turns from `radius` to `-radius`; the next test `abs(dx) < abs(dz)` sees the same magnitude, and `dz` after its own fold is at most `radius` in magnitude, so the x side is never chosen when `|dx| == radius`; `target.x` is not touched and `dx` is not used again. Run once in `w3-0005` (survived, as expected).

Build errors (no arithmetic or macro site): `c079`-`c082`, `c280`, `c283`, and in the adapter files `a323`, `a342`, `a343`, `a346`, `a348`, `w405`, `w406`, `t437`, `t445`, `t465`, `t469`, `t473`, `t475`, `t478`, `t481`-`t484`.

Not needed: the mutants of `tests.rs` are not generated (`#[cfg(test)]` code is in no oracle build; decided by the coordinator on 2026-12-12).

Survivors of `w3-0004` after the coordinator's ruling of 2026-12-12 (adapter: only the world stubs' argument routing and the descriptor and hook tables are needed):

Not needed (decision 2026-12-12): `t439`-`t480` (the oracle test's populate and shaping), `a321`, `a322` (an assert in the adapter's descriptor check) and `a335` (the output marshalling).

Needed, and handled: `w353`-`w360`, `w364`-`w368`, `w420` of the test world. The oracle could not tell the centre's x from its y because the ROM words of `D_808012B8` and `D_808012F4` are all equal in this build (checked once with a temporary dump, removed). The spec now draws those six words as `[[state]]` entries written to the two symbols (the original reads them there, the port through the world's `ZoneTables`); the world reads them as state words 0 to 5 and the scripts as the ROM words; the oracle ran green again (`w3-o0013`: 29 entries, 0 mismatches). `w355`-`w360` (the component indices) are killed by that; they are in the last ticket. Flagged `expect = "equivalent"` on their originals, each with its reason in the job file:
- `w353` (delta default) and `w354` (float default): taken only for a missing entry; the spec always draws `frame_delta` and all six words.
- `w364`, `w365` (script index offset and stride): the script words only key the lookup of the script's symbol; the arrays stay pairwise different, so the same symbol is chosen and the original's call is compared by that symbol's address.
- `w366` (script word default): only for a missing entry; indices 0 to 23 are all present.
- `w367` (`vi_frames` 0 to 1): the zone uses the frame time only through `step_timer` and `step_timer_or_expire`, which use the delta.
- `w368` (`position_into_block` initial value): overwritten by the adapter's run function before the world is used.
- `w420` (the result of `push_from_point`): not read by its only caller (`keep_in_bounds`).
- `w359` (the ledge origin's y read from entry 5 instead of 4): the origin is read only by `yaw_between_points`, which uses its x and z; its y is never read.
- `c237` (see above).

Last rounds: `w3-0007` (`c237`, `w353`-`w360`, `w364`-`w368`, `w420`, on the final tree): 5 caught (`w355`-`w358`, `w360`), 9 expected-equivalent, 1 survivor (`w359`); `w3-0008` (`--only w359`, the last round): expected-equivalent.
