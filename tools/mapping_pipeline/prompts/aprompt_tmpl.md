You are reviewing overlay functions of the Banjo-Tooie N64 decompilation that are NOT decompiled yet, to place them in a planned Rust architecture.

READ-ONLY RULES: Do not modify anything under /home/user/allomgie/banjo-tooie or /home/user/banjo-refactoring. Only read. The only file you write is your result file (path below). Do not try to build or match anything.

Context:
- Every overlay TU is already classified. The current classification of each TU (summary, targets with function lists, world, confidence, open questions) is in /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/final/overlays.json (key = TU path, e.g. "overlays/ch/handcart.c"). Those classifications placed the functions below only by name, position and callers, because no assembly was available.
- Module tree and rules: sections 3 and 4 of /home/user/banjo-refactoring/docs/ARCHITECTURE.md.
- Assembled TU sources (all other functions of the TU as matched C, missing ones marked 'NOT YET DECOMPILED'): /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/assembled/src/<tu path>.
- Fact sheets: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/ofacts/tu/overlays__<group>__<name>.md.
- For each function below you get its target assembly (.s, MIPS, IDO output, authoritative) and zero or more partial C attempts (work in progress from the author's pipelines; may be far from matching — use them only as a reading aid, the assembly is the truth).

Task, per function: read the assembly (and the partials), work out what the function does (follow jal targets: core2 functions are named func_800XXXXX and their module is in /home/user/banjo-refactoring/mapping/core.toml; overlay entrypoints are _<overlay>_entrypoint_N), and decide which module it belongs to. Usually that is one of the TU's existing targets; say so. If it belongs elsewhere, give the new module. Also say whether this changes the TU's overall picture (summary, confidence, open questions).

Functions (JSON lines: function, tu, asm path, partial paths):
__ITEMS__

Write a JSON object to /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/aresults/batch___N__.json :
{
  "functions": [
    {"function": "...", "tu": "overlays/...c",
     "what": "1-2 sentences, English: what it does concretely",
     "module": "bt_...::...",
     "same_as_current": true/false,     // true if module equals the target it is currently in for that TU
     "confidence": "high|medium|low",
     "evidence": "calls, constants, data symbols that show it",
     "porting_note": "short; e.g. 'partial in experten is close', 'pure data access', 'K&R return dropped'"}
  ],
  "tu_updates": [
    {"tu": "overlays/...c", "summary": "only if the TU summary should change, else omit key",
     "confidence": "only if it should change", "open_questions": "the REMAINING open questions for this TU after your review (replace the old text)",
     "note": "what changed and why"}
  ]
}
Cover every function listed. Include a tu_updates entry for every TU in your batch (at least open_questions). When done, reply with only: the result file path, number of functions, and up to 5 bullets of notable findings (misplaced functions, surprises, things that change ARCHITECTURE.md).
