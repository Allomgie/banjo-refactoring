## Findings: bt_game_core::actors::player (wave 4c, step K0-E: the constructor, the 20 deferred functions, m132/m133)

K0-E makes the player constructible (D-4c-3), gives the runner a test world that holds a `Players`, ports the 20
functions K0-a deferred for want of a roster, adds the oracle entry of `Party::parked` (`func_800F88A0`), and reaches
K0-b's mutants m132 and m133 with unit tests.

Verification: six specifications (21 original functions), all with 0 mismatches; unit tests
for what has a body in the crate; the mutation job (below). `cargo fmt --check`, `clippy -D warnings` (crate and
runner), `cargo doc` with warnings as errors, `check_mapping.py tree` and `coverage`, `lint_port.py` and
`spec_skeleton.py --check` are clean.

## Deviations from the plan

1. **`main_player_rotation` reads pitch, yaw and roll itself.** The plan has the original's `func_800F3E84`
   (`Player::rotation`) under it; that function is not on main (K0-a/K0-b did not port it), so the port reads the three
   blocks' getters in the original's order (`func_8009BFCC`, `yaw_get`, `baroll_get`). The oracle runs the real
   `func_800F3E84` and the three getters, and finds the same values. When `Player::rotation` lands it replaces the
   body with one call.
