# Wave 4c: reconciliation of the sheets with the author's decisions

Date: 2026-12-22   Commit reviewed: `0ec69ec`   Brief: `claude-workspace/reviews/briefs/wave4c_reconcile.md`

All 37 sheets were held against the decision sources of the brief. Each sheet now has a `Reconciled:` line under `Commit:`. A decision counted only where the author answered or accepted it. Coordinator-only items (DECISIONS_OPEN_4C apart from D-4c-4, APPLY_DECISIONS #10 to #33) were not used.

Sources cited below:
- `QUESTIONS_W4_OPUS` P-ids: the author's answer of 2026-11-18 accepting the catalogue.
- APPLY_DECISIONS #n.
- The planner brief's author rules O1 to O14.
- The group plans' §8 lists of provisional (P) names, where a P-id records their acceptance.

## 1. Withdrawals

| Unit | File:line | Old tag | Decision (source) | File grade before → after |
|---|---|---|---|---|
| player.state_machine | `answers.rs:90` | major | Q-4c3-7: `CODE_…`, `LOOK_…` and `InterruptId` names accepted as provisional (APPLY_DECISIONS #5, plan machine.md) | answers.rs 2.5 → 2.0; requests.rs 2.0 → 1.5 (its share of the same names) |
| transformations.clockwork_kazooie | `clockwork_kazooie.rs:182` | nit | P2-85 (Q-4dT2-3: `ClockworkInput::unlock_clockwork_input` is the player's method) | 1.5 → 1.5 |
| player.abilities.eggs | `cursor.rs:25` | minor | O1 (a byte stored as it comes stays a byte) | 2.5 → 2.5 |
| player.abilities.eggs | `motion.rs:82` | minor | O1 | 2.0 → 2.0 |
| player.collision | `collision.rs:50` | minor | O1 | 2.0 → 2.0 |
| player.appearance | `animation.rs:54` | nit | O1 | 2.0 → 2.0 |
| player.api | `api.rs:344` | minor | P2-61 (Q-4c1-6: one `PlayerWorld` method per main-player function) | 3.0 → 3.0 |
| player.movement | `water.rs:21` | minor | O1 (the ported getters hand the bytes out) | 2.0 → 1.5 |
| player.lifecycle | `handover.rs:85` | minor | P2-82 (Q-4c2-12: handover.md N6, the `Arrival` constants provisional) | 2.0 → 1.5 |
| player.abilities.taxi_pack | `taxi_pack.rs:211` | nit | Q-4c3-7 (`interrupt_48` provisional, APPLY_DECISIONS #5), with P2-61 for the `main_player_` form | 2.0 → 2.0 |

No module grade moved. The recomputed means are state_machine 1.86, movement 1.80 and lifecycle 2.08, and all three stay 2.0.

Findings narrowed, not withdrawn; their severity and the file grades stay:

| Unit | File:line | Part taken out | Decision |
|---|---|---|---|
| player | `player.rs:499` | `AttackKind` names; `FLAG_9`, `FIRST_PERSON_3`; `CODE_94`. `SHOES_3/4/5` and `UNKNOWN_03` stay; the shoe modes have since been named by their owner group. | P2-96, P2-82, Q-4c3-7 |
| player | `player.rs:817` | `removing_all` as `bool` | O1 |
| player.party | `roster.rs:134` | `removing_all` as `bool` | O1 |
| player.abilities.first_person | `first_person.rs:39` | all but `aim_entered` | O1 |
| player.abilities.shoes | `shoes.rs:258` | `alarm_muted`, and the enum direction for `clamber_kind` (the newtype direction stays) | O1, O2 |
| player.movement | `physics.rs:88` | the `bool` demand (the rename stays) | O1 |
| player.state_machine | `state_machine.rs:339` | the `HitSource`/`PushSource` part | Q-4c3-4 (APPLY_DECISIONS #4) |
| player.api | `main_player.rs:611` | the direction "a variant without a side" | Q-4c3-4 |
| player.api | `state.rs:120` | the four tests of trait bits without an owner's name | P2-78 (Q-4c1-4) |
| player.input | `conditions.rs:236` | `on_material_e00` | P2-82 (conditions.md N2) |
| player.collision | `collision.rs:231` | the map 0xB8 and `skip_in_map_b8` | P2-87 (Q-4c4-10) |
| player.lifecycle | `queries.rs:358` | the bare anchors 2, 3, 4, 6, 7, 9 (they wait for 4c-5's names) | P2-82 (queries.md N3) |
| transformations.mumbo | `mumbo.rs:45` | the direction "drop the field" (the R-5.1 name stays) | P2-152 (Q-4dT2-12) |

## 2. Units with no change to any finding

These sheets got only the `Reconciled:` line, and some a note:
- `transformations`, `transformations.bee`, `transformations.detonator`, `transformations.snowball`;
- `transformations.mumbo.wand_glow`, `transformations.submarine`, `transformations.submarine.component`;
- `transformations.van`, `transformations.van.component`, `transformations.washing_machine`, `transformations.washing_machine.component`;
- `player.abilities`, `player.abilities.ammo`, `player.abilities.carry`, `player.abilities.deathmatch_ammo`;
- `player.abilities.egg_selection`, `player.abilities.flamethrower`, `player.abilities.talon_torpedo`;
- `player.effects`, `player.states`, `player.states.memory`, `player.vitals`.

That makes 22 units. The other 15 have a withdrawal or a narrowing (part 1).

The R-1.10 major at `abilities/eggs/cursor.rs:58` stays. ROM_CONTENT_EXCEPTIONS.md has no entry for the cursor's curve tables, and tables are not eligible there (R-1.10a). DEVIATIONS.md records only the cursor's two glitch panics.

## 3. Decisions touching wave 4c but no finding

- P2-65: the hand-over fields typed (`TransformationId`, `Arrival`); supports `handover.rs:51`.
- Q-4c3-11: `FormData` typed by its loader; consistent with `form_data.rs:599`.
- P2-62 (Q-4c2-1): `tapped_r`'s doc corrected to the C; no input finding is about it.
- P2-78 (Q-4c1-4): the party's, duo's and parked member's provisional names; no party finding is against them.
- P2-84: keep `free_mumbo_form`; noted in washing_machine.component.
- P2-87 (Q-4c4-10): the collision modes `NONE_2`, `SWEEP_4`, `HELD_6`, `SWEEP_9` and movement_physics.md's provisional names (`WALK_KEEP_TARGET`, `spare_factor`, …). These names are accepted; the movement and collision findings ask callers to use them, which agrees with the decision.
- P2-92: the bottles bonus word as a field starting at 0; followed.
- P2-69, P2-70: the hit sphere's padding; followed.
- P2-96: the `AttackKind` names. Besides the `player.rs:499` narrowing, it touches the reasoning of the abilities major, which is about something else and stays.
- P2-122: `VanForm`'s and `SnowballForm`'s fields named by T1; cited in van.component and snowball.
- P2-124: T7's stand-in names of the submarine's bytes; cited in submarine.component; no finding is against them.
- Q-5b1-2: the taxi drop's values in the motion anchor; respected in taxi_pack (note only).
- P1-21: an unchecked `PlayerSlot::NONE` keeps the original's behaviour; no finding asks for a panic there.
- Catalogue D1 (out-parameters only for a trap between the stores): the out-parameter findings already apply it.
- ARCHITECTURE D-20: size functions dropped; consistent with detonator and party.
- P2-02: only declared data objects are ROM content; consistent with the R-1.10 verdicts of the sheets.

## 4. Open author questions touching a finding

1. **Offset names for bytes kept only for the comparison.**
   - Question: may a byte that no code reads, kept only so the oracle's comparison has it, carry an `unknown_<offset>` name? P2-42 allows this for 4b-3 only. P2-152 keeps `MumboForm::unknown_00` but says nothing about its name.
   - If yes:
     - `mumbo.rs:45` goes; mumbo.rs and the mumbo module 2.5 → 1.5.
     - The matching major in `interrupt.rs` goes; interrupt.rs 2.5 → 2.0. state_machine.rs stays 2.5 for its DroneRequest major, and the module stays 2.0.
     - The R-5.1 major in `sounds.rs` goes; sounds.rs 2.5 → 2.0, and effects stays 2.0.
   - If no: nothing moves.
2. **Do provisional names lapse once the owner has named the item?**
   - The group-1 plans accept offset and number names (P) "until the owner fixes them" (Q-4c1-4, P2-78). The group-2 plans accept theirs until 4c-5 or group 6 names them (P2-82). I read this as: the acceptance ends when the owner's name exists.
   - The owners have since named every byte involved:
     - the drone's +0x04 and +0x05 as `pass_through` and `rest_on_arrival`;
     - the common state's +0x3C as `casts_shadow`;
     - the model's word +0x84 through `forget_shadow`;
     - the water byte as `dived`;
     - the classes, modes and flags of `state.rs:120`;
     - the shoe modes.
   - So these findings stay:
     - the majors at `api.rs:260`, `main_player.rs:253` and `queries.rs:74`;
     - the rest of `state.rs:120`;
     - `SHOES_3/4/5` in `player.rs:499`.
   - If the author instead keeps (P) names until a later rename pass:
     - api.rs 3.0 → 2.0, main_player.rs 2.5 → 2.0, queries.rs 2.5 → 2.0 and state.rs 3.0 → 2.0;
     - the api module 2.5 → 2.0 (it also reaches 2.0 if only state.rs keeps its major);
     - player.rs: the `SHOES` part goes, and the grade does not move.
   - `conditions.rs:696` (`water_byte_1`) is a fixed name of its plan, not a (P) name, so it stays either way.
3. **G1 for snowball's mode bytes.** G1 is a rule of the detonator plan, and no author record accepts it. If the author accepts G1, snowball's minor goes: the file and the module 2.0 → 1.0 or 1.5, depending on the nits left.
4. **The alias of static symbols** (`intents.rs:350`, `held_intent`). No decision says whether a static function without its own symbol needs `#[doc(alias)]`. If none is needed, the minor goes and intents.rs stays 2.0 (two minors, two nits). The input module stays 2.0.
