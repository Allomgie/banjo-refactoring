#!/usr/bin/env python3
"""final/overlays.json + ofacts -> mapping/overlays.toml

Usage: build_ovl_toml.py <scratch_dir> <decomp_root> <out_toml>
"""
import json
import os
import sys

S, decomp, out = sys.argv[1], sys.argv[2], sys.argv[3]
reviewed = os.path.join(S, "final", "overlays_reviewed.json")
res = json.load(open(reviewed if os.path.exists(reviewed) else os.path.join(S, "final", "overlays.json")))
facts = json.load(open(os.path.join(S, "ofacts", "facts.json")))
missing = json.load(open(os.path.join(S, "ovl_index.json")))["missing"]
commit = os.popen(f"git -C {decomp} rev-parse HEAD").read().strip()


def s(v):
    return json.dumps(" ".join(str(v).split()), ensure_ascii=False)


def arr(xs):
    return "[" + ", ".join(s(x) for x in xs) + "]"


lines = [
    "# Mapping of the overlay translation units (TUs) to the Rust architecture.",
    "# Source of truth for docs/TU_MAP_OVERLAYS.md (generate with: python3 tools/gen_tu_map.py).",
    "# See docs/RULES.md (R-3.5, R-6.1, R-6.3) for how to change this file.",
    "",
    "[meta]",
    'decomp_repo = "https://github.com/Allomgie/banjo-tooie"',
    f"decomp_commit = {s(commit)}",
    'scope = "overlays"',
    'first_draft = "2026-10-20"',
    "group_depth = 2",
    "split_by_group = true",
    'source_note = ' + s(
        "TU layout from the decomp commit above. Function bodies came from the author's local, "
        "not yet published matches; asm_only lists the functions that were still assembly at the time "
        "(R_* entries are rodata, not code)."),
    "",
]
for tu in sorted(res):
    r = res[tu]
    f = facts[tu]
    asm_only = sorted(set(missing.get(tu[:-2], [])))
    # rodata (R_*) is listed in asm_only only, never as a function of a target
    for t in r["targets"]:
        if t["functions"] != "all":
            t["functions"] = [x for x in t["functions"] if not x.startswith("R_")]
    listed = sum(len(t["functions"]) for t in r["targets"] if t["functions"] != "all")
    n_funcs = max(f["n_funcs"] + len([a for a in asm_only if not a.startswith("R_")]), listed)
    lines += [
        "[[tu]]",
        f"path = {s(tu)}",
        f"group = {s(tu.split('/')[1])}",
        f"lines = {f['lines']}",
        f"functions = {n_funcs}",
        f"name = {s(r['suggested_name'])}",
        f"world = {s(r.get('world') or 'global')}",
        f"summary = {s(r['summary'])}",
        f"confidence = {s(r['confidence'])}",
        f"evidence = {s(r['evidence'])}",
        f"merge_with = {arr(r.get('merge_with') or [])}",
        f"rust_notes = {s(r.get('rust_notes', ''))}",
        f"asm_only = {arr(asm_only)}",
        f"open_questions = {s(r.get('open_questions', ''))}",
    ] + ([f"asm_review_note = {s(r['asm_review_note'])}"] if r.get("asm_review_note") else []) + [
        'status = "planned"',
    ]
    for t in r["targets"]:
        fn = t["functions"]
        lines += ["", "[[tu.target]]", f"module = {s(t['module'])}",
                  f"functions = {s('all') if fn == 'all' else arr(fn)}", f"what = {s(t['what'])}"]
    for a in r.get("asm_review", []):
        lines += ["", "[[tu.asm_review]]"] + [f"{k} = {s(a.get(k, ''))}" for k in
                                              ("function", "what", "module", "confidence", "evidence", "porting_note")]
    lines.append("")
open(out, "w").write("\n".join(lines))
print("written", out, len(res), "TUs")
