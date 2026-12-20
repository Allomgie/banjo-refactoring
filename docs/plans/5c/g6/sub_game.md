# Plan: `bt_game_core::subsystems::minigame::sub_game` (from `su/bgame.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `multiplayer_active` → `in_multiplayer`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note, cut and open questions are in `minigame.md`.

## 1. Summary

The camera side of a minigame's or a challenge's host: a small block the
host keeps in its own state, and functions that open a pod camera in the
view of every player who takes part, frame the players with the host,
run shots, show the intro dialog through the dialog camera, close the pods
again (ending the cutscene they may have started), ask whether all
players are ready, and put the main player on a start marker. Seventeen
TUs of eight groups use it (5-0 §5.2).

The shape: `SubGame` is a plain `Copy` struct (5-0 T16, 4a §4.6): the
host's state embeds it, copies it out, hands it to a function beside the
world and stores it back. Three functions touch only the block and are
methods; the others are free functions over `W: SubGameBounds`, reached by
the content through `MinigameWorld` (one method each, U1).

## 2. Contract (ids C…)

"Views" below: the view slots 0 to 7 in ascending order, each asked
whether it takes part (C13) when the loop reaches it; the calls for a
slot follow its answer directly.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `susubgame_entrypoint_0` (17 hosts; the first argument is not read) | w step, cutscene, options, shot set, view | C12 with `D_80800970_susubgame` | none | the options' low 16 bits are stored | the store truncates | options 0 or 1 | – | – |
| C2 | `susubgame_entrypoint_1` (Klungo) | w shot set | – | none | the low 16 bits | truncates | 0xC | – | – |
| C3 | `susubgame_entrypoint_2` (11 hosts; one stores the answer in a one-bit field) | r step | – | none | the step as it is | none | – | – | – |
| C4 | `susubgame_entrypoint_3` (11 hosts, from their message hooks) | r step | `_gcdialogcamera_entrypoint_0(text, argument)`; when it says yes and the step is not `FRAMED`: C6 with (5, 1, 0) | none | answers 2 or 1 | none | text: the low half of a message's argument | – | – |
| C5 | `susubgame_entrypoint_4` (all hosts; one passes a third argument that is not read) | r/w step, cutscene | step not 0: views: `func_800A93E4(slot)`, `_ncpod_entrypoint_17(camera, 0)`; then step 0; if the cutscene bit is set: clear it, `_glcutDll_entrypoint_17` | none | – | none | – | – | the two stores against the calls (no stop) |
| C6 | `susubgame_entrypoint_5` (13 hosts) | r/w step; r options, view; actor scale, position, rotation, marker | `func_800D3948` (yes: flag 4 is added); step `CLOSED`: C11; then for `CLOSED`, `SHOT`, `GROUP_SHOT`: views: `func_800A93E4` twice, `func_80110024`, `_ncpod_entrypoint_12(pod, 1)`, `_22(pod, 0, scaled view)`, `_23(pod, 0, position)`, with `FACE_PLAYER` `func_8010CD50(actor, slot)` and `_24(pod, 0, (0, yaw, 0))`, else `_24(pod, 0, rotation)`, then C10; step `FRAMED`; then for all: views: `func_800A93E4`, `_ncpod_entrypoint_21(camera, shot, argument)` | none | steps outside 0 to 3 do nothing | none | shot 2 to 5, argument 0 or 1, flags 0 or 0x2000 | the scaled view and the yaw vector are pointees in the frame (`STACK`) | – |
| C7 | `susubgame_entrypoint_6` (14 hosts) | r/w step; actor marker | step `CLOSED`: C11; `CLOSED`, `FRAMED`, `GROUP_SHOT`: step `SHOT`; then: `func_800F54E4`, `func_800A93E4(main player)`, `_ncpod_entrypoint_20(camera, target or the host's marker, shot, flags \| 0x800)` | none | – | none | flags as the callers' literals (0 to 0x12010) | – | – |
| C8 | `susubgame_entrypoint_7` (no caller in the game) | as C7 | as C7's first half; then views: `func_800A93E4`, `_ncpod_entrypoint_20(camera, target, shots[slot], flags \| 0x800)` | none | – | none | – | the eight shots as an input array | – |
| C9 | `susubgame_entrypoint_8` (the cable car) | r/w step | step `CLOSED`: C11; `CLOSED`, `SHOT`, `FRAMED`: step `GROUP_SHOT`; then views: `func_800A93E4`, `_ncpod_entrypoint_32(camera, target or marker, shot, flags \| 0x800)` | none | – | none | – | – | – |
| C10 | `func_8080078C_susubgame` (C6) | – | `func_800A93E4(player)`, `func_80110024`, `func_800F5A00`, `func_800F5DC8`, `_ncpod_entrypoint_23(pod, 1, position)`, `_24(pod, 1, rotation)`, `_gcdialogcamera_entrypoint_7(player)`, `_22(pod, 1, scale)` | none | the first parameter (the camera) is not read | none | – | three out-parameters of stubs | – |
| C11 | `func_80800814_susubgame` (C6 to C9) | w cutscene; r shot set, marker | views: `func_800A93E4`, `_ncpod_entrypoint_16(camera, marker, shot set, flags \| 0x800)`; the cutscene bit is set unless the flags have 0x800; if set: `func_800EA05C`, `_glcutDll_entrypoint_6(map, 0x79)` | none | – | none | – | – | – |
| C12 | `susubgame_entrypoint_12` (C1, 8 hosts with a table of their own) | w view | – | none | – | none | any four floats | – | – |
| C13 | `func_808008DC_susubgame` (the loops) | – | `func_800D3948`; yes: `func_800F6438(slot)`, and if it says yes `func_800A9420(slot)` (4c-3's `view_is_bound(player)`, P2-162); no: `func_800F54E4` (the slot takes part if it is the main player's) | none | – | none | slots 0 to 7 | – | – |
| C14 | `susubgame_entrypoint_9` (5 hosts) | – | views with `func_800F6F00(slot)`; stops at the first that is not ready | none | – | none | – | – | – |
| C15 | `susubgame_entrypoint_10` (balloon burst, Hoop Hurry, twinkly packing) | r actor marker | `func_800DA9E4(flag, 1)`, `func_800F54E4`, `_subaddiemarker_entrypoint_0(actor, prop, …, 1)`; none found: answers no. Flag was clear: `func_800F608C(player, way)`, `func_800F497C`, `func_800F49A8(player, 1)`, `func_800F49D4(player, the kit's report function, marker)`, `func_800F4A58(player, point, 200.0)`; else: `func_800F608C`, `func_800F8294(player, point)`, `func_800F832C(player, (0, the prop's yaw, 0))`, `func_800F497C` | none | answers whether the player walks (the flag was clear) | none | way 1 or 2; a prop id; a flag | – | – |
| C16 | `susubgame_entrypoint_11` (9 hosts, always slot 0) | – | `func_800CEAA8(slot)`; yes: `func_800CE88C(slot, 0)` | none | – | none | slot 0 | – | – |

