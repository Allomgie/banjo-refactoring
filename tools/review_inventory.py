#!/usr/bin/env python3
"""The review inventory: docs/reviews/inventory.tsv and its generated index.

One row per module (the unit of review). The TSV is the only hand-kept
data; docs/reviews/INDEX.md is generated from it and never edited.

Columns:
  wave     wave that ported the module (1, 2, 3, 4, 5a, …)
  module   Rust path, e.g. bt_core::math
  path     the module below the repository without `.rs`: its file `<path>.rs`
           and its directory `<path>/`, whichever exist (the crate root: lib.rs)
  files    source files with a review view (test-only files not counted)
  lines    lines of those files
  view     lines of their review views (what a reviewer reads)
  target   target grade (default 2.0; set lower or higher per module)
  grade    module grade of the latest review, empty if none
  split    "correctness x / naturalness y" when they differ, else empty
  bug major minor nit   finding counts of the latest review
  commit   port commit the latest review read
  date     date of the latest review
  sheet    the latest sheet, docs/reviews/wave<w>/<module>/R<n>.md, `::` as `.`

Status (derived, not stored): open (no grade); done (grade <= target and
no bug); rework (otherwise); stale (files changed since the reviewed
commit: `stale` and `index --git` ask git).

usage:
  review_inventory.py add --wave W PATH...   add modules (crates/<c>/src/<m>)
  review_inventory.py refresh                recount files, lines, view
  review_inventory.py index [--git]          write docs/reviews/INDEX.md
  review_inventory.py stale                  list reviewed modules changed since
  review_inventory.py check                  validate the TSV against the sheets
Run from the repository root.
"""
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from review_view import is_test_file, sources, view  # noqa: E402

TSV = "docs/reviews/inventory.tsv"
INDEX = "docs/reviews/INDEX.md"
COLS = ["wave", "module", "path", "files", "lines", "view", "target", "grade", "split",
        "bug", "major", "minor", "nit", "commit", "date", "sheet"]
GRADES = {f"{g / 2:.1f}" for g in range(2, 13)}
BAR = 30


def load():
    if not os.path.exists(TSV):
        return []
    lines = open(TSV, encoding="utf-8").read().splitlines()
    if not lines or lines[0].split("\t") != COLS:
        sys.exit(f"{TSV}: header is not {COLS}")
    return [dict(zip(COLS, l.split("\t"))) for l in lines[1:] if l.strip()]