2. **`restore_camera`, `reveal_screen` and `cover_screen` are `pub`** (the plan keeps them private): their callers
   (`func_800F8D50`, `func_800F9488` and the swap's states) are later steps'.
3. **`set_active` is a free function over the world** (`bt_game_core::actors::player::lifecycle::set_active(world,
   slot, active)`), not `Player::set_active`: it asks the camera service. The deferred entry says `Player::set_active`.
4. **The world functions use the existing traits** (`LifecycleWorld`, `CameraWorld`, `VitalsWorld`,
   `ScreenEffectWorld`), not the plan's stand-in `GroupBounds`; `extent_bounds_of<W: LifecycleWorld>` uses
   `LifecycleWorld::extent` (centre, height, radius: the order of the stub `func_800A3148`'s outputs radius, middle,
   span).
5. **`main_player_yaw` is level 3** (`PlayersState`), not world-bound: it reads `world.player(main).yaw`.
6. **The four oracle specifications of the party are new files** (`party_roster.toml`, `party_parked.toml`,
   `party_world.toml`), not an extension of `party_members.toml`: their callees and worlds differ.
7. **`func_800F5950` has `b10` switched off** (DEVIATIONS §5 row in the fragment): the cylinder's span just above the
   smallest normal float, halved, is subnormal.

## C lookups

Plans first; C only where the plan was thin. Every lookup is a short function of the TUs below, to read the stop points
and the return forms the plan did not give:

| Function | Reason | Found |
|---|---|---|
| `func_800F5950` | the extent arithmetic and the order of the stub's outputs | top = middle + span/2, bottom = middle - span/2, radius from the first output |
| `func_800F53D0`, `54E4`, `5898`, `65D0`, `6B34`, `6BE4`, `80D8`, `82C0`, `86C4` | stop points of the roster's one-liners | `53D0` has no range test; `65D0` reads the level as a byte `D_8012762C`; the others as the plan |
| `func_8008FD48`, `8FE68`, `8FF40`, `80090010` | which getters run | main slot from `func_800F54E4`, then the block getters |
| `func_800F8D80`, `911C`, `9400`, `9444` | the stub calls and their arguments | `_plcamera_entrypoint_12(player, rec+4, rec+0x10)`; `func_800CF840(0)` before and `(1)` after the store of mode 3; `func_800C964C(0xC/0xD)` for 0xA or 1, else `0xE/0xF`; `9400` and `9444` are `int` without a return (decomp note) |
| `func_800F44DC`, `4244` | the stub calls | the store, `func_800A4C88(player)` (no return statement in its definition), `func_8010F9C0(camera, 2 or 1)` |
| `func_800F88A0` | the vector walk | `vector_begin`, `vector_end`, steps of 0x3C, first byte compared |
| `func_800F3E84` | for the deviation 1 | pitch, yaw, roll through the three getters |

## Glitch candidates and narrowed domains

| Function (port) | Where the original reads or writes beside | Port |
|---|---|---|
| `func_800F53D0` (`Players::get`) | the slot is not tested: -1 reads the bss word before the roster (0), other slots read beside the array | `None` for -1, panic "outside the roster of eight" for the rest; DEVIATIONS row |
| `func_800F82C0` (`Players::mark_leaving`) | the slot is not tested: writes beside the byte array | panic "outside the roster of eight"; DEVIATIONS row |
| `func_800F44DC` (`set_active`) | the camera lookup has no return statement; with no camera the original hands on NULL | panic "set_active: the player's view slot holds no camera"; DEVIATIONS row |
| `func_800F8D80` (`restore_camera`) | a NULL record reads address 4 and 0x10 | panic "restore_camera: no parked member at that index"; DEVIATIONS row |

Narrowed domains (the oracle draws the type's whole domain): `Party::parked`, `reveal_screen`, `cover_screen` take a
transformation id (`u8`, drawn 0 to 255); `set_party_mode` takes the party mode (`u8`, drawn 0 to 255; the original
stores the low byte of an `int`); `main_player_transformation` answers a byte (drawn over all 256); `Players::get` and
`mark_leaving` draw the slots the callers pass (-1 to 7 and 0 to 7); `main` is drawn 0 to 7 with a player in every
slot, since the original reads through NULL for an empty slot.

## Deferred entries closed

Seven entries of `mapping/deferred.toml` (the fragment lists them as `remove`): the nine roster accessors
(`core2/1ECE0B0.c`), `func_800F5950` (`core2/1ECE0B0.c`), the four main-player queries (`core2/1E691A0.c`),
`func_800F8D80`, `911C`, `9400`, `9444` (`core2/1ED2190.c`), `func_800F44DC` and `func_800F4244`
(`core2/1ECD170.c`, two entries). `Party::parked` (`func_800F88A0`) was not deferred; it gets its oracle entry.

## m132 / m133

K0-b's mutants `m132-contact` (`disable_marker_collision` enables) and `m133-contact` (`enable_marker_collision`
disables) are reached by the unit test `the_world_switches_disable_and_enable_the_players_marker` in
`collision/marker.rs` (a `Player` in slot 2 with marker 5; `TestWorld` now holds a `Framework` and implements
`ActorWorld`), plus `the_world_switch_of_a_player_without_a_marker_panics`. They are in `scripts/mutants.toml` with the
unit target as the catcher; the result is in the mutation section below. The `expect = "equivalent"` of K0-b's
fragment for these two is wrong from now on and should be dropped.

## Constructor details

`Default` for every block type of `Player<W>` and for `FormData`; `Player::new(slot)` (`doc(alias = "func_800F43A8")`,
every block zeroed but the slot), `Players::new()` and `Default for Players<W>`; `PlayerSlot` derives `Default` (0).

- **Derived** where every field has a default: the plain structs of numbers, flags, `Vec3`, `Option`, arrays up to 32
  and the nested blocks; enums by `#[default]` on the variant of value 0 (about 90 types in all).
- **Hand `impl<W> Default`** where a derive would bind `W: Default`: `Lifecycle`, `PlayerCollision`, `Shoes`,
  `HitSphere`, `HitSpheres`, `Drone`, `PlayerAttach`, `PlayerAnimation`, `Backpack`, `Footsteps`, `Physics`,
  `GotoMove`. **Hand impls for arrays over 32 elements** (`Default` has none): `PlayerFlags` (66 bytes) and
  `FormData` (36-entry tables, a local `table()` with `std::array::from_fn`).
- **The only non-zero initial value:** `PlayerCollision.medium = Medium::Air` (plan g4/collision row C1): the zeroed word is
  not a `Medium` (the closed enum starts at 1) and the lifecycle's init stores 1. All other blocks start zeroed
  (plan g2/lifecycle C7: `new_player` zeroes, `in_transition` 0). The roster's globals are bss: `main` is `PlayerSlot(0)`
  before `init_players`.
- Files outside `actors/player` that got a `Default` derive or impl because a block holds them: `bt_render`
  `EmitterId`, `bt_input` `ButtonHistory`, `world/spatial` `ZoneCursor`, `subsystems/camera/region_tracker`
  `RegionTracker`, `camera/dynamic.rs` `FirstPersonView` struct, `BeeBuzz`, `SubmarineForm`, `VanForm`
  (transformations), `first_person.rs` `FirstPersonView` enum (`#[default] None`), the movement `Roll`, `Yaw`, `Pitch`
  derive lines, `ParkedMember` and `RestForm`. In K0-c's files (appearance, effects, abilities) only derive lines or
  `impl Default` directly below a struct were changed.
- Unit tests (`actors::player::constructor_tests`, 4): a new player is zeroed but for its slot, the collision block starts in
  the air, two players of a slot are equal block for block, a new roster is empty and zeroed.

## Test world

`port_tests/src/actors_player_support.rs` (K0-a's file, extended): the exported macro
`players_world_services!(World, field)` gives a world type with a `Players` field the animation services (unreached)
and `PlayersState`; `RosterWorld { players }`; `players_of(roster_object, objects)` builds the roster from the words of a
case; `word_of_slot`. The adapters with callees hold `&mut Call` and a `Players<Self>` (`LifeWorld`, `PartyCase`).
New stub-macro variants without the methods an adapter implements itself (generated by a script from the
originals, so nothing is hand-edited in them): `k0d_camera_world_stubs_but_k0e`,
`k0d_screen_effect_world_stubs_but_k0e`, `k0d_vitals_world_stubs_but_k0e`,
`unreached_player_volumes_but_extent__lifecycle_world`. In the crate, `actors::player::test_world::TestWorld`
(`cfg(test)`) holds `Players` and a `Framework`.

## Per-function cases, traps, mismatches

| Specification | Functions (port) | Cases | Mismatches |
|---|---|---|---|
| `party_roster.toml` | `func_800F53D0` get, `54E4` main, `5898` slot_count, `65D0` is_controlled_in, `6B34` removing_all, `6BE4` in_use, `80D8` set_main, `82C0` mark_leaving, `86C4` set_previous | about 500 each | 0 |
| `api_by_slot.toml` | `func_800F5950` extent_bounds_of | 500 | 0 (b10 off) |
| `api_main_player.toml` | `func_8008FD48` 400, `8FE68` 406, `8FF40` 406, `80090010` 400 | 1612 | 0 |
| `lifecycle_player.toml` | `func_800F44DC` set_active 306, `func_800F4244` active 300 | 606 | 0 |
| `party_world.toml` | `func_800F8D80` restore_camera 303, `911C` set_party_mode 306, `9400` reveal_screen 307, `9444` cover_screen 307 | 1223 | 0 |
| `party_parked.toml` | `func_800F88A0` `Party::parked`, 2000 populated vectors (605 found, 1395 not found) | 2000 | 0 |

The vector of `Party::parked` cannot be made by the generator (interior pointers), so its test builds the cases
itself (`tests/actors_player_party_parked.rs`: n of 0 to 8 elements in room for eight, ids from {0, 1, 9, 10, 11, 12, 255},
the argument one of them in three of four cases); `vector_begin` and `vector_end` run for real. No traps. Runs while
developing: `party_roster` green at the first run; `api_by_slot` 28 mismatches by B-10, then green with `b10`;
`api_main_player` 406 mismatches by the missing `allow` of `func_800EE7F8`, then green; `lifecycle_player` one run
with the player's word taken as a scalar, then green; `party_parked` green (a first run with 26 hits only, then
the argument biased); `party_world` green at the first run.

## D-4b-5 declarations

`CameraWorld::player_camera(&mut self, PlayerSlot) -> Option<CameraRef>` (`func_800A4C88`; the owner is 4b's
`player_camera`) and `CameraWorld::queue_camera_placement(&mut self, PlayerSlot, &Vec3, &Vec3)`
(`_plcamera_entrypoint_12`; the owner is the `pl/camera` facade), both required, in `subsystems/camera.rs`, grepped on
main first (neither is there). Unreached stubs: `actors/framework/test_stubs.rs`, port_tests `framework_stubs.rs`
(`k0d_camera_world_stubs`) and six port_tests worlds that implement `CameraWorld` by hand
(`subsystems_camera_dynamic_world.rs`, `subsystems_camera_k1b_world.rs`, `subsystems_camera_pc_world.rs`,
`subsystems_cutscene_stubs.rs`, `world_manager/traits.rs`, `world_scene_draw/traits.rs`).

## Mutation and gate results

**Gate (`gate_full.sh 3 --no-stamp`), run 1 (after the code, before the report):** 502 runner tests passed, every port-repo
gate passed (fmt, clippy, test, doc, `check_mapping tree` and `coverage`, `lint_port`, the six `spec_skeleton --check`,
`types_classify`, `gen_tu_map`, runner fmt and clippy) except `check_mapping.py deferred`: it reports the 20 ported
functions as "ported now; remove it from the entry". That is the fragment's job (`integration/deferred.toml`, 6 `remove`
rows), which the coordinator applies; the entries are still in `mapping/deferred.toml` of the worker tree.

