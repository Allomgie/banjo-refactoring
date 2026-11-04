#!/usr/bin/env python3
"""Writes the skeleton of a harness specification, and of its adapter, for one
Rust module (verification §4, porting guide §5).

Usage:
    python3 tools/spec_skeleton.py <module> <checkout> [--tu <path>]... [--as <submodule>] [--adapter <file>]
    python3 tools/spec_skeleton.py --check <spec>...

The first form reads the signatures of the module's functions from a decomp
checkout (as tools/dossier.py does) and writes
verification/specs/<module path>.toml, which it never overwrites. For a
submodule that ports part of a large module, --tu keeps only the parts from
these TUs and --as names the submodule, which also names the file
(`bt_core::math --tu core2/1ECA640.c --as bt_core::math::scalar`). Each
function gets its original name, the spec types of its parameters and return
value, and the callees it calls outside the module as a comment; each global
the TUs use gets a [[state]] entry; each struct type in a signature gets a
[[layout]] named after its catalogue entry. Everything the C cannot tell is
a TODO: the Rust names, the verification kind (R-6.5), the callee boundary
(R-7.4), the ranges and special values from the blueprint (R-7.3), the state
words that are really ROM, the layout fields.

With --adapter it also writes the skeleton of the adapter for port_tests in
the runner: one match arm per function, each a todo!() that names the inputs
and the return value.

The second form lists the TODO markers left in specifications and exits 1 if
there are any; a specification passes it before review.

The skeleton quotes no code, only symbol names and types, so it belongs in
this repository; the adapter belongs in the runner, outside it.
"""
import re
import sys
import tomllib
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from dossier import functions_of, mapping_parts, source_path, take_as, take_tus  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
SCALARS = {
    "u32": "u32", "s32": "i32", "u16": "u16", "s16": "i16", "u8": "u8", "s8": "i8",
    "f32": "f32", "float": "f32", "int": "i32", "unsigned int": "u32", "unsigned": "u32", "bool": "bool",
    "char": "i8", "unsigned char": "u8", "short": "i16", "unsigned short": "u16",
    "enum": "i32",
}
ACCESSOR = {"u32": "as_u32()", "i32": "as_i32()", "f32": "as_f32()"}
VALUE = {"u32": "U32", "i32": "I32", "u16": "U16", "i16": "I16", "u8": "U8", "i8": "I8",
         "f32": "F32", "bool": "Bool", "ptr": "Ptr"}
# An overlay's globals carry its name: D_80800530_glhittableDll.
GLOBAL = re.compile(r"\bD_[0-9A-F]{8}(?:_(?!\w*_t\b)[A-Za-z]\w*)?\b")
CALL = re.compile(r"\b(func_[0-9A-F]{8}|[a-z][A-Za-z0-9_]*)\s*\(")
KEYWORDS = {"if", "while", "for", "switch", "return", "sizeof", "do"}


def spec_type(c_type, catalogue):
    """The spec type of a C parameter or return type, or a TODO."""
    c_type = re.sub(r"\b(const|volatile|struct|union)\b", "", c_type).strip()
    c_type = re.sub(r"\s+", " ", c_type)
    if not c_type:
        return "TODO(implicit int)"
    pointers = c_type.count("*")
    base = c_type.replace("*", "").strip()
    if base.startswith("enum "):
        base = "enum"
    if pointers == 0:
        if base == "void":
            return None
        return SCALARS.get(base, f"TODO({base})")
    if pointers == 1 and base in SCALARS:
        return f"{SCALARS[base]}[TODO]"
    if pointers == 1 and base in catalogue:
        return f"{catalogue[base]['name']}*"
    if pointers == 1 and base != "void":
        return f"TODO({base})*"
    return "TODO(ptr)"


def parameters(signature):
    """(name, C type) of each parameter of a one-line signature."""
    inside = signature[signature.index("(") + 1:signature.rindex(")")].strip()
    if inside in ("", "void"):
        return []
    out = []
    for i, part in enumerate(p.strip() for p in inside.split(",")):
        # An array parameter is a pointer; `f32 m[4][4]` points to 16 floats.
        dims = re.findall(r"\[(\d*)\]", part)
        if dims:
            part = part[:part.index("[")].strip()
        m = re.match(r"(.*?)([A-Za-z_]\w*)$", part)
        c_type, name = (m.group(1), m.group(2)) if m and m.group(1).strip() else (part, f"arg{i}")
        count = None
        if dims:
            c_type += "*"
            if all(dims):
                count = 1
                for d in dims:
                    count *= int(d)
        out.append((name, c_type.strip(), count))
    return out


