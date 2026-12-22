# Plan: `actors::bosses::targitzan::{parts, dart, shield, arena_door}` (from `ch/statuebossbits.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-8 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (`main` at `beda6cd`); the record of every change (old → new), the items main lacks (M1–M8) and the questions PC-5b8-1 to PC-5b8-9 (answered provisionally by D-W5-76 to D-W5-79, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-8.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins; `mr_patch.md` §0.6 maps every callee to main's item. Bounds follow rule 19a as `mr_patch.md` §0.1 states it (no group base trait); the shared boss shot is `actors::bosses::mr_patch::boss_shot` (PC-5b8-1, D-W5-76).

Read with `mr_patch.md` §0 and `targitzan.md`.

## 1. Summary

The four small kinds of Targitzan's arena, one TU with four entry
points. **§A `parts`**: the four kind descriptors (dart 0x448, shield
0x449, arena door 0x450, top piece 0x44F; the top piece has no
function of its own). **§B the dart**: flies with its roll, stops on
anything it bumps; a dart that bumps the shield sends it `SHOT`; then
sticks and wobbles 1.4 s, or fades at once when the shield breaks.
**§C the shield**: sunk 180 below its home until Targitzan opens it,
rises in 3 s; its four look parts show the hits; three darts explode
it. **§D the arena door**: a sliding door of 5a-1's library.

## 2. Contract (ids C…, C n = F n)

No stop, no wrap, no draw unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| **§A** | | | | | |
| C1 | `chstatuebossbits_entrypoint_0` | – | – | – | the dart's descriptor (§6.1) |
| C2 | `chstatuebossbits_entrypoint_1` | – | – | – | the shield's descriptor |
| C3 | `chstatuebossbits_entrypoint_2` | – | – | – | the door's descriptor |
| C4 | `chstatuebossbits_entrypoint_3` | – | – | – | the top piece's descriptor (`body::do_nothing`, the draw `draw::draw_nothing_with_model`, `func_8010A73C`) |
| **§B** | | | | | |
| C5 | `func_80800030`; the dart's first update | – | nothing (empty in the C) | – | – (in `targitzan::dart` by its descriptor; the mapping row moves, P2-34, P4-05; Q-5b8-5) |
| C6 | `func_80800038`; the dart's update | partner (+0x3C), roll, local | S 1: +0x3C cleared; the contact callback (`collision::set_marker_hit_hook` / `clear_marker_hit_hook`, `func_800EA600` / `func_800EA614`) around `move_actor` (0x100005) records what it bumps in +0x3C; roll += 150 · dt; moved into something: the bumped actor (if any) is the shield (id 0x449) → `SHOT` with the dart's marker, its hits ≥ 3 (`kind::word_of(target_yaw)`, R-other, Q-5-4) → done; pushed back 100 along the yaw + 180; C8; not collidable; done → S 3, fade out and delete; else S 2, timer 1.4. S 2: timer; the pitch wobble remapped 0..10 with a sign by the frame parity; expired → fade out and delete; `_ => {}` | – | bumped none / shield / other; shield hits 2 / 3; frame parity |
| C7 | `func_80800224`; the dart's message hook | – | `SHOT` → C8, the dart's marker deleted | – | reply 1, else 0; [D] C8 called without the dart (§7) |
| C8 | `func_80800270`; C6, C7 | – | two particles at the position with the scale; the impact sound (`HitWorld::play_in_channel`, `func_8010D930`, slot 4) | – | [D] the scale's float passed as int bits |
| **§C** | | | | | |
| C9 | `func_808002CC`; the shield's first update | local, +0x54 | home := position; the sunk start := position, y − 180; hits 0; `RETRY` → S 1, collidable; else at the sunk start | – | retry both ways |
| C10 | `func_80800360`; the shield's update | position | S 3: timer; position := the lerp sunk → home (eased over 3 s); expired → S 1, inactive, collidable; S 1, 2 nothing | – | timer 0, 1.5, 3 |
| C11 | `func_8080040C`; the shield's draw | – | part selectors 1..4: on for the selector of the hit count (0..3); 5 off; standard draw | **Draws** the shield | hits 0..3 |
| C12 | `func_808004D8`; the shield's message hook | +0x54, home | `SHOT`: hits + 1; C13; ≥ 3 → the dart's point into home with the shield's y, explode (12 pieces), sound; `door::messages::OPEN`: S 3, active, timer 3; `EXPLODED`: the exploder of the message (`exploder_of_message`, as `BreakServices`), `set_exploder_section` 2 off and 5 on | – | reply 1 for the three, else 0; hits 2 / 3 |
| C13 | `func_80800604`; C12 | – | the dart marker's point; particles there | – | [D] the scale's float passed as int bits |
| **§D** | | | | | |
| C14 | `func_8080064C`; the door's first update | state | `RETRY` or the parade → animation 1; `make_sliding` (0, 90, 180, `CLOSES \| SHAKES_WHEN_SHUT`, no flag); `set_move_time` 2; `use_sound_preset` 13 | – | each branch |

