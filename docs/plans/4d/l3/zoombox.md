# Plan: bt_game_core::subsystems::dialog::zoombox (from overlays/gc/zoombox.c, decomp dd255b2)

> **PROGRESS NOTE of group L3 (keep current; a resumed run starts here)**
>
> - **Cut into units (final):** U1 `zoombox` (gc/zoombox.c, 78 fn, 2,133
>   lines), U2 `zoombox_data` (gc/zoomboxdata.c, 7 fn, 697), U3 `exec`
>   (gc/dialog/exec.c 31 fn, 1,582, with gc/dialog/Dll.c 1 fn, 124: the
>   module `dialog::state`), U4 `camera` (gc/dialog/camera.c, 19 fn, 326),
>   U5 `first_time` (su/dialog.c, 2 fn, 50).
> - **Done:** all five plans written (`zoombox.md`, `zoombox_data.md`,
>   `exec.md`, `camera.md`, `first_time.md`); declarations compiled, final
>   `cargo check` clean (2026-11-17)
>   (`workers/p4d/l3/src/{world,zoombox,zoombox_data,exec,camera,first_time}.rs`,
>   stand-ins `src/g4` = 4b-4's crate, `src/iface` = the 4d interface
>   scratch, both made by `notes/setup_standins.sh`). Group questions
>   Q-4dL3-1 to -14 are in §11 of this file.
> - **Read in full:** the C of all six TUs (zoomboxdata's table by shape,
>   `notes/scan_portraits.py` counts only); the mapping entries
>   (`notes/l3_mapping.txt`); root C `core2/1E99980.c` (dialog part),
>   `core2/1EAEB40.c` (line state); the callers' C where they pass
>   arguments (newoption, gameselect, exec, root).
> - **§3 documents read as named:** stage F record; 4d interface §1 to
>   §12; QUESTIONS_W4_W5; root plan 4b-4 `dialog.md`; ARCHITECTURE §4.3,
>   §4.10, §4.12, §4.19, §4.20 and the decision log; PORTING_GUIDE §3, §6
>   to §8 and the RULES they cite; VERIFICATION §3, §4; REVIEW_CRITERIA §4,
>   §5; types.toml and the crates grepped (§12).
> - **Next:** nothing in scope; final answer delivered.
> - **Answers applied (2026-11-18):** Q-4dL3-1 to -14, all (P2-107,
>   P3-15, P4-07, P2-01, P2-57, P2-108, P1-26, P1-27; with P2-104 and
>   P4-14 from L1 in `camera.md`); `src/world.rs` drops the three doors,
>   `src/iface` follows the interface's corrected F3/F5. Open: none.
  Round 2 (2026-11-18): `src/iface` copied again from the assembled
  scratch; the scripted dialog's value hook is 4b-4's `ScriptDialogHook`
  (`exec.md` F22, `src/world.rs`, `src/exec.rs`; a stand-in alias in
  `src/g4/dialog.rs`).

## 1. Summary

The zoombox is the dialog box with a portrait: it slides in, opens, types
its strings line by line with a voice blip and a moving mouth, waits or
scrolls at a full page, closes, slides out and resets, each step asked
for by its holder through request bits and reported back through a status
and an optional listener. Holders: the conversation (`dialog::exec`), the
option menus (L4), the game select and the tournament (wave 5).

Shape (R-object, 4d §5.1): one record `Zoombox` (T1), held as
`Option<Box<Zoombox>>`; what touches only the record is a method; what
needs the world (sounds, input, time, the portrait table, the markers,
drawing) is a free function with `&mut Zoombox` beside `&mut W`, reached
by holders through `DialogWorld`. The per-frame update (298 lines) is cut
into the frame's set-up, one step per state and the requests that follow
a status change; the listener is called between the two (F25, F28).

## 2. Contract (ids C)

