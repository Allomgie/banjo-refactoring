#!/usr/bin/env python3
"""Extract per-TU facts (functions, calls, callers, strings) from the decomp C sources.

Usage: python3 tools/extract_facts.py [--overlays] <path to banjo-tooie decomp checkout> <out_dir>

Parses every C TU under src/ (boot, core1, core2, overlays), resolves calls
between TUs, and writes <out_dir>/facts.json plus one fact sheet
<out_dir>/tu/<segment>__<name>.md per boot/core1/core2 TU
(with --overlays: per overlay TU as well). These fact sheets
were the starting point for mapping/core.toml (see docs/ARCHITECTURE.md, §8).
Read-only on the decomp checkout.
"""
import json
import os
import re
import sys
from collections import defaultdict

sys.dont_write_bytecode = True  # no __pycache__ in tools/ from the import below
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from preprocess import active_text  # noqa: E402  (shared with check_mapping/types_collect)

args = [a for a in sys.argv[1:] if not a.startswith("--")]
with_overlays = "--overlays" in sys.argv
root, out = args[0], args[1]
SRC = os.path.join(root, "src")

KEYWORDS = {"if", "while", "for", "switch", "return", "sizeof", "do", "else", "case"}
IDENT_CALL = re.compile(r"\b([A-Za-z_]\w*)\s*\(")
IDENT = re.compile(r"\b([A-Za-z_]\w*)\b")
FUNC_HEAD = re.compile(r"([A-Za-z_]\w*)\s*\(([^()]*(?:\([^()]*\)[^()]*)*)\)\s*$")
# A function that returns a function pointer: `void (*name(params))(args)`.
FPTR_RET_HEAD = re.compile(r"\(\s*\*\s*([A-Za-z_]\w*)\s*\((.*)\)\s*\)\s*\([^()]*\)\s*$", re.S)
KR_HEAD = re.compile(r"([A-Za-z_]\w*)\s*\(([\w\s,]*)\)\s*[A-Za-z_][^()]*$")
# The same, when the first parameter declaration is a function pointer.
KR_HEAD_FPTR = re.compile(r"([A-Za-z_]\w*)\s*\(([\w\s,]*)\)\s*[A-Za-z_][\w\s\*]*"
                          r"\(\s*\*\s*\w+\s*\)\s*\([^()]*\)\s*$")
# A K&R parameter declaration of a function pointer: `void (*param_1)(PlayerState *)`.
KR_FPTR_PARAM = re.compile(r"^[\w\s\*]+\(\s*\*\s*\w+\s*\)\s*\([^()]*\)$")


def drop_preprocessor(code):
    """Remove preprocessor lines and the branches the matching build does not compile."""
    return active_text(code)


def strip(code):
    """Remove comments, collect string literals, blank out strings."""
    strings = []
    res = []
    i, n = 0, len(code)
    while i < n:
        c = code[i]
        if code.startswith("//", i):
            j = code.find("\n", i)
            i = n if j < 0 else j
        elif code.startswith("/*", i):
            j = code.find("*/", i + 2)
            seg = code[i:(n if j < 0 else j + 2)]
            res.append("\n" * seg.count("\n"))
            i = n if j < 0 else j + 2
        elif c == '"':
            j = i + 1
            while j < n and code[j] != '"':
                j += 2 if code[j] == "\\" else 1
            strings.append(code[i + 1:j])
            res.append('""')
            i = j + 1
        elif c == "'":
            j = i + 1
            while j < n and code[j] != "'":
                j += 2 if code[j] == "\\" else 1
            res.append("0")
            i = j + 1
        else:
            res.append(c)
            i += 1
    return "".join(res), strings


def parse(path):
    raw = open(path, encoding="utf-8", errors="replace").read()
    code, strings = strip(raw)
    code = drop_preprocessor(code)
    funcs = []   # (name, start_line, nlines, calls)
    top_idents = set()
    depth = 0
    buf = []     # top-level text since last ';' or '}'
    prev = []    # previous top-level statements (for K&R definitions)
    cur = None
    body = []
    line = 1
    for ch in code:
        if ch == "\n":
            line += 1
        if depth == 0:
            if buf.count("(") > buf.count(")"):
                # Inside a parameter list: braces and semicolons belong to a parameter
                # (for example a struct passed by value), not to the top level.
                buf.append(ch)
                continue
            if ch == "{":
                head = "".join(buf).strip()
                m = FUNC_HEAD.search(head) or FPTR_RET_HEAD.search(head)
                if not head:
                    for st in reversed(prev[-8:]):
                        mk = KR_HEAD.search(st) or KR_HEAD_FPTR.search(st)
                        if mk:
                            m = mk
                            break
                        if "(" in st and not KR_FPTR_PARAM.match(st):
                            break
                if m and m.group(1) not in KEYWORDS and "=" not in head.split("(")[0]:
                    cur = (m.group(1), line)
                    body = []
                else:
                    cur = None
                    top_idents.update(IDENT.findall(head))
                buf = []
                prev = []
                depth = 1
                continue
            if ch == ";":
                top_idents.update(IDENT.findall("".join(buf)))
                prev.append("".join(buf).strip())
                buf = []
                continue
            buf.append(ch)
        else:
            if ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
                if depth == 0:
                    if cur:
                        text = "".join(body)
                        calls = [c for c in IDENT_CALL.findall(text) if c not in KEYWORDS]
                        idents = set(IDENT.findall(text))
                        funcs.append({
                            "name": cur[0], "line": cur[1],
                            "nlines": line - cur[1] + 1,
                            "calls": calls, "idents": sorted(idents),
                        })
                    cur = None
                    buf = []
                    continue
            if cur:
                body.append(ch)
    return funcs, strings, raw


