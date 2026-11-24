## Findings: bt_game_core::actors::player (wave 4c, step K0-D: the shared declarations)

K0-D ports no original function. It declares what the 4c core (the six groups of `actors::player`, then 4d's
states) needs, so that the porters that follow add code to existing files and never edit a module's root file.
The new code is declarations; what has a body (the views, conversions, constants, `Default`s) has unit tests.

Verification: no new oracle test. The committed oracle tests run unchanged in behaviour, except where a typed
signature narrows a domain (listed below, "Glitch candidates and narrowed domains"). `cargo doc` with warnings as
errors, `clippy -D warnings` (crate and runner), `cargo fmt --check` and `lint_port.py` are clean;
`check_mapping.py coverage` is clean; `check_mapping.py tree` reports nine module files (below).

### Stages

All six are complete: 1 types (§4: T1 to T36, T40, T41, the §4.3 placeholders), 2 `Player<W>`, `Players<W>`,
`PlayersState` and the blocks (with 4d's blocks and memories), 3 `LifecycleStep` and the hooks, 4 the module
skeleton, 5 the 13 service traits (436 methods, all required) and the split of `PlayerWorld`, 6 the state table's
types and the flag-word views of §7. A follow-up porter can take over after any stage: each compiles on its own.

### Declarations by file

The files are `crates/bt-game-core/src/…`; the plan ids are the types' (T), structs' (S) and functions' (F)
of INTERFACE §3 and §4 and of the group plans' §4 as compiled in `workers/p4c/gN`. Beside the files below the
unit touches `actors/framework/world.rs` (`PlayerWorld` is replaced by re-exports), the 13 callee roots
(`subsystems/camera/…`, `world/transit.rs`, …: only where a trait moved or a method came in, §5.2.3) and the
test worlds (below).

| File | Declarations |
|---|---|
| `actors/player.rs` | `abilities`, `api`, `appearance`, `collision`, `effects`, `input`, `lifecycle`, `movement`, `party`, `state_machine`, `states`, `vitals`, `PlayerSlot`, `TransformationId`, `TransformationMask`, `PlayerStateId`, `StateClass`, `StateTraits`, `StateScript`, `StateHook`, `StateRow`, `InterruptId`, `InterruptReply`, `InterruptArgs` …(+27) |
| `actors/player/abilities.rs` | `ammo`, `carry`, `deathmatch_ammo`, `egg_selection`, `eggs`, `first_person`, `flamethrower`, `shoes`, `talon_torpedo`, `taxi_pack`, `TaxiFlight`, `AttackState`, `AbilitiesWorld` |
| `actors/player/abilities/carry.rs` | `Carry` |
| `actors/player/abilities/deathmatch_ammo.rs` | `DeathmatchAmmo`, `DeathmatchLocks` |
| `actors/player/abilities/egg_selection.rs` | `EggSelection`, `EggLists`, `EggHudPhase`, `EggMode`, `EggOptions`, `EggShotRow` |
| `actors/player/abilities/eggs.rs` | `aim`, `clockwork`, `common`, `cursor`, `explosion`, `firing`, `motion`, `plain`, `proximity`, `spawn`, `types` |
| `actors/player/abilities/eggs/aim.rs` | `EggAim` |
| `actors/player/abilities/eggs/cursor.rs` | `EggCursor`, `EggCursorMode` |
| `actors/player/abilities/eggs/firing.rs` | `EggFire`, `EggFireState` |
| `actors/player/abilities/eggs/spawn.rs` | `EggSpawn` |
| `actors/player/abilities/eggs/types.rs` | `EggTypes`, `EggTypeRow` |
| `actors/player/abilities/first_person.rs` | `FirstPerson`, `FirstPersonOptions`, `FirstPersonView` |
| `actors/player/abilities/flamethrower.rs` | `Flamethrower`, `FlameBeam`, `FlameMode`, `FlameRaySource` |
| `actors/player/abilities/shoes.rs` | `Shoes` |
| `actors/player/abilities/talon_torpedo.rs` | `TalonTorpedo` |
| `actors/player/abilities/taxi_pack.rs` | `TaxiPack`, `TaxiSlot`, `PassengerRef`, `TaxiEvents`, `TaxiPose`, `TaxiState` |
| `actors/player/api.rs` | `actions`, `main_player`, `queries`, `state`, `PlayerWorld` |
| `actors/player/appearance.rs` | `animation`, `backpack`, `bone_overrides`, `face`, `invisibility`, `model`, `model_draw`, `squash`, `wobble`, `AppearanceData`, `AppearanceWorld` |
| `actors/player/appearance/animation.rs` | `PlayerAnimation`, `PoseHook`, `AnimControllerRef` |
| `actors/player/appearance/backpack.rs` | `Backpack`, `BackpackPose`, `BackpackPoseMode`, `BackpackState` |
| `actors/player/appearance/bone_overrides.rs` | `BoneOverrides`, `BoneOverrideDefaults` |
| `actors/player/appearance/face.rs` | `FaceSequence`, `EyeBlink`, `Appearance`, `BlinkSequence`, `EyelidChannel`, `EyelidState`, `BlinkTables`, `BlinkEntry` |
| `actors/player/appearance/invisibility.rs` | `Invisibility`, `InvisiblePart`, `FadeState` |
| `actors/player/appearance/model.rs` | `PlayerModel`, `BoneMatricesId`, `DetailModel`, `ModelFacing`, `SecondaryModel`, `ShadowLink`, `DrawMode`, `ModelTables`, `DetailModelRow`, `DetailMapRow`, `FormModel`, `FormModelPair`, `PartPoint` |
| `actors/player/appearance/squash.rs` | `Squash`, `SquashState`, `SquashSounds` |
| `actors/player/appearance/wobble.rs` | `Wobble`, `WobbleMode`, `WobbleRamp` |
| `actors/player/collision.rs` | `hit_spheres`, `hit_spline`, `knockback`, `ledge_grab`, `marker`, `queries`, `PlayerCollision`, `CollisionMode`, `Medium`, `PlayerCollisionWorld` |
| `actors/player/collision/hit_spheres.rs` | `HitSphere`, `HitSpheres`, `SphereAnchor` |
| `actors/player/collision/knockback.rs` | `reaction`, `spin_out`, `Knockback`, `KnockbackPhase` |
| `actors/player/collision/knockback/reaction.rs` | `HitReaction`, `HitReactionRef` |
| `actors/player/collision/knockback/spin_out.rs` | `SpinOut` |
| `actors/player/collision/ledge_grab.rs` | `LedgeGrab`, `LedgeProbe` |
| `actors/player/collision/marker.rs` | `PlayerMarker` |
| `actors/player/effects.rs` | `breath`, `cough`, `dust`, `feather_use`, `footsteps`, `freeze`, `impact_shake`, `shadow`, `sounds`, `timer_alarm`, `EffectsData`, `PlayerEffectsWorld` |
| `actors/player/effects/breath.rs` | `BreathBubbles`, `BubbleMode` |
| `actors/player/effects/cough.rs` | `Cough`, `CoughState` |
| `actors/player/effects/dust.rs` | `Dust`, `DustMode` |
| `actors/player/effects/footsteps.rs` | `Footsteps`, `StepSounds`, `StepHook`, `StepSurface` |
| `actors/player/effects/impact_shake.rs` | `ShakeTables` |
| `actors/player/effects/shadow.rs` | `ShadowTables` |
| `actors/player/effects/sounds.rs` | `PlayerSounds`, `SoundTables` |
| `actors/player/effects/timer_alarm.rs` | `TimerAlarm` |
| `actors/player/input.rs` | `buttons`, `conditions`, `intents`, `rumble`, `stick`, `PlayerInputWorld`, `Intent`, `MoveCheck`, `RumbleRequest` |
| `actors/player/input/buttons.rs` | `Buttons`, `ButtonLock` |
| `actors/player/input/intents.rs` | `ActionInput` |
| `actors/player/input/stick.rs` | `Stick`, `StickZones`, `StickZone` |
| `actors/player/lifecycle.rs` | `attach`, `common`, `flags`, `handover`, `queries`, `spawn`, `switches`, `DeferredCall`, `Lifecycle`, `LifecycleStep`, `LifecycleWorld` |
| `actors/player/lifecycle/attach.rs` | `AttachHook`, `PlayerAttach` |
| `actors/player/lifecycle/common.rs` | `CommonState`, `Footing` |
| `actors/player/lifecycle/flags.rs` | `PlayerFlags` |
| `actors/player/lifecycle/handover.rs` | `PlayerHandover`, `Arrival` |
| `actors/player/lifecycle/spawn.rs` | `SpawnState` |
| `actors/player/lifecycle/switches.rs` | `ComponentSwitches` |
| `actors/player/movement.rs` | `climb_target`, `flight`, `flight_boost`, `ground_tracker`, `modes`, `physics`, `pitch`, `position`, `roll`, `root_motion`, `swim`, `traction`, `turning`, `water`, `yaw`, `GroundTrackerRef`, `MovementWorld` |
| `actors/player/movement/climb_target.rs` | `ClimbTarget`, `ClimbKind` |
| `actors/player/movement/flight.rs` | `Flight`, `SfxHandle` |
| `actors/player/movement/flight_boost.rs` | `FlightBoost` |
| `actors/player/movement/ground_tracker.rs` | `GroundTracker`, `GroundTrackerMode` |
| `actors/player/movement/modes.rs` | `goto`, `hover`, `ledge`, `spline`, `thrust` |
| `actors/player/movement/physics.rs` | `Physics`, `GotoMove`, `HoverMove`, `SplineMove`, `ThrustMove`, `GotoEasing`, `GotoPhase`, `GotoStepHook`, `SplinePhase` |
| `actors/player/movement/pitch.rs` | `Pitch` |
| `actors/player/movement/position.rs` | `Position` |
| `actors/player/movement/roll.rs` | `Roll` |
| `actors/player/movement/root_motion.rs` | `RootMotion` |
| `actors/player/movement/swim.rs` | `Swim` |
| `actors/player/movement/traction.rs` | `TractionOverride` |
| `actors/player/movement/turning.rs` | `TurnControl` |
| `actors/player/movement/water.rs` | `WaterState` |
| `actors/player/movement/yaw.rs` | `Yaw` |
| `actors/player/party.rs` | `draw`, `duo`, `parked`, `roster`, `swap`, `PartyWorld`, `Party`, `PartyByte`, `SwapState` |
| `actors/player/party/duo.rs` | `Duo`, `SplitOff` |
| `actors/player/party/parked.rs` | `ParkedMember`, `RestForm` |
| `actors/player/state_machine.rs` | `answers`, `control_locks`, `control_mask`, `death_trigger`, `drone`, `form_data`, `helpers`, `interrupt`, `requests`, `state_memory`, `state_timers`, `timers`, `StateMachine`, `StateScratch`, `StateTableWorld`, `StateMachineWorld`, `DroneRequest`, `HitSource`, `WalkPace` |
| `actors/player/state_machine/answers.rs` | `drone`, `hits`, `items`, `movement`, `pair`, `view` |
| `actors/player/state_machine/control_locks.rs` | `ControlLocks`, `ControlLockRequest` |
| `actors/player/state_machine/control_mask.rs` | `ControlMaskStack` |
| `actors/player/state_machine/death_trigger.rs` | `DeathTrigger`, `DeathTriggerState` |
| `actors/player/state_machine/drone.rs` | `Drone`, `ArrivalHook` |
| `actors/player/state_machine/form_data.rs` | `FormData`, `AnimationPair`, `FallDieProfile`, `FormProfile`, `HurtStates`, `JumpProfile`, `StateAnimation`, `StepSound`, `StepSoundList` |
| `actors/player/state_machine/helpers.rs` | `StateHelpers` |
| `actors/player/state_machine/interrupt.rs` | `Interrupt` |
| `actors/player/state_machine/state_timers.rs` | `StateTimers`, `StateTimer` |
| `actors/player/state_machine/timers.rs` | `StepTimers` |
| `actors/player/states.rs` | `memory`, `PlayerStatesWorld` |
| `actors/player/states/memory.rs` | `StateMemory`, `FlightMemory`, `VanishMemory`, `FirstPersonMemory`, `VanMemory`, `DroneMemory`, `VanishPhase` |
| `actors/player/vitals.rs` | `air`, `extra_health`, `fall_damage`, `health`, `invulnerability`, `VitalsWorld` |
| `actors/player/vitals/air.rs` | `AirMeter`, `WaterType` |
| `actors/player/vitals/fall_damage.rs` | `FallDamage`, `FallMode` |
| `actors/player/vitals/health.rs` | `HealthEntry`, `HealthTable`, `SlotHealth` |
| `actors/player/vitals/invulnerability.rs` | `Invulnerability` |
| `actors/player/abilities/ammo.rs`, `actors/player/abilities/eggs/clockwork.rs`, `actors/player/abilities/eggs/common.rs`, `actors/player/abilities/eggs/explosion.rs`, `actors/player/abilities/eggs/motion.rs`, `actors/player/abilities/eggs/plain.rs`, `actors/player/abilities/eggs/proximity.rs`, `actors/player/api/actions.rs`, `actors/player/api/main_player.rs`, `actors/player/api/queries.rs`, `actors/player/api/state.rs`, `actors/player/appearance/model_draw.rs`, `actors/player/collision/hit_spline.rs`, `actors/player/collision/queries.rs`, `actors/player/effects/feather_use.rs`, `actors/player/effects/freeze.rs`, `actors/player/input/conditions.rs`, `actors/player/input/rumble.rs`, `actors/player/lifecycle/queries.rs`, `actors/player/movement/modes/goto.rs`, `actors/player/movement/modes/hover.rs`, `actors/player/movement/modes/ledge.rs`, `actors/player/movement/modes/spline.rs`, `actors/player/movement/modes/thrust.rs`, `actors/player/party/draw.rs`, `actors/player/party/roster.rs`, `actors/player/party/swap.rs`, `actors/player/state_machine/answers/drone.rs`, `actors/player/state_machine/answers/hits.rs`, `actors/player/state_machine/answers/items.rs`, `actors/player/state_machine/answers/movement.rs`, `actors/player/state_machine/answers/pair.rs`, `actors/player/state_machine/answers/view.rs`, `actors/player/state_machine/requests.rs`, `actors/player/state_machine/state_memory.rs`, `actors/player/vitals/extra_health.rs` | module doc only (the plan's file cut, §6 of the groups' plans) |

### The 18 rows of §5.2.3

| # | State | What K0-D did |
|---|---|---|
| 1 | applied | `PlayerWorld` is `player::api`'s; `actors/framework/world.rs` re-exports the 13 traits, so every `use …::world::PlayerWorld` of the committed code still resolves |
| 2 | applied | `PartyWorld::{main_player, slot_count, slot_in_use, party_mode() -> PartyMode, member_is_parked(TransformationId)}` |
| 3 | applied | `StateMachineWorld::{send_interrupt(player, InterruptId) -> InterruptReply, force_state(player, way)}` |
| 4 | applied | `MovementWorld::player_own_position` (and `player_own_yaw`) |
| 5 | applied | `PlayerWorld::transformation_of(player) -> TransformationId` |
| 6 | applied | `AbilitiesWorld::{is_egg(MarkerId), egg_owner, init_taxi_pack, free_taxi_pack}` |
| 7 | applied | `main_player_transformation`, `has_transformation_in(slot, TransformationMask)`, `main_player_movement_class`, `main_player_anchor(AnchorId)`, `attack_on(player, Option<MarkerId>) -> AttackKind`, `can_talk` with the mask (PL-19) |
| 8 | applied | `set_control_lock(player, ControlLock)`, `set_control_lock_at(player, ControlLock, Option<&Vec3>)` |
| 9 | applied | `can_talk_on_button -> bool`, `cancel_talk -> bool`, `take_talk_button` |
| 10 | applied | `PlayerWorld::main_player_anchor(AnchorId) -> Vec3` |
| 11 | applied | `camera_of(player) -> Option<CameraRef>` |
| 12 | stays | `hit_sphere_count` unchanged (contract "3" is the doc) |
| 13 | stays | `held_item_ready` stays on `PlayerWorld`; `StateMachineWorld` has `held_item_ready_of(player)` (the plan's own second method, renamed because both traits are bounds of one function) |
| 14 | not K0-D's | `Marker::player()` is 4b's and on main |
| 15 | already on main | `PlayerSlot` and `PlayerSlot::index()` (added here, stage 1) |
| 16 | applied | the R-up methods of 4b's up-calls are in the callee traits (the union of the six groups' R-up lists, 436 methods) |
| 17 | applied | `MovementWorld::update_ground_tracker(GroundTrackerRef)` (renamed from the committed `update_tracker`); the value type `GroundTracker` is declared in `player::movement::ground_tracker` |
| 18 | partly on main | `ProgressWorld::ability_learned` and `CameraWorld::first_person_state` were on main; `TransitWorld::restart_as(TransformationId)` is added here |

### The 13 service traits

`StateTableWorld` 1, `PartyWorld` 74, `PlayerWorld` 197, `PlayerInputWorld` 14, `VitalsWorld` 22,
`LifecycleWorld` 22, `StateMachineWorld` 39, `MovementWorld` 16, `PlayerCollisionWorld` 9, `AppearanceWorld` 12,
`PlayerEffectsWorld` 8, `AbilitiesWorld` 20, `PlayerStatesWorld` 2: 436 methods, each required (no default body).
The brief's count (233/234) is the interface planner's scratch; the groups' R-up additions and the committed
`PlayerWorld` (about 125 methods of stages F, 4a and 4b) are the rest. Duplicates were folded: the six
`LifecycleWorld` methods, `AbilitiesWorld::attack_on` and `VitalsWorld::change_health` that `PlayerWorld` has
already (eight dropped); `StateMachineWorld::held_item_ready` became `held_item_ready_of`.

### Where each D-4b-5 method went

The methods 4b's K0-D left on `PlayerWorld` as stand-ins moved to their owners: movement's (`turn_mode`,
`physics_mode`, `velocity_of`, `next_position_of`, `rotation_of`, `floor_*`, the tracker, `set_vertical_velocity`,
`set_physics_scale`) to `MovementWorld`/`PartyWorld` as the plan's mapping says; health and air to `VitalsWorld`;
the interrupts to `StateMachineWorld`; the lock and target to `PartyWorld`; the egg methods to `AbilitiesWorld`;
the rest stays on `PlayerWorld` (the `api`'s own).

### PL-19 and PL-20

PL-19: the 15 plain-word methods are typed (`MovementClass`, `MediumClass`, `StepTimerId`, `PlayerPhysicsMode`,
`TurnMode`, `PlayerStateId`, `ControlLock`, `InterruptId`, `AnchorId`, `AttackKind`, `TransformationId`,
`TransformationMask`, …); the three `wants_*` are `wants(player, Intent)` (the bodies of `left`/`right`/`exit` of
the camera's adapter are one `match` over the intent). PL-20: the two `is_controlled` are one
(`PartyWorld::is_controlled`); the qualified call in `world/spatial/world_bounds.rs` is a plain call.

### Owner names over stand-ins

`TransformationId`, `TransformationMask`, `PlayerSlot`, `AnchorId`, `MovementClass`, `MediumClass`,
`AttackKind`, `InterruptId`, `InterruptReply`, `StepTimerId`, `PlayerStateId`, `PlayerPhysicsMode`, `TurnMode`,
`ControlLock`, `StateTraits` carry the owner group's name (§7), not `g1/decl.rs`'s stand-ins. The stand-ins
were not declared. `ArrivalHook` (drone) and `AnimControllerRef` (appearance) were pulled from the group crates.

### Changes to committed code

Call sites of typed methods (the production code of 4a, 4b, stage F's kits, with the oracle's adapter calls kept in
the original's order): `expression.rs`, `kit/{multi,talk,util}.rs`, `player_sense.rs`, `clip_planes.rs`,
`components.rs`, `dynamic.rs`, `mover.rs`, `push_out.rs`, `cutscene.rs`, `dialog.rs`, `physics/push_out.rs`,
`ui.rs`, `world_bounds.rs`, `transit.rs`, `region_tracker.rs`, `player_control.rs`, `views.rs`, `timers.rs`.
Test worlds: 38 world impls of the crate (`impl PlayerWorld for X` became one impl per trait; the stub macros
are generated per trait: `k0d_<trait>_stubs`, `k0d_<trait>_committed_stubs`, every method with one unreached
stub) and 35 files of the runner's `port_tests` (the same split, `framework_stubs.rs` has the macros).
Oracle: before, every committed test 0 mismatches (the brief's baseline). After the typing, six tests mismatched
and are back at 0 by the narrowings below (the spec edits are in `verification/specs`, the test edits in
`port_tests/tests`): see the next section.

### Glitch candidates and narrowed domains

No bug of the original was found. A typed id is narrower than the original's word; the oracle draws the word:

- `TransformationId(u8)` against `func_8008FD48`/`func_8009E958`/`func_800F89BC` (an `int` the original stores or
  passes whole): their stubs return 0 or 1 (`random_bool`) in `manager`, `ui`, `ui_update`,
  `spawn_respawn_lifecycle(_end)`, `cutscene_players`; in `player_sense` the test masks the word to a byte.
- `set_health_transformation`'s argument (`ui.toml`): the specials above a byte and below 0 (0x100, 0x111, -1) are
  gone; the member of `return_to_parked_member` loses -1, 0x7FFFFFFF and the minimum.
- `can_talk_on_button` returns a `bool` (the original returns 0 or 1, O13): the dialog test draws 0 or 1 for its
  stub (the random stream is kept, so the other cases are the old ones).
- `lock_players_with`'s third word is a raw pointer in C; the port takes `Option<&Vec3>`. The runner's adapter
  keeps the word in a side channel (`NavWorld::lock_target_word`) so the logged callee argument is the same.
- `_sueggmisc_entrypoint_0`: the spec still declares no argument; the adapter ignores the marker.
- The camera's adapter dispatches `wants(player, Intent)` to the three input stubs by intent.

### Deviations from the plan

- 436 methods instead of 233/234 (R-up).
- `model_to_world` keeps 4b's [D] signature (`&Vec3`, returns `Vec3`).
- `ControlLock::LISTENING` stands for the old literal 2 of `kit/multi.rs`.
- `SessionWorld::player_count` and `PartyWorld::player_count` have one name; callers that bound both use UFCS.
- `roll_record` (a `thread_local` in the runner's `framework_stubs.rs`) keeps the original call sequence of
  `player_rolls` (the record is asked once, then `func_8009D2E4` and `func_8009BAF4`).
- `ControlMask` has named bits (`DRAWN` 0x01 … `R_TAPS` 0x40, `ALL` 0x7F) and `has`; `StateTraits` has the named
  bits of §7 that a group decides (0x1 to 0x800, 0x4000); the bits that §7 leaves to the asking caller (0x1000,
  0x2000, 0x8000, 0x20000, 0x100000 to 0x400000) are not named here.
- The mapping tree check names nine module files the plan's module list adds but the mapping does not yet map
  (`abilities::eggs::{firing, plain}`, `state_machine::answers::{drone, hits, items, movement, pair, view}`,
  `states::memory`); the mapping change is the coordinator's integration step.
- `PlayerFlagId`, `PlayerStateTimerId`, `StateScript` are declared in `actors/player.rs` (§4), where the
  catalogue (`mapping/types.toml`) names `…::lifecycle` and `…::state_machine`; see `integration/types.toml`.

### Deferred entries closed

None (no entry of `mapping/deferred.toml` waits for these declarations).

### C lookups

None. The plan, the committed code and the oracle's specifications settled every question.

### Gate and oracle runs

- `gate_full.sh 2 --no-stamp`: run 1 red (six oracle tests and `cargo fmt --check` after the typing: `player_sense`,
  `spawn_respawn_lifecycle`, `manager`, `ui`, `talk_control_dialog`, `cutscene`, `camera_player_control`), run 2 after
  the narrowings and the adapter fixes: 469 of 469 jobs passed, fmt, clippy (crate and runner), `lint_port`, `cargo doc`,
  `check_mapping coverage` green; the only red line is `check_mapping.py tree` (the nine module files above, the
  coordinator's mapping change). A last run follows the final edit (its result is the coordinator's to read; the
  source tree is the one the mutation job hashes).
- Single oracle tests run on their own while fixing: `player_sense` 4, `subsystems_ui` 2, `subsystems_cutscene` 2,
  `talk_control_dialog` 3, `spawn_respawn_lifecycle` 1, `manager` 1, `camera_player_control` 2.
- Mutation check (`mut.sh`, unit tests of `actors/player.rs` behind the cutscene oracle target): 11 mutants of the
  bodies this unit adds (`TransformationId::mask`, `TransformationMask::contains`, `PlayerStateId::is_none`,
  `StateTraits::has`, `InterruptReply::is_accepted`, `ControlMask::has` and two bits, two trait masks, the slot
  index bound). The result is in the ticket's `result.md`.
