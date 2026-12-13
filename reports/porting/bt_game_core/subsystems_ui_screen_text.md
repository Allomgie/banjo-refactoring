## Findings: bt_game_core::subsystems::ui::{intro_text, screen_adjust, screen_draw} (wave 4d, l4/screen_text, TUs `overlays/ch/intro/text.c`, `overlays/gc/introtext.c`, `overlays/ch/screenadjust.c`, `overlays/fx/dialog.c`)

24 functions (4204 bytes): the title card of a map (kind 0x3B0, nine functions, with the ROM lookup and the flag of `gcintrotext`, five), the screen adjust of the options (kind 0x1E8, five) and the dialog pictures (five, a record of eight words with two draws).

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `chintrotext_entrypoint_0` (descriptor getter) | `intro_text::kind` | 20 | 0 | 0 |
| `func_8080000C` / `func_80800130` / `func_80800154` / `func_808003EC` / `func_8080051C` | `first_update` / `on_remove` / `update` / `draw` / `enter_state` | 300 each | 0 | 0 |
| `chintrotext_entrypoint_1` / `_2` / `_3` | `show_intro_text` / `show_map_intro_text` / `spawn_intro_text` | 300 each | 0 | 0 |
| `gcintrotext_entrypoint_0` / `_1` / `_2`, `func_808000C8`, `func_808001AC` | `disable_intro_texts` / `intro_texts_disabled` / `intro_text_for_map`, `IntroTextTables::record` / `is_excluded` | 400 each | 0 | 0 |
| `chscreenadjust_entrypoint_0`, `func_80800000` / `func_8080016C` / `func_808001E0` / `func_8080037C` | `screen_adjust::kind`, `update` / `on_message` / `draw_brackets` / `draw` | 20 / 400 each | 0 | 0 |
| `fxdialog_entrypoint_0` to `_4` | `DialogPictures::reset` / `set_origin` / `set_scale`, `draw_dialog_model`, `draw_dialog_sprite` | 300 each | 0 | 0 |

### Design

Per leaf one narrow services trait (one method per callee the oracle stubs: `IntroTextServices`, `ScreenAdjustServices`, `DialogDrawServices`), a `…Bounds` supertrait with a blanket impl, free functions over it; the ROM content (`IntroTextTables`: 199 records, 26 excluded maps, 3 timing rows) comes through `IntroTextData` and is read by symbol, never written in code. The two kinds are `ActorInfo<W>` builders (`kind()`, hooks compared with `fn_addr_eq` in the unit tests). The card's block 1 is `IntroTextLines` (ten `IntroLine`s), `IntroPlacement` has the three styles (`from_raw` panics beyond). `ScreenAdjust` is the local block (+0x18). `DialogPictures` is the HUD's record (`Hud::dialog_pictures`).

### Deviations from the plan

| Plan | Done instead | Why |
|---|---|---|
| `glglobalsettings` entries 5 and 6 run for real (overlays) | they are two service methods (`screen_offset`, `set_screen_offset`) and stubs in the spec | running them needs the whole progress and video worlds; their own units verify them; here arguments and results are compared |
| `chbaddiesetup_entrypoint_4` etc. as the plan's names | `defer_intro_text(IntroTextWords)` (four words in the parameters' order of `chintrotext_entrypoint_3`; the original passes the last two swapped) | |
| `func_800FFAB0` through the framework | `remove_actor` service | as the other leaves (stubbed in the spec) |
| plan: first line's font never written | the C writes `styles[1]` (= line 0) in the first update; ported as is | read from the decomp |

Root edit: `crates/bt-game-core/src/subsystems/ui.rs`: the provisional `pub struct DialogPictures {}` is replaced by `pub use screen_draw::DialogPictures;` (the `mod` lines existed). `IntroPlacement` (provisional `Top`/`Bottom` in `intro_text.rs`) is replaced by the three styles; its users (`UiWorld::show_intro_text`, `test_stubs`, `paths/script.rs` passes a `u8`) compile unchanged.

### C lookups

`ch/intro/text.c`, `gc/introtext.c`, `ch/screenadjust.c`, `fx/dialog.c` (decomp, read-only); the fade direction (`func_800F12D4(timer, 0, length, 255, 0)` for the fade in, `(…, 0, 255)` for the out) was found wrong by the first oracle run and fixed; disassembly (`objdump` of the build) for `func_800E71B8` (calls `_gldialog_entrypoint_1`, run for real with the overlay listed) and the closure of the real helpers (`func_800F12D4` reaches `func_800F1434`, `func_8001395C`). No ROM values appear in code, specs, tests or this report: the tables are read by `[[rom]]` symbols, the timing rows (rows 0 and 1 are equal in the ROM) are drawn `[[state]]` words written to `D_808007A0`.

### Glitch candidates and narrowed domains

