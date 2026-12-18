# Follow-up N1: the catalogue of actor messages and `WorldUnlockEntry` (W4_P02, worker w2)

Base: main bfde9ed, runner 01c8245. No behaviour change: every edit names a value that was already there.
Branches port/fu-catalogue and worker/fu-catalogue. The coordinator's answers of 2026-12-17 to my survey (A, B, C, D, E, F, G) are the scope.

## What changed

### `actors/framework/messages.rs` (the catalogue)
Existing entries with extended docs: `ACTIVATED` (0x95: lens flare, furnace fire, fire kinds, screen adjustment answer it), `PRE_DRAW` (0x1F: the credits' lunch scene),
`MAP_LOADED` (0x49: the heal spell's beam), `STAND_TO` (4: also the first person's release of a frozen egg, `bs/firstp.c`), `TARGET_DETONATE` (5: the keep-out of `physics::deflect` is the third sender).
New entries, each with one doc naming sender(s) and receiver(s) from the decomp:

| entry | value | replaces |
|---|---|---|
| `FELL_OUT` | 0x4D | `bounce.rs` `FELL_OUT` (arg 0) and `steps.rs` `FELL_BELOW_MAP` (arg 1): both args in the doc |
| `DIALOG_AIM_YOURSELF` | 0x52 | `dialog/camera.rs` `AIM_YOURSELF_MESSAGE`, `chuffy/timetable.rs` `MESSAGE_DIALOG_CAMERA` |
| `DIALOG_FRAME_SHOT` | 0x57 | `dialog/camera.rs` `FRAME_SHOT_MESSAGE` |
| `OPTION_EVENT` | 0x20 | `cheats/menu.rs` `OPTION_EVENT`, `chuffy.rs` `MESSAGE_OPTION` |
| `STOOD_ON_TALK` | 0x91 | `chuffy.rs` `MESSAGE_TALK` (named from the sender, `core2/1E6F080.c`) |
| `DRAW_NOW` 0xAB, `ASK_MODEL` 0x8D, `EXPLODED` 0x90, `SKELETON_EXPLODED` 0xF | | the `pub mod messages` of `effects/exploder.rs` (module removed) |
| `BURNING` 0x2B, `IGNITED_BY` 0x92 | | `effects/fire.rs` |
| `RECALLED` 0x78, `QUIET_BLAST` 0x98 | | `submarine/torpedo.rs` |
| `HORN` | 0x19 | `van/component.rs` `HORN_MESSAGE` |
| `ABILITY_LEARNED` | 0x1A | `progress.rs` |
| `DUO_SPLIT_UP` 0x16, `DUO_REJOINED` 0x17 | | `party/duo.rs` `MESSAGE_SPLIT_UP`, `MESSAGE_REJOINED` |
| `HIT_REPLY` | 0x50 | `player/collision/marker.rs` `HIT_REPLY_MESSAGE` |
| `CUTSCENE_PROP_STATE` | 0xBB | `golden_goliath/statue.rs` `AWAKE_MESSAGE` (the value goes to the cutscene prop, actor 0x2B0, from four senders with different arguments: named from the senders' use, not "awake") |
| `PLAYER_DIED` | 0x96 | `state_machine/death_trigger.rs` |

Renames onto existing entries (the local const is gone, the user says `Message::NAME`): `PROBE_MESSAGE` (lens_flare), `REFRESH_LINK` (furnace_fire, and appear_fx's alias of it), `RELOAD_OFFSET` (screen_adjust), `RELOAD` (fire and its users) -> `ACTIVATED`; `DRAW_MESSAGE` (chompas_lunch) -> `PRE_DRAW`; `BEAM_MESSAGE` (heal) -> `MAP_LOADED`; `DEFLECTED` (deflect) -> `TARGET_DETONATE`; the inline `Message(4)` of `player/effects/freeze.rs` -> `STAND_TO`.

### Local after all
- `party/roster.rs` `CLOCKWORK_RECALLED` (0x2C) stays local, with a doc line naming `OWNER_GONE` and why it is not unified (the argument differs; the receiver is not verified).
- `eggs/proximity.rs`: the inline `Message(0x73)` and `Message(0x74)` are now local consts `EGG_LANDED` (the egg has landed) and `EGG_GONE` (the egg is finished or picked up), named from the sender `ch/egg/proximity.c`; the receivers (`bs/firstp.c`, `ch/fpsgame.c`, `ch/quiz.c`) are not read.
- `camera/pod.rs:749` `event == Message(11)` stays inline: it is a pod event of the camera (`Message` is only the type here; the values 1, 3, 4 and 11 are the camera's own events, not actor messages), so I cannot name it with certainty.
- Stay local as agreed: heal's 0x33 pair, 0x4B, 0xB; hatch's 0xA0 and 0x18; chompas_lunch's 0xBC; roster's 0xB5; knockback's 0xA1; cutscene's 0x22.

### A9 `WorldUnlockEntry`
`mapping/types.toml`: the provisional `[[type]]` with its 16 fields (my survey said 14) is deleted, and the sentence about it in `WorldRow`'s summary is dropped. `WorldRow` (same module, size 0x18, same origin) replaces it. The old report `subsystems_progress_world_unlocks.md` is history and stays. `types_classify.py --check` and `check_mapping.py tree` are green.

## Files

banjo-refactoring `crates/bt-game-core/src/`: `actors/framework/messages.rs`; renamed users/declarations in `world/scene/lens_flare.rs`, `world/mesh_fx/furnace_fire.rs`, `subsystems/effects/appear_fx.rs`, `subsystems/ui/screen_adjust.rs`, `subsystems/effects/fire.rs`, `fire/{fire,flamer,static_torch,tests}.rs`, `subsystems/cutscene/credits/chompas_lunch.rs`, `actors/transformations/mumbo/spells/heal.rs`, `subsystems/physics/{deflect,bounce,steps}.rs`, `subsystems/dialog/camera.rs`, `camera/tests.rs`, `world/transit/chuffy.rs`, `chuffy/timetable.rs`, `subsystems/cheats/menu.rs`, `subsystems/effects/exploder.rs`, `exploder/{api,kind,skeleton,tests}.rs`, `actors/hazards/gas_fog.rs`, `actors/transformations/submarine/torpedo.rs` (and its doc link at line 157), `van/component.rs`, `subsystems/progress.rs`, `actors/player/party/duo.rs`, `actors/player/collision/marker.rs`, `golden_goliath/statue.rs`, `actors/player/state_machine/death_trigger.rs`, `actors/player/effects/freeze.rs`, `actors/player/party/roster.rs` (doc line), `actors/player/abilities/eggs/proximity.rs`; and `mapping/types.toml`. No port_tests adapter changed (no name there), no `integration/` fragment, no `lib_rs.txt`.

## Checks
- Unit tests: `cargo test -p bt_game_core --lib`: 5201 passed. rustfmt, clippy `-D warnings` (lib, tests), `cargo doc` (0 warnings), `cargo fmt --check` in both repositories: clean. The last edit after the oracle runs was one doc-link (`torpedo.rs:157`); no code.
- Oracle (`oracle.sh run`, tests only), 28 tests in four tickets (w2-o0001..o0004), every one with mismatches 0: screen_adjust, lens_flare, furnace_fire, appear_fx, fire, fire_flamer, fire_torch, cutscene_credits, mumbo_heal / physics deflect, bounce, steps, dialog_camera, transit_chuffy, cheats_menu, effects_exploder, gas_fog, submarine_torpedo / van, progress, duo, duo_k1b, collision_contact, player_control, golden_goliath_statue, egg_kinds_rest, effect_actors / party_roster.
- Mutants: none. Every body edit is a const name onto the same value (the one place a literal became a const, `proximity.rs`, only names the same number); per file: lens_flare, furnace_fire, appear_fx, screen_adjust, fire (+4), chompas_lunch, heal, deflect, bounce, steps, dialog/camera, chuffy (+timetable), cheats/menu, exploder (+4), gas_fog, torpedo, van, progress, duo, marker, statue, death_trigger, freeze, proximity, roster (doc line only): rename only, no mutants.
- Gate: see the final message.

## Next step (waits for N3/N4 on main, as agreed)
The users in files N3/N4 edit: `states/first_person.rs` (`CALL_OUT` 0x6F, `FIRST_PERSON_RAISED` 0x77, `FREEZE_RELEASE` 0x4 -> `STAND_TO`), `abilities/taxi_pack.rs` `PASSENGER_MESSAGE` 0x44, `clockwork_kazooie/states.rs` `END_MESSAGE` 0x39 (-> `CLOCKWORK_END`).
Two corrections to the survey: (1) `first_person.rs` has its own `PLAYER_DIED: i32 = 0x71` (a different message, sent to the match actor); it is not the 0x96 of `death_trigger.rs`, so nothing of it joins `Message::PLAYER_DIED`. (2) `trex/states/small.rs` carries an `impl Message` with `LARGE_ROAR` (0x1B), `SMALL_ROAR_SHORT` (0x1D), `SMALL_ROAR_LONG` (0x1E): the one pattern my search for `const X: Message` could not see (associated consts in an impl). They belong to the same catalogue question; I did not touch them.

## Step F (W4_P02, worker w2; base main f701856, runner 74e05d1)

The message consts that waited for N3/N4 in `states/first_person.rs` and `abilities/taxi_pack.rs`. The brief said "no survey round, the decisions of N1 apply" (its last line still said "survey first"; I followed the first), so the senders and receivers were read from the decomp, as in N1 (quoting nothing), and decided here:

| local const | value | now | sender / receivers (decomp) |
|---|---|---|---|
| `first_person.rs` `FREEZE_RELEASE` | 4 | `Message::STAND_TO` (existing; its doc already names `bs/firstp.c`) | |
| `first_person.rs` `CALL_OUT` | 0x6F | `Message::CALL_OUT` (new) | `bs/firstp.c` sends it around a point; `ch/door.c` answers it. (`bs/kaz/torpedo.c` etc. have a `case 0x6F` too, but in the player states' interrupt namespace: not this message) |
| `first_person.rs` `FIRST_PERSON_RAISED` | 0x77 | `Message::FIRST_PERSON_RAISED` (new) | `bs/firstp.c` to every actor; `ch/temple/lobbydoor.c`, `ch/tnt/mineshoot.c`, `ch/clinker.c`, `ch/monsterinterior.c` answer it |
| `first_person.rs` `PLAYER_DIED` (an `i32`, to the match actor 0x2C4) | 0x71 | `Message::MATCH_PLAYER_DIED` (new); the call site passes `.0` because `send_message_to_actor_id` takes an `i32` | senders `bs/firstp.c` (twice), `bs/sub.c`, `bs/beemain.c`; receiver `ch/fpsgame.c` |
| `taxi_pack.rs` `PASSENGER_MESSAGE` | 0x44 | `Message::PASSENGER_ID` (new) | `su/baddie/taxi.c` sends it to the spawned passenger with its id; the passenger kinds (`ch/floaty.c`, `ch/sabreman.c`, `ch/terryegg.c`, `ch/boggy/fatboy.c`) answer it |

- The name `MATCH_PLAYER_DIED` cannot be confused with the catalogue's `PLAYER_DIED` (0x96, the death trigger's message to the player's own actors), and the doc of the new entry says so.
- Left alone on purpose: first_person's `CLOCKWORK_STATUS` (0x75, also an `i32` to the match actor): not in the brief; a later pass can treat it like `MATCH_PLAYER_DIED`. `clockwork_kazooie` and `trex/states/small.rs` wait for N4 stage 3 and 2b, as the brief says.
- Files: `actors/framework/messages.rs`, `actors/player/states/first_person.rs` (consts and their five uses only), `actors/player/abilities/taxi_pack.rs` (the const and its one use). No users elsewhere, no port_tests name changed.
- Mutants: none. Every body edit is a const name onto the same value (and `.0` on the same number); per file: `first_person.rs`, `taxi_pack.rs`, `messages.rs`: rename only.
- Checks: unit tests 5208 passed; rustfmt, clippy `-D warnings`, `cargo doc` (0 warnings), `cargo fmt --check` in both repositories clean; oracle (`oracle.sh run`, tests only) one ticket w2-o0001 with 11 tests, all mismatches 0: actors_player_states_first_person, `_aim`, `_camera`, `_combat_rest`, `_movement`, `_part2`, `_states`, `_viewmodel_rest`, actors_player_states_taxi_pack, actors_player_taxi_pack, actors_framework_messages.

## Step F2 (W4_P02, worker w2; base main 8fcd4c4, runner e9e9562)

The last two message consts, read from the decomp as in N1 (senders and receivers, nothing quoted); both have other kinds on the other side, so both went into the catalogue.

| local const | value | now | sender / receivers (decomp) |
|---|---|---|---|
| `first_person.rs` `CLOCKWORK_STATUS` (an `i32`, to the match actor 0x2C4) | 0x75 | `Message::CLOCKWORK_STATUS` (new); the call site passes `.0` because `send_message_to_actor_id` takes an `i32`, as for `MATCH_PLAYER_DIED` | sender `bs/firstp.c` (every frame while a match runs; argument: seconds left in the high half, the owner's slot in the low half); receivers `ch/fpsgame.c`, `ch/quiz.c` |
| `clockwork_kazooie/states.rs` `END_MESSAGE` | 0x39 | `Message::CLOCKWORK_END` (new; the name N1 proposed) | sender `bs/babykaz.c` (three sends: around the player twice, once to the end-level actor 0x418, whose answer 1 means it ends the clockwork itself); receivers `ch/weldarboss.c`, `ch/fantasy/safeswitch.c`, `core2/1E66990.c`, and a `case 0x39` in `ch/crate.c` (that one sits in a switch on a spawn parameter, not checked as a message handler) |

- Files: `actors/framework/messages.rs` (two entries, next to `MATCH_PLAYER_DIED`), `actors/player/states/first_person.rs` (the const and its one use), `actors/transformations/clockwork_kazooie/states.rs` (the const and its three uses). Nothing else changed; no mapping, spec or port_tests edit.
- Mutants: none. Every edit is a const name onto the same value (and `.0` on the same number); per file: `messages.rs`, `first_person.rs`, `states.rs`: rename only.
- Checks: unit tests 5204 passed; rustfmt, clippy `-D warnings`, `cargo doc` (0 warnings), `cargo fmt --check` in both repositories clean; oracle one ticket (w2-o0001), 12 tests, all mismatches 0: actors_player_states_first_person, `_aim`, `_camera`, `_combat_rest`, `_movement`, `_part2`, `_states`, `_viewmodel_rest`, actors_player_first_person, actors_player_first_person_rest, actors_transformations_clockwork_kazooie, actors_framework_messages.
