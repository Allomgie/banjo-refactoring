#!/usr/bin/env python3
"""Checks the Rust code in crates/ against rules a compiler does not check.

Usage:
    python3 tools/lint_port.py            report every finding, exit 1 if any
    python3 tools/lint_port.py <file>...  check only these files

Part of the gate a port passes before review (porting guide §5). Each finding
names the rule. A line can opt out of one check with a trailing comment
`// lint: allow(<check>) <reason>`; the reason is required, so the reviewer
sees why.

Checks:
    placeholder   func_XXXXXXXX, D_XXXXXXXX or unkXX names outside doc(alias)
                  and comments (R-5.1)
    data-literal  long runs of hex or numeric literals, which look like a table
                  copied from the decomp (R-1.1, R-1.10)
    unsafe        `unsafe` outside bt_platform, bt_rom and bt_assets (R-4.2)
    f64           f64 in a crate other than bt_platform, where the original
                  computes in f32 (R-4.5a)
    mul-add       mul_add, which fuses what the original rounds twice (R-4.5a)
    hash-iter     HashMap or HashSet in game logic, whose iteration order is
                  not the original's (R-4.10)
    float-as-int  `as i32` / `as u32` / `as i16` / ... on a float expression;
                  use bt_core::math::float::truncate_to_i32, or
                  truncate_to_u32 for a cast to unsigned (R-4.5b)
    decomp-code   lines that look pasted from the decomp: `#include`, `glabel`,
                  GLOBAL_ASM (R-1.9)
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
UNSAFE_OK = ("bt-platform", "bt-rom", "bt-assets")

PLACEHOLDER = re.compile(r"\b(func_[0-9A-Fa-f]{8}|D_[0-9A-Fa-f]{8}|unk[0-9A-Fa-f]{1,4})\b")
NUMBER = r"(?:0x[0-9A-Fa-f_]+|\d[\d_]*(?:\.\d+)?(?:e-?\d+)?)(?:_?[iuf](?:8|16|32|64|size))?"
DATA_RUN = re.compile(r"(?:-?" + NUMBER + r"\s*,\s*){11,}-?" + NUMBER)
FLOAT_AS_INT = re.compile(r"(\bf32\b|\d\.\d|\.to_f32\(\)|\bas f32\b)[^;]*\bas (i8|i16|i32|i64|u8|u16|u32|u64)\b")
DECOMP = re.compile(r"^\s*(#include\b|glabel\b|#pragma GLOBAL_ASM)")
ALLOW = re.compile(r"//\s*lint:\s*allow\((\w[\w-]*)\)\s*\S")


def strip_comment(line):
    """The code part of a line (a // inside a string is rare enough here)."""
    return line.split("//", 1)[0]


def check(path):
    rel = path.relative_to(ROOT)
    crate = rel.parts[1] if len(rel.parts) > 1 else ""
    findings = []
    in_tests = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        allowed = set(ALLOW.findall(line))
        code = strip_comment(line)
        if re.match(r"\s*#\[cfg\(test\)\]", line):
            in_tests = True

        def report(check_name, message):
            if check_name not in allowed:
                findings.append(f"{rel}:{number}: [{check_name}] {message}")

        if line.lstrip().startswith("#[doc(alias") or line.lstrip().startswith("//"):
            pass
        elif PLACEHOLDER.search(code) and not in_tests:
            report("placeholder", f"placeholder name {PLACEHOLDER.search(code).group(1)} (R-5.1)")
        if DATA_RUN.search(code):
            report("data-literal", "a long run of literals: data from the ROM belongs in the ROM (R-1.1, R-1.10)")
        if re.search(r"\bunsafe\b", code) and crate not in UNSAFE_OK:
            report("unsafe", "unsafe is not allowed in this crate (R-4.2)")
        if re.search(r"\bf64\b", code) and crate != "bt-platform":
            report("f64", "f64 where the original computes in f32 (R-4.5a)")
        if "mul_add" in code:
            report("mul-add", "mul_add fuses two roundings (R-4.5a)")
        if re.search(r"\bHash(Map|Set)\b", code) and crate.startswith(("bt-game", "bt-core", "bt-render", "bt-audio")):
            report("hash-iter", "HashMap/HashSet: iteration order is not the original's (R-4.10)")
        if FLOAT_AS_INT.search(code):
            report("float-as-int", "float-to-int `as` cast; use truncate_to_i32 or truncate_to_u32 (R-4.5b)")
        if DECOMP.search(line):
            report("decomp-code", "looks like decompiled code or assembly (R-1.9)")
    return findings


def main():
    files = [Path(a).resolve() for a in sys.argv[1:]] or sorted((ROOT / "crates").glob("*/src/**/*.rs"))
    findings = [f for path in files for f in check(path)]
    for f in findings:
        print(f)
    print(f"{len(files)} files, {len(findings)} findings")
    sys.exit(1 if findings else 0)


if __name__ == "__main__":
    main()
