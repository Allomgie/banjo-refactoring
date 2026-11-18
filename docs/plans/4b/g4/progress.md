# Plan: `bt_game::subsystems::progress` (from `core2/1EA0690.c`, `core2/1EB3750.c`, `core2/1EB45C0.c`; decomp `dd255b2`)

> **Progress note (group 4b-4, the game services; 2026-11-17).**
> Done: all seven plans (`progress.md`, `ui.md`, `dialog.md`,
> `cutscene.md`, `effects.md`, `cheats.md`, `mesh_fx.md`); their
> declarations compile in `workers/p4b/g4` (`cargo check`, no warning);
> every "no caller" claim checked by a grep of the whole decomp. In
> progress: nothing. Remaining: the author's answers to §0.3 and the
> other groups' answers to §0.4. Read: as §0.5 says. End criterion met:
> seven plans with compiled declarations and the questions of §0.3.
>
> **Answers applied (2026-11-18):** Q-4b4-1 to Q-4b4-20 (§0.3) and the
> demands on this group: P4-07 (`GameFlag::MOVER_OFF`, `Cheat::SUPERBADDY`,
> `update_conversation_zoombox`, `Conversation::exec`, `Dialog::queue`, the
> conversation's renames and L3's bits, the leaf calls under L3's names,
> the infobar's null-record panics, `Progress::save_slots`,
> `MeshFx::bounce_count`), P3-11 (`map_effects`, `bounce`), P3-10, P1-08
> (`START_UNDERWATER`), P1-05 (`KICKBALL_NO_JUMP`, `FORCE_CUTSCENE_WARP`),
> P2-54, P2-56 (`suppress_theme_hold`), P2-57 (`camera_target:
> Option<&Vec3>`), P2-58 (`ScriptDialogHook`), P2-28 (`hide_counter`); the
> crate's declarations follow (`cargo check` clean) and carry the aliases.
> Porter notes: P4-25 (`func_800C0F8C`, `func_800C0FD8`, `func_800C1044`
> have no C: port them from `oracle_build/us`'s assembly); P4-20 (read the
> §3 sources of §0.5 in full before porting, report any change); P1-29
> (confirm in `oracle_build/us` that `func_800D225C`'s load is dead).
> Round 2 (2026-11-18): `func_800CF7F4` is 4c-2's `show_air_meter(show:
> bool)` (APPLY_DECISIONS #13; the stand-in, `ui.md` C3, Q-4b4-14).
> Open: none of this group's.

## 0. The group (read first; the other six plans refer here)

### 0.1 The cut

| Unit (plan) | Module | TU parts | Functions | Lines of C |
|---|---|---|---|---|
| `progress.md` | `subsystems::progress` | `core2/1EA0690.c`, `1EB3750.c`, `1EB45C0.c` | 45 | 451 |
| `ui.md` | `subsystems::ui` | `core2/1E7AB30.c` (12), `1E99980.c` (11), `1EABAC0.c` (20), `1ED3900.c` (19) | 62 | 834 |
| `dialog.md` | `subsystems::dialog` | `core2/1E99980.c` (26), `1EAEB40.c` (8), `overlays/ba/dialog.c` (5) | 39 | 347 |
| `cutscene.md` | `subsystems::cutscene` | `core2/1EA1DA0.c`, `1EB2B30.c`, `1EB45C0.c` (one function) | 22 | 177 |
| `effects.md` | `subsystems::effects` | `core2/1E78BF0.c`, `1E8DCD0.c`, `1EE27C0.c` | 15 | 161 |
| `cheats.md` | `subsystems::cheats` | `core2/1EAD6C0.c` | 15 | 202 |
| `mesh_fx.md` | `world::mesh_fx` | `core2/1EC6180.c`, `1EC7E20.c`, `1EDED00.c` | 44 | 736 |
| **Total** | | | **242** | **2908** |

One unit per module: each module is one state struct, one state trait
and one service trait (4b §3.1), and no module is over a thousand lines
of C. The crate `bt_game_core` holds none of these functions (4b's
assignment puts the seven roots in `bt_game`); this group adds nothing
to it.

### 0.2 Shared types and the stand-ins

Types the units share: `GameFlag` (T7, this plan) in all seven;
`ProgressWorld` (F37) in ui, dialog, cutscene, cheats; `CheatWorld`
(cheats F160) in ui; `CutsceneWorld` (cutscene F120) and `DialogWorld`
(dialog F90) in ui; `MeshKernel` and the `ModelRenderWorld` additions
(stand-ins) in mesh_fx only. What other plans own is declared in
`workers/p4b/g4/src/standins.rs` with the owner named on each item; a
method marked NEW there is an R-up addition this group asks of the
trait's owner (§0.4). The file, as compiled:

```rust
//! Stand-ins: what other plans declare and the seven units of group 4b-4 use.
//! A method marked NEW is added by this group by R-up; the trait it is shown
//! in is its home (the owner's plan declares it). Types are copied from the
//! 4b interface scratch (`workers/p4b/scratch/src/types.rs`), 4b-1, 4c, 4d and
//! 5-0 as named.
#![allow(dead_code)]

pub use bt_audio::sfx::SourceId;
pub use bt_core::math::rng::Rng;
pub use bt_core::math::vec3::Vec3;
pub use bt_core::time::{FrameTime, TimedQueue};
pub use bt_game_core::actors::framework::array::ActorIndex;
pub use bt_game_core::actors::framework::markers::MarkerId;
pub use bt_render::gfx::display_list::DisplayList;
pub use bt_render::particles::manager::EmitterId;

// ------------------------------------------------------------------ ids (4b, 4c, 5-0)

/// 4b T1. A map. [O2]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapId(pub u16);
/// 4b T2. A level. [O2]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LevelId(pub u8);
/// 4a group 3. The slot of a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlayerSlot(pub i32);
/// 4a group 1. A section of a model asset (provisional handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ModelSectionRef(pub u32);
/// 4a group 1. A list of vertices (provisional handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertexBufferRef(pub u32);
/// 4b-1 (`standins.rs`): the vertex groups of a model
/// (`bt_render::model::mesh_groups`, `_glidmake_entrypoint_5`'s result).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshGroupsRef(pub u32);
/// 4a `components.rs` (not yet in the snapshot): an actor's mesh-effect
/// instance, `NonZeroU16` with `from_raw` / `to_raw` (4a §4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshFxId(pub core::num::NonZeroU16);
impl MeshFxId {
    pub fn from_raw(raw: u16) -> Option<Self> { core::num::NonZeroU16::new(raw).map(Self) }
    pub fn to_raw(id: Option<Self>) -> u16 { id.map_or(0, |i| i.0.get()) }
}
/// 4a group 1. A model asset as the cache hands it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetRef(pub u32);
/// 4c T-. An ability (`func_800C6E38`'s argument).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AbilityId(pub i32);
/// 4c. A transformation (the character a player is).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TransformationId(pub i32);
/// 4c. An interrupt of the player's state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InterruptId(pub u32);
/// 5-0 (`shared.rs`). An item of the inventory (`collectibles`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemId(pub i32);
/// 5a-1. A text of the game's text assets (the talk kit's `say`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextId(pub u32);
/// Stage F (D-27 (6)). A message to an actor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Message(pub i32);

// ------------------------------------------------------------------ 4d's records (owners L3, L4, L6)

/// 4d T17 (L3). A zoombox.
#[derive(Clone, Debug, PartialEq)]
pub struct Zoombox {
    pub fields_of_the_owner: (),
}
/// 4d L4 (`ui::pause_menu`, `gc/newpause.c`): the pause menu `_gcnewpause_entrypoint_0` makes.
#[derive(Clone, Debug, PartialEq)]
pub struct PauseMenu {
    pub fields_of_the_owner: (),
}
/// 4d L4 (`ui::infobar`, `sc/infobar.c`): one counter's box on the screen,
/// made by `_scinfobar_entrypoint_0`, freed by `_1`.
#[derive(Clone, Debug, PartialEq)]
pub struct Infobar {
    /// +0x04: the item (`_scinfobar_entrypoint_16`, a field: L4 F10).
    pub item: InfobarItem,
    pub fields_of_the_owner: (),
}
/// L4's record methods (F4, F5, F7, F11; P2-54).
impl Infobar {
    pub fn set_style(&mut self, tables: &InfobarTables, style: InfobarStyle) { todo!() }
    pub fn set_extra(&mut self, extra: i32) { todo!() }
    pub fn set_tint(&mut self, tint: Tint) { todo!() }
    pub fn set_value(&mut self, value: i32) { todo!() }
    pub fn set_max(&mut self, max: i32) { todo!() }
    pub fn swap_item(&mut self, item: InfobarItem) -> bool { todo!() }
    pub fn is_hidden(&self) -> bool { todo!() }
    pub fn is_shown(&self) -> bool { todo!() }
    pub fn is_opening(&self) -> bool { todo!() }
}
/// 4d L4: the infobar's item (`InfobarItem(i16)`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InfobarItem(pub i16);
/// 4d L4: the infobar's style (an enum of nine in L4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InfobarStyle(pub u8);
/// 4d L4: the infobar's tint (an enum in L4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Tint(pub u8);
/// 4d L4: the infobar's ROM tables.
#[derive(Clone, Debug, PartialEq)]
pub struct InfobarTables {
    pub fields_of_the_owner: (),
}
/// 4d L4 `InfobarWorld::infobar_tables` (state, not a call).
pub trait InfobarTablesQuery {
    fn infobar_tables(&self) -> &InfobarTables;
}
/// 4d L4 T3 (`screen_text`): the dialog pictures' record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogPictures {
    pub fields_of_the_owner: (),
}
/// 4d L4 T1 (`progress::save_slots`): the save files' slots.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveSlots {
    pub fields_of_the_owner: (),
}
/// 4d L3 (`dialog::exec` T1, T3, T5, T7, T8, T9, `StartRequest`; `dialog::zoombox`;
/// `dialog::zoombox_data`; `dialog::camera`): the types of the conversation's
/// fields and the leaf calls (P4-07).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LineCode(pub i16);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ConversationPhase(pub u8);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SideFlags(pub u8);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct QueueCursor(pub u8);
/// L3 T9 (its `PartialEq` is manual in L3).
#[derive(Clone, Debug, PartialEq)]
pub struct ConversationScript {
    pub fields_of_the_owner: (),
}
/// L3 T8.
pub struct QueuedDialog<W> {
    pub fields_of_the_owner: core::marker::PhantomData<fn(&mut W)>,
}
/// L3: what ep0 and the queue carry.
pub struct StartRequest<W> {
    pub fields_of_the_owner: core::marker::PhantomData<fn(&mut W)>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Portrait(pub i16);
/// L3 (an enum in L3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZoomboxStatus(pub u8);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShotCode(pub i32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConversationBox {
    Side(usize),
    Extra,
}
/// 4d L6 (`vp/module.c`). A layer's vertex effects.
#[derive(Clone, Debug, PartialEq)]
pub struct VertexEffects {
    pub fields_of_the_owner: (),
}
/// 4d L6: the effect data of each mesh effect kind (the 0xA0 bytes behind an
/// entry's header); each leaf declares its own (R-leaf; L6's names, P4-07).
#[derive(Clone, Debug, PartialEq)]
pub struct LightEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct WaterEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct GlowEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct WaveEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct GlowAlphaEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct FlashAlphaEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct WibbleEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct FlameEffect {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, PartialEq)]
pub struct BounceEffect {
    pub fields_of_the_owner: (),
}
/// 4d L6 `registry` T1: who holds a mesh effect (P3-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshEffectHost(pub i32);
impl MeshEffectHost {
    pub const ACTOR: Self = Self(4);
}
/// 4d L6 `registry`: the map's mesh effects (P3-11).
#[derive(Default)]
pub struct MapMeshEffects {
    pub fields_of_the_owner: (),
}
/// 4d L6 `bounce` T1 (P3-11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshBounce {
    pub fields_of_the_owner: (),
}

