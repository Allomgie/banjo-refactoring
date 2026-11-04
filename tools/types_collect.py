#!/usr/bin/env python3
"""Collect struct, union and enum definitions from a decomp checkout, with field offsets.

Usage: python3 tools/types_collect.py <path to decomp checkout> <out.json>

Reads include/**/*.h and src/**/*.{c,h} (read-only) and writes one record per
definition: file, line, kind, name, and its fields with byte offset, and for
bitfields the bit offset (from the least significant bit) and width. Offsets come
from `/* 0xNN */` comments where present, otherwise they are computed with the
IDO/MIPS rules: big-endian, natural alignment, bitfields allocated from the most
significant bit of their storage unit. A field whose offset cannot be known (a type
of unknown size before it) gets offset null. This is the input for
mapping/types.toml; nothing of the decomp ends up in this repository.
"""
import json
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ in tools/ from the import below
sys.path.insert(0, str(Path(__file__).resolve().parent))
from preprocess import active_text  # noqa: E402  (shared with extract_facts/check_mapping)

SIZES = {
    "char": 1, "s8": 1, "u8": 1, "bool": 1, "signed char": 1, "unsigned char": 1,
    "short": 2, "s16": 2, "u16": 2, "unsigned short": 2,
    "int": 4, "s32": 4, "u32": 4, "f32": 4, "float": 4, "long": 4, "unsigned int": 4,
    "unsigned": 4, "unsigned long": 4, "size_t": 4,
    "s64": 8, "u64": 8, "f64": 8, "double": 8, "long long": 8, "unsigned long long": 8,
    "Gfx": 8, "Vtx": 16, "Mtx": 64,
}
DEF = re.compile(r"\b(typedef\s+)?(struct|union|enum)\s+(\w+)?\s*\{")
OFFSET_COMMENT = re.compile(r"/\*\s*0x([0-9A-Fa-f]+)\s*\*/")
OFFSET_NAME = re.compile(r"^(?:unk|pad)_?([0-9A-Fa-f]{2,4})$")
COMMENT = re.compile(r"/\*.*?\*/|//[^\n]*", re.S)
TAIL_NAME = re.compile(r"\s*(\w+)\s*[;,\[]")
FUNC_PTR = re.compile(r"\(\s*\*\s*(\w+)\s*\)")
FIELD = re.compile(r"^(?P<type>.*?)(?P<stars>[\s\*]+)(?P<name>\w+)\s*(?P<dims>(\[[^\]]*\]\s*)*)"
                   r"(:\s*(?P<bits>\d+))?$", re.S)


def matching_brace(text, i):
    depth = 0
    while i < len(text):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return len(text) - 1


def split_declarators(stmt):
    """`u32 a : 4, b : 1` -> [`u32 a : 4`, `u32 b : 1`]; other statements unchanged."""
    s = COMMENT.sub(" ", stmt)
    if "," not in s or "{" in s or "(" in s:
        return [stmt]
    parts = [p.strip() for p in s.split(",")]
    m = re.match(r"^(.*?[\s\*]+)(\w+\s*(\[[^\]]*\]\s*)*(:\s*\d+)?)$", parts[0].strip(), re.S)
    if not m:
        return [stmt]
    base = m.group(1).replace("*", "").strip()
    offset = OFFSET_COMMENT.search(stmt)
    first = (offset.group(0) + " " if offset else "") + parts[0]
    return [first] + [f"{base} {p}" for p in parts[1:]]


def split_fields(body):
    """Split a struct body into field statements at top-level semicolons."""
    out, depth, start = [], 0, 0
    for i, ch in enumerate(body):
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
        elif ch == ";" and depth == 0:
            out += split_declarators(body[start:i])
            start = i + 1
    return out


def dims_count(dims):
    n = 1
    for d in re.findall(r"\[([^\]]*)\]", dims or ""):
        try:
            n *= int(d, 0)
        except ValueError:
            return None
    return n


def parse_field(stmt, known):
    m_off = OFFSET_COMMENT.search(stmt)
    comment_offset = int(m_off.group(1), 16) if m_off else None
    s = " ".join(COMMENT.sub(" ", stmt).split())
    if not s:
        return None
    if "{" in s:  # inline struct or union: one field of unknown size
        name = s.rsplit("}", 1)[-1].strip(" ;") or None
        return {"name": name, "c_type": "inline aggregate", "size": None, "align": None,
                "bits": None, "comment_offset": comment_offset}
    fp = FUNC_PTR.search(s)
    if fp:
        dims = re.search(r"\)\s*((\[[^\]]*\]\s*)+)\s*\(", s)
        n = dims_count(dims.group(1)) if dims else 1
        return {"name": fp.group(1), "c_type": s, "size": 4 * n if n else None, "align": 4,
                "bits": None, "comment_offset": comment_offset}
    m = FIELD.match(s)
    if not m:
        return {"name": None, "c_type": s, "size": None, "align": None, "bits": None,
                "comment_offset": comment_offset}
    base = " ".join(m.group("type").replace("struct ", "").replace("union ", "")
                    .replace("volatile ", "").replace("const ", "").split())
    pointer = "*" in m.group("stars")
    n = dims_count(m.group("dims"))
    unit = 4 if pointer else (SIZES.get(base) or known.get(base))
    bits = int(m.group("bits")) if m.group("bits") is not None else None
    size = unit * n if unit and n is not None else None
    align = 4 if pointer else (min(SIZES[base], 8) if base in SIZES else None)
    c_type = base + ("*" * m.group("stars").count("*")) + (m.group("dims") or "").replace(" ", "")
    return {"name": m.group("name"), "c_type": c_type, "size": size, "align": align,
            "bits": bits, "unit": unit if bits is not None else None,
            "comment_offset": comment_offset}


