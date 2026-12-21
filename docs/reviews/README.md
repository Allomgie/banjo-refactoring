# Code reviews

The graded state of the port's code, module by module, wave by wave. A
wave's review and rework are finished when every module of it reaches its
target grade with no bug open.

## Files

| File | What |
|---|---|
| `CRITERIA.md` | The yardstick: what is graded, the patterns, the scale, the sheet. |
| `TEMPLATE.md` | The form of a review sheet. |
| `inventory.tsv` | One row per module: wave, size, target, latest grade and findings, reviewed commit, sheet. The only hand-kept data. |
| `INDEX.md` | Generated from the TSV: progress per wave, a table per wave. Never edited. |
| `wave<w>/<module>/R<n>.md` | The review sheets of one module (`::` written as `.`, e.g. `wave3/bt_render.model/`), one per review; `R1` the first, later ones re-reviews. Never rewritten. |

Tools: `tools/review_view.py` writes the reduced read views a reviewer
reads; `tools/review_inventory.py` adds modules, recounts, writes
`INDEX.md`, lists stale reviews and checks the TSV against the sheets.

## The unit and the target

The unit is a module (`bt_render::model`: `model.rs` and `model/`), the
crate root counts as a module of its own. Each module has a target grade:
2.0 by default, lower (better) where a module is central to the code
above it, higher where little depends on its form. The author sets the
targets. A module is **done** when its latest grade is at or better than
its target and no bug is open; otherwise it needs **rework**, and a
re-review grades it again.

A review belongs to the commit it read. When a module's files change
after that commit, its review is **stale** (`review_inventory.py stale`)
and the grade stands only until the next review.

## A review

1. The coordinator writes the review views of the modules for the
   reviewed commit, outside the repository.
2. The reviewer, who is not the code's author, reads `CRITERIA.md` and the
   views, confirms findings in the original files, and writes one sheet per
   module into a staging directory outside the repository. Reviewers only
   read and write their sheets: no build, no test, no gate, no git. They
   never write into a checkout the porting uses.
3. The coordinator checks every bug and at least two majors per sheet at
   the source, copies the sheets here, enters grade, counts, commit, date
   and sheet in the TSV, regenerates `INDEX.md`, runs `check`, and commits
   while no integration of the porting runs.

A module with a porting unit pending (planned, not yet committed) is
reviewed after that unit lands; otherwise its review is stale at once.
