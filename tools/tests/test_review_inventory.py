"""Tests of tools/review_inventory.py: reading a sheet, grades, the unit status."""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from review_inventory import module_name, nested, parse_sheet, status, unit_files, valid_grade, worse_end  # noqa: E402

SHEET = """# Review R1: `bt_x::y` (wave 1)

Commit: `0123abc`   Date: 2026-12-21   Reviewer: test
Criteria: `docs/reviews/CRITERIA.md`   Earlier sheet: none

**Module grade: 2.0** (correctness 1.5 / naturalness 2.5)
Line-weighted over the files.

## Files

| File | Grade | View lines | B | Ma | Mi | N |
|---|---:|---:|---:|---:|---:|---:|

### crates/bt-x/src/y.rs
Grade: 1.5   Lines: 40
Good: short.
- [minor] `crates/bt-x/src/y.rs:12` one sentinel.
  Why: x. Direction: y.
- [nit] `crates/bt-x/src/y.rs:30` a path.
- [withdrawn: D1] `crates/bt-x/src/y.rs:33` an out-parameter (a decision keeps it).

### crates/bt-x/src/y/z.rs
Grade: 2.5 to 3.0   Lines: 200
Good: tidy.
- [major] `crates/bt-x/src/y/z.rs:5` C-shaped state.
- [bug] `crates/bt-x/src/y/z.rs:90` off by one.
- [minor] `crates/bt-x/src/y/z.rs:120` clone.

### crates/bt-x/src/y/table.rs
Grade: n/a   Lines: 10
Good: a declaration table.
Findings: none

## Across the module

- [major] this line is outside a file block and not counted.
"""


def row(**kw):
    r = dict(sheet="s.md", grade="2.0", worst="2.0", target="2.0", bug="0")
    r.update(kw)
    return r


class Sheet(unittest.TestCase):
    def setUp(self):
        fd, self.path = tempfile.mkstemp(suffix=".md")
        with os.fdopen(fd, "w") as fh:
            fh.write(SHEET)

    def tearDown(self):
        os.remove(self.path)

    def test_header(self):
        head, _ = parse_sheet(self.path)
        self.assertEqual(head, {"commit": "0123abc", "date": "2026-12-21", "grade": "2.0",
                                "split": "correctness 1.5 / naturalness 2.5"})

    def test_file_blocks_and_counts(self):
        _, files = parse_sheet(self.path)
        self.assertEqual(sorted(files), ["crates/bt-x/src/y.rs", "crates/bt-x/src/y/table.rs",
                                         "crates/bt-x/src/y/z.rs"])
        y = files["crates/bt-x/src/y.rs"]
        self.assertEqual((y["grade"], y["view"], y["minor"], y["nit"], y["major"]), ("1.5", "40", 1, 1, 0))
        z = files["crates/bt-x/src/y/z.rs"]
        self.assertEqual((z["grade"], z["bug"], z["major"], z["minor"]), ("2.5 to 3.0", 1, 1, 1))
        self.assertEqual(files["crates/bt-x/src/y/table.rs"]["grade"], "n/a")


class Grades(unittest.TestCase):
    def test_valid(self):
        for g in ("1.0", "2.5", "6.0", "2.0 to 2.5", "n/a"):
            self.assertTrue(valid_grade(g), g)
        for g in ("2.2", "0.5", "2.0-2.5", "", "7.0"):
            self.assertFalse(valid_grade(g), g)

    def test_worse_end(self):
        self.assertEqual(worse_end("2.0 to 2.5"), 2.5)
        self.assertIsNone(worse_end("n/a"))


class Status(unittest.TestCase):
    def test_open_without_sheet(self):
        self.assertEqual(status(row(sheet="", grade="")), "open")

    def test_done_by_worst_file(self):
        self.assertEqual(status(row()), "done")
        self.assertEqual(status(row(worst="3.5")), "rework")

    def test_bug_blocks_done(self):
        self.assertEqual(status(row(worst="1.5", bug="1")), "rework")

    def test_target_per_unit(self):
        self.assertEqual(status(row(worst="2.5", target="2.5")), "done")
        self.assertEqual(status(row(worst="2.0", target="1.5")), "rework")


class ModuleName(unittest.TestCase):
    def test_module_names(self):
        self.assertEqual(module_name("crates/bt-core/src/lib"), "bt_core")
        self.assertEqual(module_name("crates/a-b/src/x/model"), "a_b::x::model")
        self.assertEqual(module_name("crates/a-b/src/camera/modes.rs"), "a_b::camera::modes")
        self.assertEqual(module_name("crates/a-b/src/x/mod.rs"), "a_b::x")


class Nested(unittest.TestCase):
    """A large module split into units: the parent keeps only what no inner unit holds."""

    def test_nested_units_take_their_files(self):
        old = os.getcwd()
        with tempfile.TemporaryDirectory() as root:
            os.chdir(root)
            try:
                src = os.path.join("crates", "a", "src")
                os.makedirs(os.path.join(src, "m", "k"))
                for f in ("m.rs", "m/x.rs", "m/k.rs", "m/k/y.rs", "m/test_world.rs", "mm.rs"):
                    with open(os.path.join(src, f), "w", encoding="utf-8") as fh:
                        fh.write("fn f() {}\n")
                paths = ["crates/a/src/m", "crates/a/src/m/k", "crates/a/src/mm"]
                self.assertEqual(nested("crates/a/src/m", paths), ["crates/a/src/m/k"])
                self.assertEqual(nested("crates/a/src/m/k", paths), [])
                outer = [f[0] for f in unit_files("crates/a/src/m", nested("crates/a/src/m", paths))]
                inner = [f[0] for f in unit_files("crates/a/src/m/k")]
                self.assertEqual(sorted(outer), ["crates/a/src/m.rs", "crates/a/src/m/x.rs"])
                self.assertEqual(sorted(inner), ["crates/a/src/m/k.rs", "crates/a/src/m/k/y.rs"])
            finally:
                os.chdir(old)

    def test_root_only_unit_and_test_support(self):
        old = os.getcwd()
        with tempfile.TemporaryDirectory() as root:
            os.chdir(root)
            try:
                src = os.path.join("crates", "a", "src")
                os.makedirs(os.path.join(src, "m"))
                files = {"m.rs": "mod x;\n#[cfg(test)]\nmod probe;\n", "m/x.rs": "fn f() {}\n",
                         "m/probe.rs": "fn p() {}\n"}
                for f, text in files.items():
                    with open(os.path.join(src, f), "w", encoding="utf-8") as fh:
                        fh.write(text)
                self.assertEqual([f[0] for f in unit_files("crates/a/src/m.rs")], ["crates/a/src/m.rs"])
                self.assertEqual(sorted(f[0] for f in unit_files("crates/a/src/m")),
                                 ["crates/a/src/m.rs", "crates/a/src/m/x.rs"])
            finally:
                os.chdir(old)


if __name__ == "__main__":
    unittest.main()