def layout(fields, kind):
    """Assign offsets and bit positions; returns (fields, size or None)."""
    off, bit_unit_start, bit_used, bit_unit = 0, None, 0, None
    end = 0
    for f in fields:
        if kind == "union":
            f["offset"] = f["comment_offset"] if f["comment_offset"] is not None else 0
            if f["bits"] is not None:
                f["bit_offset"] = f["unit"] * 8 - f["bits"] if f["unit"] else None
                f["bit_width"] = f["bits"]
            end = max(end, (f["size"] or 0)) if end is not None and f["size"] else None
            continue
        if f["bits"] is not None:
            unit = f["unit"]
            if unit and bit_unit == unit and bit_used + f["bits"] <= unit * 8 and f["comment_offset"] in (None, bit_unit_start):
                pass
            else:
                if off is not None and unit:
                    off = (off + unit - 1) // unit * unit
                if f["comment_offset"] is not None:
                    off = f["comment_offset"]
                bit_unit_start, bit_used, bit_unit = off, 0, unit
                off = off + unit if off is not None and unit else None
            f["offset"] = bit_unit_start
            f["bit_offset"] = unit * 8 - bit_used - f["bits"] if unit and bit_unit_start is not None else None
            f["bit_width"] = f["bits"]
            bit_used += f["bits"]
            continue
        bit_unit = None
        named = OFFSET_NAME.match(f["name"] or "")
        if f["comment_offset"] is None and off is None and named:
            # After a field of unknown size, fall back to the decomp's naming
            # convention (unk15C, pad178 sit at that offset); marked as such.
            f["comment_offset"] = int(named.group(1), 16)
            f["offset_from_name"] = True
        if f["comment_offset"] is not None:
            off = f["comment_offset"]
        elif off is not None and f["align"]:
            off = (off + f["align"] - 1) // f["align"] * f["align"]
        elif off is not None:
            # Unknown alignment (an inline aggregate or an unknown type): IDO aligns
            # aggregates to at least 4 bytes here; only the field's end stays unknown.
            off = (off + 3) // 4 * 4
        f["offset"] = off
        off = off + f["size"] if off is not None and f["size"] is not None else None
    size = off if kind == "struct" else end
    for f in fields:
        for k in ("align", "unit", "bits", "comment_offset"):
            f.pop(k, None)
    return fields, size


def scan(path, known):
    # Only what the matching build compiles: inactive #if/#else branches would add
    # second definitions of the same struct (line numbers stay as in the file).
    text = active_text(path.read_text(encoding="utf-8", errors="replace"))
    out = []
    for m in DEF.finditer(text):
        close = matching_brace(text, m.end() - 1)
        body = text[m.end():close]
        tail = TAIL_NAME.match(text, close + 1)
        name = (tail.group(1) if m.group(1) and tail else None) or m.group(3)
        if m.group(2) == "enum":
            # Enumerators are not recorded (they stay in the decomp); only the count.
            values = [v for v in COMMENT.sub(" ", body).split(",") if v.strip()]
            out.append({"line": text.count("\n", 0, m.start()) + 1, "kind": "enum", "name": name,
                        "tag": m.group(3), "size": 4, "values": len(values), "fields": []})
            continue
        fields = [f for f in (parse_field(s, known) for s in split_fields(body)) if f]
        fields, size = layout(fields, m.group(2))
        rec = {"line": text.count("\n", 0, m.start()) + 1, "kind": m.group(2),
               "name": name, "tag": m.group(3), "size": size, "fields": fields}
        out.append(rec)
        if name and size:
            known[name] = size
    return out


def collect(root):
    """All definitions of a checkout: {file: [record, …]}."""
    root = Path(root)
    files = sorted((root / "include").rglob("*.h")) + sorted((root / "src").rglob("*.h")) \
        + sorted((root / "src").rglob("*.c"))
    known = {}
    result = {}
    for _ in range(2):  # second pass: sizes of types defined in later files are known
        result = {}
        for f in files:
            recs = scan(f, known)
            if recs:
                result[f.relative_to(root).as_posix()] = recs
    return result


def main():
    root, out = Path(sys.argv[1]), Path(sys.argv[2])
    result = collect(root)
    out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    n = sum(len(v) for v in result.values())
    sized = sum(1 for v in result.values() for r in v if r["size"])
    print(f"{len(result)} files, {n} definitions, {sized} with a known size")


if __name__ == "__main__":
    main()
