#!/usr/bin/env python3
"""Build the assembled overlay sources and the overlay function index.

Usage: assemble_overlays.py <work_dir> <decomp_root> <perfect_matches_dir>

<perfect_matches_dir> is the author's local folder of matched functions, one .c file per
function, in any sub-folder layout that ends in .../overlays/<group>/.../<tu>/<function>.c.

Writes:
  <work_dir>/ovl_index.json         {"zip": {tu: {function: path}}, "missing": {tu: [function, ...]}}
  <work_dir>/assembled/{src,include} a copy of the decomp tree in which every GLOBAL_ASM line of an
                                     overlay TU is replaced by its matched function (if there is one)
Nothing in the decomp checkout is modified.
"""
import json
import os
import re
import shutil
import sys
from collections import defaultdict

W, decomp, Z = sys.argv[1], sys.argv[2], sys.argv[3]
PAT = re.compile(r'#pragma GLOBAL_ASM\("[^"]*/([^/"]+)\.s"\)')

# Index the matched functions. Prefer a hand/permuter match over the bulk "nonmatchings" pipeline.
index = defaultdict(dict)
for dp, _, fs in os.walk(Z):
    for f in fs:
        if not f.endswith(".c"):
            continue
        p = os.path.relpath(os.path.join(dp, f), Z)
        m = re.search(r"(overlays/[^/]+/(?:[^/]+/)*?[^/]+)/([^/]+)\.c$", p)
        if not m:
            continue
        cur = index[m.group(1)].get(m.group(2))
        if cur is None or (cur.startswith("nonmatchings") and not p.startswith("nonmatchings")):
            index[m.group(1)][m.group(2)] = p

A = os.path.join(W, "assembled")
shutil.rmtree(A, ignore_errors=True)
shutil.copytree(os.path.join(decomp, "src"), os.path.join(A, "src"))
shutil.copytree(os.path.join(decomp, "include"), os.path.join(A, "include"))

missing = defaultdict(list)
inserted = 0
for dp, _, fs in os.walk(os.path.join(A, "src", "overlays")):
    for f in fs:
        if not f.endswith(".c"):
            continue
        p = os.path.join(dp, f)
        tu = os.path.relpath(p, os.path.join(A, "src"))[:-2]

        def replace(mo):
            global inserted
            fn = mo.group(1)
            src = index.get(tu, {}).get(fn)
            if src:
                inserted += 1
                body = open(os.path.join(Z, src), errors="replace").read()
                return f"/* --- {fn} (from {src.split('/')[0]}) --- */\n" + body
            missing[tu].append(fn)
            return f"/* --- {fn}: NOT YET DECOMPILED (asm only) --- */\n" + mo.group(0)

        text = open(p, errors="replace").read()
        open(p, "w").write(PAT.sub(replace, text))

json.dump({"zip": {k: dict(v) for k, v in index.items()}, "missing": missing},
          open(os.path.join(W, "ovl_index.json"), "w"), indent=0)
print("inserted", inserted, "still asm", sum(len(v) for v in missing.values()))
