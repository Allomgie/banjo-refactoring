#!/usr/bin/env python3
"""Classify every type definition of a decomp checkout; write mapping/types_local.toml.

Usage: python3 tools/types_classify.py <path to decomp checkout> [--check]

Reads the checkout (read-only) through tools/types_collect.py and the curated
catalogue mapping/types.toml, and gives every struct, union and enum definition
one class:

  canonical   origin of a curated type in types.toml
  alias       a view of a curated type (curated list, or found below)
  cast_view   a struct cast onto an offset inside a curated type (curated list)
  header      defined in a header but not curated yet
  kind_state  cast onto Actor.local (actorData, +0x18): the state of one actor kind
  local_data  assigned from func_80100094/func_801000D8: a per-actor heap block
  layout      matches a header type field by field: >= 3 fields, no conflict, at least
              one matched field with a real name, between half and the full size, and
              the TU includes the header that defines it
  shared      the same layout (size, field places and types, names ignored) occurs
              in several TUs: a candidate for one shared type; `group` names it
  private     a type of its own TU, no evidence that it views anything else
  anonymous   a definition without a name (nested in another definition)

Curated decisions in types.toml always win. The output is generated; never edit
it by hand. Both modes also validate the curated catalogue: every origin, alias and
cast view exists in the checkout, names are unique and not reserved in Rust, fields
are in offset order, every module exists in the mapping, and no header type lacks
an entry. --check exits with status 1
if the file is out of date or a problem is found.
"""
import re
import subprocess
import sys
import tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.dont_write_bytecode = True  # no __pycache__ in tools/ from the import below
sys.path.insert(0, str(ROOT / "tools"))
from types_collect import collect  # noqa: E402

OUT = ROOT / "mapping" / "types_local.toml"
TYPE = r"\(\s*(?:struct\s+)?(\w+)\s*\*\s*\)"
KIND_STATE = [re.compile(TYPE + r"\s*\(?\s*&?\s*\(?\s*\w+\s*\)?\s*(?:->|\.)\s*actorData\b"),
              re.compile(TYPE + r"\s*\(\s*\(\s*(?:u8|s8|char)\s*\*\s*\)\s*\w+\s*\)?\s*\+\s*0x18\s*\)")]
LOCAL_DATA = [re.compile(r"\b(\w+)\s*\*\s*\w+\s*=\s*(?:" + TYPE + r"\s*)?func_801000(?:94|D8)\s*\("),
              re.compile(TYPE + r"\s*func_801000(?:94|D8)\s*\(")]
NOT_TYPES = {"void", "u8", "s8", "u16", "s16", "u32", "s32", "f32", "char", "int", "Actor"}
GENERIC = re.compile(r"^(unk|pad|field|local|f|b|flag)_?[0-9A-Fa-f]*(_\d+)?$|^unk\w*$", re.I)


def bit_place(f):
    """(absolute bit start, bit end) of a field, or None."""
    if f.get("offset") is None:
        return None
    if f.get("bit_width") is not None:
        if f.get("bit_offset") is None:
            return None
        unit = {"u8": 8, "s8": 8, "u16": 16, "s16": 16}.get(f["c_type"], 32)
        s = f["offset"] * 8 + unit - f["bit_offset"] - f["bit_width"]
        return s, s + f["bit_width"]
    if f.get("size"):
        return f["offset"] * 8, (f["offset"] + f["size"]) * 8
    return None


def named_places(rec, shift=0):
    out = {}
    for f in rec["fields"]:
        if not f["name"] or f["name"].startswith(("pad", "unused", "_")):
            continue
        p = bit_place(f)
        if p:
            out[(p[0] + shift * 8, p[1] + shift * 8)] = f["name"]
    return out


def mapping_modules():
    modules = {}
    for name in ("core.toml", "overlays.toml"):
        for tu in tomllib.loads((ROOT / "mapping" / name).read_text(encoding="utf-8"))["tu"]:
            weight = Counter()
            for t in tu["target"]:
                weight[t["module"]] += tu["functions"] if t["functions"] == "all" else len(t["functions"])
            modules[tu["path"]] = (weight.most_common(1)[0][0], len(weight) > 1)
    return modules


