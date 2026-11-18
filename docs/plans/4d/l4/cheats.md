# Plan: `cheats::{code_chamber, menu}` (from `ch/coderoombits.c`, `ch/eatomenu.c`; decomp FORK `banjo-tooie`)

## 1. Summary

- **Code chamber** (kind 0x3CE, `cheats::code_chamber`): Mayahem
  Temple's Code Chamber. The podium explains the chamber once, locks the
  player into egg aiming near it, and takes egg hits on a 6×5 letter grid
  (4b-1's hit node calls `code_chamber_hit`). Each code of a ROM table
  advances on its next letter or starts over; a finished code toggles a
  cheat, unlocks a menu entry or unlocks all; one special code switches
  to reversed codes. The letters glow when hit (map-mesh vertex colours).
  Its block 0 starts with the subgame's state (`susubgame`, wave 5).
- **Cheat menu** (kind 0x18A, `cheats::menu`): Cheato's podium: talking
  opens an option menu (U1) of the known cheats in toggle mode; toggling
  a row switches the cheat and its look; the pod camera frames the
  podium.

Shape: both are kinds (wave 5's kind pattern: `KindEntry`, typed blocks,
hooks as free functions). The chamber's block 0 is `CodeChamber`, which
embeds the subgame state (`Embeds<SubGame>`, 5c-6's type name); the menu's block 0 is U1's
`OptionMenu` (`OptionMenuAt::Block { owner, block: 0 }`).

## 2. Contract                         (ids C1…)

| Id | Original | R/W | Calls | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chcoderoombits_entrypoint_0`, `func_8080000C` (first update) | block 0 (0x182) | subgame init and config (`_susubgame_entrypoint_0`, `_12`) | none | – | – | – | the descriptor and the subgame row are ROM content | – |
| C2 | `func_80800058` (update), `func_8080033C` (message), `func_8080040C` (dialog done) | block 0; flags 0x6A, 0x6B; the actor's state | player (`func_800F54E4` …), ability 0x16, dialogs (kit `_subaddiedialog_entrypoint_11`), subgame ep4/ep5, `func_800C064C` | none | states 1..5; messages 0x2E, 0x32, 0x95 | – | – | – | – |
| C3 | `chcoderoombits_entrypoint_1` (hit) | block 0 | find actor 0x3CE (kit `_subaddiefind_entrypoint_2`), camera position, hit position | C4's dialogs | – | the grid cell by truncation | cells 6×5 | grid ROM | – |
| C4 | `func_8080052C`, `func_8080077C`, `func_808004B8`, `func_8080091C`, `func_80800998`, `func_80800B40`, `func_80800FDC` | progress per code, reversed flag | 4b-4 cheats (`func_800D3F2C`, `_3E6C`, `_3EC8`, `_3E14`), frontend ep3/ep9 (L2/wave 5), flags 0xC08..0xC0C, 0x668, sounds | none | code actions 1..3 | – | – | the code table is ROM content | – |
| C5 | `func_80800BF4`, `func_80800D90`, `func_80800E28`, `chcoderoombits_entrypoint_2` | the 26 glows | frame timer, easing, `_glid_entrypoint_0` (mesh colour callback), vertex colour blend | none | glow states 0..3 | – | letters 1..26 | the colour row is ROM content | – |
| C6 | `chcheatomenu_entrypoint_0`, `func_8080000C` (empty), `func_80800014` (update), `func_808000D4` (message), `func_80800150` (draw) | block 0 (U1's menu); state | U1, player control (`func_80090708`), reply pointer (`func_80101080`) | U1's update (O9) | states 1..5; messages 0x2E, 0x20 | – | – | – | – |
| C7 | `func_80800194`, `func_80800364`, `func_80800428`, `func_8080052C`, `func_80800800` | the menu's rows | 4b-4 cheats (`func_800D3DD0`, `_3E14`, `_3E40`, `_3F58`, `_3FC0`, `_3FD4`), U1 setters, `func_800F1418` (min) | none | events 0, 1, 2 | – | rows below the known count | colours are ROM content | – |
| C8 | `func_8080058C` (talk), `func_80800668` (open), `func_80800720`, `func_808007B8` (pod camera) | state, actor flag bits (+0x6C) | talk button, dialogs (kit ep2, ep5, ep11), pod camera (`_capod_entrypoint_*`, `_gcdialogcamera_entrypoint_8`) | none | – | – | – | the camera rows are ROM content | – |

Exceptions:

- **O9:** C6's state 4 runs U1's update, whose handler sends message 0x20
  back to this actor (C7 rebuilds or toggles rows of the same menu): the
  menu is re-read after the update (U1's `OptionMenuAt`).
- **O5:** the cheat ids 1..12 are the loops' literals; rows are counted
  from the known cheats; grid cells are checked (0..5, 0..4).

## 3. State                            (ids T…)

- T1 `CodeChamber` (block 0 of kind 0x3CE). T2 the menu's block 0 is
  U1's `OptionMenu`. T3 `CheatTables` (ROM: the code table, the grid, the
  subgame row, the glow colour, the menu's three colours, the pod
  camera's two rows), reached through the content's tables (5-0 T4).

## 4. Types                            (ids T…)

```rust
/// T1 (0x182 bytes).
pub struct CodeChamber {
    pub subgame: SubGame,          // +0x00..+0x18 (wave 5's `susubgame` state, 5c-6's `SubGame`; Embeds<SubGame>)
    pub aiming: bool,              // +0x18 (O1: 0/1, the player was locked in)
    pub reversed: bool,            // +0x19 (O1)
    pub glows: [Glow; 26],         // +0x1C, 12 bytes each
    pub progress: Vec<i16>,        // +0x154, one per code row (the table's length)
}
pub struct Glow { pub value: f32, pub timer: f32, pub state: GlowState }
/// O2 open: written as 0..3 and once as a truncated float (§7): newtype.
pub struct GlowState(pub i32);   // OFF 0, RISING 1, LIT 2, FADING 3
pub struct CodeRow { pub letters: Vec<u8>, pub action: CodeAction, pub argument: u16, pub dialog: u16, pub reversed: bool }
/// O2: 1, 2, 3 (ROM; other values do nothing).
pub enum CodeAction { None, ToggleCheat, UnlockEntry, UnlockAll }
pub struct GridCell { pub letter: u8, pub glow: u8 }   // letter 0xFF: none
/// The kind's state machine (the actor's state field).
pub enum ChamberState { Waiting = 1, Aiming, Explaining, Idle, Answering }
pub enum CheatMenuState { Waiting = 1, NoCheats, Opening, Open, Closing }
```

## 5. Functions                        (ids F…)

`code_chamber` (17):

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F1 | `chcoderoombits_entrypoint_0` | `code_chamber::kind_entry<W>()` (+ `info`) | free | fixed |
| F2 | `func_8080000C_chcoderoombits` | `first_update(world, actor)` | hook | fixed |
| F3 | `func_80800058_chcoderoombits` | `update(world, actor)` (per-state helpers `wait_for_player`, `wait_for_aim`) | hook | fixed |
| F4 | `func_8080033C`, `func_8080040C` | `on_message(world, actor, message, argument) -> i32` (stage F's `MessageHook`: 1 handled), `dialog_done(world, actor, dialog)` | hook / free | fixed |
| F5 | `chcoderoombits_entrypoint_1` | `code_chamber_hit(world, hit)` (4b-1's hit handler) | free | fixed |
| F6 | `func_8080052C_chcoderoombits` | `enter_letter(world, actor, cell) -> bool` | free | fixed |
| F7 | `func_8080077C_chcoderoombits` | `finish_code(world, actor, row) -> bool` | free | fixed |
| F8 | `func_808004B8`, `func_8080091C`, `func_80800998` | `CodeChamber::reset_codes()` (+ `fade_glows`, F12), `reset_reversed()`, `reset_plain()` | methods | fixed |
| F9 | `func_80800B40` | `code_unavailable(world, row) -> bool` | free | fixed |
| F10 | `func_80800FDC` | `unlocked_cheat_count(world) -> i32` | free | fixed |
| F11 | `func_80800BF4`, `chcoderoombits_entrypoint_2` | `update_glows(world, actor)`, `tint_letter(world, index, src, dst, context)` (the mesh callback) | free | fixed |
| F12 | `func_80800D90`, `func_80800E28` | `Glow::light()`, `CodeChamber::fade_glows()` | methods | fixed |

`menu` (14):

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F13 | `chcheatomenu_entrypoint_0`, `func_8080000C_chcheatomenu` | `menu::kind_entry<W>()`; the empty first update dropped (no hook) | free | fixed |
| F14 | `func_80800014_chcheatomenu`, `func_80800150` | `update(world, actor)`, `draw(world, actor, gfx)` | hooks | fixed |
| F15 | `func_808000D4_chcheatomenu`, `func_8080052C` | `on_message(world, actor, message, argument) -> i32` (stage F's `MessageHook`: 1 handled), `on_menu_event(world, actor, row, event)` | hook / free | fixed |
| F16 | `func_80800194`, `func_80800364`, `func_80800428` | `toggle_row(world, actor, row, apply)`, `place_menu(world, actor)`, `fill_rows(world, actor)` | free | fixed |
| F17 | `func_8080058C`, `func_80800668` | `wait_for_talk(world, actor)`, `open_menu(world, actor)` | free | fixed |
| F18 | `func_80800720`, `func_808007B8` | `start_pod_camera(world, actor)`, `stop_pod_camera(world, actor)` | free | fixed |
| F19 | `func_80800800_chcheatomenu` | `known_cheat_count(world) -> i32` | free | fixed |

Environment: `CodeChamberWorld: KindBounds + PlayerWorld + PlayerInputWorld + DialogKitWorld + SubgameWorld + CheatWorld + FrontendWorld + MeshColourWorld + SoundWorld + TimeWorld`; `CheatMenuWorld: KindBounds + UiWorld (U1) + CheatWorld + DialogKitWorld + PodCameraWorld + PlayerWorld` (bundles).

## 6. The cut

- Files: `cheats/code_chamber.rs` (F1 to F12), `cheats/menu.rs` (F13 to
  F19). F6 (~70 lines of C) splits into the per-row loop and the
  after-loop decisions (`settle_letter`), F3 into two state helpers.
- Merges: F8's three resets keep three methods (different rows reset);
  F13 drops an empty hook (the descriptor's slot stays `None`; the
  original calls an empty function: not observable).

## 7. Idioms

- **The glow bug** (`func_80800E28`, assembly read): for a rising glow
  the code stores the remaining fraction × 0.6 into the glow's **state**
  (an `int`), not its timer: the truncation gives 0, so a rising glow goes
  out at once instead of fading. Reproduced (category G, DEVIATIONS row);
  `GlowState` is a newtype because of this store.
- **`func_8080052C_chcoderoombits` returns without a value** after a
  finished code: the result is `func_8080077C`'s (v0, assembly read):
  `true` for a code, `false` for the reversing code. F6 returns it.
- **The hit handler finds the chamber without a null test**
  (`_subaddiefind_entrypoint_2`): no chamber in the map reads through
  null. Panic "code chamber hit without a chamber"; glitch candidate (the
  hit node is in the chamber's map only), DEVIATIONS row.
- **`func_8080052C_chcheatomenu` calls `func_80800428()` without
  arguments** (actor and menu stay in `a0`, `a1`; assembly read,
  category D): F15 passes them.
- **`func_8080040C`'s case 0x1141 falls through to 0x115B** (no effect):
  kept as one arm.
- **State 2 of the chamber falls through into case 3** (empty): no
  effect.
- **Message 0x20 packs row and event** into the argument's halves (U1
  Q-4dL4-6); the menu comes from the reply pointer (`func_80101080`,
  U1 Q-4dL4-4).
- **Row look** (F16): the toggle reads U1's value after the toggle: value
  0 (U1's `is_off`) is the active cheat (green, text `(id−1)·3 + 4`),
  value 1 inactive (red, `+5`), unselectable white with text `id·3 + 3`.
  The literals are code; the colours are ROM.
- `CodeAction` from the ROM: other values only play the sound and the
  dialog (the C's switch has no default).

## 8. Names                            (ids N…)

- N1 "code" (a row of the table), "letter", "glow", "reversed codes"
  (the special code's mode), "known cheat" (unlocked or found).
- N2 the actor's states (`ChamberState`, `CheatMenuState`) from their
  uses.

## 9. For the specification and the adapter

Checked against VERIFICATION §4 in full (2026-11-17); the gaps were
Q-4dL4-27 and Q-4dL4-28 (in `option_menu.md`), built by the runner steps
I20 and I21 (P1-01, 2026-11-18).

- Model: `CodeChamber` field by field (the subgame part as wave 5's
  model, a stub type until then); the menu's block as U1's model. The
  blocks are objects that `func_80100094` hands out (I17).
- Stubs (other groups, world methods on the Rust side): player, dialogs
  (`_subaddiedialog_*`), subgame (`_susubgame_*`), cheats (4b-4),
  frontend (`_gcfrontend_*`), sounds, pod camera (`_capod_*`,
  `_gcdialogcamera_entrypoint_8`), and the following:
  - find actor (`_subaddiefind_entrypoint_2`): `returns = "ptr"` with
    `object = { type = "Actor*", nullable = true }`; its second argument
    is a NULL `ptr`;
  - the mesh colour callback registration (`_glid_entrypoint_0`): its
    third argument is the address of `_chcoderoombits_entrypoint_2`,
    declared `u32`. The adapter passes
    `Call::address_of("_chcoderoombits_entrypoint_2", 0)` for the port's
    `tint_letter` hook (Q-4d-3);
  - in `tint_letter` (ep2), the context's actor (`func_80106790`, an
    object) and its block (`func_80100094`), plus the vertex colour
    blend. `func_800F3320` gets its colour as `{ out = "u8[4]" }` in the
    caller's frame, `src`'s colour as a `ptr` into the input, and the
    colour row as a pointee in the build's data
    (`StubArg::pointee(call.address_of("D_80801318_chcoderoombits", 0), …)`).
    `func_800F2EA0` gets a `ptr` into `dst` and the colour as a pointee
    `"u8[4]"` in the frame.
- ep2's inputs: `src` and `dst` are struct inputs of one layout of four
  `Vtx` (0x40 bytes), and `count` lies in 0..4. ep2 itself is called
  through the registration, so the mesh owner's call is not this file's.
- U1's functions (`_gcnewoption_entrypoint_*`, from `chcheatomenu`) are
  calls into another overlay: they run for real (`overlays` names
  `gcnewoption`, I20, Q-4dL4-27), and the handler they are given is a
  `fn` word compared by name (I21, Q-4dL4-28).
- Bands: the grid cell edges (truncation of `× 1/170`); the podium
  distances 350 and 100; the glow timers 0.2 and 0.6.
- ROM content: T3.

## 10. Considered and rejected

- One kind module for both kinds: they share only 4b-4's cheat table.
- Fixing the glow store: defined behaviour (category G).
- `GlowState` as an enum: the bug stores a computed value (0 in
  practice, but a store of an arbitrary truncation).

## 11. Open questions                  (ids Q…)

- **Q-4dL4-23 (demand on 4b-1, the hit handler's row).** 4b-1's
  `CheatWorld::code_chamber_hit(node, marker)` reaches L4's
  `code_chamber::code_chamber_hit(world, hit)`; the first argument of the
  original (unused) is dropped. Recommended: so.
  **Answered (2026-11-18, P4-04):** applied to 4b-1's plan by its part: `code_chamber_hit`'s argument.
- **Q-4dL4-24 (demand on wave 5, `susubgame`).** The chamber embeds the
  subgame's state (+0x00..+0x18) and calls `subgame ep0, ep4, ep5, ep12`;
  wave 5 declares `Subgame` and its functions; L4 uses a stand-in.
  Recommended: `Embeds<Subgame>`.
  **Answered (2026-11-18, P2-166):** (a): `Embeds<Subgame>`; wave 5 declares `Subgame` and its functions (R-up).
  5c-6 names the type `SubGame`; the plan and the stand-in take that name (`Embeds<SubGame>`; part A's request, 2026-11-18).
- **Q-4dL4-25 (U1 naming).** U1's `is_off`/`set_off` name the raw value
  0, which the cheat menu shows as an active cheat. Keep U1's names (raw
  value) or rename both to `is_first`/`is_second`? Recommended: keep, the
  docs say "value 0".
  **Answered (2026-11-18, P2-130):** keep U1's names; the menu's reading is in the doc.
- **Q-4dL4-26 (function index).** `func_80800BF4_chcoderoombits` (and six functions of `gc/newoption.c`, U1) is
  missing from the 4d function index (30 listed, 31 in the C); planned
  here. Recommended: the index adds it to `cheats::code_chamber`.
  **Answered (2026-11-18, P4-18):** the function index adds the seven functions (this one to `cheats::code_chamber`, the six of `gc/newoption.c` to `ui::option_menu`); a work item of the mapping section (record `APPLY_C.md` §5).

## 12. Checks

- [x] C read in full; 31 functions once each in §5.
- [x] Assembly: `func_80800E28_chcoderoombits`,
      `func_8080052C_chcoderoombits`, `func_8080052C_chcheatomenu`.
- [x] Closed sets: `CodeAction`, the states; `GlowState` newtype (§10).
- [x] Grep: 4b-4 `cheats.rs` (F161 to F168), U1's names, 4b-1's hit
      handler row, L2's frontend, wave 5's kind pattern.
- [x] No values of the tables (codes, grid, colours).
- Not checked: the pod camera's owner (`ca/pod.c`; named in the stubs).
