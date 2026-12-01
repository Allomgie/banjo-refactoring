## Findings: bt_game_core (wave 4d, step 4d-0: the shared declarations)

4d-0 ports no original function. It declares what more than one of the 132 units after it needs (INTERFACE §13,
"The steps", 1), so that those units add only their own files: the records T17 to T24, every 4d root file with the
submodule lines of its units' files, and the §5.2 service traits with their methods. What has a body (one
comparison, two constants) has a unit test and a mutation check.

Verification: no new oracle test. The committed oracle tests stay at 0 mismatches (the final gate). Two existing
adapters changed in behaviour-neutral ways (`PlayerStatesWorld::jump_scratch_word`, below) and were run on their
own: `actors_player_queries_rest` (ticket w3-o0001, 39 entry lines, 0 mismatches) and
`actors_player_lifecycle_player` (w3-o0002, 13 entry lines, 0 mismatches): 2 oracle runs. `cargo doc` with
warnings as errors, `clippy -D warnings` (crate), `cargo fmt --check`, `lint_port.py`, `check_mapping.py tree`
(0 problems), `coverage` and `deferred` are clean.

### Stages

All four are complete; each compiles on its own. 1: the records T17 to T24 and the owner types the traits name
(§4.4, §4.5). 2: the module skeleton (328 new files). 3: the service traits (219 new methods, all required) with the
unreached stubs of the test worlds. 4: the names across groups (below).

### Declarations by file

**Records (stage 1), each in its owner's module** (the fields and the methods are the owner's; shells only,
no `todo!()` on main, as in 4c's K0-D):

| Record | File | Plan | What happened |
|---|---|---|---|
| T17 `Zoombox`, `TextRef` | `subsystems/dialog/zoombox/record.rs` | `l3/zoombox.md` | 4b's provisional `Zoombox {}` moved here; `dialog.rs` re-exports it; `TextRef` (block, offset) declared |
| T18 `OptionMenu` | `subsystems/ui/option_menu.rs` | `l4/option_menu.md` | shell |
| T19 `SplineFollower` | `subsystems/paths/spline_follower.rs` | `l8/spline_follower.md` | shell |
| T20 `TimedSpline` | `subsystems/paths/timed_spline.rs` | `l8/timed_spline.md` | shell |
| T21 `MagicEffect` | `subsystems/effects/mumbo_magic/effect.rs` | `l5/mumbo_magic.md` | shell; `mumbo_magic.rs` re-exports it |
| T22 `Homing` | `subsystems/combat/homing.rs` | `l9/homing.md` | 4c's `Homing` (eggs/common.rs) moved here with the fields of §4.4; `link` is 4a's `TrackedActor` (it was `Option<MarkerId>`; nothing read it) |
| T23 `StepSounds<W>`, `StepHook<W>`, `StepSurface` | `subsystems/effects/footsteps.rs` | `l5/footsteps.md` | 4c's stand-in moved here with 4c's fields; `actors/player/effects/footsteps.rs` re-exports (see "Names across groups") |
| T24 `HitMatch(pub i32)`, `NO_ROW` = -1, `NO_RULE` = -2 | `subsystems/combat/hit_table.rs` | `l9/combat.md` | 4a's provisional type moved here; `framework/handlers.rs` re-exports it; the two constants have a unit test |

**Owner types the traits name** (shells with the scratch crate's shape; the owner renames or fills them; none had
a home on main): `PodFlags`, `PodCameraKind`, `PodReply` (`subsystems/camera/pod.rs`, L1 `pod.md`); `VoiceMode`,
`ZoomboxListener` (`subsystems/dialog/zoombox.rs`, L3); `OptionEvent`, `OptionMenuHook<W>`
(`subsystems/ui/option_menu.rs`, L4); `IntroPlacement` (`subsystems/ui/intro_text.rs`, L4); `TintStrength`
(`mumbo_magic/effect.rs`, L5); `MapMeshEffectKinds`, `MapEffectIndex` (`world/mesh_fx/registry.rs`, L6);
`ExitCondition` (`world/transit/map_exits.rs`, L8); `KeyFlags` (`subsystems/paths/timed_spline.rs`, L8). Already
on main and used as they are: `FirstPersonState`, `Portrait`, `ZoomboxStatus` (4b), `MeshEffectHost`,
`ControllerEffect`, `MeshGroupsRef`, `VertexEffects`, `TrackedActor`, `IntRgb`, `AssetData`, `FootstepSound`. The
§4.5 placeholders (`unknown_…` fields) are the owners' (their units rename them); nothing is declared for them here.

**Module skeleton (stage 2).** 328 new files, 318 of them the leaf files of the units (each with a module doc of
two sentences that names the plan or group that fills it) and 10 roots that exist only as parents
(`actors/hazards.rs`, `actors/player/states/banjo.rs`, `actors/transformations/mumbo/{spells,states}.rs`,
`actors/transformations/trex.rs`, `subsystems/camera/modes.rs`, `subsystems/cutscene/intro.rs`,
`subsystems/effects/{lights,water}.rs`, `world/props.rs`). The `pub mod` lines were added to 59 root files
(30 existing, 29 new); an existing contiguous block was rewritten as the sorted union. The set is the 302 mapping
modules of INTERFACE §3.2 (292 had no file) plus the child files the plans' §6 name below a mapped module
(`dialog/exec/{script,phases,start,frame}`, `dialog/zoombox/{record,frame,voice,draw,tables}`,
`ui/option_menu/boxes`, `ui/pause_menu/{totals,header}`, `combat/freeze/{block,chunks,chunks_build}`,
`effects/fire/{fire,limiter,flamer}`, `effects/mumbo_magic/{effect,spell_bag}`,
`talon_trot/{movement,situations,shoes}`, `golden_goliath/statue`, `trex/states/{large,small}`). The generator
and the list are in `workers/w3/scripts` (`gen_skeleton.py`, `apply_skeleton.py`, `skeleton_files.json`). Roots
with the number of submodule lines they received:

