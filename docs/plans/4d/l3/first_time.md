# Plan: bt_game_core::subsystems::dialog::first_time (from overlays/su/dialog.c, decomp dd255b2)

Progress note of the group: in `zoombox.md`. Group questions Q-4dL3-n:
`zoombox.md` §11.

## 1. Summary

The first-time texts: for a progress flag, the dialog that explains it
the first time (a ROM table of flag and dialog pairs). The entry point
shows the text once and sets the flag. 50 lines of C, two functions.

## 2. Contract (ids C)

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` | r the table | – | none | -1 for none | none | flag from callers' literals | – | – |
| C2 | ep0 (kinds, 4d F5) [D] | w the progress flag | `func_800DA298`, `func_800DA544`, `func_800C05B8` (root, without camera target, owner, hooks) | none | no `return` on the starting path: the result is the flag read last | none | flag: literals | – | – |

Exceptions: none (O6, O7 trivial). The table's terminator ends the walk;
the loader stops there.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_808000E0` | initialised data | `FirstTimeTexts` (ROM) |

## 4. Types (ids T)

`FirstTimeTexts`, `FirstTimeText` [fixed R-1.10], as compiled in
`workers/p4d/l3/src/first_time.rs`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000` | `FirstTimeTexts::find` (O4: `Option`) | ported | C1 | fixed |
| F2 | ep0 | `show_first_time_text` | ported [D] | C2 | fixed (4d F5) |

2 functions: 2 ported. World: `FirstTimeWorld` (table, progress flags,
the root's plain start: demand Q-4dL3-9).

## 6. The cut

One file `subsystems/dialog/first_time.rs`.

## 7. Idioms

The K&R result [D]: the porter confirms in the assembly which value is
left (the plan assumes the flag read last).

## 8. Names (ids N)

`first_time` (4d N), `show_first_time_text` (4d F5).

## 9. For the specification and the adapter

Stubs: progress flags, `func_800C05B8`; table as `rom`. Specials: flag
set, not set, absent from the table; start refused.

## 10. Considered and rejected

`bool` result from ep0's path as "started": the original returns the flag
[D].

## 11. Open questions

Q-4dL3-9 (the root's start with an optional camera target). None of its
own.

## 12. Checks

- [x] Both functions read; table typed; declarations compile.
- [ ] Not checked: the assembly of ep0's result.
