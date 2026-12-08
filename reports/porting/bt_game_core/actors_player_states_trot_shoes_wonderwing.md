## Findings: bt_game_core::actors::player::states::{talon_trot (situations, shoes), wonderwing} (wave 4d, unit `s2/trot_shoes_wonderwing`; plan `s2/trot_shoes_wonderwing.md`; from `overlays/bs/btrot.c` and `overlays/bs/bwhirl.c`, overlays `bsbtrot` and `bsbwhirl`)

The unit has **70 functions: 70 ported and compared, none deferred, none dropped** (`bsbtrot_entrypoint_28` to `_55`
and the four helpers `func_80802380`, `func_808025D8`, `func_808029D8`, `func_80802A4C` of `bs/btrot.c`, and all of
`bs/bwhirl.c`). `func_80800EA0_bsbwhirl` is the merged hook the plan names (F42): it has no function of its own in
the port, the table of `bsbwhirl_entrypoint_28` carries its alias and it is compared through that entry. Both TUs
are set to "ported" in the mapping fragment.

Modules: `states::talon_trot::situations` (the rest, the knocked-back and the drone states; 12 functions),
`states::talon_trot::shoes` (the springy step jump, the claw clamber jump, walk and idle and their sessions; 20),
`states::wonderwing` (the nine helpers and the seven states with their getters; 37). Two edits of U2's code, both
with its aliases and tests kept green: `talon_trot_idle_enter` calls the new `play_trot_idle_loop`, and `row` of
`talon_trot` is `pub(super)`. Services are narrow traits (`TalonTrotSituations`, `TalonTrotShoesServices`,
`WonderwingServices`; the bounds `TalonTrotSituationBounds`, `TalonTrotShoesBounds`, `WonderwingBounds` compose them
with U2's `TalonTrotBounds`); no new data type, so there is no types fragment, and nothing is deferred.

Oracle: four specifications (`verification/specs/bt_game_core/actors/player/states/talon_trot_situations.toml`,
`talon_trot_shoes.toml`, `wonderwing_helpers.toml`, `wonderwing_states.toml`; 3000 random cases per entry after the
specials), adapters `port_tests/src/actors_player_states_talon_trot_situations.rs`,
`..._talon_trot_shoes.rs`, `actors_player_states_wonderwing.rs`, tests
`port_tests/tests/actors_player_states_{talon_trot_situations,talon_trot_shoes,wonderwing}.rs` (the wonderwing has two,
`spec_` and `helpers_spec_`): 69 entries, 0 mismatches, each test well under 400 s (28 s, 71 s and 113 s). The numbers
of oracle and gate runs and the mutation result are in the final message to the coordinator (a result written here
would change the hashed tree after the mutation job).

The cases' stub answers, the handed-out objects and the out-parameters are zero in a decoded case: the shared
`populate` of the helper module draws them as `harness::check` does (`stub_outputs`), redraws the small codes the
decisions are made on (the hit reaction's class, the wall's kind, the map's light state, the state a rest ends in)
and, in one case in three, puts the thresholds of the function's own decisions into the blocks the case brings (the
animation's timer on 0.87, the vertical speed on 0, a speed between 1 and 2, the stick's distance on 0, a feather
timer that the frame's delta takes to exactly 2.0, the claw clamber boots on, the phase word on the phase that has a test): a random float and
the spec's specials, which are not drawn into the blocks a struct points to, never hit them.

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bsbtrot_entrypoint_28` | `talon_trot_rest_exit` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_29` | `talon_trot_rest_enter` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_30` | `talon_trot_rest_update` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_31` | `talon_trot_rest_hook` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_32` | `talon_trot_knocked_enter` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbtrot_entrypoint_33` | `talon_trot_knocked_update` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_34` | `talon_trot_knocked_exit` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_35` | `talon_trot_knocked_hook` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_36` | `talon_trot_drone_enter` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_37` | `talon_trot_drone_update` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_38` | `talon_trot_drone_exit` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_39` | `talon_trot_drone_hook` | 3000 | 0 | 0 |
| `func_80802380_bsbtrot` | `set_springy_jump_phase` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_40` | `springy_step_jump_exit` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_41` | `springy_step_jump_enter` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_42` | `springy_step_jump_update` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_43` | `springy_step_jump_hook` | 3000 | 0 | 0 |
| `func_808025D8_bsbtrot` | `set_clamber_jump_phase` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbtrot_entrypoint_44` | `claw_clamber_jump_exit` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_45` | `claw_clamber_jump_enter` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbtrot_entrypoint_46` | `claw_clamber_jump_update` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_47` | `claw_clamber_jump_hook` | 3000 | 0 | 0 |
| `func_808029D8_bsbtrot` | `enter_claw_clamber_session` | 3000 | 0 | 0 |
| `func_80802A4C_bsbtrot` | `leave_claw_clamber_session` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_48` | `claw_clamber_walk_enter` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbtrot_entrypoint_49` | `claw_clamber_walk_update` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbtrot_entrypoint_50` | `claw_clamber_walk_exit` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_51` | `claw_clamber_walk_hook` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_52` | `claw_clamber_idle_enter` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_53` | `claw_clamber_idle_update` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_54` | `claw_clamber_idle_exit` | 3000 | 0 | 0 |
| `bsbtrot_entrypoint_55` | `claw_clamber_idle_hook` | 3000 | 0 | 0 |
| `func_80800000_bsbwhirl` | `clear_wonderwing_light` | 3000 | 0 | 0 |
| `func_80800008_bsbwhirl` | `update_wonderwing_light` | 3000 (b10: subnormal switch) | 0 | 0 |
| `func_808000D8_bsbwhirl` | `fade_wonderwing_light` | 3000 | 0 | 0 |
| `func_80800114_bsbwhirl` | `apply_wonderwing_speed` | 3000 | 0 | 0 |
| `func_8080017C_bsbwhirl` | `leave_wonderwing_session` | 3000 | 0 | 0 |
| `func_80800200_bsbwhirl` | `throw_sparkles` | 3000 (b10: subnormal switch) | 0 | 0 |
| `func_808003A8_bsbwhirl` | `wonderwing_next_state` | 3000 | 0 | 0 |
| `func_80800430_bsbwhirl` | `spend_wonderwing_feather` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_28` | `wonderwing_interrupt` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_0` | `wonderwing_start_enter` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_1` | `wonderwing_start_update` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_2` | `wonderwing_start_exit` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_3` | `wonderwing_start_hook` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_4` | `wonderwing_idle_enter` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_5` | `wonderwing_idle_update` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbwhirl_entrypoint_6` | `wonderwing_idle_exit` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_7` | `wonderwing_idle_hook` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_8` | `wonderwing_walk_enter` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_9` | `wonderwing_walk_update` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbwhirl_entrypoint_10` | `wonderwing_walk_exit` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_11` | `wonderwing_walk_hook` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_12` | `wonderwing_jump_enter` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbwhirl_entrypoint_13` | `wonderwing_jump_update` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbwhirl_entrypoint_14` | `wonderwing_jump_exit` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_15` | `wonderwing_jump_hook` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_16` | `wonderwing_end_enter` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_17` | `wonderwing_end_update` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_18` | `wonderwing_end_exit` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_19` | `wonderwing_end_hook` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_20` | `wonderwing_drone_enter` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_21` | `wonderwing_drone_update` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbwhirl_entrypoint_22` | `wonderwing_drone_exit` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_23` | `wonderwing_drone_hook` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_24` | `wonderwing_rest_exit` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_25` | `wonderwing_rest_enter` | 3000 | 0 | 0 |
| `bsbwhirl_entrypoint_26` | `wonderwing_rest_update` | 3000 (b10: subnormal switch) | 0 | 0 |
| `bsbwhirl_entrypoint_27` | `wonderwing_rest_hook` | 3000 | 0 | 0 |

Unit tests (`talon_trot::{situations,shoes}` and `wonderwing`; 38 run under the filter `talon_trot wonderwing`, with U2's): every state table names its four
hooks in the order exit, enter, update, interrupt (`fn_addr_eq`; the thin interrupt of a hook is the named function
of the original's table), the four interrupt hooks that wrap a shared answer reach it (the stand-in world stops the
test), and 16 order tests on a recording world (the oracle's stubs record the call, not the block, so the order of a
service call and a write of the player's block is not seen by it): each test reads, from inside the service, what
the service would see of the block (the animation's index, the gravity, the target speed, the scratch words, the
camera rotation right's bit, the controller's subrange end) and pins the original's order.

### Deviations from the plan

| Plan id | What I did instead | Why | Evidence |
|---|---|---|---|
| §5 services | Three narrow traits and not one (`TalonTrotSituations`, `TalonTrotShoesServices`, `WonderwingServices`), composed in bounds | the coordinator's note (12): a narrow trait over a method on a widely implemented trait | the traits |
| the wonderwing's bounds | `WonderwingBounds` composes U2's `TalonTrotBounds` with the wonderwing's services | the wonderwing walk and the jump use the trot's stick and floor helpers | `wonderwing.rs` |
| `func_80800EA0_bsbwhirl` | no function of its own: the merged hook of the table (F42) | the plan's F42 | verified through `bsbwhirl_entrypoint_28` |
| the concrete world | holds ROM tables in `set_light_color` and `run_sparkle_script` (the light colour and the sparkle script's table), read from the machine by the adapter | R-1.10: no value of a ROM table in the port, the specification or the report | `actors_player_states_talon_trot_world.rs` |
| B-10 | thirteen entries (eight of the wonderwing, five of the trot; spec key `b10`), see the DEVIATIONS section 5 rows | the console flushes subnormal float results, the port keeps them or stops in `truncate_to_i32` | fragment `deviations_sec5.md` |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800BABB8` call of `func_80800200` (`throw_sparkles`) | disassembly | the second argument is the scalar 0 and the table is on the stack; the fade is `_chlightfader_entrypoint_1(light, 0.25f, 2, light)` |
| `func_80800430_bsbwhirl` | disassembly | `_suinv_entrypoint_0(&state, failure, success, item, amount)`: the pointer is the caller's `next` object here and a local on the stack in the update functions |
| `bsbtrot_entrypoint_32` | disassembly | `func_800F1EA4` stores +0.0 and returns 0 when x == 0 and z == 0, else it calls the arctangent: the port's `yaw_towards_point(..).unwrap_or(0.0)` is the same |
| the other functions | none | |

### Glitch candidates and narrowed domains

- Every conversion of a float to an integer (`truncate_to_i32`: the sparkle box of `throw_sparkles`, the angle
  helpers) stops on NaN or a value beyond `i32` with the message "floating-point exception: float-to-int conversion
  of ... is out of range", as the original's trap does: the spec's `traps = "float_to_int"` compares the two; this is
  no deviation. Unique panic message of the unit.
- B-10 (subnormal intermediates, see Deviations): the specs of `func_80800200_bsbwhirl`, `bsbwhirl_entrypoint_5/9/13/21/26`
  (the sparkles' direction), `bsbtrot_entrypoint_32` (the knock-back's heading), `bsbtrot_entrypoint_48/49` (the wall
  walk's speed ratio), `func_80800008_bsbwhirl` (the light's position) and `bsbwhirl_entrypoint_12`,
  `func_808025D8_bsbtrot`, `bsbtrot_entrypoint_45` (the jump's heading) carry `b10`, each with the reason it is
  unreachable through the callers.

### Declarations

No new `types.toml` entry (traits and function items only); the helper `WonderwingBounds` and the three service traits
are Rust-only. Fragments in `workers/w2/integration/`: `mapping.toml` (bs/btrot.c and bs/bwhirl.c "ported"),
`lib_rs.txt` (four `pub mod` lines), `decomp_notes.md` (four rows), `deviations_sec5.md` (the B-10 rows).

### Deferred closed

None (the unit had no deferred entry and opens none).

### Helpers

New `port_tests/src` modules without `pub const SPEC: `:

- `actors_player_states_talon_trot_world` (the concrete world: the three service impls on U2's `TrotWorld`, the
  tables, `candidate_with`, `populate`).

### Mutation check

Generated once (`scripts/make_mutants.py`, 626 mutants), then frozen; 124 appended with new ids (swaps of adjacent
call statements, the wonderwing's `row` arm swaps): 750 mutants on 70 targets (every function has at least one; the
alias `func_80800EA0_bsbwhirl` through `bsbwhirl_entrypoint_28`), two unit commands. Seven are build-error and stay in
the file (swaps that do not borrow-check or compile). After the first round the survivors were closed by the
`populate` draws, the threshold pokes, the interrupt and order unit tests above and the b10 switches; the rest are
marked `expect = "equivalent"` with a reason true for their exact site (51):

- `talon_trot_shoes-A127`: the zero written to the phase word is overwritten by the phase function called next: its arm 1 does not read the word and its last statement stores the phase 1.
- `talon_trot_shoes-A128`: the zero written to the phase word is overwritten by the phase function called next: its arm 1 does not read the word and its last statement stores the phase 1.
- `talon_trot_shoes-A155`: set_subrange stores the fractional part of the start (start - truncate(start)): 1.0 gives the same 0.0 as 0.0, so the stored subrange is the same.
- `talon_trot_shoes-A178`: set_end_and_duration stores the fractional part of the end through set_subrange: the f32 sum 0.6 + 1.0 is exact (1.6000000238) and 1.6 - 1.0 gives back the f32 0.6, so the stored end is the same.
- `talon_trot_shoes-A191`: the zero written to the phase word is overwritten by the phase function called next: its arm 1 does not read the word and its last statement stores the phase 1.
- `talon_trot_shoes-A192`: the zero written to the phase word is overwritten by the phase function called next: its arm 1 does not read the word and its last statement stores the phase 1.
- `wonderwing-A371`: min.y is never read after it is set: only x and z of the box are used and its y is the constant 250.
- `wonderwing-A372`: max.y is never read after it is set: only x and z of the box are used and its y is the constant 250.
- `wonderwing-A375`: with max.x == min.x the swap exchanges two equal values; a +0.0/-0.0 pair cannot occur because min.x and max.x are the sums of the velocity with the 250-scaled sines of two angles 45 degrees apart, and a zero of one sign in one of them needs a sine of exactly zero there, which the other angle cannot have.
- `wonderwing-A378`: with max.z == min.z the swap exchanges two equal values; a +0.0/-0.0 pair cannot occur because min.z and max.z are the sums of the velocity with the 250-scaled cosines of two angles 45 degrees apart, and a zero of one sign in one of them needs a cosine of exactly zero there, which the other angle cannot have.
- `wonderwing-A496`: set_subrange stores the fractional part of the start (start - truncate(start)): 1.0 gives the same 0.0 as 0.0, so the stored subrange is the same.
- `wonderwing-A529`: set_subrange stores the fractional part of the start (start - truncate(start)): 1.0 gives the same 0.0 as 0.0, so the stored subrange is the same.
- `talon_trot_situations-B3`: play_trot_idle_loop writes the animation controller only (it reads the shoes mode) and set_model_facing writes the facing only: disjoint fields, no service call between.
- `talon_trot_situations-B6`: set_target_speed and set_target_yaw store two different fields of the physics block and nothing reads either between them.
- `talon_trot_shoes-B17`: set_target_speed and set_gravity store two different fields of the physics block and nothing reads either between them.
- `talon_trot_shoes-B25`: the controller's reset stores the playback type, timer, start flag and position, smooth transition, subrange, durations, direction and timing mode but neither reads nor writes the animation index that set_animation_index stores.
- `talon_trot_shoes-B26`: the two controller setters store different fields (the animation index and the duration) and nothing reads either between them.
- `talon_trot_shoes-B27`: the two controller setters store different fields (the duration and the transition duration) and nothing reads either between them.
- `talon_trot_shoes-B28`: the two controller setters store different fields (the transition duration and the start position with its flag) and nothing reads either between them.
- `talon_trot_shoes-B29`: the two controller setters store different fields (the start position with its flag and the subrange) and nothing reads either between them.
- `talon_trot_shoes-B30`: the two controller setters store different fields (the subrange and the playback type with the looping flag) and nothing reads either between them.
- `talon_trot_shoes-B31`: set_playback_type stores the playback type and the looping flag; start() reads the smooth transition, the index, the start flag and position and the direction and writes the animation object, never the playback type or the looping flag.
- `talon_trot_shoes-B32`: set_target_yaw stores the target yaw; apply_trot_speed reads the stick and the shoes and stores the target speed: disjoint fields and no service call between.
- `talon_trot_shoes-B34`: set_vertical_velocity and set_gravity store two different fields of the physics block and nothing reads either between them.
- `wonderwing-B63`: the stick's reset_zones and the appearance's set_expression store in different blocks and nothing reads either between them.
- `wonderwing-B66`: the two vectors min and max are separate locals: the direction helper writes each from the angle alone.
- `wonderwing-B67`: the two vectors min and max are separate locals: each gets the velocity added, neither is read by the other's statement.
- `wonderwing-B69`: set_target_speed and set_zone_max store in different blocks (physics, stick) and nothing reads either between them.
- `wonderwing-B70`: set_zone_max(0) and set_zone_max(1) store in two different elements of the zone table.
- `wonderwing-B71`: set_zone_max(1) and set_expression store in different blocks (stick, appearance) and nothing reads either between them.
- `wonderwing-B72`: set_expression and the sparkle angle store in different blocks (appearance, scratch words) and nothing reads either between them.
- `wonderwing-B73`: the sparkle angle (scratch float 1) and the feather timer (scratch float 0) are two different words and nothing reads either between them.
- `wonderwing-B81`: play_loop_smooth writes the animation controller only and set_speed_range the duration range of the block only: disjoint fields.
- `wonderwing-B86`: the controller's reset stores the playback type, timer, start flag and position, smooth transition, subrange, durations, direction and timing mode but neither reads nor writes the animation index that set_animation_index stores.
- `wonderwing-B87`: the two controller setters store different fields (the animation index and the duration) and nothing reads either between them.
- `wonderwing-B88`: the two controller setters store different fields (the duration and the transition duration) and nothing reads either between them.
- `wonderwing-B89`: the two controller setters store different fields (the transition duration and the start position with its flag) and nothing reads either between them.
- `wonderwing-B90`: the two controller setters store different fields (the start position with its flag and the subrange) and nothing reads either between them.
- `wonderwing-B91`: the two controller setters store different fields (the subrange and the playback type with the looping flag) and nothing reads either between them.
- `wonderwing-B92`: set_playback_type stores the playback type and the looping flag; start() reads the smooth transition, the index, the start flag and position and the direction and writes the animation object, never the playback type or the looping flag.
- `wonderwing-B93`: set_target_yaw stores the target yaw; apply_wonderwing_speed reads the stick and stores the target speed: disjoint fields and no service call between.
- `wonderwing-B95`: set_vertical_velocity and set_gravity store two different fields of the physics block and nothing reads either between them.
- `wonderwing-B99`: the two controller setters store different fields (the subrange and the duration) and nothing reads either between them.
- `wonderwing-B100`: the two controller setters store different fields (the duration and the playback type with the looping flag) and nothing reads either between them.
- `wonderwing-B101`: set_playback_type stores the controller's playback type; set_wonderwing_jump_phase stores a scratch word of the player block: different blocks and nothing reads either between them.
- `wonderwing-B106`: the two controller setters store different fields (the smooth transition flag and the direction) and nothing reads either between them.
- `wonderwing-B107`: the two controller setters store different fields (the direction and the animation index) and nothing reads either between them.
- `wonderwing-B108`: the two controller setters store different fields (the animation index and the duration) and nothing reads either between them.
- `wonderwing-B109`: the two controller setters store different fields (the duration and the playback type with the looping flag) and nothing reads either between them.
- `wonderwing-B110`: set_playback_type stores the playback type and the looping flag; start() reads the smooth transition, the index, the start flag and position and the direction and writes the animation object, never the playback type or the looping flag.
- `wonderwing-B111`: the turn control's set_mode and the physics' set_target_speed store in different blocks and nothing reads either between them.

The ticket numbers, counts and the hash line are in the final message.
