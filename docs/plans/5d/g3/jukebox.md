# Plan 5d-3 U2: `bt_game_content::world::environments::jolly_rogers_lagoon::jukebox`, `bt_game_content::world::environments::jolly_rogers_lagoon::jukebox::dancer` (from `ch/musicmenu.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (tool 19 = plan 19); §2.1 (new) gives main's items, `ufo_interior.md`
> §0.4 the group's. Corrected against the original: what C7 sets (the
> track's channel mask and its tempo from the theme table; there is no
> "tempo scale"), the unlocked test (`track_progress_flag`), the music
> calls of C8 to C10, the order in C3, C10, C12 and C13, the conditions
> of C14. The menu calls take the names of `WarpsServices`. Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

The jukebox in Jolly's bar (kind 0x1A5) and its two companions: a prop
kind (0x531, only the standard hooks) and the dancers (0x534). Broken
until cheat 5 is on (the first visit talks once, flag 0x344); mended, the
player who walks up is walked to it and gets a two-level option menu (4d
L4): twelve categories, then the category's tracks, locked ones dimmed. A
chosen unlocked track replaces the level's music (muted once, given back
when the menu closes); a different track starts after a delay, the same
one at once with a fade-in; its channel mask and tempo come from the
track's entry in the theme table. While Maggie is back (0xC0) the idle jukebox pulses a dance
every 10 or 15 seconds: the framing shot and `DANCE` to every actor; the
dancers show themselves and start a dance not yet run.

## 2. Contract (ids C…)

