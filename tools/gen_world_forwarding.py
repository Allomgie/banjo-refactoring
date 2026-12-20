#!/usr/bin/env python3
"""Generate the concrete World's forwarding of every service trait (plan docs/plans/6-W/forwarding.md).

    python3 tools/gen_world_forwarding.py            write the files below crates/bt-game/src/world/forward/
    python3 tools/gen_world_forwarding.py --check    exit 1 if a checked-in file differs from the output
    python3 tools/gen_world_forwarding.py --report   per owner: the traits, the methods and the form of each

The World traits are the `pub trait`s of the crates below bt_game that have a required method, no blanket impl and no
concrete production implementor, minus the `[not_world]` list of the config. Every required method gets exactly one
body: an override row (hand-written Rust), a generated form (F-F3) or a stand-in (`not_ported!`, F-F4). The tool reads
the Rust sources by regular expressions (the port's own style is regular enough); it never builds anything.
"""
import argparse
import collections
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRATES = ROOT / "crates"
FORWARD = CRATES / "bt-game" / "src" / "world" / "forward"
CONFIG = FORWARD / "config.toml"
# the crates whose traits the World implements: bt_game's dependencies (and bt_game itself, for the hand-written ones)
WORLD_CRATES = ("bt-assets", "bt-audio", "bt-core", "bt-game-content", "bt-game-core", "bt-input", "bt-render",
                "bt-rom", "bt-game")

# --- reading the sources ---------------------------------------------------------------------------------

SYMBOL = re.compile(
    r"\b(func_[0-9A-Fa-f]{8}|_?\w+?_entrypoint_\d+|os[A-Z]\w+|D_[0-9A-Fa-f]{8}|B_[0-9A-Fa-f]{8}|\w+Dll_\w+)\b"
)
# the originals a method may be forwarded to: functions, not data
FUNCTION_SYMBOL = re.compile(r"^(func_[0-9A-Fa-f]{8}|_?\w+?_entrypoint_\d+|os[A-Z]\w+|\w+Dll_\w+)$")
TRAIT = re.compile(
    r"(?m)^[ \t]*pub(?:\([^)]*\))?\s+trait\s+(\w+)\s*(<[^{]*?>)?\s*(?::\s*([^{]*?))?\s*(where[^{]*)?\{"
)
BLANKET = re.compile(
    r"\bimpl\s*<\s*(\w+)([^>]*)>\s*(?:[\w:]+::)?(\w+)(?:<[^>]*>)?\s+for\s+(\w+)\b([^{;]*)\{"
)
IMPL_FOR = re.compile(r"\bimpl\s*(<[^{;]*?>)?\s*([\w:]+?)(<[^{;]*?>)?\s+for\s+([\w:&' <>,\[\]]+?)\s*(where|\{)")
ALIAS_ONE = re.compile(r'#\[doc\(\s*alias\s*=\s*"([^"]+)"\s*\)\]')
ALIAS_MANY = re.compile(r"#\[doc\(\s*alias\s*\(([^)]*)\)\s*\)\]")
IMPL_HEAD = re.compile(
    r"^\s*impl\b(?:\s*<[^{]*?>)?\s+(?:([\w:<>, ]+?)\s+for\s+)?([\w:]+)(?:<[^{]*>)?\s*(?:where[^{]*)?\{\s*$"
)


def is_test_path(rel):
    base = os.path.basename(rel)
    return (
        "/tests/" in rel
        or base in ("tests.rs", "test_world.rs")
        or base.endswith(("_tests.rs", "_test.rs"))
        or "/test_" in rel
        or base.startswith("test_")
    )


def strip_cfg_test(src):
    """Blank the `#[cfg(test)] mod x { ... }` blocks (keeps the line count)."""
    out, i = [], 0
    pat = re.compile(r"#\[cfg\(test\)\]\s*(pub(\([^)]*\))?\s+)?mod\s+\w+\s*\{")
    while True:
        m = pat.search(src, i)
        if not m:
            out.append(src[i:])
            break
        out.append(src[i : m.start()])
        depth, j = 1, m.end()
        while j < len(src) and depth:
            depth += {"{": 1, "}": -1}.get(src[j], 0)
            j += 1
        out.append("\n" * src[m.start() : j].count("\n"))
        i = j
    return "".join(out)


def blank_comments(src):
    """Remove `//` and `/* */` comments but keep the `///` doc lines."""
    src = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), src, flags=re.S)
    return re.sub(r"(?m)(?<!/)//(?!/)[^\n]*", "", src)


def match_brace(s, k):
    """The index after the `}` that closes the `{` at s[k]."""
    depth, j, in_str = 1, k + 1, False
    while j < len(s) and depth:
        c = s[j]
        if c == '"' and s[j - 1] != "\\":
            in_str = not in_str
        elif not in_str:
            depth += {"{": 1, "}": -1}.get(c, 0)
        j += 1
    return j


