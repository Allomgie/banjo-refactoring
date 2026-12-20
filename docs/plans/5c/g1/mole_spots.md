# Plan: `actors::npc::mole::spots` and `mole::intro_trigger` (from the nine `overlays/ch/mole/_*.c` but `_training.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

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
| C-S1 | the eight `func_80800000_chmole_<spot>` (message) | – | `jamjars::on_message(…, table)` | none | **[D]** declared `void` with no return: the hook returns `jamjars::on_message`'s reply, which the original leaves in the return register (P1-23, Q-5c1-13; the porter checks one spot's assembly) | – | – | `i32` reply | – |
| C-S2 | the nine first updates (`func_80800024_…`, overworld `func_808000F4`) | w placement value (behaviour 15..7), target_yaw | `jamjars::set_up(actor, false)` | int → float of the new placement value (O9) | – | the 9-bit field wraps below 0x32 | placement 0x32 up to 0x32 + rows − 1 (O5) | – | – |
| C-S3 | the nine updates (`func_80800090_…`, overworld `func_80800160`) | – | `jamjars::update(…, table)` | none | – | – | – | – | – |
| C-S4 | overworld `func_80800000` (message) | r target_yaw | 0x2F with answer (low half) 3: `add_items(item, item_capacity(item) − item_count(item))`, reply 1; else C-S1 | target_yaw → index (truncation, O9) | – | – | index 0..3 when answer 3 arrives (four items, five rows; O5) | – | – |
| C-S5 | the nine `chmole_<spot>_entrypoint_0` (descriptors) | – | – | – | the descriptors' words (ROM; 4a's alt update, empty draw `func_8010A730`, constructor) | – | – | `ActorInfo<W>` (K2) | – |
| C-S6 | maya `func_808000C0` (intro trigger update) | w activity bit 14 (4a's `activity_bit_14`, P1-17, Q-5c1-3) | `player_in_zone`, `main_player_can_talk`, `set_progress_flag(0x506)`, `start_dialog(own marker, 0xDBF, 0xC, position, 0x6F)`, `main_enter_pod_with_node_camera(own marker, none, 0xB, 0x20)` | none | – | – | – | – | – |
| C-S7 | maya `func_80800144` (on remove), `func_8080014C` (first update) | – | empty; flag 0x506 set → delete the actor | none | **[D]** `s32` with no return | – | – | hooks return nothing | the return register |
| C-S8 | maya `func_80800180` (message) | – | 0x2E: `main_release_pod(true)`, delete the actor; 1 / 0 | none | **[D]** the release is called without its argument: the register still holds the actor's address (non-zero), so `keep_view` reads as set; answers 1 / 0 | – | – | – | – |
| C-S9 | `chmole_maya_entrypoint_1` | – | – | – | the second descriptor, inside the first's data (TU-NOTE: an alias at +0x48) | – | – | `ActorInfo<W>` | – |

## 3. State

No state of their own: the spots' fields are Jamjars' (U1 §3). The intro
trigger touches activity bit 14 and progress flag 0x506. Static:
`MoleSpotsData` (ROM).

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-S1 | `MoleSpot` (enum of nine; U1's key, `MoveTableRef(MoleSpot)`) | an enum key, the rows in `MoleSpotsData`, module `spots` (P2-04, Q-5c1-12; 5-0 N-7's struct and the mapping's `move_tables` follow: part A) |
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

## 12. Checks

- Every spot: each message forwarded with its key; the reply equals
  Jamjars'.
- C-S2 at the lowest placement (0x32) and the highest row; below 0x32
  (the 9-bit wrap; the original then reads past the table: a stop).
- C-S4: answer 3 with each of the four indices, other answers, other
  messages; the item counts before and after.
- The intro trigger: zone and talk true/false; flag set at the first
  update; 0x2E and other messages.