- `actors.rs`: 1
- `actors/hazards.rs`: 1
- `actors/player/states.rs`: 46
- `actors/player/states/banjo.rs`: 6
- `actors/player/states/drone.rs`: 12
- `actors/player/states/first_person.rs`: 5
- `actors/player/states/kazooie.rs`: 19
- `actors/player/states/swim_underwater.rs`: 15
- `actors/player/states/talon_trot.rs`: 3
- `actors/transformations.rs`: 3
- `actors/transformations/bee.rs`: 2
- `actors/transformations/bee/states.rs`: 2
- `actors/transformations/clockwork_kazooie.rs`: 1
- `actors/transformations/detonator.rs`: 1
- `actors/transformations/golden_goliath.rs`: 1
- `actors/transformations/mumbo.rs`: 2
- `actors/transformations/mumbo/spells.rs`: 1
- `actors/transformations/mumbo/states.rs`: 14
- `actors/transformations/submarine.rs`: 3
- `actors/transformations/trex.rs`: 1
- `actors/transformations/trex/states.rs`: 2
- `actors/transformations/van.rs`: 2
- `actors/transformations/washing_machine.rs`: 2
- `actors/transformations/washing_machine/states.rs`: 11
- `subsystems/camera.rs`: 7
- `subsystems/camera/modes.rs`: 23
- `subsystems/camera/pod.rs`: 3
- `subsystems/cheats.rs`: 2
- `subsystems/combat.rs`: 3
- `subsystems/combat/freeze.rs`: 3
- `subsystems/cutscene.rs`: 7
- `subsystems/cutscene/credits.rs`: 1
- `subsystems/cutscene/intro.rs`: 5
- `subsystems/dialog.rs`: 6
- `subsystems/dialog/exec.rs`: 4
- `subsystems/dialog/zoombox.rs`: 5
- `subsystems/effects.rs`: 19
- `subsystems/effects/exploder.rs`: 1
- `subsystems/effects/fire.rs`: 4
- `subsystems/effects/lights.rs`: 3
- `subsystems/effects/mumbo_magic.rs`: 2
- `subsystems/effects/water.rs`: 4
- `subsystems/paths.rs`: 6
- `subsystems/physics.rs`: 3
- `subsystems/progress.rs`: 7
- `subsystems/ui.rs`: 6
- `subsystems/ui/infobar.rs`: 2
- `subsystems/ui/option_menu.rs`: 1
- `subsystems/ui/pause_menu.rs`: 2
- `world.rs`: 1
- `world/manager.rs`: 5
- `world/mesh_fx.rs`: 14
- `world/mesh_fx/vp.rs`: 5
- `world/props.rs`: 1
- `world/scene.rs`: 5
- `world/spatial.rs`: 5
- `world/transit.rs`: 5
- `world/transit/chuffy.rs`: 1
- `world/triggers.rs`: 1

The files, with the plan that fills each (a plan id, or the group when no single plan could be matched by its
title; a root has none):