def crate_ident(crate_dir):
    return crate_dir.replace("-", "_")


def module_of(crate_dir, rel_in_src):
    """('bt_game_core', 'bt_game_core::a::b', 'bt_game_core::a') for crates/<crate_dir>/src/<rel_in_src>."""
    ci = "crate" if crate_dir == "bt-game" else crate_ident(crate_dir)
    parts = rel_in_src[: -len(".rs")].split("/")
    if parts[-1] in ("mod", "lib", "main"):
        parts = parts[:-1]
    mod = "::".join([ci] + parts)
    parent = "::".join([ci] + parts[:-1]) if parts else None
    return ci, mod, parent


def owner_of(crate_dir, rel_in_src):
    """The module group a trait belongs to; one generated file each (N-F4)."""
    parts = rel_in_src[: -len(".rs")].split("/")
    if crate_dir == "bt-game-core":
        return "_".join(parts[:2] if len(parts) > 2 else parts[:1])
    if crate_dir == "bt-game-content":
        family = parts[:2] if parts[0] in ("actors", "world") and len(parts) > 2 else parts[:1]
        return "content_" + "_".join(family)
    if crate_dir == "bt-game":
        return "_".join(parts[:1])
    return crate_ident(crate_dir)


class Method:
    def __init__(self, name, recv, sig, doc, aliases_doc):
        self.name = name
        self.recv = recv  # '&self', '&mut self', 'self', 'none'
        self.sig = sig  # one line, without the trailing ';'
        self.doc = doc
        self.originals = sorted(set(SYMBOL.findall(doc)))
        self.functions = [s for s in self.originals if FUNCTION_SYMBOL.match(s)]


class Trait:
    def __init__(self, crate_dir, rel, name, generics, supers):
        self.crate_dir, self.rel, self.name = crate_dir, rel, name
        self.generics, self.supers = generics, supers
        self.ci, self.module, self.parent = module_of(crate_dir, rel)
        self.owner = owner_of(crate_dir, rel)
        self.methods = []  # required methods
        self.provided = 0
        self.assoc_types = []
        self.blanket = False
        self.cls = "?"  # world / type / unused / bundle / marker
        self.public_module = None  # the module path the trait can be named under (Visibility.home)

    @property
    def path(self):
        return f"{self.module}::{self.name}"


def load_sources():
    """[(crate_dir, rel_in_src, text)]: every non-test source file, comments blanked, test modules removed."""
    out = []
    for crate in sorted(CRATES.iterdir()):
        src_dir = crate / "src"
        if crate.name not in WORLD_CRATES or not src_dir.is_dir():
            continue
        for p in sorted(src_dir.rglob("*.rs")):
            rel = str(p.relative_to(src_dir)).replace(os.sep, "/")
            if is_test_path("/" + rel) or "/bin/" in "/" + rel:
                continue
            text = blank_comments(strip_cfg_test(p.read_text(encoding="utf-8", errors="replace")))
            out.append((crate.name, rel, text))
    return out


def parse_traits(sources):
    traits = []
    blankets = []  # (trait name, the names its bounds mention)
    for crate_dir, rel, text in sources:
        for m in BLANKET.finditer(text):
            if m.group(1) == m.group(4):
                bounds = set(re.findall(r"\b[A-Z]\w*\b", m.group(2) + " " + m.group(5))) - {m.group(3), "Sized"}
                blankets.append((m.group(3), bounds))
        for m in TRAIT.finditer(text):
            name, generics, supers = m.group(1), m.group(2) or "", " ".join((m.group(3) or "").split())
            t = Trait(crate_dir, rel, name, generics, supers)
            k = m.end() - 1
            body = text[k + 1 : match_brace(text, k) - 1]
            parse_trait_body(t, body)
            traits.append(t)
    vis = Visibility(sources)
    # a marker: no required method and no blanket impl; a blanket impl over markers only (`impl<W:
    # UnreachableRestWorld> StateAnswers for W`) makes no bundle: the World implements that trait itself
    blanket_names = {n for n, _ in blankets}
    markers = {t.name for t in traits if not t.methods and t.name not in blanket_names}
    real = {n for n, bounds in blankets if not bounds <= markers}
    for t in traits:
        t.blanket = t.name in real
        t.public_module = vis.home(t.module, t.name)
    return traits


