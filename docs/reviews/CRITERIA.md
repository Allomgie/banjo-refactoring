# Review criteria (core edition)

The yardstick for the code reviews of this directory. It is the working
edition of the full criteria, which were written down on 2026-11-12 from
the third review of wave 3 and keep the long list of examples; this
edition keeps the rules, the tests and one example each. Examples name
places as they stood in wave 3; they may have been reworked since.

A reviewer reads this file once, then the modules of their brief.

## 1. Scope

- **Graded:** Rust code of the ported crates, file by file, as it stands
  at the reviewed commit, whole, not as a diff.
- **Not graded:** documentation of any kind, tests and their support
  (modules declared under `#[cfg(test)]`), adapters, specs,
  mapping, reports, Python tools. The module doc (`//!`) is read because it
  states the deliberate decisions. A comment the code contradicts is
  reported as a correctness hint.
- **The bar:** highest-quality code that uses what Rust offers. "It passes
  the oracle" is the entry ticket, not the grade.

## 2. Fixed, not criticised

From `docs/RULES.md` and `docs/PORTING_GUIDE.md`. A finding that asks to
break one of these is wrong; a finding that shows one *is* broken is at
least `major`.

| Fixed | Rule | For the review |
|---|---|---|
| Float order and grouping; no `mul_add`, no `f64` | R-4.5a | Odd float expressions are deliberate. |
| Explicit wraps (`wrapping_*`, `as i16`); float to int via `truncate_to_i32/u32` | R-4.5, R-4.5b | Wrap chains are no smell; a bare float `as` cast is a finding. |
| Store order where a trap between stores is observable | GUIDE §6.1 | See §5. |
| Fixed capacities as named constants, full-buffer behaviour kept | R-4.11 | No growing `Vec`. |
| Iteration and call order; no `HashMap`/`HashSet` iteration in game logic | R-4.10 | A rewrite must keep the order. |
| No `static mut`; globals are struct fields | R-4.1 | |
| No `unsafe` in `bt_core`, `bt_render`, the game crates | R-4.2 | |
| `#[doc(alias = "func_…")]` on every ported item | R-5.2 | Required, not noise. |
| `func_…`, `D_…`, `unk…`, offsets never in identifiers | R-5.1 | A finding where they appear. |
| No ROM data as literals | R-1.10 | A written-out table of game values is a violation. |
| Functions without a caller are ported | GUIDE §6.6 | Not dead code. |
| Duplicates merged, differing copies separate | GUIDE §6.7 | "Near copies" only if shown equal or cleanly parameterisable. |
| One entry point per original function | GUIDE §6.8 | "Inline into the caller" is invalid for an entry point. |
| Environment traits for code not ported yet | GUIDE §5 | Judge their shape, not their existence. |
| All-`pub` state structs the oracle adapters read and write | standing concession | Not reported as such. |

Everything else is open: typing of state, control flow, helpers, names,
API shape, visibility.

**Decisions of the author** fix further forms (for example: module APIs
return values, `bt_core::math` keeps its out-parameters). A decision the
code's module doc states is respected like a rule. The rest are recorded
in the wave's decision catalogues, which a reviewer does not read: at the
end of a wave, one reconciliation pass holds every finding against them
(§9a).

## 3. Criteria, in order of weight

1. **Naturalness.** Would an experienced Rust developer, given the
   behaviour, have written this by hand, or does it read as C with Rust
   syntax, decompiler output or generated text?
2. **Use of Rust.** Does the compiler check what it can: enums and
   newtypes for closed sets, `Option`/`Result`, exhaustive `match`, `bool`
   flags, iterators and slices, ownership and visibility that protect
   invariants, generics where they remove duplication?
3. **Correctness** (a cap, §7). Only what can be shown, with the trigger:
   wrong logic, off-by-one, unintended overflow or panic, wrong wrap, a
   breakable invariant, a check that cannot fail. A suspected deviation is
   checked in the decomp before it is reported; an intended, documented
   difference is no bug.
