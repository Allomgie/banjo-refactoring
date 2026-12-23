# Reconciliation of wave 5a, part A (batches 1 to 3, 32 units)

Date: 2026-12-23. Commit of the sheets: `85e32609`. Brief:
`claude-workspace/reviews/briefs/wave5a_reconcile.md`. The code at each place
was read in the snapshot of that commit; nothing was run.

Result: 9 findings withdrawn (8 minor, 1 nit), 16 narrowed; one of the narrowed
ones went from a major to two minors (`honeycomb_energy.rs:268`). 10 file grades
and 5 module grades moved. No bug was withdrawn, and no major was withdrawn
whole.

## Rules applied

**When a statement of 5-0 `INTERFACE.md` counts as the author's decision.**
When it is the author's answer itself (the amendment of 2026-12-20 in §3.5),
answers a question the author has accepted (Q-5-2, Q-5-4, Q-5-6, Q-5-7), or
stands in a section marked "fixed" and applies one of the author's rules O1 to
O14. A coordination row without such a rule behind it does not count.

**The state number (5-0 §3.3, K2, "The state number", with O2).** It counts as
accepted: the section is headed "fixed", it applies O2, and the author has
answered the plan's questions since without touching it. Applied to all 32
units in the same way:

- covered: the wish for an enum in place of `AnimationIndex` constants for the
  actor's state number, and the complaint that a `match` on that number has a
  last arm that does nothing;
- not covered: constants of type `u32` (O2 asks for the newtype), a state read
  as `u32` and unwrapped or tested by guards, bare numbers, states declared
  twice, a phase field of the kind's own that is not the actor's state number
  (`nests.rs:211`), and variants;
- severity: where only the constants' type is left (`u32` instead of
  `AnimationIndex`, the names used everywhere), the finding is a minor. This is
  part C's rule, applied to all three parts.

No finding fell whole under this rule; five were narrowed.

**The narrow services trait (5-0 §3.5, amendment 2026-12-20).**

- A service method takes the name and the signature of the port item it stands
  for. Each finding on a service's types was held against the port item: where
  the port item has the criticised form, the clause falls; where the port item
  is typed and the service is not, the finding stays and the amendment supports
  it.
- One services trait for a family, the use of an existing one, and a bundle with
  a blanket implementation are the author's form. The complaint that a kind is
  bound by methods it does not call falls; the place of a trait or a method and
  a method declared twice stay.

**Regrading a file with one minor left:** 1.5, in every case.

## Comparison with part B

Compared with `RECONCILIATION_5a_B.md` after this part was first finished.

- State number: the same reading and the same limits; nothing to change.
- Narrow services trait: the same reading of signatures and bundles. Part B also
  drops "bound by methods it never calls" (`ice_key_vault_door.rs:69`,
  `bill_drill_boulder.rs:106`); this part had left it standing. Part B's reading
  is the better one, because that complaint is about a direct consequence of the
  accepted form. Changed here: `pickups/shared.rs:27` withdrawn (nothing else
  was left of it), `jinjo/shared.rs:29` narrowed to the place of the general
  methods.
- **One disagreement: 5-0 §5.2, row F1.** Part B uses the row as a decision for
  `targitzan_temple/statue_doors.rs:98` (the signature of `make_sliding`). This
  part does not count it for `door/build.rs:376` (the setters'
  `index: usize`). Reasons: the section says that it fixes home, owner and what
  the users plan against, and that the owner's plan gives the full signature;
  the row leaves the event record to the owner; no author's rule or answer
  stands behind the `index`; and the landed setters already differ from the row
  (`set_event` has other arguments, `set_event_delay` another name). Part B's
  narrowing changes no grade, so the two parts' grades agree with each other.

## Comparison with part C

`RECONCILIATION_5a_C.md` lowered four majors to minors, because only the
constants' type was left of them. The same rule here:

- `honeycomb_energy.rs:268` is split. The states (`:268`) are a minor by that
  rule. The variants (`:85`) are not covered by 5-0 §3.3, but do not carry a
  major on their own: they are three private constants, stored in one function
  and matched by name in one other. `footwear.rs:127` (part B) stays a major for
  reasons that are missing here: two sets in fields of the kind's own, told apart
  by bare numbers, and a setter that takes any number. Part C's list names
  `honeycomb_energy.rs:268` among the majors that stay; that no longer holds.
- The other seven majors of this part do not rest on the constants' type and
  stay: `inventory.rs:34`, `registry.rs:390`, `nests.rs:211`, `glowbo.rs:474`,
  `jinjo.rs:260`, `door/run.rs:176`, `door/build.rs:376`.

## Withdrawals

Units are written without the prefix `bt_game_content`.

| Unit | File:line | Old tag | Decision and source | File grade before | after |
|---|---|---|---|---:|---:|
| `collectibles.pickups` | `pickups/shared.rs:27` | minor | 5-0 §3.5, amendment 2026-12-20 | 2.0 | 1.5 |
| `collectibles.nests` | `nests/shared.rs:33` | minor | 5-0 §3.5, amendment 2026-12-20 | 2.0 | 1.5 |
| `collectibles.jiggy` | `jiggy/shared.rs:31` | minor | 5-0 §3.5, amendment 2026-12-20 | 2.0 | 1.5 |
| `collectibles.jinjo` | `jinjo/shared.rs:54` | nit | 5-0 §3.5, amendment 2026-12-20 | 2.0 | 1.5 |
| `collectibles.glowbo` | `glowbo/shared.rs:89` | minor | 5-0 §3.5, amendment 2026-12-20 | 2.0 | 1.0 |
| `collectibles.stop_n_swop` | `stop_n_swop.rs:58` | minor | 5-0 §3.5, amendment 2026-12-20 | 2.0 | 1.5 |
| `collectibles.doubloon` | `doubloon.rs:81` | minor | Q-5-4, `QUESTIONS_W4_W5.md` §E; 5-0 §3.2, §4.2 | 1.5 | 1.0 |
| `interactables.slab_door` | `slab_door.rs:27` | minor | Q-5-2; 5-0 §3.4 (K3) and the example in §3.3 | 2.0 | 1.5 |
| `interactables.door` | `door/mod.rs:206` | minor | 5-0 §4.1, T5, with O2 | 2.0 | 1.5 |

The grade of `jinjo/shared.rs` moves by the withdrawn nit and the narrowed
finding at 29 together: what gave that minor its weight was the dropped clause.

The tenth file grade that moved is `honeycomb_energy.rs`, 2.5 to 2.0, by a
narrowing alone.

Module grades that moved:

| Unit | before | after | Line-weighted |
|---|---:|---:|---|
| `collectibles.glowbo` | 2.5 | 2.0 | 2.21; `glowbo.rs` stays at 2.5, so the unit is still above its target |
| `collectibles.jinjo` | 2.5 | 2.0 | 2.18; `jinjo.rs` stays at 2.5, so the unit is still above its target. With `jinjo/shared.rs` at 2.0 it would be 2.29 and stay at 2.5 |
| `collectibles.honeycomb_energy` | 2.5 | 2.0 | 2.0; both files are at 2.0, so the unit reaches its target |
| `collectibles.doubloon` | 1.5 | 1.0 | 1.0 |
| `interactables.slab_door` | 2.0 | 1.5 | 1.5 |

## Narrowed

Severity unchanged unless stated; the grade too, except for `jinjo/shared.rs`
and `honeycomb_energy.rs` (above) and the files that also have a withdrawal.