The record is the oracle's object: every entry point gets it by pointer
(an object of the case, layout of §9). NULL: entry points 0, 2, 4, 20,
23, 26 to 30, 32 to 35, 37, 38, 39, 40 test it once (the holder's
`Option`, 4d T17 [O4]; ep29's 0xFF for none is the holder's); 3, 6 to 19,
21, 22, 24, 25, 31, 36, 41 to 45 do not (a holder with `None` there
panics: the original reads through NULL).

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | ep3, 6, 22, 29, 39 (L4, session, tournament) | r status, voice count, flags, alpha, state | – | none | ep3 the byte (enum, T3), ep29 the halfword | none | any box | – | – |
| C2 | ep7, 8 (exec, L4, session, tournament), 14, 31, ep9 to 13, 15 to 19 (exec, L4, session, tournament) | w strings, counts, requests | – | none | `src` count as given (≤ 8 from exec; ep7 copies `count` pointers: more than 8 panics, the original writes beside the array) | none | count 1 to 8 (exec: at most 8 answers); NULL `src` or 0: refused | strings as references into text blocks (T7) | – |
| C3 | ep17 (session, tournament) | w requests, flags, open values | – | none | – | none | any | – | – |
| C4 | ep20 (exec, L4), 41, 42, `func_80800358` | w wait frames, scroll speed, seconds per char, open duration, two flags | – | none: 1/duration of 0.0 is infinity | the two bytes as the low bytes of `int` | `wait_frames`, `scroll_speed` truncated to `u8` | exec: literals; L4: menu fields (data of the kinds) | – | – |
| C5 | ep21, 23, 24, 25, 43, 44, 45, 40 (L4) | w flag bits; ep40 w lines 1 and 2 (code inserted or removed) | ep24, 25: `func_80802BF4` (falloff, reverb per voice) | none | `enable` tested only (O13: `bool`) | none | any | – | – |
| C6 | ep26 (exec, L4, tournament), 27 (tournament), 28, 30, 38 (L4, root) | w x, rest x, scale, open extent, medium font, colour, alpha, sound set, y, line tops | – | none | ep27 the low byte of each `s16`; ep26's three derived positions stored as `s16` (right side mirrored) | the `s16` stores truncate; ep38 the `int` to `s16` | x: literals and menu fields | – | – |
| C7 | ep5 (exec, L4, session, tournament): **asm port** | w the whole record (§4); r portrait table | `func_80802B94`, ep20, data ep2, `func_80802C80`, ep30, the clears; `func_800E6A00` | none (0.0 to int for +0x1CE) | portrait as given | none | y: exec 0x1C/0xC8/0x72, menus; portrait from dialog assets (data-driven, codes + 12), literals | +0x179, +0x1CE written 0 (O10) | – |
| C8 | ep0 (exec, L4, session, tournament) | r voices | `func_800D52B0`, `func_80800000`, `func_808000DC`, free | none | – | `voice_count` decrements | any | the free as a heap event (served heap) | – |
| C9 | ep4 → F25/F28 (root C0284, L4, session, tournament) | the record; r input, time | controller, time, intro time, RNG, sound channel, audio list, messages, line state, listener | float to int in the slide (`x` from the curve; in range) | – | `typed`, `string_index`, `mouth_index` in `u8` | states 0 to 11 | listener as callback stub (I19) | – |
| C10 | ep2 → F29 (root C0130, L4, session, tournament) | r the record; w the draw lines (+0x060, +0x090) | `_fxdialog` 0 to 4, printer, `_fxfontstring` ep3, `func_800D36C4` | float to int of the portrait's alpha and the text positions | – | none | – | lines passed by reference (D7) | – |
| C11 | ep32, 33, 34 (exec, L4, session, tournament), `func_808004D0` | w text, strings, state, status, flags; ep33, 34 stop voices | sound stops (C8) | none | – | none | states 0 to 11 | – | – |
| C12 | ep35 (exec), 36, 37 (exec, L4) | w speaker, portrait, assets, voices, offsets | `func_800EC370`, data ep1 to 4, sources | none | portrait as given | none | portrait data-driven | – | – |
| C13 | ep1 (exec) [D] | r text | `func_800E7188` (std) | none | the length as `i32` | none | exec's line texts | – | – |
| C14 | the 32 statics (§5) | as their entry points | as above | as above | – | the mouth sequence (§7) | – | – | the scratch of `func_808006E0` (local) |

