#!/usr/bin/env python3
"""Writes the dossier of one Rust module: what a porter (a person or an agent)
needs to read before porting it (porting guide §4).

Usage:
    python3 tools/dossier.py <module> <decomp checkout> <out dir> [--tu <path>]... [--as <submodule>]

<module> is a module path of the mapping, for example bt_core::math. For a
submodule that ports part of a large module, --tu keeps only the parts from
these TUs and --as names the submodule, which also names the file:
`bt_core::math --tu core2/1ECA640.c --as bt_core::math::scalar`. The
dossier lists, for every TU part that feeds the module:
- the mapping entry (summary, evidence, notes, open questions, status);
- the functions with their signatures and line ranges in the source;
- the callers of each function elsewhere in the decomp;
- the globals the TU uses, and the struct types in its signatures with
  their catalogue entries and declarations.

The dossier quotes signatures and names from the decomp, so it is written
outside this repository only (R-1.9); the tool refuses an out dir inside
it. The porter reads the C sources at the paths given.
"""
import re
import sys
import tomllib
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# A definition at column 0: an optional return type (K&R functions have
# none), the name, and parameters that may hold one level of parentheses
# (a function pointer such as `f32 (*ease)(f32)`).
SIGNATURE = re.compile(
    r"^(?:(?P<ret>[A-Za-z_][\w\s\*]*?)\s*\b)?(?P<name>func_[0-9A-F]{8}|[a-z]\w*)\s*"
    r"\((?P<params>(?:[^()]|\([^()]*\))*)\)\s*$"
)
KR_DECLARATION = re.compile(r"^\s*[A-Za-z_][\w\s\*\[\]]*;\s*$")
KEYWORDS = {"if", "while", "for", "switch", "return", "sizeof", "do", "else"}
# An overlay's globals carry its name: D_80800530_glhittableDll.
GLOBAL = re.compile(r"\bD_[0-9A-F]{8}(?:_(?!\w*_t\b)[A-Za-z]\w*)?\b")
TYPE_IN_SIG = re.compile(r"\b([A-Z]\w+)\s*\*")


def mapping_parts(module, tus=()):
    """The TU parts that feed the module, only those of `tus` if given."""
    parts = []
    for name in ("core.toml", "overlays.toml"):
        for tu in tomllib.loads((ROOT / "mapping" / name).read_text(encoding="utf-8"))["tu"]:
            if tus and tu["path"] not in tus:
                continue
            for target in tu["target"]:
                if target["module"] == module or target["module"].startswith(module + "::"):
                    parts.append((tu, target))
    return parts


def take_tus(args):
    """Removes every `--tu <path>` from the arguments and returns the paths."""
    tus = []
    while "--tu" in args:
        i = args.index("--tu")
        tus.append(args[i + 1])
        del args[i:i + 2]
    return tus


def take_as(args):
    """Removes `--as <module>` from the arguments and returns the module, or None."""
    if "--as" not in args:
        return None
    i = args.index("--as")
    name = args[i + 1]
    del args[i:i + 2]
    return name


def source_path(checkout, tu_path):
    for prefix in ("src", "src/overlays"):
        p = checkout / prefix / tu_path
        if p.exists():
            return p
    return None


def functions_of(path):
    """(name, signature, first line, last line) of every definition."""
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    out = []
    i = 0
    while i < len(lines):
        # A signature may run over several lines (long parameter lists) and
        # may end with the opening brace.
        text, k = lines[i], i
        while (text.count("(") > text.count(")") and k + 1 < len(lines) and k - i < 6
               and lines[i][:1].isalpha()):
            k += 1
            text += " " + lines[k].strip()
        brace = text.rstrip().endswith("{")
        m = SIGNATURE.match(re.sub(r"\s+", " ", text.rstrip().rstrip("{").rstrip()))
        if brace:
            body = k
        else:
            # K&R parameter declarations may stand between the signature and `{`.
            body = k + 1
            while m and body < len(lines) and KR_DECLARATION.match(lines[body]):
                body += 1
        if (m and m.group("name") not in KEYWORDS and body < len(lines)
                and (brace or lines[body].strip() == "{")):
            depth, j = 0, body
            while j < len(lines):
                depth += lines[j].count("{") - lines[j].count("}")
                if depth == 0:
                    break
                j += 1
            signature = re.sub(r"\s+", " ", text.rstrip().rstrip("{").strip())
            # The body is lines[first:last], so it starts after the signature;
            # with the brace on the signature line it starts on that line.
            first = body if brace else k + 1
            out.append((m.group("name"), signature, first, j + 1))
            i = j
        i += 1
    return out


