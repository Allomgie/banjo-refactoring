# Findings: bt_game_core::subsystems::collision, the rest of `g2/collision_volumes.md` (from core2/1E8A670.c, core2/1E78BF0.c, core2/1EE27C0.c)

Step `rest_collision_volumes` of wave 4b (the rest of one plan: 21 originals). Worker w2,
branch `port/w4b-rest-collision-volumes`. The plan's core is on main (4b-2's `collision`,
step K0-world); this step ports F1 to F24 of `collision_volumes.md` into the three files its
section 6 names: `subsystems/collision/hit_volumes.rs` (F1 to F10), `push_out.rs` (F11 to
F15) and `area.rs` (F16 to F24).

## What is ported

Every entry has 600 cases (22,200 in all, one run), 0 mismatches, 0 undefined. "Nonzero" is
the number of cases whose answer is not 0 (a hit, a push, a found marker).

| Original | Rust | Entries | Nonzero | Traps and notes |
|---|---|---|---|---|
| `func_800B0D80` | `hit_sphere_place` | 1 | 79 | the stack is left with the bone's matrix pushed on a hit; ids 0 to 9, 255, 256 and -1 (an id beyond a byte finds no sphere); the model matrix `D_80127EA0` is derived by the adapter (O10) |
| `func_800B0ECC` | `sphere_hits_boxes` | 1 | 54 | half the cases are a grid scene (small integers, quarter turns, scale 1, 2 or 1/2) where touching occurs; the mask from 0 to 255 and the specials 0x80000000 (id 0), 0xFFFFFFFF; ids to 40 (the shift modulo 32) |
| `func_800B1110` | `sphere_hits_cylinders` | 1 | 96 | as above |
| `func_800B1328` | `sphere_hits_spheres` | 1 | 78 | the sphere index (`D_80127EE0`) compared as a state word |
| `func_800B1508` | `sphere_hits_bone_boxes` (helper `outside_face`) | 1 | 98 | a hit leaves the stack one deeper (G5), a miss pops; the model matrix is a state word the test fills with a placement |
| `func_800B196C` | `sphere_hits_bone_cylinders` | 1 | 107 | as above |
| `func_800B1D3C` | `sphere_hits_bone_spheres` | 1 | 60 | the bone's matrix replaces the stack (the pointer ends at index 0); the sphere index stored |
| `func_800B1F8C` | `sphere_hits_model` | 2 | 162, 164 | with a skeleton (the bone list) and without (NULL); the model matrix word is written on the skeleton path |
| `func_8009F440` | `push_player_out_of_turned_box` | 2 | 193, 393 | the second entry has integer stubs and quarter turns: touching a face on every axis |
| `func_8009F678` | `push_player_out_of_box` | 2 | 231, 432 | as above |
| `func_8009F860` | `push_player_out_of_cylinder` | 4 | 38, 123, 133, 152 | random stubs; the player at (3, y, 4) from the origin (the distance equals the reach: a push) with its top and bottom touching; the player on the axis (the distance 0 draws two random numbers) |
| `func_8009FA20` | `push_player_out_of_sphere` | 3 | 20, 100, 133 | random stubs; the squared distance equal to the reach squared; the distance 0 (three random numbers) |
| `func_801098D0` | `marker_within` | 3 | 339, 223, 150 | the custom hit test (answers: any word, then 0 and 1, so the part struck is the low four bits) or the bounds; the bounds' boundary (the distance 5 against the reach 5) |
| `func_801099D0`, `func_80109BEC` | `hit_markers_in_radius` | 1 + 1 | 62 | the wrapper drops the answer (entry without a return); filter callback or NULL, attacker or NULL, hit types -1 to 3, the querier's mode 0, 1 or 3 to 7 |
| `func_80109C20` | `hit_markers_in_radius_unaimed` | 1 | n/a | no caller in the game; void |
| `func_80109C4C` | `hit_markers_in_radius_as` | 1 | n/a | void; the attacker's kind after the call equals the one before (the marker's word is compared) |
| `func_80109CC4` | `area_hit_other_kinds` | 1 | 58 | the area-hit bit of the territory word of each actor hit |
| `func_8010A01C` | `nearest_marker_in_cone` | 4 | 11, 9, 20, 31 | the actors answering no message (-1), 0, 2 or 3 target points; the length is positive (a length 0 with a radius 0 divides 0 by 0) |
| `func_8010A2FC` | `nearest_target_point` | 4 | n/a | void; points -1, 0, 1 and 3; the out vector is compared as an object |
| `func_8010A6B0` | `player_sees_actor` | 1 | 136 | `func_800C6A7C` runs for real over the provider registry (none, the map's, the cube props' or both) with the providers' tests as stubs |

