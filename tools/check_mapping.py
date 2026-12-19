#!/usr/bin/env python3
"""Check the mappings in mapping/ for completeness and against a decomp checkout.

Usage:
    python3 tools/check_mapping.py coverage            every function of every TU in exactly one target
    python3 tools/check_mapping.py decomp <checkout>   compare TUs and functions with a decomp checkout
    python3 tools/check_mapping.py diff <rev>          list every field that differs from git revision <rev>
    python3 tools/check_mapping.py tree                the Rust module files in crates/ against the mapping
    python3 tools/check_mapping.py deferred [--wave n] the register of deferred functions (mapping/deferred.toml)

`coverage`, `decomp` and `tree` exit with status 1 when they find a gap. `decomp` reads the
checkout only; function names come from the parser of tools/extract_facts.py plus the
GLOBAL_ASM entries (rodata `R_*` is not a function).
"""
import re
import subprocess
import sys
import tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAPPINGS = ["core.toml", "overlays.toml"]
GLOBAL_ASM = re.compile(r'^#pragma GLOBAL_ASM\("([^"]+)"\)', re.M)
GLABEL = re.compile(r"^\s*glabel\s+(\w+)", re.M)


def load(name, rev=None):
    if rev is None:
        return tomllib.loads((ROOT / "mapping" / name).read_text(encoding="utf-8"))
    text = subprocess.run(["git", "-C", str(ROOT), "show", f"{rev}:mapping/{name}"],
                          capture_output=True, text=True, check=True).stdout
    return tomllib.loads(text)


def listed(tu):
    return [f for t in tu["target"] if t["functions"] != "all" for f in t["functions"]]


def coverage():
    problems = 0
    for name in MAPPINGS:
        data = load(name)
        tus = data["tu"]
        found = []
        for path, n in Counter(tu["path"] for tu in tus).items():
            if n > 1:
                found.append(f"{path}: listed {n} times")
        for tu in tus:
            targets = tu.get("target", [])
            names = listed(tu)
            if not targets:
                found.append(f"{tu['path']}: no target")
            elif any(t["functions"] == "all" for t in targets):
                if len(targets) > 1:
                    found.append(f"{tu['path']}: 'all' plus other targets")
            else:
                twice = sorted(f for f, n in Counter(names).items() if n > 1)
                if twice:
                    found.append(f"{tu['path']}: in two targets: {twice}")
                if len(set(names)) != tu["functions"]:
                    found.append(f"{tu['path']}: {len(set(names))} assigned, functions = {tu['functions']}")
        print(f"{name}: {len(tus)} TUs, {sum(t['functions'] for t in tus)} functions, "
              f"{len(data.get('non_c', []))} non-C units, {len(found)} problems")
        for line in found:
            print("  ", line)
        problems += len(found)
    return problems


def decomp_functions(checkout, path, parse, active_text):
    """Function names the matching build compiles from one decomp file: C definitions
    plus GLOBAL_ASM entries, both only from active #if/#else branches."""
    file = checkout / "src" / path
    funcs, _, raw = parse(str(file))
    names = [f["name"] for f in funcs]
    for entry in GLOBAL_ASM.findall(active_text(raw, keep_pragmas=True)):
        if entry.endswith(".inc"):
            inc = checkout / entry
            if inc.exists():
                names += GLABEL.findall(inc.read_text(encoding="utf-8", errors="replace"))
        elif not Path(entry).stem.startswith("R_"):
            names.append(Path(entry).stem)
    return names


def decomp(checkout):
    checkout = Path(checkout)
    # Reuse the parser of extract_facts.py (everything before its main loop).
    source = (ROOT / "tools" / "extract_facts.py").read_text(encoding="utf-8")
    argv, sys.argv = sys.argv, ["extract_facts.py", str(checkout), "/nonexistent"]
    ns = {"__name__": "extract_facts_defs", "__file__": str(ROOT / "tools" / "extract_facts.py")}
    exec(compile(source.split("\ntus = {}")[0], "extract_facts.py", "exec"), ns)
    sys.argv = argv

    mapped, non_c = {}, set()
    for name in MAPPINGS:
        data = load(name)
        mapped.update({tu["path"]: tu for tu in data["tu"]})
        non_c.update(u["unit"] for u in data.get("non_c", []))
    files = sorted(p.relative_to(checkout / "src").as_posix() for p in (checkout / "src").rglob("*.c"))
    unmapped = [p for p in files if p not in mapped and p not in non_c]
    missing = [p for p in mapped if p not in set(files)]
    gaps, unseen, counts = [], [], []
    for path in files:
        tu = mapped.get(path)
        if tu is None:
            continue
        defined = set(decomp_functions(checkout, path, ns["parse"], ns["active_text"]))
        names = set(listed(tu))
        has_all = any(t["functions"] == "all" for t in tu["target"])
        if names and not has_all and defined - names:
            gaps.append(f"{path}: {sorted(defined - names)}")
        if names - defined:
            unseen.append(f"{path}: {sorted(names - defined)}")
        n = len(names) if names and not has_all else len(defined)
        if n != tu["functions"]:
            counts.append(f"{path}: {n} found, functions = {tu['functions']}")
    report = [("C files in no TU and no non-C unit", unmapped),
              ("mapped TUs missing in the checkout", missing),
              ("functions in no target", gaps),
              ("count differs from the `functions` field", counts),
              ("listed names the parser does not see (check by hand: parser limits)", unseen)]
    for title, lines in report:
        print(f"{title}: {len(lines)}")
        for line in lines:
            print("  ", line)
    return len(unmapped) + len(missing) + len(gaps) + len(counts)


