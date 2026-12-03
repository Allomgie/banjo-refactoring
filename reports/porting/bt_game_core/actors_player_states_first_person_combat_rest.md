# Port report: `actors::player::states::first_person::combat` (S5, rest)

## Wave 4d unit s5/combat — the first person's combat in `overlays/bs/firstp.c`

Worker w3, session W4_P02. Status: **32 of 32 functions ported and verified** (22 entries of the specification, 10 more through
their callers), all in `crates/bt-game-core/src/actors/player/states/first_person/combat.rs`, below the K-S5 declarations
(`reset_fire`, `clear_fire_state` stay as K-S5 ported them and are in the specification's neighbours). The TU stays `in_progress`.

### Functions: cases, traps, mismatches (oracle run w3-o0005, the last of five; see the last section)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_808026AC` | `animation_pair (Hurt)` | 300 each | – | 0 |
| `func_80802700` | `animation_pair (FirstDeath)` | 300 each | – | 0 |
| `func_80802754` | `animation_pair (SecondDeath)` | 300 each | – | 0 |
| `func_808027A8` | `egg_shot` | 300 each | – | 0 |
| `bsfirstp_entrypoint_3` | `aim_record_field` | 300 each | – | 0 |
| `bsfirstp_entrypoint_4` | `apply_match_ammo` | 300 each | – | 0 |
| `bsfirstp_entrypoint_5` | `apply_match_health` | 300 each | – | 0 |
| `func_80802BE8` | `set_unlimited_ammo` | 300 each | – | 0 |
| `func_80802D50` | `take_fire_request` | 300 each | – | 0 |
| `func_80802F20` | `update_fire` | 300 each | – | 0 |
| `bsfirstp_entrypoint_10` | `fire_egg` | 300 each | – | 0 |
| `bsfirstp_entrypoint_12` | `freeze_hit` | 300 each | – | 0 |
| `bsfirstp_entrypoint_13` | `hit_sphere_anchor` | 300 each | – | 0 |
| `func_80803A84` | `install_hit_spheres` | 300 each | – | 0 |
| `func_80803B04` | `remove_hit_spheres` | 300 each | – | 0 |
| `func_80803B58` | `set_lean` | 300 each | – | 0 |
| `bsfirstp_entrypoint_14` | `touch_other_players` | 300 each | – | 0 |
| `func_80803CD4` | `take_hit` | 300 each | – | 0 |
| `func_80804104` | `start_dying` | 300 each | – | 0 |
| `func_80808F38` | `start_knockback` | 300 each | – | 0 |
| `func_808090D8` | `end_knockback` | 300 each | – | 0 |
| `func_80809198` | `update_knockback` | 300 each | – | 0 |

Private functions, verified only through their public callers (the plan keeps them private): `func_80802C30` (`selected_egg`),
`func_80802C6C` (`play_empty_click`), `func_80802C90` (`has_ammo`), `func_80802CD8` (`spend_ammo`), `func_80802D14`
(`cycle_ammo`), `func_80802E7C` (`start_shot`, with `FirstPersonMemory::begin_shot`), `func_808030E0` (`request_shot`),
`func_808035EC` (`aim_ray`), `func_80803B68` (`lean`), `func_8080911C` (`set_knockback_phase`). `reset_fire` and
`clear_fire_state` (K-S5) are covered by the unit tests and by the callers.

### Deviations from the plan

- **`CombatBounds` instead of the plan's `FirstPersonBounds`**: the combat's trait is `CombatServices` (one method per callee
  the rest of the game answers); `CombatBounds: MovementBounds + ViewModelBounds + CombatServices`. Chosen: narrow trait, no
  deferred entry.
- **Animation pairs are this unit's own tables** (`FirstPersonTables::animation_pair`, kinds Hurt, FirstDeath, SecondDeath, in
  `CombatTables::animation_pairs`): the core unit's pairs are not on main; they join when that unit is ported.
- **`func_80802D14` and `func_80802C90` have no `return`** in the original (checked in the assembly [D]): they pass their
  callee's result on; the port returns it.
- **`func_80808F38` has no store to +0x104** ([D], assembly): the memory's `knockback_variant` is never written by the overlay,
  so `update_knockback` reads the memory's initial value.
- **The hooks** `bsfirstp_entrypoint_10` and `_12` take the slot as their one word; the original asks the stub `func_800F53D0`
  for the player with it. The adapter calls that stub first and then loads the player from the object it returns.
- **`start_dying`**: its call `func_800F7E64` is `become_transformation(slot, 1)` (the first guess, an input freeze, was wrong;
  the oracle showed it), called when the map has no option 8.
- **Out-parameters are results**: `take_fire_request` returns the state, `aim_ray` the origin and the direction.
- **`hit_sphere_anchor`** is the hook the spheres store (`bsfirstp_entrypoint_13`, address `0x800842F0` in the build), passed to
  `set_hit_sphere_anchor` as a function pointer.