| File | Plan | TU |
|---|---|---|
| `actors/hazards.rs` | root |  |
| `actors/hazards/gas_fog.rs` | l9/gas_fog.md | ch/fog.c |
| `actors/player/states/banjo.rs` | root |  |
| `actors/player/states/banjo/flip.rs` | group S4 | bs/ban/bflip.c |
| `actors/player/states/banjo/pack_whack.rs` | group S4 | bs/ban/packwhack.c |
| `actors/player/states/banjo/sack_pack.rs` | s4/sack_pack.md | bs/ban/sack.c |
| `actors/player/states/banjo/shack_pack.rs` | group S4 | bs/ban/shack.c |
| `actors/player/states/banjo/snooze_pack.rs` | group S4 | bs/ban/snooze.c |
| `actors/player/states/banjo/swim.rs` | s3/swim.md | bs/ban/swim.c |
| `actors/player/states/beak_barge.rs` | group S2 | bs/bbarge.c |
| `actors/player/states/beak_buster.rs` | group S2 | bs/bbuster.c |
| `actors/player/states/bill_drill.rs` | group S2 | bs/bbilldrill.c |
| `actors/player/states/breegull_bash.rs` | group S2 | bs/breegullbash.c |
| `actors/player/states/carry.rs` | group S2 | bs/carry.c |
| `actors/player/states/choke_die.rs` | s1/drone.md | bs/chokedie.c |
| `actors/player/states/claw_swipe.rs` | group S2 | bs/claw.c |
| `actors/player/states/climb.rs` | s1/drone.md | bs/climb.c |
| `actors/player/states/crash_out.rs` | s1/drone.md | bs/crashout.c |
| `actors/player/states/crouch.rs` | group S2 | bs/crouch.c |
| `actors/player/states/die.rs` | s1/die.md | ba/sudie.c |
| `actors/player/states/drone.rs` | s1/drone.md | bs/drone.c |
| `actors/player/states/drone/bitten.rs` | group S1 | bs/drone/bitten.c |
| `actors/player/states/drone/bubbled.rs` | group S1 | bs/drone/bubbled.c |
| `actors/player/states/drone/fall_die.rs` | group S1 | bs/drone/falldie.c |
| `actors/player/states/drone/fired.rs` | group S1 | bs/drone/fired.c |
| `actors/player/states/drone/goto.rs` | group S1 | bs/drone/goto.c |
| `actors/player/states/drone/jump.rs` | s1/jump.md | bs/drone/jump.c |
| `actors/player/states/drone/look.rs` | group S1 | bs/drone/look.c |
| `actors/player/states/drone/slide.rs` | group S1 | bs/drone/slide.c |
| `actors/player/states/drone/suck_under.rs` | group S1 | bs/drone/suckunder.c |
| `actors/player/states/drone/transform.rs` | group S1 | bs/drone/xform.c |
| `actors/player/states/drone/vanish.rs` | group S1 | bs/drone/vanish.c |
| `actors/player/states/drone/wait_clockwork_kazooie.rs` | group S1 | bs/drone/waitbabykaz.c |
| `actors/player/states/egg_ass.rs` | group S2 | bs/beggass.c |
| `actors/player/states/egg_head.rs` | group S2 | bs/begghead.c |
| `actors/player/states/feathery_flap.rs` | group S2 | bs/bflap.c |
| `actors/player/states/first_person.rs` | s5/first_person.md | bs/firstp.c |
| `actors/player/states/first_person/aim.rs` | s5/aim.md | bs/firstp.c |
| `actors/player/states/first_person/camera.rs` | s5/camera.md | bs/firstp.c |
| `actors/player/states/first_person/combat.rs` | s5/combat.md | bs/firstp.c |
| `actors/player/states/first_person/movement.rs` | s5/movement.md | bs/firstp.c |
| `actors/player/states/first_person/viewmodel.rs` | s5/viewmodel.md | bs/firstp.c |
| `actors/player/states/flamethrower.rs` | group S2 | bs/bkflamethrower.c |
| `actors/player/states/flap_flip.rs` | group S2 | bs/bflip.c |
| `actors/player/states/fly.rs` | s3/kazooie_fly.md | bs/bfly.c |
| `actors/player/states/jiggy_dance.rs` | group S2 | bs/jig.c |
| `actors/player/states/jump.rs` | s1/jump.md | bs/jump.c |
| `actors/player/states/kazooie.rs` | s4/talon_torpedo.md | bs/kaz.c |
| `actors/player/states/kazooie/claw_clamber_boots.rs` | group S4 | bs/kaz/shoessuckspline.c |
| `actors/player/states/kazooie/crouch.rs` | group S2 | bs/kaz/crouch.c |
| `actors/player/states/kazooie/die.rs` | group S4 | bs/kaz/die.c |
| `actors/player/states/kazooie/egg_fire.rs` | group S2 | bs/kaz/eggass.c |
| `actors/player/states/kazooie/feathery_flap.rs` | group S4 | bs/kaz/spring.c |
| `actors/player/states/kazooie/flamethrower.rs` | group S2 | bs/kaz/flamethrower.c |
| `actors/player/states/kazooie/fly.rs` | s3/kazooie_fly.md | bs/kaz/fly.c |
| `actors/player/states/kazooie/glide.rs` | s3/kazooie_glide.md | bs/kaz/glide.c |
| `actors/player/states/kazooie/hatch.rs` | group S4 | bs/kaz/hatch.c |
| `actors/player/states/kazooie/idle.rs` | group S4 | bs/kaz/still.c |
| `actors/player/states/kazooie/jump.rs` | group S4 | bs/kaz/jump.c |
| `actors/player/states/kazooie/leg_spring.rs` | group S4 | bs/kaz/shock.c |
| `actors/player/states/kazooie/ow.rs` | group S4 | bs/kaz/ow.c |
| `actors/player/states/kazooie/springy_step_shoes.rs` | group S4 | bs/kaz/shoesspringjump.c |
| `actors/player/states/kazooie/swim.rs` | s3/swim.md | bs/kaz/paddle.c |
| `actors/player/states/kazooie/talon_torpedo.rs` | s4/talon_torpedo.md | bs/kaz/torpedo.c |
| `actors/player/states/kazooie/wading_boots.rs` | s3/wading_boots.md | bs/kaz/stilt.c |
| `actors/player/states/kazooie/walk.rs` | group S4 | bs/kaz/move.c |
| `actors/player/states/kazooie/wing_whack.rs` | group S4 | bs/kaz/wingwhack.c |
| `actors/player/states/ledge_hang.rs` | s1/drone.md | bs/ledge.c |
| `actors/player/states/ow.rs` | group S1 | bs/ow.c |
| `actors/player/states/rat_a_tat_rap.rs` | group S2 | bs/bpeck.c |
| `actors/player/states/rebound.rs` | group S1 | bs/rebound.c |
| `actors/player/states/rest.rs` | s1/drone.md | bs/rest.c |
| `actors/player/states/ride.rs` | group S2 | bs/ride.c |
| `actors/player/states/shock_jump.rs` | group S2 | bs/hock.c |
| `actors/player/states/silo_wait.rs` | group S2 | bs/silowait.c |
| `actors/player/states/splat.rs` | group S1 | bs/splat.c |
| `actors/player/states/split_up.rs` | group S2 | bs/splitup.c |
| `actors/player/states/stand.rs` | s1/stand.md | bs/stand.c |
| `actors/player/states/swim.rs` | s3/swim_underwater.md | bs/swim.c |
| `actors/player/states/swim_underwater.rs` | s3/swim_underwater.md | bs/wim.c |
| `actors/player/states/swim_underwater/bounce.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/dive.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/drone.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/drown.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/fast.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/glide.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/hurt.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/idle.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/locked.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/paddle.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/plunge.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/pose.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/spin.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/split_up.rs` | group S3 | bs/wim.c |
| `actors/player/states/swim_underwater/wait.rs` | group S3 | bs/wim.c |
| `actors/player/states/talk.rs` | group S2 | bs/talk.c |
| `actors/player/states/talon_trot.rs` | s2/talon_trot.md | bs/btrot.c |
| `actors/player/states/talon_trot/movement.rs` | s2/talon_trot.md |  |
| `actors/player/states/talon_trot/shoes.rs` | s2/trot_shoes_wonderwing.md |  |
| `actors/player/states/talon_trot/situations.rs` | s2/trot_shoes_wonderwing.md |  |
| `actors/player/states/taxi_pack.rs` | s4/taxi_pack.md | bs/taxi.c |
| `actors/player/states/throw.rs` | group S2 | bs/throw.c |
| `actors/player/states/timeout.rs` | group S2 | bs/timeout.c |
| `actors/player/states/turn.rs` | group S1 | bs/turn.c |
| `actors/player/states/twirl.rs` | group S1 | bs/twirl.c |
| `actors/player/states/wading_boots.rs` | s3/wading_boots.md | bs/blongleg.c |
| `actors/player/states/walk.rs` | s1/drone.md | bs/walk.c |
| `actors/player/states/wonderwing.rs` | group S2 | bs/bwhirl.c |
| `actors/transformations/bee/states.rs` | t2/bee_states.md | bs/bee.c |
| `actors/transformations/bee/states/fly.rs` | group T2 | bs/beefly.c |
| `actors/transformations/bee/states/ground.rs` | group T2 | bs/beemain.c |
| `actors/transformations/bee/stinger.rs` | group T2 | ch/stinger.c |
| `actors/transformations/clockwork_kazooie/states.rs` | group T2 | bs/babykaz.c |
| `actors/transformations/detonator/states.rs` | t1/detonator.md | bs/tnt.c |
| `actors/transformations/golden_goliath.rs` | t3/golden_goliath.md | bs/statue.c |
| `actors/transformations/golden_goliath/statue.rs` | t3/golden_goliath.md |  |
| `actors/transformations/mumbo/spells.rs` | root |  |
| `actors/transformations/mumbo/spells/heal.rs` | group T2 | ch/mumbo/healspell.c |
| `actors/transformations/mumbo/states.rs` | root |  |
| `actors/transformations/mumbo/states/cast_spell.rs` | group T2 | bs/mum/cast.c |
| `actors/transformations/mumbo/states/common.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/die.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/drone.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/fall.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/idle.rs` | group T2 | bs/mum/still.c |
| `actors/transformations/mumbo/states/jump.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/ow.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/rest.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/somersault.rs` | group T2 | bs/mum.c |
| `actors/transformations/mumbo/states/splat.rs` | group T2 | bs/mum/splat.c |
| `actors/transformations/mumbo/states/swim.rs` | s3/kazooie_swim.md | bs/mum/swim.c |
| `actors/transformations/mumbo/states/walk.rs` | group T2 | bs/mum/move.c |
| `actors/transformations/mumbo/states/wand_attack.rs` | group T2 | bs/mum/attack.c |
| `actors/transformations/stony.rs` | t3/stony.md | bs/stonehead.c |
| `actors/transformations/submarine/sonar_ping.rs` | t3/submarine_sonar_ping.md | ch/ping.c |
| `actors/transformations/submarine/states.rs` | t3/submarine_states.md | bs/sub.c |
| `actors/transformations/submarine/torpedo.rs` | t3/submarine_torpedo.md | ch/torpedo.c |
| `actors/transformations/trex.rs` | root |  |
| `actors/transformations/trex/states.rs` | t3/trex.md | bs/trexlarge.c |
| `actors/transformations/trex/states/large.rs` | t3/trex.md |  |
| `actors/transformations/trex/states/small.rs` | t3/trex.md |  |
| `actors/transformations/van/coin.rs` | group T1 | ch/fair/coin.c |
| `actors/transformations/van/states.rs` | group T1 | bs/van.c |
| `actors/transformations/washing_machine/laundry.rs` | group T1 | ch/laundry.c |
| `actors/transformations/washing_machine/states.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/bounce.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/die.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/drone.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/fall.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/idle.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/jump.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/rest.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/shoot.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/spin.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/walk.rs` | group T1 | bs/washer.c |
| `actors/transformations/washing_machine/states/wash_worker.rs` | group T1 | bs/washer.c |
| `subsystems/camera/deflect.rs` | group L1 | nc/ba/deflect.c |
| `subsystems/camera/modes.rs` | root |  |
| `subsystems/camera/modes/bee.rs` | group L1 | nc/ba/bee.c |
| `subsystems/camera/modes/climb.rs` | group L1 | nc/ba/climb.c |
| `subsystems/camera/modes/death.rs` | group L1 | nc/ba/die.c |
| `subsystems/camera/modes/dive.rs` | group L1 | nc/ba/dive.c |
| `subsystems/camera/modes/dolly.rs` | l1/modes_placed.md | nc/ba/dolly.c |
| `subsystems/camera/modes/first_person.rs` | l1/first_person.md | nc/ba/1p.c |
| `subsystems/camera/modes/fixed_pos_rot.rs` | group L1 | nc/fixposrot.c |
| `subsystems/camera/modes/fixed_position.rs` | group L1 | nc/ba/fixpos.c |
| `subsystems/camera/modes/fly.rs` | group L1 | nc/ba/fly.c |
| `subsystems/camera/modes/glide.rs` | group L1 | nc/ba/glide.c |
| `subsystems/camera/modes/jiggy_jig.rs` | group L1 | nc/ba/jig.c |
| `subsystems/camera/modes/ledge.rs` | group L1 | nc/ba/ledge.c |
| `subsystems/camera/modes/pan.rs` | group L1 | nc/ba/pan.c |
| `subsystems/camera/modes/pivot.rs` | group L1 | nc/ba/pivot.c |
| `subsystems/camera/modes/spiral.rs` | group L1 | nc/ba/spiral.c |
| `subsystems/camera/modes/spline.rs` | group L1 | nc/ba/spline.c |
| `subsystems/camera/modes/string.rs` | group L1 | nc/ba/string.c |
| `subsystems/camera/modes/submarine.rs` | group L1 | nc/ba/sub.c |
| `subsystems/camera/modes/suck.rs` | group L1 | nc/ba/suck.c |
| `subsystems/camera/modes/swim.rs` | group L1 | nc/ba/swim.c |
| `subsystems/camera/modes/talon_torpedo.rs` | group L1 | nc/ba/kaztorp.c |
| `subsystems/camera/modes/target.rs` | group L1 | nc/ba/target.c |
| `subsystems/camera/modes/waypoint.rs` | group L1 | ch/camwaypoint.c |
| `subsystems/camera/node_db.rs` | l1/node_db.md | ca/dbfunc.c |
| `subsystems/camera/player_camera.rs` | l1/player_camera.md | pl/camera.c |
| `subsystems/camera/pod.rs` | l1/pod_node_cam.md | ca/pod.c |
| `subsystems/camera/pod/dialog.rs` | l1/pod_dialog.md | nc/pod/dialog.c |
| `subsystems/camera/pod/fixed.rs` | group L1 | nc/pod/fixpos.c |
| `subsystems/camera/pod/node_cam.rs` | l1/pod_node_cam.md | nc/pod/ucam.c |
| `subsystems/camera/start.rs` | group L1 | nc/start.c |
| `subsystems/camera/wibble.rs` | group L1 | ch/camerawibble.c |
| `subsystems/cheats/code_chamber.rs` | l4/cheats.md | ch/coderoombits.c |
| `subsystems/cheats/menu.rs` | l4/cheats.md | ch/eatomenu.c |
| `subsystems/combat/freeze.rs` | l9/freeze_chunks.md | ch/freezy.c |
| `subsystems/combat/freeze/block.rs` | l9/freeze_block.md |  |
| `subsystems/combat/freeze/chunks.rs` | l9/freeze_chunks.md |  |
| `subsystems/combat/freeze/chunks_build.rs` | l9/freeze_chunks.md |  |
| `subsystems/combat/hit_table.rs` | l9/combat.md | gl/hittableDll.c |
| `subsystems/combat/homing.rs` | l9/homing.md | su/missilehome.c |
| `subsystems/cutscene/anim_seq.rs` | l2/anim_seq.md | an/seq.c |
| `subsystems/cutscene/anim_sequence.rs` | group L2 | ch/anim.c |
| `subsystems/cutscene/credits.rs` | l2/credits.md | ch/credits.c |
| `subsystems/cutscene/credits/chompas_lunch.rs` | l2/credits.md | ch/ompaslun.c |
| `subsystems/cutscene/director.rs` | l2/director.md | gl/cutDll.c |
| `subsystems/cutscene/intro.rs` | root |  |
| `subsystems/cutscene/intro/anim_cues.rs` | l2/anim_cues.md | in/antab.c |
| `subsystems/cutscene/intro/camera.rs` | group L2 | ch/intro/cam.c |
| `subsystems/cutscene/intro/character.rs` | l2/character.md | ch/intro/char.c |
| `subsystems/cutscene/intro/cue_drivers.rs` | group L2 | in/drv_audio.c |
| `subsystems/cutscene/intro/ticker.rs` | l2/ticker.md | ch/intro/ticker.c |
| `subsystems/cutscene/intro_sync.rs` | group L2 | gl/introsyncDll.c |
| `subsystems/cutscene/sequence_tables.rs` | group L2 | seq/dat.c |
| `subsystems/dialog/camera.rs` | l3/camera.md | gc/dialog/camera.c |
| `subsystems/dialog/exec.rs` | l3/zoombox.md | gc/dialog/exec.c |
| `subsystems/dialog/exec/frame.rs` | l3/exec.md |  |
| `subsystems/dialog/exec/phases.rs` | l3/exec.md |  |
| `subsystems/dialog/exec/script.rs` | l3/exec.md |  |
| `subsystems/dialog/exec/start.rs` | l3/exec.md |  |
| `subsystems/dialog/first_time.rs` | l3/first_time.md | su/dialog.c |
| `subsystems/dialog/state.rs` | l3/zoombox.md | gc/dialog/Dll.c |
| `subsystems/dialog/zoombox.rs` | l3/zoombox_data.md | gc/zoombox.c |
| `subsystems/dialog/zoombox/draw.rs` | l3/zoombox.md |  |
| `subsystems/dialog/zoombox/frame.rs` | l3/zoombox.md |  |
| `subsystems/dialog/zoombox/record.rs` | l3/zoombox.md |  |
| `subsystems/dialog/zoombox/tables.rs` | l3/zoombox.md |  |
| `subsystems/dialog/zoombox/voice.rs` | l3/zoombox.md |  |
| `subsystems/dialog/zoombox_data.rs` | l3/zoombox_data.md | gc/zoomboxdata.c |
| `subsystems/effects/ambient_sounder.rs` | group L5 | ch/sounder.c |
| `subsystems/effects/appear_fx.rs` | group L5 | ch/appearfx.c |
| `subsystems/effects/egg_effects.rs` | group L5 | fx/egg.c |
| `subsystems/effects/electric_sparks.rs` | l5/lights.md | ch/electricfence.c |
| `subsystems/effects/exploder.rs` | l5/exploders.md | ch/exploder.c |
| `subsystems/effects/exploder/skeleton.rs` | group L5 | ch/skeletonexplode.c |
| `subsystems/effects/fire.rs` | l5/fire.md | ch/fire/fx.c |
| `subsystems/effects/fire/fire.rs` | l5/fire.md |  |
| `subsystems/effects/fire/flamer.rs` | l5/fire.md |  |
| `subsystems/effects/fire/limiter.rs` | l5/fire.md |  |
| `subsystems/effects/fire/static_torch.rs` | group L5 | ch/statictor.c |
| `subsystems/effects/floor_bubbles.rs` | group L5 | ch/floorbubbles.c |
| `subsystems/effects/floor_smoke.rs` | group L5 | ch/hot/floorsmoke.c |
| `subsystems/effects/footsteps.rs` | l5/footsteps.md | fx/step.c |
| `subsystems/effects/generic_presets.rs` | group L5 | fx/genlist.c |
| `subsystems/effects/lights.rs` | root |  |
| `subsystems/effects/lights/demon.rs` | group L5 | ch/light/demon.c |
| `subsystems/effects/lights/fader.rs` | group L5 | ch/light/fader.c |
| `subsystems/effects/lights/halo.rs` | group L5 | ch/light/halo.c |
| `subsystems/effects/mumbo_magic.rs` | l5/mumbo_magic.md | ch/jujubagfx.c |
| `subsystems/effects/mumbo_magic/effect.rs` | l5/mumbo_magic.md |  |
| `subsystems/effects/mumbo_magic/spell_bag.rs` | l5/mumbo_magic.md |  |
| `subsystems/effects/rain_ripples.rs` | group L5 | ch/rainripples.c |
| `subsystems/effects/smoke_puff.rs` | l5/water_presets.md | fx/dlsmoke.c |
| `subsystems/effects/sparkle.rs` | group L5 | ch/sparkle.c |
| `subsystems/effects/water.rs` | root |  |
| `subsystems/effects/water/air_bubbles.rs` | group L5 | fx/airbub.c |
| `subsystems/effects/water/ripple.rs` | group L5 | fx/ripple.c |
| `subsystems/effects/water/splash.rs` | group L5 | fx/splash.c |
| `subsystems/effects/water/splash_25d.rs` | group L5 | fx/splash25d.c |
| `subsystems/effects/water_drips.rs` | group L5 | ch/drips.c |
| `subsystems/effects/waterfall.rs` | group L5 | ch/waterfall/fx.c |
| `subsystems/effects/weather.rs` | group L5 | ch/weather.c |
| `subsystems/paths/find.rs` | group L8 | gl/spline/find.c |
| `subsystems/paths/loader.rs` | l8/loader.md | gl/spline/Dll.c |
| `subsystems/paths/node_events.rs` | group L8 | gl/spline/node.c |
| `subsystems/paths/script.rs` | l8/script.md | gl/spline/cs.c |
| `subsystems/paths/spline_follower.rs` | l8/spline_follower.md | su/spline.c |
| `subsystems/paths/timed_spline.rs` | l8/timed_spline.md | su/splinet.c |
| `subsystems/physics/bounce.rs` | l9/bounce.md | ch/bounce.c |
| `subsystems/physics/deflect.rs` | l9/freeze_block.md | su/deflect.c |
| `subsystems/physics/water_current.rs` | l9/water_current.md | ch/banjocurrent.c |
| `subsystems/progress/fixups.rs` | l4/world_unlocks.md | gc/gamefix.c |
| `subsystems/progress/global_settings.rs` | group L4 | gl/obaldata.c |
| `subsystems/progress/save_checksum.rs` | group L4 | gl/crc.c |
| `subsystems/progress/save_data.rs` | group L4 | gl/gamedata.c |
| `subsystems/progress/save_slots.rs` | group L4 | gl/savegame.c |
| `subsystems/progress/save_store.rs` | group L4 | gl/gamestore.c |
| `subsystems/progress/world_unlocks.rs` | l4/world_unlocks.md | su/jiggy.c |
| `subsystems/ui/infobar.rs` | l4/option_menu.md | sc/infobar.c |
| `subsystems/ui/infobar/counter_text.rs` | group L4 | sc/custom.c |
| `subsystems/ui/infobar/icon_row.rs` | group L4 | ch/honeyb.c |
| `subsystems/ui/intro_text.rs` | l4/screen_text.md | ch/intro/text.c |
| `subsystems/ui/option_menu.rs` | l4/option_menu.md | gc/newoption.c |
| `subsystems/ui/option_menu/boxes.rs` | l4/option_menu.md |  |
| `subsystems/ui/pause_menu.rs` | l4/pause_menu.md | gc/newpause.c |
| `subsystems/ui/pause_menu/header.rs` | l4/pause_menu.md |  |
| `subsystems/ui/pause_menu/totals.rs` | l4/pause_menu.md |  |
| `subsystems/ui/screen_adjust.rs` | l4/screen_text.md | ch/screenadjust.c |
| `subsystems/ui/screen_draw.rs` | l4/screen_text.md | fx/dialog.c |
| `world/manager/level.rs` | l7/level.md | gc/level.c |
| `world/manager/lifecycle.rs` | l7/lifecycle.md | gs/worldDll.c |
| `world/manager/map_load.rs` | group L7 | gc/sectionDll.c |
| `world/manager/map_state_store.rs` | l7/map_state_store.md | co/sectionstor.c |
| `world/manager/map_table.rs` | l7/map_table.md | gc/sectionDll.c |
| `world/mesh_fx/bounce.rs` | l6/bounce.md | id/bounce.c |
| `world/mesh_fx/flame.rs` | group L6 | id/flame.c |
| `world/mesh_fx/flash.rs` | l6/flash.md | id/flash.c |
| `world/mesh_fx/furnace_fire.rs` | l6/furnace_fire.md | ch/boiler/id.c |
| `world/mesh_fx/glow.rs` | group L6 | id/glow.c |
| `world/mesh_fx/gold_hoard.rs` | group L6 | ch/idgoldhorde.c |
| `world/mesh_fx/light.rs` | l6/light.md | id/light.c |
| `world/mesh_fx/registry.rs` | l6/registry.md | id/world.c |
| `world/mesh_fx/scroll.rs` | group L6 | id/scroll.c |
| `world/mesh_fx/twinkle.rs` | l6/twinkle.md | id/twinkle.c |
| `world/mesh_fx/vp.rs` | l6/vp.md | vp/module.c |
| `world/mesh_fx/vp/flicker.rs` | group L6 | vp/flicker.c |
| `world/mesh_fx/vp/glow.rs` | group L6 | vp/glow.c |
| `world/mesh_fx/vp/light.rs` | l6/light.md | vp/light.c |
| `world/mesh_fx/vp/scroll.rs` | group L6 | vp/scroll.c |
| `world/mesh_fx/vp/wibble.rs` | group L6 | vp/wibble.c |
| `world/mesh_fx/water.rs` | l6/water.md | id/water.c |
| `world/mesh_fx/wave.rs` | group L6 | id/wave.c |
| `world/mesh_fx/wibble.rs` | group L6 | id/wibble.c |
| `world/props.rs` | root |  |
| `world/props/floater.rs` | l8/floater.md | ch/floater.c |
| `world/scene/lens_flare.rs` | l7/lens_flare.md | ch/lensflare.c |
| `world/scene/map_model.rs` | l7/map_model.md | gc/mapDll.c |
| `world/scene/map_sections.rs` | l7/scene_map_sections.md | gc/mapsects.c |
| `world/scene/props.rs` | l7/props.md | gs/propprop.c |
| `world/scene/sky.rs` | l7/sky.md | gc/skyDll.c |
| `world/spatial/cube_grid.rs` | l7/cube_grid.md | gc/cubeDll.c |
| `world/spatial/map_sections.rs` | l7/spatial_map_sections.md | gc/mapsects.c |
| `world/spatial/prop_search.rs` | l7/prop_search.md | gc/cubesearch.c |
| `world/spatial/water.rs` | group L7 | gc/water.c |
| `world/spatial/zone_bounds.rs` | l7/zone_bounds.md | gc/boundDll.c |
| `world/transit/chuffy.rs` | l8/chuffy.md | ch/uffy.c |
| `world/transit/chuffy/timetable.rs` | group L8 | ch/timetable.c |
| `world/transit/entrances.rs` | group L8 | ge/markersDll.c |
| `world/transit/goto.rs` | group L8 | gc/goto.c |
| `world/transit/map_exits.rs` | l8/map_exits.md | gc/sectionskip.c |
| `world/transit/restart.rs` | group L8 | su/restart.c |
| `world/triggers/player_control_zone.rs` | l8/player_control_zone.md | ch/banjoctrl.c |