Random draws: C5 (one `chance(0.5)` per category whose portrait is the
swapped id, in order), C19 (`next_int_in(0, n)` once). Stop points:
none (no division, no float-to-int; the tempo C7 divides an `i32`
constant by the theme entry's tempo: a zero tempo stops the console —
the entries the jukebox names never hold 0, §9). Wraps: none.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chmusicmenu_entrypoint_0` | – | – | none | – | none | – | – | – |
| C2 | `chmusicmenu_entrypoint_1` (0x531) | – | – | none | – | none | – | – | – |
| C3 | `func_80800000_chmusicmenu` (C16) | `dancing`, the actor's timer | 0xC0 clear: nothing. Dancing → timer 10, `main_release_pod`, `main_enter_pod_with_fixed_camera(own, own, 0x11, 4)`, off, `broadcast(DANCE, 0)`; else timer 15, the same with node 0x12, on, `broadcast(DANCE, 1)` | none | – | none | – | – | the shot |
| C4 | `func_808000B4_chmusicmenu` | – | – | none | – | none | 0..11 | – | – |
| C5 | `func_808000D0_chmusicmenu` | r state, `category` | 1: `set_menu_title_portrait(0x6F)`, per category `set_menu_option_portrait` (portrait 0x50: by `chance(0.5)` 0x51); 2: title portrait 0x6F, the menu silenced, each track the category's portrait; other states nothing | none | – | none | states 1, 2 | the row's portrait | – |
| C6 | `func_8080021C_chmusicmenu` (opened) | r state, indices | 1: texts i + 10 for the 12, the playing category (not −1) lit, then selected; 2: per track its text, then its colour by `track_progress_flag(track)` not 0; then, if the playing category is this one and `selected` is not −1, that track lit, then selected | none | – | none | – | the two colours (ROM) | – |
| C7 | `func_80800400_chmusicmenu` | behaviour bits 30 (`channels_set`), 29 (`tempo_set`); r `selected`, `category`, `fade_in` | selected ≥ 0 and one bit clear and the track has a song: `theme_entry(song, part ≠ 0) -> (mask, tempo)`; bit 30 clear → bit 30 := `set_track_channels(track, mask, fade_in)`; bit 29 clear → bit 29 := `ramp_track_tempo(track, 60000000 / tempo, fade_in)` | the division by the entry's tempo (after bit 30 is stored) | the answers as the bits | none | `selected` −1 or an index | – | the audio |
| C8 | `func_80800560_chmusicmenu` | bits 30, 29, `fade_in` | fade 0: `start_track(the selected track)`; else `fade_track(that track, −1, 0x14D)` (the fade in to the default volume); bits cleared, `fade_in` stored, C7 | as C7 | – | none | 0.0, 1.5 | – | – |
| C9 | `func_80800610_chmusicmenu` | lifecycle bits 20, 19, `start_delay`, the playing track (behaviour bits 15..7) | not muted: `add_duck(5)`, bit 20, set flag 0; the old track (not 0): `fade_track(old, 0, 0x14D)`, `stop_track_at_zero(old)`; the same track → C8(1.5); else bit 19, delay 2; the new track stored (both) | none | the track's low 9 bits | none | – | – | – |
| C10 | `func_80800714_chmusicmenu` | bit 20, the playing track | only when muted: `remove_duck(5)`, bit 20 clear, `request_theme_reapply`, `fade_track(playing, 0, 0x14D)`, `stop_track_at_zero(playing)`, the playing track 0, clear flag 0 | none | – | none | – | – | – |
| C11 | `func_8080079C_chmusicmenu` (K&R, 4 parameters) | indices, bit 19 | `Confirmed` (4): unlocked (`track_progress_flag`) → (not pending and another index: lit, the old one (not −1) unlit, remembered, selected, playing category, C9); locked → `start_track(0xF)`. `Chosen` (3): category, C12(2). `Opened` (0): C6. `Back` (5): not pending → `OptionMenu::close(true)` on block 1. `Cancelled` (2): state 1 → C12(3), 2 → C12(1) | none | – | none | L4's events 0, 2..5; others nothing | the menu block | – |
| C12 | `func_80800930_chmusicmenu` (K&R; 78 lines) | state, indices, bit 19, `dancing`, timer | leaving: 1, 2 → `destroy_option_menu`; 1 also `selected` −1, bit 19 clear, and going to 3 → `main_release_pod`, `broadcast(DANCE, 0)`; 5 → `set_control_lock_at(main, ControlLock::LISTENING, position)`, `main_enter_pod_with_fixed_camera(own, own, 0x11, 4)`, not dancing, timer 10. `play_animation(state)`. Entering: 1, 2 → `open_menu`, in 2 with the playing category and `remembered` ≠ −1: `selected` := `remembered` just before the start; 4 → remembered, playing category −1; 3 → `set_control_lock(main, ControlLock::NONE)`, C10, remembered, playing category, category −1; 5 → the position of the prop 0x299 nearest to the actor, `main_player_reset_drone_walk`, `_set_drone_byte_04(1)`, `_set_drone_on_arrival(notice hook, own marker)`, `_set_drone_byte_05(1)`, `_walk_to(position, 400)` | none | with no such prop the C walks to an unset stack value ([D]; main answers `None`; the adapter keeps the prop present) | none | 1 to 7 | the menu block (data block 1) | – |
| C13 | `func_80800CBC_chmusicmenu` (first update) | `category` −1, the playing track 0, `selected` −1 (first, in this order) | `set_target_classes(9)`; cheat 5 → C12(4); 0x344 → C12(6); else C12(7); the list's length; `store_progress_flag(0x53E + length, flag 0x43)` | none | – | none | – | the list's length | – |
| C14 | `func_80800DA4_chmusicmenu` (update) | state, bit 19, timers | 4: `player_in_territory` → (0x3E1 clear: C12(5), set 0x3E1, return); `hold_frames(0, button 1)` not 0 → C12(5). 2: pending and delay out (`step_timer_or_expire`) → C8(0), bit 19 clear. 2 falls into 1: only while a track plays (not 0): `is_track_playing` and not pending → C7, then timer out → C3; always `update_option_menu`. 3 → C12(4). 7: `player_in_territory` → `start_dialog` 0x1048 (options 0xF), set 0x344, C12(6) | none | – | none | – | – | – |
| C15 | `func_80800F50_chmusicmenu` (on remove) | – | C10; state 1 or 2 → `destroy_option_menu` | none | – | none | – | – | – |
| C16 | `func_80800F98_chmusicmenu` (draw) | – | `current_draw_layer()` 0: parts 1, 2 set to (0, 1) in a state below 6, else (1, 0), `set_standard_draw`; other layers: `draw_option_menu` if block 1 exists | none | – | none | – | – | the draw |
| C17 | `func_80801040_chmusicmenu` (message) | – | `OPTION_EVENT` → C11(`reply_menu()`, the two halves), 1; `PLAYER_NOTICE` → C12(1), 1; else 0 | none | the halves as i16 | none | – | – | – |
| C18 | `chmusicmenu_entrypoint_2` | – | – | none | – | none | – | – | – |
| C19 | `func_808010C4_chmusicmenu` (dancer message) | `visible` (lifecycle bit 16); flags 1..14 | `ACTIVATED`: cheat 5 off, 0xC0 clear or `ending_cutscene_runs` → delete; else not visible; 1. `DANCE`: `visible` := bit 0 of the argument; on and the placement value not 0x33: the unrun dances (flags 1..14 clear) and `next_int_in(0, their count)`, or, none left, all cleared and `next_int_in(0, 14)`; set its flag, `play_animation(i + 1)`; 1. Else 0 | none | – | none | argument 0, 1 | – | – |

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

Trait `JukeboxServices: ActorWorld + ContentWorld` for both modules. Names
and signatures of the menu methods are those of main's `WarpsServices`
and `WarpPadServices` (`interactables::warp_pad`). The rest is
`ufo_interior.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the menu's block (C5, C6, C11, C12, C14 to C17) | `_gcnewoption_entrypoint_0`, `_1`, `_4`, `_6`, `func_80100094`, `func_80101080` | `create_option_menu(owner, block 1, OptionHandler::MessageOwner, None, strings)`, `destroy_option_menu(owner, block)`, `option_menu_at(owner, block) -> Option<OptionMenuAt>`, `reply_menu() -> OptionMenuAt`, `update_option_menu(at)`, `draw_option_menu(at, list)` | S |
| the menu's setters (C5, C6, C12) | `_gcnewoption_entrypoint_8` to `_14`, `_31`, `_32`, `_40` | `set_menu_visible_count`, `set_menu_option_count`, `set_menu_mode(at, OptionMode::{Pick, Confirm})`, `start_menu`, `set_menu_option_text(at, index, i16)`, `set_menu_option_colour(at, index, [i16; 3])`, `set_menu_title_cycle`, `set_menu_option_portrait`, `set_menu_title_portrait`, `set_menu_box_layout` | S |
| lit, selected, silenced, closed (C5, C6, C11) | `_gcnewoption_entrypoint_27`, `_41`, `_33`, `_37` | `OptionMenu::set_option_lit(index, u8)`, `option_menu::select_option(at, i32)`, `OptionMenu::silence()`, `OptionMenu::close(cancelled) -> bool`; no existing trait has them: `set_menu_option_lit`, `select_option`, `silence_menu`, `close_menu` (P) | S |
| the event (C11, C17) | – | `OptionEvent::{Opened 0, Cancelled 2, Chosen 3, Confirmed 4, Back 5}`: L4's numbering is confirmed on main | – |
| the music (C6 to C11, C14) | `func_800FC660`, `func_800FCAE0` | `MusicWorld::{start_track, fade_track(track, volume, step)}` | S |
| (the same) | `func_800FEC60`, `func_800FECB8`, `func_800FCCD4` | `add_duck(category: u32)`, `remove_duck(category: u32)`, `is_track_playing(track) -> bool` (names as `ControlZoneServices`) | S |
| (the same) | `func_800FCA90`, `func_800FE8AC`, `func_800FCDE0`, `func_800FCED0`, `func_800FCF50`, `func_800FEF94` | `Music::{stop_track_at_zero(track), request_theme_reapply(), set_track_channels(track, mask: u32, seconds) -> bool, ramp_track_tempo(track, tempo, seconds) -> bool, track_progress_flag(track) -> i32}`, `MusicTables::theme_entry(index, variant: bool) -> (i32, i16)`; no world method on main: services methods of these names | S |
| the walk, the lock (C12) | `func_8008F8B0`, `_F8D8`, `_F904`, `_F938`, `_F990`; `func_800F8300`, `func_800F82D4` | `main_player_{reset_drone_walk, set_drone_byte_04, set_drone_on_arrival, set_drone_byte_05, walk_to}` (`WalkPace::Speed`); `set_control_lock_at(player, lock, Some(&position))`, `set_control_lock(player, ControlLock::NONE)` | S |
| the prop (C12) | `_gccubesearch_entrypoint_12` | `spatial::prop_search::nearest_prop_position_by_id(0x299, position) -> Option<Vec3>` | S |
| `DANCE` (C3, C12, C19) | – | `Message::DANCE` (0x6E): not on main; added by the first of this unit and 5c-5's Jolly (D-W5-82) | – |
| 0xC0 | – | `GameFlag::MAGGIE_RESCUED`: not on main; the first lander adds it (D-W5-82) | – |
| cheat 5 | `func_800D3E40` | `cheat_active(Cheat)` (name as `SignpostServices`) | S |

