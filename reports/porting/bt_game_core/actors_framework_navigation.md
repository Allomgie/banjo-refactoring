## Findings: bt_game_core::actors::framework::kit::util (from `su/baddie/Dll.c`; wave 4a, step K0-g3)

Of the plan `g3/navigation.md` (48 functions in four kit modules) step K0-g3 ports 1,
the level-0 core: `subaddieDll_entrypoint_2` as `kit::util::assign_territory_at`. The other
47 are K1 and the plan's rest.

Specification `verification/specs/bt_game_core/actors/framework/navigation.toml`,
adapter `port_tests/src/actors_framework_navigation.rs`, oracle test
`port_tests/tests/actors_framework_navigation.rs` (500 cases).

### Functions ported

| Original | Rust item | Cases | Mismatches | Cases and traps |
|---|---|---|---|---|
| `subaddieDll_entrypoint_2` | `kit::util::assign_territory_at` | 500 | 0 | the group query answers -1, 0, 1, 5, 126, 127, 128, 200, 254 and random in about two thirds of the cases, the volume query -1, 0, 1, 62, 63, 64, 65, 127; the territory word over 0, all ones and the masks of both fields; the stubs' log (`func_800CBC3C(point)` then, only with a group, `func_800CC338(point, group read back, 0)`) is compared |

The group is stored plus one in seven bits and **read back** before the second query: a result
of 127 stores 0 and counts as none, one of 200 stores 73 and the volume query gets group 72; the
volume is stored plus one in six bits (63 stores 0). Unit tests cover all of these.

### Bridge, call sites and shared files

No `PendingFramework` method is replaced. Shared files: `kit/util.rs` (the module K0-D
created). The port's world uses `SpatialWorld::territory_group_at` and `territory_volume_at`
(declared by K0-D; the plan calls the second `zone_volume_at`).

### Deviations from the plan

None.

### Narrowed domains and glitch candidates

None.

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `subaddieDll_entrypoint_2` | plan unclear (the read-back) | `actor->route = group + 1; if (actor->route == 0) return 0;` tests the 7-bit field after the store, and `actor->route - 1` (the field's value, not the query's result) is the group of the second query; `actor->node = volume + 1` stores six bits. The plan says the same ("stored plus one and read back"); nothing new |

### Findings

- **[E]** The group and the volume go through `TerritoryFlags::set_territory_group` and `set_territory_volume` (K0-D's views, which wrap in their fields), and the read-back through `territory_group` and `has_territory`.
- **[A]** The two territory queries are `world::spatial`'s (4b), stubs here; the oracle draws their results from the special values of both fields.


## Step K1 (wave 4a)

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `subaddieDll_entrypoint_1` | `kit::util::assign_territory_here` | 500 | 0 | the point is the actor's own position (+4); `subaddieDll_entrypoint_2` of the TU runs for real, the stubs get the reference to the position inside the actor |

Deviations from the plan: none. C lookups: none. Glitch candidates: none. Mutation: see the final report (targets `nav`).