Exceptions: **O6/D7:** the two draw lines are fields the printer gets by
reference (C10). **O6 returned:** the data's out-parameters (U2 F2, F4).
**O7:** the frame's state steps keep the original's order inside each
step; the requests after a status change (F25b) are the code that follows
the listener's call in every state, moved behind it unchanged (F28's
reason). **O8 (F28):** the conversation's listener writes requests into
the box under update and may free it (exec phase 8): the conversation's
form puts the box back before the listener and looks it up again after.
Stop points: none between stores of a result (no O9 case).

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| the heap block of ep5 (0x1F8) | game state of the holder | `Zoombox` (T1), `Box` (D-20) |
| `D_80803E80` (bss, 32 bytes) | scratch of `func_808006E0` | a local of 33 bytes (written before read; no other reader, grep; Q-4dL3-12) |
| `D_80803E44` (curve), `D_80803E30` (icon sprites, read off `D_80803E80` by negative index) | initialised data | `ZoomboxTables` (T10, ROM) |
| `D_8012B430`/`431`/`432` | the root's line state | through `ZoomboxWorld` (4b-4 F104 to F108) |

## 4. Types (ids T)

As compiled in `workers/p4d/l3/src/zoombox.rs` (each field with its
offset and rule there):

- **T1 `Zoombox`** [fixed 4d T17; fields fixed here, O11]: §2's offsets;
  three arrays of the voices are one `VoiceSlot` per element (T8); the
  speaker's id stays `i32` (-1 none, compared as it is); +0x179 and
  +0x1CE are no fields (O10). L1 lesson: no placeholder left.
- **T2 `ZoomboxState`**, **T3 `ZoomboxStatus`** [fixed, O2]: enums; the
  TU's writers store only the listed values (grep: no writer outside).
- **T4 `ZoomboxRequests(u8)`**, **T5 `ZoomboxFlags(u32)`** [fixed, R-bit,
  O3]: named bits (4d §7: 0x01 to 0x20; the bits of +0x1E4 to +0x1E7).
- **T6 `ZoomboxListener`** [fixed, R-4.3]: the closed set of what the
  game stores at +0x16C (`func_800C01D8`, `func_800C0890`; every other
  constructor call passes 0, grep of the five call sites).
- **T7 `TextRef { block: AssetData, offset }`** [fixed, O14; Q-4dL3-2]:
  the original's `char *`; reads are live (`AssetData` is shared).
- **T9 `VoiceMode(u8)`** [preferred, O2 newtype]; **T10 `ZoomboxTables`**
  [fixed R-1.10]. `Portrait` is U2's T1.
- Catalogue entries (`types.toml`): `Zoombox` (aliases the decomp's local
  views `ZoomBox*`, `ZoomStrings1459`, `ZoomBoxPlacement`, `ZoomState31`,
  `Zoombox_80800FE0_gczoombox` …: one canonical type, R-5.4),
  `ZoomboxState`, `ZoomboxStatus`, `ZoomboxRequests`, `ZoomboxFlags`,
  `ZoomboxListener`, `TextRef`, `VoiceSlot`, `VoiceMode`, `ZoomboxTables`.

## 5. Functions (ids F)

