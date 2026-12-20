# Group report 5b-2 (route walkers and chasers)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Saved by the coordinator from the planner's final message (2026-11-21);
the planner's tools refused a report file.

**Done.** 188 functions in 7 units; every unit's declarations pass
`cargo check` in `workers/p5/g5b2` (no errors or warnings). No unit calls
another; no library (R-lib does not apply).

| Unit | Modules (TUs) | Functions | Lines |
|---|---|---:|---:|
| `minjo.md` | `enemies::minjo`, `enemies::crystal_baddie` (`ch/bad/jinjo.c`, `ch/crystalbaddie.c`) | 27 | 868 |
| `flower_baddie.md` | `enemies::flower_baddie`, `seaweed_baddy`, `plant_baddies` | 25 (4 merged into 2) | 912 |
| `shovel.md` | `enemies::shovel`, `enemies::nuts_and_bolts` | 29 | 1,068 |
| `armoured_caveman.md` | `enemies::armoured_caveman`, `enemies::biggafoot` (with `::projectile`) | 29 | 998 |
| `robot.md` | `enemies::robot` (head, walker, controller; `ch/factory/robot.c`) | 33 | 1,320 |
| `oil_drum.md` | `enemies::oil_drum`, `enemies::toxic_cloud` | 23 | 1,196 |
| `one_armed_bandit.md` | `enemies::one_armed_bandit` (with `::projectile`) | 22 | 647 |

- Exceptions: minjo O7 at C3/C4; caveman O7 at C2; robot O6 at C10/C23;
  O13 at shovel C8/C9 and bandit C22.
- Ported from the assembly: the seaweed's update, the robot's
  `func_80801278`, the cloud's `func_80800AD8` and `func_80801164`.
- Not checked: see each unit's open points (minjo C2/C21; flower F13, C9,
  C5/C16 returns; shovel C6, C22; caveman C6/C16 types, biggafoot state 8;
  robot F16, state names, walker states 3/4; oil drum F17/F23, puff types,
  cloud state names; bandit C2, C21). No tests or gate were run.

**Shared part:** `minjo.md` §0 and `src/group.rs` (Motion local block with
O3 views; `SteerResult`/`SteerBlock`; message constants under the sender's
names; a `bundle!` macro, `ChaserWorld` as the base bundle; `stand_ins.rs`
and `local.rs` copied from 5b-1).

**Demand:** D1 `KindFlag19` (5-0, P3-19); D2
`CollectiblesWorld::place_collectible` (5a-5); D3
`ScaledMove::move_actor_scaled` returning `MoveResult` (4b-2 F29); D4
`argument_marker` (4a g3, Q-g3-12).

**Open questions:** Q-5b2-1 to Q-5b2-17; against interface or other plans:
Q-5b2-2 (message names: 4a g3, 5a-1, 4a g1, 4d L5), -3 (lifecycle bit 19,
5-0), -4 (presentation bit 5, 5b-1/4a), -5 (argument as marker, 4a g3),
-10 (territory bit 16, 4a g2), -11 (behaviour bit 17, 4a), -17 (dead mask
bit, 4b-2). Q-5b2-7: the mapping needs the target `enemies::plant_baddies`.

**Read:** in full the three briefs, 5-0, this group's items of
`QUESTIONS_W4_W5.md`, the mapping of the 12 TUs, the C of all 12 TUs; in
part 5b-1's plans, 4a's interface §2/§4 and group tables, 4b-2's physics
plans, 4d L5/L1/L9. **Not read:** STAGE_F_RECORD, ARCHITECTURE,
PORTING_GUIDE, VERIFICATION (the planner brief's §3 asks for them; to be
weighed in the plan check).

**Coordinator actions taken:** the snapshot's `sndplayer.rs` (all NUL
bytes after the ext4 incident) restored from af49620; the planner had
built against a `vendor/` copy.