The ten helpers of the plan are private items (`masked` F10, `outside_face` F9, `box_push` F13,
`area_candidate` F21) and are seen through their callers. `func_80109BEC` is merged into
`hit_markers_in_radius` (the plan's F17): its entry has the same Rust function.

## Verification

- Specifications: `verification/specs/bt_game_core/subsystems/collision_volumes.toml` (the hit
  volumes, TU `core2/1E8A670.c`), `collision_volumes_push_out.toml` (`core2/1E78BF0.c`),
  `collision_volumes_area.toml` and `collision_volumes_target.toml` (`core2/1EE27C0.c`; the
  second holds the cone, the target point and the line of sight). All `verification = "snapshot"`
  (confirmed, R-6.5: the functions read and write the matrix stack, the markers and the sphere
  index), `callees = "tu"`, the rest named under `allow`.
- Adapter: `port_tests/src/subsystems_collision_volumes.rs` with the submodules
  `subsystems_collision_volumes/{hit,push,area}.rs` (no extra `pub mod` line); the oracle test
  `port_tests/tests/subsystems_collision_volumes.rs` (`COLLISION_VOLUMES_ONLY=<originals>` selects
  entries, `COLLISION_VOLUMES_VERBOSE=1` prints the differing bytes of a first mismatch).
- The test builds the scene the layouts cannot draw (`populate` of each submodule): the elements of
  a model's hit section (the offsets of the cylinders and spheres move with the counts), the bone
  matrices, the markers, props, cubes and actors of an area query. The stack is the matrix stack's
  state words as in `bt_core/math/matrix_stack.toml`; the sine table is installed into the port
  (`trig::install_tables`).
- Hooks are callbacks (I19): `marker.get_info`, `info.hit_test`, `handlers.can_hit` and `filter`,
  logged by name with their arguments; the caller's filter word is written into the input by the test.
- Oracle runs until green: the first full run was green for the eight volume functions; the push-outs
  needed `sqrtf` and `func_800EF334` under `allow` and the B-10 switches; the area functions needed the
  actor vector's pointers inside the object and the cubes' empty handle; in all 14 oracle runs and one
  gate run before the mutation job (see the final answer for the totals).
- Unit tests (`cargo test -p bt_game_core --lib collision`): the mask bit of id 0, touching a box, the
  stack's depth after a bone hit (box and cylinder, G5), the sphere index, equality of the bone sphere
  test, the face pair, `box_push`'s axis, clamp and touching.

## Deviations from the plan

| Plan id | What I did | Why, evidence |
|---|---|---|
| N2, T4, T5 (`half_scale`) | the three bytes are `half_angles`: the volume's turn per axis in units of two degrees | every test doubles them and hands them to the matrix library as the volume's rotation (`func_80019A10`, `func_80019994`, `func_80019924`, `func_800198D4`); the oracle cannot see names, the C is the evidence; 4a's `kit::volume` names the same bytes `rotation`, "in half degrees" |
| T3 to T6 home | `ModelHitVolumes`, `ModelHitBox`, `ModelHitCylinder`, `ModelHitSphere` stay in `hit_volumes.rs`; no `bt_assets::model` fragment written | the plan's stand-in; the typed view of `bt_assets` does not exist, and the lower-crate fragment (`APPLY_A.md` 5.2) is not part of this brief's fragment list. **4a's `kit::volume::HitVolumes` decodes the same section without the ids**: the two should become one type (open question) |
| T3 owner access (F8) | `sphere_hits_model` reads the volumes through the new `ModelWorld::hit_volumes(&self, AssetRef)` and the bones through `ModelRenderWorld::bone_matrix_list(&self, BoneMatricesId)` (data, not calls, not logged) | the plan says "from `PosedModel`": the pure tests need owned values so that the stack can be borrowed while they run (a copy of the list); D-4b-5 below |
| `VolumesEnv`, `PlayerBodyCalls`, `AreaCalls`, `EngineWorldAdditions` | not declared; each function names its bounds (`W: PlayerWorld + EngineWorld` for the push-outs, `W: ActorWorld + HandlerWorld + GridWorld + CollisionState + FrameworkWorld + CombatWorld` for the area hits, `W: CollisionEnv + PlayerWorld + FrameworkWorld` for the line of sight) | the scratch crate's stand-ins do not exist on main; the real service traits do (the plan's own words: stand-ins) |
| `PosedModel2` | the committed `PosedModel` of `subsystems/collision.rs` | the plan calls it a stand-in "until the interface's form is in the crate"; it is, with the same fields |
| C8 (`dispatch_contact`) | reached through the new `FrameworkWorld::dispatch_contact(marker, other, slot)` | R-reach (INTERFACE 5.1): a 4a function with further bounds (`HandlerWorld`, `PlayerWorld`, `SessionWorld`) goes through `FrameworkWorld`; the stub of the oracle is `func_800EB210` |
| C8 (combat `match_hit`) | `CombatWorld::resolve_hit(attacker: Option<MarkerId>, target: MarkerId) -> bool` (`_glhittableDll_entrypoint_1`) | the original calls entry 1 ("match, then send the hit to both"), not entry 4 (`match_hit`); 4d's plan (F17) gives the method the name `resolve_hit` and takes the attacker as `MarkerId`: the NULL attacker of `func_80109C20` (no caller in the game) needs the `Option`; 4d aligns the form when it completes the trait |
| C10, C11 (message 0xA2 and the replies) | `FrameworkWorld::target_points(actor) -> Vec<Vec3>`: one method for the send of the message and the read of the reply registers | INTERFACE 5.1 (one method per callee pair: the second only fetches what the first prepared); 4a's `MessageReplies::pointer` has no variant for a list of points. The stubs are `func_8010108C` (the count) and `func_80101080` (the list, only when the count is positive) |
| N5 (`area_hit`, ActorIds bit 1, +0x6F) | bit 1 of the territory word (`TerritoryFlags`, +0x70), the byte at +0x73 | the C's local `unk_6F` is followed by eleven bytes of padding after the four of the flag word, so the byte is at +0x73; the oracle showed the write at +0x73 (`collision_volumes_area.toml`, `func_80109CC4`) |
| N5, N6 (views) | the two bits are private constants of `area.rs` (`AREA_HIT`, `TARGETABLE`) | the views are demanded of 4a (Q-4b2-7) and are not on main; they are to be replaced by 4a's views |
| F21 `area_candidate` | takes `&W` and a fifth parameter `other_kind_than: Option<u32>` that F20 uses for its kind test | one helper for the two walks (the kind test sits between the id test and the actor lookup in the C; pure) |
| F13 `box_push` | takes the player's box already moved and the step; `None` when they do not overlap | as the plan; the step is read before the test (a state read, not logged) |
| F22 | the origin goes to `cubes_around_and_outside` | K&R: the C passes no argument and the callee reads `$a0` (decomp note) |
| `PlayerExtent` (4c T33) | declared provisionally in `actors/player.rs` | `PlayerWorld::extent` returns it; 4c's group 2 completes it |
| B-10 | switched off with reasons in 22 entries (the rotations and scales of the volume tests, the push-outs, the cone) | see DEVIATIONS section 5 rows in `integration/deviations_sec5.md`; each entry's `b10` text has the reachability |

