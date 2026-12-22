# Code reviews

The graded state of the port's code, file by file, unit by unit, wave by
wave. A wave's review and rework are finished when every unit of it
reaches its target grade with no bug open.

## Files

| File | What |
|---|---|
| `CRITERIA.md` | The yardstick: what is graded, the patterns, the scale, the sheet. |
| `TEMPLATE.md` | The form of a review sheet. |
| `inventory.tsv` | One row per unit: wave, size, target, the latest sheet and what it says (grade, worst file grade, findings, reviewed commit). |
| `files.tsv` | One row per Rust file of every unit, with its grade and findings from the latest sheet. Generated. |
| `INDEX.md` | Progress per wave and a table per wave. Generated. |
| `wave<w>/<module>/R<n>.md` | The review sheets of one unit (`::` written as `.`, e.g. `wave3/bt_render.model/`), one per review; `R1` the first, later ones re-reviews. Never rewritten. |

Hand-kept in `inventory.tsv` are only wave, module, path, target and
sheet. `tools/review_inventory.py all` fills the rest from the sources and
the sheets, writes `files.tsv` and `INDEX.md`, and checks that every file
of a reviewed unit has its grade. `tools/review_view.py` writes the
reduced read views a reviewer reads.

## The unit and the target

Every Rust file is graded on its own, in the sheet of its unit. The unit
is a crate's top-level module (`bt_render::model`: `model.rs` and
`model/`); the crate root is a unit of its own. A large module is split:
its submodules become units of their own (`bt_game_core::actors::player`
holds `…::player::states::drone`), the files of a nested unit belong to
it alone, and a unit whose path ends
in `.rs` is that file alone (root only), its submodules being units of
their own or of a later wave. Test support gets no grade: files that only
hold tests and every module its parent declares under `#[cfg(test)]`
(`#[cfg(test)] mod probe;`); a sheet may list such a file with `n/a`.
Each unit has a target
grade: 2.0 by default, better where a unit is central to the code above
it, 2.5 where little depends on its form. The author sets the targets. A
unit is **done** when its worst file grade is at or better than its
target and no bug is open; otherwise it needs **rework**, and a re-review
grades it again. The unit grade (line-weighted over its files) describes
the unit; it does not decide.

A review belongs to the commit it read. When a unit's files change after
that commit, its review is **stale** (`review_inventory.py stale`) and the
grades stand only until the next review.

## A review

1. The coordinator writes the review views of the units for the reviewed
   commit, outside the repository.
2. The reviewer, who is not the code's author, reads `CRITERIA.md` and the
   views, confirms findings in the original files, and writes one sheet per
   unit into a staging directory outside the repository. Reviewers only
   read and write their sheets: no build, no test, no gate, no git. They
   never write into a checkout the porting uses.
3. The coordinator checks every bug and at least two majors per sheet at
   the source.
4. When all sheets of a wave are written, one reconciliation pass holds
   their findings against the wave's decision catalogues (CRITERIA §9a):
   a finding a decision of the author rules out becomes
   `[withdrawn: <id>]` and the file's grade is set again. Its list of
   changes is `wave<w>/RECONCILIATION.md`; a large wave split among
   several passes has one list per pass (`RECONCILIATION_<part>.md`).
5. The coordinator copies the sheets here, sets them in `inventory.tsv`,
   runs `review_inventory.py all`, and commits while no integration of the
   porting runs. From then on a sheet is not rewritten.

A unit with a porting unit pending (planned, not yet committed) is
reviewed after that unit lands; otherwise its review is stale at once.
