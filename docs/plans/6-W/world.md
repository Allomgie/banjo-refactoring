# Plan: `bt_game::world` (the concrete `World`; no translation unit, decomp `dd255b2`)

> **Answers applied (2026-12-19):** the author answered Q-6W-1 to Q-6W-14; each question of the group carries its answer line.

> **Erratum (2026-12-19, early order, Q-6W-3):** W1 is ported before W2a, W3a and W4, so its cut is narrower than §5 and §6 say. **W1:** `World` without the fields `tables` and `kinds`; `QuietHost`; `World::blank` (F-W2); the state impls (F-W4); `ActorWorld` (F-W5) with `framework(_mut)`, its `kind_info` / `kind_of` as stand-ins naming W4; `PlatformWorld` (F-W6); `SessionDraw` (F-W7). W1's test: `World::blank(Box::new(QuietHost))` builds and the accessors reach their fields. **Later:** `World::step` (F-W3) and `bundles_hold` (F-W8) need `World` to meet the session's bundles, which it does from W3a on (`forwarding.md`'s erratum): they land with W3a. `World::new` (F-W1) and `WorldError` (T-W6, variant `Load`) need W2a and W3a: whichever of the two is integrated second adds them, with the field `tables` and the steps `RomData::read`, `CoreTables::load`, `load_embedded` and `main_loop::boot`. W4 adds the field `kinds`, the variant `Registry`, the step `Kinds::build` and the real `kind_info` / `kind_of`. The new files `world/host.rs`, `world/load*`, `world/forward/*` and `registry.rs` have no original TU: they are listed in `tools/check_mapping.py`'s `PORT_ONLY_TREES`.

> **Progress note (group 6-W planner, Opus).** State 2026-12-19: done.
> All inputs read (brief §3 list; 6-1's `session.md` with its group report,
> 6-1's crate; 6-0; 5-0 §3.7 to §3.9; 4b §5.1, §14; 4a g2 `registry.md`;
> POLISH_LATER; STAGE_F_RECORD §2 to §11; VERIFICATION §3 to the I19 part;
> REVIEW_CRITERIA §4, §5, §8; 5c-6 `tournament.md` §4, §5). 6-1's other five
> unit plans were not read beyond what `session.md` and 6-1's crate give
> (6-W forwards to them by the names 6-1's crate compiles). Surveys and a
> generator prototype run against the live port (scripts in
> `workers/p6/g6_W/scripts/`, outputs beside them). Plans written: this
> file (W1), `load.md` (W2), `forwarding.md` (W3), `registry.md` (W4),
> `registry_oracle.md` (W5), `lower_to_markers_oracle.md` (W6, PL-3),
> `update_loop_test.md` (W7); appendices `forwarding_inventory.md`,
> `loader_inventory.md`. Declarations compiled (`workers/p6/g6_W`, `cargo
> check` exit 0); the generated forwarding prototyped in
> `workers/p6/g6_W/proto` (checked, 594 of 1,584 forwarded methods
> rejected: the finding of Q-6W-4). Group report at the end of this file.

## 1. Summary

`World` is the one concrete world of the game (D-27, 6-0 T15): a struct
holding every state as a field (the core's, the lower crates' that the
environments reach, `Content`, `Session`, the ROM tables, the kinds and
the host), implementing every state trait by field access, every service
trait by forwarding (W3) and every lower crate's environment trait (F7).
This unit (W1) writes the struct, its constructors, the state traits, the
frame (`World::step`, 6-0 F8) and the platform side (`PlatformWorld`,
`SessionDraw`). It has no original functions.

The group's cut (§6): W1 the struct; W2 the ROM loader; W3 the forwarding
(a generator and its override table, six porter units); W4 the registry's
walk; W5 the comparison with `gemarkersDll` (with PL-26); W6 PL-3 and the
case-loaded `World`; W7 the second test of the actor update loop.

## 2. Contract (ids C…)

No original function, so no oracle row. What W1 must keep:

| Id | What | Checked by |
|---|---|---|
| C1 | Every state the port declares behind a state trait or an accessor of a service trait is exactly one field of `World`; no state is reached two ways | W3's bundle check (F-W8) and the accessor table of W3 (F-F6): every accessor resolves to one field path |
| C2 | `World::new` builds the power-on state: every state `Default` (R-zero, 5-0 K6), the ROM content filled (W2), the kinds registered (W4), then `main_loop::boot` once | W2's and W4's tests; B-5's first recorded frame (6-0 §6.2) |
| C3 | `World::step` stores the frame's inputs and runs `main_loop::run_frame` once; nothing else | 6-0 F8; B-4 |
| C4 | Every platform call goes to the host; the real-time count is the frame's input, not the host's (Q-6-15) | `host.rs` (F-W6) |
| C5 | `World::blank` is for adapters only; the game never calls it | review; its doc |

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| the core's states (4a framework, 4b S1 to S16, 4c players, 4d) | game state | fields of `World` (T-W1) |
| `EngineWorld`'s state (rng, frame time, frame counter, matrix stack, pose cache, input, rumble, actor lighting, animation settings, model points, frame pacing and throttle, timed calls) | game state | `World::engine: EngineState` (T-W2) |
| the lower crates' singletons that environment and service methods reach (`SoundSources`, `Music`, `DrawSettings`, `LightList`, `SpriteRenderer`, `AgedCache`, `TransitionPool`, …; the accessor table's list, W3 F-F6) | game state | `World::render`, `::audio`, `::assets` (T-W3) |
| `Content` (5-0 T4), `Session` (6-1 T1) | game state | fields |
| the core's ROM tables outside the states | ROM content | `World::tables: CoreTables` (W2 T-L5) |
| the descriptors and the registry | code + ROM content | `World::kinds: Kinds<World>` (W4 T-R3) |
| the platform | host | `World::host: Box<dyn PlatformWorld>` (T-W4) |
| B-4's per-frame inputs | input | `World::frame_input: FrameInput` (T-W5) |

## 4. Types (ids T-W…)

Compiled in `workers/p6/g6_W/src/world/mod.rs` and `host.rs` (stand-in
state types from `w_stand_ins.rs`; the real field list is the port's).

```rust
pub struct World {                                   // T-W1 [fixed]
    pub framework: Framework,                        // ActorWorld
    pub animations: ActorAnimations<World>,          // AnimationWorld
    pub deferred: DeferredCalls<World>,              // DeferredWorld
    pub manager: WorldManager,                       // ManagerState; GameCore in it (Q-4b-5)
    pub players: Players<World>,  pub cameras: Cameras,  pub collision: Collision<World>,
    pub combat: Combat,  pub cutscenes: Cutscenes,  pub dialog: Dialog<World>,
    pub effects: Effects,  pub mesh_fx: MeshFx,  pub paths: Paths,  pub physics: Physics,
    pub progress: Progress,  pub scene: Scene,  pub spatial: Spatial<World>,
    pub timers: Timers,  pub transit: Transit,  pub triggers: Triggers,  pub hud: Hud,
    pub engine: EngineState,                              // T-W2
    pub render: RenderState, pub audio: AudioState, pub assets: AssetState, // T-W3
    pub content: Content,
    pub session: Session,
    pub tables: CoreTables,                          // W2
    pub kinds: Kinds<World>,                         // W4
    pub host: Box<dyn PlatformWorld>,                // T-W4
    pub frame_input: FrameInput,                     // T-W5
}
pub struct EngineState { /* one field per EngineWorld accessor, named as it */ }      // T-W2 [preferred]
pub struct RenderState { /* … */ } pub struct AudioState { /* … */ } pub struct AssetState { /* … */ } // T-W3 [preferred]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameInput { pub retraces: u32, pub pads: [PadData; 4], pub real_time_count: u32 } // T-W5 [fixed: fields; pad type B-4's]
pub enum WorldError { Load(LoadError), Registry(RegistryError) }                 // T-W6
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct QuietHost;     // T-W7 [fixed]
```

- **T-W1 [fixed]:** one field per state trait, named as the trait's
  accessor (`dialog()` → `dialog`), so the accessor table of W3 is
  mechanical. The 18 state traits of the core (accessor survey,
  `scripts/s11.py`: `ManagerState`, `PlayersState`, `CameraState`,
  `CollisionState`, `CombatState`, `CutsceneState`, `DialogState`,
  `EffectsState`, `MeshFxState`, `PathState`, `PhysicsState`,
  `ProgressState`, `SceneState`, `SpatialState`, `TimerState`,
  `TransitState`, `TriggerState`, `UiState`), `ActorWorld`'s framework,
  `AnimationWorld`, `DeferredWorld`, `ContentWorld`, `SessionState`.
  A field that a later wave adds (a new state trait) is added by that
  wave's unit, with its accessor row (Q-6W-3).
- **T-W2 [preferred]:** `EngineWorld`'s 13 accessors (`rng_mut`,
  `frame_time`, `frame_counter`, `matrix_stack_mut`, `pose_cache_mut`,
  `input`, `rumble_mut`, `actor_lighting(_mut)`, `animation_settings`,
  `model_points`, `frame_pacing_mut`, `frame_throttle_mut`,
  `timed_calls_mut`) as one struct; the service traits that repeat them
  (`FireServices::rng_mut`, `ChamberServices::frame_time` and six more
  `frame_time`s, `HasRumble::rumble_mut`) reach the same fields (C1).
- **T-W3 [preferred]:** the lower crates' singletons grouped by crate.
  Which types are singletons (one per game, a field) and which are records
  (located by an argument, W3 F-F6's locator) is W3a's report; the survey
  finds 168 impl types behind 2,040 `method`-form service methods, the
  largest `SoundSources` 150, `Player` 92, `Music` 86, `GameFlags` 73,
  `DrawSettings` 66, `LightList` 66.
- **T-W4 [fixed]** (Q-6-10): B-4's driver implements `PlatformWorld`;
  `World` holds it boxed and forwards (`host.rs`). `PlatformWorld`'s
  methods take `&mut self` and no generics, so it is dyn-compatible.
- **T-W5:** `pads`' element type is B-4's decision (`bt_input`'s
  `PadData` is the candidate).
- **T-W7 [fixed]:** 6-1 §5.3's answers for every call (nothing, `false`,
  0); `real_time_count` answers 0 but `World` never asks it (C4).

## 5. Functions (ids F-W…)

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-W1 | – | `World::new(rom: &impl RomSource, host: Box<dyn PlatformWorld>) -> Result<World, WorldError>` | new | C2 | fixed |
| F-W2 | – | `World::blank(host: Box<dyn PlatformWorld>) -> World` | new | C5 | fixed |
| F-W3 | – (6-0 F8) | `World::step(&mut self, input: FrameInput)` | new | C3 | fixed |
| F-W4 | – | `impl <S>State for World` (×18), `ContentWorld`, `SessionState`, `AnimationWorld`/`DeferredWorld` accessors | new | C1 | fixed |
| F-W5 | – | `impl ActorWorld for World`: `framework(_mut)`, `kind_info` (`&self.kinds.infos[k]`), `kind_of` (`self.kinds.registry`) | new | C1 | fixed |
| F-W6 | – (6-1 §5.3) | `impl PlatformWorld for World` (to `host`), `impl PlatformWorld for QuietHost` | new | C4 | fixed |
| F-W7 | – (Q-6-13) | `impl SessionDraw for World` (nothing) | new | – | fixed |
| F-W8 | – | `forward::bundles_hold()` (compile-time check: `needs::<World>()` per bundle) | test | C1 | fixed |

`World::new`'s order [fixed]: states `Default` → `RomData::read` →
`CoreTables::load` and `load_embedded` (W2) → `Kinds::build` over
`kind_lists()` (W4) → `main_loop::boot` (6-1, F8: boot once). An error
of W2 or W4 is returned, never a panic: a wrong ROM is the user's
(R-1.2 identifies the ROM first).

`World` is not `Default` and not `Clone` (the host is a device); a test
that needs a copy copies the states it compares.

The forwarding of the service traits and of the lower crates' hooks is
W3 (`forwarding.md`); 6-0 F4 (`GameSelectWorld`) and F7 (the hooks) are
rows there (F-F8, F-F9).

## 6. The cut (the group's units)

Files of W1: `bt_game/src/world.rs` (the struct, F-W1 to F-W5),
`world/host.rs` (F-W6, F-W7, T-W7). W3 adds `world/forward/` (generated),
W2 `world/load/`, W4 `bt_game/src/registry.rs`.

| Unit | Plan | What | Size (survey) | After |
|---|---|---|---|---|
| W1 | this file | struct, constructors, state traits, step, host | ~35 accessor impls, 8 items | 6-1's first unit (declares `Session`) |
| W2a | `load.md` | `RomData`, the place rule, `LoadTable`, the core's and lower crates' tables | ~130 types (heuristic) | W1 |
| W2b | `load.md` | the content's `<Module>Data` | ~276 types | wave 5 (or folded into wave-5 units: Q-6W-6) |
| W3a | `forwarding.md` | the generator, the override table, lower crates, `actors/framework`, `world/*` | tool + ~1,400 methods | W1 |
| W3b | `forwarding.md` | `actors/player`, `actors/transformations`, `actors/hazards`, `actors` | ~2,790 methods | W3a |
| W3c | `forwarding.md` | `subsystems/*` | ~1,900 methods | W3a |
| W3d | `forwarding.md` | the wave-5 traits (own 661, demand 602) | ~1,260 methods | wave 5 (or folded: Q-6W-3) |
| W3e | `forwarding.md` | wave 6: 6-1's, `GameSelectWorld`, 6-3's; F7 hooks | ~110 methods | 6-2, 6-3 |
| W4 | `registry.md` | the walk, `Kinds`, handler tables, the registry's tests | – | W2a, wave 5 K0 |
| W5 | `registry_oracle.md` | `gemarkersDll` comparison + PL-26 | – | every kind ported (end of wave 6) |
| W6 | `lower_to_markers_oracle.md` | the case-loaded `World` (port_tests) + PL-3 | – | W3a, W3b, W3c |
| W7 | `update_loop_test.md` | the second update-loop test | – | W4, W6 |

W3b and W3c touch different files and may run in parallel; W2a and W3a
too. Sizes are methods of the inventory (`forwarding_inventory.md`), most
of them generated; a unit's real work is its override rows (W3 §6).

## 7. Idioms

- **The host is a value, not a type parameter.** `World` is not generic
  over the host: a generic `World<H>` would make every hook type
  `fn(&mut World<H>, …)` generic and double the monomorphisations of the
  content; one `Box<dyn PlatformWorld>` costs one indirect call per
  platform call (about 25 per frame).
- **Accessors name the field.** `fn dialog(&self) -> &Dialog<World> {
  &self.dialog }`; nothing else in a state impl.

## 8. Names (ids N-W…)

| Id | Word | Meaning | |
|---|---|---|---|
| N-W1 | `World` | the concrete world (6-0 T15) | fixed |
| N-W2 | host | the platform object behind `PlatformWorld` (B-4's driver, `QuietHost`) | fixed |
| N-W3 | frame input | what B-4 hands one frame (`FrameInput`) | fixed |
| N-W4 | blank world | `World::blank`: states `Default`, no ROM content, no kinds | preferred |
| N-W5 | stand-in | a forwarding body for an unported original (F-R4, W3 F-F4) | fixed |
| N-W6 | override row | a hand-written forwarding body the generator copies (W3 F-F5) | preferred |

## 9. For the specification and the adapter

W1 has no oracle entry. Its tests: `World::new` on the user's ROM
(`BT_ROM`, skipped without; a ROM test as `bt_rom`'s): it returns `Ok`,
the registry holds every listed kind, `boot` ran once (the main mode);
`World::blank(Box::new(QuietHost))` compiles in `port_tests` (W6, W7 use
it). F-W8 is a compile-time check.

## 10. Considered and rejected

- **`World` generic over the host** (`World<H: PlatformWorld>`): see §7.
- **`#[derive(Default)]` on `World`:** the host has no default in the
  game; `blank` names the test use instead.
- **One field per lower-crate type, flat:** about 40 more fields; grouped
  by crate is easier to read (preferred, T-W3).
- **`GameCore` as a field of its own:** Q-4b-5 put it in `WorldManager`;
  6-1's stand-in `ManagerWorld::core()` is the live `game()` (Q-6W-9).
- **A `World` per test** (the port_tests' test worlds): they stay; W6 and
  W7 are the only oracle tests with the concrete `World`.

## 11. Open questions (ids Q-6W-…)

The group's questions are listed here once; the other plans refer to them.

- **Q-6W-1 (against 6-0 §5.5 item 3: the size).** 6-0 estimates about
  150 traits and 2,000 methods. The live port alone has 482 World traits
  with 6,045 required methods (production code, blanket bundles excluded,
  20 traits implemented by other types excluded); wave 5 adds 101 traits /
  661 methods of its own and 602 methods of demand on wave-4 traits; wave
  6 five traits / 102 methods. About 590 traits and 7,400 methods.
  Blocks: W3's cut. Options: (a) hand-written impls by owner; (b) a
  generator with an override table (`forwarding.md`); (c) blanket impls in
  the owner crates. Recommendation: (b). Meanwhile: W3 planned as (b).
  **Answered (2026-12-19):** (b), a generator with an override table.
- **Q-6W-2 (the generator's form).** Python, in
  `banjo-refactoring/tools/gen_world_forwarding.py` (the repo's tools are
  Python), its output checked in under `crates/bt-game/src/world/forward/`,
  a `--check` mode that fails when the files differ from the output, run
  in the gate's lint stage. Blocks: F-F1, F-F2. Options: (a) as said; (b)
  a `build.rs` in `bt-game` generating at build time (no checked-in
  output; harder to review and to grep); (c) a proc macro (needs the
  traits' source, which a macro cannot read). Recommendation: (a); the
  gate's lint stage gets one line (the coordinator or W3a's porter edits
  `gate_full.sh`). Meanwhile: (a).
  **Answered (2026-12-19):** (a): Python in `tools/gen_world_forwarding.py`, the output checked in, `--check` in the gate's lint stage (one line in `gate_full.sh`).
- **Q-6W-3 (when the forwarding and the loader rows are written).** 4b §14
  says the World forwards a method "from the step that ports that function
  on". With a generator that is mechanical: if W1, W2a and W3a land before
  wave 5's porting, every later port unit (wave 5, 6-1 to 6-3, the rest of
  wave 4) re-runs the generator, writes its override rows and its `<Module>
  Data` load row, and the gate's `--check` holds it to that. Blocks: the
  order of W1/W2a/W3a against waves 5 and 6; W2b, W3d, W3e shrink to a final
  sweep. Options: (a) early, with the rule in every porter brief from then
  on; (b) 6-W after wave 6 as 6-0 orders it, W3d/W3e as full units.
  Recommendation: (a): it catches signature drift (Q-6W-4) when it is made,
  by the porter who made it. Meanwhile: the cut lists W2b, W3d, W3e as units.
  **Answered (2026-12-19):** (a), early. Wave 5's porting has already begun (PS-1, PS-2, K0a, 5a-5 on main), so W1, W2a and W3a are ported as early as possible, and every porter brief from then on carries the rule (re-run the generator, write the override rows and the load row).
- **Q-6W-4 (signature drift between service traits and ported
  functions).** The prototype (`workers/p6/g6_W/proto`: every live World
  trait, forms `fn(world)` and `fn` generated, the rest stand-ins) shows
  1,584 methods whose original is a ported free function; 990 compile as
  generated, 594 do not: 253 differ in arity, 232 in types (`i32` against
  `bool` or a typed id, `Option<T>` against `T`, `u16` against `u32`), 85
  name a private function, 24 need the marker trait `StateAnswers`
  (no methods, no blanket impl). Each trait method was declared (K0-D and
  its successors) before its function was ported, and each side has its
  own oracle test with stubs, so no test sees the pair together. Blocks:
  W3's override rows. Options: (a) the override row converts (`.into()`,
  a typed id's constructor, `Option::expect` with the invariant); a
  private target becomes `pub`; a trait signature changes only by R-up in
  its owner's module with the owner plan's id; (b) align every trait to
  its function first (one unit per owner; changes callers and stubs);
  (c) align every function to its trait. Recommendation: (a), and every
  row that converts a closed set or a sentinel (`bool` from `i32`,
  `Option` from a raw id) is listed in W3's report for the author, since
  the composition is new behaviour that no oracle test has compared.
  Meanwhile: (a).
  **Answered (2026-12-19):** (a); every row that converts a closed set or a sentinel is listed in W3's report for the author.
- **Q-6W-5 (where a table's parser lives).** In `bt_game::world::load`
  (one `impl LoadTable for T` per table type, local trait on a foreign
  type) or beside the type in its owner crate (`T::from_bytes`, as
  `SkyTable::from_bytes`). Blocks: W2. Recommendation: `bt_game` (no edit
  of the owner crates, offsets named once in one place; an existing
  `from_bytes` is called, not duplicated). Meanwhile: as recommended.
  **Answered (2026-12-19):** in `bt_game::world::load`, as recommended.
- **Q-6W-6 (who writes the content's load rows).** 276 `<Module>Data`
  structs in the wave-5 crates. Options: (a) each wave-5 porter writes its
  module's row in `bt_game::world::load::content::<family>` with its unit
  (its adapter already reads the same layout from the oracle build); (b)
  W2b after wave 5. Recommendation: (a) under Q-6W-3 (a); else (b).
  **Answered (2026-12-19):** (a): each wave-5 porter writes its module's load row (follows Q-6W-3 (a)).
- **Q-6W-7 (against 6-1 F-K).** 6-1's `session_kinds<W>() ->
  Vec<KindEntry<W>>`, with a stand-in `KindEntry` of `info` only; 5-0 K7
  fixes `Vec<(ActorId, KindEntry<W>)>` with `KindEntry { data, info }`.
  Blocks: W4's walk of the session's list. Recommendation: 6-1's port uses
  5-0's form (the banner's actor id in the pair, its descriptor's place in
  `data`). Meanwhile: W4 plans 5-0's form.
  **Answered (2026-12-19):** 6-1's port uses 5-0's form.
- **Q-6W-8 (lower-crate traits that are the host's).** Some environment
  traits of the lower crates name no original and look like device
  surfaces: `bt_audio::Synthesizer` (18 methods), `bt_assets::
  EncryptedAssetLoader`, `bt_assets::AnimatedTextures`. Blocks: W3a's
  rows for them. Options: (a) the World forwards them to its own fields
  (the synthesizer as a port of the console's mixer); (b) they go to the
  host, like `PlatformWorld`. Recommendation: W3a reads each trait's
  module doc and decides per trait by ARCHITECTURE §2 (`bt_platform`
  deferred); a trait that is a device's goes to (b), with B-4 informed.
  Meanwhile: stand-ins.
  **Answered (2026-12-19):** W3a decides per trait by ARCHITECTURE §2; a device's trait goes to the host, B-4 informed.
- **Q-6W-9 (against 6-1's stand-in, minor).** 6-1's `ManagerWorld` stand-in
  names `core()/core_mut()`; the live trait has `game()/game_mut()`. 6-1's
  port uses the live names. Meanwhile: W1 implements the live trait.
  **Answered (2026-12-19):** 6-1's port uses the live `game()` / `game_mut()`.
- **Q-6W-10 (the second update-loop test's case).** See
  `update_loop_test.md` §11.
- **Q-6W-11 (PL-26 in W5).** See `registry_oracle.md` §11.
- **Q-6W-12 (generated test worlds, later).** The generator could also
  write the port_tests' test worlds (each method a stub-log call or a real
  call by the spec's `allow`), which today are hand-written per module
  (`actors_framework_manager.rs`'s `TestWorld` alone implements about 40
  traits). Not in 6-W's scope. Recommendation: record it as a
  POLISH_LATER item (the coordinator). Meanwhile: nothing.
  **Answered (2026-12-19):** recorded as a POLISH_LATER item by the coordinator.
- **Q-6W-13 (against 5-0 K7 / P1-17 and the live core: the lists'
  form).** See `registry.md` §11.
- **Q-6W-14 (the oracle adapters' state readers, shared).** See
  `lower_to_markers_oracle.md` §11.

## 12. Checks

- [x] No original function in this unit; the mapping has no rows (6-0:
      6-W has 0 functions).
- [x] Contract table: C1 to C5 with their checks.
- [–] Threshold bands: none (no comparison against a constant).
- [–] O14 / O1 to O6 / O9: none applies (no original fields or outputs).
- [x] No duplicate type: the group's new names grepped in the live port
      (`bt-*` crates), 6-1's crate and the wave-5 crates
      (`scripts/s15.sh`). `Engine`, `Segment` and `Place` exist there
      (`g5b4`'s engine, `bt_render::gfx::address::Segment`, the
      scoreboard's place), so 6-W says `EngineState`, `RomSegment`,
      `TablePlace`; `Kinds<W>` is 5-0's own sketch of the same type
      (`workers/p5/scratch/src/registry.rs`), taken over by W4.
- [x] One representation per concept: `GameCore` only inside
      `WorldManager` (Q-6W-9).
- [x] No body, formula, quoted C, value of data.
- [x] Every decision has an id and fixed/preferred; rejected forms listed.
- [x] Open questions with options and recommendation.
- [x] Declarations compiled: `workers/p6/g6_W/src/world/` (`cargo check`
      exit 0, against the snapshot with stand-ins for the live types).
- Not checked: the exact field list (it is W3a's accessor report); the
  lower crates' singletons (T-W3).

## Group report

**Units and plans** (all in `claude-workspace/wave6/plans/6-W/`; 6-W has
no original functions, so every unit has 0 functions planned, merged,
split, deferred or dropped; no exception to O6 or O7):

| Unit | Plan | Rust items (F ids) | Questions |
|---|---|---|---|
| W1 world | `world.md` | F-W1 to F-W8 | Q-6W-1 to Q-6W-14 (listed here; 10, 11, 13, 14 argued in their units' plans) |
| W2a/W2b load | `load.md` | F-L1 to F-L6 | Q-6W-5, Q-6W-6 |
| W3a to W3e forwarding | `forwarding.md` | F-F1 to F-F10 | Q-6W-1 to Q-6W-4, Q-6W-8, Q-6W-12 |
| W4 registry | `registry.md` | F-R1 to F-R7 | Q-6W-7, Q-6W-13 |
| W5 registry oracle | `registry_oracle.md` | F-O1 to F-O3 | Q-6W-11 |
| W6 PL-3 | `lower_to_markers_oracle.md` | F-C1 to F-C4 | Q-6W-14 |
| W7 update-loop test | `update_loop_test.md` | F-U1 to F-U4 | Q-6W-10 |

**Declarations:** compiled in `workers/p6/g6_W` (snapshot `af49620` with
stand-ins; `cargo check` exit 0). The generated forwarding: prototyped
against the live port in `workers/p6/g6_W/proto` (generator
`scripts/gen_proto.py`, report `proto/out_gen_report.tsv`, rejections
`proto/out_fail.tsv`).

**Types the units share:** `World` (W1) everywhere; `RomData`, `Place`,
`LoadError` (W2) in W4; `Kinds<World>`, `KindList` (W4) in W1, W5, W7;
the case-loaded `World` (W6's `CaseWorld` adapter) in W7.

**Questions against the interface plans:** Q-6W-1 (6-0's size estimate,
§5.5 item 3); Q-6W-3 (6-0's order "6-W after 6-1" and 4b §14, made
mechanical); Q-6W-4 (the wave-4 trait declarations against their ported
functions: 4b K0-D and 4a/4c/4d's declarations); Q-6W-7 and Q-6W-9
(against 6-1); Q-6W-13 (against 5-0 K7's walk order, `registry.md`).

**What the later wave-6 groups must know:**

- **6-2 (game select):** `GameSelectWorld` (5c-6's seven methods) is
  forwarded by W3e to 6-2's functions by the names 5c-6's trait docs give
  (`func_80803CA0`, `func_80803E94`, `func_80803F90`, `func_80802640`,
  `func_808026C8`, `func_80802730`, all `_chgameselect`, and the
  controller's word for `info_panel`). 6-2 ports them as public free
  functions over the world (`fn(world)` form), with the trait's argument
  and return types, so the rows generate (Q-6W-4). 6-2's kinds come in a
  list `game_select_kinds<W>() -> Vec<(ActorId, KindEntry<W>)>` (5-0 K7
  form), which W4 walks after the session's.
- **6-3 (Bottles' revenge):** the same for its kinds
  (`bottles_revenge_kinds<W>()`), and its `SessionWorld`/`FrontEndWorld`
  calls use 6-0's committed names.
- **Both:** their snapshot tests keep their own test worlds (6-0 §3.1);
  under Q-6W-3 (a) each unit re-runs the generator and writes its override
  rows; the gemarkersDll comparison (W5) runs when both are ported.
- **6-1:** Q-6W-7 (the kind list's form) and Q-6W-9 (the live
  `ManagerWorld` names).

**What the coordinator must act on:** the fourteen questions
(Q-6W-1 to Q-6W-14), above all Q-6W-3 (whether W1, W2a and W3a go before
wave 5's porting, which changes every later porter brief) and Q-6W-4 (594
drifted signatures that no test sees together); the gate's lint line for
the generator's `--check` (Q-6W-2); the `bt_game` dependency of
`mips-runner/port_tests` (W6, W7).

**Not done / not checked:** 6-1's five other unit plans were not read
(their functions are reached through 6-1's compiled crate); the
`method`-form forwarding (2,040 methods) was not prototyped (it needs the
real fields: W3a's first run); the loader's list is a heuristic
(`loader_inventory.md`); VERIFICATION §4 (the harness specifications) was
not read beyond §3's I-items up to I19.