## C lookups

The plan has contract rows but no bodies or formulas ("No body, formula or quoted C"), so the C of
every function was read before it was written (kind: plan unclear, bodies). What it showed that the
plan did not say:

| Function | What the C showed |
|---|---|
| `func_800B0D80` | the model matrix is copied from the stack before the bone's matrix is pushed; the radius is the distance between the transformed centre and the transformed point one radius above it; a miss writes nothing |
| `func_800B0ECC`, `func_800B1110`, `func_800B1508`, `func_800B196C` | the "half scale" bytes are doubled and handed on as a rotation (see the deviations); the cylinder's height is negated as an integer before the conversion (a height of 0 gives +0.0 below, which matters for the sign of zero) |
| `func_800B1328`, `func_800B1D3C` | the model-space sphere test and the bone sphere test take the query point into model space once, before the first sphere (even without spheres); the bone sphere test replaces the stack with the bone's matrix (`mlMtxSet`), the model-space one does not |
| `func_800B1F8C` | with a skeleton the stack is set to the placement and the model matrix taken first (`D_80127EA0`); the sphere test comes first on both paths |
| `func_8009F440` | the stack is reset and set twice (the inverse and the direct placement) |
| `func_8009F860`, `func_8009FA20` | the random numbers are drawn after the push is computed (two for the cylinder, x then z; three for the sphere, x, y, z) |
| `func_801098D0` | the part passed to the hit test is bits 4 to 1 of the halfword at +0x1A; the answer's low four bits go to bits 4 to 1 of the halfword at +0x18 |
| `func_801099D0` and its siblings | the marker's "enabled" is its collidable bit (bit 9 of the packed word), its "id" the model asset, the kind the top ten bits of the packed word; the actor's "disabled" is bit 17 of +0x64 (`pending_delete`); a prop is a candidate when enabled (bit 4) and a marker's (bit 0) |
| `func_80109CC4` | the area-hit bit is at +0x73 (see the deviations) |
| `func_8010A01C` | `func_800BE444` and `func_800F0C68` are called with the K&R arguments (decomp notes); the target points come from `func_8010108C(actor, 0xA2, 0)` and `func_80101080()`, the model centre only when the count is not positive |
| `func_8010A6B0` | the segment query's skip mask 0x4A0021; `func_800F57F0` is the player's first hit sphere (the radius is not used) |