def parse_trait_body(t, body):
    lines = body.split("\n")
    depth, doc, li = 0, [], 0
    while li < len(lines):
        line = lines[li].strip()
        if depth == 0 and line.startswith("///"):
            doc.append(line[3:].strip())
            li += 1
            continue
        if depth == 0 and re.match(r"type\s+\w+", line):
            t.assoc_types.append(re.match(r"type\s+(\w+)", line).group(1))
        if depth == 0 and re.match(r"(unsafe\s+)?fn\s+\w+", line):
            sig, lj = line, li
            while not re.search(r"(?:[;{]|\{\s*\})\s*$", sig) and lj + 1 < len(lines):
                lj += 1
                sig += " " + lines[lj].strip()
            name = re.match(r"(?:unsafe\s+)?fn\s+(\w+)", line).group(1)
            provided = re.search(r"\{\s*\}?\s*$", sig) is not None
            if provided:
                d = sig.count("{") - sig.count("}")
                while d > 0 and lj + 1 < len(lines):
                    lj += 1
                    d += lines[lj].count("{") - lines[lj].count("}")
                t.provided += 1
            else:
                recv = (
                    "&mut self"
                    if "&mut self" in sig
                    else "&self"
                    if re.search(r"&\s*(?:'\w+\s+)?self\b", sig)
                    else "self"
                    if re.search(r"\(\s*(?:mut\s+)?self\b", sig)
                    else "none"
                )
                one = re.sub(r"\s+", " ", re.sub(r"\{\s*\}\s*$", "", sig).rstrip("{; "))
                t.methods.append(Method(name, recv, one, " ".join(doc), doc))
            doc = []
            li = lj + 1
            continue
        if line and not line.startswith("#["):
            doc = []
        depth += line.count("{") - line.count("}")
        li += 1


def classify(traits, sources, cfg_world_traits=()):
    """world: no concrete production implementor; used as a bound or supertrait -> the concrete World implements it
    type: a production impl for a concrete type exists (not World's)
    unused: neither implemented nor used"""
    alltext = "\n".join(text for _, _, text in sources)
    impls = collections.defaultdict(set)
    for m in IMPL_FOR.finditer(alltext):
        name = m.group(2).split("::")[-1]
        ty = m.group(4).strip()
        if ty.split("<")[0].strip() in ("World", "crate::World"):
            continue  # W1's own impls do not make a trait a type's
        generic = re.fullmatch(r"\w", ty.split("<")[0].strip()) is not None
        if not generic:
            impls[name].add(ty)
    forced = set(cfg_world_traits)
    for t in traits:
        if t.blanket and t.name not in forced:
            t.cls = "bundle"
        elif not t.methods:
            t.cls = "marker"
        elif impls.get(t.name):
            t.cls = "type"
        elif re.search(r"[:+]\s*(\w+::)*" + re.escape(t.name) + r"\b", alltext):
            t.cls = "world"
        else:
            t.cls = "unused"


def alias_index(sources):
    """alias -> [(crate_dir, rel, kind fn|method, item name, impl type, receiver, takes_world, signature)]"""
    index = collections.defaultdict(list)
    for crate_dir, rel, text in sources:
        lines = text.split("\n")
        impl_stack, depth, pending = [], 0, []
        for i, line in enumerate(lines):
            s = line.strip()
            m = IMPL_HEAD.match(line)
            if m:
                impl_stack.append((depth, m.group(2), m.group(1)))
            pending += ALIAS_ONE.findall(s)
            for g in ALIAS_MANY.findall(s):
                pending += re.findall(r'"([^"]+)"', g)
            mm = re.match(r"(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)", s)
            if mm and pending:
                sig, j = s, i
                while not re.search(r"(?:[;{]|\{\s*\})\s*$", sig) and j + 1 < len(lines) and j - i < 30:
                    j += 1
                    sig += " " + lines[j].strip()
                sig = re.sub(r"\s+", " ", re.sub(r"\{\s*\}\s*$", "", sig).rstrip("{; "))
                imp = impl_stack[-1] if impl_stack and depth > impl_stack[-1][0] else None
                recv = (
                    "&mut self"
                    if "&mut self" in sig
                    else "&self"
                    if re.search(r"\(\s*&\s*self\b", sig)
                    else "self"
                    if re.search(r"\(\s*self\b", sig)
                    else "none"
                )
                takes_world = re.search(r"\(\s*(world|w)\s*:\s*&(mut\s+)?(impl\s+|W\b|dyn\s+)", sig) is not None
                private = not re.match(r"pub\b", s)
                for a in pending:
                    index[a].append(
                        dict(
                            crate_dir=crate_dir, rel=rel, kind="method" if imp else "fn", name=mm.group(1),
                            impl=(imp[1] + (" as " + imp[2] if imp[2] else "")) if imp else "", recv=recv,
                            takes_world=takes_world, sig=sig, private=private,
                        )
                    )
                pending = []
            elif pending and re.match(r"(pub(\([^)]*\))?\s+)?(const|static|struct|enum|type|trait|mod)\b", s):
                pending = []
            depth += line.count("{") - line.count("}")
            while impl_stack and depth <= impl_stack[-1][0]:
                impl_stack.pop()
    return index


