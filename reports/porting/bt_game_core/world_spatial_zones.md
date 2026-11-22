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
