"""Tests of tools/review_view.py: what a review view keeps, drops and numbers."""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from review_view import is_test_file, strip_trailing, view  # noqa: E402

SOURCE = """//! Module doc, kept.
//! Second line.

use crate::x;

/// Item doc, dropped.
#[doc(alias = "func_80000000")]
pub fn f(a: i32) -> i32 {
    // whole-line comment, dropped
    a + 1 // trailing comment, dropped
}

pub fn g() -> &'static str {
    "keep // inside a string"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one() {
        assert_eq!(f(1), 2);
    }

    #[test]
    fn two() {}
}
""".split("\n")[:-1]


class ReviewView(unittest.TestCase):
    def test_keeps_module_doc_code_and_attributes_with_original_numbers(self):
        kept, _ = view(SOURCE)
        self.assertEqual(kept[0], "1|//! Module doc, kept.")
        self.assertIn('7|#[doc(alias = "func_80000000")]', kept)
        self.assertIn("8|pub fn f(a: i32) -> i32 {", kept)

    def test_drops_item_docs_comments_and_blanks(self):
        kept, _ = view(SOURCE)
        text = "\n".join(kept)
        self.assertNotIn("Item doc", text)
        self.assertNotIn("whole-line comment", text)
        self.assertIn("10|    a + 1", kept)
        self.assertFalse(any(line.endswith("|") for line in kept))

    def test_keeps_comment_markers_inside_strings(self):
        self.assertEqual(strip_trailing('    "keep // inside"'), '    "keep // inside"')
        kept, _ = view(SOURCE)
        self.assertIn('14|    "keep // inside a string"', kept)

    def test_replaces_the_test_module_by_one_marker(self):
        kept, dropped = view(SOURCE)
        self.assertEqual(kept[-1], "17|// [tests omitted: lines 17-28, 2 test fns]")
        self.assertEqual(dropped, 12)

    def test_test_module_with_more_attributes(self):
        src = ["fn f() {}", "#[cfg(test)]", "#[allow(unused_variables)]", "mod marker_tests {",
               "    #[test]", "    fn t() {}", "}", "fn g() {}"]
        kept, dropped = view(src)
        self.assertEqual(kept, ["1|fn f() {}", "2|// [tests omitted: lines 2-7, 1 test fns]", "8|fn g() {}"])
        self.assertEqual(dropped, 6)

    def test_test_only_files(self):
        self.assertTrue(is_test_file("crates/a/src/x/tests.rs"))
        self.assertTrue(is_test_file("crates/a/src/x_tests.rs"))
        self.assertTrue(is_test_file("crates/a/src/x/tests/y.rs"))
        self.assertFalse(is_test_file("crates/a/src/contests.rs"))
        self.assertTrue(is_test_file("crates/a/src/x/test_world.rs"))
        self.assertTrue(is_test_file("crates/a/src/x/test_stubs.rs"))
        self.assertTrue(is_test_file("crates/a/src/x/kit_test_world.rs"))
        self.assertFalse(is_test_file("crates/a/src/x/latest_state.rs"))

    def test_modules_declared_under_cfg_test(self):
        files = {
            "src/lib.rs": "mod a;\n#[cfg(test)] mod kit;\n",
            "src/kit.rs": "pub fn k() {}\n",
            "src/a.rs": "pub mod real;\n#[cfg(test)]\n#[allow(dead_code)]\nmod probe;\n#[cfg(test)]\nmod tests;\n",
            "src/a/real.rs": "pub fn r() {}\n",
            "src/a/probe.rs": "mod deep;\n",
            "src/a/probe/deep.rs": "pub fn d() {}\n",
            "src/a/tests.rs": "",
        }
        with tempfile.TemporaryDirectory() as root:
            for rel, text in files.items():
                os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
                with open(os.path.join(root, rel), "w", encoding="utf-8") as fh:
                    fh.write(text)
            self.assertTrue(is_test_file("src/kit.rs", root))
            self.assertTrue(is_test_file("src/a/probe.rs", root))
            self.assertTrue(is_test_file("src/a/probe/deep.rs", root))
            self.assertFalse(is_test_file("src/a/real.rs", root))
            self.assertFalse(is_test_file("src/a.rs", root))
            self.assertFalse(is_test_file("src/lib.rs", root))


if __name__ == "__main__":
    unittest.main()
