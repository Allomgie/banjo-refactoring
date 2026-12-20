# Unit plan 5a-3 U1: `interactables::breakables` (the library) and the small breakables `interactables::{code_chamber_door, cracked_arch_wall, talon_torpedo_wall, ufo_exterior_door, cave_of_horrors_doors, loggo_breakable, spiral_mountain_egg_grate, talon_torpedo_boulder, mumbo_skull::{fake_wall, decor}, exploding_chain_links, breakables::hfp_stone_building, poster, roof_breakables}` (from `ch/coderoomdoor.c`, `ch/crackarwall.c`, `ch/TalTorpWall.c`, `ch/ufoextdoor.c`, `ch/caveofhorrorsdoors.c`, `ch/loggo.c` (part), `ch/spiralgrill.c`, `ch/talontorpedoboulder.c`, `ch/mumbo/skullfakearchpanellava.c`, `ch/mumbo/skulls.c`, `ch/explodingainlinks.c`, `ch/lava/explodbuild.c`, `ch/factory/poster.c`, `ch/factory/roofbits.c` (part); decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group 5a-3).** Cut into 5 units: U1 `breakables.md`
> (this), U2 `tnt.md`, U3 `bill_drill.md`, U4 `crate_and_beehives.md`,
> U5 `scene_breakables.md`. Done: all 30 TU parts read in full (the three
> shared TUs whole, with their data and the callers of this group's part);
> callee table (231 callees) and the wave-4 names gathered; U1 to U5 written
> with their declarations; `cargo check` clean (0 errors, 0 warnings,
> against the snapshot `workers/p4a/port/crates`); the group report is the
> last section of this file. **Group done.**
> TUs read in full: beehive.c, bad/beehive.c, billdrillboulder.c,
> billdrillplate.c, lava/explodbuild.c, canarymarycage.c,
> caveofhorrorsdoors.c, coderoomdoor.c, crackarwall.c, crate.c,
> fantasy/drillfield.c, explodingainlinks.c, gold/snakehead.c, mrsicecube.c,
> LagoonInnBlockedWall.c, mumbo/skulls.c, mumbo/skullfakearchpanellava.c,
> factory/poster.c, dino/roargrill.c, spiralgrill.c, talontorpedoboulder.c,
> TalTorpWall.c, tnt/detonator.c, tnt/blockage.c, tnt/hut.c,
> tnt/minecelldoor.c, ufoextdoor.c; the shared TUs read whole, this
> group's functions planned: heggy.c (3 of 16), loggo.c (3 of 9),
> factory/roofbits.c (10 of 21).
> Answers applied (2026-12-12): Q-5a3-1 to Q-5a3-12 (P2-31, P1-08,
> P1-03, P1-17, P2-25, P3-11, P1-09, P2-09, P2-24, P2-28) and P1-02
> (`MAP_LOADED`), P4-09 (messages 1 and 2); the DEVIATIONS rows of P1-08
> and P1-09 stand in `bill_drill.md` §9; `cargo check` of `g5a3`: see
> `wave5/APPLY_A.md`. Open: none.

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a3/src/breakables.rs`.

## 1. Summary

5-0 N-16 makes `interactables::breakables` this group's library: the steps
the breakables repeat around 4d L5's exploder (P2-167). The library has
three helpers and one type; it has no original function of its own (every
helper replaces statements that are inline in the members, O7 checked per
call site). The unit also holds the fourteen small modules that are one or
two hooks around the library (62 functions, 1,343 lines):

- one message breaks them (`SHOT` 0x40 or `TOUCHED` 0x3E), the exploder
  is set off at the actor or at a point along its yaw, and on `EXPLODED`
  (0x90) they set the exploder up, burst particles, play a sound and set
  a flag: the code chamber door, the cracked arch wall, the Talon Torpedo
  wall and boulder, the UFO door, the Cave of Horrors doors, Loggo's
  breakable, the egg grate, Mumbo's fake wall, the roof piece;
- the roof panels break without the exploder (a burst by attacker);
- the chain links blow up on message 5 (sent by U3's plate);
- the HFP stone building also stores "player near" each frame;
- the poster tears when the player passes it; Mumbo's skull decor only
  picks its model.

Planned 62 of 62: merged 0; split 0; deferred 0; dropped 3 (the empty
first updates of the Talon Torpedo wall and the chain links, the skull
decor's empty update: the slots hold 4a's `do_nothing`).

## 2. Contract

Messages by this group's names (§8, Q-5a3-3). "F2(d, r, o)" is
`explode_ahead(distance d, rise r, options o)`; "F3(s, p, sound)" is
`burst`. All hooks return 1 for a handled message and 0 otherwise unless
stated.

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8080000C_chcoderoomdoor` | – | `SHOT`: F2(−100, none, 0xF); `EXPLODED`: F3(1.0, debris, one-shot), set 0x366 | none | – | – | – | – | – |
| C2 | `func_80800000_chcrackarchwall` | r variant | `ACTIVATED`: `progress_flag(variant)` → `mark_for_deletion`; `SHOT`: set flag (variant), `explode(position, 0xC)`; `EXPLODED`: F3(scale, debris, script) | none | the variant used as the flag | – | variant 0..511 (fits `GameFlag`, no narrowing) | – | – |
| C3 | `func_80800008_chTalTorpWall` | – | `SHOT`: `explode(position, 0xE)`, one-shot, set 0x3AA | none | – | – | – | – | the empty first update `func_80800000` (dropped) |
| C4 | `func_80800000_chufoextdoor` | – | `TOUCHED` with the contact marker: its kind (`Marker::packed.kind()`) ≠ 0 → 0; `PlayerWorld::attack_on(the contact's `Marker::player()`, own marker) ≠ 0x14` → 0; else F2(−100, none, 0xE) → point, `create_from_script(position, point, 0.8, 5, debris)`, one-shot at the position, set 0x3AB → 1 | none | – | – | the argument is a marker | – | – |
| C5 | `func_8080000C_chcaveofhorrorsdoors` (first update), `func_808001A4` (flag) | r variant | flag = variant + 0x65; set → `mark_for_deletion`; else `set_ignored_hit_sources(0x40)`, `set_tint_from_ambient`, `set_prop_flag` | none | – | – | variant 0..511 | – | the extra copies of the flag |
| C6 | `func_8080006C_chcaveofhorrorsdoors`, `func_80800144` (destroyed) | r variant | `SHOT`: F2(−80, 150, 7); variant < 0x34 → `PlayerWorld::set_control_lock_at(main, 2, Some(position))`; `EXPLODED`: F1's `set_exploder_radius(0x3C)`, `play_script_at(position, sound)` (`func_800C4AF0`; not on `SoundWorld` yet: missing item), set the flag, `mark_for_deletion` | none | – | – | – | – | – |
| C7 | `func_808004F8_chloggo`, `func_80800528_chloggo` | – | first update: `ending_cutscene_runs` → `mark_for_deletion`; `SHOT`: F2(−200, none, 0xF), set 0x181; `EXPLODED`: `set_exploder_impact_sound(F1, 1)` | none | – | – | – | – | the first update's missing `return` |
| C8 | `func_8080000C_chspiralgrill`, `func_8080003C` | – | first: `set_draw_layer(DrawLayer::DEFAULT)` (`markers::set_draw_layer`, `func_8010A800`), `set_ignored_hit_sources(0x40)`; `SHOT`: F2(300, 120, 0xC), `first_of_id(0x51A)`: found → shot tracks its marker, options 0x11, else the own marker, 0x10; `main_enter_pod_with_node_camera(that, own, 0x1A, options)`, set 0x33; `EXPLODED`: F1, one-shot, `set_exploder_speed(600, 800)`, `set_exploder_max_bounces(3)` | none | – | – | – | – | – |
| C9 | `func_8080000C_chtalontorpedoboulder`, `func_808001CC` (flag), `func_808001F8` (shot) | r variant, scale | flag: variant − 0x32 in 0..4 → 0x3EF + it, else none; shot: the rows' variant key → its shot, else none; first: flag set → `mark_for_deletion`, else `set_scale(scale + scale)` | none | – | – | – | – | – |
| C10 | `func_80800070_chtalontorpedoboulder`, `func_80800194` (draw) | – | `SHOT`: `explode(position, 0xF)`, `ParticleWorld::run_particle_script(shared, position, position, scale, debris)`, one-shot, flag if any, shot if any → `main_enter_pod_with_node_camera(own, none, shot, 0x10)`; `EXPLODED`: F1's `set_exploder_section` (1, 2), (2, 0); draw: `ModelRenderWorld::set_part_selector(2, 1)`, standard draw | none | – | – | – | – | the draw's missing `return` |
| C11 | `func_80800000_chmumboskullfakearchpanellava` (flag), `func_80800054` (first), `func_8080008C`, `func_8080012C` (anchor's first) | r map | flag: map 0x134 → 0x39C, 0xEF → 0x39D, else flag 0; first: flag set → `mark_for_deletion`; `SHOT`: `explode(position, 0xC)`, F3(scale, debris, script), set the flag; anchor: position := zero | none | – | – | – | – | flag 0 is read and set on other maps as in the C |
| C12 | `func_8080000C_chmumboskulls`, `func_80800034`, `func_8080007C` | r variant | first: `set_draw_layer(DrawLayer::SOLID)`; `ACTIVATED`: `set_model(models[variant − 0x32], 0)`, `set_prop_flag` | none | – | – | variant 0x32..0x35 (Q-5a3-9) | the model table | the empty update `func_8080002C` (dropped) |
| C13 | `func_80800014_chexplodingchainlinks`, `func_80800034` (draw), `func_80800070`, `func_8080010C` (dust) | w yaw | update: `shake(actor, 0xB)`; draw: yaw := the current view's rotation y (`func_800E3A58`; no shared world method on main yet: missing item), standard draw; `TARGET_DETONATE`: point := `MessageReplies::vector`, dust at (own x, point y, own z) with `create_from_script(…, 0.8, 4, dust)`, `explode(point, 8)`; `EXPLODED`: `set_exploder_speed(F1, 300, 400)` | none | – | – | – | – | the empty first update `func_8080000C_chexplodingchainlinks` (dropped); the dust's extra argument |
| C14 | `func_80800000_chlavaexplodbuild` (first), `func_80800048` (update), `func_80800084` (removal) | w yaw, position | first: yaw := 45, position := a code point, `sync_marker_rotation`; update: `store_progress_flag(0xA24, player_within_cylinder(position, 0x708, 0x7D0, −0x1F4))`; removal: clear 0xA24 | none | – | – | – | – | the missing `return`s |
| C15 | `func_808000A8_chlavaexplodbuild`, `func_80800138` (dust ring) | – | `SHOT`: `explode(position, 0xC)`, ring, `play_script_at` (missing on `SoundWorld`, as C6), `CameraWorld::start_shake(0, 80, 0.95)`, `EngineWorld::rumble_mut().request_constant(0, 4, 0.45)`, set 0x49; ring: `ParticleWorld::add_emitter(10)`; ten times: velocity point = direction(i·36, `next_float_in` 300..400) + position, y + `next_float_in` 400..600, `ParticleWorld::run_particle_script(emitter, point, origin, 2.25, dust)` | none | – | – | – | – | – |
| C16 | `func_8080000C_chfactoryposter`, `func_8080005C` | r state | first: 0x3D set → `SceneWorld::set_map_part(2, 2)`, `mark_for_deletion`; else `set_map_part(2, 1)`; update: state 1, main player present (`PlayerWorld::is_present`), its x (`player_position_of`) < own x → one-shot, `set_map_part(2, 2)`, set 0x3D, `mark_for_deletion` | none | – | – | – | – | – |
| C17 | `func_80800000_chfactoryroofbits`, `func_8080003C`, `func_808000D4` (piece) | – | first: position := a code point; `SHOT`: F2(−150, −50, 0xC); `EXPLODED`: `set_exploder_speed(F1, 600, 800)`, set 0x196, F3(scale, debris, one-shot) | none | – | – | – | – | – |
| C18 | `func_8080015C_chfactoryroofbits`, `func_808001C0`, `func_808003C4` (panel's first) | w position, local words 4..6, pitch | the row of the placement (T3); none → the marker deleted; else position, extra scale, pitch from the row in this order, then the row's flag set → `mark_marker_for_deletion` | none | – | – | placement 0..2047 | – | – |
| C19 | `func_80800414_chfactoryroofbits`, `func_808005DC` (draw) | r local words 4..6 | `SHOT` with the attacker marker: marker has an actor and its id is 0x15D → emitter of 32 (`ParticleWorld::add_emitter`), `run_particle_script(emitter, position, none, word 6 · 0.5, debris)`, velocity ranges (`ParticleWorld::configure_emitter`), emit 32 (`spawn_particles`); has an actor → 16 at word 6; none → 8 at word 6 · 1.25; then one-shot, set the row's flag, `mark_for_deletion` → 1; draw: `set_extra_scale(words 4..6)` (`func_800DF500`; `bt_render`'s model settings, not on `ModelRenderWorld` yet: missing item), standard draw | none | – | – | – | – | – |
| C20 | the 16 getters: `chcoderoomdoor_entrypoint_0`, `chcrackarchwall_entrypoint_0`, `chTalTorpWall_entrypoint_0`, `chufoextdoor_entrypoint_0`, `chcaveofhorrorsdoors_entrypoint_0`, `chloggo_entrypoint_1`, `chspiralgrill_entrypoint_0`, `chtalontorpedoboulder_entrypoint_0`, `chmumboskullfakearchpanellava_entrypoint_0`, `chmumboskullfakearchpanellava_entrypoint_1`, `chmumboskulls_entrypoint_0`, `chexplodingchainlinks_entrypoint_0`, `chlavaexplodbuild_entrypoint_0`, `chfactoryposter_entrypoint_0`, `chfactoryroofbits_entrypoint_0`, `chfactoryroofbits_entrypoint_1` | – | – | none | – | – | – | descriptors ↔ `ActorInfo`; word 15 of five is a text symbol (Q-5a3-7) | – |

No exception by stop point (O6, O7, O9): none of these hooks has a stop
point; F2 and F3 keep the statements' order (the rise touches y only, the
step along the yaw x and z only, so their order cannot differ).

## 3. State

- **T2 `RoofPanel`** (local, panels only): words 4..6 `extra_scale`.
- **Views (R-view):** the variant (5-0 N22); the cave doors, the cracked
  wall, the skull decor and the Talon Torpedo boulder read it, none
  writes it. The chain links write the yaw; the stone building the yaw
  and the position; the panels the position and pitch.
- **Content (K6):** one `…Data` per module (`CodeChamberDoorData`,
  `CrackedArchWallData`, `TalonTorpedoWallData`, `UfoExteriorDoorData`,
  `CaveOfHorrorsDoorsData`, `EggGrateData`, `TalonTorpedoBoulderData`
  with `shots: Vec<BoulderShotRow>`, `FakeWallData`, `SkullDecorData`
  with `models`, `ChainLinksData`, `StoneBuildingData`, `PosterData`,
  `RoofBreakablesData`): typed references to the ROM's sound and
  particle records (O14), fields of `Content.interactables`.

## 4. Types

- **T1 `BreakSound { OneShot(SoundDesc), Script(SoundScriptRef) }`**
  (fixed): the two sound calls a burst ends with; closed (O2: two
  callees).
- **T3 `RoofPanelRow { placement, flag, position, extra_scale, pitch }`**
  and `roof_breakables::panels()` (preferred): R-rows of code literals
  (5-0 §6 lists the roof breakables): one table replaces the two
  switches of `func_8080015C` and `func_808001C0`; literals, not ROM.
- `BoulderShotRow { variant, shot }` (two halfwords, ROM).
- Flags and ids as named constants beside their home (K6): e.g.
  `code_chamber_door::OPENED` (0x366), `talon_torpedo_wall::SMASHED`,
  `ufo_exterior_door::SMASHED`, `loggo_breakable::BROKEN`,
  `spiral_mountain_egg_grate::OPENED`, `hfp_stone_building::PLAYER_NEAR`,
  `::BLOWN_UP`, `poster::TORN`, `roof_breakables::PIECE_BROKEN`; the
  ids `SHOT_TRACK` (0x51A), `BIG_BURST_ATTACKER` (0x15D), the attack
  `OPENING_ATTACK` (0x14).
- Bundle `BreakablesWorld` (K3): the other units' bundles extend it. It
  names 4d L5's `ExploderBounds` (`subsystems::effects::exploder`): the
  exploder's entry points on main are free functions of `exploder::api`
  and `exploder::skeleton` with that bound, not `EffectsWorld` methods.

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | – (NEW, N-16) | `breakables::destroyed_exploder(world) -> ActorIndex` | pub helper | all `EXPLODED` rows | fixed |
| F2 | – (NEW, N-16) | `breakables::explode_ahead(world, actor, distance, rise: Option<f32>, options) -> Vec3` | pub helper | C1, C4, C6..C8, C17; U2, U5 | fixed |
| F3 | – (NEW, N-16) | `breakables::burst(world, actor, scale, particles, sound: BreakSound)` | pub helper | C1, C2, C11, C17; U5 | preferred |
| F4 | `chcoderoomdoor_entrypoint_0` | `code_chamber_door::entry`/`info` | pub | C20 | fixed |
| F5 | `func_8080000C_chcoderoomdoor` | `code_chamber_door::on_message` | message hook | C1 | fixed |
| F6 | `chcrackarchwall_entrypoint_0` | `cracked_arch_wall::entry`/`info` | pub | C20 | fixed |
| F7 | `func_80800000_chcrackarchwall` | `cracked_arch_wall::on_message` (+ `broken_flag`) | message hook | C2 | fixed |
| F8 | `chTalTorpWall_entrypoint_0` | `talon_torpedo_wall::entry`/`info` | pub | C20 | fixed |
| – | `func_80800000_chTalTorpWall` | dropped (empty; the slot holds `do_nothing`) | – | C3 | – |
| F9 | `func_80800008_chTalTorpWall` | `talon_torpedo_wall::on_message` | message hook | C3 | fixed |
| F10 | `chufoextdoor_entrypoint_0` | `ufo_exterior_door::entry`/`info` | pub | C20 | fixed |
| F11 | `func_80800000_chufoextdoor` | `ufo_exterior_door::on_message` | message hook | C4 | fixed |
| F12 | `chcaveofhorrorsdoors_entrypoint_0` | `cave_of_horrors_doors::entry`/`info` | pub | C20 | fixed |
| F13 | `func_8080000C_chcaveofhorrorsdoors` | `cave_of_horrors_doors::first_update` | hook | C5 | fixed |
| F14 | `func_8080006C_chcaveofhorrorsdoors` | `cave_of_horrors_doors::on_message` | message hook | C6 | fixed |
| F15 | `func_80800144_chcaveofhorrorsdoors` | `destroyed(world, actor)` | private | C6 | preferred |
| F16 | `func_808001A4_chcaveofhorrorsdoors` | `door_flag(world, actor) -> GameFlag` | private | C5 | preferred |
| F17 | `chloggo_entrypoint_1` | `loggo_breakable::entry`/`info` | pub | C20 | fixed |
| F18 | `func_808004F8_chloggo` | `loggo_breakable::first_update` | hook | C7 | fixed |
| F19 | `func_80800528_chloggo` | `loggo_breakable::on_message` | message hook | C7 | fixed |
| F20 | `chspiralgrill_entrypoint_0` | `spiral_mountain_egg_grate::entry`/`info` | pub | C20 | fixed |
| F21 | `func_8080000C_chspiralgrill` | `spiral_mountain_egg_grate::first_update` | hook | C8 | fixed |
| F22 | `func_8080003C_chspiralgrill` | `spiral_mountain_egg_grate::on_message` | message hook | C8 | fixed |
| F23 | `chtalontorpedoboulder_entrypoint_0` | `talon_torpedo_boulder::entry`/`info` | pub | C20 | fixed |
| F24 | `func_8080000C_chtalontorpedoboulder` | `talon_torpedo_boulder::first_update` | hook | C9 | fixed |
| F25 | `func_80800070_chtalontorpedoboulder` | `talon_torpedo_boulder::on_message` | message hook | C10 | fixed |
| F26 | `func_80800194_chtalontorpedoboulder` | `talon_torpedo_boulder::draw` | draw hook | C10 | fixed |
| F27 | `func_808001CC_chtalontorpedoboulder` | `boulder_flag(world, actor) -> Option<GameFlag>` | private | C9 | preferred |
| F28 | `func_808001F8_chtalontorpedoboulder` | `camera_shot(world, actor) -> Option<i32>` | private | C9 | preferred |
| F29 | `func_80800000_chmumboskullfakearchpanellava` | `fake_wall::smashed_flag(world) -> GameFlag` | private | C11 | preferred |
| F30 | `func_80800054_chmumboskullfakearchpanellava` | `fake_wall::first_update` | hook | C11 | fixed |
| F31 | `func_8080008C_chmumboskullfakearchpanellava` | `fake_wall::on_message` | message hook | C11 | fixed |
| F32 | `chmumboskullfakearchpanellava_entrypoint_0`, `_1` | `fake_wall::entry`/`info`, `anchor_entry`/`anchor_info` | pub | C20 | fixed |
| F33 | `func_8080012C_chmumboskullfakearchpanellava` | `fake_wall::anchor_first_update` | hook | C11 | fixed |
| F34 | `chmumboskulls_entrypoint_0` | `decor::entry`/`info` | pub | C20 | fixed |
| F35 | `func_8080000C_chmumboskulls` | `decor::first_update` | hook | C12 | fixed |
| – | `func_8080002C_chmumboskulls` | dropped (empty update; `do_nothing`) | – | C12 | – |
| F36 | `func_80800034_chmumboskulls` | `decor::on_message` | message hook | C12 | fixed |
| F37 | `func_8080007C_chmumboskulls` | `set_model_of_variant(world, actor)` | private | C12 | preferred |
| F38 | `chexplodingchainlinks_entrypoint_0` | `exploding_chain_links::entry`/`info` | pub | C20 | fixed |
| – | `func_8080000C_chexplodingchainlinks` | dropped (empty first update; `do_nothing`) | – | C13 | – |
| F39 | `func_80800014_chexplodingchainlinks` | `exploding_chain_links::update` | hook | C13 | fixed |
| F40 | `func_80800034_chexplodingchainlinks` | `exploding_chain_links::draw` | draw hook | C13 | fixed |
| F41 | `func_80800070_chexplodingchainlinks` | `exploding_chain_links::on_message` | message hook | C13 | fixed |
| F42 | `func_8080010C_chexplodingchainlinks` | `dust(world, actor, point: &Vec3)` | private | C13 | preferred |
| F43 | `func_80800000_chlavaexplodbuild` | `hfp_stone_building::first_update` | hook | C14 | fixed |
| F44 | `func_80800048_chlavaexplodbuild` | `hfp_stone_building::update` | hook | C14 | fixed |
| F45 | `func_80800084_chlavaexplodbuild` | `hfp_stone_building::on_removal` | hook | C14 | fixed |
| F46 | `func_808000A8_chlavaexplodbuild` | `hfp_stone_building::on_message` | message hook | C15 | fixed |
| F47 | `func_80800138_chlavaexplodbuild` | `dust_ring(world, actor)` | private | C15 | preferred |
| F48 | `chlavaexplodbuild_entrypoint_0` | `hfp_stone_building::entry`/`info` | pub | C20 | fixed |
| F49 | `chfactoryposter_entrypoint_0` | `poster::entry`/`info` | pub | C20 | fixed |
| F50 | `func_8080000C_chfactoryposter` | `poster::first_update` | hook | C16 | fixed |
| F51 | `func_8080005C_chfactoryposter` | `poster::update` | hook | C16 | fixed |
| F52 | `func_80800000_chfactoryroofbits` | `roof_breakables::piece_first_update` | hook | C17 | fixed |
| F53 | `func_8080003C_chfactoryroofbits` | `roof_breakables::piece_on_message` | message hook | C17 | fixed |
| F54 | `func_808000D4_chfactoryroofbits` | `piece_destroyed(world, actor)` | private | C17 | preferred |
| F55 | `chfactoryroofbits_entrypoint_0`, `_1` | `piece_entry`/`piece_info`, `panel_entry`/`panel_info` | pub | C20 | fixed |
| F56 | `func_8080015C_chfactoryroofbits` | `panel_row(placement) -> Option<&'static RoofPanelRow>` (T3) | pub (row lookup) | C18 | preferred |
| F57 | `func_808001C0_chfactoryroofbits` | `place_panel(world, actor) -> bool` | private | C18 | preferred |
| F58 | `func_808003C4_chfactoryroofbits` | `roof_breakables::panel_first_update` | hook | C18 | fixed |
| F59 | `func_80800414_chfactoryroofbits` | `roof_breakables::panel_on_message` | message hook | C19 | fixed |
| F60 | `func_808005DC_chfactoryroofbits` | `roof_breakables::panel_draw` | draw hook | C19 | fixed |

The 62 originals: 59 rows above (two getters per row in F32, F55) plus
the three dropped.

## 6. The cut

| Module | File | Functions | C lines |
|---|---|---|---|
| `interactables::breakables` (library) | `breakables/mod.rs` | 0 (+3 NEW) | – |
| `interactables::code_chamber_door` | `code_chamber_door.rs` | 2 | 71 |
| `interactables::cracked_arch_wall` | `cracked_arch_wall.rs` | 2 | 78 |
| `interactables::talon_torpedo_wall` | `talon_torpedo_wall.rs` | 3 | 55 |
| `interactables::ufo_exterior_door` | `ufo_exterior_door.rs` | 2 | 73 |
| `interactables::cave_of_horrors_doors` | `cave_of_horrors_doors.rs` | 5 | 108 |
| `interactables::loggo_breakable` | `loggo_breakable.rs` | 3 | 89 (of 267) |
| `interactables::spiral_mountain_egg_grate` | `spiral_mountain_egg_grate.rs` | 3 | 82 |
| `interactables::talon_torpedo_boulder` | `talon_torpedo_boulder.rs` | 6 | 140 |
| `interactables::mumbo_skull::fake_wall` | `mumbo_skull/fake_wall.rs` | 6 | 122 |
| `interactables::mumbo_skull::decor` | `mumbo_skull/decor.rs` | 5 | 69 |
| `interactables::exploding_chain_links` | `exploding_chain_links.rs` | 6 | 92 |
| `interactables::breakables::hfp_stone_building` | `breakables/hfp_stone_building.rs` | 6 | 106 |
| `interactables::poster` | `poster.rs` | 3 | 62 |
| `interactables::roof_breakables` | `roof_breakables.rs` | 10 | 196 (of 412) |

The library is the parent of the stone building, as the mapping has it.

## 7. Idioms

- **The repeated steps (N-16, R-lib)** are F1 to F3; a member that
  differs in a step (the UFO door's burst with a target and a count, the
  roof panels' emitter, the stone building's shake) calls 4a's functions
  itself. Settings of the exploder stay one call per setter in each
  member: the members set different setters in different orders, and an
  options struct would enumerate the members (5-0 §10).
- **F2's rise is `Option<f32>`**: the members without a rise do not add
  0.0 (a −0.0 height stays −0.0).
- **The yaw passed as bits** (the float at actor offset 0x48 read as a
  32-bit integer, the egg grate,
  the roof piece): the float's bits travel in an integer register as the
  float would; the port passes the yaw.
- **Flag 0 of the fake wall** on other maps is `GameFlag(0)`, read and
  set as the original does (not `Option`: no test for "none" exists).
- **Timers, state:** no member here has a state machine of its own
  except the poster (state 1 only).

## 8. Names

`breakables` (`destroyed_exploder`, `explode_ahead`, `burst`,
`BreakSound`); `code_chamber_door`; `cracked_arch_wall`
(`broken_flag`); `talon_torpedo_wall`; `ufo_exterior_door`;
`cave_of_horrors_doors` (`door_flag`, `destroyed`); `loggo_breakable`;
`spiral_mountain_egg_grate`; `talon_torpedo_boulder` (`boulder_flag`,
`camera_shot`); `mumbo_skull::fake_wall` (`smashed_flag`, the second kind
`anchor`: it only zeroes its position); `mumbo_skull::decor`
(`set_model_of_variant`); `exploding_chain_links` (`dust`);
`hfp_stone_building` (`dust_ring`, `PLAYER_NEAR`); `poster` (`TORN`);
`roof_breakables` (`piece`, `panel`, `RoofPanel`, `RoofPanelRow`,
`panel_row`, `place_panel`, `piece_destroyed`). Messages: all are
constants of the catalogue `Message` (`actors::framework::messages`; P1-03:
one constant per number, no second home; §2 of U2..U5 use them): 4d L5's
`EXPLODED` (0x90), 4a group 1's `PRE_DRAW` (0x1F), 4d T1's
`TARGET_DETONATE` (0x05), `TARGET_STAND_POINT`, 4d L5's
`SKELETON_EXPLODED`, `DRAW_NOW`, `ACTIVATED`, `ICE_CHUNKS`, 4d T3's
`SMALL_ROAR_SHORT`, `SMALL_ROAR_LONG` (0x1D, 0x1E), 4a group 2's
`MAP_LOADED` (0x49, P1-02), and NEW `HIVE_BROKEN` (0x53, into the catalogue;
U4 adds it). The catalogue on main also has `SHOT` (0x40), `TOUCHED`
(0x3E) and `STRUCK` (0x3F). Messages 1 and 2 (`WOKEN`, `LEFT_BEHIND`, 5b-1's
provisional names) are module constants of `beehive::walking` (U4),
their only receiver here; sender: Bottles' revenge
(`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09).

## 9. For the specification and the adapter

- **Assembly checks:** C7's and C14's missing `return`s (the hooks'
  results are not read: first update, update); C13's dust gets an extra
  argument; C10's draw has no `return`.
- **Oracle trials:** each member broken once (`SHOT` or `TOUCHED`, then
  `EXPLODED` with a stub exploder); the UFO door touched by a player with
  another attack (nothing happens) and with attack 0x14; the cave door
  with variant 0x33 and 0x34 (the control lock); the egg grate with and
  without actor 0x51A; the fake wall on map 0x134, 0xEF and another;
  each roof panel's placement and one without a row; the roof panel hit
  by actor 0x15D, by another actor, by a marker without one; the poster
  with the player on either side.
- **Adapter:** the `…Data` records from the ROM (references, no values);
  `RoofPanel`'s words 4..6; the getters' descriptors as data (Q-5a3-7).

## 10. Considered and rejected

- **One parameterised breakable kind (an options struct per member):**
  the members differ in message, point, options, settings and order
  (5-0 §10; O7).
- **F3 for every burst:** the UFO door (target and count), the stone
  building (ring), the roof panels (emitter by attacker) and the
  detonator do not have F3's two statements; forcing them would reorder
  or add calls (O7).
- **`Option<GameFlag>` for the fake wall:** the C has no test for flag 0.
- **The roof panels' two switches kept as code:** 5-0 §6 lists them as
  rows; one table removes the duplicated case list.

## 11. Open questions

The group's questions are listed here once; the other units cite them.

- **Q-5a3-1 (against 4d L5 F16, C16).** `explode_at` reads three
  halfwords (the prop position of a marker), not an integer vector.
  Blocks: U4 C (crate), U5 C (cage). Options: (a) `&ShortVec3`;
  (b) 4d L5's `&IntVec3` with the callers widening. Recommended (a);
  assumed (a) (`ExploderWorld::explode_at_short` in the scratch).
  **Answered (2026-12-12, P2-31):** (a): 4d L5's
  `explode_at(source, &ShortVec3, options)` (the callee reads halfwords;
  wave-4 change: work item W-12); the scratch's method is `explode_at`.
- **Q-5a3-2 (U3, the dirt pile).** `take_item` tests nine records of
  eight; the ninth lies past the overlay's `.bss` end (`nm`: the records
  end at the overlay's last byte) and is read in normal play once all
  eight piles took theirs. Blocks: U3 C25. Options: (a) port panics +
  DEVIATIONS row (Q-5a1-13's rule) — it would panic in normal play;
  (b) the ninth record counts as "not taken" (0xA0F is then cleared only
  by `ACTIVATED`), DEVIATIONS row; (c) as "taken". Recommended: (b),
  confirmed by an oracle trial with all eight piles; assumed (b).
  **Answered (2026-12-12, P1-08):** (b): the ninth record counts as "not
  taken", with a DEVIATIONS row (a G finding) and the oracle trial; the
  neighbour is runtime memory past the overlay's `.bss`, which cannot be
  reproduced (unlike W4 OPUS P1-24's constant ROM content), so P1-25's
  form applies (`bill_drill.md` C23, §9).
- **Q-5a3-3 (P2-18, Q-5a2-5).** Message names: 0x90 `EXPLODED` (4d L5,
  5b-2) against 5a-2's `SHATTER`; 0x1F `PRE_DRAW` (5a-2) against 4d L5's
  `POSE`; NEW 0x53 `HIVE_BROKEN`; 0x1D/0x1E as 4d T3 N4
  (`SMALL_ROAR_SHORT`/`SMALL_ROAR_LONG`, the sender's names);
  0x05 `TARGET_DETONATE` (4d T1) also for the lagoon wall and the chain
  links. Blocks: none (names). Recommended: the sender's name (4d L5's
  `EXPLODED`; `PRE_DRAW` as Q-5a2-5), one constant per number in stage
  F's `Message`; assumed so.
  **Answered (2026-12-12, P1-03):** as recommended: 0x90 4d L5's
  `EXPLODED` (not `SHATTER`), 0x1F 4a group 1's `PRE_DRAW` (not `POSE`),
  0x1D/0x1E 4d T3's, 0x05 4d T1's `TARGET_DETONATE`, NEW 0x53
  `HIVE_BROKEN` in stage F's `Message`; messages 1 and 2 stay the walking
  hive's provisional module constants (P4-09).
- **Q-5a3-4 (against 4a §4.2, 5-0 D1).** Bits without a neutral
  accessor: lifecycle 19 (ice cube), 24 (written on the ice cube's
  captive), 29 (walking hive; 4a §4.2 calls 29/28..27 "joy"); behaviour
  20 (the blob shadow, saved and restored by the ice cube); presentation
  2 (both hives), 3 (the plate's bolt), 18 cleared (the roar grill; g1
  has only the test-and-set); territory 0 (the static hive), 17 (the
  crate's content). Blocks: U2..U5 views. Options: (a) one neutral
  accessor per field (D1), private views per kind; (b) raw word access in
  the kinds. Recommended (a); assumed (a) (`ActorBits` stand-in).
  **Answered (2026-12-12, P1-17):** (a): one neutral accessor per field,
  named by position in 4a's flag table (stage F's words); each kind
  wraps a private view (wave-4 change: work item W-3).
  *On main (plan check 2026-12-19):* named are lifecycle 16 `visible`,
  19 and 20 under the waterfall's and the ambient kinds' names (PS-1
  renames them `kind_latch_2`, `kind_latch`; provisional, D-W5-8), 29
  `player_driven`;
  behaviour 5 `marker_fixed`, 20 `has_blob_shadow`; presentation 3
  `bounces`, 18 `kind_latch` (+ `Actor::take_presentation_latch`);
  territory 0 `sounds_are_positional`, 15..10 `kind_state`, 17
  `cutscene_only`; the fields +0x3C `Actor::partner`, +0x5F
  `Actor::loop_sound`. Not on main: lifecycle 24, presentation 2,
  presentation 23..20, ids 8..0 (K0c adds it), the marker's bit 13
  (PC_5a-3 §5).
- **Q-5a3-5 (DEMAND on 4d L5).** The TNT targets aim their debris at the
  exploder's centre (its local block). Options: (a)
  `EffectsWorld::exploder_centre(exploder) -> Vec3`; (b) the exploder's
  local type public and read through `kind::local`. Recommended (a).
  **Answered (2026-12-12, P2-31):** (a): 4d L5's
  `exploder_centre(exploder) -> Vec3` (wave-4 change: work item W-12).
  *On main (plan check 2026-12-19):* W-12 made `explode_at` with
  `&ShortVec3`, not `exploder_centre`; the local block is public as
  `subsystems::effects::exploder::kind::ExploderLocal` (`read(actor)
  .centre`), which U2 uses (PC_5a-3 §4, §5).
- **Q-5a3-6 (against 4a g2 F63, `DeferredCalls`).** The reward boulder
  defers `chbaddiesetup_entrypoint_9` with four words (id, the float bits
  of a point); the crate defers its own `chcrate_entrypoint_3` with five
  integers. Options: (a) 4a's hook-and-words form; 4a adds the hook form
  of `spawn_bounced` (DEMAND); the crate's hook decodes its words;
  (b) a typed enum of deferred calls in 4a. Recommended (a).
  **Answered (2026-12-12, P2-25):** (a): the hook-and-words form with a
  words-form `spawn_bounced` in 4a group 2 (wave-4 change: work item
  W-7); the crate's `spawn_content` decodes its words.
  *On main (plan check 2026-12-19):* the queue is
  `DeferredCalls::push(hook, words)`; `deferred::spawn_bounced` takes a
  `SpawnAt`, no words-form hook exists (W-7 not made; PC_5a-3 §5).
- **Q-5a3-7 (P2-168, P4-18, as Q-5a2-4).** Word 15 of the descriptors of
  the cave doors, the fake wall, the lagoon rubble (`_bsbtrot_entrypoint_8`
  or `_10`), the boulders (3), the crates (3) and Loggo's breakable
  (`_bsbabykaz_entrypoint_11`) is the flag word, a value. Recommended:
  a value, no call, no `PlayerStatesWorld` method; assumed so.
  **Settled (2026-12-12, P3-11):** covered by W4 P2-168 (as Q-5a2-4):
  the descriptor owners decide the slot; the word is a value.
- **Q-5a3-8 (U3, the plate's fall).** With no floor hit the C compares
  with an unset stack value. Options: (a) no landing that frame,
  DEVIATIONS row; (b) panic. Recommended (a); assumed (a).
  **Answered (2026-12-12, P1-09):** (a): no landing that frame and a
  DEVIATIONS row (the path is reachable, the stack value cannot be
  derived; `bill_drill.md` C11, §9).
- **Q-5a3-9 (O5, Q-5-9 (a)).** Variant domains narrowed to the tables'
  rows: skull decor (4), the detonator's blockage shots (4), the crate's
  contents (0x33..0x3B), the ice cube's capture rows (17), the dirt
  pile's item rows (8). Evidence: the placements. A read past the table
  panics (DEVIATIONS row, D1's rule). Recommended: narrow as Q-5-9 (a).
  **Answered (2026-12-12, P2-09):** accepted with the O5 statement: the
  variants are placement values, so the evidence is the placement walk
  of the ROM (Q-5-9) for each of the five tables; a read past a table
  panics with a DEVIATIONS row.
- **Q-5a3-10 (against 4d L7 / 4a, the prop's value 12).** The reward
  boulder stores `gspropctrl_entrypoint_12`'s value (5a-2's `prop_yaw`)
  in ids bits 8..0 and uses it as the collectible's index. Recommended:
  the owner names it neutrally (`prop_value`) or documents both uses.
  **Answered (2026-12-12, P2-31):** 4d L7 names the prop's value 12
  neutrally, `prop_value` (wave-4 change: work item W-13).
  *On main (plan check 2026-12-19):* the value is
  `NodeParameter::high()` (`gspropctrl_entrypoint_12`, bits 31..23 of
  the node's word +0x0C); U3 uses that name.
- **Q-5a3-11 (DEMAND on 4a g3, the route block).** The walking hive
  copies the route's halfword +6 into its word +0xC and reads that word
  as a float. Recommended: 4a g3 names both fields; the word stays bits
  (`float_of_word`, Q-5-4).
  **Answered (2026-12-12, P2-24):** 4a group 3 names the route block's
  two fields in its block, (P) until its plan check; 4a's names win
  where it has them (wave-4 change: work item W-6); the word stays bits.
  *On main (plan check 2026-12-19):* the block is `kit::route::SteerResult`
  (+0x00 `obstacle_position`, +0x06 `block`, +0x08 `obstacle`); the word
  +0xC is the hive's copy of `block`, passed as `turn_after_step`'s
  `SteerBlock` (no float is read).
- **Q-5a3-12 (DEMAND on 4c).** `func_8008FAC8` (→ `func_800F4D74`) has
  no name in 4c; the cage calls it with a point and three floats.
  Recommended: 4c names it; the scratch has `PlayerMore::set_talk_cylinder`.
  **Answered (2026-12-12, P2-28):** `set_talk_cylinder` (P) goes into
  4c's block; 4c's name wins at its plan check (wave-4 change: work item
  W-10).
  *On main (plan check 2026-12-19):* 4c's name is
  `PlayerWorld::main_player_push_out_of_centred_box(centre, half_x,
  half_y, half_z)` (`func_8008FAC8` → `func_800F4D74`); U5 uses it.

## 12. Checks

- [x] The C of every function was read in full; every function appears
      once in the table (62: 59 ported, 3 dropped).
- [x] The contract table is complete; stop points and wraps filled.
- [x] Thresholds: the UFO door's attack, the cave doors' variant 0x34,
      the poster's x (band: equal x does not tear); in §9.
- [x] Tables: the shot rows, the skull models (O14, references).
- [x] Closed sets: `BreakSound` (O2); flags and none-values (O4: the
      boulder's flag and shot are `Option`, one test each; flag 0 kept).
- [x] No `&mut` output (O6); no stop-point exception.
- [x] No duplicate type: grepped the snapshot (`bt-game-core`,
      `bt-game-content`) and the round-1 scratch crates for
      `BreakSound`, `RoofPanel`, `explode_ahead`.
- [x] One representation per concept (the yaw, the flags).
- [x] No original over 80 lines in this unit; no signature over seven
      parameters.
- [x] Repeated blocks: F1..F3 (O7 checked per call site).
- [x] Names: no positional names; §8.
- [x] Initialised data named as ROM content, no values.
- [x] No bodies, formulas, quoted C.
- [x] Decisions have ids; rejected forms in §10.
- [x] Questions with options and recommendations.
- [x] Declarations compile (`cargo check`, 0 errors, 0 warnings).

## Group report (5a-3: breakables)

**Status: done.** Five unit plans in `claude-workspace/wave5/plans/5a-3/`,
declarations in `workers/p5/g5a3` (crate `plan_5a_3`; the target crate is
`bt-game-content`); `cargo check` clean (0 errors, 0 warnings) against the
snapshot `workers/p4a/port/crates` (af49620). 192 functions planned (+5
NEW library helpers), 5,119 lines of C. 12 open questions, Q-5a3-1 to
Q-5a3-12 (listed once, in §11 of this file).

### Per unit

| Unit | Plan | Planned | Merged | Split | Deferred | Dropped | O6 / O7 exceptions | Questions | Compiled |
|---|---|---|---|---|---|---|---|---|---|
| U1 | `breakables.md` | 62 (+3 NEW: `destroyed_exploder`, `explode_ahead`, `burst`, N-16) | 0 | 0 | 0 | 3 (the empty first updates of the Talon Torpedo wall and the chain links; the skull decor's empty update) | none | Q-5a3-3, -7, -9 | yes |
| U2 | `tnt.md` | 26 (+1 NEW: `fuse_burnt`) | 1 (`func_80800380` into `debris_bursts` with `func_808003C0`) | 0 | 0 | 1 (the hut's empty first update) | none | (Q-5a3-3, -4, -5, -9) | yes |
| U3 | `bill_drill.md` | 38 (+1 NEW: `skeleton_dust`) | 0 | 0 | 0 | 0 | none | Q-5a3-2, -8, -10 (and -4, -6, -7, -9) | yes |
| U4 | `crate_and_beehives.md` | 24 (+1 NEW: `beehive::drop_point`) | 0 | 0 | 0 | 1 (the walking hive's empty removal hook) | none | Q-5a3-1, -11 (and -3, -4, -6, -7, -9) | yes |
| U5 | `scene_breakables.md` | 42 | 0 | 0 | 0 | 0 | none | Q-5a3-12 (and -1, -3, -4, -7, -9) | yes |

One line per question (all answered 2026-12-12; the decisions stand in
§11 above):

- **Q-5a3-1** (U4, U5; against 4d L5 F16): `explode_at` reads the marker's prop position (three halfwords); recommended `&ShortVec3`.
- **Q-5a3-2** (U3): the dirt pile's `take_item` tests a ninth record past the `.bss` end in normal play; recommended (b) "not taken", DEVIATIONS row, oracle trial.
- **Q-5a3-3** (all; P2-18, against 5a-2 Q-5a2-5): message names; 0x90 `EXPLODED` (4d L5, 5b-2) against 5a-2's `SHATTER`; 0x1F `PRE_DRAW`; 0x1D/0x1E 4d T3's `SMALL_ROAR_SHORT`/`_LONG`; NEW 0x53 `HIVE_BROKEN`.
- **Q-5a3-4** (U2..U5; against 4a §4.2, 5-0 D1): actor bits without a neutral accessor (lifecycle 19, 24, 29; behaviour 20; presentation 2, 3, 18, 23..20; territory 0, 17); recommended neutral accessors.
- **Q-5a3-5** (U2; DEMAND on 4d L5): `exploder_centre(exploder) -> Vec3` for the TNT targets' debris.
- **Q-5a3-6** (U3, U4; against 4a g2 F63): deferred calls in the hook-and-words form; DEMAND: a words-form hook of `spawn_bounced`.
- **Q-5a3-7** (U1, U3..U5; P2-168, P4-18, as Q-5a2-4): descriptor word 15 (`_bsbtrot_entrypoint_8`/`_10`, `_bsbabykaz_entrypoint_11`) is the flag word, a value.
- **Q-5a3-8** (U3): the plate's fall without a floor hit compares with an unset value; recommended "no landing" plus a DEVIATIONS row.
- **Q-5a3-9** (U1..U5; O5, Q-5-9 (a)): variant domains narrowed to the tables' rows (skull models, blockage shots, crate contents, ice-cube rows, pile items).
- **Q-5a3-10** (U3; to the owner of `gspropctrl_entrypoint_12`): the prop value used as a collectible index; recommended a neutral name.
- **Q-5a3-11** (U4; DEMAND on 4a g3): the route block's halfword +6 and word +0xC (read as a float) need field names.
- **Q-5a3-12** (U5; DEMAND on 4c): a name for `func_800F4D74` (behind `func_8008FAC8`, the cage's talk cylinder).

Not checked, per unit: the assembly checks and oracle trials each
plan's §9 lists (the spec author's work); the D1 panics' DEVIATIONS rows
are named, not written. U3: the dirt pile's ninth record (Q-5a3-2) is
taken from the overlay's symbol layout, not from a run.

### Per group

- **Shared types:** the library `interactables::breakables`
  (`BreakSound`, `destroyed_exploder`, `explode_ahead`, `burst`,
  `skeleton_dust`; the `messages` list) and the bundle
  `BreakablesWorld`, which `BillDrillWorld`, `CratesAndHivesWorld` and
  `SceneBreakablesWorld` extend (K3); `tnt::detonator::link_target`
  (the three TNT targets); `beehive::drop_point` (both hives).
  `Content.interactables` gains one field per module with ROM content or
  variables: `code_chamber_door`, `cracked_arch_wall`,
  `talon_torpedo_wall`, `ufo_exterior_door`, `cave_of_horrors_doors`,
  `spiral_mountain_egg_grate`, `talon_torpedo_boulder`,
  `mumbo_skull_fake_wall`, `mumbo_skull_decor`, `exploding_chain_links`,
  `hfp_stone_building`, `poster`, `roof_breakables`, `tnt_detonator`,
  `tnt_targets`, `bill_drill_boulder`, `bill_drill_plate`, `dirt_pile`
  (with the shuffle records), `heggy_split_up_cover`, `crates`,
  `beehive`, `walking_beehive`, `ice_cube`, `canary_mary_cage`,
  `lagoon_inn_blocked_wall`, `gold_snakehead`, `roar_grill` (K6; the
  coordinator merges them with the other groups' fields).
- **Questions against the interface plan and the written plans:**
  Q-5a3-4 (5-0 D1), Q-5a3-9 (5-0 Q-5-9 (a), applied as recommended),
  Q-5a3-3 (5a-2 Q-5a2-5), Q-5a3-7 (5a-2 Q-5a2-4, P2-168); against wave 4:
  Q-5a3-1, -5 (4d L5), Q-5a3-6, -11 (4a), Q-5a3-12 (4c), Q-5a3-10.
  N-16 applied: the library's helpers are R-lib; no family here is
  R-param (the members' message statements differ). The mapping's
  `interactables::crate` is `interactables::crates` (`crate` is a Rust
  keyword); the mine cell door keeps `interactables::tnt_demolition`.
- **The cut** (module: functions, C lines):

| Unit | Module | Functions | C lines |
|---|---|---|---|
| U1 | `interactables::breakables` (library) | 0 (+3 NEW) | – |
| U1 | `interactables::code_chamber_door` | 2 | 71 |
| U1 | `interactables::cracked_arch_wall` | 2 | 78 |
| U1 | `interactables::talon_torpedo_wall` | 3 | 55 |
| U1 | `interactables::ufo_exterior_door` | 2 | 73 |
| U1 | `interactables::cave_of_horrors_doors` | 5 | 108 |
| U1 | `interactables::loggo_breakable` | 3 | 89 (of 267) |
| U1 | `interactables::spiral_mountain_egg_grate` | 3 | 82 |
| U1 | `interactables::talon_torpedo_boulder` | 6 | 140 |
| U1 | `interactables::mumbo_skull::fake_wall` | 6 | 122 |
| U1 | `interactables::mumbo_skull::decor` | 5 | 69 |
| U1 | `interactables::exploding_chain_links` | 6 | 92 |
| U1 | `interactables::breakables::hfp_stone_building` | 6 | 106 |
| U1 | `interactables::poster` | 3 | 62 |
| U1 | `interactables::roof_breakables` | 10 | 196 (of 412) |
| U2 | `interactables::tnt::detonator` | 11 | 273 |
| U2 | `interactables::tnt::targets` | 11 | 219 |
| U2 | `interactables::tnt_demolition::mine_cell_door` | 4 | 96 |
| U3 | `interactables::bill_drill_boulder` | 8 | 277 |
| U3 | `interactables::bill_drill_plate` | 19 | 595 |
| U3 | `interactables::dirt_pile` | 8 | 321 |
| U3 | `interactables::heggy_split_up_cover` | 3 | 135 (of 720) |
| U4 | `interactables::crates` | 9 | 253 |
| U4 | `interactables::beehive` | 6 | 149 |
| U4 | `interactables::beehive::walking` | 9 | 364 |
| U5 | `interactables::ice_cube` | 14 | 378 |
| U5 | `interactables::canary_mary_cage` | 7 | 206 |
| U5 | `interactables::lagoon_inn_blocked_wall` | 7 | 198 |
| U5 | `interactables::gold_snakehead` | 10 | 222 |
| U5 | `interactables::roar_grill` | 4 | 90 |

  Sum: 192 functions, 5,119 lines (U1 62/1,343, U2 26/588, U3 38/1,328,
  U4 24/766, U5 42/1,094).

- **Documents read in full:** `planner_brief.md` (below its first
  `---`), `group_5a_3.md`, `group_b3_common.md`; stage F's record
  (`wave4/STAGE_F_RECORD.md`); the interface plan
  (`wave5/plans/INTERFACE.md`); `docs/ARCHITECTURE.md` (the families'
  patterns and the decision log), `docs/PORTING_GUIDE.md` §3, §6 to §8,
  `docs/VERIFICATION.md` §3, §4, `REVIEW_CRITERIA.md` §4, §5;
  `wave4/QUESTIONS_W4_W5.md`; 4a's `INTERFACE.md`; 4d L5
  `exploders.md` and its scratch stand-ins; the round-1 plans of 5a-2
  (`switch.md`, `small_triggers.md`) and the stand-ins of 5a-1, 5a-2 and
  5a-5 in their scratch crates; the mapping entries of every TU part
  (summary, evidence, rust_notes, open_questions, asm_review); all 30 TU
  parts of the group in full (the three shared TUs whole), with the
  callers of the shared entry points (the detonator's link, the chain
  links' message, the crate's deferred spawn).
- **Not done / to note:**
  - The dossiers were not opened separately (there are none for
    `bt_game`; the mapping entries were read); the RULES ids were taken
    as PORTING_GUIDE and ARCHITECTURE quote them, not looked up one by
    one. `types.toml` holds only C-local helper structs of these TUs
    (`BHState`, `BH78`, `BHBits`, `GoldSnakeCollisionMarker961`); the
    names were checked against the snapshot's crates, the wave-4/5
    plans and the other scratch crates (no clash).
  - The plans total about 1,200 lines for 5,119 lines of C (about 1/4,
    not 1/10): the contract tables carry the call order of the many
    small hooks, which O7 makes load-bearing.
  - The ice cube's states (2..8) are left for the porter to name (N12,
    `scene_breakables.md` §4).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, PS-2.
- **Q-PC3-4 (D-W5-19).** M1, M5 and M7 are added by PS-2, not by this unit: `SoundWorld::play_sound_script`, `ViewWorld::current_view_rotation`, `ModelRenderWorld::set_extra_scale`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