# --- the config ------------------------------------------------------------------------------------------


def load_config():
    cfg = {}
    if CONFIG.exists():
        with open(CONFIG, "rb") as f:
            cfg = tomllib.load(f)
    for k in ("accessor", "locator", "associated", "reject", "state"):
        cfg.setdefault(k, {})
    for k in ("host", "marker", "not_world", "world"):
        cfg.setdefault(k, {}).setdefault("traits", [])
    cfg.setdefault("owners", {}).setdefault("forwarded", [])
    return cfg


# --- the World traits ------------------------------------------------------------------------------------


def hand_written(sources):
    """The traits W1 (or any hand-written code of bt_game outside forward/) implements for World by name."""
    names = set()
    for crate_dir, rel, text in sources:
        if crate_dir != "bt-game" or rel.startswith("world/forward/"):
            continue
        for m in re.finditer(r"\bimpl\s+(?:[\w:]+::)?(\w+)\s+for\s+World\b", text):
            names.add(m.group(1))
        for m in re.finditer(r"(?m)^\s*(\w+)\s*\{\s*\w+,\s*\w+:\s*[\w<>:]+\s*\}", text):
            names.add(m.group(1))  # the `state_accessors!` list
    return names


def not_world_closure(traits, cfg):
    """[not_world] plus every trait that has one of them as a supertrait (a production type implements both)."""
    skip = set(cfg["not_world"]["traits"])
    changed = True
    while changed:
        changed = False
        for t in traits:
            if t.name in skip:
                continue
            supers = {x.strip().split("<")[0].split("::")[-1] for x in re.split(r"\+", t.supers) if x.strip()}
            if supers & skip:
                skip.add(t.name)
                changed = True
    return skip


def world_traits(traits, cfg, hand):
    skip = not_world_closure(traits, cfg) | hand
    return [t for t in traits if t.cls != "bundle" and t.methods and t.name not in skip]


def snake(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "_", name).lower()


def split_params(s):
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "<([{":
            depth += 1
        elif ch in ">)]}":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def params_of(sig):
    """(parameters, start, end) of the parameter list of a one-line signature."""
    m = re.search(r"\bfn\s+\w+\s*(<.*?>)?\s*\(", sig)
    i = m.end()
    depth, j = 1, i
    while depth:
        depth += {"(": 1, ")": -1}.get(sig[j], 0)
        j += 1
    return split_params(sig[i : j - 1]), i, j - 1


SELF_PARAM = re.compile(r"(&\s*('\w+\s+)?(mut\s+)?)?(mut\s+)?self")


def named_params(sig):
    """The signature with every parameter named (`_` and patterns become a<n>), and the argument names."""
    ps, a, b = params_of(sig)
    names, newps = [], []
    for k, p in enumerate(ps):
        if SELF_PARAM.fullmatch(p) or p.startswith("self:"):
            newps.append(p)
            continue
        pm = re.match(r"(mut\s+)?([A-Za-z_]\w*)\s*:", p)
        if pm and pm.group(2) != "_":
            names.append(pm.group(2))
            newps.append(p)
        else:
            nm = f"a{k}"
            names.append(nm)
            newps.append(nm + ":" + p.split(":", 1)[1])
    return sig[:a] + ", ".join(newps) + sig[b:], names


def return_type(sig):
    ps, a, b = params_of(sig)
    rest = sig[b + 1 :]
    m = re.match(r"\s*->\s*(.*?)\s*(where\b.*)?$", rest)
    return m.group(1) if m else ""


VIS = None  # the Visibility index, set by main()


def nameable(path):
    """False for a `use` path that runs through a private module of another crate or module (it is dropped)."""
    if VIS is None or not path.startswith("bt_"):
        return True
    parent = path.rsplit("::", 1)[0]
    return VIS.reachable(parent) or parent in VIS.exports or "::" not in path


def uses_of(crate_dir, rel, sources_by_file, needed, glob_mod):
    """The module-level `use` declarations of a file, with `crate::`, `super::`, `self::` made absolute."""
    key = (crate_dir, rel)
    ci, mod, parent = module_of(crate_dir, rel)
    text = sources_by_file[key]
    out = []
    for m in re.finditer(r"(?m)^(?:pub(?:\([^)]*\))?\s+)?use\s+([^;]+);", text):
        body = re.sub(r"\s+", " ", m.group(1)).strip()
        if body.startswith("crate::"):
            body = ci + body[5:]
        elif body.startswith("super::"):
            if parent is None:
                continue
            body = parent + body[5:]
        elif body.startswith("self::"):
            body = mod + body[4:]
        elif body.startswith("{"):
            continue
        elif not re.match(r"(bt_\w+|std|core|alloc|crate|super|self)\b", body):
            body = mod + "::" + body  # a module of the file itself (`use layout::X`)
        body = re.sub(r"\bcrate::", ci + "::", body)
        if parent:
            body = re.sub(r"(?<![\w:])super::", parent + "::", body)
        for path, name, alias in flatten_use(body):
            if name == "*" or (name in needed and nameable(path)):
                out.append(f"use {path}" + (f" as {alias}" if alias else "") + ";")
    out.append(f"use {glob_mod}::*;")
    return sorted(set(out))


