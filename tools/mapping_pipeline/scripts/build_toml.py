#!/usr/bin/env python3
"""Merge agent results + facts + non-C units into mapping/core.toml.

Usage: build_toml.py <scratch_dir> <decomp_root> <out_toml> [overrides.json]
"""
import glob
import json
import os
import re
import sys

S, decomp, out = sys.argv[1], sys.argv[2], sys.argv[3]
overrides = json.load(open(sys.argv[4])) if len(sys.argv) > 4 else {}
facts = json.load(open(os.path.join(S, "facts", "facts.json")))
order = json.load(open(os.path.join(S, "batches.json")))["order"]
non_c = json.load(open(os.path.join(S, "non_c.json")))

results = json.load(open(os.path.join(S, "final", "all.json")))
for k, v in overrides.items():
    results.setdefault(k, {}).update(v)

# ROM offsets from the splat config
rom = {}
seg = None
for l in open(os.path.join(decomp, "baserom.us.yaml")):
    m = re.match(r"\s*- name: (\w+)", l)
    if m:
        seg = m.group(1)
    m = re.match(r"\s*- \[0x([0-9A-F]+), c, ([\w./]+)\]", l)
    if m:
        rom.setdefault(f"{seg}/{m.group(2)}.c", "0x" + m.group(1))


def s(v):
    return json.dumps(" ".join(str(v).split()), ensure_ascii=False)


def arr(xs):
    return "[" + ", ".join(s(x) for x in xs) + "]"


lines = [
    "# Mapping of the original translation units (TUs) to the Rust architecture.",
    "# Source of truth for docs/TU_MAP.md (generate with: python3 tools/gen_tu_map.py).",
    "# See docs/RULES.md (R-3.5, R-6.1, R-6.3) for how to change this file.",
    "",
    "[meta]",
    'decomp_repo = "https://github.com/Allomgie/banjo-tooie"',
    f'decomp_commit = {s(os.popen(f"git -C {decomp} rev-parse HEAD").read().strip())}',
    'scope = "boot, core1, core2"',
    'first_draft = "2026-10-20"',
    "",
]
missing = []
for tu in order:
    r = results.get(tu)
    f = facts[tu]
    if not r:
        missing.append(tu)
        continue
    lines += [
        "[[tu]]",
        f"path = {s(tu)}",
        f"segment = {s(f['segment'])}",
        f"rom = {s(rom.get(tu, ''))}",
        f"lines = {f['lines']}",
        f"functions = {f['n_funcs']}",
        f"name = {s(r['suggested_name'])}",
        f"summary = {s(r['summary'])}",
        f"confidence = {s(r['confidence'])}",
        f"evidence = {s(r['evidence'])}",
        f"merge_with = {arr(r.get('merge_with') or [])}",
        f"rust_notes = {s(r.get('rust_notes', ''))}",
        f"open_questions = {s(r.get('open_questions', ''))}",
        'status = "planned"',
    ]
    for t in r["targets"]:
        fn = t["functions"]
        lines += [
            "",
            "[[tu.target]]",
            f"module = {s(t['module'])}",
            f"functions = {s('all') if fn == 'all' else arr(fn)}",
            f"what = {s(t['what'])}",
        ]
    lines.append("")
for u in non_c:
    lines += ["[[non_c]]"] + [f"{k} = {s(v)}" for k, v in u.items()] + [""]

open(out, "w").write("\n".join(lines))
print("written", out, "missing:", missing)
