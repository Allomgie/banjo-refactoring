# Porting report: bt_audio::music (worker w3, wave 3a layer C)

The porter's harness refused the write of this file; the coordinator wrote
it from the porter's final answer, without changing its content.

Ported and verified: the music slots of `core1/1E2E730.c` and the helpers
of `core1/1E2F380.c` (the rumble part is `bt_input::controller`), the
track manager of `core2/1EA0AA0.c` and `core2/1ED4E30.c`, the zone music
and the theme state of `core2/1ED68A0.c`: 107 functions in four specs
(`verification/specs/bt_audio/music/{slots,tracks,zone,theme}.toml`), 0
mismatches. Not ported: the overlay `co/themedll` (`bt_audio::music::level_theme`,
8 functions) and 10 functions of the core TUs, all in `mapping/deferred.toml`
(below).

## Design
- **Modules:** `music.rs` (module doc, `Music`), `music/slots.rs` (the
  music slots on the sequence players), `music/tracks.rs` (track slots,
  volume requests, fades), `music/zone.rs` (zone music), `music/theme.rs`
  (theme state, ducking).
- **Environment:** the asset cache and the clock are the trait
  `MusicEnvironment`; the cache itself is verified separately. The
  original's `osGetTime` busy-wait is `MusicEnvironment::clock`: the port
  keeps the loop, and the environment runs the audio thread inside the
  call, so a world that waits must have player state 0.
- **Merged wrappers:** `start_track_at` carries the aliases
  `func_800FC508`, `func_800FC618`, `func_800FC63C`, `func_800FC660` and
  `func_800FC688`; `fade_track` carries `func_800FCAE0`, `func_800FCB00`,
  `func_800FCB54` and `func_800FCB9C`; `fade_non_theme_tracks` carries
  `func_800FC240` and `func_800FC348`. Each alias has its own oracle entry.
- **Dropped:** `func_800FCD5C` (defragmentation, guide §6.6).
  `func_800FF060` is `bt_core::math::motion`.
- `fade_track` takes `env`, because it calls the heard-mark functions
  (`mark_track_heard`, `clear_track_heard`).
- The redundant stores after `reset_track_slot` are kept, in the
  original's order (they explain the equivalent mutants below).
- The original writes loop counters into the cached asset; the port owns
  a copy.

## Verification
Each entry runs 1000 worlds. "Stale event bytes" are the unused stack
bytes of events posted through the player API: the test compares a
second time with them masked and counts those worlds apart. Traps are the
original's float-conversion traps; the port panics in the same worlds.
`func_80016C00` (`Music::start_up`) starts the whole audio system and has
unit tests only, no oracle entry [A-1].

The adapter is `port_tests/src/audio_music.rs`; three thin modules
(`audio_music_tracks`, `audio_music_zone`, `audio_music_theme`) expose
`SPEC` and `candidate` of one spec each. The free-list link of the original
overlays the high half of `volume` in a request element; the adapter writes
it only for the head slot and for free slots. A request number is an index
0 to 4; the worlds never use 1 (reserved for the base request) or 5 and
above. A `PROGRESS_SEEN` static in the adapter biases worlds to draw tracks
from the progress table.

## Per function

### `slots.toml` (27 functions)