No exception to O6 or O7.

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| the block of 0x18 bytes at an offset of the host's block (`SubGameView` in the TU) | game state of the host | `SubGame` (T-S3), a field of the host's state |
| `D_80800970_susubgame` (four floats) | initialised data | `SubGameData::default_view`, in `Minigames::data.sub_game` |

The TU has no variables of its own.

## 4. Types (ids T-S…)

Compiled in `workers/p5/g5c6/src/sub_game.rs` (the declaration of record).

```rust
pub struct SubGameStep(pub u8);          // T-S1 [O2]: CLOSED 0, SHOT 1, FRAMED 2, GROUP_SHOT 3
pub struct SubGameOptions(pub i16);      // T-S2 [O1: stored as they come]: NONE, FACE_PLAYER = 1; faces_player()
pub const DEFAULT_SHOT_SET: i16 = 0x15;
pub const VIEW_SLOTS: i32 = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubGame {                     // T-S3 (5-0 T16), 0x18 bytes
    pub step: SubGameStep,               // +0x00
    pub cutscene_started: bool,          // +0x01 [O1: written 0 and 1, only tested]
    pub options: SubGameOptions,         // +0x02
    pub shot_set: i16,                   // +0x04 [raw]
    pub view: [f32; 4],                  // +0x08
}
pub struct SubGameData { pub default_view: [f32; 4] }   // T-S4
```

