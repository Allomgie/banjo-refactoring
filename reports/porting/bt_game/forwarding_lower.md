# W3a-3: `forwarding`, the lower crates

Plan: `docs/plans/6-W/forwarding.md` (erratum 2026-12-19). Base: main 2f2c6e7 / runner 4a00a7c. Follows W3a-1 (`reports/porting/bt_game/forwarding.md`).

## What the unit adds

- `RenderState` (20 fields), `AudioState` (3) and `AssetState` (1) in `world.rs`, built blank by `World::blank`; the `[accessor]` table of `config.toml` names each field.
- `world::host::Device` (`PlatformWorld` + `Synthesizer`): the host is a `Box<dyn Device>`; `QuietHost` implements the synthesizer quietly; `[host] traits = ["Synthesizer"]`: 18 methods forward to `self.host`.
- The lower crates' owners (`bt_render`, `bt_audio`, `bt_assets`, `bt_input`) are in `[owners] forwarded`; the generated forms and 82 override rows (all rows of the unit and of W3a-1 are in `overrides/`).
- Tool: a `Body` now carries target, callee and arguments (for drafting rows); `resolve(ignore_reject=True)`; a `fn` target is named by its public path (`Visibility.home`) or is a stand-in "private". 28 unit tests (green).

## Counts per owner

The basis is today's main with the singleton accessors configured: `bt_render` 235 methods and `bt_audio` 47. The step-1 message of W3a-1 said 146 and 68: those were the stand-in counts before the accessors were configured (a method with an accessor is no longer a stand-in); the totals differ because they count different things.

```
owner                           traits    methods        row  fn(world)         fn     method    locator      state       host   stand-in
bt_assets                            2          4          0          0          0          2          0          0          0          2
bt_audio                             5         47          9          1          0          2          0          0         18         17
bt_input                             3          7          0          0          0          1          0          0          0          6
bt_render                           41        235         23          7          1         21          0          0          0        183
TOTAL                              473       6349         82        144          3        188          0         10         18       5904
stand-ins by reason: {'why:owner': 5054, 'why:arity': 137, 'why:none': 197, 'why:no accessor': 180, 'why:many': 71, 'why:unported': 213, 'why:rejected': 52}
```

Lower crates, what is left as a stand-in and why: bt_render 183 (no accessor 65, unported 37, arity 32, none 24, rejected 17, many 8), bt_audio 17, bt_input 6, bt_assets 2.
`bt_core` has no World trait.

**Needs a locator (65 render + 4 audio methods without an accessor), by type:** View 17, AnimationController 7, BoneMatrixList 6, PlayerCollision 6, LightSet 6, SoundPlayer 4, BonePose 4, Music 4, ModelDraw 4, Position 2, Actor 2, Animation 1, ViewSlots 1, Camera 1, ControlMaskStack 1, Player 1, PlayerModel 1, ModelPoints 1. These are records (a view per pane, a bone list per instance) or handle tables; none is a singleton, so no `[accessor]` entry fits and a locator would need the handle tables of W2a/W4. Left for a later unit; no large mechanism was built.

**Arity (borrow conflicts):** most of the 32 render arity cases pass the world's own environment next to a field of it (`view`+`mirror`, `env`, `ctx`): `world.render.x.m(world)` borrows twice. They need a take-and-restore or a split environment, a design question for the owner plans; they stay stand-ins.

## Fields and the ROM

**`World::new` must fill** (built blank by `World::blank`; the source is a place in the ROM, never a value):

