"""Unit tests of tools/gen_world_forwarding.py: the text helpers and the parsers (run: python3 -B -m unittest discover
-s tools/tests). They replace mutation testing for the generator (the unit's definition of done)."""

import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

import gen_world_forwarding as g  # noqa: E402


class Text(unittest.TestCase):
    def test_snake_case(self):
        self.assertEqual(g.snake("MapExitWorld"), "map_exit_world")
        self.assertEqual(g.snake("PlatformWorld"), "platform_world")

    def test_split_params_keeps_generics_and_tuples_together(self):
        self.assertEqual(
            g.split_params("&mut self, a: HashMap<u8, u16>, b: (i32, i32), c: [u8; 4]"),
            ["&mut self", "a: HashMap<u8, u16>", "b: (i32, i32)", "c: [u8; 4]"],
        )

    def test_comments_go_and_doc_comments_stay(self):
        text = "/// doc\n// gone\nfn a() {} /* x\ny */ fn b() {}\n"
        out = g.blank_comments(text)
        self.assertIn("/// doc", out)
        self.assertNotIn("gone", out)
        self.assertEqual(out.count("\n"), text.count("\n"))

    def test_cfg_test_module_is_blanked_with_its_line_count(self):
        text = "fn a() {}\n#[cfg(test)]\nmod tests {\n    fn b() { {} }\n}\nfn c() {}\n"
        out = g.strip_cfg_test(text)
        self.assertNotIn("fn b", out)
        self.assertIn("fn c", out)
        self.assertEqual(out.count("\n"), text.count("\n"))

    def test_match_brace_skips_braces_in_strings(self):
        text = '{ let s = "}"; }x'
        self.assertEqual(text[g.match_brace(text, 0) :], "x")


class Parameters(unittest.TestCase):
    def test_wildcard_and_pattern_parameters_get_names(self):
        sig, names = g.named_params("fn f(&mut self, _: u8, (a, b): (i32, i32), mut c: u16) -> bool")
        self.assertEqual(names, ["a1", "a2", "c"])
        self.assertIn("a1: u8", sig.replace("a1:", "a1: ").replace("  ", " "))
        self.assertIn("a2:", sig)

    def test_named_parameters_stay(self):
        sig, names = g.named_params("fn f(&self, map: MapId, flag: bool)")
        self.assertEqual(names, ["map", "flag"])
        self.assertEqual(sig, "fn f(&self, map: MapId, flag: bool)")

    def test_no_parameters(self):
        self.assertEqual(g.named_params("fn f(&self)")[1], [])

    def test_generic_method_parameters_are_found(self):
        ps, _, _ = g.params_of("fn f<T: Into<u8>>(&mut self, x: T)")
        self.assertEqual(ps, ["&mut self", "x: T"])

    def test_return_type(self):
        self.assertEqual(g.return_type("fn f(&self) -> Option<u8>"), "Option<u8>")
        self.assertEqual(g.return_type("fn f(&self)"), "")
        self.assertEqual(g.return_type("fn f(&self) -> u8 where Self: Sized"), "u8")


class Uses(unittest.TestCase):
    def test_flat_use(self):
        self.assertEqual(g.flatten_use("a::b::C"), [("a::b::C", "C", None)])
        self.assertEqual(g.flatten_use("a::b::C as D"), [("a::b::C", "D", "D")])

    def test_group_use_with_self_and_nested_group(self):
        got = {(p, n) for p, n, _ in g.flatten_use("a::{self, b::{C, D as E}, F}")}
        self.assertEqual(got, {("a", "a"), ("a::b::C", "C"), ("a::b::D", "E"), ("a::F", "F")})

    def test_crate_and_super_become_absolute(self):
        self.assertEqual(g.absolutise("crate::a::T, super::U", "bt_x", "bt_x::m"), "bt_x::a::T, bt_x::m::U")
        # a path that merely ends in `crate` or `super` words is left alone
        self.assertEqual(g.absolutise("a::crate_x::T", "bt_x", None), "a::crate_x::T")


class Naming(unittest.TestCase):
    def test_modules(self):
        self.assertEqual(g.module_of("bt-game-core", "world/manager.rs"), ("bt_game_core", "bt_game_core::world::manager", "bt_game_core::world"))
        self.assertEqual(g.module_of("bt-game", "world/mod.rs")[1], "crate::world")

    def test_owner_groups(self):
        self.assertEqual(g.owner_of("bt-game-core", "world/manager/ids.rs"), "world_manager")
        self.assertEqual(g.owner_of("bt-game-core", "world/triggers.rs"), "world")
        self.assertEqual(g.owner_of("bt-game-core", "actors/framework/draw.rs"), "actors_framework")
        self.assertEqual(g.owner_of("bt-game-content", "actors/hazards/x/y.rs"), "content_actors_hazards")
        self.assertEqual(g.owner_of("bt-game", "session/game.rs"), "session")
        self.assertEqual(g.owner_of("bt-render", "model.rs"), "bt_render")

    def test_test_paths_are_skipped(self):
        self.assertTrue(g.is_test_path("a/tests/x.rs"))
        self.assertTrue(g.is_test_path("a/x_tests.rs"))
        self.assertFalse(g.is_test_path("a/x.rs"))


