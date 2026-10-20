#!/usr/bin/env python3
"""Merge the asm-only review (aresults/) into final/overlays.json -> final/overlays_reviewed.json

Usage: apply_asm_review.py <scratch_dir>
"""
import glob
import json
import re
import sys

S = sys.argv[1]
ovl = json.load(open(S + "/final/overlays.json"))
facts = json.load(open(S + "/ofacts/facts.json"))
reviews, updates = [], []
for p in sorted(glob.glob(S + "/aresults/batch_*.json")):
    d = json.load(open(p))
    reviews += d["functions"]
    updates += d.get("tu_updates", [])

expected = [json.loads(l) for l in open(S + "/missing_functions.jsonl")]
got = {(r["tu"], r["function"]) for r in reviews}
lost = [e for e in expected if (e["tu"], e["function"]) not in got]
print("reviewed", len(got), "of", len(expected), "missing:", lost[:5])


def tu_functions(tu):
    """All function names of a TU: parsed C functions plus the GLOBAL_ASM ones."""
    sheet = S + "/ofacts/tu/" + tu[:-2].replace("/", "__") + ".md"
    text = open(sheet).read().split("## Called from")[0]
    names = re.findall(r"^- (\w+) \(\d+l\)", text, re.M)
    src = open(S + "/assembled/src/" + tu, errors="replace").read()
    names += re.findall(r'GLOBAL_ASM\("[^"]*/([^/"]+)\.s"\)', src)
    return [n for n in dict.fromkeys(names) if not n.startswith("R_")]


moved = 0
for r in reviews:
    tu = ovl[r["tu"]]
    tu.setdefault("asm_review", []).append({k: r.get(k, "") for k in
                                            ("function", "what", "module", "confidence", "evidence", "porting_note")})
    current = None
    for t in tu["targets"]:
        if t["functions"] == "all" or r["function"] in t["functions"]:
            current = t
            break
    if current is not None and current["module"] == r["module"]:
        continue
    # move the function to its new module
    if current is not None and current["functions"] == "all":
        current["functions"] = [f for f in tu_functions(r["tu"])]
    if current is not None:
        current["functions"] = [f for f in current["functions"] if f != r["function"]]
    dest = next((t for t in tu["targets"] if t["module"] == r["module"]), None)
    if dest is None:
        dest = {"module": r["module"], "functions": [], "what": r["what"]}
        tu["targets"].append(dest)
    if dest["functions"] != "all":
        dest["functions"].append(r["function"])
    moved += 1
for tu in ovl.values():
    tu["targets"] = [t for t in tu["targets"] if t["functions"] == "all" or t["functions"]]
    for t in tu["targets"]:
        if t["functions"] != "all" and len(tu["targets"]) == 1:
            t["functions"] = "all"
print("moved", moved)

for u in updates:
    tu = ovl.get(u["tu"])
    if not tu:
        print("unknown TU in update", u["tu"])
        continue
    for k in ("summary", "confidence", "open_questions"):
        if u.get(k):
            tu[k] = u[k]
    if u.get("note"):
        tu["asm_review_note"] = u["note"]
json.dump(ovl, open(S + "/final/overlays_reviewed.json", "w"), indent=1)