tus = {}
for seg in ["boot", "core1", "core2", "overlays"]:
    for dp, _, fs in os.walk(os.path.join(SRC, seg)):
        for f in sorted(fs):
            if not f.endswith(".c"):
                continue
            p = os.path.join(dp, f)
            rel = os.path.relpath(p, SRC)
            funcs, strings, raw = parse(p)
            tus[rel] = {"segment": seg, "path": "src/" + rel, "funcs": funcs,
                        "strings": strings, "lines": raw.count("\n") + 1}

def_of = {}
for rel, t in tus.items():
    for fn in t["funcs"]:
        def_of.setdefault(fn["name"], rel)
# Calls into an overlay go through a syscall trampoline named "_<entrypoint>".
for name in [n for n in def_of if "_entrypoint_" in n]:
    def_of.setdefault("_" + name, def_of[name])

callers = defaultdict(lambda: defaultdict(set))   # tu -> caller_tu -> {funcs}
callees = defaultdict(lambda: defaultdict(set))
for rel, t in tus.items():
    for fn in t["funcs"]:
        for c in set(fn["calls"]):
            d = def_of.get(c)
            if d and d != rel:
                callees[rel][d].add(c)
                callers[d][rel].add(c)

GBI = re.compile(r"\bg(SP|DP|sSP|sDP)\w+")
LIBULTRA = re.compile(r"\b(os[A-Z]\w*|gu[A-Z]\w*|al[A-Z]\w*|n_al\w*|mus\w*)\b")

os.makedirs(os.path.join(out, "tu"), exist_ok=True)
facts = {}
for rel, t in tus.items():
    if t["segment"] == "overlays" and not with_overlays:
        continue
    raw = open(os.path.join(SRC, rel), encoding="utf-8", errors="replace").read()
    gbi = sorted(set(m.group(0) for m in GBI.finditer(raw)))
    libu = sorted(set(LIBULTRA.findall(raw)))
    named = [f["name"] for f in t["funcs"] if not f["name"].startswith("func_")]
    ext_unresolved = set()
    for fn in t["funcs"]:
        for c in fn["calls"]:
            if c not in def_of:
                ext_unresolved.add(c)
    by_caller = {k: sorted(v) for k, v in callers[rel].items()}
    ovl_groups = sorted(set(k.split("/")[1] for k in by_caller if k.startswith("overlays/")))
    facts[rel] = {
        "path": t["path"], "segment": t["segment"], "lines": t["lines"],
        "n_funcs": len(t["funcs"]), "named_funcs": named,
        "callee_tus": {k: sorted(v) for k, v in callees[rel].items()},
        "caller_tus": by_caller, "overlay_caller_groups": ovl_groups,
        "unresolved_calls": sorted(ext_unresolved), "gbi_macros": gbi,
        "libultra": libu, "strings": t["strings"][:40],
    }
    name = rel.replace("/", "__").replace(".c", "")
    with open(os.path.join(out, "tu", name + ".md"), "w") as fh:
        fh.write(f"# {t['path']}  ({t['lines']} lines, {len(t['funcs'])} funcs)\n\n")
        fh.write("## Functions (name, lines, cross-TU callees)\n")
        for fn in t["funcs"]:
            ext = sorted(set(c for c in fn["calls"] if def_of.get(c) and def_of[c] != rel))
            ext_s = ", ".join(f"{c}@{def_of[c]}" for c in ext[:12])
            fh.write(f"- {fn['name']} ({fn['nlines']}l) -> {ext_s}\n")
        fh.write("\n## Called from (TU: functions)\n")
        for k, v in sorted(by_caller.items()):
            fh.write(f"- {k}: {', '.join(v[:10])}\n")
        fh.write(f"\n## Unresolved calls (libultra / asm / undecompiled)\n{', '.join(sorted(ext_unresolved)[:60])}\n")
        fh.write(f"\n## GBI macros\n{', '.join(gbi)}\n\n## libultra-ish\n{', '.join(libu)}\n")
        fh.write("\n## Strings\n" + "\n".join("- " + s for s in t["strings"][:40]) + "\n")

json.dump(facts, open(os.path.join(out, "facts.json"), "w"), indent=1)
print(len(facts), "TUs;", sum(f["n_funcs"] for f in facts.values()), "functions")
