# Plan: `actors::transformations::mumbo` (from `ba/mum.c`, `ba/wandglow.c`, `ch/wandglow.c`, `ch/mumbo/healspell.c`, decomp `dd255b2`)

Group decisions G1 to G7, demands and the questions Q-4dT2-…: `clockwork_kazooie.md` §0, §11.

## 1. Summary

Mumbo's form: the wand's sparkles (`MumboForm`, +0xD0) and its lifecycle steps; the
glow at the wand's tip (the player's `WandGlow` block, +0x148, and the glow actor kind
0x164); the heal spell (registry id 0x4D8, marker kind 0x158; APPLY_DECISIONS #11,
the case check of Q-4dT2-10) at Mumbo's pad 0x10 that cures the sick dinosaur with
L5's magic effect.

## 2. Contract (ids C)

Stop points: C3 (the angle and the sparkle count, the count after the emitter's set-up),
C7 (the alpha). Wraps: C11 (`as i16` of the pad's answer). Draws: C3 (the random offset:
three draws). Panics: C6, C9 (no actor), C12 (no dinosaur), C5 (empty slot).

| C | Original | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `bamum` ep2, ep3, ep1 (lifecycle init, update, free) | `MumboForm` | init: `clear`, component 5 off; update: C3; free: nothing | – | – | – | – | – |
| C2 | `bamum` ep4, ep5, `80800008` | intensity | ep4: on → component 5 on, `clear`; off → component off; ep5 stores | – | – | `bool` (O1: callers pass 0/1) | – | `int` without a result (D) |
| C3 | `80800018` | intensity | shared emitter 0xD aimed along the wand's bones (angle window), placed at the tip + random offset, `round(intensity × 3)` sparkles | angle and count conversions | – | – | – | – |
| C4 | `bawandglow` ep4, ep5, ep6, ep7 | `WandGlow` | ep4: wanted, the spawn deferred with the slot; ep5: delete (with a glow), not wanted, none; ep6: reset; ep7: fade (with a glow) | – | – | – | – | – |
| C5 | `bawandglow` ep2 (deferred hook), ep1 (removed hook) | `WandGlow` | ep2: still wanted → `spawn_glow(slot, forget_glow)`; ep1: the slot's glow, if it is the one, := none | – | – | word 0 a slot | – | – |
| C6 | `bawandglow` ep3 | `position` | with a glow: its position copied into the block (D: from the assembly), then 4c-6 `area_hit(player, position, radius, WAND_HIT)` | – | – | radius 60 (U3) | – | – |
| C7 | `chwandglow` `80800000` (draw) | actor position | the owner's wand tip (unless equal), draw with `level` as alpha | alpha conversion | – | – | – | – |
| C8 | `chwandglow` `808000E8`, `8080011C`, `80800218` | `GlowState` | on_remove: the hook with marker and owner (no test: `None` panics); phase setter: start values, phase; update: rise, pulse, fade, delete | – | – | phases 2–5 | – | – |
| C9 | `chwandglow` ep0–ep3 | – | ep0: spawn at the tip, owner in the placement number, hook, `RISE`, its marker; ep1: delete; ep2: `FADE`; ep3: descriptor | – | – | – | – | K&R ep1, ep2 (D) |
| C10 | heal `80800000` (first update) | – | healed (flag 0x15E) in map 0x155, or spell unknown (flag 0x189 clear) → delete; then inactive | – | – | – | – | – |
| C11 | heal `80800450` (phase setter, K&R) | effect block 0, phase | per phase (§7): create (count 60, sprite `spell_target(0x10) as i16`), randomise, tint (black / `HealTint`), scale 0.65, modes, cameras `start_node_camera`, glowbo reward, cutscene 0x121, free; 11: flags 0x9DE clear, 0x9DF and 0x15E set | – | – | phases 1–11 | – | – |
| C12 | heal `80800074` (update) | phase | 2: flag 0x9DE → 3; 3–6: column move, frame, time out → next (4 also fades in); 7: delete; 9: dinosaur found → sphere around it; 10: sphere around it without a test (panic) | – | – | – | – | – |
| C13 | heal `808003A8` (on_message), `80800740`, `80800800`, ep0 | – | 0x4B → `CAST_ASKED`, active, 1; 0xB with 0x10 → release the pod camera, `CANCELLED`, 4 (else 3); 0x49 with 0x71 → `BEAM`, 1; column with T6; draw: tint then sparkles | – | – | – | – | 0x800's `s32` without a result (D) |

## 3. State

| Original | Becomes |
|---|---|
| +0xD0 (8 bytes) | T1 `MumboForm` |
| +0x148 (`BaWandGlow`, 0x14) | T2 `WandGlow` |
| glow actor local block words 4–6 | T4 `GlowState<W>` (R-block, R-zero) |
| glow actor `kind_state`, placement number | T3 `GlowPhase`; the owner (Q-4dT2-9) |
| heal actor data block 0 | L5's `MagicEffect` (taken out beside the world per call: `with_effect`) |
| heal actor `kind_state` | T5 `HealPhase` |
| `D_808008D0`, `D_808008DC/E8/F4` (ROM) | T7 `HealTint`, T6 `HealColumn` (read at run time, R-1.10) |

## 4. Types

Declared in `mumbo.rs`, `mumbo/wand_glow.rs`, `mumbo/spells/heal.rs`.

- **T1 [fixed]** `MumboForm { unknown_00: u32, intensity: f32 }` (Q-4dT2-12).
- **T2 [fixed]** `WandGlow { position: Vec3, glow: Option<MarkerId>, wanted: bool }` (O4, O14, O1).
- **T3 [fixed O2]** `GlowPhase(u8)`: `RISE` 2, `PULSE` 3, `FADE` 4, `GONE` 5.
- **T4 [fixed]** `GlowState<W> { timer, level, on_removed: Option<GlowRemovedHook<W>> }`;
  `GlowRemovedHook<W> = fn(&mut W, Option<MarkerId>, PlayerSlot)`.
- **T5 [fixed O2]** `HealPhase(u8)`: 1 `WAITING` … 11 `HEALED`.
- **T6, T7 [preferred]** `HealColumn { centre, offset, rotation }`, `HealTint(IntRgb)`.
- **T8** `WandSparkleScript` (ROM particle descriptor, O14).
- Bundles `MumboFormBounds`, `WandGlowBounds`, `HealBounds`; R-up traits `MumboPadWorld`, `GlowboWorld` (Q-4dT2-8).

## 5. Functions

| F | Originals | Rust | Kind | C |
|---|---|---|---|---|
| F1 | `bamum_entrypoint_0` | (alias on T1) | dropped (G2) | – |
| F2 | `bamum_entrypoint_1`, `_2`, `_3` | `free_mumbo_form` (empty, G3), `init_mumbo_form`, `update_mumbo_form` | lifecycle steps | C1 |
| F3 | `func_80800008_bamum`, `bamum_entrypoint_5` | `MumboForm::clear` [D: K&R], `set_intensity` | block methods | C2 |
| F4 | `func_80800018_bamum` | `emit_wand_sparkles` | private | C3 |
| F5 | `bamum_entrypoint_4` | `show_wand(on: bool)` | world fn | C2 |
| F6 | `bawandglow_entrypoint_0` | (alias on T2) | dropped (G2) | – |
| F7 | `bawandglow_entrypoint_1`, `_2` | `forget_glow`, `spawn_glow_later` | hooks (R-hook) | C5 |
| F8 | `_3`, `_4`, `_5`, `_7` | `strike_with_wand`, `want_glow`, `drop_glow`, `fade_glow` | world fns | C4, C6 |
| F9 | `_6` | `WandGlow::reset` | block method | C4 |
| F10 | `func_80800000_chwandglow`, `_808000E8`, `_8080011C`, `_80800218` | `glow_draw`, `glow_on_remove`, `set_glow_phase` [D: K&R], `glow_update` | kind hooks | C7, C8 |
| F11 | `chwandglow_entrypoint_0` to `_3` | `spawn_glow`, `delete_glow`, `start_glow_fade`, `wand_glow_entry` | kind API | C9 |
| F12 | `func_80800000_chmumbohealspell`, `_80800074`, `_808003A8`, `_80800800` | `heal_first_update`, `heal_update`, `heal_on_message`, `heal_draw` | kind hooks | C10, C12, C13 |
| F13 | `func_80800450_…`, `_80800740_…` | `set_heal_phase` [D: K&R], `move_gathering_column` | private | C11, C13 |
| F14 | `chmumbohealspell_entrypoint_0` | `heal_spell_entry` | descriptor | C13 |
| – | – | `glow_owner`, `with_effect` | new private helpers | – |

31 originals: 29 planned, merged 0, split 0, deferred 0, dropped 2 (sizes). O6/O7: none
(C11 keeps each phase's call order; the effect is taken out and stored back around each
L5 call).

## 6. The cut

`mumbo.rs` (~80 lines), `mumbo/wand_glow.rs` (~180), `mumbo/spells/heal.rs` (~230).

## 7. Idioms

- `heal_update` and `set_heal_phase`: one `match` arm per phase, the effect through
  `with_effect(world, actor, |w, fx| …)`; phase 10 `expect`s the dinosaur with the
  message "heal spell: no sick dinosaur" (Q-4dT2-10).
- `glow_on_remove` calls the stored hook with `.expect("wand glow: no removed hook")`.
- The heal draw: `if let Some(…)` on the block, then `apply_magic_tint(fx, gfx)` and
  `draw_magic_effect(fx, gfx)` (Q-4dT2-7).

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | wand component 5 | `WAND_COMPONENT` |
| N2 | actor 0x164, 0x52D, pad 0x10 | `WAND_GLOW_ACTOR`, `SICK_DINOSAUR`, `HEAL_PAD` |
| N3 | progress flags 0x9DE, 0x9DF, 0x15E, 0x189, 0x9F3 | spell asked, spell done, child healed, spell learnt, spell cast (P; 4b-1's flag names where they exist) |
| N4 | the phases | T3, T5 |

## 9. For the specification and the adapter

- Specs per overlay: `bamum`, `bawandglow`, `chwandglow`, `chmumbohealspell`; L5's calls
  are stubs (the effect block's bytes are the adapter's, 5-0's data block 0).
- Bands: intensity 0 and tiny (count rounding 0/1), glow level 0..1 (alpha), heal phases
  1–11 and 0/12; message codes 0x4B, 0xB with 0x10 and 0x11, 0x49 with 0x71 and 0x70.
- Draws: C3's three random offsets in x, y, z order.
- DEVIATIONS (P1-22): the panic rows (C5, C6, C9, C12) marked glitch candidates, with the
  case check's reachability: the spawns without an actor and the dinosaur not reached
  as traced, the deferred hook's empty slot (C5) unsettled (`clockwork_kazooie.md` §9).
- `apply_magic_tint(fx, gfx: &mut DisplayList)` if `tint_active_scissor` writes the
  display list; the porter confirms it in `bt_render` (Q-4dT2-7, P2-111).

## 10. Considered and rejected

- The glow's owner as a field of `GlowState`: the placement number is the original's
  storage and other code may read it (Q-4dT2-9).
- `MagicEffect` behind `&mut` from the world: R-local forbids long borrows; the
  out-and-back helper is 5-0 §3.6's exception.

## 11. Open questions

Q-4dT2-6, -7, -8, -9, -10, -12 (in `clockwork_kazooie.md` §11); all answered 2026-11-18 there.

## 12. Checks

- [x] The C of all 31 functions read; each once in §5; alias check passes.
- [x] Stop points C3, C7; wrap C11; draws C3.
- [x] Pointers: `Option<MarkerId>`, typed ROM references (T6–T8).
- [x] Closed sets: T3, T5 (O2); `wanted` O1.
- [x] Types grepped (`WandGlow`, `MumboForm` only in the interface).