def save(rows):
    rows.sort(key=lambda r: (wave_key(r["wave"]), r["module"]))
    with open(TSV, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\t".join(COLS) + "\n")
        for r in rows:
            fh.write("\t".join(r.get(c, "") for c in COLS) + "\n")


def wave_key(w):
    digits = "".join(ch for ch in w if ch.isdigit())
    return (int(digits or 0), w)


def module_name(path):
    p = path.replace(os.sep, "/")
    crate = p.split("/")[1].replace("-", "_")
    rest = p.split("/src/", 1)[1] if "/src/" in p else ""
    rest = rest[:-3] if rest.endswith(".rs") else rest
    if rest in ("", "lib", "main"):
        return crate
    return crate + "::" + rest.replace("/mod", "").replace("/", "::")


def parts(path):
    """A module's sources: `x.rs` and the directory `x/` beside it, or a lone file."""
    stem = path[:-3] if path.endswith(".rs") else path
    return [p for p in (stem + ".rs", stem) if os.path.exists(p)]


def count(path):
    files = lines = kept = 0
    for rel in sources(".", parts(path)):
        if is_test_file(rel):
            continue
        src = open(rel, encoding="utf-8").read().split("\n")
        if src and src[-1] == "":
            src.pop()
        files += 1
        lines += len(src)
        kept += len(view(src)[0])
    return str(files), str(lines), str(kept)


def status(r):
    if not r["grade"]:
        return "open"
    if float(r["grade"]) <= float(r["target"] or "2.0") and r["bug"] in ("", "0"):
        return "done"
    return "rework"


def changed_since(r):
    if not r["commit"]:
        return False
    res = subprocess.run(["git", "diff", "--quiet", r["commit"], "HEAD", "--"] + parts(r["path"]))
    return res.returncode != 0


def bar(part, whole):
    share = part / whole if whole else 0.0
    filled = round(share * BAR)
    return f"`{'#' * filled}{'-' * (BAR - filled)}` {100 * share:.0f} %"


def cmd_add(args):
    if len(args) < 3 or args[0] != "--wave":
        sys.exit(__doc__)
    wave, paths = args[1], args[2:]
    rows = load()
    known = {r["module"] for r in rows}
    for p in paths:
        name = module_name(p)
        if name in known:
            print("already listed:", name)
            continue
        files, lines, kept = count(p)
        rows.append(dict(zip(COLS, [wave, name, p, files, lines, kept, "2.0"] + [""] * 9)))
        known.add(name)
    save(rows)


def cmd_refresh(_):
    rows = load()
    for r in rows:
        r["files"], r["lines"], r["view"] = count(r["path"])
    save(rows)


def cmd_index(args):
    use_git = "--git" in args
    rows = load()
    waves = sorted({r["wave"] for r in rows}, key=wave_key)
    out = ["# Review inventory", "",
           "Generated by `tools/review_inventory.py index` from `inventory.tsv`; do not edit.",
           "A module is **done** when its grade reaches its target and no bug is open; the",
           "bars weigh modules by the lines a reviewer reads (review views).", ""]
    out += ["| Wave | Modules | Reviewed | Done |", "|---|---:|---|---|"]
    for w in waves:
        rs = [r for r in rows if r["wave"] == w]
        tot = sum(int(r["view"]) for r in rs)
        rev = sum(int(r["view"]) for r in rs if status(r) != "open")
        done = sum(int(r["view"]) for r in rs if status(r) == "done")
        out.append(f"| {w} | {len(rs)} | {bar(rev, tot)} | {bar(done, tot)} |")
    for w in waves:
        out += ["", f"## Wave {w}", "",
                "| Module | View lines | Target | Grade | B/Ma/Mi/N | Status | Sheet |",
                "|---|---:|---:|---:|---|---|---|"]
        for r in (r for r in rows if r["wave"] == w):
            st = status(r)
            if use_git and st != "open" and changed_since(r):
                st += ", stale"
            counts = "/".join(r[k] or "-" for k in ("bug", "major", "minor", "nit")) if r["grade"] else ""
            sheet = f"[{os.path.basename(r['sheet'])}]({os.path.relpath(r['sheet'], 'docs/reviews')})" if r["sheet"] else ""
            grade = r["grade"] + (f" ({r['split']})" if r["split"] else "")
            out.append(f"| `{r['module']}` | {r['view']} | {r['target']} | {grade} | {counts} | {st} | {sheet} |")
    with open(INDEX, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(out) + "\n")
    print(f"{INDEX}: {len(rows)} modules, {len(waves)} waves")


def cmd_stale(_):
    for r in load():
        if r["grade"] and changed_since(r):
            print(f"{r['module']}\treviewed at {r['commit']}\t{r['sheet']}")


def cmd_check(_):
    rows, problems, seen = load(), [], set()
    for r in rows:
        m = r["module"]
        if m in seen:
            problems.append(f"{m}: listed twice")
        seen.add(m)
        if not parts(r["path"]):
            problems.append(f"{m}: path {r['path']} does not exist")
        if r["target"] not in GRADES:
            problems.append(f"{m}: target {r['target']!r} is not a grade")
        if r["grade"]:
            if r["grade"] not in GRADES:
                problems.append(f"{m}: grade {r['grade']!r} is not a grade")
            for k in ("bug", "major", "minor", "nit"):
                if not r[k].isdigit():
                    problems.append(f"{m}: {k} count {r[k]!r}")
            if not (r["commit"] and r["date"] and r["sheet"]):
                problems.append(f"{m}: graded without commit, date or sheet")
            elif not os.path.exists(r["sheet"]):
                problems.append(f"{m}: sheet {r['sheet']} missing")
    print("\n".join(problems) or f"{len(rows)} modules, 0 problems")
    return 1 if problems else 0


def main(argv):
    cmds = {"add": cmd_add, "refresh": cmd_refresh, "index": cmd_index,
            "stale": cmd_stale, "check": cmd_check}
    if not argv or argv[0] not in cmds:
        sys.exit(__doc__)
    sys.exit(cmds[argv[0]](argv[1:]) or 0)


if __name__ == "__main__":
    main(sys.argv[1:])