def flatten_use(body):
    """`a::{b, c as d, e::{f}}` -> [(path, name)]: every imported item with the name it brings into scope."""
    body = body.strip()
    if "{" not in body:
        path = body
        alias = None
        if " as " in body:
            path, alias = [x.strip() for x in body.split(" as ", 1)]
        name = alias or path.split("::")[-1]
        return [(path, name, alias)]
    head, _, rest = body.partition("{")
    rest = rest[: rest.rindex("}")]
    out = []
    for item in split_params(rest):
        for path, name, alias in flatten_use(item):
            if path == "self":
                full = head.rstrip(":")
                name = alias or full.split("::")[-1]
                out.append((full, name, alias))
            else:
                out.append((head + path, name, alias))
    return out


def used_names(t):
    """The identifiers the trait's own text mentions (supertraits, signatures, associated types)."""
    text = t.supers + " " + " ".join(m.sig for m in t.methods)
    return set(re.findall(r"[A-Za-z_]\w*", text))


def absolutise(sig, ci, parent):
    sig = re.sub(r"(?<![\w:])crate::", ci + "::", sig)
    if parent:
        sig = re.sub(r"(?<![\w:])super::", parent + "::", sig)
    return sig


class Visibility:
    """Which modules a crate exposes (`pub mod` chains) and which names a module re-exports (`pub use`)."""

    def __init__(self, sources):
        self.public = set()  # modules reachable through `pub mod` only (crate roots count)
        self.decl = {}  # module -> (parent, is_pub)
        self.exports = collections.defaultdict(set)  # module -> names it `pub use`s (or '*' globs: module paths)
        self.globs = collections.defaultdict(set)
        for crate_dir, rel, text in sources:
            ci, mod, parent = module_of(crate_dir, rel)
            for m in re.finditer(r"(?m)^[ \t]*(pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*[;{]", text):
                self.decl[f"{mod}::{m.group(2)}"] = (mod, m.group(1) is not None and "(" not in m.group(1))
            for m in re.finditer(r"(?m)^[ \t]*pub\s+use\s+([^;]+);", text):
                body = re.sub(r"\s+", " ", m.group(1)).strip()
                if body.startswith("crate::"):
                    body = ci + body[5:]
                elif body.startswith("self::"):
                    body = mod + body[4:]
                elif body.startswith("super::") and parent:
                    body = parent + body[5:]
                elif not re.match(r"(bt_\w+|std|core|alloc|crate|super|self)\b", body):
                    body = mod + "::" + body
                for path, name, alias in flatten_use(body):
                    if name == "*":
                        self.globs[mod].add(path.rsplit("::", 1)[0])
                    else:
                        self.exports[mod].add(name)
        for crate_dir, _, _ in sources:
            self.public.add("crate" if crate_dir == "bt-game" else crate_ident(crate_dir))

    def reachable(self, mod):
        if mod in self.public:
            return True
        d = self.decl.get(mod)
        ok = d is not None and d[1] and self.reachable(d[0])
        if ok:
            self.public.add(mod)
        return ok

    def home(self, mod, name):
        """The module path under which `name` of module `mod` can be named from another crate, or None."""
        while True:
            if self.reachable(mod):
                return mod
            d = self.decl.get(mod)
            if d is None:
                return None
            parent = d[0]
            if name not in self.exports.get(parent, ()):
                return None
            mod = parent


def trait_path(t):
    return f"{t.public_module or t.module}::{t.name}"


def row_names(owner, trait_snake):
    """The override rows (hand-written functions) of one trait: name -> True."""
    path = FORWARD / "overrides" / owner / f"{trait_snake}.rs"
    if not path.exists():
        return set()
    return set(re.findall(r"(?m)^pub\(in crate::world\)\s+fn\s+(\w+)", path.read_text(encoding="utf-8")))


def target_arity(x):
    ps, _, _ = params_of(x["sig"])
    ps = [p for p in ps if not SELF_PARAM.fullmatch(p) and not p.startswith("self:")]
    return len(ps)


class Body:
    """How one method is answered: form, the Rust expression and what it targets (for the report)."""

    def __init__(self, form, text="", target="", why="", x=None, callee="", args=()):
        self.form, self.text, self.target, self.why = form, text, target, why
        # for a form: the target (an `alias_index` entry), the callee and the arguments after the world / receiver
        self.x, self.callee, self.args = x, callee, list(args)