| Field | Built blank as | Where the real value comes from |
|---|---|---|
| `audio.sources` (`SoundSources`) | `new(&InitialSettings { zero })` | the three initial settings read from the sound data (`D_8011A870`, `D_8011A874`, `D_8011A878`) |
| `audio.sound_list` (`SoundList`) | no scripts | the sound effects' scripts of the audio asset table |
| `audio.channels` (`ChannelPool`) | channel counts all 0 | the sfx channel counts per category (`bt_audio::sfx::channel_pool`'s data of the ROM) |
| `render.screen` (`Screen`) | no pane layouts | the pane layouts (`PaneLayout` table of the split-screen data) |
| `assets.cache` (`AssetCache`) | default threshold table | the budget's six threshold rows (`budget::THRESHOLD_ROWS`) |
| `engine.rumble` | threshold 0 (W1) | `D_80041730` (W1's) |

**Not fields yet:** `Music` (starts from the ROM: `Music::start_up(rom, banks, env, synth, tables, semitones)`) and `SoundPlayer` (`SoundPlayer::new(config, synth)`). Decision (ARCHITECTURE §2, Q-6W-8): the field holds what the game owns, here the music and the player, which the game creates in its boot from the ROM; the device behind them is the host's (`Synthesizer` through `[host]`/`Device`), so neither is a device field. W2a's `World::new` (or the boot) creates both with `self.host` as the synthesizer, and adds `audio.music` and `audio.player`; the 8 methods that wait for them (`Music` 4, `SoundPlayer` 4) are stand-ins until then.

## Host decision (Q-6W-8)

`Synthesizer` is a device's trait (`bt_platform::audio_backend` implements it): entered in `[host]`, and the World's host became a `Device`. `EncryptedAssetLoader` (the gldb overlay) and `AnimatedTextures` (`core2/1EB52C0.c`) are game code behind a trait: not `[host]`: their methods stay stand-ins until their wave. The signature change (`Box<dyn PlatformWorld>` to `Box<dyn Device>`) is local to `World::host` and `World::blank` (plan T-W4 named `PlatformWorld`): the one deviation of this unit from `world.md`.

## Converting rows (for the author, Q-6W-4 (a))

Drafted by a script (`scratch/draft_rows.py`, not part of the repository) from the rejected forms whose arguments and results differ by a known conversion, then read one by one. The rule is the conversion each row applies; the C conversion `as` is what the original's `int`/`short` assignment does. 57 rows:

| Rule | Rows |
|---|---|
| u16 widens to i32 | `model_render_world::set_model_override`, `model_world::asset_in_cache`, `model_world::end_asset_use`, `model_world::hold_asset`, `model_world::texture_slot_of`, `map_model_services::hold_asset`, `map_model_services::pin_asset`, `map_model_services::texture_slot_of`, `map_sections_services::asset_in_cache`, `map_sections_services::adjust_holds_of`, `map_sections_services::end_asset_use`, `map_sections_services::is_streaming`, `map_sections_services::cancel_stream`, `map_sections_services::texture_slot_of`, `section_query_services::end_model_use` |
| bool to i32 | `model_render_world::set_frustum_test`, `model_render_world::set_distance_fade`, `leaves_environment::model_draw_result`, `rain_environment::model_draw_result`, `transition_environment::set_player_control_locked`, `transition_environment::set_world_update_enabled`, `transition_environment::set_world_draw_enabled`, `map_sections_services::set_frustum_test` |
| MapId unwraps to u16; u16 widens to i32 | `music_environment::current_map`, `fog_environment::current_map`, `mirror_environment::current_map`, `player_lighting_environment::map_number`, `transition_environment::current_map` |
| SourceId wraps u8 | `rain_environment::set_sound`, `rain_environment::set_sound_pitch_wobble`, `rain_environment::start_sound_envelope`, `rain_environment::enable_sound_volume_envelope` |
| u8 widens to i32 | `sprite_world::set_sprite_colour`, `sprite_world::set_sprite_alpha`, `particle_renderer::set_model_mode` |
| i32 to u32 as C converts (`as`) | `particle_renderer::set_sprite_mode`, `particle_renderer::set_sprite_blend`, `flare_services::set_sprite_combine_mode` |
| i32 to usize as C converts (`as`) | `gfx_world::pane_view`, `gfx_world::unbind_pane_view` |
| u8 widens to u32 | `model_render_world::set_env_colour`, `particle_renderer::set_model_color` |
| bool to u32 | `sprite_world::set_sprite_distance_fade`, `particle_renderer::set_sprite_flag` |
| i32 to u16 as C converts (`as`); GameFlag wraps u16 | `music_environment::set_progress_flag`, `music_environment::progress_flag` |
| i16 to bool: non-zero is true | `frame_environment::game_is_paused`, `frame_environment::world_is_drawn` |
| i16 widens to i32 | `sky_services::hold_asset`, `sky_services::pin_asset` |
| u32 to i32 as C converts (`as`) | `model_render_world::set_render_mode` |
| i32 to u8 as C converts (`as`); ReleasePolicy wraps u8 | `sound_world::set_source_release_policy` |
| ActorRef unwraps to usize; ActorIndex wraps usize | `footstep_environment::animation_at_frame` |
| i32 to u32 as C converts (`as`); SurfaceFlags wraps u32; SurfaceKind unwraps to i32 | `footstep_environment::surface_of_flags` |
| PlayerSlot wraps i32 | `fog_environment::player_in_use` |
| SourceId wraps u8; i32 to u8 as C converts (`as`); ReleasePolicy wraps u8 | `rain_environment::set_sound_release_policy` |
| SourceId wraps u8; ListenerMode wraps i32 | `rain_environment::set_sound_listener_mode` |

Rows with a decision id (their one-line rule is in the file): `music_environment::hold_last_asset`; `music_environment::pin_last_asset`; `music_environment::unpin_asset`; `music_environment::release_asset`; `furnace_env::enter_water`; `flare_services::sky_point`; `map_sections_services::main_player_present`; `chuffy_services::set_target_classes`; `chuffy_services::set_actor_state`; `chuffy_services::set_main_player_control_lock`; `goto_services::request_warp`; `map_exit_world::warp_from`; `map_exit_world::chuffy_cab_exit`; `map_exit_world::chuffy_wagon_exit`; `control_zone_services::main_player_present`; `control_zone_services::is_present`; `control_zone_services::start_state`; `control_zone_services::medium_of`.

Rows that only read or hand out a field or call without a conversion: `engine_world::frame_time`, `engine_world::frame_throttle_mut`, `scene_world::map_has_zones`, `level_services::player_level_entered`, `map_store_services::store_map_collectibles`, `map_store_services::restore_map_collectibles`, `control_zone_services::yaw_to_player`.

## Type catalogue

No new type except the trait `Device` (a trait is not catalogued). The existing entries `RenderState`, `AudioState`, `AssetState` (and `EngineState`) of `mapping/types.toml` still say "empty until W3a's accessor report fills it" and have no fields: the integration should update their summaries (fields: see `world.rs`); a fragment can only append, so none is written.

## Mutation, oracle

None: the unit has no function with a spec target (a generated forwarding, hand rows of three lines, state structs). The Python tool's 28 tests stay green. No oracle entry; no extra MODULES entries.

## Slips

None new.
