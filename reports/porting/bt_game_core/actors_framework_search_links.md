## Findings: bt_game_core::actors::framework::kit::{link, zone, custom_hits} (from `su/baddie/link.c`, `zone.c`, `customhits.c`; wave 4a, step K0-g3)

Of the plan `g3/search_links.md` (38 functions in eight kit modules) step K0-g3
ports 6, the level-0 core: two of `link`, both of `zone`, two of `custom_hits`. The
other 32 (`find`, `chase`, `marker`, `section`, `probe`, the rest of `link` and
`custom_hits`) are K1 and the plan's rest.

Specifications `verification/specs/bt_game_core/actors/framework/search_links.toml` (the link),
`search_links_zone.toml`, `search_links_custom_hits.toml` and `search_links_custom_hits_table.toml` (one file per overlay, and a fourth for the one function that returns an overlay address, which the sweep would flag when it moves with the relocation, so that file loads the overlay in `overlays` instead of `overlay`: the runner's
overlay sweep, `i20_further_overlays`, runs a file's functions in the overlay the file names, and the first
version with one file of three overlays failed it),
adapter `port_tests/src/actors_framework_search_links.rs`, oracle test
`port_tests/tests/actors_framework_search_links.rs` (500 cases per function; one candidate and one test run all three files).

### Functions ported

| Original | Rust item | Cases | Mismatches | Cases and traps |
|---|---|---|---|---|
| `subaddielink_entrypoint_0` | `TrackedActor::clear` | 500 | 0 | link with and without a marker; both words cleared |
| `subaddielink_entrypoint_2` | `TrackedActor::validate` | 500 | 0 | no marker (the link stays); the link's number equal to the marker's running number in half of the cases (one off in a quarter of those); the marker's actor inside a vector of one to four actors with random lifecycle words (bit 17 set in half); a failure clears both words |
| `subaddiezone_entrypoint_0` | `kit::zone::refresh_environment_zone` | 500 | 0 | territory bit 18 set and clear (the specials 0x40000, 0xFFFBFFFF); the two stubs `func_800BEC28(0)` and `_glzone_entrypoint_5(model, &position, zone)` in order; the result's low byte lands in bits 31..24 of the presentation word, the other bits stay |
| `subaddiezone_entrypoint_1` | `kit::zone::environment_zone_flag` | 500 | 0 | the stubs `func_800BEC1C()` and `_glzone_entrypoint_4(set, zone)`; returns the callee's byte |
| `subaddiecustomhits_entrypoint_0` | `kit::custom_hits::use_custom_hits` | 500 | 0 | tables 1 to 0xFFFF; behaviour words with bit 31 set and clear; `func_800EC358` runs for real |
| `subaddiecustomhits_entrypoint_1` | `kit::custom_hits::custom_hits_table` | 500 | 0 | returns the address of the table in the relocated overlay (+0x350 from its start) |

Unit tests: `TrackedActor` (valid, reused marker, dying actor, no marker, an index outside the
array), the zone refresh and flag (including the territory bit), the custom hits (the marker's
word, behaviour bit 31).

### Bridge, call sites and shared files