### The service traits (stage 3)

Declared in the module of the trait (Q-4b-2); every method is required (no default body), its doc names the
original and the plan's notes (`(P)`, `[D]` escaped). Counts: methods added by 4d-0 / methods now.

| Trait | File | Added |
|---|---|---|
| `PlayerStatesWorld` | `actors/player/states.rs` | 43 (the two 4c methods renamed or moved, below) |
| `TransformationsWorld` (new) | `actors/transformations.rs` | 18 |
| `CameraWorld` | `subsystems/camera.rs` | 28 |
| `CutsceneWorld` | `subsystems/cutscene.rs` | 14 |
| `DialogWorld` | `subsystems/dialog.rs` | 10 |
| `UiWorld` | `subsystems/ui.rs` | 12 |
| `EffectsWorld` | `subsystems/effects.rs` | 40 |
| `MeshFxWorld` | `world/mesh_fx.rs` | 20 |
| `ManagerWorld` | `world/manager.rs` | 1 |
| `GridWorld` | `world/spatial.rs` | 7 |
| `TransitWorld` | `world/transit.rs` | 6 |
| `PathWorld` | `subsystems/paths.rs` | 3 |
| `PhysicsWorld` | `subsystems/physics.rs` | 3 |
| `CombatWorld` | `subsystems/combat.rs` | 14 |
| `ProgressWorld`, `SceneWorld`, `GeometryWorld` | | 0 (every method of the plan is on main) |

