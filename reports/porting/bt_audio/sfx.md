# Porting report: bt_audio::sfx and bt_audio::sfx::sound_list (worker w4, wave 3a layer C)

From `core2/1E9A960.c` (101 functions), `core2/1EB5C70.c` (10), `core2/1EE7080.c`
(6), two functions of `core2/1EDDC40.c` (the footsteps) and
`overlays/gc/audiolist.c` (2): 121 functions, decomp `dd255b2`. The dossier and the
skeletons list 119: two K&R definitions are missing from them (`func_800C4B7C`,
`func_8010DA30`). Nothing is deferred. The other 26 functions of
`core2/1EDDC40.c` belong to `bt_game::actors::framework`.

Modules (`crates/bt-audio/src/`): `sfx.rs` (sources, voice handles, update, play
helpers, the interface traits), `sfx/script.rs` (the sound-script interpreter),
`sfx/sound_api.rs` (`core2/1EB5C70.c`), `sfx/channel_pool.rs` (`core2/1EE7080.c`),
`sfx/footsteps.rs`, `sfx/sound_list.rs`. Specifications:
`verification/specs/bt_audio/sfx/{sources,sound_api,channel_pool,footsteps,sound_list}.toml`.
Adapter and test in the runner repository: `port_tests/src/audio_sfx.rs`,
`port_tests/src/audio_sfx_world.rs` (a helper module: the world and the
environment), `port_tests/tests/audio_sfx.rs` (needs the developer's ROM, because
the wave cache's ROM-DMA stub is declared).

## Shape of the port

- **The pool.** 60 `SoundSource` (0x80 bytes) in `SoundSources::sources`, 16
  `VoiceEntry` in `SoundSources::voices` (a `VoiceTable`, which implements the sound
  player's `SoundHandles`), the six settings globals in `SourceSettings`. A source is
  a `SourceId` (a `u8`, 0 none) as in the original; the allocation order is the
  original's (first free from 1). The bit field at +0x78 and the halfword at +0x7C
  are typed (`ReleasePolicy`, `SourceState`, `PitchMode`, `PendingChanges`).
- **Interfaces.** Everything outside is the trait `Environment`, one method per call
  of the original with typed arguments, with the supertraits `SoundPlayback` (the
  sound player) and `MusicRequests` (`bt_audio::music`, ported at the same time: a
  small trait of this module). The wave cache runs for real through a `Context`. The
  footsteps add `FootstepEnvironment`. Operations in the traits: `SoundPlayback`:
  create the player, start a sound with its owner handle, the phase, stop, post an
  event. `MusicRequests`: duck, restore, stop all, unload. `Environment`: frame
  time, random int and float (secondary stream), camera position and rotation,
  player count, section flag, nearest player, camera of a player and its mode and
  position, submerged flags, swim state, map id, scene mode, dialog flag, zone
  lookup (the source's cache words in and out), zone flag and kind, the audio
  thread priority, the stop callback. `FootstepEnvironment`: the actor's position,
  pan flag, animation at a frame and floor flags; game mode, player position,
  surface of floor flags, the sound of a step.
- **The script.** `Opcode` (the original's codes as discriminants), `SoundOp`,
  `ScriptReader`; `SoundSources::run_script` carries each op out in order.
- **Duplicates.** `func_800C427C` is `update`; `func_800C4104`, `func_800C4208` and
  `func_800C4244` are `play_positional` with listener modes 2, 1 and 0 (each its own
  entry of the specification). `func_800C2C4C` and `func_800C2E40` differ (the
  second stops the source first and keeps the voice handle and the behind flags),
  so they stay two functions over a private helper.
- **Without caller** (decomp `dd255b2`, checked by a scan of the C sources):
  `func_800C30B8`, `func_800C38E4`, `func_800C3E00`, `func_800C3EE4`,
  `func_800DC508`, `func_800DC528`. Ported and verified; their docs say so.

## Functions

Entries are the `[[function]]` blocks of the specifications (an original with
several stub variants has several). Generated cases are the harness' own; worlds are
the cases the test builds on top (see below), 150 per entry. "Undefined" cases are
counted and not compared (see below). All numbers are from the final run.

| Original | Rust | Entries | Generated cases (traps, undefined) | Worlds (exact, undefined, traps) | Mismatches |
|---|---|---|---|---|---|
| `func_800C1070` | `listener_position` | 4 | 2000 (0, 0) | 600 (600, 0, 0) | 0 |
| `func_800C1104` | `listener_is_underwater` | 7 | 3500 (0, 0) | 1050 (1050, 0, 0) | 0 |
| `func_800C11F8` | `SoundSource::set_release_policy` | 1 | 545 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1210` | `SoundSource::set_state` | 1 | 540 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C122C` | `SourceSettings::reverb_mix` | 1 | 1012 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C13A0` | `SoundSource::mark_pending` | 1 | 580 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C13B0` | `SoundSource::clear_pending` | 1 | 580 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C13C4` | `SoundSource::pending_among` | 1 | 580 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C13D0` | `SoundSource::none_pending` | 1 | 540 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C13E4` | `SoundSources::clear_all_sources` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1414` | `SoundSources::source` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1430` | `VoiceTable::owner` | 1 | 504 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1448` | `VoiceTable::sound` | 1 | 502 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C145C` | `SoundSources::allocate_id` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1568` | `VoiceTable::release` | 1 | 502 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C157C` | `VoiceTable::clear` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C15BC` | `VoiceTable::allocate` | 1 | 500 (0, 0) | 150 (122, 28, 0) | 0 |
| `func_800C16A4` | `SoundSources::release_source` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C16F8` | `start_voice` | 1 | 515 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1860` | `stop_voice` | 3 | 1515 (0, 0) | 450 (450, 0, 0) | 0 |
| `func_800C18C8` | `set_voice_effect_mix` | 1 | 824 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C191C` | `set_voice_pan` | 1 | 515 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1950` | `set_voice_pitch` | 1 | 515 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C1984` | `set_voice_volume` | 1 | 572 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C19E4` | `distance_volume` | 2 | 1080 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800C1AA4` | `update_pan` | 1 | 505 (0, 258) | 150 (78, 72, 0) | 0 |
| `func_800C1CCC` | `scale_volume_for_listener` | 2 | 1080 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800C1D80` | `SoundSources::update_voice` | 3 | 1512 (6, 8) | 450 (444, 6, 1) | 0 |
| `func_800C2000` | `SoundSources::update_source` | 2 | 1008 (13, 4) | 300 (297, 3, 0) | 0 |
| `func_800C269C` | `SoundSources::is_finished_and_silent` | 1 | 505 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2718` | `SoundSources::update` | 2 | 1000 (354, 84) | 300 (205, 95, 155) | 0 |
| `func_800C2840` | `SoundSources::play_sound` | 1 | 980 (0, 0) | 150 (123, 27, 0) | 0 |
| `func_800C28D8` | `SoundSources::reset` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2900` | `SoundSources::stop_all_and_wait` | 1 | 500 (0, 0) | 0 (0, 0, 0) | 0 |
| `func_800C2A08` | `SoundSources::init` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2A5C` | `unused_source_hook` | 1 | 504 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2A68` | `unload_music` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2A90` | `SoundSources::shut_down` | 1 | 500 (0, 0) | 0 (0, 0, 0) | 0 |
| `func_800C2AB8` | `SoundSources::free_finished_sources` | 1 | 500 (0, 0) | 150 (0, 150, 0) | 0 |
| `func_800C2B80` | `SoundSources::tick_countdowns` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2C4C` | `SoundSources::initialize_source` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2E04` | `SoundSources::allocate_source` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2E40` | `SoundSources::reinitialize_source` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C2FDC` | `SoundSources::finish` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C301C` | `SoundSources::set_sound` | 1 | 530 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3058` | `SoundSources::set_volume` | 1 | 548 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C30B8` | `SoundSources::set_volume_by_distance` | 2 | 2400 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800C316C` | `SoundSources::enable_envelope` | 1 | 716 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C31DC` | `SoundSources::set_pitch` | 1 | 512 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3224` | `SoundSources::wander_pitch` | 1 | 530 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C32C4` | `SoundSources::set_reverb` | 1 | 524 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C330C` | `SoundSources::set_policy` | 1 | 536 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C334C` | `SoundSources::set_fixed_pan` | 1 | 524 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3394` | `SoundSources::set_stop_callback` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C33DC` | `SoundSources::set_positional_flag` | 1 | 530 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3418` | `SoundSources::set_listener_mode` | 1 | 530 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C34CC` | `SoundSources::set_volume_ducked` | 1 | 518 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3528` | `SoundSources::set_reverb_raw` | 1 | 518 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3584` | `SoundSources::set_audible_range` | 1 | 524 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C35E8` | `SoundSources::set_position` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3648` | `SoundSources::set_context_to_current_map` | 1 | 512 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C368C` | `SoundSources::set_positional` | 1 | 524 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C36F4` | `SoundSources::set_countdown` | 1 | 524 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3730` | `SoundSources::set_pitch_sweep` | 1 | 836 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3798` | `SoundSources::set_listener_volume` | 1 | 596 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C37E0` | `SoundSources::set_pitch_wobble` | 1 | 524 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3868` | `SoundSources::set_pitch_curve` | 1 | 1100 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C38E4` | `SoundSources::sound` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3920` | `SoundSources::volume` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C395C` | `SoundSources::pitch` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C39A0` | `SoundSources::release_policy` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C39D0` | `is_audible` | 2 | 1010 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800C3A40` | `SoundSources::start_envelope` | 1 | 1250 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3AE0` | `SoundSources::scale_volume` | 1 | 536 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3B8C` | `SoundSources::set_release_when_timed_out` | 1 | 530 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3BDC` | `SoundSources::play` | 2 | 1012 (22, 30) | 300 (255, 45, 4) | 0 |
| `func_800C3CE8` | `SoundSources::stop` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3D78` | `SoundSources::is_playing` | 1 | 506 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3E00` | `SoundSources::is_sound_playing` | 1 | 503 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C3E88` | `SoundSources::play_default` | 1 | 502 (0, 0) | 150 (121, 29, 0) | 0 |
| `func_800C3EB8` | `SoundSources::play_default_unaffected` | 1 | 502 (0, 0) | 150 (128, 22, 0) | 0 |
| `func_800C3EE4` | `SoundSources::play_with_volume` | 1 | 516 (0, 0) | 150 (126, 24, 0) | 0 |
| `func_800C3F14` | `SoundSources::play_with_pitch` | 1 | 504 (0, 0) | 150 (126, 24, 0) | 0 |
| `func_800C3F48` | `SoundSources::play_packed` | 1 | 507 (0, 0) | 150 (132, 18, 0) | 0 |
| `func_800C3FC0` | `SoundSources::play_with_pitch_and_volume` | 1 | 532 (0, 0) | 150 (127, 23, 0) | 0 |
| `func_800C3FF0` | `SoundSources::play_with_pitch_and_volume_unaffected` | 1 | 532 (0, 0) | 150 (128, 22, 0) | 0 |
| `func_800C401C` | `SoundSources::play_positional` | 2 | 2920 (0, 0) | 300 (285, 15, 0) | 0 |
| `func_800C4104` | `SoundSources::play_positional (mode 2)` | 1 | 692 (0, 0) | 150 (136, 14, 0) | 0 |
| `func_800C4140` | `SoundSources::play_packed_positional` | 1 | 535 (0, 0) | 150 (131, 19, 0) | 0 |
| `func_800C4208` | `SoundSources::play_positional (mode 1)` | 1 | 692 (0, 0) | 150 (141, 9, 0) | 0 |
| `func_800C4244` | `SoundSources::play_positional (mode 0)` | 1 | 692 (0, 0) | 150 (141, 9, 0) | 0 |
| `func_800C427C` | `SoundSources::update` | 1 | 500 (178, 39) | 150 (108, 42, 72) | 0 |
| `func_800C429C` | `SoundSources::allocate_with_sound` | 1 | 504 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C42E0` | `is_sustained_sound` | 1 | 502 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C4308` | `SoundSources::set_reverb_settings` | 1 | 528 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C431C` | `SoundSources::set_distance_falloff` | 1 | 524 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C4350` | `SoundSources::run_script` | 4 | 2000 (32, 124) | 600 (517, 83, 9) | 0 |
| `func_800C4AF0` | `SoundSources::play_script` | 2 | 1000 (0, 250) | 300 (227, 73, 0) | 0 |
| `func_800C4B64` | `SoundSources::set_default_pitch` | 1 | 502 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C4B70` | `SoundSources::set_default_volume` | 1 | 505 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800C4B7C` | `SoundSources::set_default_sound` | 1 | 504 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800DC380` | `init_sound_player` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800DC3D4` | `start_sound` | 1 | 12500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800DC42C` | `set_sound_pitch` | 2 | 1006 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800DC454` | `set_sound_volume` | 2 | 1005 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800DC48C` | `set_sound_fx_mix` | 2 | 1006 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800DC4B0` | `set_sound_pan` | 2 | 1006 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_800DC4D4` | `stop_sound_if_alive` | 4 | 2000 (0, 0) | 600 (600, 0, 0) | 0 |
| `func_800DC508` | `sound_phase` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800DC528` | `first_instrument_wave_count` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_800DC548` | `wave_is_sustained` | 1 | 504 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_80105230` | `play_footsteps` | 8 | 4000 (3, 7) | 1200 (1194, 6, 2) | 0 |
| `func_801053D4` | `floor_material` | 2 | 1000 (0, 0) | 300 (300, 0, 0) | 0 |
| `func_8010D790` | `ChannelPool::reset` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_8010D7EC` | `ChannelPool::free_finished` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_8010D89C` | `ChannelPool::free_all` | 1 | 500 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_8010D930` | `ChannelPool::play` | 8 | 4000 (362, 498) | 1200 (695, 505, 66) | 0 |
| `func_8010DA30` | `ChannelPool::free_channel` | 1 | 504 (0, 0) | 150 (150, 0, 0) | 0 |
| `func_8010DA70` | `ChannelPool::oldest_channel` | 1 | 505 (0, 0) | 150 (150, 0, 0) | 0 |
| `gcaudiolist_entrypoint_0` | `SoundList::play` | 2 | 604 (0, 2) | 300 (248, 52, 0) | 0 |
| `gcaudiolist_entrypoint_1` | `SoundList::play_with_volume` | 2 | 620 (0, 4) | 300 (255, 45, 0) | 0 |
| total | | 170 | 104945 (970, 1308) | 25200 (23740, 1460, 309) | 0 |


## What the oracle sees, and what it cannot

- **State.** The block of 60 sources and the block of 16 voice handles are state
  words at their own addresses; the six settings, the frame time (`D_8012C760`) and
  the secondary seed (`D_8012C7F4`), the three blocks of the wave cache and the
  frame counter are state words too, set in every case and compared after it. A
  source is compared by the bytes of its 0x80, so a store the port forgets or makes
  twice shows. The ported maths, the time step, the secondary random stream and the
  wave cache run for real (`allow`).
- **Pointers.** A slot an original takes by pointer is passed by address (special
  values: slots 0, 1, 2, 3, 30, 59); a position is an object of the case, and the
  adapter registers the address of each Rust value that stands for memory of the
  case, so that a reference the port passes to a stub is logged as the original's
  pointer (a source's position, its zone words, an input position; any other
  reference is `STACK`). The voice table's `owner` argument of `func_80020790` is an
  out-parameter that points into the voice block; the stub stores a pointer to an
  object of the case (or NULL), as I17 describes.
- **Stubs.** The sound player (4 functions plus the player's creation), the music
  (4), the OS (`osSetThreadPri`), the camera, players, map and zones (16), the one
  registered stop callback, and for the footsteps six more. A stub returns the same
  value in every call of a case; branches that need a particular value have an entry
  of their own (same `original`).
- **Worlds** (`tests/audio_sfx.rs`, `sfx_worlds_match_the_original`): the generator's
  voice handles never point to a sound, so the test builds cases from random
  bytes with sources that go together: playing sources with voices that follow
  sounds of the sound player, pitch modes of every kind with times in each part of
  their curves, pools that are full, empty or in between, and sound scripts
  (programs of every opcode with operands in the game's ranges, with and without a
  sound first). The stub values and objects are drawn as the harness draws them.
- **Undefined cases.** The port panics with a known message, and the case is counted
  and not compared, where the original (a) waits for the audio thread
  (`VOICE_WAIT`, `SOURCE_WAIT`), (b) reads an uninitialised stack word
  (`UNREAD_ANGLE`), (c) looks a sound up outside the wave cache's tables (a new
  source has the sound -1 until the caller sets one), (d) reads a script without its
  end word, or (e) calls a stop callback that is not the one function the game
  registers. A consequence: a mutation that turns a defined case into one of these
  panics is not seen by the oracle; the mutation check lists the ones I found.
- **B-10.** Entries that rotate by the camera's angle (`b10` in their entry) and
  `func_800C3584` switch the harness' special values just above the smallest normal
  float off; the reasons are in the entries and in DEVIATIONS section 5.
- **Assumptions [A].** The wave cache never reads the ROM (every lookup hits slots 47
  to 49; the miss path is verified in `bt_assets::sound`); the port is given a ROM
  that panics. The generated cases leave the voice handles' sounds NULL and the
  worlds fill them; the sound player's own behaviour (it clears an owner when a
  sound ends) is the sound player's port. Bytes 0x1E to 0x27 of a source are not
  touched by any function and are compared as bytes. The `osSetThreadPri` pair is a
  call of the environment in the port (see decisions).

## Findings: bt_audio::sfx (from core2/1E9A960.c, 1EB5C70.c, 1EDDC40.c, 1EE7080.c, overlays/gc/audiolist.c)

- **[G, unknown]** `func_800C1AA4`: the pan angle `angles[0]` is uninitialised for a
  source that is always behind the listener (opcode 31) and for an offset with no
  horizontal part after the rotation; the original sends a pan computed from stack
  contents. The port panics (`UNREAD_ANGLE`). DEVIATIONS section 1.
- **[G, reachable in principle]** `func_800C15BC`, `func_800C2AB8`, `func_800C2900`
  and their callers wait for the audio thread; the port has none and panics
  (`VOICE_WAIT`, `SOURCE_WAIT`; the loop of `func_800C2900` gives up after 64
  rounds). Needs the decision on the audio thread model (Q1).
- **[G, latent]** unchecked source numbers and voice handles (`func_800C1414`,
  `func_800C1430`, `func_800C1448`, `func_800C1568`), unchecked wave lookups by sound
  number, unchecked channel counts, scripts without their end word. The port
  panics.
- **[D]** `func_800DC4B0` posts the pan (event 0x4); its comment says pitch.
  `func_800DC508` and `func_800DC548` are declared without parameters and pass on
  their callers' registers; `func_8010FFB0` takes one declared parameter and three
  arguments (the second is its output vector); `func_800F5EF8`, `func_800F5D18`
  (declared `void`) and `func_800A5490` (no `return`) have results the callers use;
  `func_800F1EA4` is declared `void (f32 *, f32 *)` in this TU but returns `s32` and
  writes only one float; `func_801053D4` passes on the actor in `$a0`;
  `func_8010DA30` calls `func_800C2FDC` with three arguments; the word at +0x6C is an
  `s32` in one view of the source and an `f32` in another (no conversion in the
  build); `local_type_800C2B80` is listed as an alias of `Actor`. DECOMP_NOTES.
- **[Q1]** Audio thread model: may the sources wait, or does the port free a voice
  handle another way?
- **[Q2]** Does any script use opcode 31 (always behind the listener)? If so
  `func_800C1AA4` must be decided, not left to a panic.
- **[Q3]** The initial values of `D_8011A870`, `D_8011A874` and `D_8011A878` (0.0, 1.0,
  1.0) are initialised data and so ROM content (`InitialSettings`); they follow
  from IEEE 754 and I propose them under R-1.10a (not added to
  `ROM_CONTENT_EXCEPTIONS.md`: a shared file). The tables `D_80124730`, `D_80124420`,
  `D_8012442C` and the overlay's scripts are ROM content and stay so (arguments of
  `ChannelPool::new`, `FootstepData`, `SoundList::new`).
- **[Q4]** `local_type_800C2B80` must move from the aliases of `Actor` to
  `SoundSource` at integration (`types.toml` fragment).
- **[A]** see above.
- **[E]** `osSetThreadPri(0, 0x33/0x14)` around the voice start stays as two calls
  of `Environment::set_audio_thread_priority` (the call is compared as a stub, and
  modelling it would replay `func_800C16F8` and `func_800C1D80` in the adapter);
  `func_800C1568`, `func_800C1448`, ... take the handle as `VoiceHandle` and
  index with the bounds check; `func_800C1950` takes the pitch as an `f32` and posts
  its bits; the float-to-int conversions use `truncate_to_i32` and a store into an
  `s16` keeps the low 16 bits (`low_16`).

## Mutation check

One change at a time, made by a script over the six port files (`scripts` of the
worker, not part of the repository), on a copy of both repositories: every
comparison (`<` `<=` `>` `>=` `==` `!=`, `&&` `||`), every `+=` and `-=`, the first
numeric constant of a line (plus or minus one), and the deletion of a statement,
two candidates per function. Each mutant ran the entries of the changed function
and of a broad set of entries (the update, the voice start and stop, the play
functions, the script, the defaults), generated cases and 60 worlds each, and stops at
the first mismatch.

- 254 mutants: **219 caught**, 6 did not compile, **29 survived** the first round.
- Of the 29, 17 were run against the wrong entries (the tool maps a helper to the
  entries of its alias, and trait methods without one took the next function's):
  7 changes in `listener_position`, 6 in `floor_material`, `update_pitch`'s third
  branch, `run_script`'s allocation failure. Run again against the right entries,
  with a better world (pitch modes with times in every part of their curves, full
  and empty pools; camera positions of 0 as special values), they were **caught**
  (11 of those 17 runs; the 6 of `floor_material` are one mutant).
- Two mutants of `stop_all_and_wait` and one of `free_finished_sources` turned a
  defined case into a panic with a known message, which the oracle counts as
  undefined and does not compare. The test now requires that these three entries
  have no undefined generated case (`NO_UNDEFINED`); the three are **caught**.
- `next_word` (`at -= 1`) has the same effect and is caught by the unit test of the
  script reader.
- **Survivors that are equivalent:** `used >= 16` against `used > 16` in
  `VoiceTable::allocate` (`used` never exceeds 16); `duck_factor >= 1.0` (assigns
  1.0 either way); `pending += 2` (only a test against 0); `distance_squared <=
  inner` in `distance_volume` and `far_distance < distance` in
  `set_volume_by_distance` (at equality the other branch computes the same value:
  the blend is continuous); `& 0xff01` in the immediate (the shift drops the bit);
  the default values of `SoundSource::default` and `SoundSources::new` (four
  mutants: the adapter overwrites every field, the unit tests do not read them).
- **Gaps, closed:** the worlds (voices that follow sounds, coherent sources, pitch
  modes, full pools), the script programs, the camera position special value and
  `NO_UNDEFINED`. **Gap that stays:** a mutation that makes a case undefined
  elsewhere (the other panics listed above) is not seen by the oracle.


## For the reviewer

- The `Environment` trait is one trait with 22 methods plus two supertraits; whether
  the sound player and the music should stay supertraits or be passed separately.
- `ListenerMode` is a unit struct with three constants (the original has three
  values and ignores others); an enum would reject what the original ignores.
- `SoundSource` keeps `u8` flags (`positional`, `behind_listener`, ...) because the
  original stores arbitrary bytes there and the oracle compares bytes.
- The thread-priority hook (above), the panics for the busy waits (Q1) and the
  panic for the uninitialised angle (Q2).
- `InitialSettings` as ROM content (Q3).
