# Plan: bt_game_core::subsystems::dialog::camera (from overlays/gc/dialog/camera.c, decomp dd255b2)

Progress note of the group: in `zoombox.md`. Group questions Q-4dL3-n:
`zoombox.md` §11.

## 1. Summary

The dialog's camera: decodes a shot code into a shot and its variant,
frames the speaking actor (by its radius, unless the actor aims the
camera itself) and the player (by the player form's framing, scaled),
and drives the camera pod (`_ncpoddialog`, `_capod`) when the speaker
changes. A leaf of the conversation (exec's camera command, root's
shot switch) and a service to other kinds (5-0 §5.1). No state of its
own; one ROM table.

## 2. Contract (ids C)

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` | – | – | none | code ranges below 50, 50 to 99, from 100 | none | data-driven (dialog assets) and kinds' literals | two out-words returned (O6) | – |
| C2 | ep0 (kinds), ep1 (L1's pod, owner 6), ep2 (no caller) | r the conversation's marker (+0x168) | `_ncpoddialog` ep11, `_capod` ep0 | none | ep0: 1 minus the pod's answer | none | mode: literal | – | – |
| C3 | `8080015C`, `8080026C`, `808002A4`, ep6 (kinds) | r actor radius, scale, position, rotation | message 0x52 to the actor, pod setters | none | the radius word and scale as the original converts | none | actor markers | – | – |
| C4 | ep3, ep4, ep5 (kinds) [D] | – | pod setters | none | ep4, ep5 have no `return`: the value is the pod's result left in the register | none | – | result `i32` kept (O13 no: the value is passed on) | – |
| C5 | ep7 (kinds), `8080030C`, `808005C0`, ep8 (root C05B8 path, 4d F5) | r player form, states, position, facing; the framing table | player queries (4c) | none | the form's index; the undefined index (§ bugs) | none | player slot | framing returned (O6) | – |
| C6 | `80800620`, ep9, ep10 (exec, root) | r conversation flags (+0x167), owner | F1 of U3 (owner match), `_ncpoddialog`, `_capod` ep0 with the conversation's marker | none | pod kind -1 falls into 6's case (as the original) | none | code: data-driven | – | – |

Bug: ep7 leaves its table index undefined for a form state outside the
three it tests: the porter reads the assembly for what the register then
holds; if it is not determined, panic "dialog framing with an undefined
row" (DEVIATIONS; glitch candidate). The 21 × 4 table read beside its rows
panics ("framing beside the table").

Exceptions: O6: C1, C5 return; none left. O7: the pod setters keep the
order. No O8, O9 case.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_808007C0` (21 × 4 floats) | initialised data | `DialogCameraTables` (T3, ROM) |
| the conversation's marker, flags | root state | through `DialogState` (4b-4) |

## 4. Types (ids T)

As compiled in `workers/p4d/l3/src/camera.rs`: **T1 `ShotCode(i32)`**
[fixed, O2 newtype, data-driven]; **T2 `Shot`** [fixed, the decode's two
words]; **T3 `DialogCameraTables`** [fixed R-1.10]; `PlayerQuery`
[preferred: one variant per player query the original calls]; constants
`FRAME_SHOT_MESSAGE`, `AIM_YOURSELF_MESSAGE` (literals of the code).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000` | `ShotCode::decode` | ported (O6) | C1 | fixed |
| F2 | `func_8080003C` | `exec::caller_still_there` (4b F91) | merged (§6.7) | C6 | fixed |
| F3 | ep0 | `dialog_camera_takes` | ported | C2 | fixed |
| F4, F5 | ep1, ep2 | `leave_for_mode`, `refresh_dialog_camera` | ported; F5 has no caller in the game (decomp dd255b2); F4 is called by L1's pod (Q-4dL1-27) | C2 | preferred |
| F6 | `8080015C`, `8080026C` | `frame_by_radius`, `frame_actor` | ported | C3 | preferred |
| F7 | ep3, ep4, ep5 | `set_shot_scaled`, `set_shot_position`, `set_shot_direction` | ported [D] | C4 | fixed |
| F8 | `808002A4`, ep6 | `place_at_actor`, `aim_at` | ported | C3 | preferred |
| F9 | ep7 | `framing_for_player` | ported (O6) | C5 | fixed |
| F10 | `8080030C`, `808005C0`, ep8 | `place_from_player`, `frame_player`, `place_at_player` | ported | C5 | fixed (ep8: 4d F5) |
| F11 to F13 | `80800620`, ep9, ep10 | `enter_dialog_pod`, `show_shot`, `switch_dialog_shot` | ported | C6 | fixed |

19 functions: 18 ported, 1 merged across TUs (F2); none split, deferred or
dropped. No caller in the game: ep2.

World: `DialogCameraWorld: CameraWorld + DialogState` (4d F3's pod
methods under L1's names (Q-4dL1-34): `main_message_pod_target` with
`PodReply::Marker(marker)` (Q-4dL3-10), `main_enter_pod`,
`main_leave_pod`, `main_pod_owner`, `main_set_pod_flags`,
`main_set_dialog_shot`, `main_set_pod_camera_kind`,
`main_set_dialog_participant_box`/`_position`/`_rotation`: the
`capod_entrypoint_0`, `_2` to `_5`, `_7` to `_11` the C calls; actor and
player queries).

## 6. The cut

One file `subsystems/dialog/camera.rs` (326 lines of C, no function over
60 lines). ep10's switch on the pod kind stays one `match` with the
fall-through of -1 into 6 written as a shared arm.

## 7. Idioms

- The scaled framing: the original scales four values by the view scale
  in order; keep the float operations as written (f32).
- `switch_dialog_shot` tests the conversation's flag byte and the owner
  before any pod call: the order is behaviour.

## 8. Names (ids N)

| Original | Name |
|---|---|
| `gc/dialog/camera` | dialog camera |
| ep0, 3 to 7 (5-0 §5.1, 5c-6) | `dialog_camera_takes`, `set_shot_*`, `aim_at`, `framing_for_player` |
| ep8 | 4d's `place_dialog_camera_at_player` (world door) |
| ep10 | `switch_dialog_shot` (root's `exec_camera_shot`, Q-4dL3-8) |

## 9. For the specification and the adapter

- Stubs: the pod (`_ncpoddialog`, `_capod`), actor lookup and message,
  player queries; the table as `rom`.
- Specials: codes 0, 49, 50, 99, 100; each pod kind incl. -1 and 6; the
  flag byte 0 and not; owner present, gone, none; each form state.

## 10. Considered and rejected

- **An enum for shots:** codes are data-driven (O2 newtype).
- **Returning `()` from ep4, ep5:** callers may read the value [D].

## 11. Open questions

Q-4dL3-10 (the pod's third argument is a marker; answered in
`zoombox.md` §11: P2-108). None of its own. The pod's calls take L1's
names (Q-4dL1-34, P2-104); the "no caller" remark of ep1 is dropped
(Q-4dL1-27, P4-14).

## 12. Checks

- [x] All 19 functions read; each once in §5.
- [x] Undefined read with a panic and DEVIATIONS row.
- [x] Table typed; no values.
- [x] Declarations compile.
- [ ] Not checked: ep7's register in the undefined path (the porter's asm
      review).
