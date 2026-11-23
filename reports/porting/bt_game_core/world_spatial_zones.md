## Findings: bt_game_core::world::spatial::zones, plan spatial_zones, rest part A (`rest_spatial_zones_a`: core2/1EA5180.c)

Ported into `world/spatial/zones.rs` from `g1/spatial_zones.md`: `func_800CB890` (`ZoneBounds::first_volume`, F2), `func_800CB8F0` and `func_800CB910` (`volume_span`, F3), `func_800CB948`, `func_800CB968` and `func_800CB8BC` (`blocker_span`, F4), `func_800CB9AC` (`end_map`, F5), `func_800CB988`, `func_800CB9B4`, `func_800CB9D8` (`reset_zone_bounds`, `init_zone_bounds`, `free_zone_bounds`, F6), `func_800CB9FC`, `func_800CBA20`, `func_800CBA44` (`sort_zone_volumes`, `merge_zone_groups`, `finish_zone_bounds`, F7), `func_800CBB70` (`set_region_set_enabled`, F15), `func_800CBB80` (`set_region_group_enabled`, F16), `func_800CBBC0` (`region_set`, F17), `func_800CBBE0` (`sound_area_set`, F18). Also the views of `ZoneGroup`'s packed word (T3: `volume_count`, `enabled`, `set_enabled`, `blocker_count`) and `ZoneBounds::list`, which these need.

