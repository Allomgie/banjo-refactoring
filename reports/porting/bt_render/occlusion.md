## Findings: bt_render::occlusion (from core2/1EC1AD0.c)

Ported: 11 functions (`func_800E829C`, `func_800E82EC`, `func_800E86DC`, `func_800E8714`, `func_800E87E0`, `func_800E8830`, `func_800E8870`, `func_800E88AC`, `func_800E88E4`, `func_800E8918`, `func_800E8A20`). `func_800E81E0` (depth decode) belongs to `bt_platform::gfx_backend` and is `ProbeEnvironment::linear_depth`. Verification kind confirmed `snapshot` (no display list). Specs: `verification/specs/bt_render/occlusion*.toml` (six files: one per state of the free list, one for the equal cases). Adapter `port_tests/src/render_occlusion.rs`. Oracle: 17 entries of the main file plus 9 in the four others and 2 in `occlusion_equal.toml` (the equal cases of the depth comparison), 500+ cases each, 0 mismatches, 0 undefined. First real user of I18: `func_800A8984` per slot, nullable (update), non-null (queries).

- **[E]** `D_8012D600` and the words behind it are one block (`OcclusionProbes`): `func_800E829C` clears the `active` words of the ten view records.
- **[E]** The free list is `FreeListPool<Probe>`; the adapter lays the link over the first two bytes of free slots only.
- **[E]** `func_800E88AC`/`func_800E88E4` return `func_800E8918`'s `s16` (callers compare with 1); `func_800E86DC`/`func_800E87E0` return nothing.
- **[E]** The jiggy minigame hook of `func_800E82EC` stays in the update (`ProbeEnvironment`).
- **[D]** K&R/`int`-without-return functions, `func_800E8870` takes a float as `s32`, the two struct views of `D_8012D600` (decomp notes fragment).
- **[G, latent]** `func_800E8918`: unchecked viewport index; `func_800E8714`: handle is a byte (deviations fragment).
- **[A]** `func_800E8A20`: the oracle sees `freelist_defrag` as a stub returning another object; the port's list does not move. The depth buffer stubs (`func_8001A0C0`, `func_800E81E0`) return one value per case; the decode itself is not verified here (platform).
- **[Q]** Move the jiggy hook (flags 0xD4E/0xD4F) to the caller?

Mutation check (copy of the repos, baseline verified green): first pass 85 of 85 patterns caught but with a failing baseline (one entry of `occlusion_empty.toml` used an invalid stub), so it is void. Valid rerun, every 3rd of the 86 mutants: 26 caught, 3 survived: `|difference| < tolerance` -> `<=`, `difference > 0` -> `>=` and "pending set when on screen only" (equivalent: on screen implies in front). The two boundary mutants were a gap (the equal cases were not drawn); `occlusion_equal.toml` (28 -> 31 entries in all) now has samples whose difference is 0 or equals the tolerance, and both mutants are caught on a rerun. The third stays equivalent.