## 3. State

Local block (T2); data block 1 the option menu (4d L4, `OptionMenuAt::Block`);
the actor's timer (the dance pulse); lifecycle bits 19 (`track_pending`),
20 (`level_music_muted`); behaviour bits 30, 29 (`channels_set`, `tempo_set`: views over main's
`talk_latched` and `kind_behaviour_bit_29`), behaviour bits 15..7 (the
playing track: `BehaviourFlags::placement_value`, here written by the
kind itself). Flags 0, 1..14 (the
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
  the messages are `Message::{DANCE, OPTION_EVENT, PLAYER_NOTICE}`.
- The dancer: `DANCES`, `STILL_VARIANT`.

## 5. Functions (ids F…)

Declarations: `src/jolly_rogers_lagoon/jukebox.rs`, `jukebox/dancer.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chmusicmenu_entrypoint_0` | `jukebox_info` / `jukebox_entry` | pub fn | C1 | fixed |
| F2 | `chmusicmenu_entrypoint_1` | `jukebox_prop_info` / `jukebox_prop_entry` | pub fn | C2 | fixed |
| F3 | `func_80800000_chmusicmenu` | `pulse_dance` | fn | C3 | fixed |
| F4 | `func_808000B4_chmusicmenu` | `category_title(category) -> i32` | fn | C4 | fixed |
| F5 | `func_808000D0_chmusicmenu` | `set_portraits(world, actor, menu)` | fn | C5 | fixed |
| F6 | `func_8080021C_chmusicmenu` | `on_menu_opened` | fn | C6 | fixed |
| F7 | `func_80800400_chmusicmenu` | `apply_tempo` | fn | C7 | fixed |
| F8 | `func_80800560_chmusicmenu` | `start_selected(world, actor, track, fade_in)` | fn | C8 | fixed (the unused track argument kept: the C passes it, O7-neutral) |
| F9 | `func_80800610_chmusicmenu` | `play_selected` | fn | C9 | fixed |
| F10 | `func_80800714_chmusicmenu` | `stop_playing` | fn | C10 | fixed |
| F11 | `func_8080079C_chmusicmenu` | `on_option_event(world, actor, menu, index, OptionEvent)` | fn | C11 | fixed |
| F12 | `func_80800930_chmusicmenu` | `enter_state` with `leave_state`, `begin_state`, `open_menu` | fn | C12 | fixed |
| F13 | `func_80800CBC_chmusicmenu` | `first_update` | hook | C13 | fixed |
| F14 | `func_80800DA4_chmusicmenu` | `update` | hook | C14 | fixed |
| F15 | `func_80800F50_chmusicmenu` | `on_remove` | hook | C15 | fixed |
| F16 | `func_80800F98_chmusicmenu` | `draw` | hook | C16 | fixed |
| F17 | `func_80801040_chmusicmenu` | `on_message -> i32` | hook | C17 | fixed |
| F18 | `chmusicmenu_entrypoint_2` | `dancer::info` / `entry` | pub fn | C18 | fixed |
| F19 | `func_808010C4_chmusicmenu` | `dancer::on_message -> i32`, helper `pick_dance` | hook | C19 | fixed |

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
  menu; F17 takes it from `reply_menu()` as main's warp pads do.

## 8. Names (ids N…)

- **N5** `pulse_dance`, `DANCE`, `category`, `selected`, `remembered`,
  `playing_category`, `track_pending`, `level_music_muted`,
  `channels_set`, `tempo_set`, `apply_tempo`, `start_selected`, `play_selected`, `stop_playing`,
  `pick_dance`; states as T3.

## 9. For the specification and the adapter

- C3: dancing on / off; flag 0xC0 clear (nothing).
- C7: `selected` −1, 0; the song −1; each bit set / clear; each of the
  two calls answering false (its bit stays clear, the next frame tries
  again). The tempo is never 0 in the entries used [A]; the specification
  keeps it non-zero.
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
- [ ] Not checked: the audio calls' internals (4b).
