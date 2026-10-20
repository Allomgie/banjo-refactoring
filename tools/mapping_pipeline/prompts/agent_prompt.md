You are classifying translation units (TUs) of the Banjo-Tooie N64 decompilation for a planned Rust port.

READ-ONLY RULE: The decomp repo at /home/user/allomgie/banjo-tooie must not be modified in any way: no edits, no git commands that write (no commit/checkout/stash/clean/fetch), no build. Only read files there. The only file you write is your result file (path below).

Inputs:
- Target taxonomy (draft crate/module tree): /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/taxonomy.md  — read it first.
- Per-TU fact sheets (functions with line counts and cross-TU callees, callers by TU, unresolved calls, GBI macros, libultra calls, strings): /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/facts/tu/<segment>__<name>.md
- Full machine-readable facts: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/facts/facts.json
- Sources: /home/user/allomgie/banjo-tooie/src/<segment>/<name>.c ; headers in /home/user/allomgie/banjo-tooie/include (e.g. player.h, transformations.h, maps.h, gameflags.h, jiggies.h, core2/*.h); symbol names in symbol_addrs.us.txt.
- Context: core1 and core2 are fully decompiled, but most functions are still named func_XXXXXXXX. The overlays (src/overlays/<group>/<name>.c, named meaningfully: ch=characters/actors, bs=player states, ba=player subsystems, gc=game control, gl=global, fx=effects, sc=screen/HUD, su=misc subsystems, ...) are only ~10% decompiled in this checkout, so "called from overlays/..." evidence is real but incomplete. The Banjo-Tooie engine is derived from Banjo-Kazooie; you may use your knowledge of the Banjo-Kazooie decompilation (n64decomp/banjo-kazooie) to recognise systems, but your classification must be backed by evidence in THIS code (calls, data layout, constants, strings, callers).

Task: For each TU in your batch, actually read the C code (not just the fact sheet) and work out what the code does. Follow callers/callees into neighbouring TUs when needed. Then decide where it belongs in the Rust architecture. TU boundaries are NOT sacred: if a TU mixes concerns, split it (assign groups of functions to different targets); if several TUs form one logical unit, say which ones should merge into one Rust module.

Your batch (in ROM order; neighbours are often related):
__TUS__

Write your result as a JSON array to: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/results/batch___N__.json
One object per TU, exactly these keys:
{
  "tu": "core2/1E64F00.c",
  "summary": "1-3 sentences, English: what the code does, concretely (data structures, purpose).",
  "suggested_name": "short snake_case descriptive name for the unit, e.g. anim_slot_pool",
  "targets": [
    {"module": "bt_core::memory", "functions": "all" | ["func_...", "..."], "what": "short description of this group"}
  ],
  "confidence": "high" | "medium" | "low",
  "evidence": "the concrete facts that support the classification (callers, constants, strings, data structures)",
  "merge_with": ["core2/....c"],          // TUs (any segment) that belong to the same Rust module; [] if none
  "rust_notes": "porting-relevant observations: global mutable state, function-pointer tables (-> traits/enums), fixed-size pools (-> Vec/arena), N64-specific tricks that disappear, unsafe-needing patterns. Keep it short.",
  "new_module_reason": "",               // non-empty only if you used a module not in the taxonomy
  "open_questions": ""                    // what remains unclear
}
Every function of a TU must be covered by exactly one target (use "all" when there is a single target). Be honest about uncertainty: "low" confidence with a good reason is better than a confident guess. Do not invent function names; use the names from the source.

When done, reply with only: the result file path, the number of TUs classified, and up to 5 bullet points of cross-cutting observations (e.g. a shared subsystem spanning batches, a module the taxonomy is missing).