def classify(checkout):
    types = collect(checkout)
    cat = tomllib.loads((ROOT / "mapping" / "types.toml").read_text(encoding="utf-8"))
    curated = {}
    for t in cat.get("type", []):
        for ref in t["origin"]:
            curated[ref] = ("canonical", t["name"], None)
        for ref in t.get("aliases", []):
            curated[ref] = ("alias", t["name"], None)
        for ref in t.get("cast_views", []):
            ref, off = ref.split("@")
            curated[ref] = ("cast_view", t["name"], off)
    for e in cat.get("enum", []):
        curated[e["origin"]] = ("canonical", e["name"], None)
    modules = mapping_modules()

    # Header types with fields, for the layout match; curated ones under their Rust name.
    headers = []
    actor = None
    for path, recs in types.items():
        if path.endswith(".h"):
            for r in recs:
                if r["kind"] == "enum" or not r["name"]:
                    continue
                key = f"{path}:{r['name']}"
                name = curated[key][1] if key in curated else r["name"]
                headers.append((name, r, named_places(r), Path(path).name))
                if name == "Actor":
                    actor = r
    actor_bits = {p: n for p, n in named_places(actor).items() if (p[1] - p[0]) % 8}

    # Evidence from the code of each .c file, and the headers it includes.
    evidence, includes = {}, {}
    for path in types:
        if not path.endswith(".c"):
            continue
        text = (Path(checkout) / path).read_text(encoding="utf-8", errors="replace")
        includes[path] = {Path(i).name for i in re.findall(r'#include\s+"([^"]+)"', text)}
        found = {}
        for rx in KIND_STATE:
            for name in rx.findall(text):
                found.setdefault(name, "kind_state")
        for rx in LOCAL_DATA:
            for m in rx.findall(text):
                name = m if isinstance(m, str) else next(x for x in m if x)
                if name not in NOT_TYPES:
                    found.setdefault(name, "local_data")
        evidence[path] = found

    entries = []
    for path, recs in sorted(types.items()):
        tu = path[len("src/"):] if path.startswith("src/") else None
        module, split = modules.get(tu, (None, False)) if tu else (None, False)
        for r in recs:
            key = f"{path}:{r['name']}" if r["name"] else None
            tag_key = f"{path}:{r['tag']}" if r.get("tag") else None
            e = {"file": path, "line": r["line"], "name": r["name"], "kind": r["kind"], "size": r["size"]}
            hit = curated.get(key) or curated.get(tag_key)
            if hit:
                e.update(cls=hit[0], of=hit[1], basis="types.toml")
                if hit[2]:
                    e["at"] = hit[2]
            elif not r["name"]:
                e.update(cls="anonymous", basis="no name; part of another definition or a variable")
            elif path.endswith(".h"):
                e.update(cls="header", basis="defined in a header, not curated yet")
            elif r["name"] in evidence.get(path, {}):
                cls = evidence[path][r["name"]]
                e.update(cls=cls, of="Actor" if cls == "kind_state" else None,
                         basis="cast onto Actor.local" if cls == "kind_state"
                         else "assigned from func_80100094/func_801000D8")
            else:
                places = named_places(r)
                if places and any(p in actor_bits for p in places) and \
                        max(p[1] for p in places) <= 0x9C * 8:
                    e.update(cls="alias", of="Actor", basis="shares a bitfield exactly with Actor")
                else:
                    best = None
                    for name, h, hp, hfile in headers:
                        if not places or hfile not in includes.get(path, ()) or \
                                not (r["size"] and h["size"] and h["size"] <= 2 * r["size"] <= 2 * h["size"]):
                            continue
                        same = sum(1 for p in places if p in hp)
                        clash = sum(1 for p in places if p not in hp and any(
                            q[0] < p[1] and p[0] < q[1] for q in hp))
                        # At least one matched field must carry a real name in the header;
                        # matches on unkNN fields alone are generic (three u32 in a row).
                        meaningful = any(p in hp and not GENERIC.match(hp[p]) for p in places)
                        if same >= 3 and not clash and meaningful and same * 2 >= len(places):
                            if not best or same > best[1]:
                                best = (name, same)
                    if best:
                        e.update(cls="layout", of=best[0],
                                 basis=f"{best[1]} fields match the header type exactly")
                    else:
                        e.update(cls="private", basis="no evidence that it views a shared type")
            if e["cls"] not in ("header",):
                e["module"] = module or "unknown"
                if split:
                    e["split_tu"] = True
            if e["cls"] == "private":
                e["signature"] = signature(r)
            entries.append(e)

    # Private types whose exact layout occurs in several TUs form a shared group.
    by_sig = {}
    for e in entries:
        if e.get("signature"):
            by_sig.setdefault(e["signature"], []).append(e)
    for members in by_sig.values():
        files = {m["file"] for m in members}
        if len(files) >= 2:
            group = min(f"{m['file'].split('/')[-1]}:{m['name']}" for m in members)
            for m in members:
                m.update(cls="shared", group=group, basis=f"same layout in {len(files)} TUs")
    for e in entries:
        e.pop("signature", None)
    return entries


def signature(rec):
    """Layout without names: size and every field's place and type. None if too weak
    to identify a type (fewer than three fields, or unknown places)."""
    fields = [(bit_place(f), f["c_type"]) for f in rec["fields"]]
    if len(fields) < 3 or not rec["size"] or any(p is None for p, _ in fields):
        return None
    return (rec["size"], tuple(fields))


RESERVED = {"Option", "Result", "Box", "Vec", "String", "Self", "Some", "None", "Ok", "Err", "Default"}