// ------------------------------------------------------------------ traits of other owners (only what 4b-4 calls)

/// 4a `EngineWorld` (state of the lower crates), with 4b-1's and this group's additions.
pub trait EngineWorld {
    fn frame_time(&self) -> &FrameTime;
    fn rng_mut(&mut self) -> &mut Rng;
    /// 4b-1 NEW: `func_8001210C` reads the frame counter.
    fn frame_counter(&self) -> &bt_core::time::FrameCounter;
    /// NEW (4b-4): the timed queue of `bt_core::time` (`D_8012AB60`), for the
    /// cutscene's delayed actions (4b §5.4 row 24: "the queue through `EngineWorld`").
    fn timed_calls_mut(&mut self) -> &mut TimedQueue<Self>
    where
        Self: Sized;
}

/// 4a group 3 and 4b F38 `PlayerWorld`, with 4c's methods this group calls.
pub trait PlayerWorld {
    /// `func_800F54E4`.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5898`.
    fn slot_count(&mut self) -> i32;
    /// `func_800F6BE4`.
    fn slot_in_use(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6438`.
    fn is_present(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6774` (4a g3).
    fn can_interact(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009C128`.
    fn player_own_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8008FD48` (4a g3).
    fn main_player_transformation(&mut self) -> TransformationId;
    /// `func_80090128` (4a g3; 4a's `i32` result is tested against 0 only).
    fn main_player_present(&mut self) -> i32;
    /// `func_80090708` (4c).
    fn set_main_player_control_lock(&mut self, lock: i32);
    /// `func_800F4924` (4c).
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_800F78C8` (4c).
    fn send_interrupt_with_word(&mut self, player: PlayerSlot, interrupt: InterruptId, word: i32) -> i32;
    /// `func_800F8DA8` (4b F38).
    fn character_is_parked(&mut self, character: i32) -> bool;
    /// `func_800F8EE4` (4c).
    fn park_member(&mut self, player: PlayerSlot);
    /// `func_800F53D0` with `func_8009AD20`, `func_8009AD2C`, `func_8009E7C8`:
    /// the dialog's close hook of `ba/dialog.c` (NEW, 4b-4; 4c names the parts).
    fn end_player_dialog(&mut self, player: PlayerSlot);
    /// `func_800F8E78`, `func_800F89BC`, `func_800F8A5C`, `func_800F9070`,
    /// `func_800F8AA4` (4c's party methods; NEW as world methods, 4b-4).
    fn unpark_member(&mut self, member: TransformationId);
    fn follower_transformation(&mut self) -> TransformationId;
    fn parked_map(&mut self, member: TransformationId) -> i16;
    fn set_member_controlled(&mut self, member: TransformationId, controlled: u8);
    fn controlled_member(&mut self) -> TransformationId;
    /// `func_800F8B64`, `func_800F99E8` (4c's party bytes; NEW as world methods).
    fn party_swapped_on_entry(&mut self) -> bool;
    fn swap_running(&mut self) -> bool;
    /// `func_8009E958` (4c).
    fn starting_transformation(&mut self) -> TransformationId;
    /// `func_800D4E7C`, `func_800D4EB8`, `func_800D5034`, `func_800D517C`,
    /// `func_800D5210` (4c's health of a transformation; NEW as world methods).
    fn health(&mut self, transformation: TransformationId) -> u8;
    fn max_health(&mut self, transformation: TransformationId) -> u8;
    fn refill_health_on_change(&mut self, from: TransformationId, to: TransformationId);
    fn init_health(&mut self);
    fn health_display_style(&mut self, transformation: TransformationId) -> u8;
    /// `func_800CF7F4`: 4c-2's `VitalsWorld::show_air_meter` (`air.md`
    /// F14; the air meter, not a low-health timer); the owner's name and
    /// form (Q-4b4-14, P4-10, APPLY_DECISIONS #13).
    fn show_air_meter(&mut self, show: bool);
    /// `func_800964DC`, `func_80096544`, `func_800966E0`, `func_80092C00`,
    /// `func_80092C24`, `yaw_get` (4c's player blocks; NEW as world methods).
    fn water_height(&mut self, player: PlayerSlot) -> f32;
    fn water_found(&mut self, player: PlayerSlot) -> bool;
    fn water_flags(&mut self, player: PlayerSlot) -> u32;
    fn model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3;
    fn yaw(&mut self, player: PlayerSlot) -> f32;
    /// `func_8008E938` (4c's collision block: the player's marker).
    fn player_marker(&mut self, player: PlayerSlot) -> Option<MarkerId>;
}

/// 4b `SessionWorld` (`bt_game::session`), with this group's additions.
pub trait SessionWorld {
    /// `func_800A8184`.
    fn game_mode(&mut self) -> i16;
    /// `func_800D3948`.
    fn in_multiplayer(&mut self) -> bool;
    /// `func_800A9C98` (4a g2).
    fn in_special_sequence(&mut self) -> bool;
    /// `func_800A8178`, `func_800A819C` (NEW, 4b-4): the frame's sub-mode and
    /// whether the game runs (P: the session's planner names them).
    fn game_sub_mode(&mut self) -> i16;
    fn game_running(&mut self) -> bool;
    /// `_gcstatusDll_entrypoint_11` (4b).
    fn player_count(&mut self) -> i32;
}

/// 4b-1 `ScreenEffectWorld` (`bt_render::effects`), with this group's addition.
pub trait ScreenEffectWorld {
    /// `func_800C9510`.
    fn transition_covers_screen(&mut self) -> bool;
    /// `func_800C95D4` (NEW, 4b-4): whether the screen transition has ended.
    fn transition_finished(&mut self) -> bool;
}

/// 4b `CameraWorld` (4b-3's), the methods the cutscene's delayed actions name.
pub trait CameraWorld {
    /// `func_800A51C0`.
    fn reset_main_camera(&mut self);
    /// `func_800A54F8` (4b: `fix_main_camera(place)`).
    fn fix_main_camera(&mut self, place: i32);
    /// `func_800A5524` (4b-3 `views.md` F32; P4-06, Q-4b4-13).
    fn release_main_camera(&mut self);
}

/// 4a `FrameworkWorld` / stage F: the framework's calls this group makes.
pub trait FrameworkWorld {
    /// `func_801069A4` (NEW): whether a marker is still in use.
    fn marker_alive(&mut self, marker: MarkerId) -> bool;
    /// `func_8010114C`: sends a message with an argument (stage F's sender).
    fn send_message(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;
    /// `func_80101238` (NEW): the "ability learned" announcement to the actors.
    fn broadcast_message(&mut self, message: Message, argument: i32);
    /// `func_80103DFC` (4a g1 `model_centre`).
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_80103AA0`, `func_80103CDC`, `func_80103D00`, `func_8010381C` (4a g1).
    fn cached_model_of(&mut self, marker: MarkerId) -> Option<AssetRef>;
    fn vertices_for(&mut self, actor: ActorIndex, model: Option<AssetRef>) -> Option<VertexBufferRef>;
    fn other_vertices_for(&mut self, actor: ActorIndex, model: Option<AssetRef>) -> Option<VertexBufferRef>;
    fn release_resources(&mut self, actor: ActorIndex);
    /// `func_8010A610` (4a g3 `is_collidable`), `func_8010A430` (5b-1 `drops_reward`).
    fn is_collidable(&mut self, actor: ActorIndex) -> bool;
    fn drops_reward(&mut self, actor: ActorIndex) -> bool;
}

/// 4b-1 `ModelWorld` (`bt_assets::cache`), the calls this group makes.
pub trait ModelWorld {
    /// `func_800D58CC`, `func_800D6E54` (4b-1).
    fn release_deferred_assets(&mut self);
    fn collect_unused_assets(&mut self, pass: i32);
    /// `func_800D62E4` (NEW, 4b-4): touches an asset of the cache by id.
    fn touch_asset(&mut self, asset: i32);
}

/// 4b-1 `ModelRenderWorld` (`bt_render::model::mesh_groups`), with this group's additions.
pub trait ModelRenderWorld {
    /// `_glid_entrypoint_5`, `_6` (4b-1).
    fn set_mesh_group_vertices(&mut self, groups: MeshGroupsRef, vertices: Option<VertexBufferRef>);
    fn set_mesh_group_other_vertices(&mut self, groups: MeshGroupsRef, vertices: Option<VertexBufferRef>);
    /// `_glidmake_entrypoint_5`, `_4`, `_1`, `_2` (NEW, 4b-4).
    fn new_mesh_groups(&mut self, model_asset: u16) -> Option<MeshGroupsRef>;
    fn free_mesh_groups(&mut self, groups: MeshGroupsRef);
    fn mesh_group_ids(&mut self, groups: MeshGroupsRef) -> Vec<i16>;
    fn mesh_group_bounds(&mut self, groups: MeshGroupsRef, mesh: i16) -> MeshBounds;
    /// `_glid_entrypoint_0` with one of `bt_render::model::mesh_kernels` (NEW, 4b-4):
    /// runs the kernel over every run of the mesh group's vertices.
    fn run_mesh_kernel(&mut self, groups: MeshGroupsRef, mesh: i16, kernel: MeshKernel);
}

/// NEW (4b-4). A kernel of `bt_render::model::mesh_kernels` with the state it reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MeshKernel {
    /// `func_800EC9F0`.
    FadeColors(bt_render::model::mesh_kernels::ColorBlend),
    /// `func_800ED144`, `func_800ED424`, `func_800ED79C`.
    LerpColors(bt_render::model::mesh_kernels::ColorBlend),
    ScaleColors(bt_render::model::mesh_kernels::ColorBlend),
    LerpAlpha(bt_render::model::mesh_kernels::ColorBlend),
    /// `func_800ECD60`, `func_800ECEEC`.
    Translate(bt_render::model::mesh_kernels::Translation, bt_render::model::mesh_kernels::Easing),
    /// `func_800ED064`, `func_800ED0D4`.
    Offset(bt_render::model::mesh_kernels::Offset, bt_render::model::mesh_kernels::Axis),
    /// `func_800ED7F8`.
    Rotate(bt_render::model::mesh_kernels::Rotation),
}

/// The bounds `_glidmake_entrypoint_2` writes (two corners of whole units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshBounds {
    pub low: [i16; 3],
    pub high: [i16; 3],
}

