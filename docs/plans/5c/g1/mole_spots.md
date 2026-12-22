# Plan: `actors::npc::mole::spots` and `mole::intro_trigger` (from `ch/mole/_maya.c`, `ch/mole/_mine.c`, `ch/mole/_witchy.c`, `ch/mole/_lagoon.c`, `ch/mole/_prehist.c`, `ch/mole/_factory.c`, `ch/mole/_hailfire.c`, `ch/mole/_cuckoo.c`, `ch/mole/_overworld.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-1 (2026-12-22):** heading names the nine TUs; §2 names spelled out; `player_in_territory`, `CollectiblesWorld::{add_to_counter, capacity, item_count}`, activity 14 as `ActivityFlags::active`; §2.1 the main item of every call. The tool counts 37 until the coordinator's mapping step moves the module `move_tables` to `spots` (P2-04; record PC_5c-1 §7).

Unit U3 of group 5c-1 (5-0 N-7). Conventions, flag views, messages and
demand: `jamjars.md` §0. The spots' library is Jamjars' lesson (U1).

## 1. Summary

Nine kinds, one per spot where Jamjars teaches (Mayahem Temple, Glitter
Gulch Mine, Witchyworld, Jolly Roger's Lagoon, Terrydactyland, Grunty
Industries, Hailfire Peaks, Cloud Cuckooland, Isle o' Hags' silos). Each
has a message hook, a first update and an update that pass the spot's
move table to `jamjars` (U1), and a descriptor. The Isle o' Hags spot's
message hook also refills the silo's egg item on answer 3 of a dialog
step. Mayahem Temple's TU also holds a second kind: the intro trigger,
which plays Jamjars' first meeting once.

Shape (5-0 N-7, R-param): one module `mole::spots` with the shared
generic functions over a `MoleSpot` key; per spot a thin hook per slot
that passes its key, each with its original's alias; the move rows and
the silo items as ROM in `MoleSpotsData` (K6). The intro trigger is its
own small module `mole::intro_trigger` (not a member of N-7).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-S1 | `func_80800000_chmole_maya`, `func_80800000_chmole_mine`, `func_80800000_chmole_witchy`, `func_80800000_chmole_lagoon`, `func_80800000_chmole_prehist`, `func_80800000_chmole_factory`, `func_80800000_chmole_hailfire`, `func_80800000_chmole_cuckoo` (the eight message hooks) | – | `jamjars::on_message(…, table)` | none | **[D]** declared `void` with no return: the hook returns `jamjars::on_message`'s reply, which the original leaves in the return register (P1-23, Q-5c1-13; the porter checks one spot's assembly) | – | – | `i32` reply | – |
| C-S2 | `func_80800024_chmole_maya`, `func_80800024_chmole_mine`, `func_80800024_chmole_witchy`, `func_80800024_chmole_lagoon`, `func_80800024_chmole_prehist`, `func_80800024_chmole_factory`, `func_80800024_chmole_hailfire`, `func_80800024_chmole_cuckoo`, `func_808000F4_chmole_overworld` (the nine first updates) | w placement value (behaviour 15..7), target_yaw | `jamjars::set_up(actor, false)` | int → float of the new placement value (O9) | – | the 9-bit field wraps below 0x32 | placement 0x32 up to 0x32 + rows − 1 (O5) | – | – |
| C-S3 | `func_80800090_chmole_maya`, `func_80800090_chmole_mine`, `func_80800090_chmole_witchy`, `func_80800090_chmole_lagoon`, `func_80800090_chmole_prehist`, `func_80800090_chmole_factory`, `func_80800090_chmole_hailfire`, `func_80800090_chmole_cuckoo`, `func_80800160_chmole_overworld` (the nine updates) | – | `jamjars::update(…, table)` | none | – | – | – | – | – |
| C-S4 | `func_80800000_chmole_overworld` (message) | r target_yaw | 0x2F with answer (low half) 3: `add_to_counter(item, capacity(item) − item_count(item))` (`CollectiblesWorld`; plan check 2026-12-22, was `add_items`, `item_capacity`), reply 1; else C-S1 | target_yaw → index (truncation, O9) | – | – | index 0..3 when answer 3 arrives (four items, five rows; O5) | – | – |
| C-S5 | `chmole_maya_entrypoint_0`, `chmole_mine_entrypoint_0`, `chmole_witchy_entrypoint_0`, `chmole_lagoon_entrypoint_0`, `chmole_prehist_entrypoint_0`, `chmole_factory_entrypoint_0`, `chmole_hailfire_entrypoint_0`, `chmole_cuckoo_entrypoint_0`, `chmole_overworld_entrypoint_0` (the nine descriptors) | – | – | – | the descriptors' words (ROM; 4a's alt update, empty draw `func_8010A730`, constructor) | – | – | `ActorInfo<W>` (K2) | – |
| C-S6 | `func_808000C0_chmole_maya` (intro trigger update) | w activity bit 14 (main's `ActivityFlags::active`, D-W5-8; P1-17's `activity_bit_14`, Q-5c1-3) | `player_in_territory`, `main_player_can_talk`, `set_progress_flag(0x506)`, `start_dialog(own marker, 0xDBF, 0xC, position, 0x6F)`, `main_enter_pod_with_node_camera(own marker, none, 0xB, 0x20)` | none | – | – | – | – | – |
| C-S7 | `func_80800144_chmole_maya` (on remove), `func_8080014C_chmole_maya` (first update) | – | empty; flag 0x506 set → delete the actor | none | **[D]** `s32` with no return | – | – | hooks return nothing | the return register |
| C-S8 | `func_80800180_chmole_maya` (message) | – | 0x2E: `main_release_pod(true)`, delete the actor; 1 / 0 | none | **[D]** the release is called without its argument: the register still holds the actor's address (non-zero), so `keep_view` reads as set; answers 1 / 0 | – | – | – | – |
| C-S9 | `chmole_maya_entrypoint_1` | – | – | – | the second descriptor, inside the first's data (TU-NOTE: an alias at +0x48) | – | – | `ActorInfo<W>` | – |


