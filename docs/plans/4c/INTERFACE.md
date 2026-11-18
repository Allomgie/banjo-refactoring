# Interface plan: wave 4c, the player's core of `bt_game_core::actors::player` (decomp `dd255b2`)

> **PROGRESS NOTE (keep current; a resumed run starts here)**
>
> - **Answers applied (2026-11-18):** P1-21 (Q-4c-9) and the rows the
>   group answers change: P1-05 (§7), P1-07, P1-09, P1-12, P1-13, P2-12,
>   P2-39, P2-62 to P2-66, P2-68 to P2-70, P2-72 to P2-74, P2-76, P2-77,
>   P2-81, P2-94, P2-97, P2-161, P4-08; then 4c-3's answers against this
>   plan: Q-4c3-2 (`ignores_hits` takes `&FormData`), Q-4c3-4
>   (`HitSource::Unlocated { side }`), Q-4c3-9 (the drone's arrival hook
>   and argument as two fields), Q-4c3-3 (`return_to_map` is
>   `TransitWorld`'s, no longer `StateMachineWorld`'s), P1-02
>   (`StateScratch::byte` / `set_byte`) and P1-05's `StateTraits` names
>   (§7) (`wave4/APPLY_B.md` §1, §5). All edits are in the generator's
>   sources in `workers/p4c/scratch` (`src/*.rs`, `plan/*.md`,
>   `assemble.py`); the file is assembled from them again. Open: the names
>   of the traits 0x1 and 0x800 (§7; `APPLY_B.md` §3).
> - **State (2026-11-15):** complete as a first version; all sections
>   written. The declarations of §3, §4, §5.2.1 and §5.4.1 and the pattern
>   of §5.3 compile in the scratch crate (`workers/p4c/scratch`, `cargo
>   check` clean against the snapshot `af49620`). Ten open questions,
>   Q-4c-1 to Q-4c-10; Q-4c-1 (how the player's modules reach each other)
>   and Q-4c-4 (the lifecycle's steps) decide the form of every group plan
>   and should be answered first.
> - **This file is assembled, do not edit it by hand:** the hand-written
>   parts are `workers/p4c/scratch/plan/*.md`; the tables of §3.2, §3.4,
>   §5.2.1, §5.4.1, §5.4.2 and §5.4.3 and the code of §3.3 and §4.2 are
>   generated from the compiled declarations (`python3 gen.py`, then
>   `python3 assemble.py`, both in the scratch directory). A change to a
>   signature is made in `src/*.rs`, checked with `cargo check`, and the
>   file is assembled again.
> - **Read in full:** `porter/briefs/interface_4c.md`,
>   `porter/planner_brief.md`, `wave4/STAGE_F_RECORD.md`,
>   `wave4/FABLE_PLANNING.md`, `plans/4a/INTERFACE.md`,
>   `plans/4b/INTERFACE.md`, `inputs/shared_4c.txt`; of the 4a group
>   plans the `PlayerWorld` demand (`g3/damage_targets.md` §0 to §0.2 with
>   `workers/p4a/g3/src/world_ext.rs` and `player.rs`, the trait rows of
>   `g1/animation.md` and `g2/spawn_respawn.md`); 4b's scratch
>   `PlayerWorld`; ARCHITECTURE §4.1, §4.2, §4.13 and D-27; the catalogue's
>   entries for the player's types (`PlayerState`, `Interrupt`,
>   `PlayerCollisionState`, `PlayerHitSphereSlots` and the names beginning
>   with `Player`).
> - **Read of the mapping:** the list of the 121 TU parts of 4c (module,
>   name, lines, function counts); summary, evidence and notes of about
>   ten entries (`1E67DA0` to `1E6A730`, `bastatetimer`, `bs/drone` and
>   its modes, `bs/bbarge`, `1EC8070`). **Not read:** the other entries'
>   `summary`, `rust_notes`, `open_questions`, `asm_review` (the group
>   planners read them).
> - **Read of the C:** §12 has the list. In short: every function of the
>   input list's sections A and B (654; the short ones in full, about 100
>   longer ones by their heads, most of them in groups 5 and 6), the TUs
>   of the player's allocation, lifecycle, roster and state machine in
>   full. Not read: about 1,400 of the 2,095 functions of 4c.
> - **Scripts in `workers/p4c/scratch/`** (reusable): `m4c.py list|show|any`
>   (mapping entries of the 4c modules and of any TU), `idx.py` (builds
>   `out/fnindex.tsv`: every C function with its TU, module, group and
>   length; it finds K&R, typeless and indented definitions), `graph.py`
>   (the call graph of 4c with a first guess of each function's level;
>   `graph.py dump <chars> all <group>`: the shared functions of a group,
>   compact, with their callers), `cf.py <chars> <TU>[:fn,…]` (a TU or
>   functions, compact), `blocks.py` (the 86 blocks), `states.py
>   rows|families|classes|flags` (the state table; for 4d's cut),
>   `gen.py`, `assemble.py`, `sec.sh`, `dumpsh.sh`, `sh1.sh`, `chk.sh`.
>   Dumps of what was read are in `out/` (`sh1.txt` to `sh6.txt`,
>   `1ECE0B0.txt`, `1E72EA0.txt`).
> - **Next:** the author's answers to Q-4c-1 to Q-4c-10; then the six
>   group planners, each with this plan as fixed input, and 4d's interface
>   planner (§6.5 is written for it).

## 1. Summary

Wave 4c ports the player's core: eleven modules, 121 TU parts, 2,095
functions, planned by six groups. This plan fixes what more than one
group touches, what 4a and 4b already call in these modules, and what 4d
and wave 5 will receive:

- **One `Player<W>` per slot** with the original's 86 blocks as typed
  fields in the original's order, each block owned by one group (§3.2),
  and **one `Players<W>`** for the roster and the modules' globals behind
  **one state trait, `PlayersState`** (§3.3). A player is passed as its
  `PlayerSlot`, never as a reference beside the world.
- **Four levels decide how a function is reached** (R-player, §5.1): a
  block method, a player method and a roster function are the player's
  state and are called directly by the player's own code; a world
  function of another module is a method of that module's **service
  trait**. Code outside the player uses the service traits only.
- **Thirteen service traits** with 234 methods (§5.2.1): `PartyWorld`,
  `PlayerWorld` (the `api`), `PlayerInputWorld`, `VitalsWorld`,
  `LifecycleWorld`, `StateMachineWorld`, `MovementWorld`,
  `PlayerCollisionWorld`, `AppearanceWorld`, `PlayerEffectsWorld`,
  `AbilitiesWorld`, and `StateTableWorld` and `PlayerStatesWorld` towards
  4d. 4a's and 4b's `PlayerWorld` is split along them (§5.2.3, 18 rows).
- **The 654 shared functions** each have a place (§5.4): 242 block and
  player methods and the trait methods name 446 of them; 155 are steps of
  the lifecycle's four lists (R-lifecycle, §3.4: one `run_step` method
  instead of a method per call); 16 are wrappers of the `api` that merge
  with their callee (R-facade); 37 are left to their owners by name.
- **The state machine** (§6): a table of 401 rows whose class and traits
  are ROM content and whose getters are hooks behind
  `StateTableWorld::state_hook`; `set_state`, `send_interrupt` and the
  interrupt's arguments in the player; what a state may call; and what
  the 4d interface planner can cut the state families from.
- **38 type ids** (T1 to T36, T40, T41; §4): the slot, the transformation, the
  state's id, class, traits and hooks, the interrupt's id, reply and
  arguments, the flags, the two timer sets, the modes, the classes, the
  hit spheres, the party's records, the health table, the handover.
- **The vocabulary** (§8): player, slot, roster, transformation, party,
  parked member, pair, block, state, family, class, hook, trait,
  interrupt, control lock, control mask, anchor, hit sphere, drone,
  handover, lifecycle step, carry, form data, ability.

The shape in one paragraph: the concrete `World` holds one `Players<W>`;
a player is a struct of blocks that their owners' methods read and write;
a function that needs more than the player's state takes `&mut W` and the
slot, names the traits it calls, and reaches other modules of the player,
the world and the subsystems through their service traits, which the
oracle stubs; the lifecycle runs every block's init, update and free as
steps in the original's order; the state machine calls four hooks per
state that 4d supplies, and a state ends its frame by asking for the next
state.

## 2. What is fixed before this plan

- **Stage F, 4a and 4b** (`plans/4a/INTERFACE.md` with §13 to §15,
  `plans/4b/INTERFACE.md` with §13): the framework's types and
  `ActorWorld`; the rules R-up, R-bit, R-flag-type, R-lower, R-kinds,
  R-generic, R-field, R-order (4a), R-reach, R-component, R-hook (4b);
  the state-struct and state-trait pattern of 4b §3.1; the service traits
  of 4b's modules and their methods; the pattern of 4a §5.3 and 4b §5.3.
  They hold for 4c unless this plan says otherwise.
- **The author's decisions** F4 (4d's interface planner cuts 4d's groups
  from the state machine's tables and this plan: §6.5) and F7 (the demand
  of 4a and 4b on the player is fixed input in what it asks for: §5.2.3
  says where a name, a trait or a signature changes).
- **`PlayerSlot`** (Q-4a-7): declared by group 3 of 4a in
  `actors/player.rs`; this plan confirms its form (T1).
- **The blocks 4b's modules own** (4b §3.3) and the two blocks of
  `bt_render::lighting`: `Player<W>` holds them (§3.2).
- **Not in 4c:** `player::states`, the other player leaves, the
  transformations and hazards (4d); the actor kinds (wave 5). The eggs'
  kinds and the taxi pack's passengers are actor kinds that the mapping
  puts into `player::abilities` (group 6 plans them as framework kinds
  with stage F's `ActorInfo<W>`).

## 3. State: the player, its blocks, and how a unit reaches them

Declared in `workers/p4c/scratch/src/player.rs`; compiled.

### 3.1 What the original keeps — the facts

- **The roster** (`D_80135490`, `core2/1ECE0B0.c`): eight pointers to
  players, a byte per slot "leaves at the end of the update", a list of up
  to eight players for the second draw pass with its count, two bytes
  (the update runs, every player is being removed), the main player's
  slot (`D_801354DC`), and the main player and its transformation of the
  frame before.
- **A player** (`PlayerState`, `overlays/ba/playerstate.h`) is one heap
  block: a header of 0x19C bytes that starts with **86 pointers to
  sub-blocks**, laid out behind it with sizes from a table of size
  functions (`D_801235D0`, `core2/1ECD170.c`). The header's own words are
  at +0x158 to +0x19B. Every function of the player takes the pointer to
  this block; the `api`'s functions take the slot and look the pointer up.
  The word +0x184 is the slot the player is in (`func_800F43A8` stores its
  argument, the slot).
- **Each sub-block belongs to one TU** (ARCHITECTURE §4.1): a size
  function, and usually an init, a free, an update and a defragmentation
  function, which the lifecycle (`core2/1E72180.c`) calls in four fixed
  lists. 71 of the 86 blocks belong to 4c's modules and their leaves, 10
  to the transformations (4d), 3 to 4b's modules (4b §3.3) and 2 to
  `bt_render::lighting` (ported).
- **Globals beside the roster:** the party (`D_801354F0` to `D_80135521`,
  `core2/1ED2190.c`), what a player hands over to the next map
  (`D_80127040` to `D_80127080`, `core2/1E78170.c`), the health per
  transformation (`D_8011B640`), the air, the state table (`D_80117F30`,
  ROM content) and the tables of `ba/data` (ROM content).

### 3.2 `Player<W>` and its blocks — fixed (the fields, their order and owners)

One struct per player with the 86 blocks as typed fields **in the
original's order** (R-order of 4a), then the header's words. A block's
type is declared and completed by its owner; this plan fixes the field's
name, the type's name (the catalogue's where `mapping/types.toml` has
one) and, in §5.4.1, the methods another group calls. No block is behind
an `Option`: the original allocates all 86 for every player.