def validate(checkout, entries):
    """Problems of the curated catalogue against the checkout; an empty list is complete."""
    types = collect(checkout)
    cat = tomllib.loads((ROOT / "mapping" / "types.toml").read_text(encoding="utf-8"))
    defined = set()
    for path, recs in types.items():
        for r in recs:
            for key in (r["name"], r.get("tag")):
                if key:
                    defined.add(f"{path}:{key}")
    problems = []
    for t in cat.get("type", []):
        refs = t["origin"] + t.get("aliases", []) + [v.split("@")[0] for v in t.get("cast_views", [])]
        problems += [f"{t['name']}: {ref} is not defined in the checkout" for ref in refs if ref not in defined]
        places = [(f["offset"], -f.get("bit_offset", 0)) for f in t.get("field", [])]
        if places != sorted(places):
            problems.append(f"{t['name']}: fields are not in offset order")
    for e in cat.get("enum", []):
        if e["origin"] not in defined:
            problems.append(f"{e['name']}: {e['origin']} is not defined in the checkout")
    names = [t["name"] for t in cat.get("type", [])] + [e["name"] for e in cat.get("enum", [])]
    problems += [f"name used twice: {n}" for n, c in Counter(names).items() if c > 1]
    problems += [f"reserved Rust name: {n}" for n in names if n in RESERVED]
    problems += [f"header type without a catalogue entry: {e['file']}:{e['name']}"
                 for e in entries if e["cls"] == "header"]
    # A type lives in a mapped module, a parent of one, or a file a mapped module
    # is split into (the rule of check_mapping.py tree), or an exception of that tool.
    known, mapped = set(), set()
    for name in ("core.toml", "overlays.toml"):
        for tu in tomllib.loads((ROOT / "mapping" / name).read_text(encoding="utf-8"))["tu"]:
            for t in tu["target"]:
                parts = t["module"].split("::")
                mapped.add(t["module"])
                known.update("::".join(parts[:i]) for i in range(1, len(parts) + 1))
    # The exceptions of check_mapping.py: crate-root files and port-only subtrees
    # without an original TU (one list, kept there).
    from check_mapping import PORT_ONLY_TREES, ROOT_FILES

    def namespace(crate_dir):
        return "bt_game" if crate_dir.startswith("bt-game") else "bt_" + crate_dir[len("bt-"):].replace("-", "_")
    roots = {f"{namespace(c)}::{n}" for c, names in ROOT_FILES.items() for n in names}
    trees = {f"{namespace(c)}::{s.replace('/', '::')}" for c, subs in PORT_ONLY_TREES.items() for s in subs}

    def port_only(module):
        return module in roots or any(module == s or module.startswith(s + "::") for s in trees)
    problems += [f"{t['name']}: module {t['module']} is not in the mapping"
                 for t in cat.get("type", []) + cat.get("enum", [])
                 if t["module"] not in known and t["module"].rsplit("::", 1)[0] not in mapped
                 and not port_only(t["module"])]
    return problems


def render(entries, commit):
    counts = Counter(e["cls"] for e in entries)
    lines = ["# Classification of every type definition in the decomp.",
             "# Generated by tools/types_classify.py. Do not edit by hand: curated",
             "# decisions belong in mapping/types.toml, which always wins here.",
             "", f'decomp_commit = "{commit}"', f"definitions = {len(entries)}"]
    lines += ["counts = { " + ", ".join(f"{k} = {counts[k]}" for k in sorted(counts)) + " }"]
    lines += ["", "local = ["]
    for e in entries:
        parts = [f'file = "{e["file"]}"', f"line = {e['line']}"]
        if e["name"]:
            parts.append(f'name = "{e["name"]}"')
        parts.append(f'kind = "{e["kind"]}"')
        if e["size"]:
            parts.append(f"size = 0x{e['size']:X}")
        parts.append(f'class = "{e["cls"]}"')
        if e.get("of"):
            parts.append(f'of = "{e["of"]}"')
        if e.get("at"):
            parts.append(f'at = "{e["at"]}"')
        if e.get("group"):
            parts.append(f'group = "{e["group"]}"')
        if e.get("module"):
            parts.append(f'module = "{e["module"]}"')
        if e.get("split_tu"):
            parts.append("split_tu = true")
        parts.append(f'basis = "{e["basis"]}"')
        lines.append("  { " + ", ".join(parts) + " },")
    lines += ["]", ""]
    return "\n".join(lines)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    checkout = Path(args[0])
    commit = subprocess.run(["git", "-C", str(checkout), "rev-parse", "HEAD"],
                            capture_output=True, text=True).stdout.strip() or "unknown"
    entries = classify(checkout)
    text = render(entries, commit)
    counts = Counter(e["cls"] for e in entries)
    problems = validate(checkout, entries)
    for p in problems:
        print("problem:", p)
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} is out of date; run tools/types_classify.py")
            sys.exit(1)
        print(f"{OUT.relative_to(ROOT)} is current: {len(entries)} definitions, {dict(sorted(counts.items()))}, "
              f"{len(problems)} problems")
        sys.exit(1 if problems else 0)
    OUT.write_text(text, encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)}: {len(entries)} definitions, {dict(sorted(counts.items()))}, "
          f"{len(problems)} problems")


if __name__ == "__main__":
    main()