def impl_type(x):
    """The type of an inherent method's impl (`Players<World> as Foo` is not inherent: the trait impl is skipped)."""
    return x["impl"].split(" as ")[0].strip()


def method_form(t, m, cfg, cands, names, args, standin):
    """Forms (c) and (d): the original is ported as a method of a type the World holds (config [accessor]/[locator])."""
    ms = [x for x in cands if x["kind"] == "method" and " as " not in x["impl"]]
    if not ms:
        return Body("stand-in", standin, why="unported")
    if all(x["private"] for x in ms):
        return Body("stand-in", standin, why="private")
    why = "no accessor"
    for x in ms:
        if x["private"]:
            continue
        ty = impl_type(x)
        n_target = target_arity(x)
        if x["takes_world"]:
            why = "takes the world"
            continue
        if ty in cfg["accessor"]:
            if n_target != len(names):
                why = "arity"
                continue
            if x["recv"] == "none":
                continue
            if m.recv == "&self" and x["recv"] == "&mut self":
                why = "receiver"
                continue
            callee = f"self.{cfg['accessor'][ty]}.{x['name']}"
            return finish_call(m, x, f"{callee}({', '.join(names)})", "method", callee, names)
        if ty in cfg["locator"] and names:
            loc = cfg["locator"][ty]
            if n_target != len(names) - 1:
                why = "arity"
                continue
            first = param_types(m.sig)[0] if param_types(m.sig) else ""
            if first.replace(" ", "") != loc["by"]:
                why = "locator key"
                continue
            if m.recv == "&self" and x["recv"] == "&mut self":
                why = "receiver"
                continue
            located = loc["path"].format(names[0])
            callee = f"self.{located}.{x['name']}"
            return finish_call(m, x, f"{callee}({', '.join(names[1:])})", "locator", callee, names[1:])
    return Body("stand-in", standin, why=why)


def param_types(sig):
    ps, _, _ = params_of(sig)
    return [p.split(":", 1)[1].strip() for p in ps if ":" in p and not p.startswith("self:")]


def finish_call(m, x, call, form, callee="", args=()):
    want = return_type(m.sig)
    has = re.search(r"\)\s*->", x["sig"]) is not None
    if not want and has:
        return Body(form + "+discard", f"let _ = {call};", x["name"], x=x, callee=callee, args=args)
    return Body(form, call, x["name"], x=x, callee=callee, args=args)


def resolve(t, m, cfg, index, forwarded, rows, ignore_reject=False):
    """The body of one required method (F-F5 order: row, then form, then stand-in)."""
    tsnake = snake(t.name)
    sig, names = named_params(m.sig)
    args = ", ".join(["self"] + names) if names or True else "self"
    standin_name = ",".join(m.originals) if m.originals else f"{t.name}::{m.name}"
    # `func_XXXXXXXX` in code is a placeholder name to tools/lint_port.py (R-5.1): the message writes it with a space
    standin_name = re.sub(r"\b(func|D|unk)_([0-9A-Fa-f]{1,8})\b", r"\1 \2", standin_name)
    standin = f'not_ported!("{standin_name}", "{t.owner}")'
    if m.name in rows:
        return Body("row", f"crate::world::forward::overrides::{t.owner}::{tsnake}::{m.name}({args})", why="row")
    if t.owner not in forwarded:
        return Body("stand-in", standin, why="owner")
    field = cfg["state"].get(f"{t.name}::{m.name}")
    if field and not names and m.recv in ("&self", "&mut self"):  # form (e): a field read
        return Body("state", ("&mut " if m.recv == "&mut self" else "&") + f"self.{field}", why="state")
    if f"{t.name}::{m.name}" in cfg["reject"] and not ignore_reject:
        return Body("stand-in", standin, why="rejected: " + cfg["reject"][f"{t.name}::{m.name}"])
    if t.name in cfg["host"]["traits"]:
        return Body("host", f"self.host.{m.name}({', '.join(names)})", why="host")
    fs = m.functions
    if len(fs) == 0:
        return Body("stand-in", standin, why="none")
    if len(fs) > 1:
        return Body("stand-in", standin, why="many")
    cands = index.get(fs[0], [])
    fns = [x for x in cands if x["kind"] == "fn" and not x["private"]]
    if not fns and any(x["kind"] == "fn" for x in cands):
        return Body("stand-in", standin, why="private")
    if not fns:
        return method_form(t, m, cfg, cands, names, args, standin)
    x = fns[0]
    ci, mod, parent = module_of(x["crate_dir"], x["rel"])
    home = VIS.home(mod, x["name"]) if VIS is not None else mod
    if home is None:
        return Body("stand-in", standin, why="private")
    target = f"{home}::{x['name']}"
    n_params = len([n for n in names])
    if target_arity(x) - (1 if x["takes_world"] else 0) != n_params:
        return Body("stand-in", standin, why="arity")
    if x["takes_world"]:
        if m.recv != "&mut self":
            return Body("stand-in", standin, why="receiver")
        call = f"{target}({args})"
        form = "fn(world)"
    else:
        call = f"{target}({', '.join(names)})"
        form = "fn"
    want = return_type(m.sig)
    has = re.search(r"\)\s*->", x["sig"]) is not None
    if not want and has:
        call = f"let _ = {call};"
        form += "+discard"
    return Body(form, call, target, x=x, callee=target, args=names)


