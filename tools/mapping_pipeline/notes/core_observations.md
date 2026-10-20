## batch 13
- new module bt_game::actors::player::party (1ECE0B0 roster D_80135490[8] + 1ED2190 split-up/swap SM; merge)
- ~177/241 funcs in 1ECE0B0 are one-line wrappers indexing D_80135490[idx] -> methods on Player
- player interrupt request API (1E72EA0 arg block + func_8009E7C8 = bs_checkInterrupt) -> typed PlayerInterrupt enum; 1E77A20 too
- music manager 1ED4E30 (6 slots, BK-style), with core1/1E2E730, 1E2F380, core2/1ED68A0 underneath; sets progress flags 0x53E+
- defrag fixups everywhere -> blanket rule "defrag not ported"
## batch 16
- camera system 1EE92B0 (camera object) + 1EE9AB0..1EEF790 = BK nc/dynamicCamera; 1EE9AB0 core: 0x98 header w/ 25 component ptrs, size table D_80124950 -> one module subsystems::camera with typed components
- overlays nc/ba/* = camera modes (not player); nc/fixposrot, nc/pod camera types; mode table D_801247A0 (27 x enter/update/exit) -> enum CameraMode + trait
- duplicated smoothing helpers (1EE9AB0, 1EEC090, 1EEF790; func_801158EC == func_801128D4) -> bt_core::math damped approach / AngleRotator
- 3 inflate copies: boot/1140.c, core1/1E33CF0.c, core2/1EF01E0.c (+hasm 0x1EF0820 rest of inflate) -> bt_rom::compression
- 1EED8E0 near/far clip in camera; 1EEE770 split: underwater detection camera, wobble+tint render::effects
## batch 07
- particle system: 1E93440 (emitter core + bytecode script interpreter ops 0x01-0x34) + 1E95650 (draw part) + 1E8DFA0 (emitter list) -> render::effects particles; >30 overlay users. func_800B5680 param misnamed map_id (is height)
- world render order: func_800E9F20 in 1EC3810: sky 1E995C0 -> reflection begin 1E95F80 -> opaque map 1E97EF0 -> cubes/props 1E96E60 -> 1EAC810 -> translucent -> particles -> reflection pass  => backbone of world::scene
- splits: 1E97EF0 (map model draw vs map collision, via func_800C6A28 in 1EA0210), 1E99980 (dialog/pause glue/fb copy), 1E91790 (font printer vs weather particles); 1EAC810 font tables + cube/prop draw
- many core2 TUs are thin wrappers around overlay entrypoints (gccube, gcmapDll, gcmapsects, gcsky, gcdialog, gczoombox, gcnewpause) -> merge with overlays/gc counterpart
- recurring N64 patterns: defrag refresh, double-buffered vtx flips, union-singletons, dcache writeback, fb copy, z-clear via fillrect
## batch 12
- math cluster: 1EC8070 vec3, 1EC9740 geometry, 1ECA640 scalar, 1ECB0F0 angles, 1ECBB80 vec2, 1ECD070 curve lookup, 1ECBCC0 matrices/colour -> bt_core::math (80+ caller TUs; port first). K&R dropped return values = decomp artifacts
- map mesh effects: 1EC6180 (vertex group animator), 1EC7E20 (D_80127EF8 effect list, idbounce hooks) + overlays/id/* + gl/id, gl/idmake -> world::scene for now; suggests world::mesh_fx
- 1EC4CC0 marker/prop layer (200x0x30 markers pool) split: framework / scene (7-layer prop draw lists) / spatial (nearest prop); maybe merge with 1EC2FD0 into prop module
- 1ECD170 = PlayerState object: 86 subsystem subblocks sized by fn-ptr table D_801235D0 -> typed struct; belongs with 1ECE0B0 in actors::player
## batch 02
- core1 1E41100..1E44F80 = Rare-modified libultra audio library (n_al*, cmd list builders: save, mix, envmixer, ADPCM, resample, filters, + seqplayer internals); merge with 1E36640, 1E38AA0, 1E39740, 1E39CE0, 1E3DC30..1E3EDE0. Rare extensions: param events 0x11/0x12/0x13 lowpass/pole filters per voice; mono/headphone/surround flags
- new module bt_audio::sequencer (MIDI events, voice alloc, compact-MIDI) split out of 1E411A0, 1E42660, 1E42810; synth side -> platform::audio_backend
- new module bt_render::animation: anctrl + 1E64F00 (pose cache + Animation obj) + 1EB93C0 + 1EB9940
- player cluster: baanim, 1E66990 (move preconditions/abilities), 1E67DA0 (player marker/collision/damage), 1E68670 (attack, hold), 1E6A190 (timed model slot seq/eyeblink?). 1E691A0 = ~80 wrappers to 1ECE0B0 via active player id
- core1bss2 matching artifact; overlays.c -> platform::overlay; anti-tamper: overlay header XOR w/ decompressor CRCs; 1EAAD80 XOR-obfuscated item counters
## batch 01
- 1E36640..1E3EDE0 Rare-modified libultra audio: sndplayer, seqplayer + parser, evtq, osc, synth driver, voices, reverb. proposed bt_audio::engine {sndplayer, seqplayer, cseq, evtq} between game audio and platform::audio_backend (synth/voices/reverb). (conflict w/ batch 02's bt_audio::sequencer -> unify)
- splits 1E3DEF0 (evtq vs synth voice alloc), 1E3ECA0 (cents helper vs synth delete), 1E36640 init/close -> backend; sndplayer plays sound IDs w/ chained follow-ups looked up in core2/1EC2350; 32-entry volume group table
- debug/crash: 1E34E70, 1E34F80, 1E35DD0 (30x56 console, 5x7 font in fb, printf, crash handler: fault/sched hang/watchdog/OOM -> gz debugger overlay) -> platform::debug with overlays/gz
- crc.c checksums RAM code (anti-tamper) -> no-op; 1E33CF0 inflate wrapper returns 2 CRCs used by overlays.c to deobfuscate overlay headers
- memory: 1E33860, 1E36310 (heap 0x2C8800 ending 0x80400000) with heap/defrag/memory; audio list 1E38970, audio bump allocator 1E389F0 -> std
## batch 10
- new subsystems::splines: 1EAF950 second half + 1EDED00 (per-actor spline state) + 1EA1270 (spline math) + overlays/gl/spline
- asset cache: 1EAED30 (refcounted loader, 130 slots, ROM asset table 0x3666 entries) + 1EAF950 (136-entry cache by id, age eviction) + 1EBE020 (async prefetch 4 slots, decompression) -> bt_assets::cache; table lookups -> bt_rom::tables
- model/anim cluster: 1EB5E70 (model renderer = BK modelRender), 1EB52C0 (anim textures), 1EB57A0 (23 pts per model), 1EB93C0 (pose 109 bones quaternions), 1EB9940 (anim eval) + 1E875C0/1E64F00 -> bt_render::anim(ation)
- hasm 0x1EB9DB0: func_800E04C0 keyframe interpolation, func_800E084C -> port from asm
- shared: delta time 1EB2840 func_800D8FF8, game flags 1EB3750 (func_800DA298/544), 2 RNG streams 1EB5980. gldb overlay used in asset type 10 + check every 1024 frames on flag blocks (unknown, maybe anti-tamper)
## batch 03
- player component system: each TU = sub-struct with getSize/init/free/update/defrag. need player submodules {lifecycle,input,flags,timers,model,collision,ledge,climb,eggs,effects}
- 1E72180 = master init/update/free/draw/defrag for ~60 subsystems; order matters -> explicit update fn; optional overlay subsystems _ba*_entrypoint gated by func_8009AD78 -> Option<Box<dyn PlayerSubsystem>>
- capability mask stack 1E6B700 (draw/physics/collision/anim/update/input), per-button locks bakey; bakey+bainput+bastick -> player input on top of bt_input (1E965B0)
- NONMATCHING bastatetimerlist_init differs semantically from matching version! port follows matching asm. -> rule
- 1E6B900 model + egg ammo; 1E71B00 bone pose overrides + climb target; 1E6F080+1E700B0 one collision system (ledge=7, climb=5); 1EA5180 bound volumes (_gcboundDll) no slot
## batch 14
- actor framework: 1ED8C80 update loop, 1EDFED0 actor array, 1EDA900 message dispatch, 1EDAEA0 draw; component pools by s16 handle: anim (1EDDA60+1EDB4D0), model res 1EDCA30, floor tint 1EDDC40, spline+vtx fx 1EDED00, vtx instances 1ED9D70 -> Option<Component>/slotmap
- ActorInfo at actor+0x10 (overlay stub) -> trait/vtable
- per-model effects/lighting: 1EDED00 2nd half (gl/idmake, gl/id: 11 types), 1ED9D70 2nd half (vtx copies, tinted vtx cache gl/packvtx), 1EE0310 actor lighting -> render::model (instance/vtx_effects?)
- 1ED68A0 level music theme controller (merge 1ED4E30, overlays/co/themedll); func_800FF060 math
- mailbox globals D_80135A70/7C/80; decomp bug suspicion func_801013A8 stale local_3
## batch 15
- actor framework ext: 1EE06E0 respawn, 1EE1510 ctor/spawn, 1EE4020 marker target classes, 1EE73D0 shared anim slots, 1EE27C0 accessors; ActorInfo descriptor -> actor-kind trait + bitflags
- new subsystems::combat: 1EE27C0 damage rules (health, scaling, knockback, burn/freeze, death drops)
- possible actors::ai/perception: 1EE5DF0 + targeting in 1EE27C0
- lighting family: 1EE7960 dir, 1EE8100 point, 1EE8B70 additive point, 1EE8860 env-map UV -> render lighting; via callback table D_80123030; fixed-point maths bit-exact
- level-index-keyed (D_8012762C) behaviours; fn ptr tables D_80124714 locomotion
## batch 06
- defrag everywhere; 1E80A70 global defrag pass; 1E8DC70 only defrag; 1E32FE0 s16 handle tables -> none
- model data: 1E8BFE0 header accessors, 1E8A670 vtx lists -> assets::model; 1E875C0 bone mtx list (BK animMtxList) + vtx tint -> render::model; 1E8A670 hitbox volumes -> collision; 1E83B90 tri mesh queries -> world::spatial (maybe one collision module)
- particle: 1E8DFA0 emitter mgr+physics, 1E8EFC0 44 shared emitters cache, 1E8DCD0, 1E8F430 slot groups + 1E93440,1E95650 -> render::effects but update does raycasts/water/sounds -> game::subsystems::effects or traits
- lighting 1E8CC00 nearest lights + 1EA1DA0 -> render::lighting; weather 1E8F430 dispatcher fxleaves/fxrain; text print queue 1E8F430 + 1E91790 on font assets 1E8A640, font mgr 1EAC810 -> render::sprite (text)
- vector.c, freelist.c, 1E8D2C0 (shared VLA pool, s16 handles) -> collections/std. func_800B2C1C use-after-realloc bug, unused
## batch 09
- new world::triggers (1EA78C0 detection, 1EAEB40 dispatcher + gcsectionskip warps), subsystems::timers (9 countdown slots w/ HUD), subsystems::cheats (1EAD6C0)
- player vitals: air (1EA78C0) + health (1EAE6C0); inventory 1EAAD80 + collectible registry 1EA9160 -> collectibles; HUD binding 1EABAC0 -> ui
- anti-cheat XOR inventory with own instruction bytes + heap relocation -> plain
- cube grid 1E96E60 used by collision 1EA6B20, culling 1EAC810, 1EAC200, triggers 1EA78C0 -> needs one home
- game mode byte 1EAD060 (1/2/3); mode 2 replay/challenge?; deferred-command queue filled by glrecord 1E831D0
## batch 11
- new render::occlusion 1EC1AD0: z-buffer probes read back 1 frame late for camera target visibility -> depth readback in gfx_backend or CPU raycast (behaviour change!)
- splits: 1EC2350 (sprite anim / audio instrument cache / blocking ROM DMA), 1EC3810 (scene/manager/physics carry/collision/framework), 1EBE020 (DEFLATE / 4-slot streamer), 1EBCFC0 (AABB math / viewport)
- merges: 1EBCFC0+1EA3AA0 viewport; 1EC1380+1EC1990 frame/render target setup; 1EC2FD0+1E96E60 cube props
- props boundary framework vs spatial -> decide
- 1EC0300 number formatting quirks (digits as glyph indices, two-decimal floats) keep
## batch 00
- ANTI-TAMPER in core1: stick scale from 0xE955CCDD - D_8007DB54 (=1/80 only if D_8007DB54==0xAD090010; gl/reflight reads it); no 16K EEPROM -> controller 0 errored; boot/1050 + core1/1E319F0 store decompressed CRC words checked by crc.c
- frame timing chain: VI retrace count -> min retraces per frame (2=30fps; changed by bubbleelevator ovl + 1EA0AA0) -> retraces last frame = timestep -> bt_core::time (or platform::frame_pacing)
- memory cluster: heap, defrag, 1E32FE0 (249-entry handle table, per-type fixups), tidy (bg defrag thread), core2 do_tidy; ~40 core2 TUs call x=defrag(x). OOM path 1E83680 evicts caches -> maybe memory budget
- core1 mostly N64 OS layer: RSP/RDP scheduler 1E2B840, task submit + DL buffers 1E31B40, audio manager 1E2A0E0, joy thread, SI lock. portable: controller hold counters/edges/stick norm; rumble envelopes 1E2F380; music player slots 1E2E730 + 1E2F380 + 1ED4E30; matrix stack mlmtx
- mtx_asm, sin/cos, atan2 func_80013B70 asm -> bt_core::math. boot/1140 byte copy of core1/1E33CF0 (rarezip)
## batch 04
- all player code (PlayerState blocks +0xB4..+0x150); needs player submodules state_machine/interrupts, physics/position, orientation, health, appearance, sfx, collision_spheres
- player state machine: 1E72EA0 (incoming interrupts) + 1E77A20 (bs_setState, send interrupts) + 1E76360 (per-state handler table) -> trait PlayerState + Interrupt enum
- yaw.c, baroll.c, 1E75710 (pitch) same capped-rate angle approach -> generic angle in math; 1E76880 stick->facing
- splits baphysics (15-flag optional subsystem array -> 1E72180), 1E77A20, 1E78BF0 4-way, 1E78170 return-point stack -> transit (+func_800A05DC), 1E7AB30 health/HUD
- 1E7B250, 1E7BAB0 floor-colour tint + point lights -> render::effects (shared actor lighting?)
## batch 05
- camera: 1E7D460,1E7E9A0,1E7EAB0,1E7EC10,1E7EDB0,1E7EE40,1E7F220,1E7F3A0,1E82660 + 1EE92B0 + 1E9E480; layers PlayerState+0x38 -> per-player view slots 1E82660 -> camera instance -> nc*/cadb*/plcamera overlays; camera node DB + presets = asset formats
- 1E80A70 = game core loop; 6-way split: session SM, world::manager, transit, render frame/viewports, do_tidy, secret crash-debugger combo -> platform::debug. suggests render::frame/viewport
- memory pressure: 1E83680, part 1E837B0, func_800A71E0/func_800A7FD4
- game mode 5 (1E831D0): side trips: Jiggywiggy challenge (160x128 offscreen fb via 1EC1990,1E82660) + attract demo; projected player shadow 1E7F6A0 -> render-to-texture needed
