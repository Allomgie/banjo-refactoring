# Plan: bt_game::session::bottles_revenge::possession (from overlays/ch/evilspirit.c, unit U2; decomp dd255b2)

Group conventions, the bundle (`BottlesRevengeWorld`), the types T1..T4,
the progress note, the open questions and the group report:
`bottles_revenge.md`. "L" is the spirit's local block, "B" its data
block 0.

## 1. Summary

How the spirit finds, takes over, switches and lets go of a host: the
search over the cube grid around player 1 for possessable actors
(lifecycle bit 24, not in a respawn cycle, within a cube's size), the
takeover (steering bit 29, controller 1, `POSSESSED`), the release
(`RELEASE_REQUEST` with a reason, then the steering bit cleared and
`RELEASED`), the switch on player 2's shoulder button through a sorted
candidate list, and the sparkles on the candidate the button would take.

## 2. Contract (ids C-P…)

No wraps; no stop points. Every send is followed by a fresh lookup
(K5).

| C | Original → callers | r / w | Calls (in order) | Raw | Domain | Adapter / not observable |
|---|---|---|---|---|---|---|
| C-P1 | `func_8080104C(fill)` → C-P2 (false), C-P3 (true) | w B.candidate_count, B.candidates | `local_data(0)`; p := player sense `position`; best := the largest float; `cubes_around_and_outside(p)`; count := 0 (also when not filling); per cube, per prop of `prop_range(cube)` (the props' `in_range`): [the prop is a marker; the marker belongs to an actor (`flags` bit 0)] a := `of_marker`; [bit 24 of a and not `in_cycle(a)`] d := `distance_squared(p, a's position)`; [d < `cube_size()` × `cube_size()`] [d < best] nearest := a; [fill] candidates[count] := marker, count += 1 (F-C1). [fill] insertion sort of candidates 0..count by their marker's actor index. Returns the nearest's marker or none | the cube size product in `i32` (two calls, then compared as a float) | at most 12 candidates (F-C1) | `cube_size` is asked twice per tested actor; the sort is stable for equal indices (none occur) |
| C-P2 | `func_808012CC` → U1 C3 (FOLLOWING, ADRIFT, RETURNING) | state | [not `masked(3)`, not `main_is_active` (transitions), U1 `player_free`] h := C-P1(false); [h and C-P6(h)] `play_animation(APPROACHING)` | – | – | K&R `int` without a return: no result |
| C-P3 | `func_80801684` → U1 C3 (POSSESSING) | r/w B.host, B.candidate_cursor | C-P1(true); host := `B.host.actor()`; id := host's marker or none; [no host] `B.host.clear()`; [count ≥ 2] advance the cursor: from the cursor, wrap to 0 past the count and skip the host's slot, until it is on a slot that is not the host's; [`shoulder_button_hold_frames(1, 2)` = 1 and count ≥ 2] C-P6(candidates[cursor]) (result not read), cursor += 1, true. Else per slot i < count: [slot not the host's and i = cursor] C-P8(`of_marker(candidates[i])`). False | – | count 0..12 | the C's empty block after the sparkles (a matching artefact) has no port |
| C-P4 | `func_80801840` → U1 C3, C-P7 | w host's lifecycle, B.host | [not `B.host.validate()`] false; h := `B.host.actor()` (G-P1); [h's bit 24 clear] h's `player_driven` := false; `B.host.clear()`; `send_message(h, RELEASED, 0)`; false. Else true | the C reads bit 24 and clears bit 29 through the flag word's top byte (same bits) | – | order: bit, link, send (O7) |
| C-P5 | `func_808018DC` → U1 C3 (POSSESSING) | – | h := `B.host.actor()` (G-P1); p := player sense `position`; [`distance_squared(p, h's position)` > (`cube_size()` + 300)²] C-P7(OUT_OF_RANGE); else true | the cube size as a float plus 300, squared (two calls) | – | – |
| C-P6 | `func_80801988(host)` → C-P2, C-P3 | w L.sparkle_cursor, L.attach_height, the target's lifecycle, B.host | t := `of_marker(host)`; [host = B.host's marker] true; [not C-P7(SWITCH)] false; `B.host.track(host)`; L.sparkle_cursor := 0; L.attach_height := 0; t's `player_driven` := true; t's `controller` := 1 (R-up setter, N8); U1 `play_sound(sounds.possess)`; `send_message(t, POSSESSED, 0)`; true | – | – | t found again by its marker after C-P7's sends (K5); the C's sound switch is 0 at both callers: dropped |
| C-P7 | `func_80801A6C(reason)` → U1 C3, C-P5, C-P6 | w host's lifecycle, B.host | [C-P4 (D: called without arguments; the actor is still the first argument)] h := `B.host.actor()`; [`send_message(h, RELEASE_REQUEST, reason)` > 0] false; h (found again) `player_driven` := false; `send_message(h, RELEASED, 0)`; `B.host.clear()`; true. Not held: true | the reason as `i32` | reasons 0..3 | order: bit, send, link (differs from C-P4's; both kept, O7) |
| C-P8 | `func_80801B00(target, asset)` → C-P3 | r/w L.sparkle_cursor | [(target's marker stamp `number` & 3) = `masked(3)`] n := `surface_points(target, &mut points[15], 1, &mut L.sparkle_cursor)`; [n > 0] e := `add(n)` (the particle manager); `set_asset(e, SPARKLE_ASSET)`; `run_script(e, none, none, 1, sparkle_script)`; per point: `run_script(e, point, none, 1, none)`, `spawn(e, 1)` | the stamp's two low bits of the running number | – | the asset is 0x9DE at the only call: a constant, the parameter dropped; L.sparkle_cursor copied out and back around `surface_points` |

G rows: **G-P1** C-P4, C-P5: `B.host.actor()` gives none after a
successful validation (C-P4) or with no host (C-P5; its only caller
tests the link first): the C reads through NULL, "evil spirit: lost
host" (unreachable).

**Exceptions.** O6: none. O7: C-P4's and C-P7's orders of the steering
bit, the link and the send; C-P6's stores before the sound and the send.
O9: none. [D]: C-P7's call of C-P4.

## 3. State

No state of its own: L.sparkle_cursor, L.attach_height and B's host,
count, cursor and candidates (T1, T2 in `bottles_revenge.md`); the
host's `LifecycleFlags` (bits 29, 28..27, 24).

## 4. Types (ids T)

Compiled in `workers/p6/g6_3/src/bottles_revenge/possession.rs`:

```rust
pub struct ReleaseReason(pub i32);        // T5 [O2: sent as a number]
impl ReleaseReason { pub const TRANSITION: Self = Self(0); pub const OUT_OF_RANGE: Self = Self(1);
    pub const SWITCH: Self = Self(2); pub const PLAYER_BUSY: Self = Self(3); }
pub const SPARKLE_ASSET: u32 = 0x9DE;      // N6
pub const RANGE_MARGIN: f32 = 300.0;      // N6
```

## 5. Functions (ids F-P…)

| F | Original | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F-P1 | `8080104C` | `find_hosts(world, actor, fill: bool) -> Option<MarkerId>` | ported | C-P1 | fixed |
| F-P2 | `808012CC` | `look_for_host(world, actor)` | ported | C-P2 | fixed |
| F-P3 | `80801684` | `switch_host(world, actor) -> bool` | ported | C-P3 | fixed |
| F-P4 | `80801840` | `host_held(world, actor) -> bool` | ported | C-P4 | fixed |
| F-P5 | `808018DC` | `keep_in_range(world, actor) -> bool` | ported | C-P5 | fixed |
| F-P6 | `80801988` | `take_over(world, actor, host: MarkerId) -> bool` | ported | C-P6 | fixed |
| F-P7 | `80801A6C` | `release(world, actor, reason: ReleaseReason) -> bool` | ported | C-P7 | fixed |
| F-P8 | `80801B00` | `show_sparkles(world, actor, target: ActorIndex)` | ported | C-P8 | fixed |

8 originals, all ported; none merged, split, deferred or dropped (two
constant parameters dropped: C-P6's sound switch, C-P8's asset). All
`pub(crate)` except F-P8 (private). Bundle: `BottlesRevengeWorld`.
`possessable(world, actor)` is a private view over 4a's accessor of
bit 24 (Q-63-4).

## 6. The cut

`session/bottles_revenge/possession.rs`. C-P1 (70 lines of C) keeps two
phases as private helpers: the search over the cubes and the sort of
the candidates. C-P3's cursor advance is a helper.

## 7. Idioms

- C-P1's cube walk as nested `for` over `cubes_around_and_outside` and
  the props' `in_range` (the pattern of `subsystems::collision::
  cube_props`); the candidates as the fixed array of T2 with the count
  (no `Vec`, F-C1).
- C-P1's sort: an insertion sort by `Marker::actor_slot`'s actor index,
  kept as the C's (stable swaps; `sort_by_key` would give the same order
  for distinct indices, and the indices are distinct: kept explicit for
  the equivalence argument, or `sort_by_key` with that one-sentence
  argument).
- C-P3's cursor loop as the problem's control flow ("the next slot that
  is not the host's, wrapping"), argued equal in one sentence.
- The host compared by marker (`Option<MarkerId>`; the C compares the
  marker pointer, none never equals a candidate).
- The steering bit and the controller through `LifecycleFlags`
  (`set_player_driven`, `set_controller`), never raw bytes.

## 8. Names (ids N)

N6 `SPARKLE_ASSET`, `RANGE_MARGIN`. Player 2's controller index 1 and
the shoulder button 2 of `shoulder_button_hold_frames` (bt_input's
names; `PLAYER_TWO_PAD`, `SWITCH_BUTTON` as module constants), "just
pressed" = held one frame. The frame masks 3 (every fourth frame for
the search and the sparkles' phase). Glossary: "host", "candidate"
(`bottles_revenge.md` §8).

## 9. For the specification and the adapter

- Snapshot tests per function with a set-up actor array, markers and
  cube props (4a/4b stubs for the grid and the player sense).
- C-P1: cases with 0, 1, 2 and 12 candidates; one with a candidate in a
  respawn cycle; equal distances (the first found stays nearest: strict
  `<`); the 13th candidate's panic (F-C1) as its own entry.
- C-P3: the cursor on the host's slot, past the count, at 0; the button
  held one frame and longer.
- C-P4/C-P7: the call order of the sends and the link clear (the stub
  log of `send_message` and the link's state).
- C-P7: a reply of 1 (refused) and 0, although no receiver answers.

## 10. Considered and rejected

- A `Vec<MarkerId>` for the candidates: rejected (PORTING_GUIDE §6.2).
- One release function for C-P4's and C-P7's tails: rejected; their
  orders differ (bit, link, send against bit, send, link) and a
  receiver can observe the link (REVIEW_CRITERIA §5 "copies that
  differ").
- Keeping C-P6's sound switch and C-P8's asset as parameters: rejected,
  constant at every call site.

## 11. Open questions

None of this unit's own; it uses Q-63-1 (message names), Q-63-2
(`RELEASE_REQUEST`), Q-63-4 (bit 24) and F-C1 (`bottles_revenge.md`).

## 12. Checks

- [x] 8 of 8 functions in a contract row.
- [x] Declarations compile.
- [ ] Not checked: the live name of the particle manager's `add` and its
  arguments (s2 survey: `manager.add(capacity, rng)`; the porter takes
  4b's signature).
