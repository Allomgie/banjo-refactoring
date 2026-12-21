"""Tests of tools/review_view.py: what a review view keeps, drops and numbers."""
import os
import sys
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

    def test_test_only_files(self):
        self.assertTrue(is_test_file("crates/a/src/x/tests.rs"))
        self.assertTrue(is_test_file("crates/a/src/x_tests.rs"))
        self.assertTrue(is_test_file("crates/a/src/x/tests/y.rs"))
        self.assertFalse(is_test_file("crates/a/src/contests.rs"))


if __name__ == "__main__":
    unittest.main()
