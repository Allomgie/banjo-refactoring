# Wave 4b reconciliation (R1 sheets, commit `0ec69ec`)

Date: 2026-12-22. Pass over the 58 R1 sheets of wave 4b against the author's decisions.

Sources held against the findings:
- Planner brief rules O1 to O14 (the author's rules for the wave-4 plans); O1 (byte or `bool`) and O3 (shared storage) decided findings here.
- `wave4/QUESTIONS_W4_OPUS.md`, Parts 1 and 2, all recommendations accepted 2026-11-18 (P2-15, P2-40, P2-41, P2-42, P2-50, P2-52, P2-53, P2-55 and others).
- `ARCHITECTURE` decision log, D-27 (accepted 2026-11-14).
- `QUESTIONS_W4_W5` §E (Q-4b1-*), `APPLY_DECISIONS` #1 to #23 (author), the stage-F record's author decisions, the wave-3 decision catalogue.
- `DECISIONS_OPEN_4B`: only D-4b-2 carries the author's approval; D-4b-1 and D-4b-3 to D-4b-26 are the coordinator's and were not used to withdraw anything.

A `[fixed]` tag in the code is the planner's mark (it follows from a rule, the oracle contract or the interface plan). It is not an author decision by itself and withdrew nothing.

## Withdrawals

| Unit | File:line | Old tag | Decision (source) | File grade before / after |
|---|---|---|---|---|
| `subsystems::camera::controller` | `crates/bt-game-core/src/subsystems/camera/controller.rs:171` | minor | O1 (planner brief): `updating_now` is returned as a byte by `func_8010FFD0`; byte plus `is_updating_now` predicate is O1's form | 2.0 / 2.0 |
| `subsystems::camera::dynamic` | `crates/bt-game-core/src/subsystems/camera/dynamic.rs:288` | minor | O1 (planner brief): `set_active` stores the caller's word truncated; `first_person()` and `frozen()` return their bytes | 2.5 / 2.5 |
| `subsystems::camera::region_tracker` | `crates/bt-game-core/src/subsystems/camera/region_tracker.rs:55` | minor | O1 (planner brief): `set_always_follow` stores the caller's byte, `found_last_frame()` returns its byte, `found_last_frame` copies `found` | 2.0 / 1.5 |
| `subsystems::camera::components` | `crates/bt-game-core/src/subsystems/camera/components.rs:1321` | minor | P2-42 (QUESTIONS_W4_OPUS, Q-4b3-10, accepted 2026-11-18) with O3 (planner brief): unread bytes keep `unknown_…`, shared storage kept | 2.0 / 2.0 |
| `subsystems::collision` | `crates/bt-game-core/src/subsystems/collision/mover.rs:95` | minor | O1 (planner brief): 4c's getters hand `stuck` and `on_ground` out as bytes | 2.0 / 1.5 |
| `subsystems::camera::player_control` | `crates/bt-game-core/src/subsystems/camera/player_control.rs:309` | minor | D-27 (3) (ARCHITECTURE, accepted 2026-11-14): a core module's functions take `&mut W` | 3.0 / 3.0 |

Grades that moved:
- `region_tracker.rs` 2.0 to 1.5; module `subsystems::camera::region_tracker` 2.0 to 1.5.
- `mover.rs` 2.0 to 1.5; module `subsystems::collision` stays 2.0 (line-weighted 1.89).

Narrowed findings (kept, text narrowed, no grade change):
- `crates/bt-game-core/src/subsystems/camera/collision.rs:105` minor: `disabled` dropped (O1, stored as the caller's low byte).
- `crates/bt-game-core/src/subsystems/camera/dynamic.rs:1467` major: `Spring::unknown_10`/`unknown_44` dropped (P2-42); the three address-named functions keep the major.
- `crates/bt-game-core/src/subsystems/camera/components.rs:747` minor: `CButtonTurn::pressed`, `Pitch::slope_suppressed`, `Sway::enabled` dropped (O1); `Sway::unknown_10`/`unknown_24` stay.
- `crates/bt-game-core/src/subsystems/camera/player_control.rs:217` minor: `no_far_zoom`, `auto_turn_back` dropped (O1); `input_blocked`, `loaded_volume`, `static_volume` stay.
- `crates/bt-game-core/src/world/manager/environment_markers.rs:84` minor: `forget_armed` dropped (O1, ROM first value); `frame_hooks_enabled` stays.
- `crates/bt-game-core/src/subsystems/ui.rs:186` minor: `Hud::world_drawn` dropped (O1, ROM first value); the health bytes and `CounterSlot::hidden` stay (their `[O1]` tags give no reason).
- `crates/bt-game-core/src/world/scene/map_layers.rs:159` minor: `collision_enabled`, `visible` dropped (O1); `anim_texture_slot`, `vertex_set` stay.
- `crates/bt-game-core/src/world/scene.rs:209` minor: `set_layer_visible`, `map_has_sections`, `map_sections_enabled`, `LayerGeometry::collision_enabled` dropped (O1); out-parameters, `environment_zone_flag`, `current_draw_layer` stay.
- `crates/bt-game-core/src/world/spatial.rs:361` major: the `set_region_set_enabled` example dropped (O1); the major stays.

## Units with no change

Reconciled line only: `subsystems`, `subsystems::camera`, `subsystems::camera::clip_planes`, `subsystems::camera::facades`, `subsystems::camera::map_settings`, `subsystems::camera::nodes`, `subsystems::camera::shakes`, `subsystems::camera::underwater`, `subsystems::camera::views`, `subsystems::cheats`, `subsystems::combat`, `subsystems::cutscene`, `subsystems::dialog`, `subsystems::effects`, `subsystems::minigame`, `subsystems::paths`, `subsystems::paths::follower`, `subsystems::paths::registry`, `subsystems::physics`, `subsystems::physics::carry`, `subsystems::physics::push_out`, `subsystems::physics::separation`, `subsystems::physics::steps`, `subsystems::progress`, `subsystems::timers`, `world`, `world::manager`, `world::manager::map_change`, `world::mesh_fx`, `world::scene::culling`, `world::scene::draw_lists`, `world::scene::map_tint`, `world::scene::prop_draw`, `world::scene::sky_layers`, `world::spatial::collision_list`, `world::spatial::floor_query`, `world::spatial::grid`, `world::spatial::map_query`, `world::spatial::nearest_prop`, `world::spatial::segment_query`, `world::spatial::sphere_query`, `world::spatial::world_bounds`, `world::spatial::zones`, `world::transit`, `world::transit::warp_request`, `world::triggers`.

Narrowed only (no withdrawal, no grade change): `subsystems::camera::collision`, `world::manager::environment_markers`, `subsystems::ui`, `world::scene`, `world::scene::map_layers`, `world::spatial`.

## Decisions touching wave 4b without a finding to withdraw

- P2-15 (`path_steered` is `MarkerPacked::touches_triggers`): supports `follower.rs:1363`, which asks for the setter.
- P2-40 (slot, quadrant and pane domains kept wide): does not decide the -1 of `views.rs:105`.
- P2-41 (node kind a byte, 0 none): does not rule out a `NodeKind` newtype (`nodes.rs:113`).
- P2-50 (`LevelId` panic): supports `progress.rs:974`.
- P2-52 (dialog): consistent with the sheet; nothing withdrawn.
- P2-53 (`DebrisKind` newtype): the effects sheet already praises it.
- P2-55 (`ControllerCallback` uninhabited): the mesh-effects sheet already praises it.
- P2-37 (`Asker` enum), P2-38 (hook argument), P2-44 (pod): followed by the code; no finding.
- Q-4b1-15 (`FoundProp`): followed; the nearest-prop sheet praises it.
- O1 where one writer stores only 0 and 1 and readers only test (`world_bounds.rs:67`, `mesh_fx.rs:381`, `environment_markers.rs` `frame_hooks_enabled`, `player_control.rs` `input_blocked`, `timers.rs:155`): O1 allows `bool` there, so the findings stand.
- O1 at `manager.rs:181` and the nit at `map_query.rs:191`: both already ask for O1's predicate form; nothing to withdraw.
- `mesh_fx` asked the reconciliation to judge the O1 flags once: judged as above (bytes that readers return or that callers or data fill stay; plain 0/1 flags may be `bool`).

## Open questions for the author

1. The `[fixed]` signatures of the 4b interface plan (`-1` for "none", `&mut self` reads in `GridWorld`/`ZoneWorld`, `nearest_prop(kind: i32, radius: i32)`) are not recorded as accepted by the author. If accepted: the major at `crates/bt-game-core/src/world/spatial.rs:361` is withdrawn, the file and module go 3.0 to 2.0; the major at `crates/bt-game-core/src/world/spatial/zones.rs:605` is withdrawn, 3.0 to 2.0; the nit `steps.rs:1117` goes, no grade change.
2. The "T1 [fixed]" layout of `camera::collision` (parallel probe arrays, from the planner's group plan) is the planner's, not an author decision. If accepted: the major at `crates/bt-game-core/src/subsystems/camera/collision.rs:94` is withdrawn, file and module 3.0 to 2.0.
3. Does P2-42 (accepted for the 4b-3 camera records: unread bytes keep `unknown_…`) reach the placeholders in records declared by the K0-D steps? If yes: `crates/bt-game-core/src/world/manager.rs:213` major withdrawn, 2.5 to 2.0; `crates/bt-game-core/src/world/scene/map_layers.rs:270` major withdrawn, 2.5 to 2.0; `crates/bt-game-core/src/subsystems/paths/registry.rs:183` major withdrawn, file stays 2.5 (the R-4.11 major at `registry.rs:91` remains); the minor at `world/spatial.rs:159` goes, no grade change.
4. Coordinator decisions open for the author (DECISIONS_OPEN_4B): D-4b-17 (forwarding traits, `triggers.rs:398` minor; withdrawal would leave 2.0), D-4b-20 (path names, `nodes.rs:315` minor; 2.0 stays), D-4b-12 (dialog "none" as `current == -1`, `dialog.rs:288` minor, partial; 2.5 stays), D-4b-25 (`world_bounds.rs:124` nit; 2.0 stays).
5. The withdrawal at `player_control.rs:309` reads D-27 (3) literally (functions take `&mut W`). If the author meant to leave `&W` for pure reads, the minor returns; no grade change.