| Unit | File:line, tag | What was dropped | Decision |
|---|---|---|---|
| `collectibles.pickups` | `pickups.rs:111` minor | enum wish, silent arm | 5-0 §3.3 |
| `collectibles.pickups` | `pickups/shared.rs:71` minor | `collected_count(category: i32)` | §3.5 amendment |
| `collectibles.cheato_page` | `cheato_page.rs:51` minor | enum wish, silent arm | 5-0 §3.3 |
| `collectibles.cheato_page` | `cheato_page.rs:97` minor | the category's cast | §3.5 amendment |
| `collectibles.honeycomb_energy` | `honeycomb_energy.rs:268` major to minor | enum wish and silent arms for the states; the variants are now a minor of their own at `:85` | 5-0 §3.3 |
| `collectibles.honeycomb_energy` | `honeycomb_energy/shared.rs:48` minor | `button_held` in place of `hold_frames` | §3.5 amendment |
| `collectibles.invisibility_pot` | `invisibility_pot.rs:45` minor | the enum as an alternative | 5-0 §3.3 |
| `collectibles.big_top_ticket` | `big_top_ticket.rs:84` nit | the shared accessor on the actor; a view of the kind's own instead | Q-5-4 |
| `collectibles.jiggy` | `jiggy/bits.rs:77` minor | silent arm | 5-0 §3.3 |
| `collectibles.jiggy` | `jiggy/shared.rs:63` minor | the two `&mut` parameters; the `bool` answer stays | §3.5 amendment |
| `collectibles.jinjo` | `jinjo.rs:826` minor | the service taking the category's type | §3.5 amendment |
| `collectibles.jinjo` | `jinjo/shared.rs:29` minor | kinds bound by, and test worlds implementing, methods they do not need; the methods' place stays | §3.5 amendment |
| `interactables.door` | `door/run.rs:176` major | silent rest arms on `DoorMotion` | 5-0 §4.1, T5 |
| `interactables.station_doors` | `station_doors.rs:389` minor | a params struct for the doors (N-1); the switches stay (N-3) | 5-0 §6, P1-16 |
| `interactables.van_door` | `van_door.rs:55` minor | the service taking a `TransformationMask` | §3.5 amendment |
| `interactables.weldar_door` | `weldar_door.rs:78` minor | the bundle `WashingMachineSwitchWorld` | §3.5 amendment |

## Units with no change

Only the `Reconciled:` line was added.

- No decision applies: `bt_game_content` (the root), `kind`,
  `collectibles.bean_seed`, `collectibles.dummy_jiggy`,
  `interactables.ggm_lobby_door`, `interactables.lobby_door`.
- A decision was checked; it supports the findings or does not cover them:
  `actor_ids`, `handlers`, `state`,
  `world.environments.grunty_industries.tannoy`, `bt_game_core.collectibles`,
  `collectibles`, `collectibles.empty_honeycomb`, `interactables`,
  `interactables.world_entry_doors`, `interactables.washer_door`.

## Decisions that touch the units but withdraw no finding

- 5-0 §4.1 T10 to T12 (O2): `CollectibleCategory`, `CollectibleRef`, `ItemId`
  as newtypes; supports the major at `inventory.rs:34`.
- P1-24 (5-0 §5.2): fixes the name `collected_state` and its value -1, 0, 1 at
  the service; the finding at `registry.rs:101` asks for the typed form inside
  and stays.
- 5-0 §3.7 (K6, P2-06): the code's literals are named constants; supports the
  major at `glowbo.rs:474`.
- O4: supports `jinjo.rs:260`, `jiggy.rs:191`, `empty_honeycomb.rs:112`.
- D1, P1-17, P3-19 (a neutral accessor, a private view named by meaning):
  support `washer_door.rs:245`.
- 5-0 §3.4 (K3): a bundle per module; supports `van_door.rs:22`.
- 5-0 §3.5 amendment ("not declared again"): supports `nests/shared.rs:23`.
- 5-0 §3.2 (R-zero): supports the bug at `world_entry_doors/opening.rs:494`.
- 5-0 §4.3 (T7, the home of actor ids is `bt_game_content::actor_ids`): supports
  `actor_ids.rs:1`; the nit at `map_setup.rs:58` asks for a home in the core for
  the ids the core itself needs and cannot import, and stays.