`func_800CBA68`, `func_800CBAC8` and `func_800CBB18` (the leaf's entry points 3, 4, 5) have **no item here**: the plan merges them with the leaf's functions (F8 to F10), and the leaf's plan (`4d/l7/zone_bounds.md`, F7, F8 and its sibling) ports them as `add_territory_volume`, `add_region_volume` and the third. They have no spec entry either. Not ported by this part, so the coordinator should expect them to be closed by 4d.

Oracle test `world_spatial_zones`: green at the first run (two specifications: `spatial_zones.toml`, 600 cases per entry; `spatial_zones_empty.toml`, 300 per entry). Verification kind `snapshot` confirmed (every function reads or writes the lists, the sets' table or a group's run, or calls the leaf's stubs).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800CB890` | `ZoneBounds::first_volume` | 600 + 300 (empty run) | 0 | 0 |
| `func_800CB8F0` | `ZoneBounds::volume_span` (start) | 600 + 300 | 0 | 0 |
| `func_800CB910` | `ZoneBounds::volume_span` (end) | 600 + 300 | 0 | 0 |
| `func_800CB948` | `ZoneBounds::blocker_span` (start) | 600 + 300 | 0 | 0 |
| `func_800CB8BC` | `ZoneBounds::blocker_span` (end) | 600 + 300 | 0 | 0 |
| `func_800CB968` | `ZoneBounds::blocker_span` (end) | 600 + 300 | 0 | 0 |
| `func_800CB9AC` | `ZoneBounds::end_map` | 600 | 0 | 0 |
| `func_800CB988` | `reset_zone_bounds` | 600 | 0 | 0 |
| `func_800CB9B4` | `init_zone_bounds` | 600 | 0 | 0 |
| `func_800CB9D8` | `free_zone_bounds` | 600 | 0 | 0 |
| `func_800CB9FC` | `sort_zone_volumes` | 600 | 0 | 0 |
| `func_800CBA20` | `merge_zone_groups` | 600 | 0 | 0 |
| `func_800CBA44` | `finish_zone_bounds` | 600 | 0 | 0 |
| `func_800CBB70` | `ZoneBounds::set_region_set_enabled` | 640 | 0 | 0 |
| `func_800CBB80` | `ZoneBounds::set_region_group_enabled` | 627 | 0 | 0 |
| `func_800CBBC0` | `ZoneBounds::region_set` | 603 | 0 | 0 |
| `func_800CBBE0` | `ZoneBounds::sound_area_set` | 603 | 0 | 0 |

### How the specification is built

`D_8012AE80` is one block of 0xE0 bytes (three counts and pointers to arrays of three groups, then the sets' table at +0x18, 200 bytes); the counts are fixed at 3 so that the group indices the entries pass (0 to 2) lie inside the lists, as the port requires (Q-4b1-6). `D_8012AF60` is a pointer to a pool object (element size 0x18, 16 elements, head included), so that `func_800B42A0` and `func_800B39D0` run for real (`allow`). The six address helpers take a `Group` struct input: run start 1 to 8, run length 0 to 8, a packed word that names 0 to 6 volumes (switch and blocker bits any), so that every address lies inside the pool's object. They return addresses, which the adapter derives from the port's places (pool address + 4 + 0x18 times the place; the references of the case). The empty run (handle 0, 0: the original computes with address 0, and the pool may be NULL; NULL in about a quarter of the cases) has its own specification. The set switch is compared with specials 0, 1, 2, 255, 256, 257, -1, 65536 and the integer limits (the byte store); the region switch likewise. The leaf's six steps are stubs of `_gcboundDll_entrypoint_0, 1, 2, 6, 7, 8` with the block's address as argument (the port's up-calls take none; the adapter logs the reference of the block).

Unit tests (8): the views of the packed word, the two spans for groups with and without blockers, the reversed blocker range, the empty run (with and without a pool), the two glitch panics of the spans, the set table's low byte and its two index panics, the three group-index panics.

### Deviations from the plan

None. (F2 to F4 are as planned; `ZoneGroup`'s views and `ZoneBounds::list` are the plan's T3 and §5 items that the first part needs, written here once.)

### C lookups

- `func_800CB890`, `func_800CB8BC`, `func_800CB8F0`, `func_800CB910` (plan unclear: the empty run's NULL arithmetic; the plan's own "not checked" row): `func_800B42A0` returns 0 for a handle whose start is 0 without reading the pool, and the helpers then add `count * 0x18` to 0. The port gives the empty span `0..0` for a group that names no volumes or blockers and panics otherwise (see below); the oracle confirms the address 0 with the pool NULL.
- `gcboundDll_entrypoint_0` and `_1` (confirm the reachability statements of the glitch rows): the reset clears the counts, sets the sets' table to 1 and the pool pointer (+0xE0) to 0; the set-up allocates the lists and the pool (`func_800B42FC(0x18, 0xA)`) before any group is added.

### Findings

- **[G, latent]** `func_800CB890`, `CB8BC`, `CB8F0`, `CB910`, `CB948`, `CB968`: a group's run is used with no test of the pool or of the run: a run while the pool pointer is NULL reads through address 0, a group without a run whose packed word or run length names elements gets addresses from address 0. Deviation (the port panics, "zone bounds: a group's run is read without a volume pool: the original reads address 0", "zone bounds: a group without a run names volumes or blockers: the original computes with address 0"); glitch candidate; `deviations.md`.
- **[G, latent]** `func_800CBB70`: the byte store at `D_8012AE98[set]` has no test of the index against the 200-byte table. Panic "zone bounds: the set index is beyond the sets' table"; glitch candidate; `deviations.md`.
- **[G, latent]** `func_800CBB80`, `CBBC0`, `CBBE0`: the group index is not tested against the list. Panics "zone bounds: the region group index is beyond the list's groups", "... the sound area group index ..."; glitch candidate; `deviations.md`.
- **[D]** `func_800CB8F0`, `CB948`, `CB968` are K&R wrappers without parameters that pass `$a0` and `$v0` through; `func_800CB890` declares `int` and no `return`. `decomp_notes.md`.
- **[E]** the six address helpers become two ranges of pool places (F3, F4); `func_800CB8BC` and `func_800CB968` are the same end (the range's `end`), `func_800CB948` and the end of `volume_span` are the same place (the blockers begin where the volumes end).
- **[E]** `set_region_group_enabled` takes a `bool` (the plan's signature); the original tests its argument against 0, and the adapter passes `enable != 0`.
- **[A]** an empty `end_map` is compared only by the lists, the sets' table and the pool staying as the case holds them (the pool's bytes are not written back by the adapter, so a write to the pool is outside what the oracle can see; the port has no path that writes the pool in this part).
- **[A]** the pool object's elements are never read by these functions; the spec leaves them zero apart from three random words.
- **[Q]** the plan's `RunPool::first_element` question is answered: for an empty run both sides give "no address" (0) and the port's `None`.
- Narrowed domains: group indices of the regions and sound areas and the set index are the original's `int`s; outside their lists the port panics (Q-4b1-6, rows above). No other narrowing.
- Deferred entries closed: none. Changes to code on main: none (the new items are added below K0-D's declarations in `zones.rs`; `ZoneBounds` and `ZONE_SET_CAPACITY` are unchanged). Methods added to a service trait: none. Types catalogue entries added: none (K0-D's `ZoneGroup`, `ZoneBounds` entries cover the new views).
- Helper modules: none; `lib_rs.txt` holds the one adapter line `pub mod world_spatial_zones;`.

### Mutation check

68 mutants of `zones.rs` (the views of the packed word, the group place, the two spans' bounds, their empty-run branches, the sets' byte store and its slot, the three group-indexed getters and the switch, the six steps replaced, swapped or left out), targets: the oracle test and the unit tests. The ticket, the counts and each survivor are in the final answer and in the tool's `result.md`.

Runs: 1 oracle run until green; gates as listed in the final answer.

---

## Findings: bt_game_core::world::spatial::zones, plan spatial_zones, rest part B (`rest_spatial_zones_b`: core2/1EA5180.c, 20 functions)

Ported into `world/spatial/zones.rs` from `g1/spatial_zones.md`: `func_800CBC00` (`ZoneBounds::sound_area_has_reverb`, F19), `func_800CBC3C` (`territory_group_at`, F20), `func_800CBD84` (`open_territory_group_at`, F21), `func_800CBDD4` (`region_group_at`, F22), `func_800CC078` (`sound_area_group_at`, F23), `func_800CC338` (`territory_volume_at`, F24), `func_800CC4D4` (`blocker_at`, F25), `func_800CC5E8`, `CC5F4`, `CC61C` (`territory_group_count`, `territory_volume_count`, `territory_blocker_count`, F26, F27), `func_800CC63C`, `CC684` (`territory_volume`, `territory_blocker`, F28), `func_800CC6CC` (`territory_volume_has_walls`, F29), `func_800CC6F4` (`sound_area_volume_at`, F30), `func_800CCAB0` (`region_volume_at`, F31), `func_800CCDF4` (`in_region`, F32), `func_800CCEF4` (`in_sound_area`, F33), `func_800CD08C` (`random_point_in_territory`, F34), `func_800CD1E0` (`random_point_in_territory_above`, F35). Also, written here once because these functions need them: the views of `ZoneVolume` (T2: `kind`, `has_walls`, `value`, `is_blocker`, the four setters, `from_bytes`, `to_bytes`), the three predicates of a volume (H2 to H4) and the group's circle test, `ZoneBounds::volume` (a copy of a pool place), and the cursor's walk (H5, `follow_cursor`). `func_800CCFEC` (the defragmentation) is dropped as the plan says (D-20; no item, no spec entry).

Oracle test `world_spatial_zones`: green at the first run of every specification, apart from the random point's two entries, which needed the test's own sine table and a spec fixture fix (below): 0 mismatches over seven specification files. Verification kind `snapshot` confirmed for all 20 functions (each reads the lists, the sets' table or the volume pool, or draws random numbers whose seed is state).

| Original | Rust | Cases (main spec + bands) | Traps | Mismatches |
|---|---|---|---|---|
| `func_800CBC00` | `ZoneBounds::sound_area_has_reverb` | 3003 | 0 | 0 |
| `func_800CBC3C` | `ZoneBounds::territory_group_at` | 1508 + 307 | 0 | 0 |
| `func_800CBD84` | `ZoneBounds::open_territory_group_at` | 1508 + 307 | 0 | 0 |
| `func_800CBDD4` | `ZoneBounds::region_group_at` | 3112 + 405 | 0 | 0 |
| `func_800CC078` | `ZoneBounds::sound_area_group_at` | 3008 + 307 | 0 | 0 |
| `func_800CC338` | `ZoneBounds::territory_volume_at` | 1596 + 356 | 0 | 0 |
| `func_800CC4D4` | `ZoneBounds::blocker_at` | 1532 + 328 | 0 | 0 |
| `func_800CC5E8` | `ZoneBounds::territory_group_count` | 1500 | 0 | 0 |
| `func_800CC5F4` | `ZoneBounds::territory_volume_count` | 1504 | 0 | 0 |
| `func_800CC61C` | `ZoneBounds::territory_blocker_count` | 1504 | 0 | 0 |
| `func_800CC63C` | `ZoneBounds::territory_volume` | 1512 | 0 | 0 |
| `func_800CC684` | `ZoneBounds::territory_blocker` | 1509 | 0 | 0 |
| `func_800CC6CC` | `ZoneBounds::territory_volume_has_walls` | 1512 | 0 | 0 |
| `func_800CC6F4` | `ZoneBounds::sound_area_volume_at` | 3096 + 398 | 0 | 0 |
| `func_800CCAB0` | `ZoneBounds::region_volume_at` | 4344 + 1140 | 0 | 0 |
| `func_800CCDF4` | `ZoneBounds::in_region` | 5240 | 0 | 0 |
| `func_800CCEF4` | `ZoneBounds::in_sound_area` | 3000 | 0 | 0 |
| `func_800CD08C` | `random_point_in_territory` | 2021 | 0 | 0 |
| `func_800CD1E0` | `random_point_in_territory_above` | 2189 | 0 | 0 |

### How the specifications are built

Six files, generated by a script of the porter's (the generator is not part of the repository; the files are plain TOML): `spatial_zones_territories.toml`, `_regions.toml`, `_sound.toml` (one list each, counts 4, 4, 4, with the other two lists empty), `_bands.toml` (all three lists with fixed volumes) and `_random.toml` (the random point), next to part A's two files. Every spec has the block `D_8012AE80` (counts and pointers to group arrays, the sets' table 0 or 1 per set), the pool `D_8012AF60` (a pointer to a pool of 15 volume elements, each field of each volume a field of the layout so that the test draws realistic numbers: centres within 30 units, half heights and whole radii 0 to 40, squared radii 0 to 1600, flags any) and groups whose packed word, run handle and counts are consistent: the packed word is built from byte fields (volume count times two plus the switch bit, blocker count), the run's start and length are fixed per group. The territories' groups are (3 volumes, 2 blockers), (2, 1), (3, 0) and an empty group without a run; the regions' and sound areas' use the same four runs (the regions' switch is random per case, their sets 0 to 3 with the table 0 or 1).

- **Group and volume indices:** `first_try`, the volume and blocker indices and the cursors' stale volumes go beyond a group's own run (up to 3 for a group of 2 volumes), because the original does not test them; they stay inside the pool, which the port also requires. A group index 3 (the empty group, no run) is used only by functions that read no volume of it (the counts, `func_800CC4D4`).
- **Bands** (`spatial_zones_bands.toml`): volumes at the centre (20, 20, 20); the query point is `(s, s, s)` (an array input takes one special value in all its elements) with `s` at 20 and at the height ends 15 and 25 and one float step on either side of each. Separate groups isolate each comparison: a volume of half height 5 with a huge radius (the height ends alone), a volume of half height 100 with the squared radius 50 (the radius alone: 2 * 5^2 at s = 15 or 25), a territory group with two blockers of the same two kinds (the index among the blockers tells which one held), the regions' kinds 1 (span test or height test) and 2 (no height test), a region group of a kind-4 volume (the height test of a kind without bit 0 or bit 1: low end included, high end excluded), a group whose circle has the squared radius 50, one sound area per kind 0 to 4 and with kind-1 volumes of both edge kinds, and a territory group whose packed word names no blocker while its run holds a second element that would hold the point (the blocker count byte decides, not the run). The asker's height 0, 10 and 300 and the kinds 1, 2, 3, 4, 6 are specials, so that `top` and `bottom` reach the centre's height exactly.
- **Cursor** (C21): no file of its own; the cursor's group and volume are `i32[1]` inputs drawn from -1 to 2 and -1 to 3 with the specials -1, 0, 1, 2, 3, which reaches every one of the plan's six cases in the regions' and sound areas' files (the unit test `the_cursor_walk_follows_the_original_order` names them one by one).
- **Random point** (C24): the seed is the state word `D_8012C7F0` (specials 0, 1, 0xFFFFFFFF, 12345); the group (0 to 2) has a blocker over part of its single volume (a first try that lands in the blocker, a second try after it), the second a blocker that covers its first volume whole (the draw repeats until it picks the second one, 100 units away), the third none. The sine table is installed by the test (`trig::install_tables`, D-18). The adapter's test world stops a case after 20000 draws (a mutant or a port that loops would otherwise hang the test).
- **Addresses:** the getters `func_800CC63C`, `CC684` return the address of a pool place; the port returns a copy. The adapter derives the original's address from the port's own span (`volume_span(...).start + index`, part A's verified spans) and returns it only if the copy equals the pool's bytes at that place; otherwise a token no address of the original matches. \[A\] The oracle therefore compares the copy's content and the place's arithmetic, not an independent derivation of the place.
- **Bool results** are compared as the original's `0` or `1`.

### Deviations from the plan

None. (F19 to F35 and the helpers H1 to H5 are as planned; `ZoneVolume`'s views, which the plan lists as T2 and the leaf also uses, are written here because the queries need `kind`, `has_walls` and `from_bytes`; the leaf's setters are written and unit tested but have no oracle entry, as there is no original function of this TU for them.)

### C lookups

I read the C of the TU's functions of this part before writing them (the specification needs each one's K&R details); what the plan did not say and the C showed:

- `func_800CBC00` (plan unclear): reads a `u16` at +0x14 of the first volume, the high half of the flag word, `& 1` = bit 16; no check of the volume count.
- `func_800CC4D4` (plan unclear: the order): the blocker count byte of the packed word is tested first, and the run is not looked at when it is 0; the index is the place's difference from the end of the volumes.
- `func_800CC338` (plan unclear: the order): `first_try` is read before the end of the volumes is fetched; a blocker decides first.
- `func_800CBDD4` / `func_800CCAB0` (plan unclear: where `top` and `bottom` are computed): `top = y + height * 0.5f`, `bottom = y - height * 0.5f`, computed once per query, in `f32` from the `int` height.
- `func_800CD08C` (unverifiable: randomness): the order of the draws per try is the volume, the angle, the distance (drawn as the argument of the position step, after the angle), the height; the height is drawn as `next_float_in(5 - half, half - 5)` and added to the copied centre's height.
- `func_800CCEF4`: the fourth parameter is not used.
- Survivor lookups: see the mutation check.

### Findings

- **[G, latent]** `func_800CC338`, `CC6F4`, `CCAB0`, `CC63C`, `CC684`, `CC6CC`, `CBC00`, `CD08C`: the volume at `first + index * 0x18` of a group's run is read with no test of the index against the run or of the place against the pool; a group without a run reads from address 0, a missing pool through NULL. Deviation: the port panics, "zone bounds: a volume lies beyond the volume pool: the original reads the memory beside the pool", "zone bounds: a volume is read without a volume pool: the original reads address 0", "zone bounds: a volume of a group without a run is read: the original reads beside address 0". An index beyond the group's run but inside the pool is reproduced (the original reads the next element). Glitch candidate; `deviations.md`; unit tests.
- **[G, latent]** The territories' group indices of `func_800CC338`, `CC4D4`, `CC5F4`, `CC61C`, `CC63C`, `CC684`, `CC6CC`, `CD08C`, and the regions' and sound areas' of `func_800CC6F4`, `CCAB0`, `CBC00`, are not tested against the list: panic "zone bounds: the territory group index is beyond the list's groups" (and part A's two messages). Glitch candidate; `deviations.md`.
- **[G, latent]** `func_800CBDD4`, `func_800CCAB0`: the group's `set` field is the index into the 200-byte sets' table with no test; the port panics with part A's message "zone bounds: the set index is beyond the sets' table". Glitch candidate; `deviations.md`; unit test.
- **[G, latent, reproduced]** `func_800CD08C`: no bound on the retries (a group whose blockers cover all its volumes never returns); a group with a volume count of 0 reads the first element of its run (the draw `next_int_in(0, 0)` is 0). Reproduced, no panic.
- **[D]** `func_800CBD84`, `CC338`, `CC6CC`, `CD1E0` are K&R wrappers that pass registers through; `func_800CCEF4`'s fourth parameter is unused. `decomp_notes.md`.
- **[E]** the six pointer loops of the original over a group's volumes and blockers are iterations over the two spans of part A; the territory test (repeated five times in the C), the regions' two tests (three times each) and the sound areas' by-kind test (three times) are the predicates H2, H3, H4; the two cursor functions share one walk (H5).
- **[E]** the random point is returned (O6): `random_point_in_territory(world, group) -> Vec3`; the original writes through the pointer its caller passes, and `func_800CD1E0` raises the height of the same point.
- **[A]** the volume getters hand out a copy (O14, the plan's assumption: no caller found writes through the address).
- **[A]** the random spec's fixture can loop for ever for a seed that always draws the blocked volume; none of the seeds of the run does (the first version of the fixture looped because the special value 0 for a volume's centre moved the second volume under the blocker; the centres no longer take it).
- Narrowed domains: none beyond part A's; the group, volume and set indices are the original's `int`s and the port panics outside what it can address (rows above).
- Deferred entries closed: none. Changes to code on main: none (everything is added below K0-D's declarations in `zones.rs`; the part A adapter's `GROUPS` constant went from 3 to 4 for the lists of four groups). Methods added to a service trait: none (`ZoneWorld` already holds `random_point_in_territory_above` and every other method this part reaches; no method was added). Types catalogue: complete entries for `ZoneVolume`, `ZoneGroup` and `ZoneBounds` with origins, views and fields (`types.toml`; checked on a scratch copy of the catalogue with `types_classify`'s validation: 0 problems).
- Helper modules: none; `lib_rs.txt` holds the one adapter line `pub mod world_spatial_zones;` (already in `lib.rs`).

### Mutation check

191 mutants of `zones.rs` (the volume's bytes and views, the three predicates and the group's circle, the pool read and the runs, each group query, each volume query, the cursor walk, the random point and its draws), one oracle target per function (`SPATIAL_ZONES_ONLY`) and the unit tests. First job `w5-0001`: 176 caught, 6 caught-unit, 1 build-error, 8 survived.

- `caught-unit` (6): the setters, `value` and `is_blocker` of `ZoneVolume` (m013 to m018) have no original function of this TU (the leaf `zone_bounds` uses them; no oracle entry exists); only unit tests can see them.
- `build-error` (m001): "build over 600 s", a starved slot, not a compile error; re-run.
- Survivors, and what was done: m047, m048 (the region test's height ends for a kind without bit 0 or 1) were a gap: no kind-4 volume at the edges; closed with a kind-4 region volume in `spatial_zones_bands.toml`. m112 (the blocker count byte not asked) was a gap: closed with the territory group of the bands whose run is longer than its packed word names. m157, m162, m164, m165, m166 (the cursor walk's stores for values or paths that a consistent world never reaches: a negative volume other than -1, a miss of the volume search for a group the group search just found, which cannot happen because both use the same test) are unreachable through the oracle; pinned by the unit test `the_cursor_walk_stores_each_step_as_the_original_does`, which drives the walk with closures. Re-run with `--only`: see the final answer for the ticket and counts.

Runs: 6 oracle runs until green (the random point needed the sine table and a fixture fix; the rest was green at the first run), 2 runs of each gate before the report.