4. **Proportion.** Too much: an abstraction with one user, a wrapper that
   adds nothing. Too little: a 300-line function, 13 arguments, one block
   six times.

## 4. Catalogue of patterns

Each with its test, one example and the aim. 4.1 to 4.5 decide most
grades.

| # | Pattern | Test | Example (wave 3) | Aim |
|---|---|---|---|---|
| 4.1 | Types declared, then bypassed | A name for the value exists; the code writes the number. | `SourceState::PLAYING` defined, `set_state(2)` called. | The name everywhere; weighs more than its size. |
| 4.2 | Closed sets and flags as integers | An integer holds a few known values or zero/non-zero; a `match` needs `_ => {}`. | Five emitter modes as `u8`, each consumer with a silent `_ => {}`. | Enum with exhaustive `match`; `bool`; typed bit sets. |
| 4.3 | Sentinels where `Option` fits | -1, 0, 0xFF mean "none" and callers test it. | `find_first/find_next` return 0 for none though `LightId` exists. | `Option<Id>` inside; the entry point may convert at the door; an iterator for find-first/next. |
| 4.4 | Out-parameters for values | A `Copy` result written through `&mut`, nothing observable between stores. | `position(id, &mut Vec3)` with ~25 "default, then `&mut`" call sites. | Return the value (exception §5). |
| 4.5 | Copies and oversized functions | A block written three times; a function over ~80–100 lines with phases; more than ~7 arguments. | `run_script`: 475 lines, 52 bare opcodes. | One helper per repeated block; phases as private functions; travelling collaborators as one struct. |
| 4.6 | Decompiler-shaped control flow | Flag variables, `loop`/`break` chains, manual counters, a scratch variable with three meanings. | A `loop` with two `break`s equivalent to `find`. | The problem's control flow; equivalence argued in one sentence. |
| 4.7 | Raw layout in game code | Hex offsets and byte arithmetic outside the parsing layer. | ~120 offsets over 36 handlers. | One typed view per record (R-4.8). |
| 4.8 | Names | Position, order or type instead of meaning. | `value2`, `flag_a`, `velocity_a/_b`. | A name the module doc could use in a sentence. |
| 4.9 | Disguised unions, parallel arrays | One field, several meanings by mode; arrays coupled by index. | Music aux tracks as three parallel arrays with two sentinels. | Enum with payload; a struct per element. |
| 4.10 | Types at the seams | One concept in several types with hand conversions. | A colour as `IntRgb`, `IntVec3`, `[i32; 3]`, `[u32; 3]`. | One type per concept; `From` where two are needed. |
| 4.11 | Visibility and invariants | Coupled fields `pub`; checked constructor beside public fields. | `SegmentAddress`. | Private fields behind the methods that keep the invariant. |
| 4.12 | Needless work | `clone()` before `&self`, a `Vec` for seven floats, re-parsing per call. | `to_bytes` then `parse` to set one bit. | Usually `minor`. |
| 4.13 | Bytes kept only for the oracle | Padding or unread fields in domain structs. | `Particle::padding`. | Once per review, as a question for the author. |

The catalogue is not closed: a new pattern is reported like any finding,
marked `new pattern`, and counts for the grade.

## 5. When the C shape is right

Know these before calling something transliterated.

- **Trap order.** A float-to-int conversion out of range stops the
  console. If the original stores between two conversions, those stores
  are observable and the port keeps store-by-store order (and maybe an
  out-parameter). Test: is there a trapping operation *between* the
  stores? If not, the exception does not apply.
- **Values outside the closed set.** If the ROM or a caller can deliver a
  value outside the known set and the original reacts defined (a
  `default:`), an enum must not hide that state: a newtype with
  associated constants, or an enum whose conversion says what happens to
  other values.
