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


## Step 4a rest (w6, branch `port/w4a-rest-search-links`)

The plan's remaining 32 functions: `find` (14), `link` 3 and 5, `marker` (2), `sect` (3), `3d` (2),
`customhits` 2 to 5 and `chase` (2, plus `func_808000A8_suchase`, which the plan lists as F23).
Specifications: `search_links_find.toml`, `search_links_link_rebind.toml`, `search_links_chase.toml`,
`search_links_marker.toml`, `search_links_sect.toml`, `search_links_3d.toml`,
`search_links_custom_hits_hit.toml`, and `copy_to` added to `search_links.toml`; one specification per
overlay. Adapter `port_tests/src/actors_framework_search_links.rs` with the helpers
`actors_framework_search_links_{find,kit,world}.rs` (the world of the custom hits is the K1-c1b world
copied and cut down: that file's world stays as it is). The test runs all eleven files; 400 to 500 cases
per entry, 0 mismatches.

### Functions ported

| Original | Rust item | Traps and cases |
|---|---|---|
| `subaddiefind_entrypoint_0`, `_1` | `find::nearest_to_point`, `nearest_to_actor` (each also with the output pointer NULL) | ids from four values (two never-found), kind states, shared markers, ties on whole-unit positions, dead actors, exclude -1/0/5/63 |
| `_2`, `_3` | `first_of_id`, `next_of_id` | the cursor written only on a find; the caller's cursor from -2 to count+2 |
| `_4`, `_5`, `_6` | `actors_of_id`, `actors_of_id_within`, `actors_of_ids` | limit 0 (never stops), 1, the count, 20, 22; the measure as an `fn` input (squared distance and distance: shows the squared radius); lists with a repeat |
| `_7`, `_10` | `target_nearest`, `target_instance` | the +0x3C store written back as the marker pointer; limit boundary; result truncated or -1 |
| `_8`, `_9`, `_11`, `_12` | `actor_by_marker_number`, `count_of_id`, `actor_by_instance`, `actor_by_placement` | 21 and 22 actors of one id (the 20 limit) |
| `_13` | `actors_near` | up to three cubes, ranges of the pool, props with and without bit 0, markers with and without an actor; the 30-actor panic is not compared (the original writes beside its block) |
| `subaddielink_entrypoint_3`, `_5` | `TrackedActor::rebind`, `copy_to` | `subaddiefind_entrypoint_8` runs for real from its overlay |
| `subaddiemarker_entrypoint_0`, `_1` | `marker::props_of_id`, `props_of_id_and_selector` | 0 to 40 found; the 40-pointer array is a state block |
| `subaddiesect_entrypoint_0`, `_1`, `_2` | `section::follow_section`, `section_of`, `probe_section_floor` | every option; `func_801045AC` (store_floor_hit) real over the spare record, snap on and off |
| `subaddie3d_entrypoint_0`, `_1` | `probe::height_between` (GROUND, SURFACE) | hit and miss; B-10 off (DEVIATIONS §5 row) |
| `subaddiecustomhits_entrypoint_2` to `_5` | `custom_hits::sphere_hits_model`, `misses_bounding_sphere`, `hit_sphere` (also without the radius output), `target_sphere` | scale 0, no model, empty skeleton, cache of this frame / another frame / another marker, model and non-model props, mirrored actor |
| `suchase_entrypoint_0`, `_1`, `func_808000A8_suchase` | `chase::nearest_chaser`, `may_chase`, `find_nearest_chaser` | cache frame equal / different, chasing and player-driven bits |

Gate runs: the oracle test was run about 25 times until green (the allow lists and layouts were found by
the runner's messages); `gate_full.sh 6 --no-stamp` once at the end.

### Deviations from the plan

- **F23 `find_nearest_chaser` and the cache's `Default`:** the plan lists the cache with an initial frame
  "no frame has"; K0-D's derived `Default` is replaced by the original's `{-1, None}` (as the plan says).
- **C27 order of the skeleton lookup:** the port asks `bone_matrix_count` before it tests the model: the
  original's `func_801040A8` makes the handle lookup whatever the model is, and the port's `bone_matrices_of`
  is pure, so the lookup is the count's up-call. The queries are pure in the game; the oracle needs the order.
- **C27 `model_has_hit_volumes`:** called (result unused) before the scale test, as the original fetches
  `func_800B2824` there; the plan lists it among the calls.
- **F28 release of resources** goes through the `PendingFramework::release_resources` bridge (the same as
  `spawn.rs`); the coordinator's switch replaces it.
- **`Actor::target`** is `Actor::partner` on main (group 2's name).
- Otherwise none: the signatures of F1 to F37 are the plan's.

### Glitch candidates and narrowed domains

- `actor_by_marker_number`: "kit::find::actor_by_marker_number: an actor has no marker" (DEVIATIONS row).
- `actors_near`: "kit::find::actors_near: the list of 30 or more actors does not fit the original's static
  list" (row); a marker's prop without a marker panics in `CubeProp::marker` (row).
- Narrowed: a limit of the collecting searches is `usize` (the kinds pass constants, never negative); a
  custom-hit pointer `hits` as in K0.
- `hit_sphere`/`target_sphere`: "the actor has no marker" / "the marker has no prop" panics ([A]).

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `subaddiefind_entrypoint_0`, `_1` | plan unclear (constants) | the never-found ids are 0x215 and 0x243 (the second is `KEEPS_LINKED_ACTOR`); the start value of `_1` is 1e10 |
| `subaddiecustomhits_entrypoint_2` (assembly of `func_800AE0B8`, `func_800B2824`) | plan unclear | `func_800AE0B8(block)` is 1 for NULL else the block's first word; `func_800B2824` hands out `model+0x14` or 0 |
| `subaddiecustomhits_entrypoint_5` | plan unclear | the "custom" bit is the prop's flag bit 1 (is_model) |
| `subaddiemarker_entrypoint_0`, `_1` | plan unclear | the id is the second parameter; selector = shape >> 7, yaw = parameter >> 23 |
| `subaddiesect_entrypoint_0`, `_2` | plan unclear (order) | the order of the options; `func_801045AC` gets the hit point and the triangle's flags |

### Findings

- **[G]** three glitch candidates above (DEVIATIONS rows in `integration/deviations.md`).
- **[Q]** B-10 in `3d` (`integration/deviations_sec5.md`).
- **[D]** `subaddiesect_entrypoint_1` return; the "custom" bit; the skeleton lookup order (`decomp_notes.md`).
- **[A]** every actor and prop has a marker; handle 0 is no block of bone matrices; a range with a count
  and no start never occurs (props.toml); the stub's block for a handle is never NULL.
- **[E]** the original's out arrays and their terminators are the adapter's; the hit point of the custom hit
  test is the collision's out-parameter (D7).

### Bridge methods this port replaces

None is removed. `PendingFramework::release_resources` stays (used by `follow_section`; the coordinator
switches it to `resources::release_resources`). Nothing replaces another bridge method.

### Open questions

Q-g3-24 to Q-g3-27 as assumed in the plan (`NEVER_NEAREST` holds 0x215 and 0x243; `kit::marker` name kept).

### Mutation check (rest)

Jobs: w6-0001 (90 mutants: 59 caught, 5 caught-unit, 26 survived), then the stubs' values were fixed
(see below) and the survivors re-run: w6-0003 (31: 23 caught, 4 caught-unit, 3 expected-equivalent, 1
survived), w6-0005 (7: all caught), and a final full job w6-0006 (result in
`workers/w6/mut/w6-0006/result.md`). Findings of the check:

- **A gap of the shared test, found by the survivors:** the byte decoder of `run_oracle` gives stubs no
  values and NULL for every object a stub hands out, so the first oracle runs never reached the hit paths
  of `3d`, `sect` and the custom hits (and `random_bool` stubs were always 0). The test's `populate` now
  draws the stubs' values, extras and objects with `harness::stub_outputs`. Everything stayed green after
  that; the hit paths now run.
- **Equivalent:** m017 (the two measures are symmetric), m023 (an actor without a marker does not exist),
  m038 (the chaser is stored right after the clearing).
- **caught-unit (oracle cannot see; unit tests do):** m036 (the cache's start value: the oracle sets the
  state per case), m025/m026 (the 20-actor limit needs the 21st of one id to carry the instance: unit test
  `an_instance_behind_the_twentieth_actor_of_its_id_is_not_found`), m010 and m015 (ties and the radius's
  exact boundary on whole-unit positions: unit tests).
- **Overlay sweep:** a file with `overlay` and a callee in a second overlay fails the relocated sweep for
  the second overlay's `allow` name; `sect` and `marker` therefore name their overlays in `overlays` only.
- **Domains of the casts:** the normal of the section cast is within ±0.5 per component (a longer normal
  makes the arcsine read past its index table: the original continues, the port panics; unit-length normals
  are the game's); B-10 off for `3d` and the section cast (rows in `deviations_sec5.md`).
- WSL crashes during the job: no ICE occurred; no `incremental` directory was deleted.

## search_links-b (w12, branch `port/w4a-rest-search-links-b`): the rest on main's base

The follow-up that moves the finished rest (w6's 33 functions, unchanged) onto main's base and switches its one
bridge call. No new function; `integration/lib_rs.txt` stays empty.

### The switch

- `kit/section.rs`: `leave_unloaded_section` calls `resources::release_resources(world, actor)` (`func_8010381C`)
  instead of the removed bridge method `PendingFramework::release_resources`; `follow_section` and
  `leave_unloaded_section` are bounded by `ResourceWorld` (which includes `PendingFramework`).
  `enter_loaded_section` keeps `ActorWorld + PendingFramework` (`set_prop_flag` needs the bridge's prop access).
  The module doc no longer says the bridge stays.
- The other kit modules needed no change; on main's base the rest built after this one line.

### The specification change

`search_links_sect.toml`: `func_8010381C` moves from `stubs` to `allow` for `follow_section`, with its own
callees (`func_8010108C`, `func_80100368`, `func_80081D34`, `func_80104504`, `func_80104328`, `func_801042D8`,
`func_80104200`, `freelist_erase`, `freelist_at`, the list of spawn_respawn's lighting entries). New layouts
`FollowActor`, `FollowMarker`, `SectKindInfo`: the actor's vertex instance, surface attachment, mesh effect and
behaviour word (bit 28: takes messages), the marker's point buffer and bone matrices, the kind getter
(`kind_a.info`) and its message hook (`a.on_message`). Stubs of the release's up-calls: `func_80100E18`,
`func_800DBFD8`, `func_800ADFE0`, `func_800D8954`, `func_80106138`. No animation controller and no floor record
(0; they live in pools these entries do not hold; manager.toml releases real ones). `section_of` and
`probe_section_floor` keep their layouts.

Adapter (`port_tests/src/actors_framework_search_links_kit.rs`): `KitWorld` now implements the resource world
(`EngineWorld` with the real `remove_model_points` stub, `ModelRenderWorld`, `PhysicsWorld`, `MeshFxWorld`,
`ModelWorld`, the animation traits unreached) and `ActorWorld::kind_info` through the getter stub, as the
lighting entries of spawn_respawn do; the actor is read with `read_actor` and written back for the words the
release changes. The kit adapters `_find.rs`, `_world.rs` and `_kit.rs` were also brought to main's
`PendingFramework` (the K1-B methods `update_animation`, `release_resources`, `release_floor_record`,
`release_animation`, `kind_has`, `actor_model` are gone from the trait). The scripts of w6 pointed at w6's worker
and are repointed to w12.

### Oracle results on the new base

All search_links specifications: 0 mismatches (`follow_section` 500 cases, 0 traps, 0 mismatches;
`section_of` 500/0/0; `probe_section_floor` 500 cases, 278 traps (the B-10 float-to-int trap, as before), 0
mismatches). The oracle test was run 4 times until green (the first runs: old bridge impls in the adapters, the
kind word of `section_of`'s layout-less bytes).

### Mutation check (search_links-b)

Job w12-0001 (the whole file, 97 mutants: w6's 90 and m090 to m096 for the switched call): 89 caught, 4
caught-unit, 3 expected-equivalent, 1 survived; 0 build-error, 0 not-applied. Result:
`workers/w12/mut/w12-0001/result.md`, source hash `06c7e929d5f1` (snapshot at submit).

- The earlier verdicts repeat exactly (w6-0007: the same 4 caught-unit, 3 expected-equivalent, 1 survived).
- New mutants all caught by the oracle: m090 (call removed), m091 (option test inverted), m092 (tested with the
  collision option), m093 (option bit), m094/m095 (acquired test or-ed / inverted), m096 (call moved into the
  collision option).
- **m063 (the acquired test before the call removed) survives, equivalent:** `release_resources` itself returns
  at once for an actor whose resources are not acquired (so does the original's `func_8010381C`); the test in
  `leave_unloaded_section` is redundant, kept as the original has it. It survived in w6's job too, and is equivalent for the same reason. Marked `expect = "equivalent"` in the job file.
- The final round is `--only m090` on the final tree (see the final answer for its ticket).

### Deviations from the plan, C lookups

None; no C was opened (the oracle explained every difference), and the plan's D-4a-5 is carried out.

### Bridge methods this port replaces

`PendingFramework::release_resources` is gone on main (K1-B); nothing remains of it in the rest.