/// 4a g1 `SoundWorld` (`bt_audio::sfx`), with this group's additions (NEW).
pub trait SoundWorld {
    /// `func_800C2FDC`, `func_800C3058`, `func_800C31DC`, `func_800C3BDC` (4a g1).
    fn finish_source(&mut self, source: SourceId);
    fn set_source_volume(&mut self, source: SourceId, volume: u32);
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    fn play_source(&mut self, source: Option<SourceId>);
    /// `func_800C2E04`, `func_800C301C`, `func_800C330C`, `func_800C3920`, `func_800C395C` (NEW).
    fn allocate_source(&mut self) -> SourceId;
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    fn set_source_release_policy(&mut self, source: SourceId, policy: i32);
    fn source_volume(&mut self, source: SourceId) -> i16;
    fn source_pitch(&mut self, source: SourceId) -> f32;
    /// `func_800C3FF0`, `func_800C4244` (NEW).
    fn play_sound_with_value(&mut self, sound: i32, value: f32);
    fn play_positional_sound(&mut self, sound: i32, pitch: f32, volume: i32, position: &Vec3, near: f32, far: f32);
}

/// 4a g3 `MusicWorld` (`bt_audio::music`), with this group's additions (NEW).
pub trait MusicWorld {
    /// `func_800FC63C`, `func_800FC6B0`, `func_800FCAE0`, `func_800FECB8` (NEW).
    fn start_track_at(&mut self, track: i32, volume: i32);
    fn start_track_if_free(&mut self, track: i32);
    fn fade_track(&mut self, track: i32, target: i32, rate: i32);
    fn remove_duck(&mut self, request: u32);
}

/// 4a g1 `ParticleWorld` (`bt_render::particles`), with this group's additions (NEW).
pub trait ParticleWorld {
    /// `func_800BA3FC` (4a g1).
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BABB8` (4a g1; the script as the record names it).
    fn run_particle_script(&mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef);
    /// `func_800B53A4` (`EmitterManager::add`), `func_800B56D0`
    /// (`SharedEmitterCache::emitter`), `func_800BBCB8` (`create_from_script`),
    /// `func_800BA22C` (`Emitter::spawn`) (NEW).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    fn shared_emitter(&mut self, slot: u8) -> EmitterId;
    fn create_from_script(&mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef) -> EmitterId;
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// The emitter's setters (NEW): one variant per `Emitter` setter; the
    /// owner of `ParticleWorld` may split it into one method each (R-up).
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting);
}

/// 4a g1: a particle script of the build (initialised data, by symbol).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParticleScriptRef(pub u32);

/// One setter call of `bt_render::particles::emitter::Emitter` (NEW, 4b-4),
/// named after the setter it forwards to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EmitterSetting {
    /// `func_800BA594` `set_fade`.
    Fade(f32, f32),
    /// `func_800BA75C` `set_origin`.
    Origin(Vec3),
    /// `func_800BA930` `set_velocity_box`.
    VelocityBox([i16; 3], [i16; 3]),
    /// `func_800BA994` `set_velocity_cone`.
    VelocityCone(bt_render::particles::emitter::VelocityCone),
    /// `func_800BAB80` `set_color`.
    Color(bt_core::math::color::Rgba8),
    /// `func_800BA5A8` `set_flags`.
    Flags(u32),
    /// `func_800BA8F8` `set_lifetime_range`.
    LifetimeRange(f32, f32),
    /// `func_800BA7C4`, `func_800BA7FC` `set_start_size_range`, `set_end_size_range`.
    StartSizeRange(f32, f32),
    EndSizeRange(f32, f32),
    /// `func_800BA5BC` `set_frame_rate_range`, `func_800BA5B0` `set_initial_frame_range`.
    FrameRateRange(f32, f32),
    InitialFrameRange(i32, i32),
}

/// 4b-2 `TimerWorld`, the method the health display calls.
pub trait TimerWorld {
    /// `func_800CE864` (4b: `hold_timer`).
    fn hold_timer(&mut self, timer: i32);
}

/// 4b `ManagerWorld` (4b-1), the calls this group makes.
pub trait ManagerWorld {
    /// `func_800EA05C`.
    fn current_map(&mut self) -> MapId;
    /// `func_800EA34C`.
    fn set_draw_enabled(&mut self, enabled: i32);
    /// `func_800FFD10`.
    fn release_stale_resources(&mut self, ten_at_most: bool);
    /// `_gcsectionDll_entrypoint_2`, `_3` (4d L7 `world::manager::map_load`;
    /// NEW, 4b-4): the record of a map and a flag of it.
    fn map_record_flag(&mut self, map: Option<MapId>, mask: u32) -> bool;
}

/// 5-0 `CollectiblesWorld` (`bt_game::collectibles`), the calls of the cheats (NEW).
pub trait CollectiblesWorld {
    /// `func_800D192C`, `func_800D1960`, `func_800D1ACC`.
    fn set_infinite(&mut self, item: ItemId, on: i32);
    fn set_capacity(&mut self, item: ItemId, capacity: i32, on: i32);
    fn base_capacity(&mut self, item: ItemId) -> i32;
}

/// 4a's talk kit (`actors::framework::kit::talk`), the call of the cutscene (5a-1's `say`).
pub trait TalkWorld {
    /// `_subaddiedialog_entrypoint_11`.
    fn say(&mut self, marker: Option<MarkerId>, text: TextId, options: u32, position: Option<&Vec3>, voice: i32) -> bool;
}

/// `actors::framework::kit::custom_hits` (4a), the call of the effects (NEW).
pub trait CustomHitsWorld {
    /// `_subaddiecustomhits_entrypoint_4`: the actor's own hit point, if it has one.
    fn custom_hit_point(&mut self, actor: ActorIndex) -> Option<Vec3>;
}

/// `bt_rom::verify` results the world holds (D-11, D-21): the two fills of
/// flag block 1 and 2 (NEW, 4b-4; Q-4b4-4).
pub trait VerifyWorld {
    /// `_gldbDll_entrypoint_2`.
    fn apply_tamper_flag_writes(&mut self);
    /// `_gldbDll_entrypoint_1`.
    fn apply_tamper_marker_flags(&mut self);
}

/// 4d L4 `progress::save_data`: the save image's section reader (NEW, 4b-4).
pub trait SaveDataWorld {
    /// `_glgamedata_entrypoint_3`: the offset and length of a section of a save image.
    fn save_section(&mut self, save: &[u8], section: i32) -> Option<(usize, usize)>;
}
```

### 0.3 Questions of the group (ids Q-4b4-n)

Each: what it blocks, the options, the recommendation, what the plans
assume meanwhile.

- **Q-4b4-1 (against the group brief and 4b §2). The count is 242, not
  239.** `core2/1E99980.c`'s part of `subsystems::ui` has eleven functions
  in the mapping, not eight (the pause glue's three frame-image helpers).
  Blocks nothing. Assumed: 242.
  **Answered (2026-11-18, P4-19):** 242 (239 with C, 3 without); every mapped function gets its `#[doc(alias)]` in full (`APPLY_A.md` §5.1 placed them in the crate).
- **Q-4b4-2 (against 4b-1 `manager.md` and 4d F4). `IntroSync`.** 4b-1
  declares `start_intro_sync(map: MapId)` and `wait_for_intro_sync()`;
  4d declares the same leaf functions (`_glintrosyncDll_entrypoint_0`,
  `_1`) as `start_intro_sync(sequence: i32)` and `wait_for_intro_step()`.
  They are `CutsceneWorld`'s (this group's trait). Options: (a) 4d's
  signatures, 4b-1's porter follows; (b) 4b-1's. Recommended (a): the
  leaf's planner fixes the leaf's signature (4d §5.5). Assumed: (a);
  `CutsceneWorld` here does not repeat them.
  **Answered (2026-11-18, P2-102):** `start_intro_sync(map: MapId)`, the owner L2's signature (the argument is the target map); 4b-1 and 4b-4 follow; `CutsceneWorld` here does not repeat it.
- **Q-4b4-3. Names that rest on little evidence** (no option; for the
  author's notice): `GameFlag::ABILITY_USED_FIRST` (the header names
  0xEE as a learned ability; the code uses it as the base of the "used"
  flags), `HEALTH_DISPLAY_SUPPRESSED` (`FLAG2_6B6_UNK`, named after its
  one reader); `HudItem::HEALTH`, `HEALTH_SECOND`,
  `TRANSFORMATION_COUNTER` (ui); `Cheat::FEATHERS`, `EGGS`, `HONEYKING`,
  `NESTKING` (from the order of the header's "cheat active" flags and
  what `func_800D3FD4` and `func_800D3F58` do with the rows); the egg and
  feather items of `func_800D3FD4`; `DebrisBurst::without_flag_10`
  (effects); the mesh effect kinds' names (from the overlays' file
  names); `MapMeshWave` (mesh_fx).
  **Answered (2026-11-18, P2-48):** accepted as (P), noted; each name follows its only reader's use.