- **The entry point's own signature.** A ported function may keep integer
  parameters at the door; the typed form starts behind it.
- **The original's removal and iteration semantics.** `swap_remove` in a
  `while index < len` loop is "move the last into the gap", not `retain`.
- **Copies that differ.** Handlers that differ in one branch stay separate
  if a parameter would hide the difference; the shared part is a helper.
- **Faithful dead code.** A branch that cannot run in the original either
  is ported, and says so.

## 6. Severity

| Severity | Meaning |
|---|---|
| `bug` | Wrong behaviour that can be shown, with the trigger; also harness defects that can hide a port bug. |
| `major` | A structural or naturalness problem of a whole file, type or API. |
| `minor` | Local: one function, field or call pattern. |
| `nit` | Cosmetic; at most three per file. |

A recurring pattern is reported once with all its places, at the severity
of its reach. Latent defects (a panic or overflow on a state the game
presumably never builds) are `minor`, marked `latent`, with the state. A
finding not fully confirmed is marked `unconfirmed` with what is missing.

## 7. The grade

German school scale in steps of 0.5; for the code, not the docs.

| Grade | Meaning | Anchors (wave 3, before rework) |
|---|---|---|
| 1.0 | Exemplary; nothing to say. Also module-declaration files. | `gfx/combine.rs`, `bt-core/src/math/float.rs` |
| 1.5 | Exemplary with a remark or two (nits, one small minor). | `camera/aspect.rs`, `gfx/render_state.rs` |
| 2.0 | Good Rust; minors only. | `engine/cseq.rs`, `camera/view.rs` |
| 2.5 | Good, with one structural leftover. | `model/draw.rs`, `gfx/split_screen.rs` |
| 3.0 | Works and reads, clearly below what Rust offers. | `engine/seqplayer.rs`, `effects/transition.rs` |
| 3.5 | Large parts C-shaped; the central type or function is the C one. | `sfx.rs`, `lighting/light_list.rs` |
| 4.0 | Mostly transliterated C or generated code. | |
| 5.0+ | Needs a rewrite, or serious behavioural bugs. | |

Rails:

- No major, no bug: 2.0 or better, by number and weight of the minors.
- One major: 2.5; 3.0 if it is the file's central type or API.
- Two majors: 3.0; 3.5 if they are the file's core; 2.5 if both are of
  limited reach in a large, otherwise clean file.
- Three or more majors: 3.5 or worse.
- A shown bug caps the grade at 2.5; at 3.0 if it changes game behaviour
  or weakens the oracle; 5.0 or worse for a serious behavioural bug the
  gate should have caught.
- A broken rule of §2 counts as a major.
- Size is neither excuse nor charge.
- Criteria that pull apart: give the grade and the split in one line
  ("correctness 1.5, naturalness 3.0"). Undecided between two grades: give
  the range and the finding it hangs on. A file that cannot be judged
  (generated, a declaration table, no decompiled C): say so, or grade with
  the limitation stated.
- A shape inherited from a neighbour is recorded at the source; the
  dependent file refers to it.

**The module grade** is the line-weighted grade of its files (view lines),
rounded to 0.5, with the split stated when correctness and naturalness
differ. It describes the unit; whether the unit is done is decided by its
**worst file grade** against the unit's target, so that an average cannot
hide a bad file.

## 8. How a review is done

1. **Read every file of the module in full**, in its review view
   (`tools/review_view.py`): code and module doc, every line prefixed with
   its line number in the original file. Item docs, comments, blank lines
   and test blocks are left out. A file not read in full gets no grade.
2. **Confirm before reporting.** Read the definition a finding relies on;
   read the original file at the place before a `bug` or `major` (the item
   doc there may state a §5 reason); check the decomp for a suspected
   deviation.
3. **Few substantial findings over many nits**; group a recurring pattern.
4. **Honest both ways.** Good code gets a good grade with a short reason;
   no invented criticism, nothing softened because the tests pass.
