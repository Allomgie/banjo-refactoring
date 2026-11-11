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
| `func_800FE844` | `Music::set_byte_ce` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE890` | `Music::byte_ce` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE89C` | `Music::request_theme_retry` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE8AC` | `Music::request_theme_reapply` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE820` | `Music::set_theme_speed` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FF000` | `Music::set_theme_volume_enabled` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FF01C` | `Music::set_theme_volume` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE850` | `Music::set_theme_flag_674` | 1000 | 1000 | 0 | 0 | 0 | 0 |
| `func_800FE870` | `Music::set_theme_flag_675` | 1000 | 1000 | 0 | 0 | 0 | 0 |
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
- The flag names (`refresh_channels`, `byte_ce`, `flag_674`, `flag_675`) are
  inferred from use.
- The sfx trait for the ambient sources, shared with `bt_audio::sfx`.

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
- `func_800FB968` waits for `func_800FDC58`.
- `func_800FCFB0`, `func_800FD2A0`, `func_800FDBB8`, `func_800FDC58`: Q-1
  and the wave 4 queries.
- `func_800FE740`, `func_800FE8BC`, `func_800FE8EC`, `func_800FF038`:
  overlay calls (`func_800FE740` also clears `D_80135A10[6]`, `D_80135A08`
  and `D_80135A0C` and calls entry points 3 and 1).
- `func_800FEDC4` (ambient sources) calls into `bt_audio::sfx`.
- The overlay `co/themedll` (`func_80800000`, `func_80800388`,
  `func_80800524`, `cothemedll_entrypoint_0` to `_5`) waits for the sfx
  interface and the overlay's tables.