Surviving mutants that needed the C: see the final answer.

## Findings

- **\[G, reachable\]** `func_800B1508`, `func_800B196C`, `func_800B0D80`: a hit leaves the bone's matrix pushed
  (G5). Reproduced; the stack's capacity panic is the console's overflow. DEVIATIONS row.
- **\[G, latent\]** The volume tests index the bone list unchecked, the area queries index the actor vector
  unchecked: the port panics (the messages are bt_render's and the actor array's). DEVIATIONS rows (glitch
  candidates); no new message of this module.
- **\[D\]** `func_80109CC4`'s bit field is at +0x73, not +0x6F; the "half scale" bytes are a rotation;
  `func_8010A01C` calls `func_800BE444` without an argument and `func_800F0C68` with four; `func_80109BEC`,
  `func_80109C20`, `func_80109C4C` declare `s32 pos`; the player is `PlayerState *` or `s32`. DECOMP_NOTES rows.
- **\[E\]** The pivot argument is dropped (always NULL, Q-4b2-15); `D_80127EA0` is a parameter (O10); `D_80127EE0`
  is `Collision::last_hit_sphere`; the shift of the mask is taken modulo 32 (id 0 is bit 31, a plan decision).
- **\[A\]** The oracle cannot see `D_80127EA0` after a call that does not write it (the adapter derives the word
  for `func_800B0D80` and `func_800B1F8C` with a skeleton); a cone of length 0 and radius 0 (0/0 on the console,
  NaN in `bt_core`) is outside the domain of the specification (no caller passes it).
- **\[A\]** The hooks of the area queries are compared through the callbacks' logs; the custom hit table's getter
  (`marker.get_info`) is a callback that hands out the table.
- **\[A\]** The counts of the hit section are drawn from 0 to 3/3/4; the stack's depth below 30 (a push on the 31st
  matrix is the stack's own panic).
- **\[Q\]** (1) 4a's `kit::volume::HitVolumes` and this module's `ModelHitVolumes` are two decodings of one section (the
  plan wants one, in `bt_assets::model`, with the ids). (2) 4d's `CombatWorld::resolve_hit` takes a `MarkerId`
  attacker; this step declares the method with `Option<MarkerId>`. (3) 4a's views for N5 and N6 are missing (the
  plan's Q-4b2-7); N5 is the territory word's bit 1, not ActorIds'.