def walk(a, b, where, out):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)):
            if k not in a:
                out.append(f"{where}.{k}: added {b[k]!r}")
            elif k not in b:
                out.append(f"{where}.{k}: removed")
            else:
                walk(a[k], b[k], f"{where}.{k}", out)
    elif isinstance(a, list) and isinstance(b, list) and all(isinstance(x, dict) for x in a + b):
        for i in range(max(len(a), len(b))):
            if i >= len(a):
                out.append(f"{where}[{i}]: added {b[i]!r}")
            elif i >= len(b):
                out.append(f"{where}[{i}]: removed")
            else:
                walk(a[i], b[i], f"{where}[{i}]", out)
    elif a != b:
        out.append(f"{where}: {a!r} -> {b!r}")


def diff(rev):
    for name in MAPPINGS:
        old, new = load(name, rev), load(name)
        out = []
        for key in sorted(set(old) | set(new)):
            if key == "tu":
                # Name TUs by path, so a moved entry does not show as a change of every field.
                walk({t["path"]: t for t in old["tu"]}, {t["path"]: t for t in new["tu"]}, "tu", out)
            else:
                walk(old.get(key), new.get(key), key, out)
        print(f"{name}: {len(out)} differences")
        for line in out:
            print("  ", line)


# How deep the module tree of docs/ARCHITECTURE.md §3 goes below a module. Every
# mapping module needs a Rust file down to this depth; deeper modules (single
# actors, interactables, ...) are created when they are ported, because many of
# them become table rows or parameterised modules instead (ARCHITECTURE §4.13,
# §4.14, porting guide §1).
TREE_DEPTH = {"bt_audio::engine": 3, "bt_game::actors": 3, "bt_game::actors::player": 4,
              "bt_game::subsystems": 3, "bt_game::world": 3}

# Crate-root files of a game crate that no original TU maps to: the crate's own
# framework (wave-5 INTERFACE §3, the kind pattern). Keyed by crate directory, not
# by the shared bt_game namespace, so another game crate cannot reuse a name. Only
# the top-level file itself is allowed, not files below it. A new entry needs the
# author's go.
ROOT_FILES = {"bt-game-content": {"kind", "state", "actor_ids", "handlers"}}

# Module subtrees of a game crate that no original TU maps to: the concrete World's own
# machinery (wave 6, group 6-W). Keyed by crate directory, path inside src/ without
# ".rs". The listed file and every file below it are allowed. A listed tree must not
# also be a mapped module (checked), so a TU can never land behind an exception. A new
# entry needs the author's go and names its plan.
PORT_ONLY_TREES = {"bt-game": {
    "world/host": "6-W W1, the platform side",
    "world/load": "6-W W2, the ROM loader",
    "world/forward": "6-W W3, the generated forwarding and its override rows",
    "registry": "6-W W4, the registry's walk",
}}


def port_only(crate_dir, parts):
    path = "/".join(parts)[:-len(".rs")]
    return any(path == t or path.startswith(t + "/") for t in PORT_ONLY_TREES.get(crate_dir, ()))


def module_file(module, crate_of):
    crate = crate_of(module)
    crate_dir = ROOT / "crates" / ("bt-" + crate[len("bt_"):].replace("_", "-")) / "src"
    parts = module.split("::")[1:]
    return crate_dir.joinpath(*parts[:-1], parts[-1] + ".rs")