- Placement above 2 (the first line's height is an undefined stack slot), timing row above 2 (reads beside the table), line count above 9 (the original would overwrite its own arrays): the port panics; the game writes only literals 0 to 2 and at most nine lines; the spec draws nothing beyond.
- A NaN offset or stick traps on both sides (float to int).
- A scale of 0 or below leaves the dialog scale as it was (both sides).

### Helpers

`subsystems_ui_screen_text_world` (worlds of the screen adjust and the dialog pictures), `subsystems_ui_intro_text_world` (world of the card and the lookup). Both without `pub const SPEC: `.

### Declarations

`integration/mapping.toml` (four TUs `ported`), `types.toml` (`IntroPlacement`, `IntroFont`, `IntroLine`, `IntroTextLines`, `IntroTextRecord`, `IntroTiming`, `IntroTextTables`, `IntroTextWords`, `IntroStrings`, `ScreenAdjust`, `DialogPose`; `DialogPictures` stays as catalogued), `lib_rs.txt` (three adapters). Specs: `ui_intro_text.toml`, `ui_intro_text_descriptor.toml`, `ui_intro_text_lookup.toml`, `ui_screen_adjust.toml`, `ui_screen_adjust_descriptor.toml`, `ui_screen_draw.toml`.

### Deferred

The services repeat callees of other families (flags, strings database, kerned text, fade, rectangle fill, model and sprite renderers); they fold into the owners' traits later. Filling `IntroTextTables` from the ROM is the loader's call.

### Unit tests

intro_text 23, screen_adjust 10, screen_draw 7: descriptors with `fn_addr_eq` per hook and the actor id, line cutting (hash, newline, nine lines), the layouts of the three placements, every state of the machine, fades, draws, the spawn, lookups, `IntroPlacement` round trip and panic, block 1 round trip, the stick's dead zone and limits, the message, the brackets' order, the dialog's call order, the zeroed default.

### Oracle and gate runs

Oracle runs `w3-o0001` to `w3-o0006` (draw 1, adjust 1, intro 4: first the TOML object type, then the allow list for `func_800F1434`/`func_8001395C`, then the fade fix); last runs: draw 5 entries 1500 cases, adjust 6 entries 1620 cases, intro 14 entries 4420 cases, 0 mismatches. Gate (`gate_full.sh 3 --no-stamp`): two runs. The first was RED (the intro tests installed a sine table that differed from the other modules' tests, 19 failures in the whole lib; one `float-as-int` lint in `screen_draw.rs`), both fixed; the second is GREEN in 771 s (917 runner tests passed, lib 4176 passed, clippy, doc, lint, spec and mapping checks).

### Mutation check

`scratch/gen_mutants.py` generated 302 mutants once (five hand mutants for `draw` were appended later, see below) (operator, literal and statement-deletion mutants of the three modules: it 150, sa 60, sd 48; 28 hand-written for hooks, operator-less bodies and the lookup; 21 for the worlds' argument routing). Tickets `w3-0001` (122: sa, sd, sw), `w3-0002` (90), `w3-0003` (90), each with full targets (per original) and the module's unit tests.

Build errors (no arithmetic or index site): `sa-0037`, `sa-0038`, `sa-0046`, `sa-0047`, `sd-0009`, `sd-0011`, `sd-0027`, `sd-0028`, `it-0053`, `it-0055`-`it-0058`, `it-0123`, `it-h-first-hook`, `it-h-placement-first`; not re-run.

Caught-unit only (the descriptor specs compare the address, not the hooks): `sa-0001`, `sa-h-update-hook`, `it-0006`, `it-0059`, `it-h-update-hook`, `it-h-remove-hook`.

Equivalent (flagged `expect`): `sa-0042` and `sa-0045`: `<`/`>` against `<=`/`>=` in the clamp differ only at offset == limit, where the branch returns the limit, the same value; no callee.

Survivors killed by new unit tests (final round `w3-0004`): `sd-0008`, `sd-0010`, `sd-0012`, `sd-0013` (`the_pictures_start_as_the_zeroed_bss`), `it-0105`, `it-0122` (`a_negative_line_count_lays_out_and_draws_no_line`). Final round: see below.

Final round `w3-0004` (the 8 above, on the final tree): 6 caught-unit (`sd-0008`, `sd-0010`, `sd-0012`, `sd-0013`, `it-0105`, `it-0122`), 2 expected-equivalent (`sa-0042`, `sa-0045`); source hash of the result = source hash of the final tree: yes.

After the gate fixes (test helper and one cast) the round `w3-0005` ran `--only sa-0042,sa-0045` on the tree of that time. The coordinator then found that F15 `draw` (`func_8080037C_chscreenadjust`) had no mutant at its own call sites (only the constants it passes), so five hand mutants were appended to the frozen file (the prefix is byte-identical; the file now holds 307): `sa-h-draw-no-inner`, `sa-h-draw-no-outer` (a bracket call dropped), `sa-h-draw-arms-swapped` (outer call with the inner arm), `sa-h-draw-rects-swapped` (outer call with the inner rectangle), `sa-h-draw-order` (inner drawn before outer). Target `a_draw` (the oracle compares the stubbed rectangle fills in order) and the unit test `the_draw_hook_makes_the_outer_then_the_inner_brackets_in_red`. The last round is `w3-0006`: `--only` exactly these five ids, run on the final tree; no source file changed after `w3-0005` except this report, and nothing is edited after its submit. Its hash line is quoted in the final message from `mut.sh result w3-0006`.

Note on the hand mutants `it-h-first-hook` and `it-h-placement-first`: both never compiled (build errors), so they tested nothing; their sites are covered by their siblings (`it-h-update-hook` and `it-h-remove-hook` in the descriptor test, `the_first_line_of_each_placement` in the placement tests).