`PendingFramework::refresh_environment_zone` is removed (`world.rs`). Stage F's call site, in
`manager.rs`: `update_actor` (line 275) calls `refresh_environment_zone(world, index)`;
the function's bounds gain `SceneWorld` (line 228). The unit-test world of `manager.rs`
and of `markers.rs` lose the method; the manager's `SceneWorld` impl answers the zone
query. `test_stubs.rs`: `unreached_scene_world` gets `#[allow(unused_macros)]`
(no unit-test world leaves the zone queries unreached any more; the macro stays for the
worlds that will). In the runner: `actors_framework_manager.rs` (the adapter's world implements
`SceneWorld::environment_zone_at`, which logs the two stubs of the original's call) and
`actors_framework_markers.rs` (the method removed).

Stage F's specification `manager.toml`: `_subaddiezone_entrypoint_0` moves from `stubs` to
`allow` (as `subaddiezone_entrypoint_0`, with the file's new `overlays = ["subaddiezone"]`);
its callees `func_800BEC28` and `_glzone_entrypoint_5` are stubs. Stage F's four oracle tests stay
at 0 mismatches.

Shared files touched in the port repository: `kit/link.rs`, `kit/zone.rs`,
`kit/custom_hits.rs` (the modules K0-D created), `world.rs`, `manager.rs`, `markers.rs`
(test world only), `test_stubs.rs`, `manager.toml`.

### Deviations from the plan

None.

### Narrowed domains and glitch candidates

- **Glitch candidate:** `TrackedActor::validate` panics with "kit::link::validate: the marker's actor
  index lies outside the actor array" where the original reads the vector's memory behind the
  actors. DEVIATIONS §1 row (glitch candidate, latent: the running-number test only passes for
  the marker the link was made for, and that marker's actor index is kept current).
- **Narrowed domain (accepted, Q-g3-25 (3)):** `use_custom_hits` takes a `CustomHitsRef`, which is
  non-zero by its type; the original stores any word. Every caller passes a table. The
  specification draws 1 to 0xFFFF.
- A NULL marker of the actor of `use_custom_hits` panics with "kit::custom_hits::use_custom_hits: the
  actor has no marker" (\[A\]: every actor of these kinds has one).

### C lookups

| Function | Kind | What the C or the assembly showed that the plan did not say |
|---|---|---|
| `subaddiezone_entrypoint_1` | \[D\] site | the C declares `void`; the assembly (`oracle_build/us`) calls `_glzone_entrypoint_4` last and returns with its result in `$v0`; the callee (`gl/zone.c` entry point 4) returns the zero-extended byte `set[zone]`. The specification returns `u8` and the stub returns a `u8`; confirms the plan |
| `subaddiezone_entrypoint_0` | plan unclear (the order of the two stubs, the test) | assembly: bit 18 is tested first (`sll 13`, a branch on the sign), then `func_800BEC28(0)`, then `_glzone_entrypoint_5(model, actor + 4, zone byte)`, and the result is stored with `sb` into the byte at +0x78; nothing new |
| `subaddiecustomhits_entrypoint_0` | plan unclear (the arguments) | the table is the second argument, passed through in `$a1` to `func_800EC358`; bit 31 of +0x74 is `ori 0x80` on the byte at +0x74. Nothing new |
| `subaddiecustomhits_entrypoint_1` | plan unclear (the result) | returns the address 0x80800350 (`lui`/`addiu`) of the overlay's data; the adapter names it from the overlay's start |
| `subaddielink_entrypoint_0`, `_2` | plan unclear (the compare) | the id compare is a signed word against an unsigned shifted halfword (`(u32)id >> 1`), the actor test `!func_80106790(marker)->unk64_17`; the first test is evaluated first and the actor only when it passes. Nothing new |

### Findings

- **[D]** `subaddiezone_entrypoint_1` returns the callee's byte though declared `void`. DECOMP_NOTES row.
- **[G, latent]** `validate` on an index outside the array (above). DEVIATIONS §1 row.
- **[E]** The original's two calls per zone function (the zone model, then its query) are one `SceneWorld` up-call each; the adapter logs both stubs, the pointer to the actor's position being a reference into the actor's object.
- **[E]** `CustomHitsRef::MODEL` is the kit's table; the adapter maps it to the table's address in the relocated overlay.
- **[A]** The marker of a link that passes the running-number test belongs to an actor inside the array.
- **[A]** The oracle's `custom_hits_table` compares the table's address as a pointer (the symbol at or below it and the offset); a wrong table is a different offset.


## Step K1 (wave 4a)

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `subaddielink_entrypoint_1` | `TrackedActor::track` | 500 | 0 | a marker (never NULL in the case: with NULL the original calls `subaddielink_entrypoint_0`, which has its own entry; the port's `None` path is covered by a unit test) |
| `subaddielink_entrypoint_4` | `TrackedActor::actor` | 500 | 0 | the result is the reference to the actor's slot in the case's vector, 0 for a stale link; `subaddielink_entrypoint_2` of the TU runs for real |

Deviations from the plan: none. C lookups: none (the two functions are read in full: `_1` stores the marker and its stamp shifted right by one, `_4` returns the marker's actor if `_2` says the link is valid). Glitch candidates: none beyond K0's `validate`.