def tree():
    """Every mapping module has its file down to the depth of ARCHITECTURE §3, and every
    module file belongs to the mapping (a mapped module, a parent of one, or a file a
    mapped module is split into)."""
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(ROOT / "tools"))
    from gen_tu_map import crate_of
    modules = {t["module"] for name in MAPPINGS for tu in load(name)["tu"] for t in tu["target"]
               if t["module"].startswith("bt_")}
    known = {"::".join(m.split("::")[:i]) for m in modules for i in range(2, m.count("::") + 2)}
    problems = []
    required = set()
    for module in modules:
        parts = module.split("::")
        depth = 2
        while depth < len(parts) and "::".join(parts[:depth]) in TREE_DEPTH:
            depth = TREE_DEPTH["::".join(parts[:depth])]
        required.add("::".join(parts[:depth]))
    for crate_dir, trees in sorted(PORT_ONLY_TREES.items()):
        for t in sorted(trees):
            module = "bt_game::" + t.replace("/", "::")
            if module in known:
                problems.append(f"port-only tree {crate_dir}/src/{t} is also a mapped module {module}")
    for module in sorted(required):
        if not module_file(module, crate_of).exists():
            problems.append(f"missing module file for {module}: {module_file(module, crate_of).relative_to(ROOT)}")
    for file in sorted((ROOT / "crates").glob("*/src/**/*.rs")):
        rel = file.relative_to(ROOT / "crates")
        crate_dir, _, *parts = rel.parts
        if parts in (["lib.rs"], ["main.rs"]) or parts[0] == "bin":
            continue
        if len(parts) == 1 and parts[0][:-len(".rs")] in ROOT_FILES.get(crate_dir, ()):
            continue
        if port_only(crate_dir, parts):
            continue
        crate = "bt_" + crate_dir[len("bt-"):].replace("-", "_")
        root = "bt_game" if crate.startswith("bt_game") else crate
        module = "::".join([root, *parts[:-1], parts[-1][:-len(".rs")]])
        parent = module.rsplit("::", 1)[0]
        if module not in known and parent not in modules:
            problems.append(f"{rel}: {module} is not in the mapping")
    for p in problems:
        print(p)
    print(f"{len(required)} modules required at the depth of ARCHITECTURE §3, {len(problems)} problems")
    return problems


ALIAS = re.compile(r'#\[doc\(alias\s*(?:=\s*"([^"]+)"|\(([^)]*)\))\)\]')


def ported_names():
    """The original names that carry #[doc(alias)] somewhere in crates/."""
    names = set()
    for path in (ROOT / "crates").rglob("*.rs"):
        for single, several in ALIAS.findall(path.read_text(encoding="utf-8")):
            names.update([single] if single else re.findall(r'"([^"]+)"', several))
    return names


def deferred(wave=None):
    """Checks mapping/deferred.toml; returns the number of problems."""
    entries = tomllib.loads((ROOT / "mapping" / "deferred.toml").read_text(encoding="utf-8")).get("deferred", [])
    tus = {tu["path"]: tu for name in MAPPINGS for tu in load(name)["tu"]}
    ported = ported_names()
    problems, ready = [], []
    for e in entries:
        where = f"{e['tu']} ({', '.join(e['functions'])})"
        tu = tus.get(e["tu"])
        if tu is None:
            problems.append(f"{where}: no TU {e['tu']} in the mapping")
            continue
        all_listed = any(t["functions"] == "all" for t in tu["target"])
        for f in e["functions"]:
            if not all_listed and f not in listed(tu):
                problems.append(f"{where}: {f} is not a function of the TU in the mapping")
            if f in ported:
                problems.append(f"{where}: {f} is ported now; remove it from the entry")
        missing = [f for f in e["waits_for"] if f not in ported]
        steps = e.get("waits_for_step", [])
        if not missing:
            ready.append(f"{where}: ready" + (f", once {', '.join(steps)} exists" if steps else ""))
        if wave is not None and e["wave"] <= wave:
            problems.append(f"{where}: deferred to wave {e['wave']} and still open")
    for line in ready:
        print("  ", line)
    for line in problems:
        print("  ", line)
    print(f"deferred.toml: {len(entries)} entries, {sum(len(e['functions']) for e in entries)} functions, "
          f"{len(ready)} ready, {len(problems)} problems")
    return len(problems)


def main():
    args = sys.argv[1:]
    if args[:1] == ["coverage"]:
        sys.exit(1 if coverage() else 0)
    if args[:1] == ["deferred"] and len(args) in (1, 3) and (len(args) == 1 or args[1] == "--wave"):
        sys.exit(1 if deferred(int(args[2]) if len(args) == 3 else None) else 0)
    if args[:1] == ["decomp"] and len(args) == 2:
        sys.exit(1 if decomp(args[1]) else 0)
    if args[:1] == ["tree"]:
        sys.exit(1 if tree() else 0)
    if args[:1] == ["diff"] and len(args) == 2:
        diff(args[1])
        return
    sys.exit(__doc__)


if __name__ == "__main__":
    main()