class Traits(unittest.TestCase):
    def parse(self, body):
        t = g.Trait("bt-game-core", "world/x.rs", "T", "", "")
        g.parse_trait_body(t, body)
        return t

    def test_required_methods_originals_and_receivers(self):
        t = self.parse(
            "    /// `func_80000000`: does it.\n"
            "    fn a(&mut self, x: u8) -> bool;\n"
            "    fn b(&self);\n"
            "    fn c() -> u8;\n"
            "    fn d(&self) {}\n"
        )
        self.assertEqual([m.name for m in t.methods], ["a", "b", "c"])
        self.assertEqual([m.recv for m in t.methods], ["&mut self", "&self", "none"])
        self.assertEqual(t.methods[0].functions, ["func_80000000"])
        self.assertEqual(t.methods[1].originals, [])
        self.assertEqual(t.provided, 1)

    def test_multi_line_signature_and_associated_type(self):
        t = self.parse("    type Asset;\n    fn a(\n        &mut self,\n        x: u8,\n    ) -> u8;\n")
        self.assertEqual(t.assoc_types, ["Asset"])
        self.assertEqual(t.methods[0].sig, "fn a( &mut self, x: u8, ) -> u8")

    def test_provided_body_with_braces_is_skipped(self):
        t = self.parse("    fn a(&self) {\n        if true { }\n    }\n    fn b(&self);\n")
        self.assertEqual([m.name for m in t.methods], ["b"])


class FormsOfAMethod(unittest.TestCase):
    """A method of an accessor type: the call, the callee and the arguments are kept for the rows' draft."""

    def setUp(self):
        self.t = g.Trait("bt-game-core", "world/x.rs", "XWorld", "", "")
        g.parse_trait_body(self.t, "    /// `func_80000001`\n    fn set(&mut self, id: u16, on: bool);\n")
        self.cfg = {"state": {}, "reject": {}, "host": {"traits": []}, "accessor": {"Cache": "assets.cache"}, "locator": {}}
        self.index = {
            "func_80000001": [
                {
                    "kind": "method",
                    "impl": "Cache",
                    "name": "put",
                    "recv": "&mut self",
                    "takes_world": False,
                    "private": False,
                    "sig": "pub fn put(&mut self, id: i32, on: bool)",
                    "crate_dir": "bt-assets",
                    "rel": "cache.rs",
                }
            ]
        }

    def test_method_form_names_callee_and_arguments(self):
        m = self.t.methods[0]
        b = g.resolve(self.t, m, self.cfg, self.index, {"world"}, set())
        self.assertEqual(b.form, "method")
        self.assertEqual(b.callee, "self.assets.cache.put")
        self.assertEqual(b.args, ["id", "on"])
        self.assertEqual(b.text, "self.assets.cache.put(id, on)")

    def test_a_rejected_form_is_a_stand_in_unless_asked(self):
        self.cfg["reject"]["XWorld::set"] = "E0308: mismatch"
        m = self.t.methods[0]
        b = g.resolve(self.t, m, self.cfg, self.index, {"world"}, set())
        self.assertTrue(b.why.startswith("rejected: E0308"))
        b = g.resolve(self.t, m, self.cfg, self.index, {"world"}, set(), ignore_reject=True)
        self.assertEqual(b.form, "method")

    def test_a_receiver_the_trait_cannot_give_is_not_forwarded(self):
        self.t.methods[0].recv = "&self"
        b = g.resolve(self.t, self.t.methods[0], self.cfg, self.index, {"world"}, set())
        self.assertEqual(b.why, "receiver")


class Resolve(unittest.TestCase):
    def setUp(self):
        self.t = g.Trait("bt-game-core", "world/x.rs", "XWorld", "", "")
        g.parse_trait_body(
            self.t,
            "    fn field(&self) -> &u8;\n    fn field_mut(&mut self) -> &mut u8;\n    fn lone(&mut self);\n"
            "    fn row(&mut self);\n    /// `func_80000000`\n    fn one(&mut self);\n",
        )
        self.cfg = {
            "state": {"XWorld::field": "engine.f", "XWorld::field_mut": "engine.f"},
            "reject": {},
            "host": {"traits": []},
            "accessor": {},
            "locator": {},
        }

    def body(self, name, rows=()):
        m = next(m for m in self.t.methods if m.name == name)
        return g.resolve(self.t, m, self.cfg, {}, {"world"}, set(rows))

    def test_state_form_follows_the_receiver(self):
        self.assertEqual(self.body("field").form, "state")
        self.assertEqual(self.body("field").text, "&self.engine.f")
        self.assertEqual(self.body("field_mut").text, "&mut self.engine.f")

    def test_a_row_wins_and_is_called_with_the_world(self):
        b = self.body("row", rows=["row"])
        self.assertEqual(b.form, "row")
        self.assertIn("overrides::world::x_world::row(self)", b.text)

    def test_no_original_is_a_stand_in(self):
        self.assertEqual(self.body("lone").why, "none")

    def test_other_owner_is_a_stand_in_before_anything_else(self):
        m = next(m for m in self.t.methods if m.name == "field")
        b = g.resolve(self.t, m, self.cfg, {}, set(), set())
        self.assertEqual(b.why, "owner")

    def test_host_trait_forwards_to_the_host(self):
        self.cfg["host"]["traits"] = ["XWorld"]
        b = self.body("lone")
        self.assertEqual((b.form, b.text), ("host", "self.host.lone()"))

    def test_original_without_port_is_a_stand_in(self):
        self.assertEqual(self.body("one").why, "unported")


if __name__ == "__main__":
    unittest.main()