- The two bytes at +0x06 no code names: not a field; the host's adapter
  keeps them from the input (5-0 §9).
- `Default` is the zeroed block (R-zero); a host calls `start` in its
  first update.
- Catalogue: `SubGame` (origin `su/bgame.c`, alias `SubGameView`),
  `SubGameStep`, `SubGameOptions`, `SubGameData`.
- A host that keeps the block inside its own state implements
  `Embeds<SubGame>` (P2-166): 4d L4's code chamber does, and calls F-S1,
  and the entry points 4, 5 and 12 on its part.

## 5. Functions (ids F-S…)

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F-S1 | `susubgame_entrypoint_0` | `start<W: SubGameBounds>(world, game: &mut SubGame, options: SubGameOptions)` | ported | C1 | fixed |
| F-S2 | `susubgame_entrypoint_1` | `SubGame::set_shot_set(&mut self, shot_set: i32)` | ported | C2 | fixed |
| F-S3 | `susubgame_entrypoint_2` | `SubGame::step(&self) -> SubGameStep` (with `is_open`) | ported | C3 | fixed |
| F-S4 | `susubgame_entrypoint_3` | `show_intro<W>(world, game, host: ActorIndex, text: i32, argument: i32) -> i32` | ported | C4 | fixed |
| F-S5 | `susubgame_entrypoint_4` | `close<W>(world, game) -> bool` | ported | C5 | fixed |
| F-S6 | `susubgame_entrypoint_5` | `frame_players<W>(world, game, host, shot: i32, argument: i32, flags: u32)` | ported | C6 | fixed |
| F-S7 | `susubgame_entrypoint_6` | `run_shot<W>(world, game, host, shot: i32, flags: u32, target: Option<MarkerId>)` | ported | C7 | fixed |
| F-S8 | `susubgame_entrypoint_7` | `run_shot_per_player<W>(world, game, host, shots: &[i32; 8], flags, target)` | ported; no caller in the game (`dd255b2`) | C8 | fixed |
| F-S9 | `susubgame_entrypoint_8` | `run_group_shot<W>(world, game, host, shot, flags, target)` | ported | C9 | fixed |
| F-S10 | `susubgame_entrypoint_9` | `all_players_ready<W>(world) -> bool` | ported | C14 | fixed |
| F-S11 | `susubgame_entrypoint_10` | `place_player_at_start<W>(world, host, way: i32, start_prop: i32, first_time: GameFlag) -> bool` | ported | C15 | fixed |
| F-S12 | `susubgame_entrypoint_11` | `hide_timer<W>(world, timer: TimerSlot)` | ported | C16 | fixed |
| F-S13 | `func_8080078C_susubgame` | `set_player_end<W>(world, camera: CameraRef, player: PlayerSlot)` (private; the pod through 4d L1's `pod_mut`, P2-165) | ported; the unread first parameter is not ported | C10 | fixed |
| F-S14 | `func_80800814_susubgame` | `open_pods<W>(world, game, host, flags: u32)` (private) | ported | C11 | fixed |
| F-S15 | `func_808008DC_susubgame` | `takes_part<W>(world, slot: i32) -> bool` (private) | ported | C13 | fixed |
| F-S16 | `susubgame_entrypoint_12` | `SubGame::set_view(&mut self, view: &[f32; 4])` | ported | C12 | fixed |
| F-S17 | – | `for_each_view<W>(world, each: impl FnMut(&mut W, i32))` (private) | helper: the loop of C5, C6 (twice), C8, C9, C11 | – | preferred |

16 originals, 16 ported. Contracts in one line each: `show_intro` answers
the reply for the dialog's message (2 when the dialog camera frames the
line, else 1); `close` answers whether a pod was open; `frame_players`
does nothing for a step outside the four; `run_shot` uses the host's
marker when `target` is `None`; `place_player_at_start` answers `false`
when the map has no such prop or when the player was put there at once.
`show_intro`'s result stays an `i32` [O13: it is handed on as a message's
reply].