| Original | Rust | Worlds | Exact | Stale event bytes | Undefined | Traps | Mismatches |
|---|---|---:|---:|---:|---:|---:|---:|
| `func_80016DA0` | `Music::load_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80016DF8` | `Music::unload_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80016E7C` | `Music::unload_unused_tracks` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80016ED0` | `Music::start_track` | 1000 | 588 | 412 | 0 | 161 | 0 |
| `func_80017070` | `Music::track_channel_mask_of_slot` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800170D4` | `Music::channel_mask_of_slot` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017108` | `Music::slot_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_8001713C` | `Music::switch_track` | 1000 | 599 | 401 | 0 | 46 | 0 |
| `func_80017210` | `Music::slot_player_state` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017244` | `Music::stop_all` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800172D4` | `Music::queue_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017330` | `Music::mute_or_restart` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800173B0` | `Music::queue_unmute` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017404` | `Music::set_volume` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800174C0` | `Music::set_tempo` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017534` | `Music::set_fx_mix_adjustment` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800175A0` | `Music::read_sequence_ticks` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800175F0` | `Music::update` | 1000 | 605 | 395 | 0 | 10 | 0 |
| `func_80017764` | `MusicTables::track_volume` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017778` | `Music::is_idle` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800177C4` | `Music::is_muted_and_idle` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017810` | `Music::player` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017850` | `Music::refresh_channels_of_slot` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017864` | `Music::reset_channel_state` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800178C4` | `Music::set_channel_mask` | 1000 | 1000 | 0 | 0 | 230 | 0 |
| `func_80017D74` | `Music::ramp_tempo` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80017EC0` | `Music::step_tempo_ramp` | 1000 | 1000 | 0 | 0 | 0 | 0 |

### `tracks.toml` (45 functions)

