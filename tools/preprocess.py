"""The decomp's C as the matching build compiles it.

Shared by tools/extract_facts.py, tools/check_mapping.py and tools/types_collect.py,
so that the mapping and the type catalogue see the same code. The matching build
defines none of the NONMATCHING switches; `active_text` evaluates #if, #ifdef,
#ifndef, #elif and #else with #define/#undef under that assumption.
"""
import re

DIRECTIVE = re.compile(r"\s*#\s*(\w+)\s*(.*)$")


def condition(kind, expr, defined):
    """Truth of an #if/#ifdef/#ifndef/#elif condition in the matching build, where
    none of the NONMATCHING switches is defined. Unknown expressions count as true."""
    expr = expr.split("//")[0].split("/*")[0].strip()
    if kind == "ifdef":
        return expr in defined
    if kind == "ifndef":
        return expr not in defined
    m = re.fullmatch(r"(!?)\s*defined\s*\(?\s*(\w+)\s*\)?", expr)
    if m:
        return (m.group(2) in defined) != bool(m.group(1))
    if re.fullmatch(r"\d+", expr):
        return int(expr) != 0
    return True


def active_text(code, keep_pragmas=False):
    """The code as the matching build sees it: lines of inactive #if/#else branches and
    all preprocessor lines (with their continuation lines) are blanked, line numbers stay.
    With keep_pragmas, active #pragma lines (GLOBAL_ASM) are kept."""
    out, continued = [], False
    stack = []          # per open #if: [this branch active, a branch was taken, parent active]
    defined = set()
    for line in code.split("\n"):
        if continued:
            continued = line.rstrip().endswith("\\")
            out.append("")
            continue
        m = DIRECTIVE.match(line)
        if not m:
            out.append(line if all(s[0] for s in stack) else "")
            continue
        continued = line.rstrip().endswith("\\")
        kind, expr = m.group(1), m.group(2)
        parent = all(s[0] for s in stack)
        if kind in ("if", "ifdef", "ifndef"):
            ok = parent and condition(kind, expr, defined)
            stack.append([ok, ok, parent])
        elif kind == "elif" and stack:
            s = stack[-1]
            ok = s[2] and not s[1] and condition("if", expr, defined)
            s[0], s[1] = ok, s[1] or ok
        elif kind == "else" and stack:
            s = stack[-1]
            s[0] = s[2] and not s[1]
            s[1] = True
        elif kind == "endif" and stack:
            stack.pop()
        elif kind == "define" and parent:
            defined.add(expr.split("(")[0].split()[0] if expr.split() else "")
        elif kind == "undef" and parent:
            defined.discard(expr.strip())
        elif kind == "pragma" and parent and keep_pragmas:
            out.append(line)
            continue
        out.append("")
    return "\n".join(out)
