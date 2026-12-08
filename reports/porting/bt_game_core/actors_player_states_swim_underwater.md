# Port report: `actors::player::states::swim_underwater` — plan `s3/swim_underwater` (wave 4d)

Worker w6 (porter W4_P04). Status: **ported (65 of 65)**. TU `overlays/bs/wim.c` (Banjo and Kazooie swimming under water) into `states::swim_underwater` and the fifteen submodules `idle, paddle, fast, glide, hurt, spin, bounce, dive, drown, locked, plunge, drone, split_up, wait, pose`; the 8-byte `_bsbswim_entrypoint_n` stubs are not ported (never aliased to the `_bsbanswim` originals, which belong to the banjo swim unit).

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Spec | Cases | Traps | Mismatches | Fix |
|---|---|---|---|---|---|---|
| `func_80800000_bsbswim` | `set_swim_modes` | core | 3000 | 0 | 0 | – |
| `func_80800030_bsbswim` | `enter_dive_session` | core | 3000 | 0 | 0 | – |
| `func_80800104_bsbswim` | `leave_dive_session` | core | 3000 | 0 | 0 | – |
| `func_808001A8_bsbswim` | `session_exit` | core | 3000 | 0 | 0 | – |
| `func_80801084_bsbswim` | `session_exit` | core | 3000 | 0 | 0 | – |
| `func_808017F8_bsbswim` | `session_exit` | core | 3000 | 0 | 0 | – |
| `func_80801D30_bsbswim` | `session_exit` | core | 3000 | 0 | 0 | – |
| `func_808005F4_bsbswim` | `stroke_exit` | core | 3000 | 0 | 0 | – |
| `func_808008CC_bsbswim` | `stroke_exit` | core | 3000 | 0 | 0 | – |
| `func_80800AD0_bsbswim` | `stroke_exit` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_0` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_1` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_2` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_3` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_4` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_5` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_6` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_7` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_8` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_9` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_10` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_11` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_12` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_13` | `hook` | core | 3000 | 0 | 0 | – |
| `bsbswim_entrypoint_14` | `hook` | core | 3000 | 0 | 0 | – |
| `func_808001C8_bsbswim` | `idle::enter` | strokes | 3000 | 0 | 0 | – |
| `func_80800288_bsbswim` | `idle::update` | strokes | 3000 | 0 | 0 | – |
| `func_8080039C_bsbswim` | `paddle::enter` | strokes | 3000 | 0 | 0 | – |
| `func_80800440_bsbswim` | `paddle::update` | strokes | 3000 | 0 | 0 | – |
| `func_80800634_bsbswim` | `fast::enter` | strokes | 3000 | 0 | 0 | – |
| `func_808006DC_bsbswim` | `fast::update` | strokes | 3000 | 0 | 0 | – |
| `func_8080090C_bsbswim` | `glide::enter` | strokes | 3000 | 0 | 0 | – |
| `func_8080097C_bsbswim` | `glide::update` | strokes | 3000 | 0 | 0 | – |
| `func_80800B10_bsbswim` | `hurt::enter` | hit | 3000 | 0 | 0 | – |
| `func_80800C0C_bsbswim` | `hurt::update` | hit | 3000 | 0 | 0 | – |
| `func_80800CE4_bsbswim` | `hurt::exit` | hit | 3000 | 0 | 0 | – |
| `func_80800D30_bsbswim` | `spin::exit` | hit | 3000 | 0 | 0 | – |
| `func_80800D58_bsbswim` | `spin::enter` | hit | 3000 | 0 | 0 | – |
| `func_80800D98_bsbswim` | `spin::update` | hit | 3000 | 0 | 0 | – |
| `func_80800DFC_bsbswim` | `bounce::exit` | hit | 3000 | 0 | 0 | – |
| `func_80800E30_bsbswim` | `bounce::enter` | hit | 3000 | 0 | 0 | – |
| `func_80800E7C_bsbswim` | `bounce::update` | hit | 3000 | 0 | 0 | – |
| `func_80800EC8_bsbswim` | `dive::enter` | surface | 3000 | 0 | 0 | – |
| `func_80800F64_bsbswim` | `dive::update` | surface | 3000 | 0 | 0 | – |
| `func_80801538_bsbswim` | `plunge::enter` | surface | 3000 | 0 | 0 | – |
| `func_808016B8_bsbswim` | `plunge::update` | surface | 3000 | 0 | 0 | – |
| `func_808010B8_bsbswim` | `drown::enter` | drown | 3000 | 0 | 0 | – |
| `func_808011C0_bsbswim` | `drown::update` | drown | 3000 | 0 | 0 | – |
| `func_808013C4_bsbswim` | `drown::exit` | drown | 3000 | 0 | 0 | – |
| `func_80801428_bsbswim` | `locked::enter` | drown | 3000 | 0 | 0 | – |
| `func_808014A0_bsbswim` | `locked::update` | drown | 3000 | 0 | 0 | – |
| `func_808014F8_bsbswim` | `locked::exit` | drown | 3000 | 0 | 0 | – |
| `func_8080182C_bsbswim` | `drone::enter` | split | 3000 | 0 | 0 | – |
| `func_8080186C_bsbswim` | `drone::update` | split | 3000 | 0 | 0 | – |
| `func_808018B0_bsbswim` | `drone::exit` | split | 3000 | 0 | 0 | – |
| `func_808018EC_bsbswim` | `split_up::interrupt` | split | 3000 | 0 | 0 | – |
| `func_80801930_bsbswim` | `split_up::exit` | split | 3000 | 0 | 0 | – |
| `func_8080196C_bsbswim` | `split_up::enter` | split | 3000 | 0 | 0 | – |
| `func_808019E0_bsbswim` | `split_up::update` | split | 3000 | 0 | 0 | – |
| `func_80801ACC_bsbswim` | `wait::interrupt` | split | 3000 | 0 | 0 | – |
| `func_80801B84_bsbswim` | `wait::enter` | split | 3000 | 0 | 0 | – |
| `func_80801C04_bsbswim` | `wait::update` | split | 3000 | 0 | 0 | – |
| `func_80801C0C_bsbswim` | `wait::exit` | split | 3000 | 0 | 0 | – |
| `func_80801C64_bsbswim` | `pose::enter` | split | 3000 | 0 | 0 | – |
| `func_80801CE4_bsbswim` | `pose::update` | split | 3000 | 0 | 0 | – |

