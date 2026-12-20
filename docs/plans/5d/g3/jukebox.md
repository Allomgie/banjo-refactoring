# Plan 5d-3 U2: `world::environments::jolly_rogers_lagoon::jukebox` with `jukebox::dancer` (from `ch/musicmenu.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

The jukebox in Jolly's bar (kind 0x1A5) and its two companions: a prop
kind (0x531, only the standard hooks) and the dancers (0x534). Broken
until cheat 5 is on (the first visit talks once, flag 0x344); mended, the
player who walks up is walked to it and gets a two-level option menu (4d
L4): twelve categories, then the category's tracks, locked ones dimmed. A
chosen unlocked track replaces the level's music (muted once, given back
when the menu closes); a different track starts after a delay, the same
one at once with a fade-in; its tempo and tempo scale come from the
track's song. While Maggie is back (0xC0) the idle jukebox pulses a dance
every 10 or 15 seconds: the framing shot and `DANCE` to every actor; the
dancers show themselves and start a dance not yet run.

## 2. Contract (ids C…)

Random draws: C5 (one `chance(0.5)` per category whose portrait is the
swapped id, in order), C19 (`random_int_in(0, n)` once). Stop points:
none (no division, no float-to-int; the tempo C7 divides an `i32`
constant by the song's tempo word: a zero tempo stops the console — the
song table never holds 0, §9). Wraps: none.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chmusicmenu_entrypoint_0` | – | – | none | – | none | – | – | – |
| C2 | `chmusicmenu_entrypoint_1` (0x531) | – | – | none | – | none | – | – | – |
| C3 | `func_80800000` (C16) | `dancing`, the actor's timer | 0xC0 set: dancing → timer 10, `close_framing`, `frame_marker(own, own, 0x11, 4)`, off, `DANCE` 0 to all; else timer 15, the same with 0x12, on, `DANCE` 1 | none | – | none | – | – | the shot |
| C4 | `func_808000B4` | – | – | none | – | none | 0..11 | – | – |
| C5 | `func_808000D0` | r state, `category` | 1: `set_title_portrait(0x6F)`, per category `set_option_portrait` (the swap by chance); 2: title portrait, `silence`, each track the category's portrait | none | – | none | states 1, 2 | the row's portrait | – |
| C6 | `func_8080021C` (opened) | r state, indices | 1: texts i + 10, the playing category lit and selected; 2: texts, colours by `track_unlocked`, the selected track lit and selected when the category plays | none | – | none | – | the two colours (ROM) | – |
| C7 | `func_80800400` | behaviour bits 30, 29; r `selected`, `category`, `fade_in` | selected ≥ 0 and one bit clear and the track has a song: `song_parameters(4, song, part)`; bit 30 clear → `set_track_tempo_scale`; bit 29 clear → `set_track_tempo(track, constant / tempo)` | the division by the song's tempo (no store before it in the C7 call; bits stored after) | the answers' low bits as the bits | none | `selected` −1 or an index | – | the audio |
| C8 | `func_80800560` | bits 30, 29, `fade_in` | fade 0: `start_track`; else `fade_out_track(track, −1, 0x14D)` (the fade in); bits cleared, `fade_in` stored, C7 | as C7 | – | none | 0.0, 1.5 | – | – |
| C9 | `func_80800610` | lifecycle bits 20, 19, `start_delay`, the playing track (behaviour bits 15..7) | not muted: `mute_level_music(5)`, bit 20; set flag 0; the old track faded and released; same track → C8(1.5); else bit 19, delay 2; the new track stored | none | the track's low 9 bits | none | – | – | – |
| C10 | `func_80800714` | bit 20, the playing track | muted: `unmute_level_music(5)`, clear; `resume_level_music`; fade, release, track 0; clear flag 0 | none | – | none | – | – | – |
| C11 | `func_8080079C` (K&R, 4 parameters) | indices, bit 19 | `Confirmed` (4): unlocked → (not pending and another index: lit, the old unlit, remembered, selected, playing category, C9); locked → `start_track(0xF)`. `Chosen` (3): category, C12(2). `Opened` (0): C6. `Back` (5): not pending → `close(menu)`. `Cancelled` (2): state 1 → C12(3), 2 → C12(1) | none | – | none | L4's events 0, 2..5; others nothing | the menu block | – |
| C12 | `func_80800930` (K&R; 78 lines) | state, indices, bit 19, `dancing`, timer | leaving: 1, 2 → `destroy_option_menu`; 1 also `selected` −1, bit 19 clear, going to 3 → `close_framing`, `DANCE` 0; 5 → player faces, framing 0x11, not dancing, timer 10. `play_animation(state)`. Entering: 1, 2 → C12c; 4 → playing category, remembered −1; 3 → the player freed, C10, indices −1; 5 → the walk to prop 0x299 (400) with `NotifyMarker` | none | – | none | 1 to 7 | the menu block (data block 1) | – |
| C13 | `func_80800CBC` (first update) | indices, the playing track | target classes 9; cheat 5 → C12(4); 0x344 → 6; else 7; the list's length; `store_progress_flag(0x53E + length, flag 0x43)` | none | – | none | – | the list's length | – |
| C14 | `func_80800DA4` (update) | state, bit 19, timers | 4: player near → (0x3E1 clear: C12(5), set 0x3E1, return); the action button → C12(5). 2: pending and delay out → C8(0), clear. 2 falls into 1: a track that is ready and not pending → C7; timer out → C3; `update_option_menu`. 3 → C12(4). 7: player near → say 0x1048, set 0x344, C12(6) | none | – | none | – | – | – |
| C15 | `func_80800F50` (on remove) | – | C10; state 1 or 2 → `destroy_option_menu` | none | – | none | – | – | – |
| C16 | `func_80800F98` (draw) | – | not on the menu's layer: parts 1, 2 by state < 6, standard draw; else the menu's draw if any | none | – | none | – | – | the draw |
| C17 | `func_80801040` (message) | – | `OPTION_EVENT` → C11(the replying menu, the two halves); `PLAYER_NOTICE` → C12(1) | none | the halves as i16 | none | – | – | – |
| C18 | `chmusicmenu_entrypoint_2` | – | – | none | – | none | – | – | – |
| C19 | `func_808010C4` (dancer message) | +0x65 bit 0 (lifecycle bit 16, visible); flags 1..14 | `ACTIVATED`: no cheat 5, no 0xC0 or the ending → delete; else hidden. `DANCE`: visible by bit 0; on and not variant 0x33: the unrun dances (flags 1..14 clear) or, none left, all cleared and any; set its flag, `play_animation(i + 1)` | none | – | none | argument 0, 1 | – | – |

## 3. State

Local block (T2); data block 1 the option menu (4d L4, `OptionMenuAt::Block`);
the actor's timer (the dance pulse); lifecycle bits 19 (`track_pending`),
20 (`level_music_muted`); behaviour bits 30, 29 (tempo scale / tempo set),
behaviour bits 15..7 (the playing track; the field 5c-5 calls
`kind_value`, here written by the kind itself). Flags 0, 1..14 (the
dancers'), 0x344, 0x3E1, 0x53E + n, read 0xC0, 0x43; cheat 5.

## 4. Types (ids T…)

- **T1** `MenuIndex(i32)` with `NONE`, `is_set` (`!= -1`), `index`
  (`>= 0`) [O4: both tests of the C kept; the stored values make them
  agree]; default 0 (the zeroed block), set by C13.
- **T2** `JukeboxState { selected, playing_category, remembered, fade_in,
  dancing: bool [O1], start_delay, category }` (words 0 to 6).
- **T3** `states::{CATEGORY_MENU 1, TRACK_MENU 2, CLOSING 3, IDLE 4,
  WALK_IN 5, BROKEN 6, BROKEN_FIRST_TALK 7}`.
- **T4** `JukeboxData { categories: Vec<JukeboxCategory>, track_list,
  unlocked_colour, locked_colour }`, `JukeboxCategory { tracks:
  Vec<JukeboxTrack> [O14: the row's pointer as the vector], portrait }`,
  `JukeboxTrack { track, part, song: i8 [−1 none] }`; `literals`,
  `messages::{DANCE, OPTION_EVENT, PLAYER_NOTICE}`.
- The dancer: `DANCES`, `STILL_VARIANT`.

## 5. Functions (ids F…)

Declarations: `src/jolly_rogers_lagoon/jukebox.rs`, `jukebox/dancer.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chmusicmenu_entrypoint_0` | `jukebox_info` / `jukebox_entry` | pub fn | C1 | fixed |
| F2 | `chmusicmenu_entrypoint_1` | `jukebox_prop_info` / `jukebox_prop_entry` | pub fn | C2 | fixed |
| F3 | `func_80800000` | `pulse_dance` | fn | C3 | fixed |
| F4 | `func_808000B4` | `category_title(category) -> i32` | fn | C4 | fixed |
| F5 | `func_808000D0` | `set_portraits(world, actor, menu)` | fn | C5 | fixed |
| F6 | `func_8080021C` | `on_menu_opened` | fn | C6 | fixed |
| F7 | `func_80800400` | `apply_tempo` | fn | C7 | fixed |
| F8 | `func_80800560` | `start_selected(world, actor, track, fade_in)` | fn | C8 | fixed (the unused track argument kept: the C passes it, O7-neutral) |
| F9 | `func_80800610` | `play_selected` | fn | C9 | fixed |
| F10 | `func_80800714` | `stop_playing` | fn | C10 | fixed |
| F11 | `func_8080079C` | `on_option_event(world, actor, menu, index, OptionEvent)` | fn | C11 | fixed |
| F12 | `func_80800930` | `enter_state` with `leave_state`, `begin_state`, `open_menu` | fn | C12 | fixed |
| F13 | `func_80800CBC` | `first_update` | hook | C13 | fixed |
| F14 | `func_80800DA4` | `update` | hook | C14 | fixed |
| F15 | `func_80800F50` | `on_remove` | hook | C15 | fixed |
| F16 | `func_80800F98` | `draw` | hook | C16 | fixed |
| F17 | `func_80801040` | `on_message -> i32` | hook | C17 | fixed |
| F18 | `chmusicmenu_entrypoint_2` | `dancer::info` / `entry` | pub fn | C18 | fixed |
| F19 | `func_808010C4` | `dancer::on_message -> i32`, helper `pick_dance` | hook | C19 | fixed |

## 6. The cut

`jukebox.rs` and `jukebox/dancer.rs` (one TU, two family members, N1).
F12 (78 lines) splits into `leave_state` (the old state's switch),
`begin_state` (the new state's switch) and `open_menu` (the menu's
creation, shared by the two menu states: title, box layout, visible
count, option count, mode, F5, title cycle, `start`; O7: the two C
sequences are the same order, only the title, counts and mode differ).
F19's draw over the unrun dances is `pick_dance`.

## 7. Idioms

- **The playing track lives in the placement value's field** (behaviour
  bits 15..7): the jukebox overwrites its variant with the track. A view
  `playing_track` over the 9 bits; 0 is "none".
- **`update` state 2 falls into state 1** (the pending start, then the
  common menu work): one arm calls a helper both run, in the C's order.
- **The menu event arrives as a message** (0x20) whose reply names the
  menu block; F17 reads the reply as the menu (4d L4's reading).

## 8. Names (ids N…)

- **N5** `pulse_dance`, `DANCE`, `category`, `selected`, `remembered`,
  `playing_category`, `track_pending`, `level_music_muted`, `tempo_set`,
  `apply_tempo`, `start_selected`, `play_selected`, `stop_playing`,
  `pick_dance`; states as T3.

## 9. For the specification and the adapter

- C3: dancing on / off; flag 0xC0 clear (nothing).
- C7: `selected` −1, 0; the song −1; each bit set / clear. The tempo
  word is never 0 in the song table [A]; the specification keeps it
  non-zero.
- C11: each of the events 0, 2, 3, 4, 5 and one other; locked / unlocked;
  pending; the same index.
- C14: states 1 to 7, the pending delay's band (above, at, below 0).
- C19: argument 0 / 1; variant 0x33; all 14 flags set (the reset path);
  some set.
- The adapter maps data block 1 to 4d L4's menu state.

## 10. Considered and rejected

- An enum `JukeboxMenu { Categories, Tracks(category) }` for the state:
  the state is the actor's field and drives the animation (5-0 K1).
- `Option<usize>` for the indices: the block's words are read as `int`
  with two different tests (T1 keeps both).

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-5 (U1): the name `DANCE` for 0x6E (answered in U1: agreed,
  P1-03).
- Q-5d3-4 (U1): 0xC0 is also 5c-5's `MAGGIE_RESCUED` (answered in U1:
  one T8 constant, the modules re-export it, P2-27).
- **Q-5d3-11 (against 4d L4).** C11 maps L4's event numbers 0, 2, 3, 4, 5
  to `Opened`, `Cancelled`, `Chosen`, `Confirmed`, `Back` by their
  position in L4's `OptionEvent`; the jukebox's use (Cancelled goes up a
  level, Back closes) is assumed to match L4's meaning. Recommended: L4
  confirms the numbering.
  **Answered (2026-12-12, P2-31):** as planned; L4 confirms its
  option-event numbering (wave-4 change: work item W-15).

## 12. Checks

- [x] The C of all 19 functions read in full; each once in §5.
- [x] Contract complete; stop points (C7's division) and wraps filled.
- [x] O1, O4 cited (T1, T2); O14 for the category rows.
- [x] F12's helpers; no signature over 7 parameters (F11: 5).
- [x] Declarations compile.
- [ ] Not checked: the audio calls' internals (4b); `func_80016B30`'s
      button test (bt_input) beyond its use.