| Original | Rust | Worlds | Exact | Stale event bytes | Undefined | Traps | Mismatches |
|---|---|---:|---:|---:|---:|---:|---:|
| `func_800FB540` | `Music::mark_track_heard` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FB5BC` | `Music::clear_track_heard` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FB5F8` | `Music::track_slot_for` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FB650` | `Music::reset_requests` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FB6C0` | `Music::reset_requests` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FB6E0` | `Music::reset_track_slot` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FB774` | `Music::stop_track_slot` | 1000 | 461 | 539 | 0 | 0 | 0 |
| `func_800FB808` | `Music::start_tracks` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FB908` | `Music::shut_down_tracks` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FBEC8` | `Music::lowest_request` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FBF9C` | `Music::add_volume_request` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC124` | `Music::play_dedicated_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC1A8` | `Music::stop_dedicated_track` | 1000 | 469 | 531 | 0 | 0 | 0 |
| `func_800FC1CC` | `Music::fade_all_but_dedicated` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC240` | `Music::fade_non_theme_tracks` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC2C4` | `Music::fade_unmarked_tracks` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC348` | `Music::fade_non_theme_tracks` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC3D8` | `fade_step` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC4B0` | `Music::fade_step_of_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC508` | `Music::start_track_at` | 1000 | 657 | 343 | 0 | 0 | 0 |
| `func_800FC618` | `Music::start_track_at` | 1000 | 827 | 173 | 0 | 0 | 0 |
| `func_800FC63C` | `Music::start_track_at` | 1000 | 505 | 495 | 0 | 0 | 0 |
| `func_800FC660` | `Music::start_track_at` | 1000 | 461 | 539 | 0 | 0 | 0 |
| `func_800FC688` | `Music::start_track_at` | 1000 | 510 | 490 | 0 | 0 | 0 |
| `func_800FC6B0` | `Music::start_track_if_free` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC74C` | `Music::stop_track` | 1000 | 641 | 359 | 0 | 0 | 0 |
| `func_800FC788` | `Music::set_keep_mark` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC7C4` | `Music::stop_all_tracks` | 1000 | 45 | 955 | 0 | 0 | 0 |
| `func_800FC81C` | `Music::stop_non_theme_tracks` | 1000 | 99 | 901 | 0 | 0 | 0 |
| `func_800FC884` | `Music::stop_unmarked_tracks` | 1000 | 192 | 808 | 0 | 0 | 0 |
| `func_800FC8EC` | `Music::reset_pairs` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC934` | `Music::set_normal_pair` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC97C` | `Music::set_paused_pair` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FC9B4` | `Music::set_default_pair` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FCA90` | `Music::stop_track_at_zero` | 1000 | 758 | 242 | 0 | 0 | 0 |
| `func_800FCAE0` | `Music::fade_track` | 1000 | 920 | 80 | 0 | 0 | 0 |
| `func_800FCB00` | `Music::fade_track` | 1000 | 855 | 145 | 0 | 0 | 0 |
| `func_800FCB54` | `Music::fade_track` | 1000 | 855 | 145 | 0 | 0 | 0 |
| `func_800FCB9C` | `Music::fade_track` | 1000 | 867 | 133 | 0 | 0 | 0 |
| `func_800FCCD4` | `Music::is_track_playing` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FCD14` | `Music::set_track_tempo` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FCDB4` | `Music::track_channel_mask` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FCDE0` | `Music::set_track_channels` | 1000 | 1000 | 0 | 0 | 7 | 0 |
| `func_800FCED0` | `Music::ramp_track_tempo` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FCF50` | `Music::track_progress_flag` | 1000 | 1000 | 0 | 0 | 0 | 0 |

### `zone.toml` (10 functions)

| Original | Rust | Worlds | Exact | Stale event bytes | Undefined | Traps | Mismatches |
|---|---|---:|---:|---:|---:|---:|---:|
| `func_800C75A0` | `MusicTables::zone_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800C75B4` | `Music::zone_state` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800C75C0` | `Music::end_zone_music` | 1000 | 73 | 927 | 0 | 0 | 0 |
| `func_800C75E8` | `Music::reset_zone_music` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800C7618` | `Music::fade_zone_track` | 1000 | 811 | 189 | 0 | 2 | 0 |
| `func_800C76E8` | `Music::suspend_zone_music` | 1000 | 921 | 79 | 0 | 0 | 0 |
| `func_800C775C` | `Music::resume_zone_music` | 1000 | 969 | 31 | 0 | 0 | 0 |
| `func_800C77DC` | `Music::set_zone_state` | 1000 | 804 | 196 | 0 | 0 | 0 |
| `func_800C78CC` | `Music::suspend_or_resume_zone_music` | 1000 | 940 | 60 | 0 | 1 | 0 |
| `func_800C7900` | `Music::restart_zone_track` | 1000 | 936 | 64 | 0 | 0 | 0 |

### `theme.toml` (25 functions)

| Original | Rust | Worlds | Exact | Stale event bytes | Undefined | Traps | Mismatches |
|---|---|---:|---:|---:|---:|---:|---:|
| `func_800FE614` | `Music::reset_theme` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FDC28` | `Music::set_theme_phase` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE7A8` | `Music::is_theme_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FEC28` | `Music::duck_category` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FEC60` | `Music::add_duck` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FECB8` | `Music::remove_duck` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FED0C` | `Music::change_track_duck` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FED70` | `Music::add_duck_for_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FED90` | `Music::remove_duck_for_track` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FEC1C` | `Music::set_duck_scale` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE734` | `Music::set_theme_suspended` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE844` | `Music::set_theme_hold` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE890` | `Music::theme_hold` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE89C` | `Music::request_theme_retry` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE8AC` | `Music::request_theme_reapply` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE820` | `Music::set_theme_speed` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FF000` | `Music::set_theme_volume_enabled` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FF01C` | `Music::set_theme_volume` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE850` | `Music::keep_theme_phase` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE870` | `Music::keep_theme_ambient` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE3EC` | `Music::stop_theme_main_track` | 1000 | 757 | 243 | 0 | 0 | 0 |
| `func_800FE4E4` | `Music::stop_theme` | 1000 | 792 | 208 | 0 | 0 | 0 |
| `func_800FE6F8` | `Music::enable_theme` | 1000 | 941 | 59 | 0 | 0 | 0 |
| `func_800FE914` | `Music::apply_ducks` | 1000 | 802 | 198 | 0 | 0 | 0 |
| `func_800FEF94` | `MusicTables::theme_entry` | 1000 | 1000 | 0 | 0 | 0 | 0 |

## Mutation check
351 mutants.

**Slots (170):** 167 caught. Three gaps closed on the way (#38 no play, by
raising the queue item counts; #163 and #165, the step boundaries, by
boundary worlds). Three survivors, all equivalent:
- #41 adds an extra refresh of the refresh flag, which is only ever set.
- #133 replaces the ROM constant with the literal `1.0e6`, the build's value.
- #135 changes the float operation order in the steps of
  `set_channel_mask`. It survived 40,000 worlds with seconds within 2 ulp of
  the step boundary: equivalent by sampling, not by proof.

**Tracks, zone and theme (181):** 171 caught. #4 (progress table one short)
was a gap, closed by drawing progress-table tracks (caught at 8000 worlds);
#148 had a wrong pattern, fixed and caught. Ten survivors, rerun at 8000
worlds each, all equivalent:
- #39 (`<=` for `<` in the lowest-request tie): equal volume and step give
  identical values.
- #44 (`NO_STEP` 0x3FFFFFFF against 0x40000000): differs only for a step of
  exactly 0x3FFFFFFF, which no caller produces.
- #55, #56, #84, #101, #102 (`elapsed`, `step`, `volume` stores after
  `reset_track_slot`) and #77 (`stop_at_zero = false` in `start_track_at`):
  the reset already zeroes these fields.
- #108 (`is_track_playing` as `>= 0` for `!= -1`): track values below -1 are
  never written.
- #137 (`resume_zone_music` clamp with `<=`): setting 0 to 0 does nothing.

## Findings

### Bugs in the original [G]
- **[G, latent]** Slot numbers and table indices are unchecked: a slot of 6
  or more indexes past the slots, a track of 168 or more reads past
  `D_8003F600`.
- **[G, latent]** A request owner of 5 or more writes into the next track
  slot.
- **[G, reachable, harmless]** `func_800FB774` passes track -1 and reads
  the zero padding before `D_8003F600`; the port returns 0, and the oracle
  confirms it.

### Decomp artefacts [D]
- `func_80017D74`, `func_80017EC0`, `func_800FCDB4` and `func_800FC8EC`
  call `func_80017810` and similar without their argument (K&R); `$a0`
  still holds it, and the port passes it explicitly.
- `func_80017778` and `func_800177C4` are declared `volatile unsigned int`
  and return on one path only; the other path leaves 0 in `$v0`, and both
  callers test it, so the value is behaviour.
- `func_80017534` takes its two floats as `s32` and passes the bits on to a
  float function.
- `D_80079FA2`, `D_8007A198`, `D_8007A1AC`, `D_8007A1B0` and `D_8007A20C`
  are alias names of addresses inside the slots, indexed by `slot * 0x274`.
- `func_80016ED0_unproto` is a weak alias that only exists to compile the
  call the old way.

### Open questions [Q]
- Q-1: `D_80135A04` and `D_80135A08` point into ROM tables of 12-byte
  entries; a typed table reference is a decision shared with wave 4.
- The flag names (`refresh_channels`, `hold`, `KEEP_PHASE_FLAG`,
  `KEEP_AMBIENT_FLAG`) are inferred from use.
- The sfx trait for the ambient sources, shared with `bt_audio::sfx`
  (answered in the second unit: there is no trait; the music calls the
  sources directly).

### Assumptions [A]
- A-1: `func_80016C00` is ported without an oracle entry (unit tests only).
- The queue counter at player +0x58 is always 0.
- The padding before `D_8003F600` is zero in the build.
- A read of an erased free-list element is unreachable.

### Equivalence decisions [E]
- The asset cache behind `MusicEnvironment`; the clock with the audio
  thread; the merged wrappers; the dropped defragmentation (above).
- The GameMessages interface is unused by the music.

## Deferred (`mapping/deferred.toml`)
This is the state after the first unit. The second unit (below) ported the
overlay `co/themedll`, `func_800FE740`, `func_800FE8BC`, `func_800FE8EC`,
`func_800FF038` and `func_800FEDC4`; what is left:
- `func_800FB968` waits for `func_800FDC58`.
- `func_800FCFB0`, `func_800FD2A0`, `func_800FDBB8`, `func_800FDC58`: Q-1
  and the wave 4 queries.

---

# Second unit: the level theme, the ambient sources and the wiring (worker w3, audio-music-2)

Ported and verified: the overlay `overlays/co/themedll.c` as
`bt_audio::music::level_theme` (all nine functions, including the K&R
`func_80800388_cothemedll`, which the dossier and the skeleton miss), the four
functions of `core2/1ED68A0.c` that call it (`func_800FE740`, `func_800FE8BC`,
`func_800FE8EC`, `func_800FF038`) and the ambient sound sources `func_800FEDC4`
(`bt_audio::music::ambient`): 14 functions in two new specifications
(`verification/specs/bt_audio/music/{level_theme,theme_overlay}.toml`), 0
mismatches. The music and the sound effects are wired (below). Not ported, as
the brief says: `func_800FB968` and the four functions that choose the theme's
table entry (`func_800FCFB0`, `func_800FD2A0`, `func_800FDBB8`,
`func_800FDC58`: Q-1 and wave 4).

## Design

- **Modules.** `music/level_theme.rs` (the overlay and the four wrappers, as
  methods of `Music`), `music/ambient.rs` (`Music::set_ambient_source`). The
  four wrappers are the same Rust functions as the entry points they call:
  `Music::theme_state_changed` carries `cothemedll_entrypoint_5` and
  `func_800FE8BC`, `switch_level_theme` `_4` and `func_800FE8EC`,
  `end_level_theme` `_2` and `func_800FF038`; `set_up_level_theme` is `_3`, and
  `init_level_theme` (`func_800FE740`) a function of its own, because it also
  clears the pointer globals. Each original has its own oracle entry.
- **The overlay's tables** (`D_80800730`, `D_80800D34`, `D_80800CB4`) are ROM
  content of the overlay: `LevelThemeTables` in `MusicTables::level_theme`,
  read by the caller. The adapter reads them as ROM words by symbol (814
  halfwords in the spec); the ambient table `D_80123E64` is
  `MusicTables::ambient_sounds` (12 words). Nothing is copied.
- **Theme state.** `ThemeState` gained the fields the overlay sets:
  `track_variant` (+0xC), `map_changed` (+0x12), `cleared_word` (+0x1C),
  `variation_mode` (+0x20), `zone_group` (+0x28), `zone_volume` (+0x2C) and
  `applied_entry` (`D_80135A08`, kept as the address: Q-1).
- **Environment.** `MusicEnvironment` gained `take_progress_flag`
  (`func_800DA9E4(flag, 0)`, which returns the flag and clears it: the overlay
  clears the flags 0x674 and 0x675 when it leaves a map) and `current_map`
  (`func_800EA05C`).
- **The ambient sources** call the sound sources of `bt_audio::sfx` for real:
  `Music::set_ambient_source` and `Music::end_level_theme` take the
  `SoundSources` and their `Context` (the environment, the wave cache, the ROM
  and the frame counter) as arguments. The ROM is passed on only (D-26). The
  environment of `end_level_theme` must be a `MusicEnvironment` too.

## The wiring of the two modules

What changed:

- **Music calls the sound sources** (12 calls, all in `func_800FEDC4`): direct
  calls of `SoundSources` methods; there is no trait. The oracle runs the 12
  functions and their callees (the TU `core2/1E9A960.c`, the wrappers of the
  sound player, the wave cache, the maths) for real, with the sources' world in
  the case (the 60 sources, the 16 voice handles, the settings).
  `func_800C3648` is called with an argument it ignores: the port makes the first
  `map_id` query and discards it, so that the stub log matches (D).
- **The sound sources call the music** (4 calls: duck, restore, stop all,
  unload): the trait `sfx::MusicRequests` stays, because the sources do not own
  the music; `bt_audio::music::MusicLink` (a `&mut Music` and its
  `&mut dyn MusicEnvironment`) implements it with `add_duck`, `remove_duck`,
  `stop_all` and `unload_unused_tracks`. The game's environment for the sources
  holds the link.
- **Specs.** In the four sfx specs that stubbed `func_800FEC60` and
  `func_800FECB8` (`sources`, `channel_pool`, `footsteps`, `sound_list`: 57
  entries) the two stubs are gone; the entries allow `func_800FEC60`,
  `func_800FECB8` and `func_800FEC28`, and the specs have the duck state of the
  music as state words (`duck_counts` = `D_80135A10`, `ducks_changed` =
  `D_80123E60`, `duck_scale` = `D_801359F0`, `game_mode` = `D_8012762C`;
  appended, so the positions of the other words stay). The sfx adapter builds a
  music with that state and its environment carries the requests out through
  `MusicLink`. `func_80017244` and `func_80016E7C` (stop every slot, unload the
  unused tracks) stay stubs in the one entry that calls them (`unload_music`):
  their state is the six sequence players and the asset cache, a world that does
  not fit a case of the sound sources; both are verified in `slots.toml`.
- **The borrow.** The music is borrowed for the whole of `set_ambient_source`
  and `end_level_theme`, so a source that ducks the music (the ones the theme
  starts do not: `func_800C2E04` leaves `ducks_music` false; a handle left in the
  state from before may name one) cannot ask the same `Music` through the
  environment. Neither function touches the duck counters. In the new specs the
  duck requests run for real as well: the adapter gives the environment a link
  to a second music that carries the duck state of the case and copies the
  counters back. The game's world has to keep the duck state apart from `Music`
  or defer the requests (Q-6).

## Verification

Each entry runs 1000 worlds of the music (`tests/audio_music.rs`, `world_case`,
extended) plus, for the three entries that reach the sound sources, a pool of
sources: sources with every flag combination, voice handles with and without a
sound, the ambient sounds' waves in the sound effects' pool (85 % of the
worlds; a lookup that misses reads the ROM, which the sources' adapter counts as
undefined), handles in the theme's state naming allocated sources, and the
ambient sounds of the theme. The overlay's entry points take the address of the
theme's state block (`D_801359C0`), which the adapter checks. The maps are drawn
from the tables (a map of the table, a pseudo-map of the overrides, a map of the
two groups that keep their ambient sources, any); the stub of `func_800EA05C`
answers one of them (for `func_80800388_cothemedll` and
`cothemedll_entrypoint_4` a map of the same group as the new map half of the
time). The float inputs of `func_800FEDC4` include the smallest normal float
(B-10); the specs keep the B-10 special values on.

Adapters: `port_tests/src/audio_music_level_theme.rs` (`SPEC`, `candidate`;
serves both specs) and the thin `audio_music_theme_calls.rs`. Helpers: the
sound sources' world (`audio_sfx_world.rs`, whose `Env` now also implements
`MusicEnvironment` and can carry the duck requests out) and `audio_music.rs`
(`blank_music`, `GameModeOnly`).

## Per function

Worlds per entry: 1000. "Stale event bytes" and "Traps" as in the first unit;
"Undefined" worlds are those where the port reports an unreadable memory (here
the wave cache missed and would read the ROM); the original's trap in the same
worlds is the stub it leaves.

### `level_theme.toml` (9 functions)

| Original | Rust | Worlds | Exact | Stale event bytes | Undefined | Traps | Mismatches |
|---|---|---:|---:|---:|---:|---:|---:|
| `func_80800000_cothemedll` | `Music::level_theme_entry` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `cothemedll_entrypoint_0` | `Music::preload_level_theme` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `cothemedll_entrypoint_1` | `Music::variation_entry_of_map` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `cothemedll_entrypoint_2` | `Music::end_level_theme` | 1000 | 886 | 114 | 0 | 0 | 0 |
| `cothemedll_entrypoint_3` | `Music::set_up_level_theme` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `cothemedll_entrypoint_4` | `Music::switch_level_theme` | 1000 | 893 | 107 | 0 | 0 | 0 |
| `func_80800388_cothemedll` | `Music::keep_theme_between_linked_maps` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_80800524_cothemedll` | `Music::recheck_theme_track` | 1000 | 614 | 386 | 0 | 0 | 0 |
| `cothemedll_entrypoint_5` | `Music::theme_state_changed` | 1000 | 887 | 113 | 0 | 0 | 0 |