Oracle runs: 4 (o0001, o0002 failed before any function ran: the player record's undeclared pointer words were random and the state block's ids were not clamped; o0003 and o0004 green). o0004 is the run on the final tree: 6 of 6 tests, 65 of 65 entries with 0 mismatches, 120 s for the longest test file as a whole. Undefined results: none. Gate runs: 2 (the first red on one lint finding, a long literal run in `tests.rs`; the second on the final tree).

## Findings

- The oracle's two first failures were the test's, not the port's: the harness draws bytes the layout does not declare, so the six block pointers `load_player` reads (model, fall, flags, turn, shoes, stick) are declared as zero words in the specs (`no_*`); the state block's ids and the interrupt halfword are not drawn from the declared range (the harness does not draw the specials of a pointed-to block), so the test's populate step sets them (`BOUNDARY`), the interrupt as a halfword.
- Mutation round 1 (w6-0001) found the oracle blind in four places, closed in the test: the hit's origin equal to the position (the yaw towards it is undefined and the hurt turns to 0), the height above water around the 80 the plunge compares, the interrupt halfword (the wait's code 0x71 path), and the adapter's check of the split-up's particle script (it compared the constant with itself; now the literal).

## Helpers

None: `port_tests/src/actors_player_states_swim_underwater.rs` has `pub const SPEC` (and `SPEC_CORE/STROKES/HIT/SURFACE/DROWN/SPLIT`, `SPECS` = 6).

## Changes to shared files

- `port_tests/src/lib.rs`: `pub mod actors_player_states_swim_underwater;` (fragment `lib_rs.txt`) and its entry in the fuzz registry.

## Deviations from the plan

- The swim entrypoints, the breath, the model's height, the expression, the transformation, the short invulnerability, the lock target, the height above water, the physics type, the control lock's top, the drone's "looks on land" test and the collision search are narrow service methods of `DiveServices` (one per original callee) and not `Player` methods: those owners' items are not on main.
- The hooks' getters return `Option<StateHook<W>>` (the plan's form) built by one helper `row`; the interrupt entries are the thin hooks `answer_interrupt_hook`, `answer_interrupt_later_hook` and the drone's, the split-up's and the wait's own.
- `surface_dive_step` returns the next state; Banjo's own dive (`_bsbanswim`) is left to the banjo swim unit and takes the `SurfaceDive` literals as an argument.
- Open question: `DiveServices` has methods that other families' service traits also have in spirit (`play_step_cycle`, `play_voice_random_pitch`); they could move to one trait at integration.

## C lookups

- The hit reaction (`_bareact_entrypoint_1`, `_4`) and the particle script table (`D_80801F20_bsbswim`, the split-up's bubbles) are ROM state the concrete world holds; the port names only the script's place (`ParticleScriptRef(0)`) and the oracle passes the symbol's address. No table contents are written anywhere.
- The state table (`D_80117F30`, 401 rows of 12 bytes) is the case's state; the port reads the class of the previous, current and next state through it.

## Glitch candidates

- A state id outside the table (the domain keeps ids in 0 to 400) indexes past the table in the original and panics in the port.
- The plunge's speed word (+0x178) lies beyond the four scratch words; the port keeps it in `Player::plunge_speed`.

## Mutation

Round 1 (w6-0001): 744 mutants (643 generated by `scripts/make_mutants.py`, 101 hand-made by `scripts/append_mutants.py`): 697 caught, 15 caught by unit tests, 25 build errors, 7 survivors. Round 2 (`--only`): the survivors, the fixed versions of the 13 pattern mutants that did not build (`swim_underwater_wait-N0` to `N12`, appended with new ids; the 12 `|` to `&` variants in a pattern have no valid form). Equivalent: `swim_underwater_drown-A381` (see `scripts/mark_equivalents.py`).