# --- the generated files ---------------------------------------------------------------------------------

HEADER = "//! Generated by `tools/gen_world_forwarding.py`; do not edit. Override rows are in `overrides/`.\n"


def emit_owner(owner, tlist, cfg, index, forwarded, sources_by_file, rows_of, stats):
    out = [HEADER]
    seen = collections.Counter()
    for t in tlist:
        n = seen[snake(t.name)]
        seen[snake(t.name)] += 1
        modname = snake(t.name) + (f"_{n + 1}" if n else "")
        rows = rows_of(t.owner, snake(t.name))
        lines = [f"mod {modname} {{", "    #![allow(unused_imports, unused_variables)]"]
        lines += ["    " + u for u in uses_of(t.crate_dir, t.rel, sources_by_file, used_names(t), t.public_module)]
        lines.append(f"    impl {trait_path(t)} for crate::world::World {{")
        for ty in t.assoc_types:
            key = f"{t.name}::{ty}"
            lines.append(f"        type {ty} = {cfg['associated'][key]};")
        for m in t.methods:
            body = resolve(t, m, cfg, index, forwarded, rows)
            stats.append((t.owner, t.name, m.name, body))
            sig, _ = named_params(m.sig)
            sig = absolutise(re.sub(r"\s*;\s*$", "", sig), t.ci, t.parent)
            lines.append(f"        {sig} {{ {body.text} }}")
        lines += ["    }", "}"]
        out.append("\n".join(lines))
    return "\n\n".join(out) + "\n"


def emit_all(traits, cfg, index, sources, hand):
    sources_by_file = {(c, r): text for c, r, text in sources}
    forwarded = set(cfg["owners"]["forwarded"])
    wt = world_traits(traits, cfg, hand)
    skipped = []
    by_owner = collections.defaultdict(list)
    for t in wt:
        if any(f"{t.name}::{ty}" not in cfg["associated"] for ty in t.assoc_types):
            skipped.append(t)
            continue
        if t.public_module is None or t.generics:
            skipped.append(t)  # not nameable from bt_game, or a generic trait (needs a config entry first)
            continue
        by_owner[t.owner].append(t)
    files, stats = {}, []

    def rows_of(owner, tsnake):
        return row_names(owner, tsnake)

    for owner in sorted(by_owner):
        files[f"{owner}.rs"] = emit_owner(
            owner, sorted(by_owner[owner], key=lambda t: (t.module, t.name)), cfg, index, forwarded,
            sources_by_file, rows_of, stats,
        )
    # markers
    markers = []
    names = collections.defaultdict(list)
    for t in traits:
        names[t.name].append(t)
    for name in cfg["marker"]["traits"]:
        cands = names.get(name, [])
        if len(cands) != 1:
            raise SystemExit(f"[marker] {name}: {len(cands)} traits of that name")
        markers.append(cands[0])
    bundles = sorted((t for t in traits if t.cls == "bundle" and not t.methods), key=lambda t: trait_path(t))
    mod_rs = [HEADER, "#![allow(unused_imports, unused_variables)]", ""]
    mod_rs.append(
        "/// The stand-in of a method whose original is not ported yet (C-F4): stops with the original's name (`func_8000ABCD` is\n"
        "/// written `func 8000ABCD`: the lint rejects the placeholder spelling in code) and its\n"
        "/// owner.\nmacro_rules! not_ported {\n    ($original:expr, $owner:expr) => {\n"
        '        panic!(concat!("not ported: ", $original, " (", $owner, ")"))\n    };\n}\n'
    )
    mod_rs += [f"mod {o};" for o in sorted(by_owner)]
    mod_rs.append("mod markers;")
    mod_rs.append("pub mod overrides;")
    mod_rs.append("")
    mod_rs.append("/// Compile-time check that the concrete world meets every bundle of every crate (F-F10, C-F7).")
    mod_rs.append("pub fn bundles_hold() {")
    mod_rs.append("    macro_rules! holds {")
    mod_rs.append("        ($($bundle:path),* $(,)?) => {$({")
    mod_rs.append("            fn needs<W: $bundle>() {}")
    mod_rs.append("            needs::<crate::world::World>();")
    mod_rs.append("        })*};")
    mod_rs.append("    }")
    mod_rs.append("    holds!(")
    mod_rs += [
        "        " + ("::" if trait_path(t).startswith("bt_") else "") + trait_path(t) + ","
        for t in bundles
        if not t.generics and t.public_module
    ]
    mod_rs.append("    );")
    mod_rs.append("}")
    files["mod.rs"] = "\n".join(mod_rs) + "\n"
    # the override rows' module tree (the rows themselves are hand-written)
    odir = FORWARD / "overrides"
    owners = sorted(d.name for d in odir.iterdir() if d.is_dir()) if odir.is_dir() else []
    files["overrides/mod.rs"] = HEADER + "\n" + "".join(f"pub mod {o};\n" for o in owners)
    for o in owners:
        rows = sorted(p.stem for p in (odir / o).glob("*.rs") if p.name != "mod.rs")
        files[f"overrides/{o}/mod.rs"] = HEADER + "\n" + "".join(f"pub mod {r};\n" for r in rows)
    files["markers.rs"] = HEADER + "\n" + "".join(
        f"impl {trait_path(t)} for crate::world::World {{}}\n" for t in markers
    )
    return files, stats, skipped, wt, bundles