`MinigameWorld`'s methods for these (U1 §5): `sub_game_start`,
`sub_game_show_intro`, `sub_game_close`, `sub_game_frame_players`,
`sub_game_run_shot`, `sub_game_run_shot_per_player`,
`sub_game_run_group_shot`, `sub_game_players_ready`,
`sub_game_place_player`, `sub_game_hide_timer`, each with the function's
parameters after the world. A host calls `SubGame`'s three methods on its
own state directly.

**Bundle:** `SubGameBounds: ActorWorld + MinigameState + SessionWorld +
CameraWorld + PlayerWorld + PartyWorld + StateMachineWorld + DialogWorld +
CutsceneWorld + ManagerWorld + ProgressWorld + SpatialWorld + TimerWorld`
(the stand-ins of the scratch crate fold some of these).

**Demand (R-up)**, one method per callee (provisional names in
`scratch/src/demand.rs`): `CameraWorld`: `view_camera`
(`func_800A93E4`), `view_is_bound(player)` (`func_800A9420`; 4c-3's name, P2-162),
`pod_mut(world, camera)` (`func_80110024`), the pod's entry points 12,
16, 17, 20, 21, 22, 23, 24, 32 (`nc/pod`; 4d L1's names since P2-165:
`set_pod_camera_kind`, `enter_pod`, `leave_pod`, `start_node_camera`,
`set_dialog_shot`, `set_dialog_participant_box`, `_position`,
`_rotation`, `start_fixed_camera`); `DialogWorld`:
`dialog_camera_takes` (`_gcdialogcamera_entrypoint_0`),
`dialog_view_scale` (`_7`); `PlayerWorld`: `is_ready` (`func_800F6F00`),
`rotation_of` (`func_800F5DC8`), and the four walk functions for a slot
(`func_800F497C`, `F49A8`, `F49D4`, `F4A58`: 4c lists them as the drone's
entry points); `TimerWorld::timer_running`, `enable_timer` (5a-1 lists
both; `enable_timer` is 5a-1's name, P4-01); `SessionWorld::multiplayer_active`. In plans already:
`main_player`, `is_present`, `player_position_of`, `place`,
`set_rotation`, `force_state` (4c), `yaw_to_player_of`,
`marker::props_of_id` (4a group 3), `replace_progress_flag` (4b),
`start_cutscene`, `end_cutscene` (4d), `current_map` (4b).

## 6. The cut

One file, `subsystems/minigame/sub_game.rs`: the block, its methods, the
ten world functions, the three private ones and the loop helper. The
longest original (C6) is 50 lines; no function needs helpers beyond
F-S13 to F-S17. The "views that take part" loop occurs six times with
different bodies: F-S17 [O7: it asks C13 for a slot and calls the body at
once, slot by slot, as each original loop does; no store moves].

## 7. Idioms

- The three fall-through switches (C6, C7 and C8, C9) are "open the pods
  if closed; switch the step if it is not already the wanted one; then
  the calls": write them as that sequence over `SubGameStep` constants
  (`if game.step == CLOSED { open_pods }` and so on), with the case lists
  of the contract; a step outside 0 to 3 skips everything, the calls
  included (the switches have no case for it).
- C6 computes the scaled view once, before the loop, from the host's
  scale read then.
- C14: "every view that takes part is ready", stopping at the first that
  is not (`all` with the original's order of the two questions).
- C15: `scripted` is the negated answer of the flag's replacement, taken
  before the prop is searched; the flag is set even when no prop is found.
- C10's first parameter and C1's, C2's, C3's, C5's actor are not ported.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `SubGameView.state`, `.cutscene`, `.flags`, `.unk_4`, `.view_scale` | `step`, `cutscene_started`, `options`, `shot_set`, `view` |
| the entry points and functions | §5 |
| `flags` bit 0 of entry point 0 | `SubGameOptions::FACE_PLAYER` |
| the pod's "end" 0 and 1 of entry points 22 to 24 | the host's end and the player's end of the framing |

Vocabulary: the **sub game** (5-0 N19), its **step**, a **shot** (N23), a
**view slot**, to **frame** the players, the **host** (the actor whose
state holds the block; N16's controller where it has no body).

## 9. For the specification and the adapter

- A `SubGame` input is a struct of 0x18 bytes with the fields of §4; the
  step's specials 0, 1, 2, 3 and 4, 0xFF (no case); the cutscene byte 0
  and 1; the options 0, 1, 2, -1 (only bit 0 is read).
- The host is an actor of the case with its marker; C6 reads its scale,
  position and rotation.
- Stubs: one per callee of §2 in the order given; `func_800D3948`,
  `func_800F6438`, `func_800A9420`, `func_800F6F00`,
  `_gcdialogcamera_entrypoint_0`, `func_800CEAA8` as `"random_bool"`;
  `func_800A93E4` and `func_80110024` hand out a value per case;
  `func_800F54E4` a slot of 0 to 3 (so that C13's comparison hits).
- A stub's answer is the same for all eight slots of a case: the loops
  run for none or for all (or, without multiplayer, for the one slot
  equal to the main player's). Mixed participation, and C14 stopping in
  the middle, are **unit tests**.
  With the runner's I23 (P1-01): the slot loops' stubs (`func_800F6438`,
  `view_is_bound`, `func_800F6F00`) take `per_call = 8`, one drawn answer
  per call in the loops' order, so mixed participation and C14's stop in
  the middle are generated cases as well; the unit tests stay.
- C15: the kit's `props_of_id` runs under `allow` or is a stub that hands
  out one found prop (the owner's specification decides); both paths of
  the flag.
- No threshold comparison; nothing the runner cannot express beyond the
  stub values per call noted above, which the runner has since I23
  (P1-01).

## 10. Considered and rejected

- **An enum with payload for the step:** it is one byte the functions
  fall through on; values outside the set have a reaction (nothing), and
  entry point 2 hands the byte out [O2].
- **`show_intro -> bool`:** the value is a message's reply the hosts
  return as it is.
- **The sub game as state of `subsystems::minigame`:** the block lies in
  the host's own block, several hosts can exist, and R-block maps block
  for block.
- **Passing the host's `ActorIndex` to `start`, `close`, `set_shot_set`,
  `step`:** the original does not read it.
- **One function for `run_shot`, `run_shot_per_player`,
  `run_group_shot`:** copies that differ in which steps they switch from
  and in the pod's entry point; a parameter would hide the difference.

- **`view_in_use(slot)`, `pod_of` and the pod's provisional names:**
  4c-3's `view_is_bound(player)` (P2-162) and 4d L1's names and
  `pod_mut(world, camera)` (P2-165).

## 11. Open questions

None of its own. Q-5c6-2 (the signatures against 5-0's stand-ins) and
Q-5c6-9 (the pod's provisional names; L1's since P2-165) of `minigame.md` apply.

## 12. Checks

- [x] All 16 functions read in full; each once in §5.
- [x] Contract complete; stop points none (the only float operation is
      the view's scaling, a multiplication); wraps named.
- [x] No threshold comparison.
- [x] No pointer into a table (the default view is copied).
- [x] Flags and sets cite O1, O2; `show_intro`'s integer cites O13.
- [x] No `&mut` output (`game` is the caller's state, 4a §4.6).
- [x] No duplicate type (grep as U1).
- [x] No function over 80 lines; at most six parameters.
- [x] The repeated loop has one helper, O7 checked.
- [x] Names and glossary; ROM content named; no values, bodies, C.
- [x] Compiled in the scratch crate.
- [ ] Not checked: the meaning of the pod's entry points beyond what the
      calls show (their owner's plan is not written); C8 has no caller to
      take a domain from.