- **Functions without a caller:** `func_80109C20` (`hit_markers_in_radius_unaimed`: "No caller in the game, decomp
  `dd255b2`" in its doc). Verified and unit-free like the others.

## Glitch candidates and narrowed domains

No new panic message of this module (`area.rs`, `hit_volumes.rs` and `push_out.rs` panic only through
`expect` messages of existing items: "a marker's prop in a cube holds its marker", `BoneMatrixList::matrix`).
Narrowed domains of the specifications (not of the port): a positive cone length; the pivot NULL; scale from 0.1
(the callers do not call a scale of 0); every marker of a prop has an actor index inside the vector; counts of
the hit section within 0 to 4.

## Deferred entries closed

None (`mapping/deferred.toml` names none of the 21 functions).

## New service methods (D-4b-5)

Each required, with a doc naming the original callee and its owner; each has its unreached stub in
`test_stubs.rs` (the crate's tests) and in the runner's macros, and an explicit body where an adapter reaches it.

| Trait | Method | Original | Needed by |
|---|---|---|---|
| `PlayerWorld` | `extent_box`, `next_position`, `extent`, `sphere_extent` | `func_800A30B4`, `func_800F4200`, `func_800A3148`, `func_800A3200` | the push-outs |
| `PlayerWorld` | `state_lacks_trait_200000`, `first_hit_sphere` | `func_800F4B4C`, `func_800F57F0` | `player_sees_actor` |
| `FrameworkWorld` | `target_points`, `dispatch_contact` | `func_8010108C` with `func_80101080`, `func_800EB210` | `nearest_marker_in_cone`, `nearest_target_point`, the radius hits |
| `ModelWorld` | `hit_volumes` | the typed view of `func_800B2824`'s section | `sphere_hits_model` |
| `ModelRenderWorld` | `bone_matrix_list` | the block `func_800ADE2C` indexes | `sphere_hits_model` |
| `CombatWorld` (new, `subsystems/combat.rs`) | `resolve_hit` | `_glhittableDll_entrypoint_1` | the radius hits |

The type `PlayerExtent` (4c's T33) is declared provisionally in `actors/player.rs`.

## Changes to code on main and why

- `actors/framework/world.rs`: the methods above (ModelWorld +1, ModelRenderWorld +1, PlayerWorld +6, FrameworkWorld +2).
- `actors/player.rs`: `PlayerExtent`. `subsystems/combat.rs`: `CombatWorld`.
- `actors/framework/test_stubs.rs`: the stubs of the new methods (`unreached_model_extras`, `unreached_model_render_world`, the new
  macro `unreached_player_volumes` and its calls in `unreached_player_world` and four unit-test worlds); `subsystems/progress.rs`:
  the two `FrameworkWorld` stubs of its test world.
- The runner's stub macros (`framework_stubs.rs`, `framework_resource_stubs.rs`): `unreached_player_volumes`,
  `unreached_hit_volumes`, `unreached_player_rest_but_move_to` and `unreached_player_move_to` (`unreached_player_rest` is their
  sum), `unreached_mesh_group_methods_but_bone_matrix_list`, `k0d_geometry_world_stubs_but_map_hit_model`, and calls in 24 adapters.
  No behaviour changes.

## Decisions a reviewer should check

- `ModelWorld::hit_volumes` and `ModelRenderWorld::bone_matrix_list` as data methods (`&self`, not logged, a copy): the alternative
  is a service call per volume that the oracle would log.
- `FrameworkWorld::dispatch_contact` and `target_points` (see the deviations).
- The area bits N5 (territory word) and N6 (components word bit 17) as private constants.
- Switching B-10 off in 22 entries: each reason is in the specification; the effect was measured per entry.
- `ModelHitVolumes` beside 4a's `HitVolumes`.

## Fragments

`integration/`: `mapping.toml` (the three TUs: notes; `core2/1E78BF0.c` to `in_progress` with the verification kind confirmed),
`types.toml` (`ModelHitVolumes`, `PlayerExtent`; checked with `types_classify.py --check` on a scratch copy), `deviations.md`
(4 rows), `deviations_sec5.md` (4 rows), `decomp_notes.md` (5 rows), `lib_rs.txt` (`pub mod subsystems_collision_volumes;`; no
helper module: the three parts are submodules of the adapter). No `deferred.toml`, no `cargo_deps.txt`.