Exceptions: none of O6 or O7. O5: none.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| dart local | game state | `Motion` (R-motion; `speed` set by Targitzan; `impl KindState for Motion`, M4) |
| dart +0x3C | game state | what it bumped (5-0's partner field, written by the framework's contact callback) |
| shield local words 0..6 | game state | `ShieldLocal` (R-local) |
| shield +0x54 | game state | the hits (`kind::word_of(target_yaw)`, T26, Q-5-4; the view `shield::hits`) |
| door | game state | 5a-1's |
| the four descriptors, sounds, particle scripts | initialised data | descriptors; `TargitzanData` |

## 4. Types

Declarations: `workers/p5/g5b8/src/targitzan/{parts, dart, shield,
arena_door}.rs` (compiled).

- `dart::states` (1..3), `SHIELD_HITS_DONE` 3, `DartLocal` = `Motion`.
- `shield::states`, `HITS_TO_BREAK` 3, `SUNK_DEPTH` 180, `ShieldLocal`
  (home, an unused word, sunk), `hits()`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chstatuebossbits_entrypoint_0` | `parts::dart_info`, `dart_entry` | ported | C1 |
| F2 | `chstatuebossbits_entrypoint_1` | `parts::shield_info`, `shield_entry` | ported | C2 |
| F3 | `chstatuebossbits_entrypoint_2` | `parts::arena_door_info`, `arena_door_entry` | ported | C3 |
| F4 | `chstatuebossbits_entrypoint_3` | `parts::top_piece_info`, `top_piece_entry` | ported | C4 |
| F5 | `func_80800030` | `dart::first_update` (empty) | ported | C5 |
| F6 | `func_80800038` | `dart::update` | ported | C6 |
| F7 | `func_80800224` | `dart::on_message` | ported | C7 |
| F8 | `func_80800270` | `dart::impact_effects` | ported | C8 |
| F9 | `func_808002CC` | `shield::first_update` | ported | C9 |
| F10 | `func_80800360` | `shield::update` | ported | C10 |
| F11 | `func_8080040C` | `shield::draw` | ported | C11 |
| F12 | `func_808004D8` | `shield::on_message` | ported | C12 |
| F13 | `func_80800604` | `shield::hit_effects` | ported | C13 |
| F14 | `func_8080064C` | `arena_door::first_update` | ported | C14 |

14 originals, all ported.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|---|
| dart 0x448 | F6 | `follow_path` (hook) | std (hook) | `None` | `Some(HandlersRef::DAMAGEABLE)` | F5 | std | F7 | none |
| shield 0x449 | F10 | `follow_path` (hook) | F11 | `None` | `Some(HandlersRef::DAMAGEABLE)` | F9 | std | F12 | none |
| door 0x450 | `door::update` | `follow_path` (hook) | std (hook) | `None` | `None` | F14 | std | `door::on_message` | the door's |
| top piece 0x44F | `do_nothing` | `follow_path` (hook) | `draw_nothing_with_model` | `None` | `None` | `None` | std | `None` | none |

### 6.2 Files

`parts.rs` holds the four kind entries (the TU's table); one file per
kind for the hooks. The empty first update F5 stays an entry of its own
(§6.8), in `dart.rs` by its descriptor (Q-5b8-5); the mapping's row for
`func_80800030` still names `targitzan::arena_door` and is retargeted
at porting (P2-34, P4-05; M7). Services (rule 19a, `mr_patch.md` §0.1):
`TargitzanDartServices`, `TargitzanShieldServices`,
`TargitzanArenaDoorServices: DoorWorld`, each with its bundle and
blanket impl; `parts.rs` names the four descriptors over them.

## 7. Idioms

- C7 [D]: the C calls C8 without an argument (K&R); the register holds
  the dart; the port passes the dart.
- C8, C13 [D]: a float scale passed as its bits in an int argument; the
  port passes 1.0 as `f32`.
- C6: the contact callback is installed around one `move_actor` call
  (`func_800EA600` / `func_800EA614`: main's
  `collision::set_marker_hit_hook` and `clear_marker_hit_hook`, bound
  `CollisionState`: two services methods with those names); the port
  keeps the bracket in the C's order.
- C12 reads the dart's hit point from the argument's marker (stage F).

## 8. Names

- N1 **roll**: the dart's z rotation while it flies.
- N2 **sunk start**: the shield's position 180 below its home.

## 9. For the specification and the adapter

- Stub results: `move_actor` 0 / non-zero; the bumped actor none /
  shield / other; the shield's hits 2 / 3; `RETRY`, the parade; the
  frame parity.
- The dart's speed is set by Targitzan (`targitzan.md` C28, C29).

## 10. Considered and rejected

- **The empty first update dropped**: rejected; it is a descriptor
  entry (§6.8).
- **A `bool` "done" field on the dart**: rejected; the C's local only.

## 11. Open questions

None of its own; Q-5b8-5 (the mapping's module of `func_80800030`),
answered in `mr_patch.md` §0.5 (P2-34: `targitzan::dart`).

## 12. Checks

- [x] The C of every function read in full; all 14 in §5 once.
- [x] Contract complete; stops and wraps "none" unless said.
- [x] No values of initialised data; no quoted C.
- [x] `cargo check` passes.
- [ ] Not checked: the assembly of C7, C8, C13 ([D]).