| # | Offset | Field: type | Bytes | Owner | Module, TU | Size function |
|---|---|---|---|---|---|---|
| 0 | +0x000 | `alarm: TimerAlarm` | `sizeof(BaAlarm)` | group 5 | `effects::timer_alarm`, `ba/alarm.c` | `_baalarm_get_size` |
| 1 | +0x004 | `animation: PlayerAnimation<W>` (the controller's hook; P1-13) | `sizeof(BaAnim)` | group 5 | `appearance`, `baanim.c` | `baanim_get_size` |
| 2 | +0x008 | `attach: PlayerAttach<W>` | `sizeof(BaAttach)` | group 2 | `lifecycle::attach`, `ba/attach.c` | `_baattach_entrypoint_0` |
| 3 | +0x00C | `marker: PlayerMarker` | `sizeof(BaUnknownC)` | group 4 | `collision`, `1E67DA0.c` | `func_8008E4B0` |
| 4 | +0x010 | `egg_fuse: ClockworkEggFuse` | `sizeof(BaBabyKaz)` | 4d | `transformations::clockwork_kazooie`, `ba/bykaz.c` | `_bababykaz_entrypoint_0` |
| 5 | +0x014 | `backpack: Backpack<W>` (holds a controller; P1-13) | `sizeof(BaBackpack)` | group 5 | `appearance::backpack`, `ba/ckpack.c` | `_babackpack_get_size` |
| 6 | +0x018 | `attack: AttackState` | 0x1 | group 6 | `abilities`, `1E68670.c` | `func_8008ED80` |
| 7 | +0x01C | `bee: BeeForm` | `sizeof(BaBee)` | 4d | `transformations::bee`, `ba/bee.c` | `_babee_entrypoint_0` |
| 8 | +0x020 | `face_sequence: FaceSequence` | `sizeof(BaUnknown20)` | group 5 | `appearance`, `1E6A190.c` | `func_800908A0` |
| 9 | +0x024 | `boost: FlightBoost` | `sizeof(BaBoost)` | group 4 | `movement::flight`, `ba/boost.c` | `_baboost_entrypoint_0` |
| 10 | +0x028 | `knockback: Knockback` | `sizeof(BaBounce)` | group 4 | `collision::knockback`, `ba/bounce.c` | `_babounce_entrypoint_0` |
| 11 | +0x02C | `region_tracker: RegionTracker` | `sizeof(BaUnknown2C)` | 4b | `subsystems::camera`, `1E6A480.c` | `func_80090B90` |
| 12 | +0x030 | `breath_bubbles: BreathBubbles` | 0x18 | group 5 | `effects`, `1E6A730.c` | `func_80090E40` |
| 13 | +0x034 | `buzz: BeeBuzz` | `sizeof(BaBuzz)` | 4d | `transformations::bee`, `ba/buzz.c` | `_babuzz_entrypoint_0` |
| 14 | +0x038 | `camera: PlayerCamera` | 0x40 | 4b | `subsystems::camera`, `1E7D460.c` | `func_800A3B70` |
| 15 | +0x03C | `state_timers: StateTimers` | `sizeof(BaStateTimerList)` | group 3 | `state_machine`, `bastatetimer.c` | `bastatetimerList_getSize` |
| 16 | +0x040 | `buttons: Buttons` | `sizeof(BaKey)` | group 2 | `input`, `bakey.c` | `bakey_getStructSize` |
| 17 | +0x044 | `cough: Cough` | `sizeof(BaCough)` | group 5 | `effects::cough`, `ba/cough.c` | `_bacough_entrypoint_0` |
| 18 | +0x048 | `control_mask: ControlMaskStack` | 0x4 | group 3 | `state_machine`, `1E6B700.c` | `func_80091E10` |
| 19 | +0x04C | `death_trigger: DeathTrigger` | 0x1 | group 3 | `state_machine`, `1E6B700.c` | `func_80091EA0` |
| 20 | +0x050 | `model: PlayerModel` | 0x118 | group 5 | `appearance`, `1E6B900.c` | `func_80092010` |
| 21 | +0x054 | `drone: Drone<W>` | 0x4C | group 3 | `state_machine::drone`, `ba/drone.c` | `_badrone_entrypoint_0` |
| 22 | +0x058 | `duo: Duo` | 0x14 | group 1 | `party::duo`, `ba/duo.c` | `_baduo_entrypoint_0` |
| 23 | +0x05C | `dust: Dust` | 0xC | group 5 | `effects::dust`, `ba/dust.c` | `_badust_entrypoint_0` |
| 24 | +0x060 | `egg_aim: EggAim` | 0x4 | group 6 | `abilities::eggs::aim`, `ba/egg/aim.c` | `_baeggaim_entrypoint_0` |
| 25 | +0x064 | `egg_selection: EggSelection` | 0x4 | group 6 | `abilities`, `1E6B900.c` | `func_80094340` |
| 26 | +0x068 | `egg_cursor: EggCursor` | 0x1C | group 6 | `abilities::eggs::cursor`, `ba/egg/cursor.c` | `_baeggcursor_entrypoint_0` |
| 27 | +0x06C | `egg_fire: EggFire` | 0x14 | group 6 | `abilities::eggs::fire`, `ba/egg/fire.c` | `_baeggfire_entrypoint_0` |
| 28 | +0x070 | `egg_spawn: EggSpawn` | 0x28 | group 6 | `abilities::eggs::spawn`, `ba/egg/setup.c` | `_baeggsetup_entrypoint_0` |
| 29 | +0x074 | `traction_override: TractionOverride` | 0x1C | group 4 | `movement`, `1E6E760.c` | `func_80094E70` |
| 30 | +0x078 | `eye_blink: EyeBlink` | 0x20 | group 5 | `appearance`, `1E6E870.c` | `func_80094F80` |
| 31 | +0x07C | `fall_damage: FallDamage` | 0x18 | group 2 | `vitals`, `1E6EC70.c` | `func_80095380` |
| 32 | +0x080 | `flags: PlayerFlags` | `sizeof(BaFlag)` | group 2 | `lifecycle`, `baflag.c` | `baflag_getStuctSize` |
| 33 | +0x084 | `flame_beam: FlameBeam` | 0x28 | group 6 | `abilities::flamethrower`, `ba/flameline.c` | `_baflameline_entrypoint_0` |
| 34 | +0x088 | `flamethrower: Flamethrower` | 0x10 | group 6 | `abilities::flamethrower`, `ba/flamethrower.c` | `_baflamethrower_entrypoint_0` |
| 35 | +0x08C | `flight: Flight` | 0x10 | group 4 | `movement::flight`, `ba/fly.c` | `_bafly_entrypoint_0` |
| 36 | +0x090 | `first_person: FirstPerson` | 0x1C | group 6 | `abilities::first_person`, `ba/fpctrl.c` | `_bafpctrl_entrypoint_0` |
| 37 | +0x094 | `collision: PlayerCollision<W>` | 0xAC | group 4 | `collision`, `1E6F080.c` | `func_80095790` |
| 38 | +0x098 | `ledge_grab: LedgeGrab` | 0x28 | group 4 | `collision`, `1E700B0.c` | `func_800967C0` |
| 39 | +0x09C | `carry: Carry` | 0x10 | group 6 | `abilities::carry`, `ba/hold.c` | `_bahold_entrypoint_0` |
| 40 | +0x0A0 | `common: CommonState` | 0x58 | group 2 | `lifecycle`, `1E7BFA0.c` | `func_800A3040` |
| 41 | +0x0A4 | `action_input: ActionInput` | `sizeof(BaInput)` | group 2 | `input`, `bainput.c` | `bainput_getStructSize` |
| 42 | +0x0A8 | `invisibility: Invisibility` | 0x7C | group 5 | `appearance::invisibility`, `ba/invisible.c` | `_bainvisible_entrypoint_0` |
| 43 | +0x0AC | `bone_overrides: BoneOverrides` | 0x30 | group 5 | `appearance`, `1E71B00.c` | `func_80098210` |
| 44 | +0x0B0 | `talon_torpedo: TalonTorpedo` | 0x20 | group 6 | `abilities::talon_torpedo`, `ba/kaztorpedo.c` | `_bakaztorpedo_entrypoint_0` |
| 45 | +0x0B4 | `light_query: PlayerLightQuery` | 0x14 | `bt_render` (ported) | `bt_render::lighting`, `1E7BAB0.c` | `func_800A21C0` |
| 46 | +0x0B8 | `lifecycle: Lifecycle<W>` | 0xC | group 2 | `lifecycle`, `1E72180.c` | `func_80098BA0` |
| 47 | +0x0BC | `world_bounds: WorldBoundsCheck` | 0x1C | 4b | `world::spatial`, `1E72180.c` | `func_80098890` |
| 48 | +0x0C0 | `interrupt: Interrupt` | `sizeof(BaUnknownC0)` | group 3 | `state_machine`, `1E72EA0.c` | `func_800995B0` |
| 49 | +0x0C4 | `switches: ComponentSwitches` | 0xF | group 2 | `lifecycle`, `baphysics.c` | `func_8009AD70` |
| 50 | +0x0C8 | `physics: Physics<W>` (the goto mode's two hooks; P2-68) | 0xC4 | group 4 (the size function is group 2's) | `lifecycle`, `baphysics.c` | `func_8009AE00` |
| 51 | +0x0CC | no field (O10; P2-70: nothing reads or writes the block, only its size function exists) | 0x4 | group 4 | `movement::modes::ledge`, `ba/move/ledge.c` | `_bamoveledge_entrypoint_0` |
| 52 | +0x0D0 | `mumbo: MumboForm` | 0x8 | 4d | `transformations::mumbo`, `ba/mum.c` | `_bamum_entrypoint_0` |
| 53 | +0x0D4 | `invulnerability: Invulnerability` | 0x1 | group 2 | `vitals`, `1E75620.c` | `func_8009BD30` |
| 54 | +0x0D8 | `backpack_pose: BackpackPose` | 0x20 | group 5 | `appearance::backpack`, `ba/packctrl.c` | `_bapackctrl_entrypoint_0` |
| 55 | +0x0DC | `pitch: Pitch` | 0x10 | group 4 | `movement`, `1E75710.c` | `func_8009BE20` |
| 56 | +0x0E0 | `climb_target: ClimbTarget` | 0x34 | group 4 | `movement`, `1E71B00.c` | `func_80098530` |
| 57 | +0x0E4 | `position: Position` | 0x30 | group 4 | `movement`, `1E75920.c` | `func_8009C030` |
| 58 | +0x0E8 | `pulse: DetonatorPulse` | 0xC | 4d | `transformations::detonator`, `ba/pulse.c` | `_bapulse_entrypoint_0` |
| 59 | +0x0EC | `hit_reaction: HitReaction` | 0x4 | group 4 | `collision::knockback`, `ba/react.c` | `_bareact_entrypoint_0` |
| 60 | +0x0F0 | `control_locks: ControlLocks` | 0x84 | group 3 | `state_machine`, `1E76500.c` | `func_8009CC10` |
| 61 | +0x0F4 | `roll: Roll` | `sizeof(BaRoll)` | group 4 | `movement`, `baroll.c` | `baroll_getStructSize` |
| 62 | +0x0F8 | `yaw: Yaw` | `sizeof(BaYaw)` | group 4 | `movement`, `yaw.c` | `yaw_size` |
| 63 | +0x0FC | `turn_control: TurnControl` | 0x8 | group 4 | `movement`, `1E76880.c` | `func_8009CF90` |
| 64 | +0x100 | `spawn: SpawnState` | 0x4 | group 2 | `lifecycle::spawn`, `ba/setup.c` | `_basetup_entrypoint_0` |
| 65 | +0x104 | `sounds: PlayerSounds` | 0x20 | group 5 | `effects`, `1E76CC0.c` | `func_8009D3D0` |
| 66 | +0x108 | `floor_tint: FloorTint` | 0x10 | `bt_render` (ported) | `bt_render::lighting`, `1E7B250.c` | `func_800A1960` |
| 67 | +0x10C | `shoes: Shoes<W>` | 0x18 | group 6 | `abilities::shoes`, `ba/shoes.c` | `_bashoes_entrypoint_0` |
| 68 | +0x110 | `snowball: SnowballForm` | 0x30 | 4d | `transformations::snowball`, `ba/snowll.c` | `_basnowball_entrypoint_0` |
| 69 | +0x114 | `hit_spheres: HitSpheres<W>` | 0xF4 | group 4 | `collision`, `1E77A20.c` | `func_8009E130` |
| 70 | +0x118 | `spin_out: SpinOut` | 0x8 | group 4 | `collision::knockback`, `ba/spin.c` | `_baspin_entrypoint_0` |
| 71 | +0x11C | `squash: Squash` | 0xC | group 5 | `appearance::squash`, `ba/squash.c` | `_basquash_entrypoint_0` |
| 72 | +0x120 | `state: StateMachine` | 0x14 | group 3 | `state_machine`, `1E77A20.c` | `func_8009E5C0` |
| 73 | +0x124 | `footsteps: Footsteps<W>` | 0xC | group 5 | `effects`, `1E7BFA0.c` | `func_800A26B0` |
| 74 | +0x128 | `stick: Stick` | `sizeof(BaStick)` | group 2 | `input`, `bastick.c` | `bastick_getStructSize` |
| 75 | +0x12C | `state_helpers: StateHelpers` | 0x4 | group 3 | `state_machine`, `1E78BF0.c` | `func_8009F300` |
| 76 | +0x130 | `submarine: SubmarineForm` | 0x6C | 4d | `transformations::submarine::component`, `ba/sub.c` | `_basub_entrypoint_0` |
| 77 | +0x134 | `swim: Swim` | 0x8 | group 4 | `movement::swim`, `ba/swim.c` | `_baswim_entrypoint_0` |
| 78 | +0x138 | `appearance: Appearance` | 0x18 | group 5 | `appearance`, `1E79FD0.c` | `func_800A06E0` |
| 79 | +0x13C | `step_timers: StepTimers` | `sizeof(BaTimer)` | group 3 | `state_machine::timers`, `ba/timer.c` | `_batimer_get_size` |
| 80 | +0x140 | `root_motion: RootMotion` | `sizeof(BaTranslate)` | group 4 | `movement::root_motion`, `ba/translate.c` | `_batranslate_entrypoint_0` |
| 81 | +0x144 | `van: VanForm` | `sizeof(BaVan)` | 4d | `transformations::van::component`, `ba/van.c` | `_bavan_entrypoint_0` |
| 82 | +0x148 | `wand_glow: WandGlow` | `sizeof(BaWandGlow)` | 4d | `transformations::mumbo::wand_glow`, `ba/wandglow.c` | `_bawandglow_entrypoint_0` |
| 83 | +0x14C | `washer: WasherForm` | `sizeof(BaWasher)` | 4d | `transformations::washing_machine::component`, `ba/washer.c` | `_bawasher_entrypoint_0` |
| 84 | +0x150 | `water: WaterState` | 0x14 | group 4 | `movement`, `1E79FD0.c` | `func_800A0E50` |
| 85 | +0x154 | `wobble: Wobble` | `sizeof(BaWobble)` | group 5 | `appearance::wobble`, `ba/wobble.c` | `_bawobble_entrypoint_0` |

The header's words (after the 86 pointers, +0x158 to +0x19B):

| Offset | Field | Type | Owner | Evidence |
|---|---|---|---|---|
| +0x158 | `deathmatch` | `Option<Box<DeathmatchAmmo>>` [O4] | 6 | `_badeathmatch_entrypoint_1` allocates it in maps with the option 0x40; the vitals, the update and three interrupts test it for 0 |
| +0x15C to +0x177 | `scratch` | `StateScratch` (T30) [O3] | 3 declares; every state (4d) reads and writes | `bsturn` keeps a frame counter in the first word and a speed in the first float; the header types the words as unions |
| +0x178 | `plunge_speed` | `f32` | 4d S3 (the plunge, its only reader and writer; P4-08, Q-4dS3-9) | no 4c use found |
| +0x17C | `active` | `i32` [O1] | 2 | `func_800F44DC`; read as a test by the roster and the update |
| +0x180 | `held` | `i32` [O1] | 2 (names it) | `func_800F4524`; the roster's update skips a player whose word is not 0 |
| +0x184 | `slot` | `PlayerSlot` | 2 | `func_800F43A8` |
| +0x188 | `state_memory` | `Option<StateMemory>` | 4d declares the type (Q-4c-6) | `ba/statemem`: a block a state family allocates and frees |
| +0x18C | `drone_memory` | `Option<DroneMemory>` | 4d declares the type | `ba/dronemem` |
| +0x190 to +0x19B | `unknown_190` | `[u8; 0xC]` | first toucher | no use found |

Rules that go with the table (fixed):

- **R-field, R-order** of 4a hold: a placeholder is replaced once, by its
  owner, in the plan of the unit that first reads or writes it.
- **A block's bytes are its owner's.** A second group reaches them only
  through the methods of §5.4.1 (or new ones the owner adds on a
  question). The fields of a block are `pub` (O11) for the adapters, not
  for other modules.
- **Blocks with a hook** are generic over the world (`Lifecycle<W>`,
  `Drone<W>`, `HitSpheres<W>`, `PlayerAttach<W>`, `Shoes<W>`, and by the
  groups' finds `Physics<W>` (P2-68), `PlayerCollision<W>` (P1-12),
  `PlayerAnimation<W>`, `Backpack<W>` (P1-13), `Footsteps<W>` (it holds
  4d's `StepSounds<W>`, P2-94)): a function
  of the game stored at run time is a `fn` value in stage F's form
  (R-hook of 4b). So `Player<W>` and `Players<W>` are generic, and the
  state trait hands out `Players<Self>` (as 4b's `Timers<W>`; Q-4c-5). A
  group that finds a further hook in its block makes the block generic and
  says so.
- **The blocks of the transformations** (fields marked 4d) and the two
  memories are typed by 4d's interface plan; until then they are unit
  structs. 4c reads none of them except through `PlayerStatesWorld`.
- **The blocks of 4b** (`region_tracker`, `camera`, `world_bounds`) are
  held here and worked on by 4b's functions (R-component, §5.3 case 5).
  **The blocks of `bt_render`** (`light_query`, `floor_tint`) are the
  ported types `PlayerLightQuery` and `FloorTint`; group 5 calls their
  functions with the lower module's environment trait (R-lower).
- **The ground tracker** (`core2/1E9F060.c`, movement) is not a block: the
  collision block holds one (`PlayerCollision`'s first word is the pointer;
  in Rust the block owns it). `GroundTracker` is group 4's type; 4b's part
  of the same TU uses it as a value (§5.2.3).

### 3.3 `Players<W>` and the state trait — fixed

```rust
/// T41. The roster and everything else `actors::player` owns (S1).
pub struct Players<W> {
    /// `D_80135490`: the eight slots.
    pub slots: [Option<Box<Player<W>>>; 8],
    /// `D_801354B0`: the slots whose player leaves at the end of the update [O1].
    pub leaving: [bool; 8],
    /// `D_801354B8`, `D_801354D8`: the players drawn in the second pass, and their number.
    pub drawn_last: [PlayerSlot; 8],
    pub drawn_last_count: u8,
    /// `D_801354D9`: the update of the players runs.
    pub updating: u8,
    /// `D_801354DA`: every player is being removed (`func_800F6B34` hands the byte out).
    pub removing_all: u8,
    /// `D_801354DC`: the main player.
    pub main: PlayerSlot,
    /// `D_801354E0`, `D_801354E2`: the main player and its transformation at the last update.
    pub previous_main: i16,
    pub previous_transformation: i16,
    /// `D_801354F0` to `D_80135521` (`core2/1ED2190.c`): group 1.
    pub party: Party,
    /// `D_80127040` to `D_80127080` (`core2/1E78170.c`): group 2.
    pub handover: PlayerHandover,
    /// `D_8011B640`, `D_8012B420` (`core2/1EAE6C0.c`): group 2.
    pub health: HealthTable,
    /// The air of `core2/1EA78C0.c`: group 2.
    pub air: AirMeter,
    /// The tables of `ba/data` and the drone's mode table (ROM content, loaded at run time): group 3.
    pub form_data: FormData,
    /// The egg lists per mode (`D_80117E30`; ROM content): group 6.
    pub egg_lists: EggLists,
    /// `gc/egg`'s table of the egg kinds (ROM content): group 6 (`eggs.md` T4; P2-77).
    pub egg_types: EggTypes,
    /// The taxi pack `D_8012AB70`, kept across maps: group 6 (`taxi_pack.md` T1; P2-77).
    pub taxi_pack: TaxiPack,
    /// `D_80135530`: the deathmatch healths per slot: group 2 (`vitals.md` T1; P2-64).
    pub slot_health: [SlotHealth; 8],
    /// The class and traits of every state (`D_80117F30`; ROM content): group 3.
    pub state_table: Vec<StateRow>,
}

/// F1. The state trait of `actors::player` (all eleven modules). The bound
/// `AnimationEvaluator` comes with the animation controller's world hook
/// (P1-13; `Player<W>` and `Players<W>` carry it too).
pub trait PlayersState: Sized + AnimationEvaluator {
    fn players(&self) -> &Players<Self>;
    fn players_mut(&mut self) -> &mut Players<Self>;
    /// The player of a slot; panics on an empty slot, where the original reads through NULL.
    fn player(&self, slot: PlayerSlot) -> &Player<Self> { todo!() }
    fn player_mut(&mut self, slot: PlayerSlot) -> &mut Player<Self> { todo!() }
}
```

- **One state struct** for all eleven modules (as 4a's `Framework`): the
  roster with its bookkeeping, and one field per module's further globals
  (`party`, `handover`, `health`, `air`, `form_data`, `egg_lists`,
  `egg_types`, `taxi_pack`, `slot_health`, `state_table`). A
  group that finds more globals adds a field of its own struct here, never
  a second state behind its own accessor.
- **One state trait, `PlayersState`**, with the pair `players()` /
  `players_mut()` and the provided `player(slot)` / `player_mut(slot)`.
  It is not logged. Only code of `actors::player`, of `player::states` and
  of `actors::transformations` names it as a bound (§5.1).
- `player(slot)` panics on an empty slot: the original reads through a
  NULL pointer there. A function whose original tests the slot first
  (`func_800F6438`, `func_800F6BE4`, `func_800F53E4`, `func_800F549C`,
  `func_800F7364`) uses `Players::get` and keeps the test.
- **The `Box`:** a slot is `Option<Box<Player<W>>>`, so that a player does
  not move when the roster is touched; no reference to a player is kept
  anywhere (the marker of a player keeps the slot, §7).

### 3.4 R-lifecycle: the four lists — fixed

The lifecycle (`core2/1E72180.c`, group 2) is a driver in the sense of 4b
§5.3 step 9: four ordered lists of calls, one per block and phase, some
behind a test (a bit of the control mask, a component's switch, the map's
options). The order is behaviour.

- **init (`func_80098C48`)**, 61 calls in this order: `func_8009AD90`, `_badronemem_entrypoint_3`, `_bastatemem_entrypoint_3`, `func_800A3820`, `bakey_init`, `func_8009FE78`, `func_8009C038`, `_badrone_entrypoint_32`, `_badust_entrypoint_11`, `func_800955CC`, `baflag_clearAll`, `func_800A0FF0`, `bastick_reset`, `bainput_init`, `_bainvisible_entrypoint_3`, `func_80098408`, `func_8009CBFC`, `func_8009E7AC`, `func_800A16F4`, `func_80091E20`, `func_80094644`, `_baeggcursor_entrypoint_5`, `_bafpctrl_entrypoint_8`, `_bapackctrl_entrypoint_3`, `_bababykaz_entrypoint_2`, `func_800A4168`, `_bacough_entrypoint_3`, `func_80091EC8`, `_badeathmatch_entrypoint_1`, `_baduo_entrypoint_6`, `_baattach_entrypoint_4`, `func_80098898`, `func_8009AC6C`, `func_8009B4FC`, `func_8009BD50`, `func_8009BF04`, `func_80098538`, `func_8009CC90`, `baroll_reset`, `func_8009CF98`, `func_80094F38`, `func_800A0C44`, `func_80095068`, `func_80090938`, `func_8009105C`, `bastatetimerlist_init`, `_bahold_entrypoint_1`, `func_80095AD0`, `_bamum_entrypoint_2`, `baanim_init`, `func_800A21C8`, `func_80092898`, `func_8008E618`, `_basetup_entrypoint_4`, `func_8009D4D8`, `func_800A1F78`, `_bashoes_entrypoint_4`, `func_8009E390`, `_basquash_entrypoint_2`, `func_800A2D94`, `_batranslate_entrypoint_2`.
- **free (`func_80098E64`)**, 66 calls in this order: `func_800A3274`, `baflag_isTrue`, `func_800A3410`, `func_800F8EBC`, `bs_getCurrentState`, `func_8009CBDC`, `func_8008DAA8`, `func_8009E880`, `func_800A81C4`, `func_800EA068`, `_bashoes_entrypoint_6`, `func_8008E39C`, `bastatetimer_get`, `func_8009E674`, `func_8009EAD0`, `func_8009EB0C`, `func_8009EAF4`, `_bashoes_entrypoint_1`, `func_8009E9D8`, `func_800A3274`, `func_8009E9FC`, `func_8009E9FC`, `bastatetimer_get`, `func_800A3274`, `func_8009EAD0`, `func_8009EAD0`, `func_8009EAD0`, `func_8009EAD0`, `func_8009E71C`, `func_800EA068`, `func_8009EB18`, `bs_setState`, `_baattach_entrypoint_3`, `func_8008E6BC`, `func_80091054`, `_bababykaz_entrypoint_1`, `bastatetimerlist_free`, `_baeggcursor_entrypoint_4`, `func_80094538`, `func_80092A1C`, `func_800A22A8`, `baanim_free`, `func_80095C10`, `_bahold_entrypoint_2`, `_bamum_entrypoint_1`, `_basetup_entrypoint_3`, `func_8009D5E0`, `func_800A2058`, `_bashoes_entrypoint_3`, `_basquash_entrypoint_1`, `func_800A2D70`, `_batranslate_entrypoint_1`, `_bastatemem_entrypoint_2`, `_badronemem_entrypoint_2`, `_bapackctrl_entrypoint_2`, `_baduo_entrypoint_5`, `func_8009E388`, `_bafpctrl_entrypoint_7`, `func_80091E18`, `bakey_free`, `_bacough_entrypoint_2`, `_badeathmatch_entrypoint_2`, `func_80091EA8`, `_bainvisible_entrypoint_4`, `func_8009AD88`, `func_800A4160`.
- **update (`func_800991B0`)**, 68 calls in this order: `func_800EA068`, `func_800DA298`, `func_80091E80`, `func_80092AB0`, `func_80099970`, `func_8009CF04`, `bastatetimerlist_update`, `func_800A0DDC`, `bakey_update`, `bastick_update`, `bainput_update`, `func_8009AD78`, `_baduo_entrypoint_13`, `func_8009E83C`, `func_80091E80`, `func_8008E454`, `func_8009B590`, `func_8009AD78`, `_batranslate_entrypoint_4`, `func_8009C25C`, `func_8009561C`, `func_80095C94`, `func_80091E80`, `func_8009BF34`, `baroll_update`, `func_8009D088`, `func_80091110`, `func_80091E80`, `baanim_update`, `func_800A2060`, `func_800987CC`, `func_8009AD78`, `func_80090A4C`, `func_800951F4`, `func_8009AD78`, `_badust_entrypoint_13`, `func_8009C08C`, `func_8008E6F0`, `func_8009AD78`, `_bahold_entrypoint_3`, `func_800A10A0`, `func_8009BDE4`, `func_800A3A80`, `func_800A4B08`, `func_80094864`, `_badeathmatch_entrypoint_3`, `func_8009AD78`, `_bacough_entrypoint_5`, `func_8009AD78`, `_baeggcursor_entrypoint_11`, `func_8009AD78`, `_bainvisible_entrypoint_6`, `func_8009AD78`, `_bamum_entrypoint_3`, `func_8009AD78`, `_bafpctrl_entrypoint_15`, `func_8009AD78`, `_basquash_entrypoint_4`, `func_8009AD78`, `_bashoes_entrypoint_13`, `func_80093448`, `func_800A2534`, `func_800D3E40`, `func_8008DAA8`, `func_8008E124`, `func_800A18E8`, `func_80091F30`, `func_800989E4`.
- **defragmentation (`func_80099544`)**, 6 calls in this order: `baanim_defrag`, `func_800934C4`, `func_80096728`, `func_800A300C`, `bakey_defrag`, `func_800A266C`.

- **A function that only these lists call** (a block's size, init, free,
  update or defragmentation function; 155 of the input list's shared
  functions are of this kind) is **not** in a service trait. Its owner
  plans it as `fn name<W: PlayersState + …>(world: &mut W, player:
  PlayerSlot)`, or as a block or player method if it needs no world, with
  its own bounds.
- **The driver reaches each of them through one method**,
  `LifecycleWorld::run_step(player, step)`. `LifecycleStep` is group 2's
  list of the calls (one variant per call, named `<Block><Phase>`, in the
  four lists' order); the concrete `World` forwards a step to the owner's
  function, the driver's adapter logs the step as a stub at the step's
  original (Q-4c-4). The calls of the lists that are not a block's own
  (the tests, the handover's setters in the free, `bs_setState`) are the
  driver's and go through the traits of §5.2.
- **Size functions** are dropped with the block layout (D-20): the 86
  functions of `D_801235D0` have no Rust item; `func_800F4354` and the
  table go with them. **Defragmentation functions** are not ported (D-20);
  a block that owns a buffer or an asset handle releases it in its free
  function.
- A unit that adds, removes or reorders a step raises a question against
  this section.

### 3.5 Where the hooks of a player point — fixed

| Hook | Stored by | Called by | Form |
|---|---|---|---|
| the lifecycle's deferred call (+0xB8) | `func_8009919C` (4d states, wave 5) | the end of the update, once | `Option<(fn(&mut W, i32), i32)>`; §5.3 case 4 |
| a hit sphere's anchor (+0x114, per sphere) | `func_8009E4E0` (4d) | `func_8009E154` | `Option<fn(&mut W, PlayerSlot, i16) -> Vec3>`; case 6 |
| the drone's arrival hook (+0x54) | `_badrone_entrypoint_11` (the `api`, wave 5) | `_badrone_entrypoint_6` | two fields: `on_arrival: Option<fn(&mut W, i32, PlayerSlot)>` and `on_arrival_argument: i32` (a `None` hook keeps the argument; Q-4c3-9, APPLY_DECISIONS #6) |
| the attach's event hook (+0x08) | `_baattach_entrypoint_2` | `ba/attach` | group 2 fixes the arguments |
| the shoes' update hook (+0x10C) | `ba/shoes` | `_bashoes_entrypoint_13` | group 6 |
| the player's marker handlers | `func_8008E618` installs `func_8008ED70` | the framework's handler dispatch | `MarkerHandlers<W>` behind `HandlersRef::PLAYER` (4a §15, F3), a fixed row registered by group 4 through `HandlerWorld` (P2-12) |
| the state table's getters | the table (ROM data that names functions) | `set_state`, `send_interrupt`, the update | `StateTableWorld::state_hook` (§6) |

## 4. Types (ids T…)

All declarations of this section are in `workers/p4c/scratch/src/types.rs`
(embedded below as compiled) and `player.rs`. "Owner" is the group whose
unit declares and ports the item; the others, 4a, 4b, 4d and wave 5 use
it and may not declare a second one. Module paths:
`bt_game_core::actors::player` (the ids of §4.1 live in the root file
`player.rs`, beside `PlayerSlot`; a record lives with its owner's
module).

### 4.1 The table — fixed (names, representations, owners)

| Id | Type | Original | Owner | Used by | Rule |
|---|---|---|---|---|---|
| T1 | `PlayerSlot(pub i32)` | the index into `D_80135490`; the word +0x184 | 4a group 3 declared it (Q-4a-7); 4c group 1 takes it over | all, 4a, 4b, 4d, wave 5 | O5: the `int` as it travels; `NONE` (-1) is the one "no player" (O4). The form is confirmed; `index()` is new |
| T2 | `TransformationId(pub u8)` | `TransformationId` (`include/transformations.h`); the byte +0x29 of the common block; the catalogue's `TransformationId` | 2 | all, 4a, 4b, 4d, wave 5 | O2: a newtype with the header's constants; the values index tables and pass through switches with a `default:` |
| T3 | `TransformationMask(pub u32)` | `AllowedTransformation`; the catalogue's `TransformationMask` | 2 | 1, 3, 4a | O3; bit `id - 1` (`func_800F543C`) |
| T4 | `PlayerStateId(pub i32)` | `BanjoStateId`; the catalogue's `PlayerStateId` | 3 | all, 4b, 4d | O2; O4: 0 is "no state" for `bs_setState`, the one test |
| T5 | `StateClass(pub i16)` | the halfword +0x02 of a state table row | 3 | 1, 2, 5, 4d | O2: 23 values in the table, compared with literals |
| T6 | `StateTraits(pub u32)` | the word +0x04 of a row | 3 | 1, 2, 5, 4b, 4d | O3; the bits: §7 |
| T7 | `StateScript` (enum) | `BsScriptType` (`include/bs.h`) | 3 | 4d | O2: closed |
| T8 | `StateHook<W>`, `StateRow` | `BsScript`; a row of `D_80117F30` | 3 | 4d | R-hook; R-1.10 |
| T9 | `InterruptId(pub i32)`, `InterruptReply(pub i16)` | the second argument and the result of `func_8009E7C8` | 3 | all, 4a, 4b, 4d, wave 5 | O2 |
| T10 | `InterruptArgs`, `QueuedInterrupt`, `Interrupt` | `BaUnknownC0` (0xF0 bytes); the catalogue's `Interrupt` | 3 | 1 (the `api` fills it), 4d (the hooks read it) | O3: one storage for every interrupt's arguments; O10: the queue copies the first 0x24 bytes but stores only the first word again, the other two keep what the entry held |
| T11 | `PlayerFlagId(pub u8)`, `PlayerFlags` | `BaFlagId`, `BaFlag` | 2 | all, 4d | O2; O1: the bytes stay bytes (`baflag_isTrue` hands the byte out) |
| T12 | `PlayerStateTimerId(pub u8)`, `StateTimers` | `BaStateTimerId`, `BaStateTimerList` | 3 | 2, 4, 5, 6, 4d | O2; ten timers |
| T13 | `StepTimerId(pub u8)`, `StepTimers` | `BaTimer` (`ba/timer`) | 3 | 2, 6, 4d | O2 |
| T14 | `PlayerIntentId(pub u8)` | `BA_INPUT_…` | 2 | 6, 4b | O2 |
| T15 | `PlayerPhysicsMode(pub i32)`, `YawUpdateMode(pub i32)`, `TurnMode(pub i32)`, `PlayerAnimUpdateMode(pub i32)` | `BaPhysicsType`, `YawType`, the word of the block +0xFC, `BaAnimUpdateType` | 4, 4, 4, 5 | 3 (`set_modes`), 4b, 4d | O2: the setters store what they get, the updates switch with other paths |
| T16 | `MovementClass(pub i32)`, `MediumClass(pub i32)` | the results of `func_800F3ED0` and `func_800F40EC` | 2 | 1, 3, 5, 4a, 4b | O2 |
| T17 | `AnchorId(pub i32)` | the second argument of `func_800F3BD0` | 2 | 1, 6, 4a | O2: a `default:` |
| T18 | `AttackKind(pub i32)` | the result of `func_8008EF3C` | 6 | 1, 2, 4a | O2 |
| T19 | `ControlLock(pub u8)`, `ControlLocks` | the first byte of a lock request; the block +0xF0 (eight requests of 0x10 bytes, a count, the kind in force) | 3 | 1, 2, 4a, 4b | O2; O4: 0 is none |
| T20 | `ControlMask(pub u8)`, `ControlMaskStack` | the block +0x48 (three masks and a count) | 3 | 1, 2, 4, 5 | O3; the bits: §7 |
| T21 | `DroneMode(pub u8)` | the bytes +0x00 and +0x01 of the drone block | 3 | 1, 2, 4d | O2 |
| T22 | `ShoesMode(pub u8)` | the byte +0x04 of the shoes | 6 | 1, 2, 5 | O2 |
| T23 | `FirstPersonMode(pub u8)` | the byte +0x10 of the first-person block | 6 | 1, 3, 4 | O2 |
| T24 | `PartyMode(pub u8)` | `D_801354F8` | 1 | all, 4b | O2: handed out as a byte |
| T25 | `DuoState(pub u8)` | the byte +0x00 of the duo block | 1 | 2, 3 | O2 |
| T26 | `OptionalComponent` (enum) | the index of `func_8009AD78` / `func_8009ADF0` | 2 | 1, 4, 5, 6 | O2: closed; the bytes of the block stay bytes (O1) |
| T27 | `EggKind(pub u8)` | `gc/egg`'s index | 6 | 2, 3, 4a | O2 |
| T28 | `AbilityId(pub i32)` | the argument of `func_800C6E38` | 2 (the callee is `subsystems::progress`' ) | 4, 6 | O2 |
| T29 | `HitSphere<W>`, `HitSpheres<W>` | the block +0x114 (three spheres of 0x28 bytes, a saved copy, a byte); the catalogue's `CollisionSpheres` | 4 | 1, 2, 4a, 4d | R-hook; O1 for `has_saved` (the two writers store 0 and 1) |
| T30 | `StateScratch` | +0x15C to +0x177 of the player | 3 | 4d | O3 |
| T31 | `ParkedMember`, `Party` | the elements of `D_801354F0`'s vector (0x3C bytes); `D_801354F0` to `D_80135521` | 1 | 2, 4b | O1 for `controlled` |
| T32 | `HealthEntry`, `HealthTable` | `D_8011B640` (20 entries of 3 bytes), `D_8012B420` | 2 | 1, 4b | – |
| T33 | `PlayerExtent` | the three results of `func_800A3148` | 2 | 1, 3, 4b | O6: returned |
| T34 | `PlayerHandover` | `D_80127040` to `D_80127080` (`core2/1E78170.c`); the return points at its +0x10 are `world::transit`'s (4b §3.2) | 2 | 1, 3, 5, 6 | – |
| T35 | `GroundTracker` | the object of `core2/1E9F060.c` (movement's 37 functions) | 4 | 2, 4b | – |
| T36 | `LifecycleStep` | a call of the four lists of §3.4 | 2 | – | Q-4c-4 |
| T40 | `Player<W>` | `PlayerState` (the catalogue's entry) | 2 (the struct); each block its owner | all, 4d | §3.2 |
| T41 | `Players<W>` | `D_80135490` and the modules' globals | 1 (the roster); each field its owner | all, 4d | §3.3 |

Types that exist and are used, not declared again (grepped the crates and
`mapping/types.toml`): `Vec3`, `ShortVec3` (`bt_core::math::vec3`),
`bt_input::mapping::ControllerButton` (the fourteen buttons the player's
button layer indexes; group 2 confirms that the layer's ids are this
enum's), `bt_input::controller::{InputState, Rumble}`,
`bt_render::lighting::player::{FloorTint, PlayerLightQuery}`,
`bt_render::animation::AnimationController` (the player's animation block
owns one; group 5), `bt_render::gfx::display_list::DisplayList`,
`MarkerId`, `ActorIndex` (stage F), 4b's `CameraRef`, `MapId`,
`SurfaceFlags`, `TriangleHit`, `GameFlag`, `RegionTracker`,
`WorldBoundsCheck`. The catalogue's names are taken where it has an entry
(`TimerAlarm`, `PlayerAnimation`, `PlayerAttach`, `Backpack`,
`FlightBoost`, `Knockback`, `StateTimers`, `Buttons`, `Cough`,
`PlayerFlags`, `Carry`, `ActionInput`, `Lifecycle`, `Interrupt`,
`BackpackPose`, `Roll`, `Yaw`, `StateMachine`, `Stick`, `RootMotion`,
`Wobble`, `PlayerFlagId`, `PlayerIntentId`, `PlayerPhysicsMode`,
`PlayerStateTimerId`, `PlayerStateId`, `YawUpdateMode`,
`PlayerAnimUpdateMode`, `TransformationId`, `TransformationMask`). Three
differ, each with the reason: the catalogue's `CollisionSpheres` is
`HitSpheres` (4a's word for them, N24 and the committed up-call names);
its `Timers` is `StepTimers` (beside `StateTimers` and 4b's game timers);
its `CameraZoneTracker` is 4b's `RegionTracker`. The entries get the Rust
types and these aliases in the owners' fragments.

### 4.2 The declarations (as compiled)

```rust
// ---------------------------------------------------------------- T1..T9: ids

/// T1. A slot of the roster (`D_80135490`, eight entries): the original's
/// `int` [O5]. Declared by group 3 of 4a (Q-4a-7); the form is confirmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerSlot(pub i32);

impl PlayerSlot {
    /// The original's -1: no player.
    pub const NONE: PlayerSlot = PlayerSlot(-1);
    /// The roster's size.
    pub const COUNT: i32 = 8;
    /// Whether the slot is the original's -1 [O4: the one test].
    pub fn is_none(self) -> bool { todo!() }
    /// The slots 0 to 7 in ascending order, as the original's loops.
    pub fn all() -> impl Iterator<Item = PlayerSlot> { (0..Self::COUNT).map(PlayerSlot) }
    /// The index into the roster; panics outside 0..8, where the original
    /// reads beside the array (new in 4c).
    pub fn index(self) -> usize { todo!() }
}

/// T2. What a player is at the moment (`TransformationId`, `transform_e`;
/// the byte at +0x29 of the common block) [O2: a newtype, the values pass
/// through tables and switches with a `default:`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransformationId(pub u8);

impl TransformationId {
    pub const BANJO_KAZOOIE: Self = Self(0x1);
    pub const SNOWBALL: Self = Self(0x2);
    pub const BEE: Self = Self(0x6);
    pub const WASHING_MACHINE: Self = Self(0x7);
    pub const STONY: Self = Self(0x8);
    pub const FIRST_PERSON: Self = Self(0x9);
    pub const BANJO: Self = Self(0xA);
    pub const KAZOOIE: Self = Self(0xB);
    pub const SUBMARINE: Self = Self(0xC);
    pub const MUMBO: Self = Self(0xD);
    pub const GOLDEN_GOLIATH: Self = Self(0xE);
    pub const DETONATOR: Self = Self(0xF);
    pub const VAN: Self = Self(0x10);
    pub const CLOCKWORK_KAZOOIE: Self = Self(0x11);
    pub const TREX_SMALL: Self = Self(0x12);
    pub const TREX_LARGE: Self = Self(0x13);
    /// The mask bit of the transformation (`func_800F543C`: 1 shifted by the id minus one).
    pub fn mask(self) -> TransformationMask { todo!() }
}

/// T3. A set of transformations (`AllowedTransformation`) [O3].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TransformationMask(pub u32);

/// T4. A state of the state machine (`BanjoStateId`; 0 is "no state") [O2;
/// O4: `bs_setState` ignores 0, the one test].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerStateId(pub i32);

impl PlayerStateId {
    /// The original's 0: no change of state.
    pub const NONE: Self = Self(0);
    pub fn is_none(self) -> bool { todo!() }
}

/// T5. The class of a state: the family that shares a session (the halfword
/// +0x02 of a row of the state table, `func_8009CBDC`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StateClass(pub i16);

/// T6. The properties of a state (the word +0x04 of a row, `func_8009CA70`)
/// [O3; R-bit names the bits, §7].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StateTraits(pub u32);

impl StateTraits {
    /// `func_8009CA70`: whether any bit of `mask` is set.
    pub fn has(self, mask: StateTraits) -> bool { todo!() }
}

/// T7. Which of a state's four hooks the state table's getter hands out
/// (`BsScriptType`) [O2: closed, every caller passes a literal].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StateScript { Exit = 0, Enter = 1, Update = 2, Interrupt = 3 }

/// T8. A hook of a state (`BsScript`).
pub type StateHook<W> = fn(&mut W, PlayerSlot);

/// T8. A row of the state table (`D_80117F30`, 12 bytes): ROM content
/// (R-1.10), loaded at run time; the getter's column is `StateTableWorld`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateRow {
    pub id: i16,             // +0x00: the state's own id
    pub class: StateClass,   // +0x02
    pub traits: StateTraits, // +0x04
}

/// T9. An interrupt's code (`func_8009E7C8`'s second argument) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InterruptId(pub i32);

/// T9. What the state answered (the halfword +0x0E of the state block) [O2:
/// `func_8009E830` stores what it gets; the senders compare with 2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InterruptReply(pub i16);

impl InterruptReply {
    /// The value `func_8009E7C8` stores before the handler runs.
    pub const IGNORED: Self = Self(1);
    pub const ACCEPTED: Self = Self(2);
    pub fn is_accepted(self) -> bool { todo!() }
}

// ------------------------------------------------- T10: the interrupt's payload

/// T10. The arguments of an interrupt (the first 0x24 bytes of the block
/// +0xC0; a queued interrupt is a copy of them) [O3: one storage, read by
/// the handler of whatever interrupt arrives; O10: all bytes travel into
/// the queue].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterruptArgs {
    pub values: [f32; 2],         // +0x00, +0x04
    pub position: Vec3,           // +0x08
    pub marker: Option<MarkerId>, // +0x14
    pub words: [i32; 3],          // +0x18, +0x1C, +0x20
}

/// T10. One entry of the deferred queue (0x28 bytes): the arguments and the
/// code (+0x24; 0 is a free entry).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QueuedInterrupt { pub args: InterruptArgs, pub id: InterruptId }

// ---------------------------------------------------------- T11..T16: small ids

/// T11. A flag of a player (`BaFlagId`, an index into the flag block) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerFlagId(pub u8);

/// T12. One of the ten state timers (`BaStateTimerId`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerStateTimerId(pub u8);

impl PlayerStateTimerId {
    pub const COUNT: usize = 10;
    /// Timer 4: the time of invulnerability (`func_8009BDAC`).
    pub const INVULNERABILITY: Self = Self(4);
    /// Timer 7: the ledge grab's cooldown (`func_800976DC`).
    pub const LEDGE_COOLDOWN: Self = Self(7);
    /// Timer 9: the time of invisibility (`_bainvisible_entrypoint_5`).
    pub const INVISIBILITY: Self = Self(9);
}

/// T13. One of the stepped timers of `ba/timer` (`BaTimer`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepTimerId(pub u8);

/// T14. An intent of `bainput` that can be switched off (`BA_INPUT_…`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerIntentId(pub u8);

/// T15. The physics' integrator (`BaPhysicsType`, the word +0x00 of the
/// physics block) [O2: `baphysics_set_type` stores any value].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerPhysicsMode(pub i32);

/// T15. How the yaw follows its ideal (`YawType`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YawUpdateMode(pub i32);

/// T15. How the stick turns the player (the word +0x00 of the block +0xFC) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TurnMode(pub i32);

/// T15. How the animation's time advances (`BaAnimUpdateType`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerAnimUpdateMode(pub i32);

/// T16. How the player moves, 0 to 0x10 (`func_800F3ED0`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MovementClass(pub i32);

/// T16. Whether the player is in the air or under water (`func_800F40EC`:
/// 0, 1 or 2) [O2]. The names of 1 and 2 are the owner's (group 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MediumClass(pub i32);

/// T17. One of the points of a player others ask for (`func_800F3BD0`'s
/// second argument, 0 to 9; other values are the position) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnchorId(pub i32);

/// T18. What the player's current attack is, 0 for none (`func_8008EF3C`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AttackKind(pub i32);

/// T19. A kind of control lock (the first byte of a lock request, 1 to 4;
/// 0 is none) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ControlLock(pub u8);

/// T20. The bits of the control mask (the block +0x48) [O3; R-bit, §7].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ControlMask(pub u8);

/// T21. A request to the drone state (the bytes +0x00 and +0x01 of the drone
/// block) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DroneMode(pub u8);

/// T22. The shoes' mode: 1 none, 2 available, 3 to 5 worn (one per kind) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShoesMode(pub u8);

/// T23. The first-person control's mode: 1 off, 2 available, 3 active [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FirstPersonMode(pub u8);

/// T24. The party's mode (`D_801354F8`; 2 is split up) [O2: the byte is
/// handed out as it is].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartyMode(pub u8);

impl PartyMode { pub const SPLIT_UP: Self = Self(2); }

/// T25. Banjo's and Kazooie's link: 1 together, 2 split, 3 can rejoin,
/// 4 rejoining (the byte +0x00 of the duo block) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DuoState(pub u8);

/// T26. A component of the player that runs only while it is switched on
/// (the index into the block +0xC4, `func_8009AD78`) [O2: closed; every
/// caller passes a literal, and the update names each one].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OptionalComponent {
    Duo = 2, Dust = 3, FaceSequence = 4, Mumbo = 5, RootMotion = 6, FirstPerson = 7,
    EggCursor = 8, Cough = 9, Squash = 10, FirstPersonDraw = 11, Invisibility = 12,
    Shoes = 13, Carry = 14,
}

/// T27. The kind of an egg (`gc/egg`'s index; `func_80094510`) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EggKind(pub u8);

/// T28. An ability the player can learn (`func_800C6E38`'s argument: the
/// offset from the first ability flag) [O2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbilityId(pub i32);

// ----------------------------------------------------------- T29..: records

/// T29. A hit sphere of the player (0x28 bytes).
pub struct HitSphere<W> {
    pub radius: f32,                                              // +0x00
    pub bone: i16,                                                // +0x04
                                                                  // +0x06: padding (O10; P2-69)
    pub anchor: Option<fn(&mut W, PlayerSlot, i16) -> Vec3>,      // +0x08
    pub offset: Vec3,                                             // +0x0C
    pub height: f32,                                              // +0x18
    pub orbit_radius: f32,                                        // +0x1C
    pub orbit_pitch: f32,                                         // +0x20 (the orbit's pitch; P2-69)
    pub orbit_angle: f32,                                         // +0x24
}

/// T30. The words and floats a state keeps for itself (+0x15C to +0x177 of
/// the player) [O3: every state reads and writes the same bytes and a
/// change of state leaves them].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateScratch { pub words: [u32; 4], pub floats: [f32; 3] }

impl StateScratch {
    /// The byte `index` bytes from +0x15C, 0 to 15 (the four words), in the original's byte
    /// order: big-endian, byte 0 is the high byte of `words[0]` (P1-02; 4d's families name their
    /// bytes through it). An index beyond the words panics.
    pub fn byte(&self, index: usize) -> u8 { todo!() }
    /// Stores the byte `index` (as `byte`; P1-02).
    pub fn set_byte(&mut self, index: usize, value: u8) { todo!() }
}

/// T31. A member of the party that is not played now (0x3C bytes of
/// `D_801354F0`'s vector).
#[derive(Clone, Debug, PartialEq)]
pub struct ParkedMember {
    pub transformation: TransformationId, // +0x00
    pub controlled: u8,                   // +0x01 [O1: `func_800F9070` stores its argument]
    pub unknown_02: [u8; 0x1F],           // group 1
    pub entrance: u8,                     // +0x21
    pub map: i16,                         // +0x22 (4b's `MapId`)
    pub position: Vec3,                   // +0x24
    pub rotation: Vec3,                   // +0x30
}

/// T32. Current and highest health of one transformation (3 bytes of
/// `D_8011B640`, 20 entries).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealthEntry { pub unknown_00: u8, pub current: u8, pub max: u8 }

/// T33. The axis-aligned box and cylinder others push the player out of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerExtent { pub radius: f32, pub centre_y: f32, pub height: f32 }
```

### 4.3 Placeholders of shared structs (L1) — fixed (who names)

| Struct | Placeholder | Named by |
|---|---|---|
| `Player<W>` | `unknown_190` (`unknown_178` is `plunge_speed`, P4-08) | the first unit that touches them (a question against this plan if two do) |
| `Player<W>` | `held` (the name) | group 2, from the writers it finds (`func_800F8200`'s callers) |
| `Interrupt` | `unknown_24` | group 3 |
| `HitSphere<W>` | `unknown_06` | group 4: padding, dropped (P2-69) |
| `ParkedMember` | `unknown_02` (0x1F bytes) | group 1 |
| `HealthEntry` | `unknown_00` | group 2 |
| every block | its fields | its owner (§3.2); the methods of §5.4.1 whose name is a byte or an offset (`byte_09`, `float_40`, …) are **placeholders of the same kind**: the owner renames each by meaning in its unit plan, and the callers' planners use the new name (listed in Q-4c-7) |

## 5. Functions and world traits (ids F…)

### 5.1 R-player: where a function of the player lives and how it is reached — fixed (Q-4c-1)

Every function of the original takes the player's pointer (or the slot)
and reaches whatever block it likes. In Rust a function has one of four
levels; its level decides its form and how a second module calls it.

| Level | The function touches | Form | Called from another module |
|---|---|---|---|
| 1, block | one block of one player | a method on the block's type (`Yaw::get`, `PlayerFlags::set`) | directly |
| 2, player | several blocks or the header of one player; ROM tables of the player (`state_table`, `form_data`) come as parameters | a method on `Player<W>`, in an `impl` block in the owner's file | directly |
| 3, roster | the roster, the party, the handover, the health table, another player: any state of `Players<W>` and nothing else | a method on `Players<W>` or on the part it touches, or a free function whose **only bound is `PlayersState`** (`&W` when it only reads) | directly |
| 4, world | anything else: an up-call into another core module, a lower service (the frame time, the input, sounds, the model), a hook, a state's change | a free function `fn name<W: PlayersState + …>(world: &mut W, player: PlayerSlot, …)` | through the **owner module's service trait** (§5.2), one stub |

- **This is R-reach of 4b made concrete for the player**: the eleven
  modules are core modules, a call between them is a trait method,
  whichever is ported first; and, as 4b reads the framework's state and
  its `ActorWorld`-only functions directly, the levels 1 to 3 are the
  player's state and are read and written directly by everything that
  works on a player.
- **Who may name `PlayersState`:** the eleven modules of 4c, their leaves,
  `player::states` and `actors::transformations` (4d): the code whose
  original takes the player's pointer. Everything else (4a, 4b, the other
  leaves of 4d, wave 5) reaches the player through the service traits
  only, also for what is level 1 to 3 here.
- **R-outside.** Where an outside caller needs a level 1 to 3 function,
  the owner module's service trait gets a method for it, derived
  mechanically so that two planners write the same one: the name is the
  block's field name, an underscore and the method's name for a block
  method (`state_current`, `control_locks_top`, `collision_water_height`),
  the method's name for a player or roster method (`is_locked`,
  `next_position`); the first parameter is `player: PlayerSlot` (none for a
  roster method), the rest and the result are the method's; `&mut self`.
  The concrete `World` forwards it. §5.2.1 already holds the ones 4a and
  4b named themselves and a few written out as "(outside)"; where a
  written-out name differs from the derived one, the written one holds.
- **The level is the owner's finding**; the levels of the shared
  functions are fixed by where §5.4.1 and §5.2 put them. A function that
  §5.4.1 lists as a method and that turns out to need the world is a
  question against this plan (it changes its callers' bounds).
- **A player is passed as its slot**, never as `&mut Player` beside the
  world (4a's rejected form). A level-4 function reads through
  `world.player(slot)`, writes through `world.player_mut(slot)`, and holds
  neither across a call that takes the world.
- **The oracle:** levels 1 to 3 run for real under `allow` (the case's
  player holds the blocks they touch); a level-4 callee of another module
  is a stub that returns what the specification draws (O13), which is
  also how a state's decision is observed (the call `set_state(next)`).

**R-facade (Q-4c-2).** `core2/1ECE0B0.c` has 125 functions that only look
the player up by its slot and call one function with it, and
`core2/1E691A0.c` 81 that call one function with the main player's slot
(§5.4.2). In Rust the player is its slot, so:

- a by-slot wrapper is **merged with its callee**: one item, both
  `doc(alias)` (the mapping's "merged with"); it has no body of its own;
- a main-player wrapper is a function of `player::api` with the callee's
  signature less the slot (level 3 if the callee is level 1 to 3, else
  level 4);
- a service method stands for a callee **and** its wrappers: the caller's
  adapter stubs the address its original calls. Where the outside calls
  the wrapper, the method is in `PlayerWorld` under the wrapper's name
  (the names 4a and 4b fixed); where the player's own code calls the
  callee, the method is in the callee's module's trait.

**R-up** (4a, 4b) holds for everything this plan does not list: a group
adds a method to a service trait for each callee it needs, after a grep of
this plan, the 4a and 4b plans and the other groups' plans for the
original's name; the callee's mapping target decides the trait (the
player's module, not `actors::player` as a whole: the split of Q-4b-4).

### 5.2 The traits — fixed (the methods listed; R-up adds the rest)

Declared in `workers/p4c/scratch/src/traits.rs` and `player.rs`;
compiled. Each service trait lives in the root file of its module
(`actors/player/party.rs` holds `Party` and `PartyWorld`; Q-4b-2), has no
supertrait and no `doc(alias)`; a method takes `&mut self` and is one
stub. The tables are generated from the compiled declarations.

**F1 `PlayersState`**: the state trait (§3.3): 2 required and 2 provided
methods.

#### 5.2.1 Service traits of the player's modules

**`StateTableWorld`** (1 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009CAAC`, `func_8009CAF8`, `func_8009CB90`, `func_8009CB44` | `state_hook(&mut self, state: PlayerStateId, script: StateScript) -> Option<StateHook<Self>>` | The hook of a state for a script (the row's getter, called with the script's number); `None` for a row without a getter or a getter that hands out NULL. |

**`PartyWorld`** (35 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_800F54E4` | `main_player(&mut self) -> PlayerSlot` | The main player's slot; `NONE` before there is one. |
| `func_800F5898` | `slot_count(&mut self) -> i32` | The number of slots. |
| `func_800F6BE4`, `func_800F53E4` | `slot_in_use(&mut self, player: PlayerSlot) -> bool` | Whether the slot is one of the eight and holds a player. |
| `func_800F65D0`, `func_8008DAA8` | `is_controlled(&mut self, player: PlayerSlot) -> bool` | Whether the player is the main player; in the level 0x1B every player is. |
| `_plsu_entrypoint_1` | `slot_of_transformation(&mut self, transformation: TransformationId) -> PlayerSlot` | The first slot in use with the transformation; `NONE` otherwise. |
| `func_800F8B88` | `party_mode(&mut self) -> PartyMode` | The party's mode, the byte as it is. |
| `func_8008E23C` | `is_split_up(&mut self) -> bool` | Whether the party is split up (the mode is 2). |
| `func_800F8DA8` | `member_is_parked(&mut self, who: TransformationId) -> bool` | Whether a member of the transformation is parked. |
| `func_800F8EE4` | `park_member(&mut self, player: PlayerSlot)` | Parks the player of a slot: updates its member's record or adds one. |
| `func_800F8E78` | `unpark_member(&mut self, who: TransformationId)` | Removes the parked member of a transformation. |
| `func_800F8EBC` | `unpark_player(&mut self, player: PlayerSlot)` | `unpark_member` of the transformation of a slot's player. |
| `func_800F9070` | `set_member_controlled(&mut self, who: TransformationId, controlled: i32)` | Stores a parked member's "controlled" byte. |
| `func_800F8F3C` | `place_parked_pair(&mut self)` | While split up: gives the parked Banjo and Kazooie the places they were left at. |
| `func_800F8A5C`, `func_800F8A80` | `parked_map(&mut self, who: TransformationId) -> i16`<br>`parked_entrance(&mut self, who: TransformationId) -> u8` | The map and the entrance of a parked member. |
| `func_800F8AA4` | `controlled_member(&mut self) -> TransformationId` | The transformation of the first controlled parked member; 0 without one. |
| `func_800F89E4` | `left_at(&mut self, who: TransformationId) -> (Vec3, i32)` | Where Banjo or Kazooie was left, and the map. **[D]** |
| `func_800F89BC` | `follower_transformation(&mut self) -> TransformationId` | 0xB while split up, else 1. **[D]** |
| `func_800F8B64` | `party_byte_f9(&mut self) -> i32` | The party's byte `D_801354F9`. |
| `func_800F9110` | `set_party_byte_fd(&mut self, value: i32)` | Stores the party's byte `D_801354FD`. |
| `func_800F99E8` | `swap_running(&mut self) -> bool` | Whether a swap of the party runs. |
| `func_800F73C4` | `init_players(&mut self, count: i32)` | Empties the roster and makes the map's first players (`count` of them outside a cutscene, at least one). |
| `func_800F732C` | `remove_all_players(&mut self)` | Removes every player, the clockwork Kazooies first. |
| `func_800F6140`, `func_800F61E4`, `func_800F6204` | `spawn_player(&mut self, controller: i32) -> PlayerSlot` | A new player in the first free slot, for a controller (-1: none); slot 0 when all are taken, as the original. |
| `func_800F6224` | `spawn_partner(&mut self, of: PlayerSlot) -> PlayerSlot` | A new player beside the one of `of`, with its controller, position and yaw. |
| `func_800F759C` | `remove_player(&mut self, player: PlayerSlot)` | Removes the player; during the players' update only marks it as leaving. |
| `func_800F8128` | `set_main_player(&mut self, player: PlayerSlot)` | Makes the slot the main player and tells the views. |
| `func_800F84FC` | `update_players(&mut self)` | A frame of all players: they push each other apart, each one's update, the party's, the health display on a change of the main player, the removal of the leaving ones. |
| `func_800F5008` | `draw_players(&mut self, list: &mut DisplayList)` | Draws the opaque players and collects the others. |
| `func_800F50D0` | `draw_players_last(&mut self, list: &mut DisplayList)` | Draws the collected players, the farthest from the view first. |
| `func_800F51CC` | `draw_player_overlays(&mut self)` | Each active player's overlays (the egg cursor, the first person's). |
| `_baduo_entrypoint_2` | `duo_partner(&mut self, player: PlayerSlot) -> PlayerSlot` | The slot of the other of Banjo and Kazooie; 0 for another transformation. **[D]** |
| `_baduo_entrypoint_7` | `set_duo_state(&mut self, player: PlayerSlot, state: DuoState)` | Sets the pair's state and does what entering it asks for. |
| `_baduo_entrypoint_15`, `_baduo_entrypoint_17`, `_baduo_entrypoint_18`, `_baduo_entrypoint_20` | `split_off(&mut self, player: PlayerSlot, how: SplitOff, at: &Vec3, yaw: f32)` | The four ways a second player leaves the first at a point (as a clockwork Kazooie, as a plain partner, as Mumbo, as the golden goliath with a yaw); group 1 names them. |
| `_baduo_entrypoint_19` | `rejoin_after_mumbo(&mut self, player: PlayerSlot)` | Mumbo's player goes and the first player is played again. |

**`PlayerWorld`** (63 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_800F6438` | `is_present(&mut self, player: PlayerSlot) -> bool` | Whether the slot holds a player in play (the word as it is, 0 for an empty slot). |
| `func_80090128` | `main_player_present(&mut self) -> i32` | `is_present` of the main player, as the word. |
| `func_800F6478`, `func_800F424C` | `is_noticeable(&mut self, player: PlayerSlot) -> bool` | Whether the actors may notice the player: in play, not in a state with the traits 4 or 0x2000, not locked, its marker collidable, its input not frozen (and, for a player that is not controlled, the main player not a locked clockwork Kazooie). |
| `func_80090150` | `main_player_noticeable(&mut self) -> i32` | `is_noticeable` of the main player, as the word. |
| `func_800F5A00`, `func_800F3BB0` | `player_position_of(&mut self, player: PlayerSlot) -> Vec3` | Where the player is. |
| `func_8008FE68` | `player_position(&mut self) -> Vec3` | Where the main player is. |
| `func_800F5410` | `transformation_of(&mut self, player: PlayerSlot) -> TransformationId` | The player's transformation. |
| `func_8008FD48` | `main_player_transformation(&mut self) -> TransformationId` | The main player's transformation. |
| `func_800F64A4` | `has_transformation_in(&mut self, player: PlayerSlot, transformations: TransformationMask) -> bool` | Whether the player's transformation is in the mask. |
| `func_8008FF6C`, `func_800F5C94` | `main_player_movement_class(&mut self) -> MovementClass` | The main player's movement class. |
| `func_800F5F24`, `func_800F5F50` | `yaw_of(&mut self, player: PlayerSlot) -> f32`<br>`ideal_yaw_of(&mut self, player: PlayerSlot) -> f32` | The player's yaw; the yaw it turns to. |
| `func_800F5AE0` | `pitch_of(&mut self, player: PlayerSlot) -> f32` | The player's pitch. |
| `func_800F5A2C`, `func_800F3BD0` | `anchor_position(&mut self, player: PlayerSlot, anchor: AnchorId) -> Vec3` | One of the player's anchors. |
| `func_8008FE94` | `main_player_anchor(&mut self, anchor: AnchorId) -> Vec3` | An anchor of the main player (4a group 1's `player_point`). |
| `func_800F57C0` | `hit_sphere_count(&mut self, player: PlayerSlot) -> i32` | The number of hit spheres of a player, 3. **[D]** |
| `func_800F5794`, `func_800F3B3C` | `hit_sphere(&mut self, player: PlayerSlot, index: i32) -> (Vec3, f32)` | Where a hit sphere is, and its radius. |
| `func_800F57F0`, `func_800F3B90` | `first_hit_sphere(&mut self, player: PlayerSlot) -> (Vec3, f32)` | `hit_sphere` of the first sphere. |
| `func_8008FE3C` | `main_player_hit_sphere(&mut self) -> (Vec3, f32)` | The main player's first hit sphere. |
| `func_800F5BC4` | `aim_offset(&mut self, player: PlayerSlot) -> (Vec3, f32)` | The player's aim offset and its reach. |
| `func_800F5BF0` | `add_aim_offset(&mut self, player: PlayerSlot, point: &mut Vec3) -> f32` | Adds the player's position and aim offset to `point`; returns the reach. |
| `func_800F5B64` | `collision_point(&mut self, player: PlayerSlot) -> (Vec3, f32)` | The player's position raised by the collision's first size, and the second size. Group 4 names the pair. **[D]** |
| `func_800F6774` | `can_interact(&mut self, player: PlayerSlot) -> bool` | Whether nothing keeps the player from interacting: no lock, no frozen input, not walking to a target as a drone, no state with the trait 4, the party not swapping, no map change under way. |
| `func_800F4B8C`, `func_800F3930` | `can_talk(&mut self, player: PlayerSlot, transformations: TransformationMask, classes: u32) -> bool` | Whether the player can be talked to: `can_interact`, the transformation allowed, stable (or in one of the movement classes), not attacking, not in a special sequence. |
| `func_800F4BB8`, `func_800F3A78` | `can_talk_on_button(&mut self, player: PlayerSlot, transformations: TransformationMask, classes: u32) -> bool` | As `can_talk`, for a talk started with the button: also the stick at rest and the button taken. |
| `func_800F5FA8`, `func_800F5FE0` | `take_talk_button(&mut self, player: PlayerSlot) -> bool`<br>`cancel_talk(&mut self, player: PlayerSlot) -> bool` | Lock the talk button for a frame; free it. Both answer 1. |
| `func_800F52B8`, `func_8008EF3C` | `attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind` | The player's attack on a target; `NONE` (0) without one. |
| `func_800F55D0` | `standing_on(&mut self, player: PlayerSlot) -> Option<MarkerId>` | The marker the player stands on. |
| `func_800F5680` | `floor_normal_of(&mut self, player: PlayerSlot) -> Vec3` | The normal of the floor under the player. |
| `func_800F5470` | `climb_bottom_of(&mut self, player: PlayerSlot) -> Vec3` | The lower end of the player's climb target. |
| `func_800F5CC0`, `func_800F5CEC` | `stick_angle_of(&mut self, player: PlayerSlot) -> f32`<br>`stick_distance_of(&mut self, player: PlayerSlot) -> f32` | The player's stick: its angle, how far it is pushed. |
| `func_800F6C5C` | `is_stable(&mut self, player: PlayerSlot) -> bool` | Whether the player is stable. |
| `func_800F6D24` | `is_locked(&mut self, player: PlayerSlot) -> bool` | Whether a control lock is on the player. |
| `func_800F5B0C` | `control_lock_of(&mut self, player: PlayerSlot) -> ControlLock` | The kind of the player's top control lock. |
| `func_800F82D4`, `func_800F457C` | `set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` | Pops the player's control lock (0) or pushes one. |
| `func_80090708` | `set_main_player_control_lock(&mut self, lock: ControlLock)` | `set_control_lock` of the main player. |
| `func_800F8300`, `func_800F45B0` | `set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` | Pushes a control lock with a target. |
| `func_800F8004` | `input_frozen(&mut self, player: PlayerSlot) -> bool` | Whether the player's input is frozen: all buttons locked (or the buttons' byte +0x09) and the stick frozen (or its byte +0x65). |
| `func_80090658`, `func_800F7F98` | `set_input_frozen(&mut self, frozen: bool)` | Freezes or frees the main player's buttons and stick [O1: the argument is only tested]. |
| `func_800F8294`, `func_800F452C` | `place(&mut self, player: PlayerSlot, position: &Vec3)` | Puts the player at a point: the position, the collision, the water state, the camera's blocks and the common state follow. |
| `func_800F832C`, `func_800F45E0` | `set_rotation(&mut self, player: PlayerSlot, rotation: &Vec3)` | Sets the player's pitch, yaw and roll at once. |
| `func_800F8418`, `func_800F4648` | `move_to(&mut self, player: PlayerSlot, position: &Vec3)` | Makes the player's next move lead to the point. |
| `func_800F4924`, `func_800A17A8` | `change_health(&mut self, player: PlayerSlot, delta: i32)` | Changes the player's health by a (negative: damage) amount. |
| `func_800F4EC8` | `push_out_of_cylinder(&mut self, player: PlayerSlot, centre: &Vec3, top: f32, bottom: f32, radius: f32)` | Pushes the player out of a cylinder (the centre, the top and bottom above it, the radius), at a speed scaled by the player's size. The push itself (`func_8009F860`) is 4b-2's item, which this method calls (P2-39). |
| `func_800F4F34` | `push_out_of_sphere(&mut self, player: PlayerSlot, centre: &Vec3, height: f32, radius: f32)` | Pushes the player out of a sphere (the centre raised by `height`, the radius). The push itself (`func_8009FA20`) is 4b-2's item, which this method calls; 4c-2's `sphere_extent` (P) names the radius (P2-39). |
| `func_8008FB58` | `push_main_player_out_of_sphere(&mut self, centre: &Vec3, height: f32, radius: f32)` | `push_out_of_sphere` of the main player. |
| `func_800F5EF8` | `camera_of(&mut self, player: PlayerSlot) -> Option<CameraRef>` | The player's camera. |
| `func_8008FFE8` | `main_player_camera(&mut self) -> Option<CameraRef>` | The main player's camera. |
| `func_800F6640` | `is_drawn(&mut self, player: PlayerSlot) -> bool` | Whether the player's model is shown and the control mask lets it be drawn. |
| `func_800F6690` | `model_shown_in_own_view(&mut self, player: PlayerSlot) -> i32` | The model's byte +0x18 (`PlayerModel::shown_in_own_view`, P2-72), as it is. |
| `func_800F51F0` | `model_to_world(&mut self, player: PlayerSlot)` | `func_80093504` of the player's model (4c-5's name, P2-72). |
| `func_800F4B4C` | `state_lacks_trait_200000(&mut self, player: PlayerSlot) -> bool` | Whether the player's state lacks the trait 0x200000. |
| `func_800F711C` | `is_not_drone(&mut self, player: PlayerSlot) -> bool` | Whether the player's state is not a drone state (lacks the trait 8). |
| `func_800F68B8` | `is_walking_as_drone(&mut self, player: PlayerSlot) -> bool` | Whether the player is a drone that walks to a target (mode 1). |
| `func_800F682C` | `can_be_interrupted(&mut self, player: PlayerSlot) -> bool` | Whether the player can take an interrupt from the world now: not locked, noticeable, not invulnerable, in a state with an interrupt hook. |
| `func_80090038` | `interrupt_58_at(&mut self, position: &ShortVec3, marker: MarkerId)` | Sends the interrupt 0x58 with a position (whole units, converted) to the player whose marker it is. |
| `func_8008FE14`, `func_800F5704` | `held_item(&mut self) -> i32` | The actor id of what the main player carries; 0 for nothing. |
| `func_8008FDEC`, `func_800F56D8` | `held_item_marker(&mut self) -> Option<MarkerId>` | The marker of what the main player carries. |
| `func_80090818`, `func_800F87A4` | `held_item_ready(&mut self) -> bool` | If the main player carries something in a state with the trait 0x400: sends the interrupt 0x16; whether it was accepted. |
| `func_800902E4`, `func_800F7200` | `offers_item(&mut self, position: &Vec3, radius: f32, item: i32, receiver: MarkerId) -> bool` | Whether the main player, within `radius` of the point (a negative radius: anywhere), hands the item to the receiver (`func_8008F568`). |
| `func_80090768`, `func_800F83B8` | `hand_over_to(&mut self, position: &Vec3)` | `func_800A3514` of the main player with a point; group 2 names it. |

**`PlayerInputWorld`** (14 methods)

| Original | Rust item | Contract |
|---|---|---|
| `bakey_held` | `button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool` | Whether the button is down; `false` while its lock of the last frame holds. |
| `bakey_pressed` | `button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool` | Whether the button went down in this frame; `false` while locked. |
| `bakey_getControllerIndex`, `func_800F54F0` | `controller_of(&mut self, player: PlayerSlot) -> i32` | The controller the player's buttons are read from. |
| `bakey_setControllerIndex` | `set_controller(&mut self, player: PlayerSlot, controller: i32)` | Sets it. |
| `bastick_getAngleRelativeToBanjo` | `stick_angle_in_view(&mut self, player: PlayerSlot) -> f32` | The stick's angle turned by the view of the player's camera. |
| `bainput_should_beak_barge`, `bainput_should_enter_first_person`, `bainput_should_exit_first_person`, `bainput_should_rotate_camera_left`, `bainput_should_rotate_camera_right` | `wants(&mut self, player: PlayerSlot, intent: Intent) -> bool` | The intents two modules ask for. |
| `bainput_func_80097B4C` | `holds_r(&mut self, player: PlayerSlot) -> bool` | The R button held for nine frames or more. |
| `bainput_func_80097C7C`, `bainput_func_80097D28` | `tapped_r(&mut self, player: PlayerSlot, frames: i32) -> bool` | The R button tapped (let go in less than `frames`, 9 or 7), while the player is noticeable and the intent 6 is off (P2-62). |
| `func_8008D1B0`, `func_8008D370`, `func_8008D3B0`, `func_8008D568`, `func_8008D694` | `move_ready(&mut self, player: PlayerSlot, which: MoveCheck) -> bool` | Whether a move is learned and the player's state lets it start; group 2 names the moves. |
| `func_8008D40C` | `can_rejoin(&mut self, player: PlayerSlot) -> bool` | Whether Banjo and Kazooie can rejoin: split up, both stable and near each other, no swap running. |
| `func_8008E454` | `may_move(&mut self, player: PlayerSlot) -> bool` | Whether the player may move: outside a cutscene, or in a loaded map section. **[D]** |
| `func_8008DAE8` | `faces_away_from(&mut self, player: PlayerSlot, target: &Vec3, tolerance: f32) -> bool` | Whether the player faces away from the target within a tolerance (it reads the main player's yaw). |
| `func_8008DC90` | `aims_at(&mut self, player: PlayerSlot, target: &Vec3, tolerance: f32) -> bool` | Whether the main player's pitch and yaw point at the target within a tolerance (`f32`, P2-63). |
| `_bamotor_entrypoint_0`, `_bamotor_entrypoint_1`, `_bamotor_entrypoint_2`, `_bamotor_entrypoint_3` | `rumble(&mut self, player: PlayerSlot, request: RumbleRequest)` | Rumble on the player's controller: one `RumbleRequest` variant per motor entry, `f32` fields named after `bt_input`'s ported functions (4c-2's T7, F19; P1-09). The one door; every caller passes the request. |

**`VitalsWorld`** (7 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_800A1718` | `health(&mut self, player: PlayerSlot) -> i32` | The player's health: its own in a deathmatch, else its transformation's. |
| `func_800A1760` | `max_health(&mut self, player: PlayerSlot) -> i32` | The highest health, as `health`. |
| `func_800A17A8` | `change_health(&mut self, player: PlayerSlot, delta: i32)` | Changes the health by an amount; damage is dropped while the vitals' switch `D_80127092` is on; the cheats 9 and 4 fill it up and start a timer; the display is told. |
| `func_800A1870` | `set_health(&mut self, player: PlayerSlot, value: i32)` | Sets the health to a value and tells the display. |
| `func_800D517C` | `init_health(&mut self)` | Fills the health table: each transformation's base and the extra honeycombs. |
| `func_800CF264` | `update_air(&mut self)` | A frame of the air while the world plays. |
| `func_800CF840` | `pause_air(&mut self, paused: i32)` | Pauses or resumes the air's timer. |

**`LifecycleWorld`** (23 methods)

| Original | Rust item | Contract |
|---|---|---|
| – | `run_step(&mut self, player: PlayerSlot, step: LifecycleStep)` | The lifecycle's own calls of the blocks' init, free, update, draw and defragmentation functions, in the original's order (R-lifecycle, §3.4). One stub per step, at the step's original. |
| `func_800F43A8` | `new_player(&mut self, slot: PlayerSlot)` | A new player for a slot: every block zeroed, then initialised; in play. |
| `func_800F3880`, `func_80098E64` | `free_player(&mut self, player: PlayerSlot)` | Hands the player's state over to the next map, leaves the state (state 0x5A), frees every block and the player. |
| `func_800F468C`, `func_800991B0` | `update_player(&mut self, player: PlayerSlot)` | A frame of a player that is in play and not held, while the world plays. |
| `func_80098BA8` | `draw_player(&mut self, player: PlayerSlot, list: &mut DisplayList)` | Draws the player's model if the control mask lets it. |
| `func_80098BE0` | `draw_overlays(&mut self, player: PlayerSlot)` | The player's overlays in its own pane. |
| `func_800F44DC` | `set_active(&mut self, player: PlayerSlot, active: i32)` | Sets "in play" and shows or hides the player's camera pane. |
| `func_800F452C` | `place(&mut self, player: PlayerSlot, position: &Vec3)` | As `PlayerWorld::place`. |
| `_basetup_entrypoint_2` | `enter_map(&mut self, player: PlayerSlot)` | Places a new player where the map is entered and in the state its arrival asks for; out of play without an entrance. |
| `func_800A3410` | `set_transformation(&mut self, player: PlayerSlot, transformation: TransformationId)` | Makes the player a transformation (the common state's byte and what follows from it); group 2 fixes the contract. |
| `func_800F40EC` | `medium_class(&mut self, player: PlayerSlot) -> MediumClass` | 0, 1 or 2: in the air or under water, from the state's traits (the submarine: from the water's depth; the jump state asks its own function). |
| `func_800F3ED0`, `func_800F5C94` | `movement_class(&mut self, player: PlayerSlot) -> MovementClass` | The movement class, 0 to 0x10: from two flags, the state's class, the shoes, the state, and at last whether the player attacks. |
| `func_800F424C` | `is_noticeable(&mut self, player: PlayerSlot) -> bool` | As `PlayerWorld::is_noticeable`. |
| `func_800F3930`, `func_800F3A78` | `can_talk(&mut self, player: PlayerSlot, transformations: TransformationMask, classes: u32) -> bool`<br>`can_talk_on_button(&mut self, player: PlayerSlot, transformations: TransformationMask, classes: u32) -> bool` | As `PlayerWorld::can_talk` and `can_talk_on_button`. |
| `func_800F3BD0` | `anchor_position(&mut self, player: PlayerSlot, anchor: AnchorId) -> Vec3` | As `PlayerWorld::anchor_position`: the anchors 1 to 9 are points of the model, the main sphere's or the position's vector; the anchor 5 is the position raised by the transformation's head height; others the position. |
| `func_800F3B3C` | `hit_sphere(&mut self, player: PlayerSlot, index: i32) -> (Vec3, f32)` | As `PlayerWorld::hit_sphere`. |
| `func_800A3048` | `size_factor(&mut self, player: PlayerSlot) -> f32` | The player's size factor (the cheat 7). |
| `func_800A3148` | `extent(&mut self, player: PlayerSlot) -> PlayerExtent` | The cylinder others push the player out of. |
| `func_800A30B4` | `extent_box(&mut self, player: PlayerSlot) -> (Vec3, Vec3)` | The box of that cylinder, as two corners relative to the player. |
| `func_800A3970` | `hurt_sound(&mut self, player: PlayerSlot, sound: i32) -> bool` | Plays the hurt sound (0: the transformation's own) unless one played a short while ago; a clockwork Kazooie gets the interrupt 0x1F. |
| `func_8009EA2C` | `is_dragon_kazooie(&mut self) -> bool` | Whether Kazooie is a dragon (a game flag). |
| `func_8009919C` | `defer_call(&mut self, player: PlayerSlot, hook: fn(&mut Self, i32), argument: i32) where Self: Sized` | Sets the call the next update makes once after every block. |

**`StateMachineWorld`** (32 methods)

| Original | Rust item | Contract |
|---|---|---|
| `bs_setState` | `set_state(&mut self, player: PlayerSlot, state: PlayerStateId)` | Nothing for `NONE`; else the current state's exit hook, the change (previous, current, next), the new state's enter hook. |
| `func_8009E7C8`, `func_800F7B9C` | `send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply` | Delivers an interrupt to the current state's interrupt hook; the answer (`IGNORED` without a hook). |
| `func_800F7C58`, `func_800F78C8` | `send_interrupt_with_word(&mut self, player: PlayerSlot, interrupt: InterruptId, word: i32) -> InterruptReply` | `send_interrupt` with the first word set (the second original: the interrupt 0x17). |
| `func_800F7C0C` | `send_interrupt_with_value(&mut self, player: PlayerSlot, interrupt: InterruptId, value: f32) -> InterruptReply` | With the first float set. |
| `func_800F7CF4` | `send_interrupt_at(&mut self, player: PlayerSlot, interrupt: InterruptId, position: &Vec3) -> InterruptReply` | With the position set. |
| `func_800F7BC8` | `send_interrupt_from(&mut self, player: PlayerSlot, interrupt: InterruptId, marker: Option<MarkerId>) -> InterruptReply` | With the marker set. |
| `func_8009989C` | `queue_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId)` | Keeps an interrupt and its arguments for a later frame; nothing if it is queued already or the five entries are taken. |
| `func_80099B94` | `answer_interrupt(&mut self, player: PlayerSlot)` | The answer most states give to an interrupt: a switch over about ninety codes that sets flags, changes health, asks the drone, and ends in a reply and a change of state. |
| `func_8009AB78` | `answer_interrupt_carrying(&mut self, player: PlayerSlot)` | The interrupt hook of the states that can carry: two codes of its own, else the held thing is let go and `answer_interrupt`. |
| `func_80099AA8` | `answer_interrupt_later(&mut self, player: PlayerSlot)` | The interrupt hook of the states that take none now: some codes are queued, some answered, the rest ignored. |
| `func_800F608C` | `force_state(&mut self, player: PlayerSlot, way: i32)` | One of five ways to put the player into the state its transformation rests in (1: at once; 2 to 5: with an arrival of the handover set for the change). |
| `func_800F521C` | `rest_and_lock(&mut self, player: PlayerSlot, lock: ControlLock)` | The resting state, then `set_control_lock`. |
| `func_800F7664` | `give_item(&mut self, player: PlayerSlot, item: i32, amount: i32)` | The interrupt 0x7D with two words: an item and an amount for the player. |
| `func_800F796C`, `func_800F798C`, `func_800F79DC`, `func_800F7A2C` | `hit(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool` | The interrupts 0x1F, 0x21 and 0x20: a hit of a kind that costs health, from nowhere (`HitSource::Unlocated { side }`, the side word of `func_800F798C`), from a marker, from a point; whether it was accepted (Q-4c3-4, APPLY_DECISIONS #4). |
| `func_800F76B0`, `func_800F7700` | `push(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool` | The interrupts 0x24 and 0x23: a push without damage, from a marker or a point; `push` takes only those two, the concrete `World` panics on `HitSource::Unlocated` (Q-4c3-4). |
| `func_800F7844`, `func_800F7750`, `func_800F77E8`, `func_800F7814` | `throw_from(&mut self, player: PlayerSlot, point: &Vec3, speed: f32, fall: f32, strong: bool) -> bool` | The interrupts 0x2D and 0x98: thrown away from a point with two speeds. |
| `func_800F7A7C` | `shoot(&mut self, player: PlayerSlot, shooter: i32, kind: i32, damage: i32, from: &Vec3) -> bool` | The interrupt 0x4E: a hit in a deathmatch (the shooter's word, a kind, the damage, a point). |
| `func_800F7DE8` | `interrupt_48(&mut self, player: PlayerSlot, marker: Option<MarkerId>, word: i32) -> bool` | The interrupt 0x48 with a marker and a word; group 3 names it. |
| `func_800F8730` | `transform(&mut self, player: PlayerSlot, transformation: TransformationId) -> bool` | The interrupt 0xA: become a transformation; if accepted and it differs, the map restarts as it. |
| `func_800F87A4` | `held_item_ready(&mut self, player: PlayerSlot) -> bool` | As `PlayerWorld::held_item_ready`, for a slot. |
| `func_8009F354` | `fall_state(&mut self, player: PlayerSlot) -> PlayerStateId` | Marks the player as "falling handled" (flag 0xF) and hands out the state its transformation falls in, `NONE` if set already or in that state. |
| `bs_getTypeOfJump` | `jump_state(&mut self, player: PlayerSlot) -> PlayerStateId` | The state a press of the jump button starts. |
| `func_800A055C`, `func_800A04F4` | `attack_state(&mut self, player: PlayerSlot, state: PlayerStateId, in_air: bool) -> PlayerStateId` | The state a press of the attack button starts on the ground, in the air; `state` if none. |
| `func_800A01F8` | `state_from_buttons(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId` | The state the buttons ask for (jump, attack, beak barge, first person); `state` if none. |
| `func_800A02DC` | `state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId` | The state the player's flags ask for once it is stable; clears flag 0xF. |
| `func_8009FFD8` | `set_modes(&mut self, player: PlayerSlot, animation: PlayerAnimUpdateMode, yaw: YawUpdateMode, turn: TurnMode, physics: PlayerPhysicsMode)` | Sets the animation's, the yaw's, the turn's and the physics' mode at once. |
| `func_80091EF0` | `signal_death(&mut self, player: PlayerSlot)` | The player died: the death trigger fires now, or waits for the cutscene's end. |
| `_badrone_entrypoint_14`, `_badrone_entrypoint_15`, `_badrone_entrypoint_16` | `walk_to(&mut self, player: PlayerSlot, target: &Vec3, pace: WalkPace)` | Makes the player walk to a point as a drone: at a speed, within a time, at a speed worked out as a time. |
| `_badrone_entrypoint_13` | `retarget_walk(&mut self, player: PlayerSlot, target: &Vec3)` | Changes the target of a walk that runs. |
| `_badrone_entrypoint_17`, `_badrone_entrypoint_29` | `drone_state(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId` | Asks the drone for a mode and hands out the drone state of the player's transformation; the modes with a value or a point take them. **[D]** |
| `_badata_entrypoint_20`, `_badata_entrypoint_26` | `death_state(&mut self, player: PlayerSlot) -> PlayerStateId`<br>`hurt_state(&mut self, player: PlayerSlot) -> PlayerStateId` | The state in which the player's transformation dies (one of two at random) or is hurt. |

**`MovementWorld`** (9 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009C128` | `player_own_position(&mut self, player: PlayerSlot) -> Vec3` | Where the player is. |
| `yaw_get` | `player_own_yaw(&mut self, player: PlayerSlot) -> f32` | The player's yaw. |
| `baphysics_set_type` | `set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode)` | Changes the integrator: nothing if it is the same; else the old one's leave function, the store, the new one's enter function. |
| `func_8009BAF4` | `physics_mode(&mut self, player: PlayerSlot) -> PlayerPhysicsMode` | The integrator in use. |
| `func_8009D2E4` | `turn_mode(&mut self, player: PlayerSlot) -> TurnMode` | The turn mode. |
| `_bamovespline_entrypoint_0` | `path_tangent(&mut self, player: PlayerSlot) -> Vec3` | The direction of the path the player moves along; straight up off a path. |
| `_bamovespline_entrypoint_8`, `_bamovespline_entrypoint_9` | `leave_path(&mut self, player: PlayerSlot)`<br>`enter_path_at(&mut self, player: PlayerSlot, progress: f32)` | Put the path movement into its mode 2; into its mode 4 at a progress. |
| `func_800C65E0` | `update_ground_tracker(&mut self, tracker: GroundTrackerRef)` | A frame of a ground tracker: the floor and the water under its point; the tracker reached by its handle (P1-12, 4c-4's F8). |

**`PlayerCollisionWorld`** (8 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_8008E938` | `player_marker(&mut self, player: PlayerSlot) -> Option<MarkerId>` | The player's marker. |
| `func_8008E974` | `marker_collidable(&mut self, player: PlayerSlot) -> bool` | Whether the player's marker is collidable. |
| `func_800964DC`, `func_80096544`, `func_800966E0` | `water_height(&mut self, player: PlayerSlot) -> f32`<br>`water_found(&mut self, player: PlayerSlot) -> bool`<br>`water_triangle_of(&mut self, player: PlayerSlot) -> CollisionTriangle` | The water surface's height; whether water was found; the water triangle under the player (`func_800C67E8`; P2-66, P2-81). |
| `func_80096694` | `surface_kind(&mut self, player: PlayerSlot) -> i32` | The kind of surface under the player (`subsystems::collision`'s `func_800C84B0` of the floor's flags). |
| `func_8009E154` | `hit_sphere_position(&mut self, player: PlayerSlot, sphere: usize) -> Vec3` | Where a hit sphere is: its hook's point, or the bone's with the offset, the height and the orbit. |
| `func_800976DC` | `can_grab_ledge(&mut self, player: PlayerSlot) -> bool` | Whether the player can grab a ledge now. |

**`AppearanceWorld`** (10 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_800921E0`, `func_80092C00`, `func_80092C24`, `func_80092D9C`, `func_80092DC0`, `func_80092E5C`, `func_80092C48`, `func_80092E08`, `func_80092E2C` | `model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3` | A point of the player's model, by its number. |
| `func_80092D44` | `model_mid_point(&mut self, player: PlayerSlot) -> Vec3` | The middle between the points 4 and 3. |
| `func_80092CDC` | `bone_position(&mut self, player: PlayerSlot, bone: i32) -> Vec3` | Where a bone of the model is. |
| `func_80092258` | `model_alpha(&mut self, player: PlayerSlot) -> i32` | The model's alpha, 0 to 255, with the invisibility's fade. |
| `func_80092778` | `reload_model(&mut self, player: PlayerSlot)` | Loads the model and the animation set of the player's transformation. |
| `func_80092444` | `draw_model(&mut self, player: PlayerSlot, list: &mut DisplayList)` | Draws the model. |
| `func_800A0CF4` | `set_expression(&mut self, player: PlayerSlot, expression: i32)` | Sets the expression. |
| `_bapackctrl_entrypoint_5` | `set_backpack_pose(&mut self, player: PlayerSlot, mode: u32)` | Sets how the backpack hangs (0 to 5). |
| `_bainvisible_entrypoint_5` | `make_invisible(&mut self, player: PlayerSlot, time: f32)` | Makes the player invisible for a time. |
| `_basquash_entrypoint_3` | `squash(&mut self, player: PlayerSlot, kind: i32)` | Starts a squash of a kind. |

**`PlayerEffectsWorld`** (8 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009DB04` | `play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32)` | A sound at the player, with a pitch and a volume; placed in the world or not by the sounds' switch. |
| `func_8009DBF0` | `play_sound_plain(&mut self, player: PlayerSlot, sound: i32, pitch: f32)` | `play_sound` at the standard volume. |
| `func_8009DE38` | `play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32)` | A sound on the player's voice source. |
| `func_8009D9D4`, `func_8009DA40` | `play_step_sound(&mut self, player: PlayerSlot, second_list: bool)` | The next sound of the transformation's two step lists (`ba/data`). |
| `func_8009D454` | `start_source(&mut self, player: PlayerSlot, source: Option<SourceId>, script: SoundScriptRef) -> SourceId` | Starts a sound source at the player: the optional handle (`bt_audio::sfx::SourceId`, P2-97) and a description reference (blob plus offset, T-W7; P2-73). **[D]** |
| `func_800A2E18` | `refresh_footsteps(&mut self, player: PlayerSlot)` | Tells the footsteps the surface and the state's kind. |
| `_baalarm_entrypoint_3` | `alarm_beep(&mut self, player: PlayerSlot, previous: f32, time: f32)` | The beeps of a countdown between the last and the current time. |
| `_bacough_entrypoint_4` | `set_cough(&mut self, player: PlayerSlot, state: i32)` | Sets the cough's state. |

**`AbilitiesWorld`** (21 methods)

| Original | Rust item | Contract |
|---|---|---|
| `func_8008EF3C` | `attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind` | As `PlayerWorld::attack_on`. |
| `func_8008F4F0`, `func_800F52E4` | `touch_attack(&mut self, player: PlayerSlot) -> AttackKind` | The attack if it is one of the two that hit by touch and its flag is set; else none. |
| `func_8008ED88` | `walk_to_actor(&mut self, player: PlayerSlot, point: &Vec3, actor: MarkerId)` | The interrupt 0x66's work: makes the player walk to an actor as a drone. |
| `func_8008F568` | `hand_item(&mut self, player: PlayerSlot, item: i32, receiver: MarkerId) -> bool` | Hands the carried item to a receiver if it is the item asked for. |
| `func_8008F6B8`, `func_8008F7B4` | `hold_item(&mut self, player: PlayerSlot, item: i32)`<br>`use_held_item(&mut self, player: PlayerSlot, item: i32)` | Two different things done with the carried item (4c-6's F11, F12; P2-74). |
| `_bahold_entrypoint_4` | `release_held(&mut self, player: PlayerSlot)` | Lets go of what the player carries. |
| `func_80094574` | `select_egg(&mut self, player: PlayerSlot, wanted: EggKind)` | Selects an egg kind if the player has it, else the first it has. |
| `func_80094430` | `set_unlimited_eggs(&mut self, player: PlayerSlot, time: f32)` | Starts (a time) or ends (0) the unlimited eggs. |
| `_bashoes_entrypoint_6` | `set_shoes(&mut self, player: PlayerSlot, mode: ShoesMode)` | Changes the shoes' mode: the old mode's end, the new one's start and its hooks. |
| `_bafpctrl_entrypoint_14`, `_bafpctrl_entrypoint_16`, `_bafpctrl_entrypoint_17`, `_bafpctrl_entrypoint_19` | `set_first_person(&mut self, player: PlayerSlot, mode: FirstPersonMode)` | Sets the first person's mode; the three others are group 6's guarded forms. |
| `_bafpctrl_entrypoint_13` | `allow_first_person(&mut self, player: PlayerSlot, allowed: i32)` | Allows or forbids the first person and refreshes the egg cursor. |
| `_baeggfire_entrypoint_3` | `shot_ray(&mut self, player: PlayerSlot) -> (Vec3, Vec3)` | Where a shot starts and where it goes, from the cursor through the view. |
| `_badeathmatch_entrypoint_5` | `change_ammo(&mut self, player: PlayerSlot, egg: EggKind, delta: i32) -> i16` | Changes a deathmatch player's count of an egg kind; 1 for a kind without a limit. **[D]** |
| `_suinv_entrypoint_0` | `spend_item(&mut self, state: &mut i32, failure: i32, success: i32, item: i32, amount: i32)` | Spends an amount of an item for a state machine of a kind: the success state, or the "not enough" jingle and the failure state. |
| `_suegg_entrypoint_7` | `egg_owner(&mut self, egg: MarkerId) -> PlayerSlot` | The player an egg belongs to. |
| `_suegg_entrypoint_6` | `egg_impact(&mut self, egg: MarkerId) -> (Vec3, EggKind, i16)` | An egg's position before its last step (the position less the last step's move), its kind, and its owner (the halfword). **[D]** (P2-161) |
| `_sueggmisc_entrypoint_0` | `is_egg(&mut self, marker: MarkerId) -> bool` | Whether a marker is an egg (or an actor of an egg's own id). |
| `_gcegg_entrypoint_7` | `egg_hit_kind(&mut self, egg: EggKind) -> u8` | 1 outside a multiplayer game, else the egg kind's byte of the egg table. |
| `_subaddietaxi_entrypoint_4`, `_subaddietaxi_entrypoint_3` | `init_taxi_pack(&mut self)`<br>`free_taxi_pack(&mut self)` | The taxi pack at a map's start (its passengers of this map are put back) and end (nothing). |

**`PlayerStatesWorld`** (2 methods)

| Original | Rust item | Contract |
|---|---|---|
| `_bsjump_entrypoint_16` | `jump_is_airborne(&mut self, player: PlayerSlot) -> bool` | Whether the jump state counts as "in the air" for `medium_class`. |
| `_basnowball_entrypoint_4` | `snowball_scale(&mut self, player: PlayerSlot) -> f32` | The snowball's size factor. |

Notes to the tables:

- **`PlayerInputWorld::wants`, `move_ready`, `StateMachineWorld::hit`,
  `push`, `walk_to`, `drone_state`, `PartyWorld::split_off`** stand for
  several originals that differ in one argument, which becomes an enum of
  the method (`Intent`, `MoveCheck`, `HitSource`, `WalkPace`,
  `DroneRequest`, `SplitOff`). The original functions stay separate items
  in the owner's module (each keeps its entry point); the adapter logs the
  stub of the variant's original. The owner completes the enum.
- **A method named after an offset or a trait bit** (`model_byte_18`,
  `state_lacks_trait_200000`, `interrupt_58_at`, `interrupt_48`,
  `party_byte_f9`, `tracker_value_e8`, …) is a placeholder: the callee's
  body gives no meaning and the caller is another sub-wave's. The owner
  (or the caller's planner, where the row says so) names it; Q-4c-7 lists
  them.
- `LifecycleWorld::defer_call` takes a hook generic over the world, so the
  method has `where Self: Sized`.

#### 5.2.2 Service traits by which 4c reaches the rest

The callees outside 4a to 4c that two or more 4c groups call (section C
of the input list), each with its trait and, where it is new, the method.
R-lower of 4a decides between a direct call and a service trait for the
lower crates.

| Callee | Callers (groups) | Reached as |
|---|---|---|
| `func_800C6E38` (`subsystems::progress`: an ability is learned) | 2, 4, 6 (27 functions of 4c) | `ProgressWorld::ability_learned(&mut self, ability: AbilityId) -> bool`, **new**; group 2 names the `AbilityId` constants it tests |
| `func_800DA298`, `func_800DA544` | 2, 5 | `ProgressWorld::progress_flag`, `set_progress_flag` (4b) |
| `func_800A9C98`, `func_800D3948` (`session`) | 2, 4, 5, 6 | `SessionWorld::in_special_sequence`, `in_multiplayer` (4b F39) |
| `func_800EA05C`, `func_800EA068`, `func_800EA09C`, `D_8012762C` | 2, 4, 6 | `ManagerWorld::current_map`, `map_has`, `world_state`, `current_level` (4b F20) |
| `func_800DB9B0`, `_glcutDll_entrypoint_1` | 1, 2, 3 | `CutsceneWorld::in_cutscene`, `cutscene_playing` (4b F34) |
| `func_800D3E40` | 2 | `CheatWorld::cheat_active` (4b) |
| `_ncba1p_entrypoint_10` (`subsystems::camera::modes::first_person`) | 1, 2, 6 | `CameraWorld::first_person_state(&mut self, camera: Option<CameraRef>) -> i32`, **new** (4b group 3 confirms the name); the camera comes from `PlayerWorld::camera_of` |
| `func_800A4C48`, `func_800A4C68`, `func_800A4C88`, `func_800A4CA8` and the other functions of the block +0x38 (`core2/1E7D460.c`) | 1, 2, 5, 6 | `CameraWorld` methods that take the slot and the block (R-component); 4b group 3 names them, 4c copies the block out and back (§5.3 case 5) |
| `func_800A907C`, `func_800A91A8`, `func_800A91F4`, `func_800A9420`, `func_800A93E4`, `func_800A93F8` (the view slots) | 1, 2 | `CameraWorld` (4b group 3; R-up) |
| `func_80108ED0`, `_glhittableDll_entrypoint_6`, `_9` | 4, 5, 6 | `CombatWorld` (4d names the methods; R-up) |
| `func_800D175C` and the other counters of `core2/1EAAD80.c` | 3, 6 | `CollectiblesWorld::add_to_counter`, `item_counter` (4a group 3) |
| `_surestart_entrypoint_0` | 1, 3 | `TransitWorld::restart_as(&mut self, transformation: TransformationId)`, **new** |
| `_fxsplash_entrypoint_2` | 4, 5 | `EffectsWorld` (4d's leaf; the first caller, group 5, names the method) |
| `_basnowball_entrypoint_4`, `_bsjump_entrypoint_16` and the other functions of states and transformations that 4c calls by name | 1, 2 | `PlayerStatesWorld` (F14; 4d's interface plan takes the trait over and names the rest) |
| `func_80101238`, `func_80101180`, `func_8010114C`, `func_80106790`, `func_80100094` | 2, 3, 4, 6 | stage F's functions, directly through `ActorWorld` (4b's R-reach, the framework's row) |
| `func_800EBFD4`, `func_800EBFF4`, `func_800EC0EC` (the marker's creation, free and move) | 4 | stage F's `markers::create_in_grid`, `free`, `move_to_float` directly (committed) |
| `_chbaddiesetup_entrypoint_5` | 5 | 4a's `DeferredCalls::push` through `DeferredWorld` |
| `bt_core::math` (about 40 functions), `bt_core::time`'s countdown (`func_800D9078`) | all | direct calls (R-lower form 1) |
| `func_800D8FF8`, `func_8001210C`, `func_800F1574`, `func_800D91B8` (`bt_core::time`) | all | `EngineWorld::frame_time`, `frame_counter` (4a group 3's accessors), then the direct call |
| `func_800DC0C0`, `func_800DC178` (the random numbers) | 3, 4, 5, 6 | `EngineWorld::rng_mut` (committed), then the direct call: the number and order of draws is behaviour |
| `func_800187B4`, `func_80018820` (`bt_input::controller`: rumble), `func_800BCE84`, `func_800BD030`, `func_800BCCF4`, `func_800BD268` (`bt_input::mapping`) | 2, 6 | `EngineWorld::input`, `rumble_mut` (4a group 3), then the direct call; inside the player they are behind `PlayerInputWorld` |
| `bt_audio::sfx` (12 functions of `core2/1E9A960.c`), `func_800C4350`, `func_800C4208` | 4, 5, 6 | `SoundWorld` (4a group 1 owns the trait; group 5 of 4c adds the methods it needs first) |
| `func_800FC63C`, `func_800FC660` | 2, 3, 6 | `MusicWorld::start_track` (4a group 3) and one new method (group 2) |
| `func_800D674C` | 5, 6 | `ModelWorld::cached_asset` (committed) |
| `anctrl_*`, `func_8008AEE4`, `func_8008AF04` (`bt_render::animation`) | 3, 4, 5, 6 | methods of the `AnimationController` the animation block owns (level 2: `player.animation.controller_mut()`); the controller's evaluation is behind `AnimationEvaluator` (4a F2) and only the animation's update needs it |
| `func_800CA7E4`, `func_800E3E8C`, `func_800CAF00` (`bt_render::camera`) | 1, 3, 5, 6 | `ViewWorld` (4b F30; group 3 of 4c adds the two methods) |
| `func_800A89F8` (`bt_render::gfx`: the pane being drawn) | 1, 5, 6 | `GfxWorld` (4a group 1's trait; group 5 adds the method) |
| `func_800DFF64`, `func_800E0AF0`, `func_800DBEFC` (`bt_render::model`) | 5, 6 | `ModelRenderWorld` (4a group 1), `bt_render::model::points` directly (R-lower form 1) |
| `func_800BABB8`, `func_800B53A4` (`bt_render::particles`) | 5, 6 | `ParticleWorld` (4a group 1) |
| `func_800C954C` (`bt_render::effects`) | 2, 6 | `ScreenEffectWorld` (4b §5.2.2) |
| `heap_alloc`, `heap_free`, `defrag` | 2, 3, 4, 6 | nothing (D-20): owned values |

#### 5.2.3 What changes for 4a and 4b

The demand of the earlier plans is fixed in what it asks for; where a
name, a trait or a signature changes, this plan holds (the module is
4c's). The 4a and 4b plans are corrected with their plan checks.

| # | In the 4a and 4b plans | Becomes | Why |
|---|---|---|---|
| 1 | one trait `PlayerWorld` for all of `actors::player` (4a: 41 methods; 4b F38: 11) | the trait of the callee's module (§5.2.1): `PlayerWorld` is `player::api`'s; the rest move as rows 2 to 6 say | R-up with Q-4b-4's split: the callee's module decides |
| 2 | `PlayerWorld::main_player`, `slot_count`, `slot_in_use`, `party_mode`, `character_is_parked(character: i32)` | `PartyWorld::main_player`, `slot_count`, `slot_in_use`, `party_mode() -> PartyMode`, `member_is_parked(who: TransformationId)` | the callees are `player::party`'s; what is parked is a member of the party, named by its transformation (N3, N5) |
| 3 | `interrupt_player(player, interrupt: u32)` (4b), `force_state(slot, state: i32)` (4a) | `StateMachineWorld::send_interrupt(player, InterruptId) -> InterruptReply`, `force_state(player, way: i32)` | the mapping gives the interrupt functions of `1ECE0B0` to the state machine; `func_800F7B9C` passes the reply on; the second argument of `func_800F608C` is one of five ways, not a state |
| 4 | `player_own_position` (4b) | `MovementWorld::player_own_position` | `func_8009C128` is movement's |
| 5 | `player_transformation(player) -> i32`, "without C" (4b) | `PlayerWorld::transformation_of(player) -> TransformationId` | `func_800A3274` has C (it was indented by the formatter and missed): the byte +0x29 of the common block; the by-slot wrapper is `func_800F5410` |
| 6 | `eggs_have_owners() -> bool`, `egg_owner`, `init_taxi_pack`, `free_taxi_pack` (4a) | `AbilitiesWorld::is_egg(marker: MarkerId) -> bool`, `egg_owner`, `init_taxi_pack`, `free_taxi_pack` | the callees are `player::abilities`'; `_sueggmisc_entrypoint_0` takes a marker and tests whether it is an egg |
| 7 | `main_player_transformation() -> i32`, `has_transformation_in(slot, transformations: u32)`, `main_player_movement_class() -> i32`, `anchor_position(slot, anchor: i32)`, `attack_on(slot, target: MarkerId) -> i32`, `can_talk(…, transformations: u32, …)` | the typed forms of §5.2.1: `TransformationId`, `TransformationMask`, `MovementClass`, `AnchorId`, `attack_on(player, target: Option<MarkerId>) -> AttackKind` | T2, T3, T16 to T18; the attack is asked with NULL by `func_8008F4F0` |
| 8 | `set_control_lock(slot, mode: i32)`, `set_control_lock_with(slot, mode: i32, argument: i32)` | `set_control_lock(player, lock: ControlLock)`, `set_control_lock_at(player, lock, target: Option<&Vec3>)` | T19; `func_800F45B0` pushes a lock and gives it the point of its third argument as the target |
| 9 | `can_talk_on_button(…) -> i32`, `cancel_talk(slot)` | `-> bool`; `cancel_talk(player) -> bool` (always `true`), and `take_talk_button` for `func_800F5FA8` | `func_800F3A78` returns 0 or 1 (O13); the two button functions return 1 and `func_800F3A78` tests it |
| 10 | `player_point` (4a group 1) | `PlayerWorld::main_player_anchor(anchor: AnchorId) -> Vec3` | `func_8008FE94`; the word is "anchor" (N14) |
| 11 | `camera_of(slot) -> u32` (4a group 3) | `-> Option<CameraRef>` | 4b's row 7 |
| 12 | `hit_sphere_count(slot) -> i32` | stays; the contract is "3" **[D]** | `func_800F57C0` passes on what `func_8008E9B8` returns |
| 13 | `held_item_ready() -> bool` | stays; the contract gains "sends the interrupt 0x16" | `func_800F87A4` |
| 14 | `Marker::player() -> PlayerSlot` (4b §5.5: bits 15 to 5 of the halfword +0x1A; "4c, which writes it, confirms") | confirmed as a reader's view: `func_80090038` reads it so. The writer is `func_8008E618` (the player's marker is made with the slot); group 4 states the store's field in its plan. The bits are stage F's `actor_slot` for an actor's marker [O3] | from the C |
| 15 | `PlayerSlot` declared by group 3 of 4a in `actors/player.rs` | confirmed (Q-4a-7); `PlayerSlot::index()` is added; group 1 of 4c owns the file from here | – |
| 16 | 4b §3.3: "everything else of the player is a `PlayerWorld` up-call" | an up-call of the callee's module's trait. Of the 111 player functions that 4b's TUs call by the input list (4a: 40), those that are level 4 or `api` functions have their method in §5.2.1; for one that is a block, player or roster method here, the method follows by **R-outside** (§5.1); the rest of 4b's 103 are added by R-up when 4b's groups are planned | F7 |
| 17 | the ground tracker's functions that 4b's part of `core2/1E9F060.c` calls | `MovementWorld::update_ground_tracker(&mut GroundTracker)` and the methods of `GroundTracker` (a value type of `player::movement`, used as `ZoneVolume` is) | the tracker is movement's by the mapping |
| 18 | – | new methods in 4b's traits: `ProgressWorld::ability_learned`, `CameraWorld::first_person_state`, `TransitWorld::restart_as` (§5.2.2) | section C of the input list |

### 5.3 The pattern: how a unit reaches a player, its blocks and the world — fixed

Compiled in `workers/p4c/scratch/src/pattern.rs`, with real bodies. Case 3
is the hardest found: an update hook of a state that reads blocks of
several modules, writes two of them at once, asks the input and the
collision, starts an effect, counts in the state's scratch and changes
the state.

1. **Read into locals.** `let p = world.player(slot);` inside a block, or
   one expression per value (`world.player(slot).yaw.get()`); the shared
   borrow ends before the next call that takes the world.
2. **Write through `player_mut`**, destructured when a step needs several
   blocks: `let Player { physics, yaw, scratch, .. } =
   world.player_mut(slot);` (case 3). A level-2 method does this inside.
3. **A call into another module takes the whole world** (a service method,
   an up-call): nothing borrowed from the world is alive across it. After
   a call that can change the state, remove or add a player
   (`set_state`, `send_interrupt`, `update_player`, a hook), nothing read
   before it is trusted: the player is looked up again.
4. **A hook held in a block is copied out, then called** (cases 4 and 6);
   where the original clears or replaces the hook around the call, the
   stores keep the original's order (case 4: the call, then the clear).
5. **The state table's hook** is asked from `StateTableWorld::state_hook`
   as often as the original asks its getter (twice per hook: the test and
   the call; cases 1 and 2), so that the call log is the original's.
6. **A block of 4b** is copied out, handed to the 4b method beside the
   slot, and stored back (case 5; 4b §3.3). The copy is needed because the
   4b function may reach the player through the world.
7. **Two players** (the pair, the roster's "push apart"): values are read
   from one and written to the other; no two `&mut Player` exist (case 7).
   A loop over the roster keeps the slot and looks the player up in each
   step (case 8).
8. **Readers of state alone** take `&W` (case 9) or `&Player<W>`.
9. **Stores before a stop point** (O6, O9): as 4a §5.3 step 7; the unit
   plan names each place.

### 5.4 Shared functions — fixed (name, home, owner, signature, contract)

The input list has **654** functions of 4c that a second 4c group, 4a or
4b calls. Each is in exactly one of four places:

```
shared functions of the input list (A and B): 654
  left: 37
  wrapper of a named callee: 16
  named: 446
  lifecycle only: 155
block and player methods: 197 rows, 242 items
  trait StateTableWorld: 1 methods
  trait PartyWorld: 35 methods
  trait PlayerWorld: 63 methods
  trait PlayerInputWorld: 14 methods
  trait VitalsWorld: 7 methods
  trait LifecycleWorld: 23 methods
  trait StateMachineWorld: 32 methods
  trait MovementWorld: 9 methods
  trait PlayerCollisionWorld: 8 methods
  trait AppearanceWorld: 10 methods
  trait PlayerEffectsWorld: 8 methods
  trait AbilitiesWorld: 21 methods
  trait PlayerStatesWorld: 2 methods
  trait methods in all: 233
[D] rows: 19
facade: 125 by-slot wrappers, 81 main-player wrappers
originals named in the declarations: 596
```

- **named** in a method of §5.4.1 or a trait method of §5.2.1 (446);
- **only the lifecycle's lists call it** (155): §3.4, R-lifecycle;
- **a wrapper whose callee is named** (16): §5.4.2, R-facade;
- **left to its owner** (37): §5.4.3.

A row marked **[D]** is an `int` function without a `return`, a K&R
function that passes on an argument it does not declare, or a result the
C leaves unclear: the owner confirms from the assembly and the signature
stands as written (Q-4a-14). Parameters that are only tested are `bool`
(O1); "as it is" marks a byte or word that is handed out or stored
unchanged.

#### 5.4.1 Block and player methods (levels 1 to 3; called directly)

Owner: the group of the block (§3.2); `Players`, `Party`, `Duo`: group 1;
the methods on `Player<W>`: group 2, except where the original is another
group's (the owner of the original ports the method). Generated from
`src/player.rs`.

**`Players`** (10)

| Original | Rust item | Contract |
|---|---|---|
| `func_800F53D0` | `Players::get(&self, slot: PlayerSlot) -> Option<&Player<W>>` | The player of a slot, without a range test; `NONE` reads the word before the roster as the oracle does, always an empty slot: `None` (P1-21, 4c-1's C8). |
| `func_800F53E4`, `func_800F6BE4` | `Players::in_use(&self, slot: PlayerSlot) -> bool` | Whether the slot is one of the eight and holds a player. |
| `func_800F54E4` | `Players::main(&self) -> PlayerSlot` | The main player's slot. |
| `func_800F5898` | `Players::slot_count(&self) -> i32` | The number of slots, 8. |
| `func_800F6438`, `func_800F4244` | `Players::present(&self, slot: PlayerSlot) -> i32` | Whether the slot holds a player that is in play (the word +0x17C as it is, 0 for an empty slot). |
| `func_800F6B34` | `Players::removing_all(&self) -> u8` | The byte "every player is being removed". |
| `_plsu_entrypoint_1` | `Players::slot_of(&self, transformation: TransformationId) -> PlayerSlot` | The first slot in use whose player has the transformation; `NONE` otherwise. |
| `_plsu_entrypoint_2` | `Players::both_apart(&self) -> bool` | Whether Banjo alone and Kazooie alone are both in a slot. |
| `func_800F80D8` | `Players::set_main(&mut self, slot: PlayerSlot)` | Stores the main player's slot. |
| `func_800F82C0` | `Players::mark_leaving(&mut self, slot: PlayerSlot)` | Marks the slot's player as leaving at the end of the update. |

**`Party`** (16)

| Original | Rust item | Contract |
|---|---|---|
| `func_800F8B88` | `Party::mode(&self) -> PartyMode` | The party's mode, the byte as it is. |
| `func_800F8B64`, `func_800F8B70`, `func_800F8B7C` | `Party::byte(&self, which: PartyByte) -> u8` | Three bytes of the party (`D_801354F9`, `FC`, `FD`); group 1 names them. `FC` is "the death was handled". |
| `func_800F9104`, `func_800F9110` | `Party::set_byte(&mut self, which: PartyByte, value: u8)` | Store `FC` and `FD`. |
| `func_800F9184` | `Party::talk_allowed(&self) -> bool` | Whether `D_801354FA` is 0. |
| `func_800F99E8` | `Party::swap_running(&self) -> bool` | Whether the swap's state (`D_80135520`) is not 1 (a swap runs). |
| `func_800F99FC` | `Party::swap_at_end(&self) -> bool` | Whether the swap's state is 0xE. |
| `func_800F89BC` | `Party::follower_transformation(&self) -> TransformationId` | 0xB while the party is split up, else 1. **[D]** |
| `func_800F89E4` | `Party::left_at(&self, who: TransformationId) -> (Vec3, i32)` | The place where Banjo (0xA) or Kazooie (0xB) was left, and its map; other ids leave both unset in the original **[D]**. |
| `func_800F8A50` | `Party::left_yaw(&self) -> f32` | The yaw kept with the places (`D_8013550C`). |
| `func_800F88A0`, `func_800F8DA8` | `Party::parked(&self, who: TransformationId) -> Option<&ParkedMember>` | The parked member of a transformation; "is parked" is `is_some()`. |
| `func_800F8A5C`, `func_800F8A80` | `Party::parked_map(&self, who: TransformationId) -> i16`<br>`Party::parked_entrance(&self, who: TransformationId) -> u8` | The map and the entrance of a parked member; the original reads through NULL without one. |
| `func_800F8AA4` | `Party::controlled_member(&self) -> TransformationId` | The transformation of the first parked member that is controlled; 0 without one. |
| `func_800F8E78` | `Party::unpark(&mut self, who: TransformationId)` | Removes the parked member of the transformation, if there is one. |
| `func_800F9070` | `Party::set_controlled(&mut self, who: TransformationId, controlled: u8)` | Stores the "controlled" byte of a parked member (the argument as it is). |
| `func_800F8F3C` | `Party::place_parked_pair(&mut self)` | While split up: gives the parked Banjo and Kazooie the places they were left at. |

**`Duo`** (6)

| Original | Rust item | Contract |
|---|---|---|
| `_baduo_entrypoint_3`, `_baduo_entrypoint_4` | `Duo::byte_1(&self) -> u8`<br>`Duo::byte_2(&self) -> u8` | The bytes +0x01 and +0x02 (set by 10 and 11); group 1 names them. |
| `_baduo_entrypoint_10`, `_baduo_entrypoint_11` | `Duo::set_byte_1(&mut self, value: u8)`<br>`Duo::set_byte_2(&mut self, value: u8)` | Store them (the low byte of the argument). |
| `_baduo_entrypoint_8` | `Duo::set_meeting_point(&mut self, point: &Vec3)` | Stores the meeting point (+0x08). |
| `_baduo_entrypoint_9` | `Duo::set_meeting_yaw(&mut self, yaw: f32)` | Stores the meeting yaw (+0x04). |

**`Buttons`** (4)

| Original | Rust item | Contract |
|---|---|---|
| `bakey_setState` | `Buttons::set_lock(&mut self, button: ControllerButton, lock: i32) -> i32` | Sets a button's lock (0 free, 1 locked, 2 locked for a frame; 2 does not replace 1) and its bit in the mask of locked buttons; returns the lock of the frame before. |
| `bakey_func_80091C14` | `Buttons::lock_all(&mut self, lock: i32)` | `set_lock` for all fourteen buttons. |
| `bakey_getBitfield` | `Buttons::all_locked(&self) -> bool` | Whether all fourteen buttons are locked. |
| `bakey_func_80091964` | `Buttons::byte_09(&self) -> u8` | The byte +0x09; group 2 names it. |

**`Stick`** (9)

| Original | Rust item | Contract |
|---|---|---|
| `bastick_getAngle` | `Stick::angle(&self) -> f32` | The stick's angle. |
| `bastick_distance` | `Stick::distance(&self) -> f32` | How far the stick is pushed, after the zones. |
| `bastick_getX`, `bastick_getY` | `Stick::x(&self) -> f32`<br>`Stick::y(&self) -> f32` | The stick's two axes. |
| `bastick_func_8009F18C` | `Stick::set_frozen(&mut self, frozen: i32)` | Stores the "frozen" byte (+0x64), the argument as it is [O1]. |
| `bastick_func_8009F1A4` | `Stick::is_frozen(&self) -> bool` | Whether the "frozen" byte is not 0. |
| `bastick_func_8009EEF8` | `Stick::byte_65(&self) -> u8` | The byte +0x65; group 2 names it. |
| `bastick_setZoneMax` | `Stick::set_zone_max(&mut self, zone: i32, value: f32)` | Sets the upper end of one of the five zones. |
| `bastick_resetZones` | `Stick::reset_zones(&mut self)` | The five zones' defaults. |

**`PlayerFlags`** (4)

| Original | Rust item | Contract |
|---|---|---|
| `baflag_isTrue` | `PlayerFlags::get(&self, flag: PlayerFlagId) -> u8` | The flag's byte as it is [O1: the callers test it]. |
| `baflag_isFalse` | `PlayerFlags::is_clear(&self, flag: PlayerFlagId) -> bool` | Whether the flag's byte is 0. |
| `baflag_set`, `baflag_clear` | `PlayerFlags::set(&mut self, flag: PlayerFlagId)`<br>`PlayerFlags::clear(&mut self, flag: PlayerFlagId)` | Store 1 and 0. |

**`ComponentSwitches`** (2)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009AD78` | `ComponentSwitches::get(&self, component: OptionalComponent) -> u8` | Whether a component is switched on (the byte as it is). |
| `func_8009ADF0` | `ComponentSwitches::set(&mut self, component: OptionalComponent, on: u32)` | Stores the switch (the low byte of the argument) [O1]. |

**`Invulnerability`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009BD44` | `Invulnerability::state(&self) -> u8` | The state byte (3 while invulnerable). |

**`CommonState`** (4)

| Original | Rust item | Contract |
|---|---|---|
| `func_800A3274` | `CommonState::transformation(&self) -> TransformationId` | The player's transformation (+0x29). |
| `func_800A38F0` | `CommonState::set_bytes_54(&mut self, first: u8, second: u8)` | Stores the bytes +0x54 and +0x55; group 2 names them (the duo sets them when the pair may rejoin). |
| `func_800A3904` | `CommonState::set_byte_3e(&mut self, value: u8)` | Stores the byte +0x3E; group 2 names it. |
| `func_800A391C` | `CommonState::set_float_24(&mut self, value: f32)` | Stores the float +0x24; group 2 names it (interrupt 0x1B's value). |

**`PlayerHandover`** (13)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009E958` | `PlayerHandover::transformation(&self) -> TransformationId` | The transformation handed over (`D_8012704C`; P2-65). |
| `func_8009E964`, `func_8009E9E4` | `PlayerHandover::egg(&self) -> u8`<br>`PlayerHandover::set_egg(&mut self, egg: u32)` | The egg kind handed over (`D_80127078`). |
| `func_8009E970`, `func_8009E9F0` | `PlayerHandover::egg_time(&self) -> f32`<br>`PlayerHandover::set_egg_time(&mut self, time: f32)` | The time left of the unlimited eggs (`D_80127048`). |
| `func_8009EA88`, `func_8009EA08` | `PlayerHandover::torpedo_time(&self) -> f32`<br>`PlayerHandover::set_torpedo_time(&mut self, value: f32)` | The torpedo time handed over (`D_80127070`; 4c-2's N1). |
| `func_8009EA4C`, `func_8009EAD0` | `PlayerHandover::arrival(&self) -> Arrival`<br>`PlayerHandover::set_arrival(&mut self, arrival: Arrival)` | How the player arrives in the next map (`D_80127074`; 4c-2's T1 `Arrival`, P2-65). |
| `func_8009EA58`, `func_8009EADC` | `PlayerHandover::word_80(&self) -> i32`<br>`PlayerHandover::set_word_80(&mut self, value: i32)` | A word handed over (`D_80127080`), which the backpack's pose reads. |
| `func_8009EA64` | `PlayerHandover::word_7c(&self) -> i32` | A word handed over (`D_8012707C`), by which `form_data` picks a state (it holds an actor id). |
| `func_8009EA70` | `PlayerHandover::byte_76(&self) -> u8` | The byte `D_80127076`. |

**`HealthTable`** (6)

| Original | Rust item | Contract |
|---|---|---|
| `func_800D4E7C` | `HealthTable::current(&self, transformation: TransformationId) -> u8` | The health of a transformation (9 counts as 1). |
| `func_800D4EB8` | `HealthTable::max(&self, transformation: TransformationId) -> u8` | Its highest health. |
| `func_800D5210` | `HealthTable::first_byte(&self, transformation: TransformationId) -> u8` | The first byte of its entry. |
| `func_800D5034` | `HealthTable::refill_on_change(&mut self, from: TransformationId, to: TransformationId)` | Sets the health of a transformation the player changes to, by the one it comes from (full, kept, or shared between Banjo and Kazooie). |
| `func_800D5234`, `func_800D5240` | `HealthTable::set_word(&mut self, value: i32)`<br>`HealthTable::word(&self) -> i32` | The word `D_8012B420` (the argument as it is). |

**`Player`** (25)

| Original | Rust item | Contract |
|---|---|---|
| `player_isStable` | `Player::is_stable(&self) -> bool` | On firm ground and not moving up. |
| `player_inWater`, `func_800A0FD8` | `Player::in_water(&self) -> u8` | The water state's first byte ("below the surface"), as it is. |
| `func_8008E37C`, `func_800A0FE4` | `Player::water_byte_1(&self) -> u8` | The water state's second byte, as it is. |
| `func_8008D630` | `Player::may_be_squashed(&self) -> bool` | Flags 0x14 and 0x19 clear and the state not 0x56. |
| `func_8008DD70` | `Player::in_first_person_class(&self, table: &[StateRow]) -> bool` | Whether the state's class is 5 (first person). |
| `func_8008DD90` | `Player::ignores_hits(&self, table: &[StateRow], data: &FormData) -> bool` | Whether the state shrugs a hit off: trait 0x10, or the drone (trait 8) in a mode that does; the mode's answer is read through `data` (`Drone::mode_property`; Q-4c3-2, APPLY_DECISIONS #3). **[D]** |
| `func_8008DE74` | `Player::in_trait_4000_state(&self, table: &[StateRow]) -> bool` | Whether the state has the trait 0x4000. |
| `func_8008DEA4` | `Player::at_height_of(&self, point: &Vec3, tolerance: f32) -> bool` | Whether the player's height is within the tolerance of the point's. |
| `func_8008DDEC` | `Player::within(&self, point: &Vec3, radius: f32) -> bool` | Whether the player is within the radius of the point (`func_800F0064`). **[D]** |
| `func_8008DD04` | `Player::is_falling_far(&self) -> bool` | More than 60 above the floor and not stable. **[D]** |
| `func_8008DF8C` | `Player::about_to_land(&self, max_height: i32) -> bool` | Stable; or falling, less than `max_height` above the floor and not on a steep floor. |
| `func_8008E124` | `Player::is_locked(&self) -> bool` | Whether a control lock is on the stack. |
| `func_8008E148` | `Player::slip_requested(&self) -> bool` | A slide is requested: state timer 5 runs, or the float of `func_800A3378` (`CommonState::slip`) is 1 (P1-07). |
| `func_8008E1C4` | `Player::on_hazard_floor(&self) -> bool` | On a floor with flag 0x10 or 0x40 whose player flag (3 or 4) is clear. |
| `func_8008E39C` | `Player::wears_shoes(&self) -> bool` | Whether shoes are worn (the mode is none of 0, 1, 2). |
| `func_8009BDAC` | `Player::make_invulnerable(&mut self, time: f32)` | Invulnerable for the time: state timer 4 and the state byte 3. |
| `func_8009BD88` | `Player::make_invulnerable_briefly(&mut self)` | `make_invulnerable` for the standard time. |
| `func_800F3BB0`, `func_8009C128`, `func_800F5A00` | `Player::position(&self) -> Vec3` | The position. |
| `func_800F3E84` | `Player::rotation(&self) -> Vec3` | Pitch, yaw and roll. |
| `func_800F45E0` | `Player::set_rotation(&mut self, rotation: &Vec3)` | Sets the ideal pitch, yaw and roll and makes them the current ones. |
| `func_800F4200` | `Player::next_position(&self) -> Vec3` | The position plus the pending displacement. |
| `func_800F4648` | `Player::move_to(&mut self, point: &Vec3)` | Makes the pending displacement lead to the point. |
| `func_800F4524` | `Player::set_held(&mut self, held: i32)` | Stores the word +0x180. |
| `func_800F457C` | `Player::set_control_lock(&mut self, lock: ControlLock)` | Pops the top control lock (0) or pushes one of the kind. |
| `func_800F45B0` | `Player::set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>)` | Pushes a control lock with a target (`None`: the zero point). |

**`StateMachine`** (11)

| Original | Rust item | Contract |
|---|---|---|
| `bs_getCurrentState`, `bs_getPreviousState`, `bs_getNextState` | `StateMachine::current(&self) -> PlayerStateId`<br>`StateMachine::previous(&self) -> PlayerStateId`<br>`StateMachine::next(&self) -> PlayerStateId` | The three state ids. |
| `func_8009E6EC` | `StateMachine::interrupt(&self) -> InterruptId` | The code of the interrupt that is being delivered. |
| `func_8009E830` | `StateMachine::set_reply(&mut self, reply: InterruptReply)` | Stores the answer to it. |
| `func_8009E674`, `func_8009E69C`, `func_8009E6C4` | `StateMachine::current_has(&self, table: &[StateRow], traits: StateTraits) -> bool`<br>`StateMachine::next_has(&self, table: &[StateRow], traits: StateTraits) -> bool`<br>`StateMachine::previous_has(&self, table: &[StateRow], traits: StateTraits) -> bool` | Whether the current, the next, the previous state has a trait. |
| `func_8009E71C`, `func_8009E74C`, `func_8009E77C` | `StateMachine::current_is(&self, table: &[StateRow], class: StateClass) -> bool`<br>`StateMachine::next_is(&self, table: &[StateRow], class: StateClass) -> bool`<br>`StateMachine::previous_is(&self, table: &[StateRow], class: StateClass) -> bool` | Whether the current, the next, the previous state is of a class. |

**`(free)`** (3)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009CA70` | `state_has(table: &[StateRow], state: PlayerStateId, traits: StateTraits) -> bool` | Whether a state has any of the traits. |
| `func_8009CBDC` | `state_class(table: &[StateRow], state: PlayerStateId) -> StateClass` | The class of a state. |
| `func_8009F3BC` | `fall_time(height: f32, target_height: f32, velocity: f32, acceleration: f32) -> f32` | The time a fall from `height` to `target_height` takes, in steps of a sixtieth. |

**`StateTimers`** (7)

| Original | Rust item | Contract |
|---|---|---|
| `bastatetimer_get`, `bastatetimer_getPrevious` | `StateTimers::get(&self, timer: PlayerStateTimerId) -> f32`<br>`StateTimers::previous(&self, timer: PlayerStateTimerId) -> f32` | A timer now and at the last update. |
| `bastatetimer_isActive`, `bastatetimer_isDone` | `StateTimers::is_active(&self, timer: PlayerStateTimerId) -> bool`<br>`StateTimers::is_done(&self, timer: PlayerStateTimerId) -> bool` | Not 0; 0. |
| `bastatetimer_isAt` | `StateTimers::is_at(&self, timer: PlayerStateTimerId, time: f32) -> bool` | Whether the timer fell through the time at the last update. |
| `bastatetimer_set`, `bastatetimer_clear` | `StateTimers::set(&mut self, timer: PlayerStateTimerId, time: f32)`<br>`StateTimers::clear(&mut self, timer: PlayerStateTimerId)` | Store the time (0) as the value now and before. |

**`StepTimers`** (2)

| Original | Rust item | Contract |
|---|---|---|
| `_batimer_get`, `_batimer_set` | `StepTimers::get(&self, timer: StepTimerId) -> f32`<br>`StepTimers::set(&mut self, timer: StepTimerId, value: f32)` | A stepped timer; the set stores the value now and before. |

**`ControlMaskStack`** (3)

| Original | Rust item | Contract |
|---|---|---|
| `func_80091E48`, `func_80091E6C` | `ControlMaskStack::push(&mut self, mask: ControlMask)`<br>`ControlMaskStack::pop(&mut self)` | Push a mask; pop one (neither tests the stack's three entries). |
| `func_80091E80` | `ControlMaskStack::allows(&self, mask: ControlMask) -> bool` | Whether the top mask has all of the bits. |

**`ControlLocks`** (4)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009CC68` | `ControlLocks::top(&self) -> ControlLock` | The kind of the top control lock; 0 without one. |
| `func_8009CC18` | `ControlLocks::target(&self) -> Option<Vec3>` | The target of the top lock, if it has one. |
| `func_8009CCFC` | `ControlLocks::push(&mut self, lock: ControlLock)` | Pushes a lock without a target (no test of the eight entries). |
| `func_8009CD70` | `ControlLocks::set_target(&mut self, target: Option<&Vec3>)` | Gives the top lock a target (`None`: the zero point). |

**`Interrupt`** (8)

| Original | Rust item | Contract |
|---|---|---|
| `func_80099A34`, `func_80099A40` | `Interrupt::value(&self, index: usize) -> f32` | The two floats of the arguments. |
| `func_80099A4C` | `Interrupt::marker(&self) -> Option<MarkerId>` | The marker of the arguments. |
| `func_80099A58`, `func_80099A64`, `func_80099A70` | `Interrupt::word(&self, index: usize) -> i32` | The three words. |
| `func_80099A7C` | `Interrupt::position(&self) -> Vec3` | The position. |
| `func_8009ACF4`, `func_8009AD04` | `Interrupt::set_value(&mut self, index: usize, value: f32)` | Set the two floats. |
| `func_8009AD14` | `Interrupt::set_marker(&mut self, marker: Option<MarkerId>)` | Sets the marker. |
| `func_8009AD20`, `func_8009AD2C`, `func_8009AD38` | `Interrupt::set_word(&mut self, index: usize, value: i32)` | Set the three words. |
| `func_8009AD44` | `Interrupt::set_position(&mut self, position: &Vec3)` | Sets the position. |

**`Drone`** (8)

| Original | Rust item | Contract |
|---|---|---|
| `_badrone_entrypoint_3` | `Drone::mode(&self) -> DroneMode` | The running request. |
| `_badrone_entrypoint_1` | `Drone::mode_property(&self, data: &FormData) -> u8` | The row of the mode table for the running request (ROM content, read through `FormData`). **[D]** |
| `_badrone_entrypoint_5` | `Drone::reset_walk(&mut self)` | Clears the walk request's options (speed and duration 1, no point, no hook). |
| `_badrone_entrypoint_10`, `_badrone_entrypoint_12` | `Drone::set_byte_04(&mut self, value: u8)`<br>`Drone::set_byte_05(&mut self, value: u8)` | Store the bytes +0x04 and +0x05; group 3 names them. |
| `_badrone_entrypoint_11` | `Drone::set_on_arrival(&mut self, hook: Option<fn(&mut W, i32, PlayerSlot)>, argument: i32)` | Stores the hook called on arrival and its argument (two fields: a `None` hook keeps the argument; Q-4c3-9, APPLY_DECISIONS #6). |
| `_badrone_entrypoint_33` | `Drone::set_point_24(&mut self, point: &Vec3)` | Stores the point +0x24. |
| `_badrone_entrypoint_32` | `Drone::reset(&mut self)` | No request pending, none running. |

**`Yaw`** (6)

| Original | Rust item | Contract |
|---|---|---|
| `yaw_get`, `yaw_getIdeal` | `Yaw::get(&self) -> f32`<br>`Yaw::ideal(&self) -> f32` | The yaw and the yaw it turns to. |
| `yaw_set`, `yaw_setIdeal` | `Yaw::set(&mut self, angle: f32)`<br>`Yaw::set_ideal(&mut self, angle: f32)` | Store them, brought into 0 to 360. |
| `yaw_applyIdeal` | `Yaw::apply_ideal(&mut self)` | The yaw becomes the ideal. |
| `yaw_setUpdateType` | `Yaw::set_update_mode(&mut self, mode: YawUpdateMode)` | How the yaw follows its ideal. |

**`Roll`** (4)

| Original | Rust item | Contract |
|---|---|---|
| `baroll_get`, `baroll_getIdeal`, `baroll_setIdeal`, `baroll_applyIdeal` | `Roll::get(&self) -> f32`<br>`Roll::ideal(&self) -> f32`<br>`Roll::set_ideal(&mut self, angle: f32)`<br>`Roll::apply_ideal(&mut self)` | As the yaw's. |

**`Pitch`** (4)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009BFCC`, `func_8009BFD8`, `func_8009BF5C`, `func_8009BFBC` | `Pitch::get(&self) -> f32`<br>`Pitch::ideal(&self) -> f32`<br>`Pitch::set_ideal(&mut self, angle: f32)`<br>`Pitch::apply_ideal(&mut self)` | As the yaw's. |

**`Position`** (5)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009C128` | `Position::get(&self) -> Vec3` | The position. |
| `func_8009C150` | `Position::y(&self) -> f32` | Its height. |
| `func_8009C188` | `Position::vector_18(&self) -> Vec3` | The vector +0x18; group 4 names it. |
| `func_8009C1CC`, `func_8009C1F8` | `Position::pending(&self) -> Vec3`<br>`Position::set_pending(&mut self, displacement: &Vec3)` | The pending displacement (+0x24), which the update adds to the position. |

**`Physics`** (14)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009BAF4` | `Physics::mode(&self) -> PlayerPhysicsMode` | The integrator in use. |
| `baphysics_get_target_horizontal_velocity`, `baphysics_set_target_horizontal_velocity` | `Physics::target_speed(&self) -> f32`<br>`Physics::set_target_speed(&mut self, speed: f32)` | The speed aimed at. |
| `baphysics_get_vertical_velocity`, `baphysics_set_vertical_velocity` | `Physics::vertical_velocity(&self) -> f32`<br>`Physics::set_vertical_velocity(&mut self, velocity: f32)` | The velocity's y. |
| `func_8009BB24` | `Physics::velocity(&self) -> Vec3` | The velocity. |
| `func_8009BA9C` | `Physics::set_velocity(&mut self, velocity: Option<&Vec3>)` | Sets the velocity (`None`: zero). |
| `func_8009BB5C` | `Physics::horizontal_speed(&self) -> f32` | The speed over ground. |
| `func_8009BB18` | `Physics::float_40(&self) -> f32` | The float +0x40; group 4 names it (the dust reads it as a direction). |
| `func_8009BC08` | `Physics::work_position(&self) -> Vec3` | The vector +0x04 (the position the physics works on). |
| `func_8009BD18` | `Physics::set_scale(&mut self, scale: f32)` | Stores the scale (+0x50). |
| `_bamovespline_entrypoint_4` | `Physics::on_path(&self) -> bool` | Whether the path movement is in its mode 4. |
| `_bamovespline_entrypoint_7` | `Physics::set_path(&mut self, path: i16)` | Stores the path's id. |
| `_bamovegoto_entrypoint_12` | `Physics::set_goto_target(&mut self, target: &Vec3)` | Stores the walk's target. |

**`TurnControl`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009D2E4` | `TurnControl::mode(&self) -> TurnMode` | The turn mode. |

**`WaterState`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `func_800A0FCC` | `WaterState::grounded(&self) -> u8` | The byte +0x02 ("on firm ground"), as it is. |

**`ClimbTarget`** (3)

| Original | Rust item | Contract |
|---|---|---|
| `func_80098590` | `ClimbTarget::bottom(&self) -> Vec3` | The lower end of what the player may climb. |
| `func_80098730`, `func_80098778` | `ClimbTarget::offer(&mut self, bottom: &Vec3, top: &Vec3, radius: f32, first: i32, second: i32)`<br>`ClimbTarget::offer_with(&mut self, bottom: &Vec3, top: &Vec3, radius: f32, first: i32, second: i32, value: f32)` | Offer a climb (lower end, upper end, radius, two words; the second also a float) of kind 1 or 2. |

**`PlayerMarker`** (3)

| Original | Rust item | Contract |
|---|---|---|
| `func_8008E938` | `PlayerMarker::marker(&self) -> Option<MarkerId>` | The player's marker. |
| `func_8008E9AC` | `PlayerMarker::word_04(&self) -> i32` | The word +0x04 (the actor id of what the player touched last); group 4 names it. |
| `func_8008E92C` | `PlayerMarker::word_18(&self) -> i32` | The word +0x18; group 4 names it. |

**`PlayerCollision`** (17)

| Original | Rust item | Contract |
|---|---|---|
| `func_80095870` | `PlayerCollision::size(&self) -> (f32, f32)` | The radius and the height the collision works with (+0x04, +0x08). |
| `func_80096394` | `PlayerCollision::displacement(&self) -> Vec3` | The displacement +0x90. |
| `func_80096434` | `PlayerCollision::word_74(&self) -> i32` | The word +0x74; group 4 names it. |
| `func_8009650C`, `func_80096518` | `PlayerCollision::contact(&self) -> u8`<br>`PlayerCollision::stable(&self) -> u8` | The contact byte +0x55 and the "stable" byte +0x56, as they are. |
| `func_8009640C` | `PlayerCollision::just_landed(&self) -> bool` | Was not stable and is now. **[D]** |
| `func_800965D4` | `PlayerCollision::standing_on(&self) -> Option<MarkerId>` | The marker the player stands on. |
| `func_80096364` | `PlayerCollision::floor_height(&self) -> f32` | The floor's height (`GroundTracker::floor_height`). |
| `func_800963C0` | `PlayerCollision::floor_normal(&self) -> Vec3` | The floor's normal. |
| `func_800964DC` | `PlayerCollision::water_height(&self) -> f32` | The water surface's height. |
| `func_80096544` | `PlayerCollision::water_found(&self) -> bool` | Whether water was found at the player. **[D]** |
| `func_80096628`, `func_8009659C`, `func_80096568` | `PlayerCollision::floor_flags(&self) -> u32`<br>`PlayerCollision::floor_has(&self, mask: u32) -> u32`<br>`PlayerCollision::floor_material_is(&self, material: u32) -> bool` | The floor's surface flags; masked; whether the bits 0x1F00 equal a value. |
| `func_800966BC`, `func_800966E0`, `func_80096670` | `PlayerCollision::water_flags(&self) -> u32`<br>`PlayerCollision::water_triangle(&self) -> CollisionTriangle`<br>`PlayerCollision::floor_owner(&self) -> Option<AssetRef>` | Three more values of the ground tracker (`func_800C67E0`, `67E8`, `67C8`); 4c-4's typed forms (N4; P2-66). |

**`GroundTracker`** (4)

| Original | Rust item | Contract |
|---|---|---|
| `func_800C6784` | `GroundTracker::floor_height(&self) -> f32` | The floor's height; with the tracker's byte +0x95 at least 15 below the water surface. |
| `func_800C675C` | `GroundTracker::floor_normal(&self) -> Vec3` | The floor's normal. |
| `func_800C673C` | `GroundTracker::float_78(&self) -> f32` | The float +0x78; group 4 names it. |
| `func_800C68AC` | `GroundTracker::set_position(&mut self, position: &Vec3)` | Stores the point the tracker searches from (+0x4C). |

**`HitSpheres`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009E138` | `HitSpheres::radius(&self, sphere: usize) -> f32` | A sphere's radius. |

**`Knockback`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `_babounce_entrypoint_7` | `Knockback::set_attacker(&mut self, attacker: Option<MarkerId>)` | Stores who knocked the player back (+0x10). |

**`PlayerModel`** (11)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009224C` | `PlayerModel::drawn(&self) -> u8` | The byte +0x1A (P2-72). |
| `func_80092B8C` | `PlayerModel::aim_offset(&self) -> (Vec3, f32)` | The aim offset (+0x64) and its reach (+0x70). |
| `func_80092BC4`, `func_800932CC` | `PlayerModel::yaw_override_on(&self) -> u8`<br>`PlayerModel::set_yaw_override_on(&mut self, on: i32)` | The switch +0xC4 (the setter restarts `yaw_override` when it switches on; P2-72). |
| `func_80092BD0` | `PlayerModel::yaw_override(&self) -> f32` | The float +0xC8 (P2-72). |
| `func_80092BDC` | `PlayerModel::scale(&self) -> f32` | The float +0x1C (P2-72). |
| `func_80092BE8`, `func_8009328C` | `PlayerModel::drawn_yaw(&self) -> f32`<br>`PlayerModel::set_drawn_yaw(&mut self, yaw: f32)` | The yaw the model is drawn with (+0x28); the setter brings it into 0 to 360. |
| `func_80092D18` | `PlayerModel::offset(&self) -> Vec3` | The offset +0x44 (P2-72). |
| `func_80092EA4`, `func_80092EB0` | `PlayerModel::shown(&self) -> u8`<br>`PlayerModel::shown_in_own_view(&self) -> u8` | The bytes +0x17 ("shown") and +0x18 (P2-72). |

**`EyeBlink`** (2)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009514C`, `func_800951B4` | `EyeBlink::close_eyes(&mut self)`<br>`EyeBlink::open_eyes(&mut self)` | Close and open both eyes at the standard speeds. |

**`Appearance`** (3)

| Original | Rust item | Contract |
|---|---|---|
| `func_800A0CF4` | `Appearance::set_expression(&mut self, expression: i32)` | Sets the expression at once. |
| `func_800A0D68`, `func_800A0DB8` | `Appearance::set_banjo_alone(&mut self, value: u8)`<br>`Appearance::set_feet(&mut self, value: u8)` | Store the bytes +0x17 and +0x0F (4c-5's names, P2-72). |

**`Cough`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `_bacough_entrypoint_1` | `Cough::state(&self) -> u8` | The cough's state (0 reset, 1 off, 2 on). |

**`PlayerSounds`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `func_8009E0AC` | `PlayerSounds::set_positional(&mut self, positional: u32)` | Whether the player's sounds are placed in the world (the argument as it is) [O1]. |

**`BackpackPose`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `_bapackctrl_entrypoint_3` | `BackpackPose::reset(&mut self)` | Resets the pose's springs. |

**`EggSelection`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `func_80094510` | `EggSelection::selected(&self, lists: &EggLists) -> EggKind` | The egg kind that is selected (through the list of the mode: ROM content, `Players::egg_lists`). |

**`FirstPerson`** (6)

| Original | Rust item | Contract |
|---|---|---|
| `_bafpctrl_entrypoint_4` | `FirstPerson::mode(&self) -> FirstPersonMode` | The mode. |
| `_bafpctrl_entrypoint_5` | `FirstPerson::is_aiming_eggs(&self) -> bool` | Whether the byte +0x14 is 2 (P2-76). |
| `_bafpctrl_entrypoint_3` | `FirstPerson::look_scale(&self) -> f32` | The look's speed for the field of view (+0x18). **[D]** |
| `_bafpctrl_entrypoint_9` | `FirstPerson::set_follows_body(&mut self, value: u8)` | Stores the byte +0x11 (P2-76). |
| `_bafpctrl_entrypoint_11` | `FirstPerson::set_options(&mut self, mask: u32, on: bool)` | Sets or clears bits of the options word (+0x00). |
| `_bafpctrl_entrypoint_12` | `FirstPerson::set_fixed_angles(&mut self, value: &Vec3)` | Stores the vector +0x04 (P2-76). |

**`Carry`** (2)

| Original | Rust item | Contract |
|---|---|---|
| `_bahold_entrypoint_5` | `Carry::held(&self) -> Option<MarkerId>` | The marker of what the player carries. |
| `_bahold_entrypoint_7` | `Carry::set_offsets(&mut self, height: f32, second: f32)` | Where the carried thing is held (a height and a second float). |

**`Shoes`** (2)

| Original | Rust item | Contract |
|---|---|---|
| `_bashoes_entrypoint_1` | `Shoes::mode(&self) -> ShoesMode` | The mode. |
| `_bashoes_entrypoint_12` | `Shoes::set_time(&mut self, time: f32)` | Stores the time the shoes last (+0x00). |

**`TalonTorpedo`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `_bakaztorpedo_entrypoint_3` | `TalonTorpedo::restart(&mut self)` | Restarts the float +0x10. |

**`DeathmatchAmmo`** (1)

| Original | Rust item | Contract |
|---|---|---|
| `_badeathmatch_entrypoint_4` | `DeathmatchAmmo::egg_of_item(item: i32) -> EggKind` | The egg kind of a pick-up item; 0 for others. |

#### 5.4.2 The `api`'s wrappers (R-facade)

A by-slot wrapper is merged with the function it calls; a main-player
wrapper is a function of `player::api`. "Named in §5 as": the trait or
type of §5.2.1 or §5.4.1 that names the wrapper, or its callee. A dash:
no second module calls it (group 1 plans it by R-facade).

| Wrapper (`core2/1ECE0B0.c`, by slot) | Calls | Named in §5 as |
|---|---|---|
| `func_800F4924` | `func_800A17A8` | `PlayerWorld` |
| `func_800F4950` | `_baattach_entrypoint_2` | – |
| `func_800F497C` | `_badrone_entrypoint_5` | `Drone` (the callee) |
| `func_800F49A8` | `_badrone_entrypoint_10` | `Drone` (the callee) |
| `func_800F49D4` | `_badrone_entrypoint_11` | `Drone` (the callee) |
| `func_800F4A00` | `_badrone_entrypoint_12` | `Drone` (the callee) |
| `func_800F4A2C` | `_badrone_entrypoint_13` | `StateMachineWorld` (the callee) |
| `func_800F4A58` | `_badrone_entrypoint_14` | `StateMachineWorld` (the callee) |
| `func_800F4A8C` | `_badrone_entrypoint_15` | `StateMachineWorld` (the callee) |
| `func_800F4AC0` | `_badrone_entrypoint_16` | `StateMachineWorld` (the callee) |
| `func_800F4AF4` | `func_800A4DA4` | – |
| `func_800F4B20` | `func_800A4E30` | – |
| `func_800F4B4C` | `func_8009E674` | `PlayerWorld` |
| `func_800F4B8C` | `func_800F3930` | `PlayerWorld` |
| `func_800F4BB8` | `func_800F3A78` | `PlayerWorld` |
| `func_800F4BE4` | `func_8009E674` | `StateMachine` (the callee) |
| `func_800F4CC0` | `func_80091E6C` | `ControlMaskStack` (the callee) |
| `func_800F4CEC` | `func_80091E48` | `ControlMaskStack` (the callee) |
| `func_800F4F98` | `_baattach_entrypoint_5` | – |
| `func_800F51F0` | `func_80093504` | `PlayerWorld` |
| `func_800F5268` | `_bafpctrl_entrypoint_4` | `FirstPerson` (the callee) |
| `func_800F52B8` | `func_8008EF3C` | `PlayerWorld` |
| `func_800F52E4` | `func_8008F4F0` | `AbilitiesWorld` |
| `func_800F5378` | `baanim_getAnimCtrlPtr` | – |
| `func_800F53A4` | `func_8008E938` | `PlayerMarker` (the callee) |
| `func_800F5410` | `func_800A3274` | `PlayerWorld` |
| `func_800F543C` | `func_800A3274` | `CommonState` (the callee) |
| `func_800F5470` | `func_80098590` | `PlayerWorld` |
| `func_800F549C` | `bastatetimer_get` | `StateTimers` (the callee) |
| `func_800F54F0` | `bakey_getControllerIndex` | `PlayerInputWorld` |
| `func_800F551C` | `func_800A3148` | `LifecycleWorld` (the callee) |
| `func_800F554C` | `func_80092BDC` | `PlayerModel` (the callee) |
| `func_800F5578` | `func_800A1718` | `VitalsWorld` (the callee) |
| `func_800F55A4` | `func_800A1760` | `VitalsWorld` (the callee) |
| `func_800F55D0` | `func_800965D4` | `PlayerWorld` |
| `func_800F55FC` | `func_80096628` | `PlayerCollision` (the callee) |
| `func_800F5628` | `func_80096364` | `PlayerCollision` (the callee) |
| `func_800F5654` | `func_80096670` | `PlayerCollision` (the callee) |
| `func_800F5680` | `func_800963C0` | `PlayerWorld` |
| `func_800F56AC` | `func_80096694` | `PlayerCollisionWorld` (the callee) |
| `func_800F56D8` | `_bahold_entrypoint_5` | `PlayerWorld` |
| `func_800F5754` | `_bahold_entrypoint_5` | `Carry` (the callee) |
| `func_800F5794` | `func_800F3B3C` | `PlayerWorld` |
| `func_800F57C0` | `func_8008E9B8` | `PlayerWorld` |
| `func_800F57F0` | `func_800F3B90` | `PlayerWorld` |
| `func_800F586C` | `func_80098B5C` | – |
| `func_800F58A0` | `_bswalk_entrypoint_0` | – |
| `func_800F58CC` | `func_80096394` | `PlayerCollision` (the callee) |
| `func_800F58F8` | `func_800A3354` | – |
| `func_800F5924` | `func_800A3360` | – |
| `func_800F5950` | `func_800A3148` | `LifecycleWorld` (the callee) |
| `func_800F59D4` | `_bapackctrl_entrypoint_1` | – |
| `func_800F5A00` | `func_800F3BB0` | `Player` |
| `func_800F5A2C` | `func_800F3BD0` | `PlayerWorld` |
| `func_800F5A58` | `func_800F3BB0` | `Player` (the callee) |
| `func_800F5AE0` | `func_8009BFCC` | `PlayerWorld` |
| `func_800F5B0C` | `func_8009CC68` | `PlayerWorld` |
| `func_800F5B38` | `func_800F3E84` | `Player` (the callee) |
| `func_800F5BC4` | `func_80092B8C` | `PlayerWorld` |
| `func_800F5C94` | `func_800F3ED0` | `PlayerWorld` |
| `func_800F5CC0` | `bastick_getAngle` | `PlayerWorld` |
| `func_800F5CEC` | `bastick_distance` | `PlayerWorld` |
| `func_800F5D18` | `func_800F40EC` | `LifecycleWorld` (the callee) |
| `func_800F5D44` | `func_800A33CC` | – |
| `func_800F5D70` | `func_8009BB24` | `Physics` (the callee) |
| `func_800F5D9C` | `func_800F4200` | `Player` (the callee) |
| `func_800F5E24` | `func_800966BC` | `PlayerCollision` (the callee) |
| `func_800F5E50` | `func_800966E0` | `PlayerCollision` (the callee) |
| `func_800F5ECC` | `func_800A4C68` | – |
| `func_800F5EF8` | `func_800A4C88` | `PlayerWorld` |
| `func_800F5F24` | `yaw_get` | `PlayerWorld` |
| `func_800F5F50` | `yaw_getIdeal` | `PlayerWorld` |
| `func_800F5F7C` | `func_8009C150` | `Position` (the callee) |
| `func_800F5FA8` | `bakey_setState` | `PlayerWorld` |
| `func_800F5FE0` | `bakey_setState` | `PlayerWorld` |
| `func_800F6018` | `bakey_setState` | `Buttons` (the callee) |
| `func_800F6388` | `func_8008F788` | – |
| `func_800F63B4` | `func_8008F7B4` | `AbilitiesWorld` (the callee) |
| `func_800F63E0` | `func_8008F854` | – |
| `func_800F640C` | `func_8008F828` | – |
| `func_800F6438` | `func_800F4244` | `Players` |
| `func_800F6478` | `func_800F424C` | `PlayerWorld` |
| `func_800F6604` | `_bacough_entrypoint_1` | `Cough` (the callee) |
| `func_800F6690` | `func_80092EB0` | `PlayerWorld` |
| `func_800F66BC` | `func_8008DAE8` | `PlayerInputWorld` (the callee) |
| `func_800F66F0` | `bs_getCurrentState` | `StateMachine` (the callee) |
| `func_800F690C` | `baflag_isTrue` | `PlayerFlags` (the callee) |
| `func_800F693C` | `func_8008DD70` | `Player` (the callee) |
| `func_800F6AA4` | `bs_getCurrentState` | `StateMachine` (the callee) |
| `func_800F6C5C` | `player_isStable` | `PlayerWorld` |
| `func_800F6D24` | `func_8008E124` | `PlayerWorld` |
| `func_800F6E80` | `func_800A336C` | – |
| `func_800F70BC` | `func_8009E71C` | `StateMachine` (the callee) |
| `func_800F70EC` | `func_8009BD44` | `Invulnerability` (the callee) |
| `func_800F711C` | `func_8009E674` | `PlayerWorld` |
| `func_800F7150` | `func_80094510` | `EggSelection` (the callee) |
| `func_800F71D4` | `func_8008E37C` | `Player` (the callee) |
| `func_800F7364` | `func_80092AA4` | – |
| `func_800F7620` | `_bamotor_entrypoint_1` | `PlayerInputWorld` (the callee) |
| `func_800F7B9C` | `func_8009E7C8` | `StateMachineWorld` |
| `func_800F7E9C` | `func_800A4E74` | – |
| `func_800F7ECC` | `bastatetimer_set` | `StateTimers` (the callee) |
| `func_800F7F00` | `func_80098778` | `ClimbTarget` (the callee) |
| `func_800F7F50` | `func_80098730` | `ClimbTarget` (the callee) |
| `func_800F80E4` | `func_800947EC` | – |
| `func_800F8150` | `func_80093370` | – |
| `func_800F817C` | `func_8009337C` | – |
| `func_800F81A8` | `func_800A1870` | `VitalsWorld` (the callee) |
| `func_800F81D4` | `_bafpctrl_entrypoint_12` | `FirstPerson` (the callee) |
| `func_800F8200` | `func_800F4524` | `Player` (the callee) |
| `func_800F822C` | `_bahold_entrypoint_7` | `Carry` (the callee) |
| `func_800F8268` | `func_800A38F0` | `CommonState` (the callee) |
| `func_800F8294` | `func_800F452C` | `PlayerWorld` |
| `func_800F82D4` | `func_800F457C` | `PlayerWorld` |
| `func_800F8300` | `func_800F45B0` | `PlayerWorld` |
| `func_800F832C` | `func_800F45E0` | `PlayerWorld` |
| `func_800F8358` | `_baduo_entrypoint_7` | `PartyWorld` (the callee) |
| `func_800F838C` | `func_8008F748` | – |
| `func_800F83B8` | `func_800A3514` | `PlayerWorld` |
| `func_800F83E4` | `baphysics_set_vertical_velocity` | `Physics` (the callee) |
| `func_800F8418` | `func_800F4648` | `PlayerWorld` |
| `func_800F849C` | `func_8009BD18` | `Physics` (the callee) |
| `func_800F84D0` | `func_8009659C` | `PlayerCollision` (the callee) |
| `func_800F8804` | `func_8009CD70` | `ControlLocks` (the callee) |
| `func_800F8874` | `func_8009224C` | `PlayerModel` (the callee) |

| Wrapper (`core2/1E691A0.c`, the main player) | Calls with the main player's slot | Named in §5 as |
|---|---|---|
| `func_8008F8B0` | `func_800F497C` | – |
| `func_8008F8D8` | `func_800F49A8` | – |
| `func_8008F904` | `func_800F49D4` | – |
| `func_8008F938` | `func_800F4A00` | – |
| `func_8008F964` | `func_800F4A2C` | – |
| `func_8008F990` | `func_800F4A58` | – |
| `func_8008F9C4` | `func_800F4A8C` | – |
| `func_8008F9F8` | `func_800F4AC0` | – |
| `func_8008FA2C` | `func_800F4B8C` | `PlayerWorld` (the callee) |
| `func_8008FA60` | `func_800F4BB8` | `PlayerWorld` (the callee) |
| `func_8008FA94` | `func_800F4D18` | – |
| `func_8008FAC8` | `func_800F4D74` | – |
| `func_8008FB10` | `func_800F4EC8` | `PlayerWorld` (the callee) |
| `func_8008FB58` | `func_800F4F34` | `PlayerWorld` |
| `func_8008FB94` | `func_800F4924` | `PlayerWorld` (the callee) |
| `func_8008FC00` | `func_800F5578` | – |
| `func_8008FC28` | `func_800F55A4` | – |
| `func_8008FC70` | `func_800F81A8` | – |
| `func_8008FC9C` | `func_800F521C` | `StateMachineWorld` (the callee) |
| `func_8008FCC8` | `func_800F52B8` | `PlayerWorld` (the callee) |
| `func_8008FCF4` | `func_800F52E4` | `AbilitiesWorld` (the callee) |
| `func_8008FD20` | `func_800F5378` | – |
| `func_8008FD48` | `func_800F5410` | `PlayerWorld` |
| `func_8008FD70` | `func_800F543C` | – |
| `func_8008FD98` | `func_800F549C` | – |
| `func_8008FDC4` | `func_800F55FC` | – |
| `func_8008FDEC` | `func_800F56D8` | `PlayerWorld` |
| `func_8008FE14` | `func_800F5704` | `PlayerWorld` |
| `func_8008FE3C` | `func_800F57F0` | `PlayerWorld` |
| `func_8008FE68` | `func_800F5A00` | `PlayerWorld` |
| `func_8008FE94` | `func_800F5A2C` | `PlayerWorld` |
| `func_8008FEC8` | `func_800F58A0` | – |
| `func_8008FEF0` | `func_800F5AE0` | `PlayerWorld` (the callee) |
| `func_8008FF18` | `func_800F5B0C` | `PlayerWorld` (the callee) |
| `func_8008FF40` | `func_800F5B38` | – |
| `func_8008FF6C` | `func_800F5C94` | `PlayerWorld` |
| `func_8008FF94` | `func_800F5D18` | – |
| `func_8008FFBC` | `func_800F5D70` | – |
| `func_8008FFE8` | `func_800F5EF8` | `PlayerWorld` |
| `func_80090010` | `func_800F5F24` | `PlayerWorld` (the callee) |
| `func_80090080` | `func_800F5FA8` | `PlayerWorld` (the callee) |
| `func_800900A8` | `func_800F6018` | – |
| `func_800900D0` | `func_800F63B4` | – |
| `func_800900FC` | `func_800F640C` | – |
| `func_80090128` | `func_800F6438` | `PlayerWorld` |
| `func_80090150` | `func_800F6478` | `PlayerWorld` |
| `func_80090178` | `func_800F64A4` | `PlayerWorld` (the callee) |
| `func_800901A4` | `func_800F6634` | – |
| `func_800901CC` | `func_800F66BC` | – |
| `func_80090220` | `func_800F6C1C` | – |
| `func_80090248` | `func_800F6C5C` | `PlayerWorld` (the callee) |
| `func_80090270` | `func_800F6CC8` | – |
| `func_800902BC` | `func_800F70EC` | – |
| `func_800902E4` | `func_800F7200` | `PlayerWorld` |
| `func_8009032C` | `func_800F739C` | – |
| `func_8009039C` | `func_800F7700` | `StateMachineWorld` (the callee) |
| `func_800903F8` | `func_800F7844` | `StateMachineWorld` (the callee) |
| `func_80090434` | `func_800F796C` | `StateMachineWorld` (the callee) |
| `func_80090460` | `func_800F79DC` | `StateMachineWorld` (the callee) |
| `func_80090494` | `func_800F7A2C` | `StateMachineWorld` (the callee) |
| `func_800904C8` | `func_800F7B9C` | `StateMachineWorld` (the callee) |
| `func_800904F4` | `func_800F7BC8` | `StateMachineWorld` (the callee) |
| `func_80090528` | `func_800F7C0C` | `StateMachineWorld` (the callee) |
| `func_8009055C` | `func_800F7C58` | `StateMachineWorld` (the callee) |
| `func_80090590` | `func_800F7CF4` | `StateMachineWorld` (the callee) |
| `func_800905C4` | `func_800F7DE8` | `StateMachineWorld` (the callee) |
| `func_800905F8` | `func_800F7E64` | – |
| `func_80090624` | `func_800F7ECC` | – |
| `func_80090658` | `func_800F7F98` | `PlayerWorld` |
| `func_80090684` | `func_800F8200` | – |
| `func_800906B0` | `func_800F8294` | `PlayerWorld` (the callee) |
| `func_800906DC` | `func_800F832C` | `PlayerWorld` (the callee) |
| `func_80090708` | `func_800F82D4` | `PlayerWorld` |
| `func_80090734` | `func_800F8300` | `PlayerWorld` (the callee) |
| `func_80090768` | `func_800F83B8` | `PlayerWorld` |
| `func_80090794` | `func_800F5D9C` | – |
| `func_800907C0` | `func_800F8418` | `PlayerWorld` (the callee) |
| `func_800907EC` | `func_800F8730` | `StateMachineWorld` (the callee) |
| `func_80090818` | `func_800F87A4` | `PlayerWorld` |
| `func_80090840` | `func_800F8804` | – |
| `func_8009086C` | `func_800F8150` | – |

The functions of the two TUs that are not in the tables (the roster's
own: spawn, remove, update, draw; and the composites such as
`func_800F6774`, `func_800F682C`, `func_800F4C24`) are functions of
`player::party`, `player::api` and `player::state_machine` by the
mapping; those a second module calls are in §5.2.1.

#### 5.4.3 Left to the owner (R-up)

Shared functions of the input list that no declaration of this plan
names, by module, with their callers (group: number of calling
functions). The owner gives each its form by R-player; a caller plans
against the owner's plan and raises a question if it is not there.
Defragmentation functions among them are not ported.

- **`api`** (13): `func_8008FBC0` (2:1), `func_8008FBE0` (2:1), `func_8008FC00` (2:1), `func_8008FF40` (2:1, 6:1), `func_8008FF94` (6:1), `func_800F5ECC` (5:1), `func_800F6720` (1:1, 2:1), `func_800F6C1C` (1:2, 4:1), `func_800F6CC8` (1:3, 2:1, 6:3), `func_800F6DE0` (6:1), `func_800F6E80` (5:1), `func_800F7364` (5:1), `func_800F8088` (1:1, 6:1).
- **`party`** (3): `func_800F8D50` (2:1), `func_800F86D8` (4a:0 4b:1), `func_800F91EC` (4a:0 4b:1).
- **`lifecycle`** (1): `func_800F46D8` (1:1).
- **`lifecycle::attach`** (2): `_baattach_entrypoint_2` (1:1), `_baattach_entrypoint_5` (1:1).
- **`state_machine`** (1): `func_8009CCA4` (2:1).
- **`state_machine::form_data`** (5): `_badata_entrypoint_14` (1:1), `_badata_entrypoint_17` (5:1), `_badata_entrypoint_19` (5:1), `_badata_entrypoint_33` (2:1, 3:1), `_badata_entrypoint_35` (2:2, 3:3).
- **`collision`** (2): `func_8008E9B8` (1:1, 2:1), `func_800963E4` (2:1).
- **`movement`** (1): `func_8009C0BC` (2:1).
- **`appearance`** (2): `func_80092AD8` (5:3, 6:1), `func_80092B04` (4:1, 5:4).
- **`appearance::backpack`** (1): `_bapackctrl_entrypoint_1` (1:1, 2:1).
- **`appearance::invisibility`** (1): `_bainvisible_entrypoint_9` (1:1).
- **`abilities`** (4): `func_8008F748` (1:1), `func_8008F788` (1:1), `func_8008F828` (1:1), `func_8008F854` (1:1).
- **`abilities::eggs::cursor`** (1): `_baeggcursor_entrypoint_1` (2:1).

## 6. The state machine's shape — fixed

From `core2/1E77A20.c` (the state block and `bs_setState`), `1E76360.c`
(the state table), `1E72EA0.c` (the interrupt's arguments, the queue, the
default answers), `1E76500.c` (the control locks), `1E6B700.c` (the
control mask, the death trigger), `bastatetimer.c`, `ba/timer`,
`ba/drone`, `ba/data`, `ba/statemem`; all read in full.

### 6.1 The state block and the table

- **`StateMachine`** (+0x120, 0x14 bytes; group 3): the previous (+0x00),
  the current (+0x04) and the next (+0x08) state, the code of the
  interrupt being delivered (+0x0C, a halfword) and its reply (+0x0E);
  +0x10 is group 3's to name.
- **The state table** (`D_80117F30`) has **401 rows** of 12 bytes: the
  state's id, its class, its traits, and a **getter**: a function of the
  state's family that takes a script number (0 exit, 1 enter, 2 update,
  3 interrupt) and hands out the family's function for it, or NULL. Row 0
  is "no state", the last row a terminator; a few rows in between have no
  getter.
- **In Rust the table is two things.** The id, class and traits are ROM
  content (R-1.10): `Players::state_table: Vec<StateRow>`, loaded at run
  time, read by the level-2 functions `state_has` and `state_class`
  (`func_8009CA70`, `func_8009CBDC`). The getter column is code:
  `StateTableWorld::state_hook(state, script)`, which the oracle sees as
  the getter's call (a callback stub that hands out the hook, as stage F's
  kind getters; I19) and the concrete `World` answers with a `match` over
  the state that names the family's functions (R-hook of 4b: the table
  that names functions is an enum's conversion, not copied data). That
  `match` is 4d's (`player::states`); 4c ports nothing of it.

### 6.2 Enter, update, leave, interrupt

| What | Original | In Rust | Contract |
|---|---|---|---|
| change of state | `bs_setState` | `state_machine::set_state(world, player, next)`; others call `StateMachineWorld::set_state` | nothing for `NONE`; the next state is stored; the current state's exit hook (asked twice: test and call); previous := current, current := next, next := `NONE`; the new state's enter hook. A hook may call `set_state` again (the exit hook of a state that hands on); the stores keep the original's order (§5.3 case 1) |
| the frame's update | `func_8009E83C` | a `LifecycleStep` of the update list (after the input's updates) | the current state's update hook, if it has one |
| an interrupt | `func_8009E7C8` | `state_machine::send_interrupt` / `StateMachineWorld::send_interrupt` | stores the code and the reply `IGNORED`; calls the current state's interrupt hook, if it has one; returns the reply the hook left (`StateMachine::set_reply`) |
| the arguments | the setters `func_8009ACF4` to `func_8009AD44`, the getters `func_80099A34` to `func_80099A7C` | methods on `Interrupt` (§5.4.1) | the sender fills what the code needs, then sends; nothing clears the arguments between two interrupts (O3) |
| the queue | `func_8009989C`, `func_80099970` | `queue_interrupt`; a `LifecycleStep` at the update list's start | five entries; an interrupt a state cannot take now is kept with its arguments and sent again, one per frame |
| the default answers | `func_80099B94` (549 lines), `func_8009AB78`, `func_80099AA8` | `answer_interrupt`, `answer_interrupt_carrying`, `answer_interrupt_later` | the function most states name as their interrupt hook: a `switch` over about ninety codes; each arm works on the player (flags, health, the drone's request, the shoes, the pair) and ends with a reply and `set_state`. Group 3 cuts it into one helper per family of codes (planner brief §5.4) |

- **A hook is `StateHook<W>` = `fn(&mut W, PlayerSlot)`** for all four
  scripts. The interrupt hook reads the code from `StateMachine::interrupt`
  and the arguments from `Interrupt`, and answers through
  `StateMachine::set_reply`: the original keeps both in the player, a
  sender reads the reply after the call, and the oracle compares the
  block (so no return value and no `Interrupt` enum with payload: O3, O6
  do not apply; §10).
- **The reply** is `InterruptReply`: `IGNORED` (1) before the hook,
  `ACCEPTED` (2) by a hook that took it. The `api`'s senders return
  "accepted" as a `bool`.

### 6.3 What else drives a state

- **The class** (`StateClass`, 22 values in use): the family whose
  states share a session; `func_8009E71C`, `E74C` and `E77C` ask whether
  the current, next or previous state is of a class, so that an enter
  hook can tell "entered from outside the family" (set-up) from "moved
  inside it". Group 3 names the constants (R-bit: it declares them; a
  group that tests a class uses the constant). The ARCHITECTURE's "state
  class" of a transformation (0xC detonator to 0x11 large T-Rex) is this
  column.
- **The traits** (`StateTraits`): properties the core asks of whatever
  state runs (§7).
- **The control locks** (`ControlLocks`, +0xF0): a stack of up to eight
  requests (a kind 1 to 4 and an optional target) from the world (a
  dialog, a cutscene, a set piece); each frame (`func_8009CF04`, a
  lifecycle step) the kind in force (a request of kind 1 anywhere, else
  the top) is compared with the active one and, on a change, announced by
  an interrupt of the kind (0x1E, 0x1C, 0x1D, 0x25). Popping the last
  request makes the player invulnerable for a short time.
- **The control mask** (`ControlMaskStack`, +0x48): a stack of three bit
  masks; the lifecycle's update and draw test the top mask per part (§7).
- **The drone** (`Drone<W>`, +0x54; `ba/drone`): the state the game puts
  the player in while it drives it. A request sets the wanted mode and
  hands out the drone state of the player's transformation
  (`StateMachineWorld::drone_state`, `walk_to`); the drone state's hooks
  (`bs/drone`, 4d) run the mode. The mode table of `bs/drone` and the
  modes are 4d's.
- **The transformation's tables** (`ba/data`, `FormData`): for the
  player's transformation and situation (a profile, 36 of them), the
  state to rest, fall, land, be hurt or die in, and the animations and
  sounds of the shared states. ROM content; group 3 declares the table
  types and the look-ups (level 2: `FormData` comes as a parameter).
  4d's states call them directly.
- **The state timers** (ten, counted down by the lifecycle each frame;
  two of them stand still while the player is not noticeable) and the
  **step timers** (`ba/timer`: stepped by whoever uses one).
- **The state's scratch** (`Player::scratch`, T30) and the **family's
  memory** (`Player::state_memory`): §3.2.

### 6.4 What a state (in 4c or 4d) may call — fixed

A state's hook is level-4 code of the player. It may:

1. read and write **any block through the methods of §5.4.1** (and those
   the owners add), and the state's scratch and its family's memory
   directly;
2. call a **level-4 function of a 4c module through that module's service
   trait** (§5.2.1), and 4a, 4b and the lower crates as §5.2.2 says;
3. end by **`StateMachineWorld::set_state`** with the next state or
   `NONE`; send an interrupt to its own or another player through
   `send_interrupt`;
4. store a hook in a block (the deferred call, a hit sphere's anchor);
5. **not** hold a borrow of the player across any of 2 to 4, **not** touch
   a block's fields, and **not** call another family's hooks except
   through `set_state` and `send_interrupt`. A state function that 4c's
   core calls by name (not through the table) is a method of
   `PlayerStatesWorld`.

Its bounds are `PlayersState` plus the service traits it calls; a family
may bundle them in one blanket-implemented trait (4a group 1's bound
bundles).

### 6.5 For the 4d interface planner: the cut of `player::states`

- **The unit of the cut is the getter.** A state belongs to the TU of its
  row's getter; the mapping gives the TU its module. By the table, 391
  rows have a getter, in 116 modules of the mapping: 82 under
  `actors::player::states::…` (249 states) and 34 under
  `actors::transformations::…` (142 states); ten rows have none (row 0,
  the terminator and eight between). `python3
  workers/p4c/scratch/states.py families` prints, per module, the number
  of states and the TUs; `rows` prints every row; `classes` and `flags`
  the two columns' use (the values are initialised data and stay out of
  the plans).
- **A family's module exposes** its hooks as `pub fn`s with the signature
  of `StateHook<W>` and its own bounds, and what `PlayerStatesWorld` asks
  of it. 4d's interface plan fixes how the `match` of
  `StateTableWorld::state_hook` reaches them (one function per family
  that maps a script to a hook is the original's shape).
- **Families that share a class share a session** (§6.3) and one
  `StateMemory` variant; the classes group the states more coarsely than
  the getters (22 classes are in use; class 0 holds the states of most of
  the pair's families), which, with the mapping's modules inside class 0, is the
  natural size of a planner group.
- **What 4d's states get from 4c:** the methods of §5.4.1, the traits of
  §5.2.1, `FormData`'s look-ups, the three default interrupt answers, the
  drone's requests, and the rule of §6.4. What they give back: the hooks,
  the `PlayerStatesWorld` methods, the types of `StateMemory`,
  `DroneMemory` and the transformations' blocks (§3.2).
- **Shared states wrapped by many families** (`bs/drone`, `bs/rest`,
  `ba/bounce`; ARCHITECTURE §4.13) are 4d's to shape; 4c fixes only that
  the wrapped state is reached by `set_state` or as a hook, never by a
  borrow of another family's memory.

## 7. Flag words, bit fields and id spaces two groups share — fixed (who names; the readers found)

R-bit and R-flag-type of 4a hold: the group whose unit decides on a bit
(or a value of an id space) names its constant; a unit that only stores
or passes it uses the owner's name; two deciders are a question against
this plan. Constants live in one `impl` block of the type, in the type's
home. Bits are counted from the word's bit 0 and given as masks, as the
callers pass them. "Readers found" are from the bodies read for this plan
(the shared functions and the state machine's TUs), not a search of all
of 4c and 4d.

| Word | Bit or value | Named by | Readers found |
|---|---|---|---|
| `StateTraits` (a state table row's +0x04) | 0x1 | 2 (`medium_class` decides: class 1); 3 declares `IN_WATER` (P1-05; S3's name, T1's `SWIMMING` dropped: APPLY_DECISIONS #27; both read the mask 1) | 2, 4d S3, T1 |
| | 0x40000 | 2 (`medium_class` decides: class 1) | 2 |
| | 0x2 | 2 (`medium_class`: class 2, under water); 3 declares `UNDERWATER` (P1-05, P1-06) | 2, 5 (the breath bubbles ask the class), 4d S3, S4 |
| | 0x4 | 2 (`is_noticeable`); 3 declares `HIDDEN_FROM_ACTORS` (P) (P1-05) | 1 (`func_800F6CC8`: "cannot interact"), 4d S3 |
| | 0x8 (the state is a drone state) | 3 | 1 (`func_800F68B8`, `F711C`, `F6EAC`, `F7180`), 2 (`func_8008DD90`) |
| | 0x10 | 2 (`ignores_hits`); 3 declares `NO_MELT` (P) (P1-05) | 1 (`func_800F6D50`), 3 (interrupt 0x6C), 4d T1 |
| | 0x20 | 2 (`can_talk`); 3 declares `CLOCKWORK_KAZOOIE` (P) (P1-05) | 4d T2 |
| | 0x40 | 3 (the default answers: "the shoes do not interrupt it") | 2 (the handover), 5 (the footsteps) |
| | 0x80 (the shoes' states) | 2 (`movement_class`) | 1 (`func_800F7058`) |
| | 0x200 | 3 declares `KAZOOIE_GLIDE` (P1-05; 4d S3 uses it; Q-4c3-8) | 1 (`func_800F67EC`), 4d S3 |
| | 0x1000, 0x20000, 0x100000, 0x200000, 0x400000 | the caller of the `api` function that asks (`F651C`, `F4BE4`, `F6E00`, `F4B4C`, `F64DC`); 0x200000 is 4b's to name | 1 |
| | 0x400 | 3 (`held_item_ready`: the carried thing can be thrown) | 1 |
| | 0x800 | 3 declares `WALL_WALK` (P1-05; S4's name, S2's `CLAW_CLAMBER` dropped: APPLY_DECISIONS #27) | 4d S2, S4 |
| | 0x2000 | 2 (`is_noticeable`) | – |
| | 0x4000 | 3 declares `BEE_FLYING` (P1-05; 4d T2 uses it; Q-4c3-8); 2's reader `in_trait_4000_state` keeps its name until Q-4c3-8's rename is decided | 2, 3 (`ba/data`'s profile of the bee), 4d T2 |
| | 0x8000 | 2 (`can_talk_on_button`) | – |
| `StateClass` | the constants | 3 declares all of them from the table's users | 2 (classes 8, 9, 0xA, 0x12 to 0x14 in `movement_class` and the handover), 1 (2, 8, 0xA, 0x12, 0x13), 5 (8), 4d |
| `ControlMask` (the top of the stack +0x48; the reset is all seven bits) | 0x01: the model is drawn | 2 (the lifecycle decides on every bit) | 1 (`is_drawn`), 5 |
| | 0x02: the movement's updates (physics, pitch, roll, turn) | 2 | 4 |
| | 0x04: the collision's update | 2 | 4 |
| | 0x08: the marker's hits | 2 | 4 |
| | 0x10: the animation's update | 2 | 5 |
| | 0x20: the update as a whole | 2 | – |
| | 0x40: the R button's taps | 2 (`bainput`) | 6 |
| `PlayerFlagId` | every flag | the group that decides on it; the constants in one `impl PlayerFlagId` block in `player::lifecycle` (group 2 owns `baflag.c`), after a grep for the value | flags read by two or more groups in the bodies read: 1, 2 (the jump's kind: 3 sets, 2 reads), 5, 0x12 (2), 6, 7, 0xE, 0x10, 0x14, 0x19, 0x1A (3 sets from interrupts, 3 and 2 read), 0xF ("the fall is handled": 3, 4d), 9, 0x17, 0x1B (2: `movement_class`; 1), 8 (4: the marker's hit), 0x26, 0x27 (6: `touch_attack`; 1), 0x3F (2: `can_talk`), 0x40 (2: the free), 0x41 (3: the death's music) |
| `InterruptId` | every code | the group that **answers** it (for most: group 3, the default answers); a sender uses the constant. One `impl InterruptId` block in `player::state_machine` | senders found: 1 (the `api`: 0xA, 0x16, 0x17, 0x1F, 0x20, 0x21, 0x23, 0x24, 0x2D, 0x2E, 0x48, 0x4E, 0x58, 0x66, 0x68, 0x7D, 0x84, 0x98, 0x99), 2 (0x1F, 0x88 from the world bounds; 0x1F from the hurt sound), 3 (0x1C to 0x1E, 0x25 from the control locks; 0x94 to a clockwork Kazooie), 4 (0xC from the climb target), 4a, 4b |
| `PlayerStateTimerId` | 0 to 9 | the group that sets the timer (found: 2 sets 4, the invulnerability; 5 sets 9, the invisibility; 4 tests 7, the ledge's cooldown); 3 declares the type, and each other timer is named by the group that finds its setter | 2 (2, 3 in the handover; 3 in `movement_class`; 5), 3 (0 in the carrying answer) |
| `StepTimerId` | the ids | the group that steps the timer (6: 13, the unlimited eggs; 2: 0xE, after a refill by cheat) | 2, 6 |
| `OptionalComponent` | T26 | 2 (declared here from the update's tests) | 1 (the duo switches `Duo`), 5 (`Cough`), 6 |
| `PlayerPhysicsMode` | 0 to 19 | 4 | 3 (0xC in `retarget_walk`), 2 (7 from the world bounds), 4b |
| `TransformationId` | T2 | 2 (declared here from the header) | all |
| `DroneMode` | 0 to 0xF | 3 | 1 (1, 9, 0xE in the `api`'s tests) |
| `ShoesMode`, `FirstPersonMode`, `DuoState`, `PartyMode` | T22 to T25 | their owners (6, 6, 1, 1) | 2 (the shoes' 3 to 5 in `movement_class` and the handover), 1, 3 |
| `AttackKind` | 0 to 0x19 | 6 | 2 (`can_talk` tests 0x13), 1, 4a |
| `MovementClass`, `MediumClass`, `AnchorId` | T16, T17 | 2 | 1, 3, 5, 4a, 4b |
| the player's marker: halfword +0x1A, bits 15 to 5 | the slot of the player | 4b's `Marker::player()` (4b §5.5); group 4 states the store | 1 (`interrupt_58_at`), 4b |
| the player's marker: the kind of what it touched (`PlayerMarker::word_04`), the hit's words | – | 4 | 3, 6 |
| `SurfaceFlags` of the floor under the player (`PlayerCollision::floor_flags`, `floor_has`) | 0x1F00 (the material), 0x10, 0x40, 0x2000, 0x8000, 0x22000 | 4b's owners (4b §5.5) for the bits of `SurfaceFlags`; group 4 uses them | 1 (0x2000, 0x8000, 0x22000 in the `api`), 2 (0x10, 0x40) |
| `ParkedMember::controlled`, `Party`'s bytes | – | 1 | 2, 3, 4b |
| the map's options (`ManagerWorld::map_has`) | 0x8, 0x20, 0x40, 0x800 | 4b group 1 (the table is 4d's); the 4c group that tests one proposes the name | 2 (0x8, 0x800), 4 (0x20), 6 (0x40) |

## 8. Names (ids N…) — fixed

One word per concept across the six groups; 4a's and 4b's §8 hold.

| Id | Concept | Word | Not |
|---|---|---|---|
| N1 | one occupant of the roster: a `PlayerState` and its 86 blocks | **player** (`Player<W>`); the one the main controller steers is the **main player** (4a's N26) | character, avatar, banjo |
| N2 | a place of the roster (`D_80135490`, eight) | **slot** (`PlayerSlot`); the whole is the **roster** | index, id, player index, character index |
| N3 | what a player is at the moment (`TransformationId`): the pair, Banjo or Kazooie alone, Mumbo, or a transformed form | **transformation** | form, character, kind, state class |
| N4 | Banjo and Kazooie, Mumbo and the others as the set the game switches between (`core2/1ED2190.c`) | **party**; its switching is a **swap** | team, roster |
| N5 | a member of the party that is not played now and waits at a place | **parked member** (`ParkedMember`); to **park** / **unpark** | stored character, record |
| N6 | Banjo and Kazooie as two players (`ba/duo`) | the **pair**; they are **split up** or **together**; **rejoin** | duo (outside the module's name), partner (for the mode) |
| N7 | a part of a player with its own struct | **block** (the field); the code around it is a **component** only in "optional component" | subsystem, sub-block, module |
| N8 | a value of the state machine (`BanjoStateId`) | **state** (`PlayerStateId`); the states one overlay implements are a **family**; the column that groups families is the **class** (`StateClass`) | move, mode, behaviour |
| N9 | one of a state's four functions | **hook**: exit, enter, update, interrupt (`StateScript`) | script, callback, handler |
| N10 | a property of a state the core asks for | **trait** of the state (`StateTraits`; in prose "the state's trait 0x8") | flag (kept for N16), property |
| N11 | a request from outside that the running state answers | **interrupt** (`InterruptId`); its **arguments** (`InterruptArgs`); the answer is the **reply** | event, message (4a's word for the actors' messages), payload |
| N12 | a request that takes the control from the player (`core2/1E76500.c`) | **control lock** (`ControlLock`); the stack holds **requests** | lock request stack, freeze |
| N13 | the bits that switch parts of the update and the draw off | **control mask** | capability mask |
| N14 | a named point of a player others ask for | **anchor** (`AnchorId`); a numbered point of the model is a **model point** | player point, bone point |
| N15 | a sphere of a player that the marker's hits are tested with | **hit sphere** (4a's word) | collision sphere |
| N16 | a byte of the flag block | **flag** (`PlayerFlagId`) | bit, state |
| N17 | the countdowns of `bastatetimer` / the timers of `ba/timer` | **state timer** / **step timer** | clock, timer (alone; that is 4b's N27) |
| N18 | the game drives the player (`ba/drone`, `bs/drone`) | **drone**; what it is asked to do is a **mode** (`DroneMode`), set by a **request** | scripted state, puppet |
| N19 | what a player gives to the player of the next map | **handover** (`PlayerHandover`) | globals, persistent state, carry-over |
| N20 | the list of calls per phase of a player's life | **lifecycle**; a call is a **step**; the phases are **init**, **free**, **update**, **draw** (stage F's words) | orchestrator, setup, tick |
| N21 | hold a thing in the hands (`ba/hold`) | **carry** (`Carry`), the **carried** thing, the **held item** in the `api`'s names 4a fixed | grab, hold (as a noun) |
| N22 | the tables per transformation (`ba/data`) | **form data** (`FormData`; the module keeps the mapping's name), a row is a **profile** | badata, form (alone) |
| N23 | a move the pair learns | **ability** (`AbilityId`); "learned" | move (for the unlock), skill |
| N24 | the health of a transformation | **health** (4a's N24); its highest value **max** | energy, honeycombs (for the number) |
| N25 | the frame's work of a block or of the player | **update**; drawing is **draw** | tick, step (N20), process |
| N26 | the four levels of §5.1 | **block method**, **player method**, **roster function**, **world function** | helper, accessor (for the level) |
| N27 | what a player of `ba/attach` is tied to | **attach** (the block), an actor that **drives** the player | link (4a's N22, N23) |
| N28 | the player's buttons, stick and what `bainput` makes of them | **button**, **stick**, **intent** (`PlayerIntentId`) | key, joystick, action |
| N29 | the integrator of `baphysics` | **physics mode** (`PlayerPhysicsMode`); the movement overlays are its **modes** (`movement::modes`) | type, movement mode (that is `MovementClass`, N30) |
| N30 | the answer of `func_800F3ED0` / `func_800F40EC` | **movement class** / **medium class** | movement mode, air state |

Abbreviations of the original are written out (R-5.3): `ba` and `bs`
prefixes disappear, `bakey` → buttons, `bastick` → stick, `baflag` →
flags, `fpctrl` → first person, `packctrl` → backpack pose, `statemem` →
state memory, `eggass` / `egghead` keep the mapping's names of 4d.

## 9. For the specification and the adapter

- **A unit's state** is the roster with one or two players (`Players<W>`,
  built from `D_80135490` and the case's `PlayerState` objects). The
  adapter maps a block from the pointer the player's header holds at the
  block's offset (§3.2); a block the unit does not touch stays zero. The
  ground tracker is an object behind the collision block's first word.
- **A function that takes the player** gets the object of the slot the
  case chose; **a by-slot wrapper** gets the slot, and its roster holds
  the same object (R-facade: one Rust item, two entries of the
  specification).
- **Levels 1 to 3 run for real** under `allow`; the specification lists
  the blocks they read. **A level-4 callee of another module is one stub**
  at the original's address; a method that stands for several originals
  (the enum-argument methods of §5.2.1, a callee with its wrapper) logs
  the stub of the original that the unit's C calls.
- **`LifecycleWorld::run_step`**: one stub per step, at the step's
  original; the driver's test is the call log (specials: each bit of the
  control mask, each optional component's switch, the two map options and
  the game flag the update tests, on and off).
- **The state table** is state of the case: rows of id, class and traits,
  and for the getter a callback field (I19) whose stub hands out the hook
  as a further callback, or NULL (`nullable`). `set_state` and
  `send_interrupt` are compared by their call log (getter, hook) and the
  state block.
- **Hooks in blocks** (§3.5) are callback fields; the adapter compares the
  hook's address and its argument.
- **O1 fields with raw values:** `Player::active`, `Player::held`, the
  flag block's bytes, the optional components' switches,
  `ParkedMember::controlled`, the stick's "frozen" byte, the sounds'
  "positional" byte: the specification gives each values beyond 0 and 1.
- **O2 newtypes:** values outside the named constants for every id that
  indexes nothing (`InterruptId`, `PlayerStateId` beyond the table only
  where the original tests the range; see Q-4c-9 for the slot).
- **Stop points known from the shared functions:** the float conversions
  of `func_800F5A58` (the position as whole units), `faces_away_from`
  (the yaw as a 16-bit angle), `HealthTable::refill_on_change` (none),
  the size factor (none). The owners name the stopping inputs (O9).
- **Random numbers:** `death_state` draws one; the pushes out of a
  cylinder or sphere draw up to three when the player stands in the
  centre. The seed is state.
- **Not expressible today, to report if a group confirms it:** a hook
  generic over the world that a method takes as a parameter
  (`defer_call`, `Drone::set_on_arrival`) is a callback **input**; the
  harness has callback fields and stubs, the groups check that an input
  can hold one.

## 10. Considered and rejected

- **`actors::player` as one module with direct calls inside** (D-27 as
  written, 4a's form for the framework): a state's oracle test would run
  `set_state` and the hooks of other states, the input, the sounds; the
  layers of 4c's porting would order the units. R-player; Q-4c-1.
- **Every cross-module call a service method, also the accessors:** about
  450 one-line stubs (`func_8009C128`, the position, is called by 93
  functions of all six groups and 4b); a stubbed getter tests nothing. Levels 1 to 3
  are state.
- **`&mut Player` beside the world**, or the player taken out of the
  roster for the call: a state's hook reaches the roster, other players
  and its own player through the world (the pair, the `api`); a taken-out
  player is missing there. The slot is passed (4a's rule for actors).
- **`trait PlayerState { enter, update, exit, interrupt }` with a struct
  per state** (ARCHITECTURE §4.2, the mapping's notes): the original's
  table hands out four functions per row, NULL for a missing one, and
  `bs_setState` tests each (behaviour); the states keep their data in the
  player's scratch words, which a change of state leaves in place (O3).
  `StateHook<W>` values behind `StateTableWorld`, as stage F's kinds.
- **An `Interrupt` enum with payload** (ARCHITECTURE §4.2): the arguments
  are one storage that senders fill field by field and the queue copies
  in part (O3, O10); the reply is read from the block after the hook.
- **`Option<…>` fields for the blocks of overlays** (ARCHITECTURE §4.1):
  the original allocates every block for every player and the lifecycle
  initialises all of them; "absent" would be a second state the oracle
  cannot see. Only `deathmatch`, the two memories and the ground tracker
  are optional, as in the original.
- **One struct per module instead of per block**
  (`Player::movement.yaw`): the adapter maps blocks by the pointer table;
  the catalogue names the blocks; a module's blocks are not adjacent in
  the original's order (R-order).
- **A trait method per lifecycle call** (about 170, spread over ten
  traits): the driver's adapter would implement them all and each would
  be called from one place. `LifecycleStep`; Q-4c-4.
- **Each by-slot wrapper its own function:** 125 bodies of one line that
  the callers in Rust would never need. R-facade; Q-4c-2.
- **A `bool` for a player flag, `Player::active`, a component's switch:**
  the setters store their argument and `baflag_isTrue` hands the byte out
  (O1).
- **Enums for `PlayerStateId`, `InterruptId`, `TransformationId`,
  `PlayerPhysicsMode`, `DroneMode`:** the values pass through tables and
  switches with other paths (O2). `StateScript` and `OptionalComponent`
  are enums: closed, literals only.
- **`PlayerWorld` for the whole player** (4a's and 4b's trait): 234
  methods now and more with 4d and wave 5; Q-4b-4's rule splits it by the
  callee's module.
- **The state's hooks in a registry of `bt_game`** (as the kinds): the
  states are in `bt-game-core` and a closed set; a `match` in
  `player::states` is enough (R-hook). The up-call stays, for the oracle.
- **Generational or pointer references to a player** (the mapping's
  "`world.players.active()` returning `&mut Player`"): the slot is the
  reference; a removed player's slot can be reused, as in the original.

## 11. Open questions (ids Q-4c-…)

- **Q-4c-1. How the player's eleven modules reach each other (R-player,
  §5.1).** Blocks: the bounds and the oracle design of every unit of 4c
  and of 4d's states. Options: (a) as planned: levels 1 to 3 (a block, a
  player, the roster) are state and called directly by the player's own
  code; a level-4 function of another module is a method of that
  module's service trait; code outside the player uses the traits only;
  (b) the player as one module: direct calls everywhere inside, the
  callers inherit the bounds, `PlayerWorld` only for the outside; (c)
  R-reach to the letter: every call between the modules a trait method.
  Recommended: (a): it is 4b's decision (Q-4b-1) with 4b's own exception
  for state, a state's test observes its decision as the stub
  `set_state`, and the accessors stay plain methods. Assumed: (a). If (b)
  is chosen the trait methods of §5.2.1 become the functions they name,
  mechanically.
- **Q-4c-2. The `api`'s wrappers (R-facade, §5.1).** Options: (a) a
  by-slot wrapper is merged with its callee (one item, both aliases; 125
  functions get no body), a main-player wrapper stays a function of
  `player::api`; (b) every wrapper is a function of its own (PORTING_GUIDE
  §6.8 read strictly). Recommended: (a): in Rust the callee takes the
  slot already, so the wrapper is the callee; the specification still has
  an entry for each original. Assumed: (a).
- **Q-4c-3. The split of `PlayerWorld` changes 4a's and 4b's bounds**
  (§5.2.3 rows 1 to 6, 16). Options: (a) as planned, the methods move to
  the trait of the callee's module (`PartyWorld`, `StateMachineWorld`,
  `MovementWorld`, `AbilitiesWorld`, …); (b) `PlayerWorld` keeps
  everything the outside calls, and the module traits are only for calls
  inside the player (one function then has two methods). Recommended:
  (a), with Q-4b-4's rule; the change in 4a's and 4b's plans is a rename
  of bounds. Assumed: (a).
- **Q-4c-4. The lifecycle's lists as steps (R-lifecycle, §3.4).** Options:
  (a) one method `LifecycleWorld::run_step(player, LifecycleStep)`, the
  step list declared by group 2, the forwarding `match` in
  `player::lifecycle`; (b) a method per call in the owner's trait; (c)
  direct calls, the driver's test runs every block. Recommended: (a): the
  driver is a list, its test is the call log, and 155 functions need no
  trait. Assumed: (a).
- **Q-4c-5. `Player<W>` is generic over the world** because five blocks
  hold a function of the game (§3.5). Options: (a) generic, the hooks as
  `fn` values in stage F's form; (b) an enum per hook of the functions
  that are stored (closed only once 4d and wave 5 are ported; the drone's
  arrival hook comes from actors); (c) the hooks in a side table of the
  concrete `World`. Recommended: (a). Assumed: (a). Cost: `Player<W>`
  derives nothing that would bound `W`; group 2 writes `Default` and
  `Clone` by hand or with a derive that does not.
- **Q-4c-6. The state family's memory (+0x188), the drone's (+0x18C) and
  the scratch words (+0x15C).** The first two are heap blocks a family
  allocates and frees (`ba/statemem`, `ba/dronemem`); the scratch is seven
  words every state uses its own way. Options for the memories: (a) an
  enum `StateMemory` with a variant per family that allocates one,
  declared in `player::states` (4d: the set is closed and in the crate);
  (b) `Box<dyn Any>`; (c) raw bytes with views. For the scratch: raw
  words and floats with per-family views (O3), as planned. Recommended:
  (a), decided in 4d's interface plan, which has the families; it is the
  player's counterpart of Q-4a-3. Assumed: the field's type is 4d's.
- **Q-4c-7. Names that rest on a caller or an offset.** Each is fixed as a
  name so that the groups agree, and marked in its row; the owner (for a
  block's bytes) or the calling sub-wave (for a query) names it by
  meaning in its plan. No option to choose; listed so that the author
  knows which names are placeholders: the byte and float methods of
  §5.4.1 (`Buttons::byte_09`, `Stick::byte_65`, `Duo::byte_1` / `byte_2`,
  `CommonState::set_bytes_54` / `set_byte_3e` / `set_float_24`,
  `PlayerHandover::float_70` / `word_80` / `word_7c` / `byte_76`,
  `HealthTable::first_byte` / `word`, `Position::vector_18`,
  `Physics::float_40`, `PlayerMarker::word_04` / `word_18`,
  `PlayerCollision::word_74` / `tracker_value_e8` / `tracker_value_c8`,
  `GroundTracker::float_78`, `PlayerModel::byte_1a` / `switch_c4` /
  `float_c8` / `float_1c` / `offset_44` / `byte_18`,
  `Appearance::set_byte_17` / `set_byte_0f`, `FirstPerson::set_byte_11` /
  `set_vector_04`, `Drone::set_byte_04` / `set_byte_05` /
  `set_point_24`, `Party::byte`), the trait methods `model_byte_18`,
  `model_step_93504`, `state_lacks_trait_200000`, `interrupt_58_at`,
  `interrupt_48`, `party_byte_f9`, `set_party_byte_fd`,
  `collision_point`, `hand_over_to`; the variants of `MoveCheck`,
  `SplitOff` and `PartyByte`; and, from callers only: `MediumClass`'s two
  values, `Player::held`, `may_be_squashed`, `first_person_requested`,
  `on_hazard_floor`, `follower_transformation`, `is_noticeable` (4a's
  word), `can_be_interrupted`. Named since (2026-11-18): `PlayerModel`'s
  and `Appearance`'s bytes and `model_byte_18`, `model_step_93504`
  (P2-72), `FirstPerson`'s (P2-76), `tracker_value_e8` / `_c8` (P2-66),
  `float_70` (`torpedo_time`), `first_person_requested` (`slip_requested`,
  P1-07); the rows carry the new names.
- **Q-4c-8. The state table in two parts (§6.1).** Options: (a) class and
  traits as a ROM table in `Players::state_table`, the getters as
  `StateTableWorld::state_hook`, answered by a `match` in
  `player::states` (4d); (b) one table of `StateInfo<W>` values (class,
  traits, four hooks) built in code, as the kinds' `ActorInfo<W>`: the
  class and traits then are constants in the code. Recommended: (a): the
  two columns are data (R-1.10, the modding rule R-8.4 keeps them
  loadable), the getters are code. Assumed: (a). The 4d interface planner
  may raise a question against it with the families in hand.
- **Q-4c-9. The domain of a slot (O5).** The original indexes the roster
  with any `int` and reads through the pointer it finds; only five
  functions test the range or the pointer. `PlayerSlot` keeps the `int`,
  and `Players::get`, `player` and `PlayerSlot::index` panic outside 0 to
  7 and on an empty slot (except in the five). Options: (a) the
  specifications' domain is narrowed to slots in use (and -1 or an empty
  slot where the original tests); (b) the original's read beside the
  array is reproduced. Recommended: (a); narrowing a specification is
  the author's decision. Assumed: (a).
  **Answered (2026-11-18, P1-21):** (a) with §E's exception: where `NONE` arrives unchecked from `main_player()` nothing panics; the specification includes the slot -1 and the port reads the word before the roster as the oracle does (`Players::get(NONE)` is `None`; 4c-1's C8).
- **Q-4c-10. `player::api` after R-facade.** With the by-slot wrappers
  merged, `api` holds the 81 main-player wrappers and about forty
  composite queries of `1ECE0B0`. The mapping's note says the module
  "disappears". Options: (a) keep `player::api` as the home of
  `PlayerWorld` and of what is left; (b) move the composites to the
  modules they ask (most are the state machine's and the lifecycle's) and
  the main-player wrappers to methods on `Players`, and let `PlayerWorld`
  live in `actors/player.rs`. Recommended: (a) for 4c (the mapping's
  targets stay); (b) is a later cleanup. Assumed: (a).

## 12. Checks

- [x] Stage F's record, the planner brief, the 4a and 4b interface plans
      (with §13 to §15 and §13), `FABLE_PLANNING.md`, the 4a groups'
      `PlayerWorld` demand (`g3/damage_targets.md` §0 to §0.2 and the
      scratch trait behind it, the rows of `g1/animation.md` §5.1 and
      `g2/spawn_respawn.md` §5.4) and 4b §3.3, §5.2.2 were read.
- [ ] The C of every type and function of the input list's sections A and
      B was read: **all 654 were looked at, the short ones (the large
      majority: accessors and wrappers) in full**. Read by their heads
      only: in groups 1 to 3 the functions longer than about 900
      characters (about 25, among them `func_800D5034`,
      `_basetup_entrypoint_2`, `_baduo_entrypoint_13`, `_15`); in group 4
      those longer than 470 characters (about 15: `func_80095C94`,
      `func_8008E6F0`, `func_8009B590`, `baphysics_set_type`,
      `func_800C65E0`, `func_800976DC`, `func_8009D088`, …); in group 5
      those longer than 330 and in group 6 those longer than 250
      characters (about 60: the model's, the sounds', the eggs', the
      shoes' and the first person's functions). Their rows give what the
      head and the decompilation's comment show; the owner's plan
      completes the contract. Read in full as
      TUs: `core2/1ECD170.c`, `1E72180.c`, `1ECE0B0.c`, `1E77A20.c`,
      `1E76360.c` (the code; the table by script), `1E72EA0.c`,
      `1E76500.c`, `1E6B700.c`, `bastatetimer.c`, `1E78BF0.c` (four
      functions cut), `ba/statemem`, `ba/dronemem`, `ba/timer`,
      `ba/drone`, `bs/turn` (as the example of a state), the first half of
      `ba/data`, `overlays/ba/playerstate.h`. **Not read:** the other
      functions of the 4c TUs (about 1,400 of 2,095), every state of 4d
      but `bs/turn`, the callers in 4a, 4b, 4d and wave 5 (their demand
      is taken from the input list and the earlier plans).
- [x] The functions that declare, allocate or hand out a shared struct
      were read: the player's allocation and table of sizes, the roster's
      spawn, remove, update and draw, the lifecycle's four lists, the
      state table's accessors, the interrupt's block. **Not read:** the
      init functions of most blocks (their owners), the party's swap
      (`core2/1ED2190.c` beyond its shared functions), the health table's
      set-up beyond `func_800D517C`, the ground tracker's constructor.
- [x] Every function a second 4c group, 4a or 4b calls is named in a
      declaration, covered by R-lifecycle or R-facade, or listed in
      §5.4.3 (the generator `gen.py` checks the input list against the
      declarations: 446 + 155 + 16 + 37 = 654).
- [x] No type or constant duplicates one that exists: grepped the crates
      for `Button`, `ControllerButton`, `FloorTint`, `PlayerLightQuery`,
      `AnimationController`, `Rumble`, `InputState`, `FrameTime`, `Rng`,
      `DisplayList`, `PlayerSlot`, `Transformation`, `EggKind`, and
      `mapping/types.toml` for the names beginning with `Player`, `Ba`,
      `Bs`, `Yaw`, `Party`, `Drone`, `Egg`, `Shoe` and for `Interrupt`,
      `TransformationId`, `TransformationMask` (§4.1's last paragraph).
      Not checked: whether `bt_input::mapping::ControllerButton` is the id
      space of `bakey` (group 2); whether `bt_audio`'s source ids type the
      sounds' block (group 5).
- [x] One representation per concept: §8; "character", "form" and
      "transformation" are one word (N3); the two timer sets (N17), the
      two "modes" of the movement (N29, N30) and "hit sphere" (N15) are
      settled.
- [x] Every pointer into a table cites O14 or is a slot (`PlayerSlot`, the
      state table's rows by `PlayerStateId`, `CameraRef`, `MarkerId`); the
      hooks cite R-hook.
- [x] Sentinels and flags cite O1, O2 or O4 (§4.1); where the writers were
      not read, the row says that the owner checks.
- [x] No function body, no formula, no quoted C, no value of initialised
      data. (The ids, masks, offsets and counts named are of the code and
      the header's enums; the state table's and `ba/data`'s contents are
      not in the plan.)
- [x] Decisions have ids or rule names and are marked fixed; rejected
      forms are in §10; open questions have options and a recommendation.
- [x] The declarations of §3, §4, §5.2.1 and §5.4.1 and the pattern of
      §5.3 compile in `workers/p4c/scratch` (`cargo check` clean against
      the snapshot `af49620`); the tables of §5.2.1, §5.4.1 and §5.4.2
      are generated from those files. Stand-ins there for what 4a, 4b and
      4d plan (`stand_ins.rs`): `CameraRef`, `RegionTracker`,
      `PlayerCamera`, `WorldBoundsCheck`, `SurfaceFlags`, `TriangleHit`,
      `MapId`, `GameFlag`, the transformations' blocks and the two
      memories; `CollisionWorld` and `CameraWorld` in `pattern.rs` are
      one-method stand-ins. Not compiled: the methods of §5.2.2 that
      this plan adds to 4b's traits.
- [ ] Not checked: the offsets and bit numbers against the assembly (they
      are from the decompilation's views and the mapping); the 19 [D]
      rows; the levels of §5.4.1 beyond the bodies read (a method whose
      callee turns out to need the world is a question, §5.1); the
      readers of §7 beyond the bodies read; the 4a group plans' contract
      tables for their `PlayerWorld` calls beyond the trait sections;
      4b's player callees beyond the 111 the input list names, and the
      R-outside methods for them, which are derived, not written out
      (4b's group plans do not exist yet).

## The author's answers (2026-11-15)

(Appended by the coordinator after assembly; `assemble.py` must keep this
section if the plan is regenerated.) Q-4c-1 to Q-4c-10 accepted as
recommended; Q-4c-7 noted:

- **Q-4c-1:** R-player as written: block, player and roster functions are
  called directly by the player's own code (4c, `player::states`,
  transformations); world functions of another module through its service
  trait; code outside the player through the traits only.
- **Q-4c-2:** the by-slot wrappers of `1ECE0B0` merge with their callees.
- **Q-4c-3:** `PlayerWorld` is split by the callee's module (follows from
  Q-4b-1); 4a's and 4b's bounds change as §5.2.3 lists.
- **Q-4c-4:** R-lifecycle: the lifecycle's lists run through
  `LifecycleWorld::run_step(player, LifecycleStep)`.
- **Q-4c-5:** `Player<W>` and `Players<W>` are generic over the world.
- **Q-4c-6:** the state family's and the drone's memory: an enum declared
  by 4d; the scratch words stay raw with typed views.
- **Q-4c-8:** the state table in two parts: ROM columns in
  `Players::state_table`, the hooks behind `StateTableWorld::state_hook`.
- **Q-4c-9:** the specifications' slot domain is narrowed to slots in use
  (O5), **except** where `PlayerSlot::NONE` can arrive unchecked (4a group
  3: `main_player()` hands out -1 before a player is controlled and most
  callers pass it on): there the original's behaviour is kept, no panic.
- **Q-4c-10:** `player::api` stays a module for what remains after the
  merge.

## 13. The port order (2026-11-19) — fixed

Added by the planning session as 4b's §14 was, after the porting session
found that the plans fix what is built but not in which order it can be
built and tested. Its two questions, Q-4c-11 and Q-4c-12, the author
answered on 2026-11-19 as recommended (at its end); the rest follows from
this plan's rules.

**Why.** A unit is done when its oracle test is green, and the oracle runs
every direct call of the unit for real. Under R-player (§5.1, Q-4c-1) a
4c function calls directly the block methods, player methods and roster
functions (levels 1 to 3), the pure functions, and every function of its
own module (`actors::player::<module>`); a world function of another
module goes through that module's service trait, which the oracle stubs
(§9). So only the direct calls between two plans set an order.
- 4c owns 1,959 functions in 46 plans (the 100 by-slot wrappers that
  R-facade merges with their callee are not counted apart; one function
  of `bt_core::math` that a callee table names is left out). Of the calls
  between two plans, 1,529 are direct: 543 inside one module, 112
  between `movement` and `collision` (their group calls them directly,
  4c-4 `movement_pose.md` §0.2), 849 to block and player methods, 23 to
  roster functions, 2 uses as a value. 605 are stubs: 297 world functions
  of another module, 147 calls of the lifecycle's four lists (R-lifecycle:
  `run_step`, §3.4), 161 calls of `api_main_player`, whose plan stubs
  every callee (4c-1 `api_main_player.md` §9). One callee has no item.
- At the level of units the order has no start: 31 of the 46 plans call
  each other in one cycle.
- At the level of functions there is no cycle. The functions another plan
  calls (464), with all their direct callees in 4c, make up a **core of
  558 functions** (42,888 bytes by the symbol sizes of the compiled
  original) in all six groups. Its levels run from 0 to 8 (346, 101, 43,
  29, 24, 11, 1, 2 and 1 functions).
- Once the core is on main, each plan's rest calls only its own functions,
  the core, 4a, 4b and stage F, and the service traits: no rest calls
  another rest. The 46 rests hold 1,401 functions (156,320 bytes).
- Counted as 4a's §17 counts (every mention, across modules too), 40 of
  the 46 plans would form one cycle and the core would be 1,180 functions
  on 16 levels. Under R-player those calls are stubs, so that count does
  not bind.

**The size of the core, and the cuts compared.** The core is as deep as
4b's (levels 0 to 8) and has more functions than 4a's and 4b's together,
but small ones: K0 346 functions in 14,900 bytes (4a 86 in 5,612, 4b 93 in
8,356), K1 212 in 27,988 bytes (4a 95 in 17,876, 4b 94 in 24,644). Cut
into the steps below, no step is larger than a step 4a or 4b already has,
so the core stands as found. Three further cuts were compared:
- **A core per group** (each group's core functions in a step of their
  own, in the order of the groups): no such order exists. The groups'
  core functions call each other both ways between groups 1 and 3, 2 and
  3, 2 and 5, 2 and 6, and 3 and 4.
- **K1b in two parallel steps** by groups (groups 1, 2, 3 and 6: about
  13,000 bytes; groups 4 and 5: about 3,900 bytes): above level 1 no core
  function of one part calls one of the other, so the split is possible.
  It takes a second porter in the layer of K1b, and the order then needs
  ten layers in place of nine (below). Kept as the fallback if the porting
  session wants smaller steps.
- **Functions pulled forward:** every K1b function is needed by some
  rest, so no rest can skip K1b by pulling a few functions forward, with
  one exception that saves a layer: `g3/control` waits for K1b only for
  its own `func_8009CCA4` (level 2, 88 bytes). Ported in K1a (after its
  level-1 callee, in the same step), it lets `control`'s rest start in L4.

**The steps.**
1. **K0, the foundation, in two steps:**
   - **K0-D, the declarations (one porter, first):** what the core and more
     than one unit need, as the sections above fix it:
     - §3.2 and §3.3: `Player<W>` with its 86 blocks as typed fields in
       the original's order, `Players<W>` and the state trait
       `PlayersState`; a block whose owner's step has not run yet is the
       declared struct;
     - §3.4 and §3.5: `LifecycleStep` with `LifecycleWorld::run_step`, and
       the hook fields of the blocks;
     - §4: T1 to T36, T40 and T41 as §4.2 has them compiled, and §4.3's
       placeholders;
     - §5.2: the thirteen service traits, each in its module's root file,
       with the 234 methods of §5.2.1 and those the group plans add by
       R-up; the split of 4a's and 4b's `PlayerWorld` (§5.2.3, 18 rows)
       with the forwarding stand-ins of every method;
     - §6 and §7: the state table's types with `StateTableWorld` and
       `PlayerStatesWorld`, and the views of the shared flag words;
     - every other addition the plans make to a module's root file: the
       submodule lines for the plans' files;
     - for 4d (Q-4d-5, accepted: (a) with (c)): 4d's ten blocks and the
       two memories (`StateMemory`, `DroneMemory`) as 4d §4 has them,
       since `Player<W>` holds them.

     A unit's own declarations stay with its step. The declarations of
     this plan alone are about 1,900 lines (`workers/p4c/scratch/src`).
   - **K0's functions (three leaf porters, in parallel, after K0-D is on
     main):** the 346 core functions of level 0, which call no other core
     function. **K0-a** ports the 149 of groups 1 to 3 (4,956 bytes),
     **K0-b** the 110 of group 4 (3,860 bytes), **K0-c** the 87 of groups
     5 and 6 (6,084 bytes). None calls another, and no plan has functions
     in two of them.
2. **K1, the upper core, in two steps (one porter each):**
   - **K1a (after K0 is on main):** the 101 functions of level 1, which
     call only K0, and `func_8009CCA4` of `g3/control` (level 2), ported
     last in the step since it calls functions of level 1: 102 functions,
     11,196 bytes.
   - **K1b (after K1a is on main):** the other 110 functions of levels 2
     to 8 (16,792 bytes, about 4a's K1), in level order: a function comes
     after all its callees in the core, and the number in brackets is its
     level.
3. **The rests (one plan to one porter, hand-off §6):** each plan's
   remaining functions. A rest can start once (a) every core function it
   calls is on main and (b) the core steps that port functions of its own
   plan are on main (they write the plan's file):
   - one rest needs only K0-D: `g5/animation`;
   - four need K0: `g1/api_main_player`, `g2/handover`, `g5/pose`,
     `g6/taxi_pack`;
   - eight need K1a: `g3/control` (with the function pulled forward),
     `g3/machine`, `g3/timers`, `g4/movement_ground`, `g4/movement_pose`,
     `g5/effect_actors`, `g5/face`, `g5/invisibility`;
   - the other 33 need K1b.

   The proposed layers (at most 7 porters each, the core steps included;
   the sizes are those of the layer's rests):

   | Layer | Porters | Rests' size |
   |---|---|---|
   | L1 | K0-D | – |
   | L2 | K0-a, K0-b, K0-c; the rest of `g5/animation` | 1 function, 8 bytes |
   | L3 | K1a; the rests of `g6/taxi_pack`, `g5/pose`, `g2/handover`, `g1/api_main_player` | 158 functions, 11,984 bytes |
   | L4 | K1b; the rests of `g5/invisibility`, `g4/movement_ground`, `g5/effect_actors`, `g3/timers`, `g3/control`, `g3/machine` | 106 functions, 11,412 bytes |
   | L5 | the rests of `g6/egg_kinds`, `g5/model_draw`, `g2/lifecycle`, `g4/movement_physics`, `g5/breath_and_dust`, `g4/collision_contact`, `g1/duo` | 215 functions, 37,092 bytes |
   | L6 | the rests of `g6/first_person`, `g5/model`, `g2/spawn`, `g4/movement_flight`, `g2/input`, `g5/sounds`, `g4/collision` | 344 functions, 35,288 bytes |
   | L7 | the rests of `g6/shoes`, `g1/party_roster`, `g2/air`, `g2/common`, `g5/face`, `g3/answers`, `g3/interrupt` | 210 functions, 25,944 bytes |
   | L8 | the rests of `g6/abilities`, `g1/api_by_slot`, `g4/movement_pose`, `g4/collision_knockback`, `g2/conditions`, `g2/vitals`, `g5/footsteps` | 252 functions, 25,464 bytes |
   | L9 | the rests of `g3/helpers`, `g2/queries`, `g3/form_data`, `g1/party_members`, `g3/drone`, `g6/eggs`, `g5/backpack` | 115 functions, 9,128 bytes |

   Nine layers. 52 porters at 7 a layer need at least eight, and the core
   steps leave free places in L1 to L3 that no rest can use yet. The
   porting session builds each layer from this table and shows it to the
   author with the go request (hand-off §6); it may move a rest to a later
   layer, never to an earlier one than (a) and (b) allow.

**Rules for the steps.**
- **Shared files:** `actors/player.rs` (`Player<W>`, `Players<W>`) and
  each module's root file (its state, its service trait) are written by
  K0-D, with everything the plans add to them, so the steps that follow
  add only their plans' own files. Two rests of one of the eleven modules
  still go into different layers, since both add to their module's
  forwarding (next point). The state machine's eight rests cannot be kept
  apart without two more layers (eleven in all); they share L4, L7 and L9,
  at most three a layer, and their forwarding lines are merged one rest
  after another, as 4b's camera rests are (Q-4c-11).
- **The forwarding:** the concrete `World` forwards a service method to
  its function from the step that ports that function on (§5.1); until
  then the method's forwarding is the stand-in that K0-D gives it. A
  unit's oracle test does not use the concrete `World` (its adapter stubs
  every service method), so the stand-ins do not change the order.
- **Reading:** a core porter reads the whole of each plan it ports from
  (the contract, types, idioms and adapter sections hold what the rows
  need) but ports only the listed functions. A rest porter ports its
  plan's remaining rows. Its plan's core functions are already on main
  and are not rewritten; a fault found in one goes into the report.
- **Finding a function:** the core functions are found in the plans by
  name, in the contract and function tables, also in the short forms 4b
  §14 lists (an address tail, a range, an entry point's number, the
  title's file list). A by-slot wrapper of `core2/1ECE0B0.c` that
  R-facade merges with its callee is not in the tables: it is one Rust
  item with its callee and goes with the callee's step (two entries of
  the specification, §9). The main player's wrappers of
  `core2/1E691A0.c` are `api_main_player`'s rest.
- **Adapters and specifications:** each step adds its functions to the
  plan's own adapter and specification file (the plan's §9, with this
  plan's §9), and the rest porter extends the same files. A core
  function's specification lists its direct callees in 4c (levels 1 to 3,
  its own module, `movement` with `collision`) under `allow`, since they
  are on main; a world function of another module stays one stub, and a
  lifecycle list's call one `run_step` stub per step.
- **The bridge (§2 of the 4a plan):** none of stage F's `PendingFramework`
  methods concerns 4c. They are 4a's, and `update_bounce` goes to 4b's
  `PhysicsWorld` and 4d L9's `bounce`.
- **Code items** (`APPLY_A.md` §5.2), those whose first unit is in 4c,
  each with the step that ports its first user:
  - P2-12, Q-4c4-18 (`HandlersRef::PLAYER`, registered by group 4 through
    4a's `HandlerWorld`): the rest of `g4/collision_contact` (L5; C1,
    `func_8008E618` installs `func_8008ED70`);
  - P4-03, Q-4c4-5 (`bt_core`'s name for the frame parity): the rest of
    `g4/movement_ground` (L4; C7, `func_800C6420`); the rests of
    `g6/egg_kinds` (L5) and `g6/shoes` (L7) call it too;
  - P4-08, Q-4c6-20 (`MarkerPacked::set_touches_triggers`): K1b
    (`suegg_entrypoint_5`, `g6/eggs` C7, level 4);
  - P2-14 (`SessionWorld::game_timer`) has its first unit in 4b-3
    (`views`); group 5 names it (Q-4c5-8), and no 4c step waits for it.
- **Not in this order:** `func_800A5DB0`, `func_800A6250`, `func_800A69F0`
  and `func_800A6B24` (`bt_render`'s deferred shadow) lie in 4c's files
  but belong to no 4c plan (the mapping gives them to `bt_render`). The
  author's decision (2026-11-19): a `bt_render::effects` follow-up after
  4c's rests, planned apart; no 4c step waits for it.
- **Measures:** K0-D, K0-a, K0-b, K0-c, K1a and K1b each get a row of
  their own in `PORTING_MEASURES.md`. Each unit's row counts only its
  rest.

**How the core was found.** The run can be repeated with
`B/workers/w1/scripts/run8.sh` (on run 7's inputs: `run7.sh`), then
`B/workers/w1/scripts/steps_4c.sh` (the figures, the cuts, the layers and
the tables). Both only read the decomp, the plans, the group crates, the
mapping and `oracle_build/us`, and print names and counts.
- **Owner:** as 4b §14 says (a contract or function table row; else the
  title's file, for a split file only the functions the mapping gives to
  the plan's module; `ownership_extra.tsv` for the rest). New in run 8: a
  function whose module is not one of 4c's (here `func_800EE7F8` of
  `bt_core::math`; `player::states` counts as 4d's) is left out, and the
  100 pure by-slot wrappers go with their callee.
- **The form of each function** (`B/workers/w1/order/levels_4c.tsv`, by
  `levels_4cd.py`): block or player method, roster function, pure
  function or world function, from the group crates' declarations (their
  `doc(alias)` lines), this plan's §5.4.1 and the methods of §5.2.1.
- **Dependency:** a mention of an owned function in a function body,
  calls and uses as a value alike, from the decomp's C and the machine
  code of `oracle_build/us` (as run 7). Under R-player a mention between
  two plans counts when the callee is a method, a roster function or a
  pure function, when both lie in one module, or between `movement` and
  `collision`; it does not count for a world function of another module,
  a lifecycle list's call, or a call of `api_main_player`. The rules read
  from the plans are in `B/workers/w1/order/rplayer_rules.tsv`
  (`make_rules_4c.py`). A use as a value counts unless a plan routes it
  through a trait; the two that count are the callbacks `party_roster`
  passes to `for_each_active` (`func_800F5184` names `func_80093528`,
  `func_800F51CC` names `func_80098BE0`). A callee whose form is not
  known is taken as direct; no call between two plans meets one.
- **Earlier count:** run 7 without R-player gives the 1,180 functions
  above.

**The author's answers (2026-11-19).**
- **Q-4c-11. Three rests of the state machine in one layer.** Options:
  (a) at most three of its eight rests a layer (L4, L7, L9 above), their
  forwarding lines merged one after another, as 4b's camera; (b) one a
  layer, as for the other modules: eleven layers. Recommended: (a).
  **Answer: (a).**
- **Q-4c-12. The cut of K1.** Options: (a) `func_8009CCA4` pulled forward
  into K1a and K1b as one step of 16,792 bytes: nine layers; (b) K1b as
  two parallel steps (groups 1, 2, 3, 6 and groups 4, 5), nothing pulled
  forward: ten layers, each core step at most 13,000 bytes. Recommended:
  (a), since no step is larger than 4a's K1. **Answer: (a).**

**Table K0-a** (149 functions, level 0; groups 1 to 3):

| Plan | Originals |
|---|---|
| `g1/api_by_slot` (1) | `func_800F5950` |
| `g1/api_main_player` (4) | `func_8008FD48`, `func_8008FE68`, `func_8008FF40`, `func_80090010` |
| `g1/duo` (6) | `baduo_entrypoint_10`, `baduo_entrypoint_11`, `baduo_entrypoint_3`, `baduo_entrypoint_4`, `baduo_entrypoint_8`, `baduo_entrypoint_9` |
| `g1/party_members` (19) | `func_800F88A0`, `func_800F89E4`, `func_800F8A50`, `func_800F8B64`, `func_800F8B70`, `func_800F8B7C`, `func_800F8B88`, `func_800F8D80`, `func_800F9098`, `func_800F90EC`, `func_800F90F8`, `func_800F9104`, `func_800F9110`, `func_800F911C`, `func_800F9184`, `func_800F9400`, `func_800F9444`, `func_800F99E8`, `func_800F99FC` |
| `g1/party_roster` (9) | `func_800F53D0`, `func_800F54E4`, `func_800F5898`, `func_800F65D0`, `func_800F6B34`, `func_800F6BE4`, `func_800F80D8`, `func_800F82C0`, `func_800F86C4` |
| `g2/common` (17) | `func_800A3274`, `func_800A32C4`, `func_800A32EC`, `func_800A3354`, `func_800A3360`, `func_800A336C`, `func_800A3378`, `func_800A3404`, `func_800A34AC`, `func_800A34CC`, `func_800A3514`, `func_800A3538`, `func_800A3544`, `func_800A380C`, `func_800A38F0`, `func_800A3904`, `func_800A391C` |
| `g2/conditions` (5) | `func_8008D0A0`, `func_8008D14C`, `func_8008D370`, `func_8008D8E4`, `func_8008D964` |
| `g2/handover` (21) | `func_8009E958`, `func_8009E964`, `func_8009E970`, `func_8009E97C`, `func_8009E988`, `func_8009E994`, `func_8009E9D8`, `func_8009E9E4`, `func_8009E9F0`, `func_8009EA08`, `func_8009EA20`, `func_8009EA4C`, `func_8009EA58`, `func_8009EA64`, `func_8009EA70`, `func_8009EA88`, `func_8009EAD0`, `func_8009EADC`, `func_8009EAE8`, `func_8009EB0C`, `func_8009EB18` |
| `g2/input` (15) | `bakey_func_80091964`, `bakey_getBitfield`, `bakey_getControllerIndex`, `bakey_held`, `bakey_pressed`, `bakey_setControllerIndex`, `bakey_setState`, `bastick_distance`, `bastick_func_8009EEF8`, `bastick_func_8009F18C`, `bastick_func_8009F1A4`, `bastick_getAngle`, `bastick_getX`, `bastick_getY`, `bastick_setZoneMax` |
| `g2/lifecycle` (7) | `baflag_clear`, `baflag_isFalse`, `baflag_isTrue`, `baflag_set`, `func_8009AD78`, `func_8009ADF0`, `func_800F44DC` |
| `g2/queries` (1) | `func_800F4244` |
| `g2/vitals` (5) | `func_8009BD38`, `func_8009BD44`, `func_800D4DD0`, `func_800D5234`, `func_800D5240` |
| `g3/control` (5) | `func_80091E80`, `func_8009CC18`, `func_8009CC68`, `func_8009CCFC`, `func_8009CD70` |
| `g3/drone` (6) | `badrone_entrypoint_1`, `badrone_entrypoint_10`, `badrone_entrypoint_11`, `badrone_entrypoint_3`, `badrone_entrypoint_33`, `badrone_entrypoint_5` |
| `g3/form_data` (1) | `badata_entrypoint_16` |
| `g3/helpers` (1) | `func_8009F3BC` |
| `g3/interrupt` (10) | `func_8009989C`, `func_80099A34`, `func_80099A40`, `func_80099A4C`, `func_80099A58`, `func_80099A64`, `func_80099A70`, `func_80099A7C`, `func_8009AD14`, `func_8009AD20` |
| `g3/machine` (8) | `bs_getCurrentState`, `func_8009CA70`, `func_8009CAAC`, `func_8009CAF8`, `func_8009CB44`, `func_8009CBDC`, `func_8009E6EC`, `func_8009E830` |
| `g3/timers` (8) | `bastatetimer_get`, `bastatetimer_getPrevious`, `bastatetimer_isActive`, `bastatetimer_isDone`, `bastatetimer_set`, `batimer_decrement`, `batimer_get`, `batimer_set` |

**Table K0-b** (110 functions, level 0; group 4):

| Plan | Originals |
|---|---|
| `g4/collision` (12) | `func_80095870`, `func_8009588C`, `func_80096394`, `func_8009640C`, `func_80096434`, `func_80096440`, `func_8009646C`, `func_800964D0`, `func_8009650C`, `func_80096518`, `func_80096524`, `func_800965D4` |
| `g4/collision_contact` (13) | `bahitspline_entrypoint_1`, `bahitspline_entrypoint_2`, `func_8008E92C`, `func_8008E938`, `func_8008E944`, `func_8008E95C`, `func_8008E9A0`, `func_8008E9AC`, `func_800967C8`, `func_8009700C`, `func_800970A4`, `func_8009788C`, `func_8009E138` |
| `g4/collision_knockback` (1) | `babounce_entrypoint_7` |
| `g4/movement_ground` (29) | `func_80098590`, `func_800985B8`, `func_80098610`, `func_8009861C`, `func_80098628`, `func_8009864C`, `func_800A0E58`, `func_800A0FCC`, `func_800A0FD8`, `func_800A0FE4`, `func_800A0FF0`, `func_800C5A10`, `func_800C5BA4`, `func_800C5BC4`, `func_800C670C`, `func_800C6744`, `func_800C674C`, `func_800C675C`, `func_800C6784`, `func_800C67C8`, `func_800C67D8`, `func_800C67E0`, `func_800C67E8`, `func_800C67F8`, `func_800C6840`, `func_800C68A0`, `func_800C68D4`, `func_800C68DC`, `func_800C68E8` |
| `g4/movement_physics` (29) | `bamovegoto_entrypoint_12`, `bamovegoto_entrypoint_6`, `bamovehover_entrypoint_0`, `bamovehover_entrypoint_1`, `bamoveledge_entrypoint_1`, `bamoveledge_entrypoint_2`, `bamovespline_entrypoint_4`, `bamovespline_entrypoint_5`, `bamovespline_entrypoint_7`, `bamovethrust_entrypoint_0`, `bamovethrust_entrypoint_1`, `baphysics_get_target_horizontal_velocity`, `baphysics_get_vertical_velocity`, `baphysics_set_gravity`, `baphysics_set_horizontal_velocity`, `baphysics_set_target_horizontal_velocity`, `baphysics_set_target_yaw`, `baphysics_set_terminal_velocity`, `baphysics_set_vertical_velocity`, `func_8009B94C`, `func_8009BA9C`, `func_8009BADC`, `func_8009BAE8`, `func_8009BAF4`, `func_8009BB18`, `func_8009BB24`, `func_8009BB5C`, `func_8009BC08`, `func_8009BD18` |
| `g4/movement_pose` (26) | `baroll_applyIdeal`, `baroll_get`, `baroll_getIdeal`, `baroll_setIdeal`, `func_8009BF5C`, `func_8009BFBC`, `func_8009BFCC`, `func_8009BFD8`, `func_8009BFE4`, `func_8009C0BC`, `func_8009C0F8`, `func_8009C128`, `func_8009C150`, `func_8009C15C`, `func_8009C188`, `func_8009C1CC`, `func_8009C1F8`, `func_8009C21C`, `func_8009D2D8`, `yaw_applyIdeal`, `yaw_get`, `yaw_getIdeal`, `yaw_set`, `yaw_setIdeal`, `yaw_setUpdateType`, `yaw_setVelocityBounded` |

**Table K0-c** (87 functions, level 0; groups 5 and 6):

| Plan | Originals |
|---|---|
| `g5/backpack` (4) | `__babackpack_free`, `babackpack_entrypoint_1`, `func_8080003C_babackpack`, `func_8080021C_babackpack` |
| `g5/face` (6) | `func_80095124`, `func_8009518C`, `func_800A0714`, `func_800A0D14`, `func_800A0D68`, `func_800A0DB8` |
| `g5/invisibility` (1) | `bainvisible_entrypoint_2` |
| `g5/model` (19) | `func_8009224C`, `func_8009272C`, `func_80092AA4`, `func_80092AD8`, `func_80092B80`, `func_80092B8C`, `func_80092BC4`, `func_80092BE8`, `func_80092D18`, `func_80092EA4`, `func_8009328C`, `func_800932BC`, `func_800932CC`, `func_8009337C`, `func_80093528`, `func_80093584`, `func_80093738`, `func_80093DF4`, `func_80800000_bapreload` |
| `g5/model_draw` (3) | `func_80092018`, `func_80093F30`, `func_80093F7C` |
| `g5/pose` (4) | `func_80098480`, `func_80098494`, `func_800984CC`, `func_800984F0` |
| `g5/sounds` (3) | `bacough_entrypoint_1`, `func_8009DAAC`, `func_8009E0AC` |
| `g6/abilities` (7) | `badeathmatch_entrypoint_4`, `func_80094348`, `func_800944E0`, `func_800944F8`, `func_80094510`, `func_800947EC`, `func_80094C64` |
| `g6/egg_kinds` (1) | `func_808007DC_cheggclockwork` |
| `g6/eggs` (28) | `func_80800000_sueggmove`, `func_8080000C_suegg`, `func_80800064_suegg`, `func_80800108_sueggmove`, `gcegg_entrypoint_0`, `gcegg_entrypoint_1`, `gcegg_entrypoint_2`, `gcegg_entrypoint_3`, `gcegg_entrypoint_4`, `gcegg_entrypoint_5`, `gcegg_entrypoint_6`, `gcegg_entrypoint_7`, `suegg_entrypoint_1`, `suegg_entrypoint_12`, `suegg_entrypoint_14`, `suegg_entrypoint_15`, `suegg_entrypoint_18`, `suegg_entrypoint_20`, `suegg_entrypoint_21`, `suegg_entrypoint_22`, `suegg_entrypoint_23`, `sueggmove_entrypoint_0`, `sueggmove_entrypoint_10`, `sueggmove_entrypoint_3`, `sueggmove_entrypoint_5`, `sueggmove_entrypoint_6`, `sueggmove_entrypoint_7`, `sueggmove_entrypoint_8` |
| `g6/first_person` (6) | `baeggfire_entrypoint_8`, `bafpctrl_entrypoint_11`, `bafpctrl_entrypoint_3`, `bafpctrl_entrypoint_4`, `bafpctrl_entrypoint_5`, `bafpctrl_entrypoint_9` |
| `g6/shoes` (5) | `bahold_entrypoint_5`, `bakaztorpedo_entrypoint_3`, `bashoes_entrypoint_1`, `bashoes_entrypoint_12`, `func_80800088_bahold` |

**Table K1a** (102 functions, level 1, and `func_8009CCA4` of level 2):

| Plan | Originals (level) |
|---|---|
| `g1/api_by_slot` (10) | `func_800F543C` (1), `func_800F5FA8` (1), `func_800F6438` (1), `func_800F6604` (1), `func_800F6640` (1), `func_800F690C` (1), `func_800F6C1C` (1), `func_800F7364` (1), `func_800F8004` (1), `func_800F8088` (1) |
| `g1/party_members` (7) | `func_800F8A5C` (1), `func_800F8DA8` (1), `func_800F8E78` (1), `func_800F9070` (1), `func_800F929C` (1), `func_800F9354` (1), `func_800F93C4` (1) |
| `g1/party_roster` (4) | `func_800F6140` (1), `func_800F759C` (1), `func_800F8128` (1), `plsu_entrypoint_1` (1) |
| `g2/common` (1) | `func_800A3410` (1) |
| `g2/conditions` (14) | `func_8008D280` (1), `func_8008D304` (1), `func_8008D568` (1), `func_8008D5C4` (1), `func_8008D630` (1), `func_8008D850` (1), `func_8008DDEC` (1), `func_8008DE74` (1), `func_8008DEA4` (1), `func_8008E124` (1), `func_8008E148` (1), `func_8008E39C` (1), `player_inWater` (1), `player_isStable` (1) |
| `g2/input` (2) | `bakey_func_80091C14` (1), `bastick_resetZones` (1) |
| `g2/lifecycle` (5) | `func_80098BE0` (1), `func_800F452C` (1), `func_800F45B0` (1), `func_800F45E0` (1), `func_800F4648` (1) |
| `g2/queries` (3) | `func_800F3BB0` (1), `func_800F3E84` (1), `func_800F4200` (1) |
| `g2/vitals` (2) | `func_8009BDAC` (1), `func_800D4FB8` (1) |
| `g3/control` (1) | `func_8009CCA4` (2) |
| `g3/form_data` (1) | `badata_entrypoint_33` (1) |
| `g3/machine` (6) | `bs_setState` (1), `func_8009E674` (1), `func_8009E69C` (1), `func_8009E6C4` (1), `func_8009E71C` (1), `func_8009E7C8` (1) |
| `g3/timers` (1) | `bastatetimer_clear` (1) |
| `g4/collision` (8) | `func_80096364` (1), `func_800963C0` (1), `func_800964DC` (1), `func_80096544` (1), `func_80096568` (1), `func_8009659C` (1), `func_80096628` (1), `func_800966BC` (1) |
| `g4/collision_contact` (5) | `bahitspline_entrypoint_0` (1), `func_8008E4B8` (1), `func_80096ACC` (1), `func_80097104` (1), `func_80097858` (1) |
| `g4/movement_ground` (2) | `func_800C5A38` (1), `func_800C5B84` (1) |
| `g4/movement_physics` (4) | `baphysics_reset_gravity` (1), `baphysics_reset_terminal_velocity` (1), `func_80800000_bamovegoto` (1), `func_808000F4_bamovespline` (1) |
| `g5/backpack` (4) | `babackpack_entrypoint_3` (1), `bapackctrl_entrypoint_1` (1), `bapackctrl_entrypoint_5` (1), `func_8080011C_babackpack` (1) |
| `g5/face` (4) | `func_8009514C` (1), `func_800951B4` (1), `func_800A06E8` (1), `func_800A0CF4` (1) |
| `g5/invisibility` (1) | `bainvisible_entrypoint_9` (1) |
| `g5/model` (3) | `bapreload_entrypoint_0` (1), `func_80092B04` (1), `func_800931AC` (1) |
| `g5/model_draw` (1) | `func_800941C8` (1) |
| `g5/sounds` (2) | `bacough_entrypoint_4` (1), `bashake_entrypoint_0` (1) |
| `g6/abilities` (3) | `func_8008EE1C` (1), `func_80094AB4` (1), `func_80094C0C` (1) |
| `g6/eggs` (6) | `func_8080012C_sueggmove` (1), `suegg_entrypoint_13` (1), `suegg_entrypoint_2` (1), `suegg_entrypoint_4` (1), `sueggmisc_entrypoint_2` (1), `sueggmove_entrypoint_4` (1) |
| `g6/shoes` (2) | `func_80800008_bahold` (1), `func_808000E0_bahold` (1) |

**Table K1b** (110 functions, levels 2 to 8, in level order):

| Plan | Originals (level) |
|---|---|
| `g1/api_by_slot` (2) | `func_800F64A4` (2), `func_800F6720` (2) |
| `g1/party_members` (11) | `func_800F8EBC` (2), `func_800F9240` (2), `func_800F92CC` (2), `func_800F8B94` (3), `func_800F9214` (3), `func_800F8914` (4), `func_800F8EE4` (5), `func_800F9488` (6), `func_800F9A6C` (7), `func_800F9C6C` (7), `func_800F9198` (8) |
| `g1/party_roster` (3) | `func_800F6204` (2), `func_800F6224` (2), `plsu_entrypoint_2` (2) |
| `g2/conditions` (7) | `func_8008D214` (2), `func_8008D9A4` (2), `func_8008DD04` (2), `func_8008DD70` (2), `func_8008DD90` (2), `func_8008DF8C` (2), `func_8008E1C4` (2) |
| `g2/lifecycle` (1) | `func_800F457C` (3) |
| `g2/queries` (2) | `func_800F3ED0` (2), `func_800F40EC` (2) |
| `g2/vitals` (2) | `func_8009BD88` (2), `func_800D5034` (2) |
| `g3/drone` (12) | `badrone_entrypoint_17` (4), `badrone_entrypoint_21` (4), `badrone_entrypoint_26` (4), `func_80800348_badrone` (4), `badrone_entrypoint_18` (5), `badrone_entrypoint_19` (5), `badrone_entrypoint_20` (5), `badrone_entrypoint_22` (5), `badrone_entrypoint_24` (5), `badrone_entrypoint_25` (5), `badrone_entrypoint_27` (5), `badrone_entrypoint_28` (5) |
| `g3/form_data` (17) | `func_80800000_badata` (2), `func_80800388_badata` (2), `badata_entrypoint_20` (3), `badata_entrypoint_21` (3), `badata_entrypoint_22` (3), `badata_entrypoint_23` (3), `badata_entrypoint_24` (3), `badata_entrypoint_26` (3), `badata_entrypoint_27` (3), `badata_entrypoint_28` (3), `badata_entrypoint_29` (3), `badata_entrypoint_31` (3), `badata_entrypoint_32` (3), `badata_entrypoint_34` (3), `badata_entrypoint_35` (3), `func_808006AC_badata` (3), `badata_entrypoint_3` (4) |
| `g3/helpers` (1) | `func_8009F354` (4) |
| `g4/collision` (2) | `func_800963E4` (2), `func_80096694` (2) |
| `g4/collision_contact` (5) | `func_8008E9B8` (2), `func_80096DD4` (2), `func_80096E30` (3), `func_800972BC` (4), `func_800978A4` (5) |
| `g4/movement_physics` (6) | `bamovegoto_entrypoint_5` (2), `bamovespline_entrypoint_6` (2), `bamovespline_entrypoint_8` (2), `bamovespline_entrypoint_9` (2), `func_8009BC34` (2), `baphysics_set_type` (3) |
| `g5/backpack` (3) | `babackpack_set_state` (2), `babackpack_entrypoint_8` (3), `babackpack_entrypoint_9` (3) |
| `g5/footsteps` (2) | `func_800A2C84` (2), `func_800A2EEC` (3) |
| `g5/model_draw` (1) | `func_80093FD4` (2) |
| `g5/sounds` (7) | `func_8009D3D8` (2), `func_8009DB04` (3), `func_8009DBF0` (3), `func_8009DCCC` (3), `func_8009DBB0` (4), `func_8009DF94` (4), `func_8009DC98` (5) |
| `g6/abilities` (2) | `func_8008EEC4` (2), `func_80094B14` (2) |
| `g6/egg_kinds` (12) | `cheggclockwork_entrypoint_1` (4), `cheggfire_entrypoint_1` (4), `cheggfire_entrypoint_2` (4), `chegggolden_entrypoint_1` (4), `chegggolden_entrypoint_2` (4), `chegggrenade_entrypoint_2` (4), `chegggrenade_entrypoint_3` (4), `cheggice_entrypoint_1` (4), `cheggice_entrypoint_2` (4), `cheggnormal_entrypoint_1` (4), `cheggnormal_entrypoint_2` (4), `cheggproximity_entrypoint_1` (4) |
| `g6/eggs` (10) | `func_80800390_suegg` (2), `suegg_entrypoint_3` (2), `sueggmisc_entrypoint_1` (2), `sueggmove_entrypoint_9` (2), `func_80800DC0_suegg` (3), `suegg_entrypoint_11` (3), `suegg_entrypoint_16` (3), `suegg_entrypoint_9` (3), `suegg_entrypoint_5` (4), `suegg_entrypoint_8` (4) |
| `g6/shoes` (2) | `bahold_entrypoint_4` (2), `bahold_entrypoint_6` (2) |