- **Q-4b4-4 (D-21). The anti-tamper fills and `func_800DA130`.**
  `func_800DA0D8` and `func_800DA104` call `_gldbDll_entrypoint_2` and
  `_1` after zeroing a flag block; these overlay functions write the
  flags that `bt_rom::verify` models as `tamper_flag_writes` and
  `tamper_marker_flag` (ported). `func_800DA130` (no caller) runs them
  again every 1024 frames. Options: (a) keep the two calls, through
  `VerifyWorld` (their result is computed state, D-11), and drop
  `func_800DA130` as anti-tamper without a caller (D-21); (b) port
  `func_800DA130` too, with the doc line "No caller in the game"; (c)
  drop the two calls as anti-tamper. Recommended (a). Assumed: (a);
  `func_800DA130` counted as dropped.
  **Answered (2026-11-18, P2-49):** (a): the two calls through `VerifyWorld` (computed state, D-11); `func_800DA130` dropped (D-21).
- **Q-4b4-5 (against 4b-1's stand-ins and 4d F9). The mesh groups: a
  handle or the record.** `bt_render::model::mesh_groups::MeshGroups` is a
  ported value type; 4b-1 names the instance by a handle
  (`MeshGroupsRef`), 4d's `MeshFxWorld` passes the registry's owner as
  `i32`. By R-object the holder owns `Box<MeshGroups>`. The actors' mesh
  effects copy the instance's handle into every entry and pass it to the
  hooks, and the map registry (4d L6) passes its own; the hooks run a
  kernel over a mesh of whichever holder. Options: (a) a handle type
  `MeshGroupsRef` that the world resolves (an actor's instance or a map
  layer), as 4b-1; (b) `Box<MeshGroups>` in each holder and the hooks
  take the holder's id. Recommended (a) for this round (one form across
  4b-1, 4b-4 and 4d), with the handle's definition by the owner of
  `ModelRenderWorld`. Assumed: (a).
  **Answered (2026-11-18, P2-103):** Q-4b1-7's types: `MeshGroupsRef`, the vertex set `Option<VertexBufferRef>` (as declared here), 4d F9 amended.
- **Q-4b4-6 (O5). `level_seconds`' domain.** `func_800DADEC` indexes the
  play times by the raw level minus 14 with no check; its one caller
  (the pause menu, 4d L3) passes levels of the menu's list. Options: (a)
  `LevelId` and a panic outside the fourteen; (b) `i32` as the original.
  Recommended (a). Assumed: (a).
  **Answered (2026-11-18, P2-50):** (a): `LevelId` with a panic outside the fourteen (unique message and a DEVIATIONS row, `PlayTime::level_seconds`); the case check closes the domain: the pause menu's own table maps every page it can reach to a level inside the array; not data-driven.
- **Q-4b4-7 (O5). `HudItem`'s domain** (ui T30): the counters' item
  numbers arrive from many callers (0 to 90 and the 0xC0-range aliases);
  the plan narrows to a newtype over `u32` with the counted range checked
  by a panic. Options: (a) so; (b) a closed enum of the 91 items.
  Recommended (a) (the numbers pass through from scripts and tables).
  Assumed: (a).
  **Answered (2026-11-18, P2-51):** (a): a newtype over `u32` with a range panic.