### `theme_overlay.toml` (5 functions)

| Original | Rust | Worlds | Exact | Stale event bytes | Undefined | Traps | Mismatches |
|---|---|---:|---:|---:|---:|---:|---:|
| `func_800FE740` | `Music::init_level_theme` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE8BC` | `Music::theme_state_changed` | 1000 | 887 | 113 | 0 | 0 | 0 |
| `func_800FE8EC` | `Music::switch_level_theme` | 1000 | 883 | 117 | 0 | 0 | 0 |
| `func_800FF038` | `Music::end_level_theme` | 1000 | 886 | 114 | 0 | 0 | 0 |
| `func_800FEDC4` | `Music::set_ambient_source` | 1000 | 988 | 0 | 12 | 12 | 0 |

The four sound-effects specifications that carry the duck requests for real
(`sources`, `channel_pool`, `footsteps`, `sound_list`) are green with 0
mismatches in the harness's generated cases and in the worlds, with the same
number of cases as before; the first four specifications of the music are
unchanged (0 mismatches, the same counts as the first unit).

## Mutation check

191 mutants in all, on a copy of the repositories, each run against the entries
of the changed function (every comparison, boundary, constant, loop bound,
write and order of the 14 functions and the ambient code; the wiring).

**Level theme and ambient sources (176):** 170 caught. Six survivors: five
equivalent, one a gap in the oracle's inputs (#155), closed:
- #17 (`& 1` for `& 3` in `ThemeMapEntry::variant`): every entry of the ROM's
  table has a variant of 0 or 1, and the oracle reads the ROM's table. The unit
  test of the track word covers variant 3.
- #19 (`as u16` dropped before `& 3`): the same two bits.
- #55 (a `break` after the last match of `D_80800CB4`): no map is in the table
  twice.
- #77 (the factor 0.5 for 1.0 in the silencing calls of `end_level_theme`): the
  factor is not used for sound 0.
- #113 (the `break` after a group in `keep_theme_between_linked_maps`): the two
  groups share no map.
- #155 (`fade_time > 0.0` for `!= 0.0` in `set_ambient_source`): differs for a
  negative fade time only, which no caller passes: a gap in the inputs. The
  oracle's inputs now include -1.0 (outside the callers' domain on purpose);
  the mutant, and `< 0.0` for the same test, are caught.

**Wiring (15):** 15 caught: `MusicLink::duck_music` and `restore_music` swapped,
with another request, removed; the requests of `SoundSources::play`, the stop
and the update with another number, swapped, negated or removed; the order of the
two calls of `unload_music`. `MusicLink::stop_all_music` and `unload_unused_music`
are not reached by the sources' oracle (the entry that calls them stubs both, see
above); the unit test `the_link_stops_every_slot_and_unloads_the_tracks_no_slot_plays`
covers them, and `Music::stop_all` and `Music::unload_unused_tracks` themselves
are verified in `slots.toml`.

## Findings

### Bugs in the original [G]
- **[G, latent]** `func_800FEDC4`: a sound number above 4 reads behind the table
  `D_80123E64` (four records), a slot of 2 or more behind the theme's state. The
  callers pass slots 0 and 1 and sounds 0 to 4. The port panics.
- **[G, latent]** `cothemedll_entrypoint_3`, `func_80800000_cothemedll`: the loops
  over the overlay's tables read on past a table without terminator; the volume
  limit of the main track indexes `D_8003F600` with the track of the entry (at
  most 0x86). The port panics.
- **[G, latent, reproduced]** `func_800FEDC4`: the product of record volume and
  factor is converted without a check; the port panics where the console stops.

### Decomp artefacts [D]
- `cothemedll_entrypoint_1` is declared without a parameter and calls
  `func_80800000_cothemedll` without an argument: the map is the caller's `$a0`.
  `cothemedll_entrypoint_0` and `func_800FE8EC` are called without their map (the
  callers' `$a0`).
- `func_800FE740` passes the map to `cothemedll_entrypoint_3`, which takes only the
  state and asks `func_800EA05C` itself: the stub is called twice in a row.
- `ThemeEntry` is one struct for two tables of different meaning (the themes and
  the overrides), `ThemeEnt` and `ThemeOption` are casts of it; `ThemeTransition`
  names bytes of the theme state that the other TU calls `D_801359CE`
  (`keep_track`), `D_801359C8` (`track`) and `D_80135A01` (`unk_41`).
- `func_80800388_cothemedll` has a K&R definition and is in neither the dossier
  nor the skeleton; `cothemedll_entrypoint_5` calls `func_800FC348` with four
  arguments, the function takes three.
- `func_800FE8BC`, `func_800FE8EC` and `func_800FF038` are declared `int` without a
  `return`.
- `func_800FEDC4` passes the map to `func_800C3648`, which ignores it.
  `D_80123E5E` is a linker symbol inside `D_80123E64`: `D_80123E5E[n][0]` is the
  volume of record `n - 1`.

### Open questions [Q]
- Q-1 as before: the typed reference into the ROM tables; until then
  `ThemeState::applied_entry` is the address `D_80135A08` holds.
- Q-6: a source that ducks the music, started or stopped from inside a call of the
  music (the ambient sources), asks the music through the environment while the
  music is borrowed. The duck counters have to live apart from `Music` in the
  world (or the requests be deferred). The port is the same either way.
- The names of the arguments of `cothemedll_entrypoint_5` (`from`, `to`: the
  game's state before and after a change; `gsworldDll_entrypoint_3` passes its
  current and next value) are inferred from what the function does.
- Should the world own `Music` and `SoundSources` side by side, as the wiring
  assumes? Wave 4 decides.

### Assumptions [A]
- A-2: the sound sources start the ambient sounds from a wave cache that already
  holds their waves (instrument 0, wave `sound - 1001`); a miss reads the ROM,
  which the oracle does not run (undefined, counted).
- A-3: a source the theme allocates does not duck the music (the allocation resets
  the flag; the sources' own oracle covers that).
- The stop callback of a source is the one the game registers (`func_8009D3F8`, a
  stub), as in the sources' specifications.
- The `ThemeState` fields `cleared_word` (+0x1C) and `map_changed` (+0x12) are
  written and never read by any function of the build.

### Equivalence decisions [E]
- The wrappers are merged with their entry points (above).
- `D_80135A10[6]` is cleared always; the original clears it when it is not 0.
- The overlay's tables keep their terminators.
- The first `map_id` query of `func_800FEDC4` is made and discarded.
- `MusicLink` and the unchanged trait for the sources' requests (above).

## Deferred (`integration/deferred.toml`)
- Removed: the four calls of the overlay and the overlay's eight functions in the
  entry. `func_800FEDC4` had no entry of its own; `func_80800388_cothemedll` was
  not in the overlay's.
- The entry of `func_800FCFB0`, `func_800FD2A0`, `func_800FDBB8`, `func_800FDC58`
  is replaced by one without the ambient sources in its text.