219 new methods in 14 traits (the plan's 242 count the 23 that were on main under the same name). §5.2.3's
changes that touch main: row 1 `jump_is_airborne` became `jump_scratch_word(player) -> i32` (the caller
`medium_class` tests it `!= 0`; the two oracle adapters return the stub's integer unchanged); row 2
`snowball_scale` moved to `TransformationsWorld`; rows 3, 4, 5, 10, 11 are in the traits as listed (`apply_hit`,
`hit_health_counter`, `hit_damage`, `spawn_splash`, `section_holds_point`, `map_level`); row 8: 4c's
`Footsteps<W>` already owns `Option<Box<StepSounds<W>>>`.

### The stand-ins

*The concrete `World` does not exist yet.* `crates/bt-game/src/lib.rs` is five lines; no type implements the
service traits outside the test worlds, so there is nothing for 4d-0 to forward and no forwarding stand-in was
written. The first implementation of the concrete world (wave 5 or the session step) adds one method per trait
method; each method of the 219 has a doc that names the original, which is the table that forwarding needs.
For the test worlds: one unreached stub per new method in the stub macros, `k0d_<trait>_stubs`, in the crate's
`actors/framework/test_stubs.rs` and in the runner's `port_tests/src/framework_stubs.rs` (the existing macros of
`PlayerStatesWorld`, `CameraWorld`, `CutsceneWorld`, `DialogWorld`, `UiWorld`, `MeshFxWorld`, `ManagerWorld`,
`GridWorld`, `PathWorld`, `PhysicsWorld` got the new stubs; `k0d_effects_world_stubs`, `k0d_transit_world_stubs`,
`k0d_combat_world_stubs`, `k0d_transformations_world_stubs` are new, and no test world calls them yet). Test worlds
that wrote their impl by hand got the stubs inserted by a tool (`scripts/fix_sites.py`, driven by the compiler's
missing-item errors): in the crate `subsystems/dialog.rs`, `subsystems/ui.rs` and `subsystems/camera/clip_planes.rs`;
in the runner 45 files of `port_tests/src` (1127 inserted stubs, all with the body
`unreachable!("<trait>::<method> is not called by the test world")`).

### Names across groups (stage 4)

The owner's name wins (§8). The 4d service trait is the owner's; a narrower 4c/4b trait that already declares a
method of the same name is the caller-side declaration and stays: it forwards to the owner's method in the concrete
world (a unit's oracle test does not use it). 41 methods now exist twice under one name. The unit that ports the
callee decides whether the narrow trait's method becomes a call of the owner's:

| Owner's method | Same name also in |
|---|---|
| `PlayerStatesWorld::clamp_look_pitch` | `FirstPersonServices` (`actors/player/abilities/first_person.rs`) |
| `PlayerStatesWorld::trigger_death` | `AnswerWorld` (`actors/player/state_machine/answers.rs`) |
| `PlayerStatesWorld::announce_death` | `AnswerWorld` (`actors/player/state_machine/answers.rs`) |
| `PlayerStatesWorld::answer_first_person_interrupt` | `AnswerWorld` (`actors/player/state_machine/answers.rs`) |
| `PlayerStatesWorld::link_clockwork` | `DuoWorld` (`actors/player/party/duo.rs`) |
| `PlayerStatesWorld::touch_other_players` | `ContactWorld` (`actors/player/collision/marker.rs`) |
| `PlayerStatesWorld::update_first_person_movement` | `FirstPersonMovementWorld` (`actors/player/movement/physics.rs`) |
| `PlayerStatesWorld::draw_first_person_overlay` | `OverlayWorld` (`actors/player/lifecycle.rs`) |
| `CameraWorld::player_camera_pose` | `MemberCameraWorld` (`actors/player/party/parked.rs`) |
| `CutsceneWorld::scaled_frame_time` | `PathLeafWorld` (`subsystems/paths/registry.rs`) |
| `CutsceneWorld::sequence_flag` | `PathLeafWorld` (`subsystems/paths/registry.rs`) |
| `DialogWorld::show_first_time_text` | `DuoWorld` (`actors/player/party/duo.rs`) |
| `EffectsWorld::spawn_air_bubbles` | `LeafEffects` (`subsystems/effects.rs`) |
| `EffectsWorld::spawn_ripple` | `WaterEffectsWorld` (`actors/player/movement/water.rs`) |
| `EffectsWorld::spawn_splash` | `FootstepServices` (`actors/player/effects/footsteps.rs`), `LeafEffects` (`subsystems/effects.rs`) |
| `EffectsWorld::spawn_flat_splash` | `WaterEffectsWorld` (`actors/player/movement/water.rs`) |
| `EffectsWorld::spawn_egg_burst` | `EggBurstWorld` (`actors/player/abilities/eggs/common.rs`) |
| `EffectsWorld::play_step_variant` | `StepEffectWorld` (`actors/player/effects/footsteps.rs`) |
| `MeshFxWorld::set_mesh_effects_enabled` | `SceneWorld` (`world/scene.rs`) |
| `MeshFxWorld::set_mesh_effects_enabled_except` | `SceneWorld` (`world/scene.rs`) |
| `MeshFxWorld::set_mesh_effect_enabled` | `SceneWorld` (`world/scene.rs`) |
| `MeshFxWorld::update_vertex_effects` | `SceneWorld` (`world/scene.rs`) |
| `MeshFxWorld::apply_vertex_effects` | `SceneWorld` (`world/scene.rs`) |
| `MeshFxWorld::set_vertex_effect_enabled` | `SceneWorld` (`world/scene.rs`) |
| `MeshFxWorld::water_height` | `PlayerCollisionWorld` (`actors/player/collision.rs`) |
| `GridWorld::first_prop_with_id_near` | `ClamberWorld` (`actors/player/abilities/shoes.rs`) |
| `GridWorld::nearest_prop_with_ids` | `ClamberWorld` (`actors/player/abilities/shoes.rs`) |
| `GridWorld::nearest_prop_with_ids_nearby` | `PropSearchWorld` (`actors/player/movement/climb_target.rs`) |
| `CombatWorld::match_hit` | `ContactWorld` (`actors/player/collision/marker.rs`) |
| `CombatWorld::resolve_matched_hit` | `ContactWorld` (`actors/player/collision/marker.rs`) |
| `CombatWorld::hit_player_response` | `ContactWorld` (`actors/player/collision/marker.rs`) |
| `CombatWorld::hit_health_counter` | `ContactWorld` (`actors/player/collision/marker.rs`), `EggHitTable` (`actors/player/abilities/eggs/common.rs`) |
| `CombatWorld::hit_player_damage` | `ContactWorld` (`actors/player/collision/marker.rs`) |
| `CombatWorld::hit_damage` | `ContactWorld` (`actors/player/collision/marker.rs`), `EggHitTable` (`actors/player/abilities/eggs/common.rs`) |
| `CombatWorld::steer_homing` | `EggHomingWorld` (`actors/player/abilities/eggs/common.rs`) |
| `TransformationsWorld::snowball_scale` | `CommonWorld` (`actors/player/lifecycle/common.rs`) |
| `TransformationsWorld::start_clockwork_fuse` | `DuoWorld` (`actors/player/party/duo.rs`) |
| `TransformationsWorld::clockwork_fits_at` | `PlayerWorld` (`actors/player/api.rs`) |
| `TransformationsWorld::start_goliath_timer` | `DuoWorld` (`actors/player/party/duo.rs`) |
| `TransformationsWorld::large_trex_roar_reaches` | `AbilityActionsWorld` (`actors/player/abilities.rs`) |
| `TransformationsWorld::small_trex_roar_reaches` | `AbilityActionsWorld` (`actors/player/abilities.rs`) |

Further cases:

- **Plan file names the mapping forbids** (`check_mapping.py tree` accepts a file only below a mapped module, so
  the mapping's name is declared and the plan's is open): `states::egg_fire` (plan `s2/crouch_cluster.md`; the
  mapping has `egg_ass` and `egg_head`, declared), `states::banjo::banjo_flip` (plan `s4/banjo_flip_pack_whack.md`;
  mapping `banjo::flip`, declared), `states::state_hook` (`s1/state_hook.md`; no TU of the mapping), and
  `transformations::vehicle_swim` (`t1/vehicle_swim.md`; the mapping puts `bs/tntswim.c` in `detonator::states`
  and `bs/vanswim.c` in `van::states`, both declared). Each needs a mapping update (a fragment of the unit that
  moves the TU) and one `pub mod` line in its root; they are the only root edits left to units.
- `ZoomboxStatus`: 4b's `ZoomboxStatus(pub u8)` stays (the scratch crate had an enum); L3 decides.
- `StepSounds<W>` (T23): §4.4 shows `on_step: Option<(fn(&mut W, i32), i32)>`; 4c's committed stand-in has
  `on_step: Option<StepHook<W>>` plus `on_step_argument`, with a hook that takes the record and a surface, and
  `StepEffectWorld` is written against it. The owner's module now holds 4c's declaration unchanged; L5's
  `footsteps.md` reshapes it together with `StepEffectWorld` (a change of committed 4c code, not done here).
- `Homing::link` is `TrackedActor` as §4.4 says; 4c's eggs only default the field.
- `OptionEvent`, `PodReply`, `ZoomboxListener` have the scratch crate's placeholder variants; the owners name them.

### Anything §13 asks that I left open

- The forwarding stand-ins of the concrete `World` (no `World`; above).
- `state_hook`'s forwarding (`StateTableWorld::state_hook`) is 4c's trait and untouched.
- Q-4d-5 (c): the memories and blocks were declared by 4c's K0-D; nothing to add.

### Changes to committed code

`actors/framework/handlers.rs` (`HitMatch` re-export), `subsystems/dialog.rs` (`Zoombox` re-export; test worlds),
`actors/player/abilities/eggs/common.rs` (`Homing` import), `actors/player/effects/footsteps.rs` (re-export),
`actors/player/lifecycle/queries.rs` (`jump_scratch_word(player) != 0`), `subsystems/ui.rs`,
`subsystems/camera/clip_planes.rs` (test worlds), the test stubs of crate and runner, and the runner adapters
`actors_player_queries_rest.rs` and `actors_player_lifecycle_player.rs` (`jump_scratch_word` returns the stub's
integer unchanged); every other adapter file changed only by inserted unreached stubs.

### Deviations from the plan

- `clippy::too_many_arguments` allowed on `EffectsWorld::update_magic_column` (9 with `self`) and
  `update_magic_sphere` (8): the §5.2.1 signatures exceed the seven parameters of the plan rule; L5 packs them.
- `clippy::module_inception` allowed on `effects::fire`'s child `fire` (the plan's file name).
- 4c's shape of `StepSounds<W>` kept (above).

### C lookups

None: no original function was read.

### Glitch candidates and narrowed domains

None. `jump_scratch_word` returns the word as it is; the two adapters draw the same stub value (`random_bool`).

### Deferred entries closed

None (no function of a deferred entry was ported).

### Mutation check

`scripts/mutants.toml`: three mutants, the comparison in `medium_class` (`!= 0` to `== 0`, caught by the two
oracle targets) and the two sentinels (caught by the unit test `subsystems::combat::hit_table::tests`).

### Gate and oracle runs

Oracle: 2 runs (above), 0 mismatches. Gate: see the final message (the last full `gate_full.sh 3 --no-stamp`).

### Helpers

None: no new `port_tests` module.