- **Q-4b4-8 (against 4b F32). `counter_shown` hides the counter.**
  `func_800D284C`, which 4b names `counter_shown`, slides the counter
  out (it calls the slot's hide). Options: (a) rename to
  `hide_counter`; (b) keep 4b's name with a doc line. Recommended (a).
  Assumed: (b) until the author decides (the interface's name is fixed).
  **Answered (2026-11-18, P2-28):** (a): `hide_counter` (4b F32 and `UiWorld`, the interface and this crate renamed).
- **Q-4b4-9. A dead read through an uninitialised local in
  `func_800D225C`.** The function loads through a pointer local that no
  path sets, and never uses the value. Options: (a) not ported (the load
  has no effect unless it faults, and a fault is not the game's
  behaviour); (b) a panic with a DEVIATIONS row. Recommended (a), with a
  note in the porter's report. Assumed: (a).
  **Answered (2026-11-18, P1-29):** (a): not ported, with a note in the porter's report; the porter checks in `oracle_build/us` that the load is really dead.
- **Q-4b4-10. The dialog block's two views disagree** (dialog T20): the
  byte at +0x15E is read as two flags (`page_changed`, `going_back`) in
  one view and as bits 13 and 12 of the word at +0x15C (busy, opening)
  in the other; +0x166 is "step" and "page". The plan keeps one byte of
  flags with named bits (O3) and both readings in the doc. Options: (a)
  so; (b) two named views of the same bytes. Recommended (a). Assumed: (a).
  **Answered (2026-11-18, P2-52):** (a): one byte of flags with named bits and both readings in the doc; L3's bits applied (P4-07: Q-4dL3-6: `OPEN_NEXT`, `ADVANCING`, `SUBSTITUTIONS`).
- **Q-4b4-11 (O5). `DebrisKind`'s domain.** `func_800B4470`'s last
  argument indexes a three-slot cache and a three-entry sprite table
  without a check; callers pass literals 0 to 2. Options: (a) a newtype
  with a panic at 3 and above; (b) a closed enum of three. Recommended
  (a) (callers in wave 5 not yet read). Assumed: (a).
  **Answered (2026-11-18, P2-53):** (a): a newtype that panics at 3 and above (unique message, DEVIATIONS row); the case check confirmed the wave-5 callers: all 12 calls pass literals 0 to 2.
- **Q-4b4-12 (against 4d §5.3's example and R-leaf). The pause menu's
  field and the infobar's methods.** 4d §5.3 writes `Hud::pause` in an
  example; this plan has `Hud::pause_menu: Option<Box<PauseMenu>>` (the
  original allocates and frees it: R-object) and calls the infobar's
  library (`gc/infobar`, 4d L4) through `UiWorld` methods that take the
  record. Options: (a) as planned, and 4d's leaf planner makes the
  infobar's functions methods of `Infobar` where they touch only the
  record; (b) `Hud::pause`. Recommended (a). Assumed: (a).
  **Answered (2026-11-18, P2-54):** (a): `Hud::pause_menu: Option<Box<PauseMenu>>` with L4's `new_pause_menu`, `free_pause_menu`, `run_pause_menu() -> bool`, `draw_pause_menu`; the infobar's record entry points as L4's `Infobar` methods; `Hud::dialog_pictures: DialogPictures`.
- **Q-4b4-13 (demand on 4b-3). `CameraWorld::release_main_camera`**
  (`func_800A5524`), queued by the cutscene's delayed actions; 4b-3 owns
  the camera. Assumed: declared NEW in the stand-in.
  **Answered (2026-11-18, P4-06):** 4b-3 declares `CameraWorld::release_main_camera` (`views.md` F32); the stand-in uses its name.
- **Q-4b4-14. The owner of `func_800CF7F4`** (the low-health timer,
  called by the health display): the mapping puts it in 4c's player
  vitals. Assumed: `PlayerWorld::set_low_health_timer` NEW.
  **Answered (2026-11-18, P4-10):** 4c-2 applies `PlayerWorld::set_low_health_timer`; nothing changes here.
  **Answered (2026-11-18, APPLY_DECISIONS #13):** one name, the owner's: 4c-2 ports `func_800CF7F4` as `VitalsWorld::show_air_meter(show: bool)` (`4c/g2/air.md` F14, the air meter); the stand-in and `ui.md` C3 call it so (`show_air_meter(false)` for the original's 0).
- **Q-4b4-15 (mesh_fx). The kinds' hooks.** `D_80124440`'s eleven rows
  (init, update, release; the defrag dropped) become `MeshEffectData`'s
  `match`; the leaves' rows are called through three `MeshFxWorld`
  methods that take a `LeafKind` and the effect's slot (O14). The init
  gets a constant fifth argument (4) that this plan leaves out. Options:
  (a) so, and 4d L6 tells if a leaf's init reads a fifth argument; (b)
  one method per leaf and hook (30 methods). Recommended (a). Assumed: (a).
  **Settled (2026-11-18, P3-10):** (a); the init hook takes `MeshEffectHost` and the root passes `MeshEffectHost::ACTOR` (L6 reads the host in wibble and bounce).
- **Q-4b4-16 (mesh_fx). Callbacks nobody stores.** The controller's two
  callbacks are set only by `func_800EE0F0`, `func_800EE0F8`, which have
  no caller (grepped in the whole decomp): R-hook gives an enum with no
  variant (`ControllerCallback`), so both fields are always `None`.
  Options: (a) the empty enum; (b) `Option<fn(&mut ControllerEffect)>`.
  Recommended (a) (the closed set is empty; a later caller adds a
  variant). Assumed: (a).
  **Answered (2026-11-18, P2-55):** (a), the empty `ControllerCallback` enum.
- **Q-4b4-17 (with 4d L6). The map registry's data of two kinds.** The
  registry (`id/world.c`, 4d) calls this module's controller hooks
  (`func_800EDB20`, `func_800EE108`, `func_800EDAF4`) and a second kind's
  (`func_800EC898`, `func_800EC9E0`, `func_800EC890`) on data blocks it
  holds. The plan declares both data types here (`ControllerEffect`,
  `MapMeshWave`) and the hooks take them by `&mut`; 4d's registry holds
  them. `MapMeshWave`'s +0x18 is read but not written here (P).
  Assumed: so; 4d L6 confirms the layout from `id/world.c`.
  **Settled (2026-11-18, P3-11):** L6 confirms the layout; `MeshFx` gets `map_effects: MapMeshEffects` and `bounce: MeshBounce` (applied, `mesh_fx.md` T50).
- **Q-4b4-18 (L1, demand on stage F / 4a group 1). Marker bytes read by
  name.** `subsystems::dialog` reads the owner marker's player (bits of
  +0x1A); `subsystems::effects` reads an attacker's kind;
  `subsystems::cutscene` reads a marker's id (+0x12); `world::mesh_fx`
  reads the model asset (+0x14). The plans reach them through small
  query traits (state, not a call). Assumed: stage F names the fields.
  **Answered (2026-11-18, P4-02):** stage F's tail names the marker bytes; the query traits keep their (P) names meanwhile (`APPLY_A.md` §5.2).
- **Q-4b4-19 (ui). The pause glue's frame copies.**
  `func_800C0F8C`, `func_800C0FD8` copy the frame image through
  `bt_render::gfx::frame_copy` with the two frame buffers of
  `bt_platform`; the plan reaches them through `FrameImageWorld` (NEW).
  Assumed: so (the owner is 4a's renderer group).
  **Answered (2026-11-18, P4-03):** listed in the lower-crate follow-up (`bt_render::gfx::frame_copy` with `bt_platform`'s two frame buffers); the porter takes the crates' names when they port (`APPLY_A.md` §5.2).
- **Q-4b4-20 (against 4d F8). Results of two effects.**
  `_fxairbub_entrypoint_1` and `_fxsplash_entrypoint_2` return the
  emitter they made; `func_8009FBB0` returns it to its callers (who read
  it) and `func_8009FD24` configures it. 4d declares both without a
  result. Recommended: `-> EmitterId` for both. Assumed: so
  (`effects::LeafEffects`).
  **Settled (2026-11-18, P3-12):** L5 accepts `-> EmitterId` for both; 4d F8's signature change is Part 4's (4d interface).

### 0.4 Demands on other groups of this round

- **4b-3 (camera):** `CameraWorld::release_main_camera` (Q-4b4-13; 4b-3's F32, P4-06);
  `fix_main_camera(place)` as the cutscene queues it.
- **4b-2 (motion):** none beyond 4b's fixed `TimerWorld::hold_timer`.
- **4b-1:** `ModelRenderWorld` NEW: `new_mesh_groups`, `free_mesh_groups`,
  `mesh_group_ids`, `mesh_group_bounds`, `run_mesh_kernel`;
  `ModelWorld::touch_asset`; `ManagerWorld::map_record_flag`;
  `IntroSync` (Q-4b4-2).
- **4d:** Q-4b4-12, Q-4b4-15, Q-4b4-17, Q-4b4-20; the leaf methods named
  NEW in each plan's service trait.
- **`bt_platform`, `bt_input`, `bt_render` (through 4b-1's world):**
  `FrameImageWorld` (Q-4b4-19) and `InputWorld::start_hold_frames_when_ready`
  (ui's pause glue); `ModelWorld::release_deferred_assets`,
  `release_stale_resources`, `set_draw_enabled` as named in the stand-ins.
- **4a / stage F / 4c:** the NEW methods of `PlayerWorld`, `SoundWorld`,
  `MusicWorld`, `ParticleWorld`, `FrameworkWorld`, `SessionWorld`,
  `ScreenEffectWorld` in the stand-ins; Q-4b4-14, Q-4b4-18.

### 0.5 Read for these plans

In full: the planner brief and the two group briefs; stage F's record;
the 4b interface plan; the C of all 242 functions and the TU heads'
declarations. In part: the 4d interface plan (§4 R-leaf and R-object,
§5.2 traits F1 to F9, §5.5 the leaf table), the 4a interface plan (the
actor's and marker's tables, the component ids), 4b-1's `manager.md`
and `triggers.md` (form and stand-ins), PORTING_GUIDE §3 and §6 to §8,
ARCHITECTURE §4.10, §4.16, §4.17, §4.19, §4.20, §5 and the decision
log, VERIFICATION §3 and the start of §4 (not in full), REVIEW_CRITERIA
§4 and §5. The ported crates where a callee is ported (`bt_core::time`,
`collections`, `bt_render::model::mesh_kernels`, `mesh_groups`,
`particles::emitter`, `script`, `shared_emitters`).

## 1. Summary

The game's progress: the game flags (a word, three heap blocks, the
settings' global bytes and an extra block, each a range of flag
numbers), the abilities as two flag ranges (learned, used) with the
first-use jingle, and the play time per level (a float per level,
counted each frame in the hub-free levels, saved as halfwords).

The shape: one state struct `Progress` with `GameFlags` and `PlayTime`
as plain structs whose methods are the flag and time functions (they
touch only their state); a few free functions where a call goes out
(the jingle, the announcement, the anti-tamper fills, the save image's
section lookup, the frame's time).

## 2. Contract (ids C1…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800DA298` (215), `DA3B8` (16), `DA524` (16), `DA544` (32), `DA9E4` (38) | r/w the range's store | `DA3B8` in the global range: `DA544(GLOBAL_FLAGS_CHANGED)` before the store when the stored bit differs from `value` as an integer | a flag of a missing block: panic (DEVIATIONS) | `value` raw (any non-zero sets; the change test compares the raw value with 0/1) | none | each range's two ends and one outside (0x1F/0x20, 0x28/0x29, 0x5A4/0x5A5, 0x640/0x641, 0x6EC/0x6ED, 0x9C4/0x9C5, 0xAC3/0xAC4, 0xBB8/0xBB9, 0xC15/0xC16, 0xD48/0xD49, 0xD74/0xD75); `value` 0, 1, 2, -1 | the blocks as heap objects of their lengths | – |
| C2 | `DA564` (18), `DA7A8` (7), `DA944` (1), `DA980` (6) | as C1 | `DA7A8` word range: `DA3B8` per bit with the masked raw bit; global range: the change test on the whole field, then `DA544` first; `DA944`: `DA564`, `DA7A8`; `DA980`: `DA298` per flag | as C1 | `set` raw | the word range's shifts take the amount modulo 32 (MIPS) | `bits` 0, 1, 31, 32, 33; a field crossing a range's end | – | – |
| C3 | `D9FFC`, `DA048`, `DA054`, `DA0B4`, `DA0D8`, `DA104`, `DA188`, `DA238`, `DA268`, `DAA1C`, `DAA28` (one each) | w the stores; r the ROM list | `DA0D8`, `DA104`: the zeroing, then `_gldbDll_entrypoint_2`, `_1` (Q-4b4-4) | none | – | none | block 0 to 2; a block present and missing | the heap allocation as `Vec` (R-3.6) | the heap's addresses |
| C4 | `DABF0`, `DAC08`, `DAC10`, `DAC50`, `DAC78` (one each) | r/w block 0, the global bytes; r a save image | `DAC78`: `_glgamedata_entrypoint_3(save, 6)` | a missing block 0: panic | `DAC78`: -1 for "no section" (O4) | none | lengths below, at, above block 0's; flags below 0x29 in `DAC78` (bit indices 0 and below) | `DABF0`'s two out-parameters as the returned slice (O6) | – |
| C5 | `C6DA0` (11), `C6E18` (2), `C6E38` (32), `C6E58`, `C6E60`, `C7010`, `C7074` (2), `C70B0` (2), `C70D0` | r/w the flags 0xED+, 0xEE+ | `C6DA0`: `C6E18`; unless used: `start_track_if_free(0xE)` (not for ability 0x42), `C70D0(a, 1)`. `C7074`: `C70B0`, then `func_80101238(0x1A, a)` when set | none | the ability as an integer (flag sums) | the flag sums cut to 16 bits | abilities 0 to 0x50; 0x42 | – | `C6DA0`'s dead debug call |
| C6 | `DACD0`, `DAD10`, `DADEC`, `DAFC4`, `DAFCC`, `DB67C` (one or two each) | r/w `play_time` | – | `DAD10`: the float-to-`int` of each step's sum; `DADEC`: float to `u16` through the unsigned conversion; `DAFCC`: two conversions per level (each byte) | – | `DAFCC`: the low 16 bits | `DADEC`: levels 0xE to 0x1B and one outside each end (panic "play time of a level outside the fourteen", DEVIATIONS row; the case check closes the domain, P2-50); times 0, 0.999, 65535 | the save bytes as a 0x1C-byte object | – |
| C7 | `DAE9C` (1: the world's frame) | r/w `play_time` | `func_800A8184`, `func_80090128`, then the frame time `func_800D9004` two or three times (the `MIN` macro evaluates it again when the sum is under the cap) | none | – | none | game mode 4 and not; player present and not; levels 0xE, 0xF, 0x11, 0x1B, 0x1C; sums under 1.0, at 65535 | the frame time as a stub (same value each call) | – |
| C8 | `DB7C0` (1: the game select), `DB83C` (1) | r a save image | `_glgamedata_entrypoint_3(save, 3)` | an index outside `save`: panic | -1 for "no section" (O4) | the halfwords' sum in 32 bits | `DB83C`: levels 0xD (reads before the section), 0xE, the count + 0xE (one past, G), above | the image as an object with a section table | – |

Exceptions to O6: `func_800DABF0` returns the slice its out-parameters
describe (nothing stops between the two stores). Exceptions to O7:
none. Stopping inputs (O9): C6's conversions take a time above `i32`'s
range (by a state word); C1 to C4's missing block takes the block's
pointer NULL (the original reads through it: DEVIATIONS row, panic
"progress: flag of a missing block").

Bugs of the original reproduced (G): `func_800DB83C` reads one
halfword past the time section for `level - 0xE == count` and before it
for levels under 0xE.

Dropped: `func_800DA1E0` (the defrag, D-20), `func_800DA130`
(anti-tamper without a caller, D-21, Q-4b4-4).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_8011B990` (word) | game state | `GameFlags::word` (T2) |
| `D_8012C770[3]` (heap pointers) | game state | `GameFlags::blocks: [Option<Vec<u8>>; 3]` (O4: one NULL test) |
| `D_8012C780[12]`, `D_8012C78C[6]` | game state | `GameFlags::global`, `extra` |
| `D_8012C7A0[14]` (`f32`; `D_8012C768` is the same array seen 14 entries earlier) | game state | `PlayTime::seconds` (T3) |
| `D_8011B994` (one flag) | initialised data | `ProgressTables::reset_flags` (T4, ROM) |
| `D_8012C770_n_LENGTH` | code (macros) | `GameFlags::BLOCK_LENGTHS` |

## 4. and 5. Types and functions (ids T…, F…)

The compiled declarations (`workers/p4b/g4/src/progress.rs`):

```rust
//! Unit 1: `bt_game::subsystems::progress` (plan `progress.md`; from
//! `core2/1EA0690.c`, `core2/1EB3750.c`, `core2/1EB45C0.c`).
//! Declarations only; every body is `todo!()`.
#![allow(dead_code, unused_variables)]

use crate::standins::*;

// =============================================================== T: types

/// T7 [fixed 4b T7, Q-4b-6]. A flag of the game's progress (`include/gameflags.h`,
/// `flag_e`). [O2, O5 narrowed by Q-4b-6] The constants this group names are
/// here (4b: one `impl` block in `subsystems::progress`, named after the header).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GameFlag(pub u16);

impl GameFlag {
    /// N1 [fixed]. `FLAG_0ED_ABILITY_BK_BEAK_BARGE`: the first "ability learned"
    /// flag; ability `a` is learned in flag `0xED + a` (`func_800C6E38`).
    pub const ABILITY_LEARNED_FIRST: Self = Self(0x0ED);
    /// N2 [preferred]. The first "ability used" flag; ability `a` is used in
    /// flag `0xEE + a` (`func_800C6E18`; the header names 0xEE as a learned
    /// ability, the code uses it as the base of the used ones: Q-4b4-3).
    pub const ABILITY_USED_FIRST: Self = Self(0x0EE);
    /// N3 [fixed]. `FLAG2_641_CUTSCENE_STORAGE_ACTIVE` (`func_800DB9B0`).
    pub const CUTSCENE_STORAGE_ACTIVE: Self = Self(0x641);
    /// N4 [preferred]. `FLAG2_6B6_UNK`: while set the health display does not
    /// show itself (`func_800A1294`, its only reader in the core; Q-4b4-3).
    pub const HEALTH_DISPLAY_SUPPRESSED: Self = Self(0x6B6);
    /// N5 [fixed]. `FLAG5_D54_IF_GLOBALFLAGS_CHANGED`: set by a store that
    /// changes a global flag (`func_800DA3B8`, `func_800DA7A8`).
    pub const GLOBAL_FLAGS_CHANGED: Self = Self(0xD54);
    /// N6 [P, P4-07: Q-4b2-12]. While set, the movers stop (4b-2's
    /// `collision_resolve` T8, `MOVER_OFF_FLAG`).
    pub const MOVER_OFF: Self = Self(0x664);
    /// N7 [P, P1-08: Q-4b3-5, Q-4c4-6, Q-4dL7-49]. `FLAG2_6B5_UNK`: a map
    /// starts with the "in water" handling (4b-3's camera creation, 4c-4's
    /// airborne probe, L7); named once here by the common meaning.
    pub const START_UNDERWATER: Self = Self(0x6B5);
    /// N8 [P, P1-05: Q-4dT3-4]. Set and cleared by the kickball's ball
    /// controller; the stony's jump tests it (T3's name).
    pub const KICKBALL_NO_JUMP: Self = Self(0x65A);
    /// N9 [P, P1-05: Q-4dL2-5]. The director's warp into a cutscene (L2's name).
    pub const FORCE_CUTSCENE_WARP: Self = Self(0xA52);

    /// The flag `offset` places after `self` (the original adds an `int`; the
    /// sum keeps the low 16 bits, as the `u16` field of the type) [O5 Q-4b-6].
    pub const fn offset(self, offset: i32) -> Self {
        Self((self.0 as i32 + offset) as u16)
    }
}

/// T1 [fixed 4b S11; fields T2, T3 preferred]. The state of `subsystems::progress`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// `D_8011B990`, `D_8012C770`, `D_8012C780`, `D_8012C78C` [fixed 4b].
    pub flags: GameFlags,
    /// `D_8012C7A0`: the play time per level.
    pub play_time: PlayTime,
    /// `D_8011B994`: the flags cleared on every map change (ROM content).
    pub tables: ProgressTables,
    /// `D_80127618` [P4-07: Q-4dL4-17]: the save files' slots, 4d L4's record
    /// (`progress::save_slots`, R-leaf: a core variable the leaf owns).
    pub save_slots: SaveSlots,
}

/// T2 [fixed 4b]. The six stores of game flags, by flag range (the ranges are
/// code: the comparisons of `func_800DA298` and its siblings).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameFlags {
    /// `D_8011B990`: flags 0..0x20, bit `n` is flag `n`.
    pub word: u32,
    /// `D_8012C770[3]`: the heap blocks of flags 0x29..0x5A5, 0x641..0x6ED,
    /// 0x9C5..0xAC4 (bit 1 of a block is its first flag) [O4: the original
    /// tests `NULL` once, in `func_800DA054`; a read of a missing block panics, C3].
    #[doc(alias = "func_800DA1E0")] // dropped (D-20): the defrag of this record
    pub blocks: [Option<Vec<u8>>; 3],
    /// `D_8012C780`: flags 0xBB9..0xC16 (the "global" flags of the settings save).
    pub global: [u8; 12],
    /// `D_8012C78C`: flags 0xD49..0xD75.
    pub extra: [u8; 6],
}

/// T3 [preferred]. The play time per level (`D_8012C7A0`, `f32[14]`), in seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayTime {
    /// Index `level - PlayTime::FIRST_LEVEL` (`func_800DADEC` reads
    /// `D_8012C768[level]`, the same array 14 entries earlier).
    pub seconds: [f32; PlayTime::LEVEL_COUNT],
}

/// T4 [fixed R-1.10]. Initialised data of the TU, read from the ROM by
/// `bt_game`'s loader (D-11).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProgressTables {
    /// `D_8011B994`: the list `func_800D9FFC` clears (one entry).
    pub reset_flags: [GameFlag; 1],
}

impl GameFlags {
    /// The block lengths in bytes (`D_8012C770_n_LENGTH`; code: macros of the
    /// TU, R-1.10) [fixed].
    pub const BLOCK_LENGTHS: [usize; 3] = [176, 22, 32];

    /// F10 [fixed]. `func_800DA298`: the flag's value; `false` outside every
    /// range. Panics on a missing block (C3).
    #[doc(alias = "func_800DA298")]
    pub fn get(&self, flag: GameFlag) -> bool { todo!() }
    /// F11 [fixed O1]. `func_800DA3B8`: stores `value` (raw: any non-zero sets);
    /// in the global range a value that differs from the stored bit as an
    /// integer sets [`GameFlag::GLOBAL_FLAGS_CHANGED`] first. Panics on a missing block.
    #[doc(alias = "func_800DA3B8")]
    pub fn store(&mut self, flag: GameFlag, value: i32) { todo!() }
    /// F12 [fixed]. `func_800DA544`: `store(flag, 1)`.
    #[doc(alias = "func_800DA544")]
    pub fn set(&mut self, flag: GameFlag) { todo!() }
    /// F13 [fixed]. `func_800DA524`: `store(flag, 0)`.
    #[doc(alias = "func_800DA524")]
    pub fn clear(&mut self, flag: GameFlag) { todo!() }
    /// F14 [fixed]. `func_800DA9E4`: the old value; stores the new one.
    #[doc(alias = "func_800DA9E4")]
    pub fn replace(&mut self, flag: GameFlag, value: i32) -> bool { todo!() }
    /// F15 [fixed]. `func_800DA564`: `bits` flags from `first` as an integer
    /// (flag `first` is bit 0); 0 outside every range. Word range: shifts as
    /// MIPS (amount masked to 5 bits, C2).
    #[doc(alias = "func_800DA564")]
    pub fn counter(&self, first: GameFlag, bits: i32) -> i32 { todo!() }
    /// F16 [fixed O1, O7]. `func_800DA7A8`: stores `value` into `bits` flags
    /// from `first`; word range one flag at a time through `store` with the
    /// raw masked bit; global range: the change test of `store` on the whole field.
    #[doc(alias = "func_800DA7A8")]
    pub fn set_counter(&mut self, first: GameFlag, value: i32, bits: i32) { todo!() }
    /// F17 [fixed]. `func_800DA944`: adds one to the counter, stores it, returns it.
    #[doc(alias = "func_800DA944")]
    pub fn increment_counter(&mut self, first: GameFlag, bits: i32) -> i32 { todo!() }
    /// F18 [fixed]. `func_800DA980`: how many of `count` flags from `first` are set.
    #[doc(alias = "func_800DA980")]
    pub fn count_set(&self, first: GameFlag, count: i32) -> i32 { todo!() }
    /// F19 [fixed]. `func_800DA054`: allocates block `block` if missing, zeroes it.
    #[doc(alias = "func_800DA054")]
    pub fn reset_block(&mut self, block: usize) { todo!() }
    /// F20 [fixed]. `func_800DA188`: frees the three blocks.
    #[doc(alias = "func_800DA188")]
    pub fn free_blocks(&mut self) { todo!() }
    /// F29 [fixed]. `func_800DAA1C`, `func_800DAA28`: the word of flags 0..0x20
    /// as an `int` (read and replaced whole by the map state store, 4d L7).
    #[doc(alias = "func_800DAA1C")]
    pub fn word(&self) -> i32 { todo!() }
    #[doc(alias = "func_800DAA28")]
    pub fn set_word(&mut self, word: i32) { todo!() }
    /// F21 [fixed]. `func_800DA238`, `func_800DA268`, `func_800DA048`: zero the
    /// global bytes, the extra bytes, the word.
    #[doc(alias = "func_800DA238")]
    pub fn clear_global(&mut self) { todo!() }
    #[doc(alias = "func_800DA268")]
    pub fn clear_extra(&mut self) { todo!() }
    #[doc(alias = "func_800DA048")]
    pub fn clear_word(&mut self) { todo!() }
    /// F22 [fixed O6: returned]. `func_800DABF0`: the global flags' bytes
    /// (the original writes their length and address to two out-parameters).
    #[doc(alias = "func_800DABF0")]
    pub fn global_bytes(&mut self) -> &mut [u8; 12] { todo!() }
    /// F23 [fixed]. `func_800DAC08`: the length of block 0.
    #[doc(alias = "func_800DAC08")]
    pub const fn first_block_len() -> usize { Self::BLOCK_LENGTHS[0] }
    /// F24 [fixed]. `func_800DAC10`: copies at most block 0's length of
    /// `source` into block 0. Panics on a missing block.
    #[doc(alias = "func_800DAC10")]
    pub fn load_first_block(&mut self, source: &[u8]) { todo!() }
    /// F25 [fixed O6: the caller's buffer]. `func_800DAC50`: copies block 0
    /// into `target` (its length is block 0's). Panics on a missing block.
    #[doc(alias = "func_800DAC50")]
    pub fn store_first_block(&self, target: &mut [u8]) { todo!() }
}

impl PlayTime {
    /// The level of `seconds[0]` and the count (code: the TU's bounds).
    pub const FIRST_LEVEL: u8 = 0x0E;
    pub const LEVEL_COUNT: usize = 14;

    /// F30 [fixed]. `func_800DACD0`: every level to zero.
    #[doc(alias = "func_800DACD0")]
    pub fn reset(&mut self) { todo!() }
    /// F31 [fixed C6]. `func_800DAD10`: the total in whole seconds: in index
    /// order, `sum = truncate(sum as f32 + seconds[i])` (the `int +=` of a
    /// float: the float sum rounds before the truncation; stops on a value
    /// outside `i32`).
    #[doc(alias = "func_800DAD10")]
    pub fn total(&self) -> i32 { todo!() }
    /// F32 [fixed O5 Q-4b4-6, P2-50; C6]. `func_800DADEC`: a level's whole
    /// seconds as `u16` (truncated through the unsigned conversion). A level
    /// outside 0xE..=0x1B panics with "play time of a level outside the
    /// fourteen" (the original reads beside the array; DEVIATIONS row). The
    /// case check (`CASE_CHECKS_W4.md`, bundle P2-50) closes the domain: the
    /// one caller is the pause menu's totals page, whose own table maps the
    /// pages 3 to 13 to levels inside 0xE..=0x1B; initialised data and code
    /// literals, not data-driven, no call through a pointer.
    #[doc(alias = "func_800DADEC")]
    pub fn level_seconds(&self, level: LevelId) -> u16 { todo!() }
    /// F34 [fixed]. `func_800DAFC4`: the bytes of the save section (0x1C).
    #[doc(alias = "func_800DAFC4")]
    pub const SAVE_LEN: usize = 0x1C;
    /// F35 [fixed C6]. `func_800DAFCC`: writes the 14 times, big-endian `u16`
    /// each, into `target` (the save section); a conversion can stop.
    #[doc(alias = "func_800DAFCC")]
    pub fn write_save(&self, target: &mut [u8; Self::SAVE_LEN]) { todo!() }
    /// F36 [fixed]. `func_800DB67C`: resets, then reads `min(14, len / 2)` times.
    #[doc(alias = "func_800DB67C")]
    pub fn read_save(&mut self, source: &[u8]) { todo!() }
}

// =============================================================== F: the service trait

/// F37 [fixed 4b F31; the methods after `update_play_time` NEW by R-up]. Up-calls
/// into `subsystems::progress`. The concrete `World` forwards each to the
/// function named.
pub trait ProgressWorld {
    /// `func_800DA298` [fixed 4b].
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544` [fixed 4b, Q-g3-11].
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524` [fixed 4b].
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA9E4` [fixed 4b].
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
    /// `func_800DAE9C` [fixed 4b].
    fn update_play_time(&mut self);
    /// `func_800DA3B8` (5-0's demand; NEW): the raw store [O1].
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `func_800DA564`, `func_800DA7A8`, `func_800DA944`, `func_800DA980` (5-0; NEW).
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32);
    fn increment_progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    fn count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32;
    /// `func_800C6E38` (4c's demand; NEW).
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `func_800C6E18` (NEW).
    fn ability_used(&mut self, ability: AbilityId) -> bool;
    /// `func_800C6DA0` (NEW).
    fn use_ability(&mut self, ability: AbilityId);
    /// `func_800C7074`, `func_800C70B0`, `func_800C70D0` (NEW).
    fn learn_ability_announced(&mut self, ability: AbilityId, learned: i32);
    fn set_ability_learned(&mut self, ability: AbilityId, learned: i32);
    fn set_ability_used(&mut self, ability: AbilityId, used: i32);
    /// 4d L4 (`glglobalsettings`), declared in 4d's F7 [fixed 4d].
    fn save_settings_if_changed(&mut self) -> i32;
    fn widescreen_enabled(&mut self) -> bool;
    /// `func_800C6E58` (NEW; caller 4c `actors::player::lifecycle`): empty.
    fn abilities_hook(&mut self);
    /// `func_800DAA1C`, `func_800DAA28` (NEW; caller 4d L7 `map_state_store`).
    fn progress_word(&mut self) -> i32;
    fn set_progress_word(&mut self, word: i32);
    /// `func_800DAC78`, `func_800DB7C0`, `func_800DB83C` (NEW; callers: `collectibles`, the game select).
    fn saved_flag(&mut self, save: &[u8], flag: GameFlag) -> Option<bool>;
    fn saved_total_time(&mut self, save: &[u8]) -> Option<i32>;
    fn saved_level_time(&mut self, save: &[u8], level: LevelId) -> Option<i32>;
}

/// F0 [fixed]. `func_800C6E58`: empty. Kept as an entry point (a caller in 4c).
#[doc(alias = "func_800C6E58")]
pub fn abilities_hook() {}

// =============================================================== F: functions

/// F1 [fixed]. `func_800C6DA0`: unless the ability was used, plays the
/// first-use jingle (music 0xE; not for the ability 0x42) and marks it used.
#[doc(alias = "func_800C6DA0")]
pub fn use_ability<W: ProgressState + MusicWorld>(world: &mut W, ability: AbilityId) { todo!() }

/// The state trait [fixed 4b F11].
pub trait ProgressState {
    fn progress(&self) -> &Progress;
    fn progress_mut(&mut self) -> &mut Progress;
}

impl Progress {
    /// F2 [fixed; O13]. `func_800C6E18`: the ability's "used" flag (K&R
    /// without a `return`: the value is `func_800DA298`'s, left in `$v0`;
    /// D-row, confirmed from the assembly by the porter).
    #[doc(alias = "func_800C6E18")]
    pub fn ability_used(&self, ability: AbilityId) -> bool { todo!() }
    /// F3 [fixed]. `func_800C6E38`: the ability's "learned" flag.
    #[doc(alias = "func_800C6E38")]
    pub fn ability_learned(&self, ability: AbilityId) -> bool { todo!() }
    /// F4 [fixed]. `func_800C70B0`, `func_800C70D0`: store the learned, used flag [O1: raw].
    #[doc(alias = "func_800C70B0")]
    pub fn set_ability_learned(&mut self, ability: AbilityId, learned: i32) { todo!() }
    #[doc(alias = "func_800C70D0")]
    pub fn set_ability_used(&mut self, ability: AbilityId, used: i32) { todo!() }
    /// F5 [fixed]. `func_800C6E60`: the starting abilities (learned and used
    /// sets of code literals, in the original's order).
    #[doc(alias = "func_800C6E60")]
    pub fn grant_starting_abilities(&mut self) { todo!() }
    /// F6 [fixed]. `func_800C7010`: every ability learned (0..0x3C) and used (0x3C..0x50).
    #[doc(alias = "func_800C7010")]
    pub fn grant_all_abilities(&mut self) { todo!() }
    /// F8 [fixed]. `func_800D9FFC`: clears the flags of the ROM list.
    #[doc(alias = "func_800D9FFC")]
    pub fn clear_reset_flags(&mut self) { todo!() }
    /// F9 [fixed]. `func_800DA0B4`: block 0 reset.
    #[doc(alias = "func_800DA0B4")]
    pub fn reset_first_block(&mut self) { todo!() }
}

/// F7 [fixed]. `func_800C7074`: stores the learned flag; if set, broadcasts
/// message 0x1A with the ability to the actors.
#[doc(alias = "func_800C7074")]
pub fn learn_ability_announced<W: ProgressState + FrameworkWorld>(world: &mut W, ability: AbilityId, learned: i32) { todo!() }

/// F26 [fixed]. `func_800DA0D8`: block 1 reset, then the anti-tamper fill of
/// its flags (`_gldbDll_entrypoint_2`, Q-4b4-4).
#[doc(alias = "func_800DA0D8")]
#[doc(alias = "func_800DA130")] // dropped (D-21, Q-4b4-4): repeats the two anti-tamper fills
pub fn reset_second_block<W: ProgressState + VerifyWorld>(world: &mut W) { todo!() }
/// F27 [fixed]. `func_800DA104`: block 2 reset, then `_gldbDll_entrypoint_1`.
#[doc(alias = "func_800DA104")]
pub fn reset_third_block<W: ProgressState + VerifyWorld>(world: &mut W) { todo!() }

/// F28 [fixed]. `func_800DAC78`: a flag of block 0 read from a save image,
/// `None` when the image has no flag section (the original's -1) [O4].
#[doc(alias = "func_800DAC78")]
pub fn saved_flag<W: SaveDataWorld>(world: &mut W, save: &[u8], flag: GameFlag) -> Option<bool> { todo!() }

/// F33 [fixed C7]. `func_800DAE9C`: in a running game (mode not 4, the
/// main player present) and a counted level (0xF..=0x1B but not 0x11), adds
/// the unclamped frame time: below one second the time becomes 1.0; else the
/// sum capped at 65535 (`func_800D9004` read twice, as the original).
#[doc(alias = "func_800DAE9C")]
pub fn update_play_time<W: ProgressState + SessionWorld + PlayerWorld + EngineWorld + LevelWorld>(world: &mut W) { todo!() }

/// The current level (4b-1 `ManagerWorld`, `D_8012762C`: state, not a call).
pub trait LevelWorld {
    fn current_level(&self) -> LevelId;
}

/// F38 [fixed]. `func_800DB7C0`: the sum of the big-endian `u16` times of a
/// save image, `None` without a time section (-1) [O4].
#[doc(alias = "func_800DB7C0")]
pub fn saved_total_time<W: SaveDataWorld>(world: &mut W, save: &[u8]) -> Option<i32> { todo!() }
/// F39 [fixed C8, O4]. `func_800DB83C`: one level's time in a save image,
/// `None` (-1) without the section or for a level past the count. The check
/// lets `level - 0xE == count` through and reads the two bytes after the
/// section, and a level below 0xE reads before it (G: reproduced; a panic
/// only outside `save`, C8).
#[doc(alias = "func_800DB83C")]
pub fn saved_level_time<W: SaveDataWorld>(world: &mut W, save: &[u8], level: LevelId) -> Option<i32> { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F0 | `func_800C6E58` | `abilities_hook` | ported (empty) | C5 | fixed |
| F1 | `func_800C6DA0` | `use_ability` | ported | C5 | fixed |
| F2, F3 | `func_800C6E18`, `C6E38` | `Progress::ability_used`, `ability_learned` | ported | C5 | fixed |
| F4 | `func_800C70B0`, `C70D0` | `Progress::set_ability_learned`, `set_ability_used` | ported | C5 | fixed |
| F5, F6 | `func_800C6E60`, `C7010` | `grant_starting_abilities`, `grant_all_abilities` | ported | C5 | fixed |
| F7 | `func_800C7074` | `learn_ability_announced` | ported | C5 | fixed |
| F8, F9 | `func_800D9FFC`, `DA0B4` | `clear_reset_flags`, `reset_first_block` | ported | C3 | fixed |
| F10 to F18 | `DA298`, `DA3B8`, `DA544`, `DA524`, `DA9E4`, `DA564`, `DA7A8`, `DA944`, `DA980` | `GameFlags::get` … `count_set` | ported | C1, C2 | fixed |
| F19 to F21, F29 | `DA054`, `DA188`, `DA238`, `DA268`, `DA048`, `DAA1C`, `DAA28` | `reset_block`, `free_blocks`, `clear_*`, `word`, `set_word` | ported | C3 | fixed |
| F22 to F25, F28 | `DABF0`, `DAC08`, `DAC10`, `DAC50`, `DAC78` | `global_bytes`, `first_block_len`, `load_first_block`, `store_first_block`, `saved_flag` | ported | C4 | fixed |
| F26, F27 | `DA0D8`, `DA104` | `reset_second_block`, `reset_third_block` | ported | C3 | fixed |
| F30 to F36 | `DACD0`, `DAD10`, `DADEC`, `DAFC4`, `DAFCC`, `DB67C` | `PlayTime::reset` … `read_save` | ported | C6 | fixed |
| F33 | `DAE9C` | `update_play_time` | ported | C7 | fixed |
| F38, F39 | `DB7C0`, `DB83C` | `saved_total_time`, `saved_level_time` | ported | C8 | fixed |
| – | `DA1E0`, `DA130` | – | dropped (D-20; D-21, Q-4b4-4) | – | fixed |

45 functions: 43 ported, 2 dropped, none merged across names, none deferred.

## 6. The cut

One file `subsystems/progress.rs` (about 450 lines of C): `GameFlag`,
`GameFlags`, `PlayTime`, `Progress`, the two traits, the free functions.
H-level helper (preferred): one private `range_of(flag) -> Option<(Store,
bit)>` that the six range tests of C1 and C2 share (the same ranges in
the same order in five functions; O7 holds, the helper stores nothing).

## 7. Idioms

- **Flag numbers inside a block are 1-based**: the first flag of a range
  is bit 1 (the subtracted base is one below the range's start); bit 0
  of each block is never a flag.
- **The global range's change test** compares the stored bit (0 or 1)
  with the raw `value`: storing 2 into a set flag counts as a change.
- **`func_800DA7A8`'s word range** goes through `store` flag by flag:
  a field that starts in the word and runs past 0x1F stores into
  whatever range the later flags fall in.
- **`func_800DAD10`** is an `int +=` of a float: each step converts the
  running sum to float, adds, and truncates.
- **`func_800DAE9C`**: the `MIN` macro evaluates the frame time again in
  the branch it returns; the stub sees two or three calls.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| game flags 0x664, 0x6B5, 0x65A, 0xA52 | `MOVER_OFF` (P4-07), `START_UNDERWATER` (P1-08), `KICKBALL_NO_JUMP`, `FORCE_CUTSCENE_WARP` (P1-05), all (P) |
| `D_80127618` | `save_slots` (L4's `SaveSlots`, P4-07) |
| `D_8011B990`, `D_8012C770`, `D_8012C780`, `D_8012C78C` | the flag **word**, **blocks**, **global** bytes, **extra** bytes |
| `D_8012C7A0` | **play time** (seconds per level) |
| `func_800C6DA0`, `C6E18`, `C6E38`, `C7074` | `use_ability`, `ability_used`, `ability_learned`, `learn_ability_announced` |
| `func_800C6E60`, `C7010` | `grant_starting_abilities`, `grant_all_abilities` |
| `func_800DA298` … `DA9E4` | `get`, `store`, `clear`, `set`, `counter`, `set_counter`, `increment_counter`, `count_set`, `replace` (4b's service names: `progress_flag`, …) |
| `func_800DAD10`, `DADEC`, `DAE9C` | `total`, `level_seconds`, `update_play_time` |
| `func_800DAC78`, `DB7C0`, `DB83C` | `saved_flag`, `saved_total_time`, `saved_level_time` |
| N1 to N5 | the `GameFlag` constants (T7) |

## 9. For the specification and the adapter

- **State:** the word as a state word; each block as a heap object of
  its length or NULL; the global and extra bytes; the 14 floats (the
  adapter maps `D_8012C768[level]` to `seconds[level - 14]`).
- **Specials (C1, C2):** every range's two ends and one outside (listed
  in C1); `value` 0, 1, 2, -1; for C2 `bits` 0, 1, 31, 32, 33 and a field
  that crosses the word's end.
- **C6, C7:** times 0.0, 0.999, 1.0, 65534.5, 65535.0, a value above
  `i32` (stops); levels 0xE, 0xF, 0x11, 0x1B, 0x1C; game mode 4 and 3;
  player present and not.
- **Stubs:** `start_track_if_free`, `func_80101238`, `_gldbDll` 1 and 2
  (log only), `_glgamedata_entrypoint_3` (returns a section's offset and
  length, or 0), the frame time (a fixed value), the game mode and the
  player's presence.
- **Unit tests only:** the missing block's panic; `level_seconds`
  outside the fourteen.

## 10. Considered and rejected

- **`bool` for the stored value:** O1, callers store raw integers and
  the global change test sees them.
- **One `[u8; N]` per block without `Option`:** the blocks are allocated
  and freed at run time; a read before allocation must stay visible.
- **`Duration` for the play time:** the float arithmetic is the
  observable behaviour (R-4.5a).
- **Returning `&mut [u8]` from `global_bytes` as `(usize, *mut u8)`:**
  O6 allows the return; nothing stops between the two stores.
- **Porting `func_800DA130`:** Q-4b4-4.

## 11. Open questions

Q-4b4-3, Q-4b4-4, Q-4b4-6 concern this unit; §0.3 holds them.

## 12. Checks

- [x] The C of all 45 functions was read in full; each appears once.
- [x] The contract table is complete; stop points and wraps filled.
- [x] Thresholds: the ranges' ends, the play time's 1.0 and 65535 (§9).
- [x] Pointers into tables: none (the play time by index, O14 not needed).
- [x] Flags and sentinels: O1 (`value`), O4 (blocks, -1 results).
- [x] `&mut` outputs: `global_bytes` (O6), `store_first_block` (the
      caller's buffer).
- [x] No duplicate type: grepped `GameFlag`, `BitField` in the snapshot
      crates (`bt_core::collections::BitFieldBuffer` is another layout:
      not used for the raw blocks, which are save content).
- [x] No function over 80 lines.
- [x] Initialised data as ROM content (`ProgressTables`); no values.
- [x] The declarations compile (`cargo check`, no warning).
- [ ] Not checked: whether `bitfield_get_bit` (`bt_core`'s port) is the
      same numbering the blocks need (the porter uses the ported one if
      it matches; it was not read).