5. **Read-only.** The reviewer writes only their review sheet. No build,
   no test, no gate, no git, no ROM.
6. **Independent.** The reviewer is not the author of the code.
7. **Checked by the coordinator:** every `bug` and at least two `major`
   per review at the source before the grade enters the inventory.

Per file, the questions: every bare number named? (4.1) every integer a
closed set, flag or sentinel, every `_ =>` swallowing what? (4.2, 4.3)
every `&mut` output a return value? (4.4) a block three times, a function
over ~100 lines or ~7 arguments? (4.5) the problem's control flow? (4.6)
offsets outside parsing? (4.7) names by meaning? (4.8) one field, two
meanings? (4.9) one concept, several types? (4.10) an invariant breakable
through `pub`? (4.11) needless work? (4.12) a panic, overflow or endless
loop on an allowed input, and is it the original's? a rule of §2 broken?

## 9. The review sheet

One sheet per module and review, `docs/reviews/wave<w>/<module>/R<n>.md`
(`::` written as `.`: `wave3/bt_render.model/R1.md`), in this form (template: `docs/reviews/TEMPLATE.md`):

The tools read the sheet, so its lines keep their form: `<path>` is the
file's path in the repository (`crates/bt-core/src/math/vec3.rs`), a grade
is `x.x`, a range `x.x to y.y`, or `n/a` for a file that cannot be judged.

```
### <path>
Grade: <x.x>   Lines: <view lines>
Good: <one or two concrete lines>
- [bug|major|minor|nit] `<path>:<line>` <what is wrong>.
  Why: <why it matters>. Direction: <the better form, short>.
(or "Findings: none")
```

Then the module grade with its one-line reason, the counts per severity,
and, apart from the grade, "Notes for the author": architecture,
verification gaps, a fixed rule that costs readability, anything that
looks like ROM content, decomp text or assembly in the repository (at the
top, whatever the grade), and praise worth copying.

## 9a. Reconciliation with the wave's decisions

After all sheets of a wave are written and before they enter the
repository, one pass reads the wave's decision catalogues and every
finding of its sheets. A finding that asks for what a decision of the
author rules out is withdrawn, not deleted: its tag becomes
`[withdrawn: <decision id>]`, which the tools do not count, and the file's
grade is set again by §7 with one line of reason. The sheet's header gets
`Reconciled: <date>, <sources>`. The pass also lists its changes per wave
(finding, decision, grade before and after).

## 10. Re-review after a rework

- Grade the files as they stand at the reviewed commit, whole, by §7.
- Go through the earlier sheet's findings one by one: fixed, fixed
  differently (how), deliberately left (a §5 reason or an author's
  decision, written down), or missed.
- Look for what the rework introduced: an enum that drops a value the
  original handles, a helper that changes store or RNG order, a new
  abstraction with one user.
- A later reviewer who disagrees with an earlier grade says so with the
  reason; the earlier sheet stays as it is.

## 11. Runner and tool code

Ordinary high standards for Rust; §2 does not apply. Also ask: can a spec
mistake pass silently or panic at case time instead of failing at load
time with a message? Can the harness hide a port bug (message-substring
classification, a panic hook not restored, anything that makes "equal"
easier to reach)? Those are `bug` even if no gate is affected today.

## 12. Changes

The criteria are a working agreement. Change them when a review shows
they are wrong or incomplete, and record it here.

| Date | Change |
|---|---|
| 2026-11-12 | Full criteria, from the third review of wave 3. |
| 2026-12-19 | Core edition for the review inventory: review views, module grade, sheet path. |
| 2026-12-21 | A unit is done by its worst file grade; the sheet's lines are read by the tools. |
| 2026-12-22 | Decisions of the author (§2) and the reconciliation pass per wave (§9a). |
| 2026-12-22 | Units of a split module (nested and root-only units, README); test support declared under `#[cfg(test)]` is not graded (§1). |