def rustfmt(text):
    """The text as `cargo fmt` leaves it (the checked-in files must be `cargo fmt --check` clean)."""
    done = subprocess.run(
        ["rustfmt", "--edition", "2024", "--emit", "stdout"], input=text, capture_output=True, text=True
    )
    if done.returncode != 0:
        sys.exit("gen_world_forwarding: rustfmt failed: " + done.stderr[:500])
    # `--emit stdout` writes a file-name header line for stdin input on some versions
    out = done.stdout
    return out[out.index("\n") + 1 :] if out.startswith("stdin:") or out.startswith("<stdin>") else out


def write_or_check(files, check):
    """Write the generated files, or report the ones that differ (and the stale ones)."""
    files = {rel: rustfmt(text) for rel, text in files.items()}
    differing = []
    for rel, text in sorted(files.items()):
        path = FORWARD / rel
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            differing.append(rel)
            if not check:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
    # a generated file the output no longer contains
    for path in sorted(FORWARD.rglob("*.rs")):
        rel = str(path.relative_to(FORWARD)).replace(os.sep, "/")
        if rel not in files and path.read_text(encoding="utf-8").startswith(HEADER):
            differing.append(rel + " (stale)")
            if not check:
                path.unlink()
    if check and differing:
        print("gen_world_forwarding: out of date: " + ", ".join(differing), file=sys.stderr)
        return 1
    if not check:
        print(f"gen_world_forwarding: {len(files)} files, {len(differing)} changed")
    return 0


def report(traits, cfg, index, sources, hand):
    files, stats, skipped, wt, bundles = emit_all(traits, cfg, index, sources, hand)
    per = collections.defaultdict(collections.Counter)
    for owner, tname, mname, body in stats:
        per[owner]["methods"] += 1
        per[owner][body.form.split("+")[0] if body.form != "stand-in" else "stand-in"] += 1
        if body.form == "stand-in":
            per[owner]["why:" + body.why.split(":")[0]] += 1
    cols = ["methods", "row", "fn(world)", "fn", "method", "locator", "state", "host", "stand-in"]
    print("owner".ljust(30) + "traits".rjust(8) + "".join(c.rjust(11) for c in cols))
    total = collections.Counter()
    tr = collections.Counter(t.owner for t in wt)
    for o in sorted(per):
        print(o.ljust(30) + str(tr[o]).rjust(8) + "".join(str(per[o][c]).rjust(11) for c in cols))
        total.update(per[o])
    print("TOTAL".ljust(30) + str(sum(tr.values())).rjust(8) + "".join(str(total[c]).rjust(11) for c in cols))
    why = {k: v for k, v in total.items() if k.startswith("why:")}
    print("stand-ins by reason:", why)
    if skipped:
        print("not generated (associated types without a config entry, or not nameable):", [t.name for t in skipped])
    print("hand-written by W1 (skipped):", sorted(hand))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--report", action="store_true")
    args = ap.parse_args()
    global VIS
    sources = load_sources()
    VIS = Visibility(sources)
    traits = parse_traits(sources)
    cfg = load_config()
    classify(traits, sources, cfg["world"]["traits"])
    index = alias_index(sources)
    hand = hand_written(sources)
    if args.report:
        report(traits, cfg, index, sources, hand)
        return 0
    files, stats, skipped, wt, bundles = emit_all(traits, cfg, index, sources, hand)
    return write_or_check(files, args.check)


if __name__ == "__main__":
    sys.exit(main())