def main():
    args = sys.argv[1:]
    tus = take_tus(args)
    target_name = take_as(args)
    if len(args) != 3:
        sys.exit(__doc__)
    module, checkout, out = args[0], Path(args[1]).resolve(), Path(args[2]).resolve()
    if out == ROOT or ROOT in out.parents:
        sys.exit("the dossier quotes the decomp and must be written outside the repository (R-1.9)")
    parts = mapping_parts(module, tus)
    if not parts:
        sys.exit(f"no TU part targets {module}" + (f" from {', '.join(tus)}" if tus else ""))
    catalogue = tomllib.loads((ROOT / "mapping" / "types.toml").read_text(encoding="utf-8"))
    by_origin = {}
    for t in catalogue.get("type", []):
        for ref in t.get("origin", []) + t.get("aliases", []):
            by_origin[ref.split(":")[-1]] = t

    # Who calls what, across the whole decomp.
    sources = sorted((checkout / "src").rglob("*.c"))
    texts = {p: p.read_text(encoding="utf-8", errors="replace") for p in sources}
    called_in = defaultdict(set)
    for p, text in texts.items():
        for name in set(re.findall(r"\b([A-Za-z_]\w*)\s*\(", text)):
            called_in[name].add(p)

    lines = [f"# Dossier: {target_name or module}", "", f"Decomp checkout: `{checkout}`. Generated by tools/dossier.py; "
             "quotes the decomp, so it stays outside the repository (R-1.9).", ""]
    for tu, target in parts:
        path = source_path(checkout, tu["path"])
        lines += [f"## {tu['path']} → `{target['module']}`", ""]
        for key in ("summary", "evidence", "rust_notes", "open_questions", "status", "verification"):
            if tu.get(key):
                lines.append(f"- **{key}:** {tu[key]}")
        if target.get("what"):
            lines.append(f"- **this part:** {target['what']}")
        lines.append("")
        if path is None:
            lines += ["(source not found in the checkout)", ""]
            continue
        lines.append(f"Source: `{path.relative_to(checkout)}`")
        lines.append("")
        wanted = None if target["functions"] == "all" else set(target["functions"])
        funcs = [f for f in functions_of(path) if wanted is None or f[0] in wanted]
        lines += ["| Function | Lines | Signature | Called from |", "|---|---|---|---|"]
        for name, sig, first, last in funcs:
            callers = sorted(str(p.relative_to(checkout / "src")) for p in called_in.get(name, ()) if p != path)
            shown = ", ".join(callers[:8]) + (f", … ({len(callers)} TUs)" if len(callers) > 8 else "")
            lines.append(f"| `{name}` | {first}–{last} | `{sig}` | {shown or '—'} |")
        text = texts.get(path, "")
        globals_used = sorted(set(GLOBAL.findall(text)))
        if globals_used:
            lines += ["", "Globals used: " + ", ".join(f"`{g}`" for g in globals_used)]
        types_used = sorted({t for _, sig, _, _ in funcs for t in TYPE_IN_SIG.findall(sig)})
        if types_used:
            lines += ["", "Struct types in the signatures:"]
            for t in types_used:
                entry = by_origin.get(t)
                note = f"catalogue `{entry['name']}` ({entry.get('module', '?')}, size {entry.get('size', '?')})" if entry else "no catalogue entry"
                lines.append(f"- `{t}`: {note}")
        lines.append("")
    out.mkdir(parents=True, exist_ok=True)
    file = out / ((target_name or module).replace("::", "__") + ".md")
    file.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {file} ({len(parts)} TU parts)")


if __name__ == "__main__":
    main()