- Q-5-6 (handler tables as constants, a registry test): meets the note of the
  `handlers` sheet, not its nit.
- Q-5-7 (K7, `*_kinds()` lists): supports `interactables.rs:322` and
  `collectibles.rs:52` of the content.
- Q-5-10 (one `Content` struct): touches the note of the `state` sheet only.
- P1-07 (the tannoy's world): the unit follows it.
- 5-0 §6, N-5: `BarrierParams` is the planned form.

## Covered by a provisional decision

The findings are left as they are.

| Unit | File:line | Provisional decision | If the author confirms it |
|---|---|---|---|
| `bt_game_core.collectibles` | `collectibles.rs:691` minor | D-W5-22 (`i32` stays in the nine existing methods); in part | the clause on `collected_count` goes, the rest stays; file stays 2.0 |
| `bt_game_core.collectibles` | `inventory.rs:34` major | D-W5-22; in part (the trait's methods, not the inventory's own functions) | stays major, file stays 3.0 |
| `actor_ids` | `actor_ids.rs:1` nit | D-W5-89 (moves `LANDING_END_ACTOR` to `actor_ids`) | agrees with the finding; 1.0 once done |
| `collectibles.pickups` | `pickups.rs:62` minor | D-W5-96 (0x1D9 moves to `actor_ids`); in part | the names stay a finding; file stays 2.0 |
| `handlers` | `handlers.rs:13` nit | D-W5-59 (the places come from an allocation list) | withdrawn; file and module 1.5 to 1.0 |
| `interactables.washer_door` | `washer_door.rs:245` minor | D-W5-9 (the neutral accessor's name) | stays, the private view named by meaning is still missing; file stays 2.0 |

## Open questions that touch a finding

- **`OPEN_QUESTIONS_W5A.md` item 4, descriptors without their standard hooks.**
  No source settles it: 5-0 §3.3 says that a descriptor names its hooks, the
  standard ones as values of the core, but no answer accepts their absence and
  none announces a step that fills them. Left as they are:
  - `stop_n_swop/eggs.rs:289`, bug, file 3.0. If a later step fills the hooks,
    the bug falls and the file goes to 2.0; the module stays 2.0 (its
    correctness goes from 3.0 to 1.0). If descriptors must name them, it stays.
  - `jinjo/family_cutscene.rs:274`, minor, latent: the same answer; the file
    stays 2.0 either way.
  - `slab_door.rs:63`, nit: withdrawn if descriptors must name their standard
    hooks (this kind then has the right form); the file stays 1.5.
  - The missing `spawn` hooks noted in the sheets of `jiggy`, `jinjo`, `glowbo`
    and `stop_n_swop` are ungraded and would become findings.
- **Item 3, the local block read before a state was made.**
  `world_entry_doors/opening.rs:494`, bug, file 3.0, module 2.5. File and module
  go to 2.0 only if the author accepts the panic or the bug is fixed.
- **Item 5.** `door/run.rs:584`, minor, latent: a bug if a query reaches a door
  before its first update; the file would go from 2.5 to 3.0, the module
  (line-weighted 2.54) would stay at 2.5.
- **New: is the door event's `index` fixed (5-0 §5.2, row F1)?** See "Comparison
  with part B". The major at `door/build.rs:376` stays. If the author regards the
  row as fixed, what is left (the `opening: bool` beside it) is a minor:
  `build.rs` 2.5 to 2.0, module 2.5 to 2.0 (2.15).

## Not checked

`bt_core` and `bt_input` are not in the snapshot. Of the withdrawn finding at
`jiggy/shared.rs:31`, the answer of `FrameCounter::masked` was seen only at a
caller in the core (`kit/route.rs:884` compares it with a number); of
`honeycomb_energy/shared.rs:48`, the signature of `Controller::hold_frames` was
taken from the service's doc.
