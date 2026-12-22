#!/usr/bin/env python3
"""Reduced read views of Rust sources for the code reviews (docs/reviews/).

A reviewer grades the code, not the docs or the tests (REVIEW_CRITERIA §1,
§7). This tool writes, per source file, a view that keeps what the grade
needs and drops what it does not:

- kept: code, attributes (the `#[doc(alias)]` lines are a project rule),
  and the module doc (`//!`), which states the deliberate decisions;
- dropped: item docs (`///`), whole-line comments (`//`), trailing
  comments where the code before them holds no quote, blank lines;
- replaced by one marker line: a top-level `#[cfg(test)] mod … { … }`
  block (rustfmt puts its closing brace alone in column 0);
- no view at all: files that only hold tests or their support (`tests.rs`,
  `*_tests.rs`, `test_*.rs`, `*_test_world.rs`, anything below a `tests/`
  directory, and every module its parent declares under `#[cfg(test)]`,
  with what lies below it); MANIFEST lists them with 0 kept.

Every kept line starts with its line number in the original file and `|`,
so findings cite `file:line` of the real file. The reviewer reads the
original at a place before reporting a bug or major there (§9.3).

usage: review_view.py OUT_DIR PATH... [--root REPO]
  PATH: files or directories below the repository (crates/bt-core/src/…).
  Writes OUT_DIR/<path>.view and OUT_DIR/MANIFEST.tsv (path, original
  lines, kept lines, test lines dropped, original bytes, view bytes).
"""
import os
import re
import sys

TEST_MOD = re.compile(r"^(pub(\([\w:]+\))? )?mod \w+ *\{\s*$")
TEST_FN = re.compile(r"^\s*#\[(test|should_panic)")
MOD_DECL = re.compile(r"^\s*(#\[cfg\(test\)\]\s*)?(?:pub(?:\([\w:]+\))? )?mod (\w+)\s*;")


def strip_trailing(line):
    """Drop a trailing `// …` when the code before it has no quote."""
    i = line.find("//")
    if i <= 0:
        return line
    head = line[:i]
    if '"' in head or "'" in head or not head.strip():
        return line
    return head.rstrip()


def view(lines):
    out, tests_dropped, i, n = [], 0, 0, len(lines)
    while i < n:
        raw = lines[i]
        s = raw.strip()
        k = i + 1
        while raw.startswith("#[cfg(test)]") and k < n and lines[k].startswith("#["):
            k += 1
        if raw.startswith("#[cfg(test)]") and k < n and TEST_MOD.match(lines[k]):
            j = k + 1
            while j < n and lines[j] != "}":
                j += 1
            block = lines[i:j + 1]
            fns = sum(1 for b in block if TEST_FN.match(b))
            out.append(f"{i + 1}|// [tests omitted: lines {i + 1}-{j + 1}, {fns} test fns]")
            tests_dropped += len(block)
            i = j + 1
            continue
        if not s or (s.startswith("//") and not s.startswith("//!")):
            i += 1
            continue
        out.append(f"{i + 1}|{strip_trailing(raw.rstrip())}")
        i += 1
    return out, tests_dropped


def parent_files(rel):
    """The module name of the file `rel` and the files that may declare it:
    `a/x.rs` and `a/x/mod.rs` are declared in `a.rs` or `a/mod.rs`, a file
    directly below `src/` in `lib.rs` or `main.rs`; a crate root has none."""
    parts = rel.replace(os.sep, "/").split("/")
    name, d = parts[-1][:-3], parts[:-1]
    if name == "mod" and d:
        name, d = d[-1], d[:-1]
    if not d or (d[-1] == "src" and name in ("lib", "main")):
        return name, []
    base = "/".join(d)
    if d[-1] == "src":
        return name, [base + "/lib.rs", base + "/main.rs"]
    return name, [base + ".rs", base + "/mod.rs"]


def declared_for_tests(root, rel):
    """True when the parent declares the module of `rel` under `#[cfg(test)]`
    (`#[cfg(test)] mod probe;`), or the parent is itself such a module."""
    name, candidates = parent_files(rel)
    for c in candidates:
        full = os.path.join(root, c)
        if not os.path.isfile(full):
            continue
        lines = open(full, encoding="utf-8").read().split("\n")
        for i, line in enumerate(lines):
            m = MOD_DECL.match(line)
            if not m or m[2] != name:
                continue
            if m[1]:
                return True
            k = i - 1
            while k >= 0 and lines[k].strip().startswith("#["):
                if lines[k].strip().startswith("#[cfg(test)]"):
                    return True
                k -= 1
        return declared_for_tests(root, c)
    return False


def is_test_file(rel, root="."):
    """A file that only holds tests or their support (`#[cfg(test)] mod tests;`,
    `mod test_world;` elsewhere, or any module declared under `#[cfg(test)]`):
    no view."""
    parts = rel.replace(os.sep, "/").split("/")
    name = parts[-1]
    return (name == "tests.rs" or name.endswith("_tests.rs") or name.startswith("test_")
            or name.endswith("_test_world.rs")
            or "tests" in parts[:-1]
            or declared_for_tests(root, rel))


def sources(root, paths):
    for p in paths:
        full = os.path.join(root, p)
        if os.path.isfile(full):
            yield p
            continue
        for dp, dn, fn in os.walk(full):
            dn[:] = sorted(d for d in dn if d != "target")
            for f in sorted(fn):
                if f.endswith(".rs"):
                    yield os.path.relpath(os.path.join(dp, f), root)


def main(argv):
    root = "."
    if "--root" in argv:
        k = argv.index("--root")
        root = argv[k + 1]
        del argv[k:k + 2]
    if len(argv) < 2:
        sys.exit(__doc__)
    out_dir, paths = argv[0], argv[1:]
    rows = []
    for rel in sources(root, paths):
        text = open(os.path.join(root, rel), encoding="utf-8").read()
        lines = text.split("\n")
        if lines and lines[-1] == "":
            lines.pop()
        if is_test_file(rel, root):
            rows.append((rel, len(lines), 0, len(lines), len(text.encode()), 0))
            continue
        kept, tests = view(lines)
        body = "\n".join(kept) + "\n"
        dest = os.path.join(out_dir, rel + ".view")
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        with open(dest, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(body)
        rows.append((rel, len(lines), len(kept), tests, len(text.encode()), len(body.encode())))
    with open(os.path.join(out_dir, "MANIFEST.tsv"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("path\tlines\tkept\ttest_lines\tbytes\tview_bytes\n")
        for r in rows:
            fh.write("\t".join(map(str, r)) + "\n")
    tl, tk, tb, tv = (sum(r[k] for r in rows) for k in (1, 2, 4, 5))
    print(f"{len(rows)} files: lines {tl} -> {tk} ({100 * (tl - tk) / max(tl, 1):.1f} % less), "
          f"bytes {tb} -> {tv} ({100 * (tb - tv) / max(tb, 1):.1f} % less)")


if __name__ == "__main__":
    main(sys.argv[1:])