**Gate, run 2 (after the report, the last change but this paragraph):** the same: 502 runner tests passed, only
`check_mapping.py deferred` red for the reason above. Oracle runs while developing: about 14 runs of the six tests (listed
under "Per-function cases"), plus the two gate runs; gate scripts (`fmt`, `clippy`, `doc`, mapping, lint, skeleton) ran
three times; unit tests of `actors::player` pass. No rustc ICE occurred.

**Mutation (`mut.sh`):** `scripts/mutants.toml` (also `integration/mutants.toml`), 48 mutants over the roster, the main
player's queries, `extent_bounds_of`, `set_active`/`active`, `set_party_mode`, `reveal_screen`, `cover_screen`,
`restore_camera`, `Party::parked`, the constructor, and K0-b's m132/m133; `mut.sh check`: 48 apply, 0 not applied.

- **Round 1, ticket w3-0001** (all 48; source hash `e4a3157506e9`): 43 caught by the oracle, 3 `caught-unit`
  (`m132-contact`, `m133-contact` by `the_world_switches_disable_and_enable_the_players_marker`, `collision-medium` by
  `the_collision_block_starts_in_the_air_for_want_of_a_zero_medium`: only unit tests can see them, the
  oracle adapters never read the medium or the markers), 1 `expected-equivalent` (`mode-pause-order`: the stub of
  `pause_air` does not read the party's mode, so the order of the store and the call is not observable) and 1 survivor,
  `restore-member` (`restore_camera` reading the member after the asked one). The gap was the adapter's: it gave the
  party one member, so index 0 and "the first one" were the same. **Closed:** the adapter now builds three members with
  the case's record in the middle (index 1) between two others with different cameras.
- **Round 2** (`--only restore-member`) runs on the final tree; its ticket and counts are in the coordinator's message.
  m132 and m133 are caught (by the unit test) in round 1.