def toml_str(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def skeleton(module, checkout, tus=(), rust_module=None):
    parts = mapping_parts(module, tus)
    if not parts:
        sys.exit(f"no TU part targets {module}")
    types = tomllib.loads((ROOT / "mapping" / "types.toml").read_text(encoding="utf-8"))
    catalogue = {}
    for t in types.get("type", []):
        for ref in t.get("origin", []) + t.get("aliases", []):
            catalogue[ref.split(":")[-1]] = t

    functions, globals_used, tus = [], set(), []
    for tu, target in parts:
        path = source_path(checkout, tu["path"])
        if path is None:
            sys.exit(f"{tu['path']} is not in the checkout")
        tus.append(tu["path"])
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        wanted = None if target["functions"] == "all" else set(target["functions"])
        for name, sig, first, last in functions_of(path):
            if wanted is None or name in wanted:
                body = "\n".join(lines[first:last])
                functions.append((name, sig, body))
                globals_used |= set(GLOBAL.findall(body))
    own = {name for name, _, _ in functions}
    # An overlay's func_ names end in its section name (func_80800000_bsbansack).
    overlays = {m.group(1) for name in own if (m := re.match(r"func_8080[0-9A-F]{4}_(\w+)$", name))}
    in_overlay = any(t.startswith("overlays/") for t in tus)

    layouts, out = {}, []
    out += [
        f"# Harness specification for {module} (docs/VERIFICATION.md §4).",
        "# Skeleton from tools/spec_skeleton.py: replace every TODO, then",
        "# `python3 tools/spec_skeleton.py --check` passes. Ranges and special",
        "# values come from the decompiled C and its callers (R-7.3).",
        "",
        f"module = {toml_str(rust_module or module)}",
        f"tu = {toml_str(', '.join(dict.fromkeys(tus)))}",
    ]
    if in_overlay and len(overlays) == 1:
        out.append(f"overlay = {toml_str(overlays.pop())}")
    elif in_overlay:
        out += ["# TODO: the overlay's section name in the ELF (the suffix of its func_ names).",
                'overlay = "TODO"']
    out += [
        '# TODO: "snapshot" or another kind of verification_kinds (R-6.5).',
        'verification = "TODO"',
        '# TODO: "tu" (callees run for real, the default of R-7.4) or "function"',
        "# (stubs for hardware, OS and architecture interfaces only).",
        'callees = "TODO"',
        "cases = 500",
        "",
    ]
    for g in sorted(globals_used):
        out += [
            "# TODO: a [[state]] word (`type`), a block of structs (`layout`, `count`),",
            "# or a [[rom]] word read from the build.",
            "[[state]]",
            'name = "TODO"',
            f'global = "{g}"',
            'type = "TODO"',
            "",
        ]
    fn_lines = []
    for name, sig, body in functions:
        m = re.match(r"^(?:static\s+)?(.*?)\b" + re.escape(name) + r"\s*\(", sig)
        ret = spec_type(m.group(1), catalogue) if m else "TODO"
        if ret and ret.endswith("*"):
            ret = "ptr"
        if ret and "[" in ret:
            ret = "ptr"
        callees = sorted({c for c in CALL.findall(body) if c not in KEYWORDS and c not in own and c != name})
        fn_lines += ["[[function]]", f'original = "{name}"', f'rust = "TODO_{name}"']
        if ret:
            fn_lines.append(f'returns = "{ret}"')
        params = parameters(sig)
        if params:
            fn_lines.append("inputs = [")
            for pname, c_type, count in params:
                t = spec_type(c_type, catalogue) or "TODO(void)"
                if count and t.endswith("[TODO]"):
                    t = t.replace("[TODO]", f"[{count}]")
                if t.endswith("*") and not t.startswith("TODO"):
                    layouts[t[:-1]] = next(e for e in catalogue.values() if e["name"] == t[:-1])
                    fn_lines.append(f'  {{ name = "{pname}", type = "{t}" }},')
                else:
                    fn_lines.append(f'  {{ name = "{pname}", type = "{t}", range = "TODO", special = [] }},')
            fn_lines.append("]")
        if callees:
            fn_lines.append("# Calls outside the module: " + ", ".join(callees) + ".")
        fn_lines.append("")
    for lname, entry in sorted(layouts.items()):
        size = entry.get("size")
        out += [
            f"# TODO: the fields the functions read or write ({entry.get('module', '?')}).",
            "[[layout]]",
            f'name = "{lname}"',
            f"size = {size}" if isinstance(size, int) else "size = 0  # TODO: the size",
            "fields = [",
            '  { offset = 0, type = "TODO", name = "TODO" },',
            "]",
            "",
        ]
    return "\n".join(out + fn_lines).rstrip() + "\n", functions


def adapter(module, spec_rel, functions, spec_text):
    spec = {f["original"]: f for f in tomllib.loads(spec_text).get("function", [])}
    name = module.split("::")[-1]
    out = [
        f"//! Adapter for `{module}` (specification",
        f"//! `{spec_rel}`).",
        "//! Skeleton from tools/spec_skeleton.py: write the state words into the",
        "//! Rust value, call the port in each arm, write the state back.",
        "",
        "use mips_runner::harness::{catch, simple, Candidate, Datum, Object, Value};",
        "use mips_runner::spec::{FunctionSpec, SpecFile};",
        "",
        f'pub const SPEC: &str = "{spec_rel}";',
        "",
        f"/// The candidate for every function of the `{name}` specification.",
        "// TODO: remove the allow once every arm calls the port.",
        "#[allow(unreachable_code)]",
        "pub fn candidate(_file: &SpecFile) -> Box<Candidate<'static>> {",
        "    simple(Box::new(",
        "        move |function: &FunctionSpec,",
        "              _rom: &[Value],",
        "              _state: &mut Vec<Value>,",
        "              _inputs: &mut Vec<Datum>,",
        "              _objects: &mut Vec<Object>| {",
        "            // TODO: build the Rust state from `_state` (in the order of [[state]]).",
        "            let result = catch(|| match function.rust.as_str() {",
    ]
    for fname, _, _ in functions:
        f = spec.get(fname, {})
        args = []
        for i, inp in enumerate(f.get("inputs", [])):
            t = inp["type"]
            if t in ACCESSOR:
                args.append(f"_inputs[{i}].{ACCESSOR[t]}")
            elif t.endswith("*"):
                args.append(f"&mut _objects[_inputs[{i}].object()]")
            elif "[" in t:
                args.append(f"_inputs[{i}].array_mut()")
            else:
                args.append(f"_inputs[{i}] /* {t} */")
        ret = f.get("returns")
        call = f"todo!(\"{fname}({', '.join(args).replace(chr(34), '')})\")"
        arm = f"Some(Value::{VALUE[ret]}({call}))" if ret in VALUE else f"{{ let () = {call}; None }}"
        out.append(f'                "TODO_{fname}" => {arm},')
    out += [
        '                other => panic!("no adapter for {other}"),',
        "            });",
        "            // TODO: write the Rust state back into `_state`.",
        "            result",
        "        },",
        "    ))",
        "}",
        "",
    ]
    return "\n".join(out)


def check(paths):
    left = 0
    for p in paths:
        for number, line in enumerate(Path(p).read_text(encoding="utf-8").splitlines(), 1):
            if "TODO" in line:
                print(f"{p}:{number}: {line.strip()}")
                left += 1
    print(f"{len(paths)} files, {left} TODO markers")
    sys.exit(1 if left else 0)


def main():
    args = sys.argv[1:]
    tus = take_tus(args)
    name = take_as(args)
    if args[:1] == ["--check"] and len(args) > 1:
        check(args[1:])
    adapter_path = None
    if "--adapter" in args:
        i = args.index("--adapter")
        adapter_path = Path(args[i + 1]).resolve()
        args = args[:i] + args[i + 2:]
    if len(args) != 2:
        sys.exit(__doc__)
    module, checkout = args[0], Path(args[1]).resolve()
    name = name or module
    spec_rel = "verification/specs/" + name.replace("::", "/") + ".toml"
    spec_path = ROOT / spec_rel
    if spec_path.exists():
        sys.exit(f"{spec_rel} exists; the skeleton never overwrites a specification")
    if adapter_path and adapter_path.exists():
        sys.exit(f"{adapter_path} exists; the skeleton never overwrites an adapter")
    text, functions = skeleton(module, checkout, tus, name)
    spec_path.parent.mkdir(parents=True, exist_ok=True)
    spec_path.write_text(text, encoding="utf-8")
    print(f"wrote {spec_rel} ({len(functions)} functions)")
    if adapter_path:
        adapter_path.parent.mkdir(parents=True, exist_ok=True)
        adapter_path.write_text(adapter(name, spec_rel, functions, text), encoding="utf-8")
        print(f"wrote {adapter_path}")


if __name__ == "__main__":
    main()
