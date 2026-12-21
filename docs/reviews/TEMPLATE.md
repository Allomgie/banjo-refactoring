# Review R<n>: `<module>` (wave <w>)

Commit: `<port commit read>`   Date: <yyyy-mm-dd>   Reviewer: <model or person>
Criteria: `docs/reviews/CRITERIA.md`   Earlier sheet: <R<n-1>.md or none>

**Module grade: <x.x>** (<split if correctness and naturalness differ>)
<one line: why this grade>
Findings: <b> bug, <ma> major, <mi> minor, <n> nit. Target: <t>.

<If anything looks like ROM content, decomp text or assembly in the
repository, say so here, first.>

## Files

Worst grade first.

| File | Grade | View lines | B | Ma | Mi | N |
|---|---:|---:|---:|---:|---:|---:|

### <path in the repository, e.g. crates/bt-core/src/math/vec3.rs>
Grade: <x.x, or x.x to y.y, or n/a>   Lines: <view lines>
Good: <one or two concrete lines>
- [bug|major|minor|nit] `<path>:<line>` <what is wrong>.
  Why: <why it matters>. Direction: <the better form, short>.

## Earlier findings (re-review only)

| Finding (R<n-1>) | Now |
|---|---|
| `<path>:<line>` <short> | fixed / fixed differently: … / left: <reason> / missed |

## Across the module

Recurring patterns, what to fix first, new patterns (with test question
and one example, as a proposal for the catalogue).

## Notes for the author

Not graded: architecture, verification gaps, a fixed rule that costs
readability, praise worth copying.