### C lookups

Decomp symbols and sizes and the call lists of the 32 functions (`scripts/callees.py`, `scripts/closure.py`), the assembly of
`func_80808F38` (no store to +0x104), `func_80802D14`, `func_80802C90` (no return), `func_80804104` (`func_800F7E64`) and of the
hook arguments of `func_80802E7C`'s callers. The size-0 labels `func_800136E4` and `func_80013B7C` are inner labels of
`func_800136D0` and `func_80013B64`-area functions: they are not allowed by name, their containing functions run for real. No value
of a ROM table is in the code, the tests, the specification's comments or this report.

### Glitch candidates and narrowed domains

- **Egg 0 or beyond the shot table** (`egg_shot`), **an unknown state, record or field** (`aim_record_field`), **a character
  outside 1 to 5** (`animation_pair`), **a shot kind other than 0 or 1** (`take_fire_request`), **hooks queued past the
  session** (`fire_egg`, `freeze_hit`), **a hit-anchor mode other than 1 to 3**, **a match row or column outside the table**
  and **a knockback variant without a row**: the port panics (messages in the code); one DEVIATIONS row each (§1 rows in
  `deviations.md`). The specification draws eggs 1 to 7, characters 1 to 5 and the real tables' rows.
- **Slot 0**: the adapter's roster has one player in slot 0, so the Player layout's slot field has the range [0, 0] and the hooks'
  slot word is 0; the roster's other players of `touch_other_players` are the stub's.
- **Time step**: the frame's delta is drawn from 0.005 to 0.25 s.
- **B-10** (subnormal results): `b10` texts on `fire_egg`, `hit_sphere_anchor`, `start_dying`, `start_knockback`
  (vector and angle helpers) and `end_knockback`, `update_knockback` (walk and physics setters); two rows in
  `deviations_sec5.md`.

### Mutation round

First job w3-0001: 187 mutants, 181 caught by the oracle, 2 caught by unit tests only, 4 survived. Closed or judged:

- `m135` (the slot's shift in the hit's message word): the oracle's roster has one player in slot 0, so the word never shows the
  shift. Closed by the extracted helper `hit_message_word` and a unit test (slot 3); `m136` (same helper, `&` for `|`) is caught.
- `m167` (the fallback yaw of a hit from straight above or below): the oracle test now draws a hit direction with the player's
  own x and z a quarter of the time; the oracle run w3-o0006 passed.
- `m081` (the ray's length): equivalent, `fire_egg` sets the direction's length twice more before it is read.
- `m150` (the stop speed of `start_dying`): equivalent, `start_knockback` sets the target speed again straight after.
- `m009` (the last nibble's mask of `aim_record_field`) and `m045` (`reset_fire` without its call of `clear_fire_state`) are
  caught by unit tests only: the build's records are table data the specification cannot choose, and the oracle's reads of them
  did not show the difference (a unit test with a made-up record does), and `reset_fire` belongs to K-S5's specification, not to this one.

Second job (`--only m081,m135,m136,m150,m167`): `m135`, `m136` and `m167` caught, `m081` and `m150` expected-equivalent.

### Declarations added or missing

Added: `CombatTables`, `EggShot`, `HitOutcome`, `PairAnimation`, `AnimationPairKind`, `CombatServices`, `CombatBounds`, the field
`combat` of `FirstPersonTables`, and the getters `egg_shot`, `aim_record_field`, `animation_pair` on it. Missing: nothing.

### Deferred entries closed

None; none opened.

### Names across groups

`CombatTables`, `EggShot`, `HitOutcome`, `PairAnimation` and `AnimationPairKind` are unique in the catalogue (grep of
`mapping/types.toml`). Another running unit that ports functions of `bs/firstp.c` (w5 `l1/pod_node_cam`, w6 `l9/freeze_chunks`) is
not known to touch the same mapping keys; the mapping fragment changes only `rust_notes`.

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `actors_player_states_first_person_combat_rest` has `SPEC`, `SPECS` and `candidate`. It reuses K-S5's `tables_of` and the
world helper `actors_player_states_first_person_world`.

### Files and fragments

Port: `combat.rs`, `first_person.rs` (the `combat` field), the specification above. Runner: the adapter, the test
`port_tests/tests/actors_player_states_first_person_combat_rest.rs` and `lib.rs` (`pub mod`). Fragments in `integration/`:
`mapping.toml`, `types.toml`, `lib_rs.txt`, `deviations.md`, `deviations_sec5.md`.

### Gate and oracle runs

Oracle runs: 6 (w3-o0001 to w3-o0006; three real runs, two ended on specification set-up errors: missing allow entries and the
inner labels `func_800136E4`, `func_80013B7C`); the last passed 22 entries × 300 cases, 0 mismatches, 0 traps. Oracle runs after the mutation round: w3-o0006 (passed, 22 entries). The gate and the mutation result are in the messages to the coordinator.