Signatures with their one-line contracts: `workers/p4d/l3/src/zoombox.rs`
(compiled, every item with its `doc(alias)`).

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F2 | ep1 | `TextRef::length` | ported [D: K&R pass-through] | C13 | fixed |
| F3, F4 | ep3, ep6 | `status`, `voice_count` | ported | C1 | fixed |
| F5 | ep7, ep8 | `set_strings`, `set_string` | ported | C2 | fixed |
| F6 | ep9 to 13, 15, 16, 18, 19, 31 | `request_*`, `withdraw_*`, `withdraw_requests` | ported | C2 | fixed |
| F7, F8 | ep17, ep14 | `withdraw_open`, `clear_strings` | ported | C3, C2 | fixed |
| F9 | ep20 | `configure` | ported | C4 | fixed |
| F10, F11 | ep21, 23, 44, 43, 45; ep22 | `set_lit`, `set_sounds`, `set_translucent`, `set_bright_dim`, `set_quick`; `is_lit` | ported | C5, C1 | fixed |
| F12 to F16 | ep26, 27, 28/29, 30, 41 | `place`, `set_color`, `set_alpha`/`alpha`, `set_sound_set`, `set_duration` | ported | C6, C4 | fixed |
| F17 | ep42, `func_80800358` | `set_open_duration` | merged (§6.7: ep42 is a thin wrapper) | C4 | fixed |
| F18 | ep38, `func_80800294`, `func_80800228` | `set_y`, `place_lines`, `line_bounds` | ported | C6 | fixed |
| F19, F20, F21 | ep40, ep39; – | `set_highlighted`, `is_idle`, `jingle_track` (view) | ported | C5, C1 | fixed |
| F22 | `func_8080014C`, `808001D4`, `808005F0`, `80800E24`, `808003D8`, `80801B30`, `80801B90`, `80800470`, `80800364` | `copy_text`, `clear_text`, `pauses_after`, `is_icon_code`, `crossed`, `start_slide_in`, `start_slide_out`, `start_opening`, (`80800364`: `Zoombox::open_step`, porter's helper under F26) | ported | C14 | preferred |
| F23 | ep5 | `new_zoombox` | ported **from the assembly** | C7 | fixed |
| F24 | ep0 | `free_zoombox` | ported | C8 | fixed |
| F25 | ep4 | `update_zoombox` = `advance_zoombox` (F25a) + listener + `follow_requests` (F25b) | split (§6) | C9 | fixed |
| F26 | (ep4's states) | `next_segment`, `type_characters`, `wait_at_page`, `scroll`, `animate_open`, `animate_close`, `animate_slide` | helpers | C9 | preferred |
| F27 | `func_80801BD0` | `set_status` (`true`: changed; the caller calls the listener) | ported | C9 | fixed |
| F28 | ep4 (the conversation's use) | `update_conversation_zoombox` | split by use (§6.7) | C9 | fixed |
| F29 to F32 | ep2, `func_80801424`, `808014A8`, `80800FE0`, `80800E44` | `draw_zoombox`, `draw_box`, `draw_portrait`, `draw_text`, `expand_icons` | ported | C10 | fixed / helpers preferred |
| F33 to F36 | ep32, 33, 34, `func_808004D0` | `Zoombox::clear`, `close_zoombox`, `dismiss_zoombox`, `begin_closing` | ported | C11 | fixed |
| F37, F38 | ep35; ep37, 36 | `set_zoombox_speaker`; `set_zoombox_portrait`, `replace_zoombox_portrait` | ported | C12 | fixed |
| F39 | ep24, 25, `func_80802BF4` | `set_zoombox_voice_falloff`, `_reverb`, `apply_voice_flags` | ported | C5 | fixed |
| F40 | `func_80802B94`, `808000C4`, `808000DC`, `80802C80`, `808008F4`, `80800000`, `808009E4` | `load_portrait`, `release_previous_portrait`, `release_portrait`, `make_voices`, `make_voice_source`, `stop_voices`, `voice_blip` | ported | C12, C8, C9 | preferred names |
| F41 | `func_80801C0C` (**from the assembly**), `808006E0`, `8080156C`, `808002E4`, `80800964` | `segment_break`, `plan_mouth`, `animate_mouth`, `finish_line`, `reset_zoombox` | ported | C9 | preferred names |
| – | `func_808006B4` | `exec::caller_still_there` (4b F91) | merged (§6.7, a copy) | – | fixed |

78 functions: 75 ported (F25 and F28 are one original split by use; F17
holds two), 1 merged across TUs; none deferred or dropped. No caller in
the game (decomp dd255b2): ep6, 22, 43, 45 (their docs say so); ep13, 14,
30, 31, 36 only inside the TU.

World traits: `ZoomboxWorld` (D-27: input, time, RNG, sound channel and
audio list, markers, messages, the root's line state, game mode, flags,
tables; `VoiceSources` groups the `bt_audio` calls), `ZoomboxDrawWorld`
(L4's `UiWorld` draw calls with the display list, Q-4dL3-11; printer).
`DialogWorld` (L3 part, `src/world.rs`): 4d F5's methods and the NEW ones
(§11 Q-4dL3-1, -3, -4).

## 6. The cut

Files under `subsystems/dialog/zoombox/`: `record.rs` (T1 to T9, the
object methods F2 to F22, F33), `frame.rs` (F25 to F28, the state steps,
the text helpers F41), `voice.rs` (F37 to F40), `draw.rs` (F29 to F32),
`tables.rs` (T10). ep4 (298 lines) becomes F25a's set-up (buttons and
delta by `MENU_INPUT`, `INTRO_TIME`) and one helper per state (F26);
states 10, 5, 6, 7, 8, 9 end in `set_status` and return the change;
F25b holds what each of them does after the status (requests 0x08/0x04,
0x04/0x08, 0x10/0x02, –, 0x02/0x10, 0x20/0x01). ep2 (38 lines) and
`func_80800FE0` keep one function each with the icon expansion apart.
The five request setters and five withdrawals are one-line methods (no
macro: each keeps its alias). The voice set-up's call sequence is one
method of `VoiceSources` per callee, in order.

## 7. Idioms

- **Status then requests:** in every state the box reports the change
  first and only then reads its requests; the listener may have set them
  (F28): keep that order.
- **The listener's second argument:** the original calls the hook with
  the portrait only; the status reaches it in the second register
  (`func_80801BD0` holds it there) [D]: pass it explicitly.
- **The mouth sequence** draws twice per character in the first loop and
  once or twice per mouth in the second: the number and order of draws
  is behaviour (R-4.7). Its scratch is 32 bytes; the terminator can land
  at index 32: the port's local has 33 bytes (Q-4dL3-12).
- **Typing:** the `while` advances `typed` while time remains and the
  segment has characters; the punctuation pause subtracts first, then the
  character's time (order as the original).
- **`x` on the right side** is mirrored at the store (C6), not at draw.

## 8. Names (ids N)

| Original | Name |
|---|---|
| `gc/zoombox` | **zoombox** (4d N11); its picture the **portrait**; its texts **strings**, the part typed at once a **segment**, the two screen rows **lines** |
| +0x170 / +0x171 / +0x177 | `status` / `state` / `requests` |
| +0x16C | `listener` |
| ep9 to 19 | `request_*` / `withdraw_*` |
| ep21, 23, 44 (4d `set_flag_1e5_04`, `_1e6_08`, `_1e7_20`) | `set_lit`, `set_sounds`, `set_translucent` |
| ep38, 42 (4d `set_zoombox_word_1b0`, `set_zoombox_value`) | the record methods `Zoombox::set_y`, `set_open_duration`; the doors are dropped (Q-4dL3-3) |
| ep3 (4d `byte_170`) | `status` |
| ep11, 9 (4d `set_option_02`, `_01`) | `request_open`, `request_slide_in` |
| ep26's `first`, `second`, `flag` | `scale`, `open_extent`, `medium_font` |
| ep20's `byte_1cc`, `byte_1cd`, `value`, `option_a`, `option_b` | `wait_frames`, `scroll_speed`, `open_duration`, `accepts_input`, `menu_input` |
| ep5's five | `y`, `portrait`, `voice_mode`, `right_side`, `listener` |

## 9. For the specification and the adapter

- **Layout `Zoombox`** (0x1F8): the offsets of T1; strings and the cursor
  are pointers into text objects of the case (a `buffer` per text); the
  listener a `callback` field (I19, `nullable`), its stub with two
  arguments (portrait, status).
- **State words:** none of the TU's own (the scratch is a local); the
  root's line state (`D_8012B430` ff.) through stubs of `func_800D52B0`,
  `52CC`, `527C`.
- **Stubs:** controller, time, intro time, RNG (the seed is state where
  the generator runs for real: `allow` the RNG), sound and music calls,
  audio list, markers, messages, printer and `_fxdialog`, the data
  entry points (or `allow` U2 with its table as `rom`).
- **Specials:** every state 0 to 11 with each request bit; status equal
  and different (listener called or not); typing with `char_time` just
  below and above the accumulated time; the slide's progress at 0.0 and
  1.0, the open progress at the 10 % and 90 % marks (`crossed`) and at
  the extent; scroll: line top at its threshold (per font size) ± 1; ep37 in each state of its list; ep32/33/34 in each refusing
  state; strings 0, 1, 8; ep27 values above 255 and negative.
- **Random:** `func_808006E0` with segment lengths 0, 1, 31, 32, 47 and a
  fixed seed that reaches 32 entries (a `typing_full.toml` of its own).
- **Unit tests only:** F28's re-lookup (box freed or replaced by the
  listener; the reused-block case, P1-27), the two panics of §7 and
  Q-4dL3-12.
- **DEVIATIONS** (rows):
  - the mouth sequence's terminator at index 32 is kept in the 33-byte
    local; the original's byte past the overlay's bss is not reproduced
    (P1-26, Q-4dL3-12);
  - the 65th mouth frame: panic "mouth frame beside the box's 64", a
    glitch candidate (about 1 in 10^5 long lines; the original then
    crashes on the speaker) (P1-26);
  - F28: when the listener frees the box, the original's writes of the
    rest of the frame into the freed block are skipped; a new box in the
    same block gets F25b as in the original; a glitch candidate (P1-27,
    Q-4dL3-13).

## 10. Considered and rejected

- **`update_zoombox` returning the status for every holder:** changes
  4d's fixed signature for holders without a listener; F25 keeps it.
- **Calling the listener with the box taken out of the conversation:**
  the listener's requests on that box would be lost (O8).
- **A `fn` pointer for the listener:** R-4.3, the set is closed (T6).
- **`bool` for the request bits or `u8` for state and status:** O1/O2
  give named bits and enums.
- **Three parallel voice arrays:** one struct per element (§5.2).
- **A copy of the strings:** the original reads them live; holders
  rewrite their buffers (T7).

## 11. Open questions (ids Q; the group's, written here once)

- **Q-4dL3-1 (against 4d F5/T17).** `new_zoombox`'s five `i32` cannot hold
  the listener (+0x16C, a function pointer). Options: typed
  (`y: i32, portrait: Portrait, voice_mode: VoiceMode, right_side: bool,
  listener: Option<ZoomboxListener>`), or `i32`s plus a listener id.
  Recommendation: typed; portraits as `Portrait` (U2 T1) in every method.
  Blocks F23, U2 F5 to F7.
  **Answered (2026-11-18, P2-107):** the typed `new_zoombox` (`y`, `Portrait`, `VoiceMode`, `right_side: bool`, `Option<ZoomboxListener>`); the interface's T17/F5 follow.
- **Q-4dL3-2 (against 4d T17's `TextRef(u32)`).** Owner's form
  `TextRef { block: AssetData, offset }` (Clone, not Copy): holders' text
  buffers become shared blocks (the conversation's output, L4's strings
  are string-table assets already). Recommendation: accept.
  **Answered (2026-11-18, P2-107):** `TextRef { block: AssetData, offset }`; the interface's `TextRef(u32)` is replaced.
- **Q-4dL3-3 (against 4d F5).** ep32, 38, 42 touch only the record (R-object
  says record methods). Planned per §3a: the `DialogWorld` doors stay
  (`clear_zoombox`, renamed `set_zoombox_y`, `set_zoombox_open_duration`)
  and call `Zoombox::clear`, `set_y`, `set_open_duration`. Option: drop
  the three doors. Recommendation: drop them when L4 agrees.
  **Settled (2026-11-18, P3-15):** L4 calls the zoombox's methods directly, so the three doors are dropped (`src/world.rs`; the interface's F5 follows).
- **Q-4dL3-4 (demand on 4b-4).** `func_800C0284` (`update_conversation`)
  calls `DialogWorld::update_conversation_zoombox(ConversationBox)` for
  the side and the extra boxes instead of `update_zoombox` (O8, F28).
  **Answered (2026-11-18, P4-07):** applied to 4b-4's plan by its part: `update_conversation_zoombox(ConversationBox)`.
- **Q-4dL3-5 (demand on 4b-4).** Fields: `Conversation::exec:
  ConversationScript` (U3 T9) and `Dialog::queue: [QueuedDialog<W>; 4]`
  (U3 T8, generic for its hooks). `Conversation` derives `PartialEq`;
  `AssetData` has none: drop the derive or compare blocks by `ptr_eq`
  (recommended: manual `PartialEq` on `ConversationScript`).
  **Answered (2026-11-18, P4-07):** applied to 4b-4's plan by its part: the fields `Conversation::exec` and `Dialog::queue`, with a manual `PartialEq`.
- **Q-4dL3-6 (demand on 4b-4, meanings from the leaf).** Retype and rename:
  `text_top` → `line_codes: [LineCode; 2]` (+0x118, a side's current code;
  `+ 12` is its portrait); `box_x` → `box_y` (the boxes slide vertically,
  0xC8 and 0x1C); `running` → `phase: ConversationPhase`; `side_options` →
  `sides: [SideFlags; 2]`; `queued` → `queue: QueueCursor` (both nibbles);
  `ConversationFlags` bits 6 `OPEN_NEXT`, 3 (`RESULT_LINE_GUARD`:
  "unattended in a special sequence", set at init), 2 (`TALKER_QUERY`:
  `ADVANCING`, set while phase 6 runs), bits 1..0 the substitution
  counter (U3 T-views). Answers Q-4b4-10 for the leaf's bits.
  **Answered (2026-11-18, P4-07):** applied to 4b-4's plan by its part: the dialog block's renames and retypes, which also give Q-4b4-10's leaf bits.
- **Q-4dL3-7 (against 4b-4 F98).** The leaf writes -1 for "no dialog"
  (init, reset); the root's `active` compares with the compile-time
  conversion of -32767.0 to unsigned, which IDO folds to 0xFFFFFFFF if the
  dialog ever ends. Recommendation: the root's porter confirms -1 from the
  assembly; `current` none is -1.
  **Answered (2026-11-18, P2-01):** the porter reads the site in `oracle_build/us` and ports what the assembly shows (the compile-time conversion constant).
- **Q-4dL3-8 (to 4b-4).** The root's leaf calls renamed and typed
  (`src/world.rs`): `exec_start` → `start_or_queue_dialog(StartRequest)`,
  `exec_next_queued` → `start_next_queued_dialog`, `exec_close` →
  `close_conversation`, `exec_script` → `start_scripted_dialog`,
  `exec_answer` → `conversation_box_status(portrait, status)` (no result:
  [D], nothing reads it), `exec_option` → `extra_box_status`, `exec_end` →
  `enter_conversation_phase`, `exec_free` → `reset_conversation`,
  `exec_skip` → `next_conversation_line`, `exec_update` →
  `update_conversation_script`, `init_dialog_state` → `init_conversation`,
  `exec_camera_shot` → `switch_dialog_shot(ShotCode, flags)`. The forwards
  `func_800C01D8`, `C0890` serve `zoombox_status_changed`.
  **Answered (2026-11-18, P4-07):** applied to 4b-4's plan by its part: the leaf calls renamed and typed as listed.
- **Q-4dL3-9 (demand on 4b-4).** `camera_target: Option<&Vec3>` in
  `start_dialog` and `start_dialog_without_choice`: `first_time` passes
  NULL, `exec` tests it (U3 F19).
  **Answered (2026-11-18, P2-57):** `camera_target: Option<&Vec3>` in both (O4: the original tests it for NULL); 4b-4 changes its declarations.
- **Q-4dL3-10 (against 4d F4 `CameraWorld`, owner L1).** `_capod_entrypoint_0`'s
  third argument is the conversation's marker (camera ep2, ep10), not a
  reply word: `message_pod_target(message, argument, target: Option<MarkerId>)`.
  **Answered (2026-11-18, P2-108):** L1's `PodReply` holds; L3 calls `main_message_pod_target(event, argument, PodReply::Marker(marker))` (the variant exists in L1's `pod.rs`).
- **Q-4dL3-11 (against 4d F6 `UiWorld`, owner L4).** `_fxdialog_entrypoint_3`
  and `_4` take the display list as their first argument (4d has `model:
  u32`, `first: i32`): `gfx: &mut DisplayList` first.
  **Settled (2026-11-18, P3-15):** L4 takes `gfx` first.
- **Q-4dL3-12 (to the author; a bug of the original).** `func_808006E0`
  writes its terminator at index 32 of a 32-byte scratch, the last bytes
  of the overlay's bss, whenever a segment's draws fill it: about one in a
  hundred lines of 32 or more characters. Options: (a) panic (the rule),
  (b) a local of 33 bytes, the byte past the overlay not reproduced
  (DEVIATIONS: the original writes one byte into whatever follows the
  overlay). Recommendation: (b) — (a) would stop ordinary play. Planned:
  (b). The 65th mouth frame (all 32 entries "open") writes the top byte
  of the speaker marker (+0x130): panic "mouth frame beside the box's 64",
  DEVIATIONS, glitch candidate (about 1 in 10^5 long lines; the original
  then crashes on the speaker).
  **Answered (2026-11-18, P1-26):** (b): a 33-byte local, the stray byte not reproduced (DEVIATIONS); the 65th mouth frame panics as a glitch candidate (§9).
- **Q-4dL3-13 (to the author; equivalence of F28).** When the listener
  frees the box (exec's phase 8), the original goes on writing the rest of
  the frame into the freed block (state and slide values only: no world
  call follows a status 4 or 6). The port skips it. If the listener's end
  hook started a dialog whose new box got the same block, the original
  writes into that box: the port applies F25b to the box then in the slot
  only if it is the same box. Recommendation: accept; DEVIATIONS row,
  glitch candidate. Unit test.
  **Answered (2026-11-18, P1-27):** accept the skip: a DEVIATIONS row, a glitch candidate, and a unit test for the reused-block case (§9).
- **Q-4dL3-14 (against 4d T17, info for L4).** The (P) names renamed (§8);
  L4 and wave 5 use them (Q-4d-10).
  **Settled (2026-11-18, P3-15):** L4 uses L3's names; the interface's T17 follows.

## 12. Checks

- [x] The C of all 78 functions read in full; each appears once in §5.
- [x] Contract rows for every function; stop points and wraps filled.
- [x] Thresholds with bands (§9); the random mouth sequence with a fixed
      seed file.
- [x] Pointers: strings and the cursor as `TextRef` (O14); the portrait
      table as a typed table (U2); the speaker as `MarkerId`.
- [x] Flags and closed sets: O1 (`string_continues`), O2 (T2, T3, T9,
      `Portrait`), O3 (T4, T5, the jingle view), O4 (speaker, strings,
      cursor, listener).
- [x] `&mut` outputs: none but D7's draw lines.
- [x] No duplicate type: grepped `types.toml` and the crates for zoombox,
      portrait, text, dialog, colour (`Rgb8`), curve (`CurvePoint`),
      `ShortVec3`, `SourceId`, `AssetData`; used them.
- [x] Long functions cut (ep4, ep2, ep5); no signature over seven
      parameters but `ZoomboxDrawWorld::draw_dialog_sprite` (L4's call).
- [x] Initialised data as ROM tables; no values in the plan.
- [x] Declarations compile (`cargo check`, `workers/p4d/l3`).
- [ ] Not checked: the assembly of ep5, `func_80801C0C` (the porter
      ports them from it); whether any dialog asset gives a speaker
      without voice points (U2's glitch row).