### 2.1 Main items of the calls (plan check 5c-1, 2026-12-22)

Every callee outside the group, with the item main holds for it (checkout
`29b3c97`). Reach by rule 19a (5-0 §3.5, amendment 2026-12-20): **direct**
where the item's bound fits inside `ActorWorld` (or it is a pure function
or a method of a block reached through `ActorWorld`); otherwise a
**services** method of the unit's narrow `<Family>Services` trait, with the
name and signature given: an existing world trait's where main has one,
else the port item's name and signature without the world parameter. The
host's impl calls the item. Where §2's rows above name a callee
differently, this table wins.

| Original | Main item | Bound | Reach |
|---|---|---|---|
| `func_800FFAB0` | `bt_game_core::actors::framework::manager::Framework::mark_for_deletion` | method of `Framework` | direct (through `ActorWorld`) |
| `_subaddiedialog_entrypoint_11` | `bt_game_core::actors::framework::kit::talk::start_dialog` | `DialogWorld` | services: `start_dialog` (the port item's name) |
| `func_8010C500` | `bt_game_core::actors::framework::player_sense::player_in_territory` | `ActorWorld + SpatialWorld` | services: `player_in_territory` (the port item's name) |
| `func_8008FA2C` | `bt_game_core::actors::player::api::main_player::main_player_can_talk` | `PartyWorld + PlayerWorld` | services: `PlayerWorld::main_player_can_talk(&mut self, transformations: TransformationMask, classes: u32) -> bool` |
| `func_800D1A6C` | `bt_game_core::collectibles::inventory::Inventory::capacity` | method of `Inventory` | services: `CollectiblesWorld::capacity(&mut self, item: i32) -> i32` |
| `func_800D1A04` | `bt_game_core::collectibles::inventory::Inventory::count` | method of `Inventory` | services: `CollectiblesWorld::item_count(&mut self, item: i32) -> i32` (5a `stop_n_swop`) |
| `func_800D175C` | `bt_game_core::collectibles::inventory::add_items` | `InventoryServices` | services: `CollectiblesWorld::add_to_counter(&mut self, counter: i32, amount: i32)` |
| `_capod_entrypoint_13` | `bt_game_core::subsystems::camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | services: `main_enter_pod_with_node_camera` (the port item's name) |
| `_capod_entrypoint_14` | `bt_game_core::subsystems::camera::pod::main_release_pod` | `PodWorld` | services: `main_release_pod` (the port item's name) |
| `func_800DA298` | `bt_game_core::subsystems::progress::GameFlags::get` | method of `GameFlags` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `func_800DA544` | `bt_game_core::subsystems::progress::GameFlags::set` | method of `GameFlags` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |

## 3. State

No state of their own: the spots' fields are Jamjars' (U1 §3). The intro
trigger touches activity bit 14 and progress flag 0x506. Static:
`MoleSpotsData` (ROM).

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-S1 | `MoleSpot` (enum of nine; U1's key as the core `MoveTableRef(pub u8)`, the spot's index, D-W5-88: `MoleSpot` converts to and from it) | an enum key, the rows in `MoleSpotsData`, module `spots` (P2-04, Q-5c1-12; 5-0 N-7's struct and the mapping's `move_tables` follow: part A) |
| T-S2 | `MoleSpotsData { moves: [Vec<MoveRow>; 9], silo_items: [ItemId; 4] }` | ROM; the rows per spot as the TU's table (one to five rows) |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-S1 | eight message hooks | `spots::on_message(world, actor, message, argument, spot) -> i32` + one thin hook per spot (`maya_on_message`, …) | R-param | C-S1 | fixed |
| F-S2 | nine first updates | `spots::first_update` (hook; carries the nine aliases: the function does not depend on the spot) | merged (same statements) | C-S2 | fixed |
| F-S3 | nine updates | `spots::update(world, actor, spot)` + one thin hook per spot | R-param | C-S3 | fixed |
| F-S4 | overworld message | `spots::overworld_on_message` (hook, its own: N-7) | ported | C-S4 | fixed |
| F-S5 | nine descriptors | `spots::<spot>_entry`, `<spot>_info` (K2, nine pairs) | K2 | C-S5 | fixed |
| F-S6 | maya `808000C0`, `80800144`, `8080014C`, `80800180`, `ep1` | `intro_trigger::{update, on_remove, first_update, on_message}`, `intro_trigger_entry`, `intro_trigger_info` | ported | C-S6 to C-S9 | fixed |

8 + 9 + 9 + 1 + 9 + 5 = 41 functions.

## 6. The cut

`spots.rs` holds the key, the data and all spot hooks; `intro_trigger.rs`
the second kind of Mayahem Temple's TU (its own slots, its own actor
id). The table each spot passes is the key, not a pointer (U1 T-J2).

## 7. Idioms

- R-param as 5-0 §6 describes it: the thin hooks are one line each
  (macro-free, so each keeps its alias); the first update is one shared
  hook because the nine are the same statements without a parameter.
- The silo refill: one expression with the three `CollectiblesWorld`
  calls (D8) in the C's order (capacity, then count, then add).

## 8. Names

Spot names as the enum's variants (`Maya`, `Mine`, `Witchy`, `Lagoon`,
`Prehist`, `Factory`, `Hailfire`, `Cuckoo`, `Overworld`, from the TUs);
the placement base 0x32 `FIRST_MOVE_VARIANT`; flag 0x506
`JAMJARS_MET`, dialog 0xDBF `INTRO_DIALOG`, answer 3 `REFILL_ANSWER`.

## 9. Spec & adapter

Per spot: the reply and the calls into `jamjars` for each message, the
first update's two fields, the update's call. The adapter maps a spot's
descriptor to its key; the reply of C-S1 is whatever `jamjars::on_message`
answers (Q-5c1-13).

## 10. Considered and rejected

- A kind per spot with its own copies of the three functions: rejected
  (N-7, R-param).
- The rows as `const` arrays in Rust: rejected, they are initialised
  data (R-1.9; K6).
- Merging the intro trigger into `jamjars`: rejected, it is a kind of its
  own with its own descriptor.

## 11. Open questions

- **Q-5c1-12** (T-S1, against 5-0 N-7 and the mapping): N-7 names the
  parameter `MoleSpot { moves: … }`, a struct holding the moves; the
  moves are ROM rows (K6), so a `const` cannot hold them. The mapping
  (`groups.py`) names the module `move_tables`, N-7 `spots`. Options:
  (a) `MoleSpot` as an enum key, the rows in `MoleSpotsData`, module
  `spots`; (b) a struct with a `&'static [MoveRow]` filled at load.
  Recommendation (a); the plan assumes (a) and N-7's module name.
  **Answered (2026-12-12, P2-04):** (a): `MoleSpot` an enum key, the rows
  in `MoleSpotsData`, module `spots`; 5-0 N-7's struct and the mapping's
  `move_tables` follow (part A's 5-0 plan and mapping work item).
- **Q-5c1-13** (C-S1, [D]): eight message hooks are `void` and end with
  the tail call into `jamjars::on_message`; the framework reads the
  return register, which still holds that call's reply. Options: (a)
  return the reply (what the hardware does); (b) return 0 (what the C
  declares). Recommendation (a), checked against the assembly of one spot
  at port time; the plan assumes (a). The same reading covers C-S7 and
  C-S8's argument register (`keep_view` set).
  **Answered (2026-12-12, P1-23):** (a): the hooks return the callee's
  reply, checked against the assembly at port time (P2-01); 5-0 K5 gains
  this rule.
- **PC-5c1-3** (plan check 5c-1; T-S1): the move table's key across the
  crate boundary (`jamjars.md` §11).
  **Answered (provisional, D-W5-88, 2026-12-22):** the core `MoveTableRef(pub u8)`; this
  module converts `MoleSpot` to and from the index (T-S1).

## 12. Checks

- Every spot: each message forwarded with its key; the reply equals
  Jamjars'.
- C-S2 at the lowest placement (0x32) and the highest row; below 0x32
  (the 9-bit wrap; the original then reads past the table: a stop).
- C-S4: answer 3 with each of the four indices, other answers, other
  messages; the item counts before and after.
- The intro trigger: zone and talk true/false; flag set at the first
  update; 0x2E and other messages.
