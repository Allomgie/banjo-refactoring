//! `subsystems::cheats::code_chamber` (TU `ch/coderoombits.c`, overlay `chcoderoombits`, actor 0x3CE; plan
//! `4d/l4/cheats.md` C1 to C5): Mayahem Temple's Code Chamber. The podium explains the chamber once, locks the
//! player into egg aiming near it and takes egg hits on a 6 by 5 grid of letters; each code of a table advances on
//! its next letter or starts over, and a finished code toggles a cheat, unlocks a frontend entry or unlocks all.
//! One special code (the first row of the table) switches to the reversed codes. The letters glow when they are
//! hit: the glow is the vertex colour a map mesh callback ([`tint_letter`]) blends.
//!
//! # Shape
//!
//! The chamber is a kind (`ActorInfo<W>`, [`kind_entry`]) whose hooks are free functions over [`ChamberBounds`]:
//! the actor framework, the cheats ([`CheatWorld`]) and [`ChamberServices`], the narrow trait with one method per
//! original callee the oracle replaces by a stub. Its block 0 is [`CodeChamber`] (0x182 bytes), reached through
//! [`ChamberServices::chamber`]; the subgame state at its start is wave 5's ([`CodeChamberSubGameBlock`], a stand-in until then).
//!
//! # ROM content
//!
//! The code table (`D_808011F4_chcoderoombits`, 23 entries of three words), the letter grid
//! (`D_808011B8_chcoderoombits`, 30 cells of two bytes), the glow colour (`D_80801318_chcoderoombits`) and the
//! subgame's row (`D_80801308_chcoderoombits`) are initialised data of the build: the world holds them as
//! [`ChamberTables`] ([`ChamberServices::chamber_tables`]); the descriptor (`D_80801170_chcoderoombits`) is the
//! build's too and [`kind_entry`] names only the id and the hooks.
//!
//! # Equivalence decisions
//!
//! * `func_8080052C_chcoderoombits` returns without a value after a finished code; the caller reads what
//!   `func_8080077C_chcoderoombits` left in the result register (`true` for a code, `false` for the reversing code;
//!   assembly read), and [`enter_letter`] returns it.
//! * `func_80800E28_chcoderoombits` stores the remaining fraction of a rising glow times 0.6 into the glow's
//!   **state** (an `int`), not into its timer: the truncation is 0 in practice, so a rising glow goes out at once
//!   instead of fading (DEVIATIONS G, assembly read). [`CodeChamberGlowState`] is a newtype because of this store.
//! * `func_8080040C_chcoderoombits`'s case 0x1141 falls through into 0x115B, which has no effect: kept as two arms.
//!   The state 2 of [`update`] falls through into the empty state 3.
//! * `func_8080000C_chcoderoombits`'s `| 0` and `func_800D3E14`'s `| 0` (matching tricks) have no effect.
//! * The descriptor's other hooks (`func_80105834`, `func_80101870`, `func_80107C2C`) belong to the framework.
//!
//! # Glitch candidates
//!
//! * The hit handler finds the chamber without a null test (`_subaddiefind_entrypoint_2`); a map without a chamber
//!   reads through null: panics "code chamber hit without a chamber".
//! * A grid cell whose glow number is outside 1 to 26 would write beside the glows: panics "code chamber: a
//!   letter's glow number is outside 1 to 26" (also for [`tint_letter`]'s letter).
//! * A code whose progress is outside its letters reads beside the string: panics "code chamber: a code's
//!   progress is outside its letters".

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, MeshGroupsRef};
use crate::actors::player::{AbilityId, AttackKind, MovementClass, PlayerSlot, TransformationMask};
use crate::subsystems::cheats::{Cheat, CheatWorld};
use crate::subsystems::progress::GameFlag;
use bt_assets::model::N64Vertex;
use bt_core::math::color::{Rgb8, copy_rgb8, lerp_rgb8};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{Vec3, distance};
use bt_core::time::FrameTime;
use std::sync::Arc;

/// The chamber's actor id.
pub const CODE_CHAMBER: ActorId = ActorId(0x3CE);

/// The columns and rows of the letter grid.
pub const GRID_COLUMNS: usize = 6;
/// The rows of the letter grid.
pub const GRID_ROWS: usize = 5;
/// The letters, each with a glow.
pub const LETTER_COUNT: usize = 26;

/// The cell of the grid that holds no letter.
const NO_LETTER: u8 = 0xFF;
/// The length of a cell of the grid in the map's units (the original multiplies by its inverse).
const CELL_SIZE_INVERSE: f32 = 0.005_882_353;
/// Where the grid's lower left corner lies relative to the map's point 4.
const GRID_CORNER: (f32, f32) = (510.0, 425.0);
/// The map point the grid hangs from.
const GRID_POINT: i32 = 4;
/// The player is within this distance of the podium when the chamber speaks first.
const PODIUM_RADIUS: i32 = 350;
/// The player has to be this close to be locked into aiming.
const AIM_DISTANCE: f32 = 100.0;
/// The speed of the player's walk to the podium.
const WALK_SPEED: f32 = 0.6;
/// The seconds a glow takes to rise, and to fade.
const RISE_SECONDS: f32 = 0.2;
const FADE_SECONDS: f32 = 0.6;

/// The player's forms that can aim eggs (a mask of the transformations).
const EGG_AIM_FORMS: TransformationMask = TransformationMask(0x201);
/// The ability to aim eggs.
const EGG_AIM: AbilityId = AbilityId(0x16);
/// The attack kind the walk to the podium may not start in (unnamed in 4c).
const BLOCKING_ATTACK: AttackKind = AttackKind(6);
/// The player's interrupt that makes it look at a point (the lock of the aim).
const LOOK_INTERRUPT: i32 = 0x39;

/// The flag: the chamber has spoken to the player.
const PODIUM_SPOKEN: GameFlag = GameFlag(0x6A);
/// The flag: Cheato has given the instructions.
const INSTRUCTIONS_GIVEN: GameFlag = GameFlag(0x6B);
/// The flag: the first wrong letter has been explained.
const MISTAKE_EXPLAINED: GameFlag = GameFlag(0x668);
/// The flag: every code is unlocked (the code that unlocks all is spent).
const ALL_UNLOCKED: GameFlag = GameFlag(0xC0C);
/// The flags the code that unlocks all sets.
const UNLOCK_ALL_FLAGS: [GameFlag; 4] = [
    GameFlag(0xC08),
    GameFlag(0xC09),
    GameFlag(0xC0A),
    ALL_UNLOCKED,
];
/// The ranges of the frontend entries the code that unlocks all unlocks.
const UNLOCK_ALL_ENTRIES: [std::ops::Range<i32>; 3] = [0x20..0x2D, 0x60..0x77, 0x80..0x86];

/// The dialogs of the chamber.
const DIALOG_EXPLAIN: u32 = 0x1140;
const DIALOG_EXPLAIN_WITHOUT_AIM: u32 = 0x115C;
const DIALOG_INSTRUCTIONS: u32 = 0x1141;
const DIALOG_FIRST_CHEAT: u32 = 0x115B;
const DIALOG_FIRST_MISTAKE: u32 = 0x115A;
/// The options the dialogs start with: the first one, and the three that follow a code.
const OPTIONS_EXPLAIN: u32 = 0xE;
const OPTIONS_SHORT: u32 = 6;

/// The sounds of the chamber (the jingles `func_800FC660` plays).
const SOUND_LETTER: i32 = 0xE;
const SOUND_WRONG: i32 = 0xF;
const SOUND_CODE: i32 = 0x10;

/// The cheats the chamber knows: the ids 1 to 12.
const CHEAT_IDS: std::ops::RangeInclusive<i32> = 1..=12;

/// The state of the subgame at the start of the chamber's block: an opaque block of 0x18 bytes. A provisional
/// stand-in: unit 5c-6 owns the subgame state and this is to be replaced by its `SubGame`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeChamberSubGameBlock(pub [u32; 6]);

/// The states of the chamber (the actor's state number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ChamberState {
    /// 1: waiting for the player to come near and be able to aim.
    Waiting = 1,
    /// 2: the player is locked in and walks to the podium.
    Aiming = 2,
    /// 3: Cheato explains how to type the codes.
    Explaining = 3,
    /// 4: the player aims and the chamber takes egg hits.
    Idle = 4,
    /// 5: a code is done and the answer's dialog runs.
    Answering = 5,
}

impl ChamberState {
    /// The state of the actor's number; `None` for a number the kind has no state for (nothing happens in it).
    #[must_use]
    pub fn from_number(number: u32) -> Option<Self> {
        Some(match number {
            1 => Self::Waiting,
            2 => Self::Aiming,
            3 => Self::Explaining,
            4 => Self::Idle,
            5 => Self::Answering,
            _ => return None,
        })
    }

    /// The number the actor stores.
    #[must_use]
    pub fn number(self) -> u8 {
        self as u8
    }
}

/// The state of a glow: written as 0 to 3 and once as a truncated float (the glow bug, see the module
/// documentation), hence a number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeChamberGlowState(pub i32);

impl CodeChamberGlowState {
    /// Dark.
    pub const OFF: Self = Self(0);
    /// Brightening.
    pub const RISING: Self = Self(1);
    /// Lit.
    pub const LIT: Self = Self(2);
    /// Fading.
    pub const FADING: Self = Self(3);
}

/// The glow of one letter (12 bytes): the brightness the vertices get, the timer of the rise or the fade and the
/// state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CodeChamberGlow {
    /// The brightness, 0 to 1 (+0x00).
    pub value: f32,
    /// The seconds since the glow started to rise or fade (+0x04).
    pub timer: f32,
    /// The state (+0x08).
    pub state: CodeChamberGlowState,
}

impl CodeChamberGlow {
    /// Lights the letter (`func_80800D90_chcoderoombits`): a dark glow starts to rise; a fading glow rises again
    /// from the brightness it has reached (the timer becomes the fraction of the rise that matches it); a rising
    /// or lit glow stays.
    #[doc(alias = "func_80800D90_chcoderoombits")]
    pub fn light(&mut self) {
        match self.state {
            CodeChamberGlowState::FADING => {
                self.state = CodeChamberGlowState::RISING;
                let remaining = (FADE_SECONDS - self.timer) / FADE_SECONDS;
                self.timer = remaining * RISE_SECONDS;
            }
            CodeChamberGlowState::OFF => {
                self.state = CodeChamberGlowState::RISING;
                self.timer = 0.0;
            }
            _ => {}
        }
    }
}

/// What a finished code does (the code's second halfword: 1, 2 or 3; any other value does nothing but play the
/// sound and the dialog).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeAction {
    /// Nothing besides the sound and the dialog.
    #[default]
    None,
    /// Toggles the cheat the row names.
    ToggleCheat,
    /// Unlocks the frontend entry the row names.
    UnlockEntry,
    /// Unlocks every entry.
    UnlockAll,
}

impl CodeAction {
    /// The action of the table's number.
    #[must_use]
    pub fn from_number(number: u16) -> Self {
        match number {
            1 => Self::ToggleCheat,
            2 => Self::UnlockEntry,
            3 => Self::UnlockAll,
            _ => Self::None,
        }
    }
}

/// A code of the table (`CodeSequence49` and its views, 12 bytes of the original: the letters' string, the
/// action, its argument, the dialog and the reversed flag).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeRow {
    /// The letters to hit, in order (the string without its terminator).
    pub letters: Vec<u8>,
    /// What the code does.
    pub action: CodeAction,
    /// The cheat or the entry the action names.
    pub argument: u16,
    /// The dialog that follows the code; 0 for none.
    pub dialog: u16,
    /// The code is one of the reversed codes: it counts only while the reversing code is on.
    pub reversed: bool,
}

/// A cell of the letter grid (`CodeRoomCell1805`): the letter and the number of its glow (1 to 26).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeChamberCell {
    /// The letter; 0xFF for a cell without one.
    pub letter: u8,
    /// The number of the letter's glow, 1 to 26.
    pub glow: u8,
}

/// The chamber's ROM tables (T3 of the plan).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChamberTables {
    /// The codes, in the table's order; the first is the reversing code.
    pub rows: Vec<CodeRow>,
    /// The letter grid, row by row from the bottom.
    pub grid: [[CodeChamberCell; GRID_COLUMNS]; GRID_ROWS],
    /// The colour the lit letters blend to.
    pub glow_colour: Rgb8,
}

/// Block 0 of the chamber (`CodeProgress49`, `CodeRoomCells`; 0x182 bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct CodeChamber {
    /// The subgame's state (+0x00).
    pub subgame: CodeChamberSubGameBlock,
    /// The player was locked into aiming near the podium (+0x18).
    pub aiming: bool,
    /// The reversed codes count (+0x19).
    pub reversed: bool,
    /// The 26 glows (+0x1C).
    pub glows: [CodeChamberGlow; LETTER_COUNT],
    /// How many letters of each code are matched (+0x154), one per row of the table.
    pub progress: Vec<i16>,
}

impl CodeChamber {
    /// A chamber's block as the first update makes it, for a table of `rows` codes.
    #[must_use]
    pub fn new(rows: usize) -> Self {
        CodeChamber {
            subgame: CodeChamberSubGameBlock::default(),
            aiming: false,
            reversed: false,
            glows: [CodeChamberGlow::default(); LETTER_COUNT],
            progress: vec![0; rows],
        }
    }

    /// Starts every code over, switches the reversed codes off and lets the glows fade
    /// (`func_808004B8_chcoderoombits`).
    #[doc(alias = "func_808004B8_chcoderoombits")]
    pub fn reset_codes(&mut self) {
        self.progress.fill(0);
        self.reversed = false;
        self.fade_glows();
    }

    /// Switches the reversed codes off and starts them over, and the first code with them
    /// (`func_8080091C_chcoderoombits`).
    #[doc(alias = "func_8080091C_chcoderoombits")]
    pub fn reset_reversed(&mut self, rows: &[CodeRow]) {
        if let Some(first) = self.progress.first_mut() {
            *first = 0;
        }
        self.reversed = false;
        for (progress, row) in self.progress.iter_mut().zip(rows) {
            if row.reversed {
                *progress = 0;
            }
        }
    }

    /// Starts the plain codes over (`func_80800998_chcoderoombits`).
    #[doc(alias = "func_80800998_chcoderoombits")]
    pub fn reset_plain(&mut self, rows: &[CodeRow]) {
        for (progress, row) in self.progress.iter_mut().zip(rows) {
            if !row.reversed {
                *progress = 0;
            }
        }
    }

    /// Lets the glows fade (`func_80800E28_chcoderoombits`): a lit glow starts to fade; a rising glow gets the
    /// remaining fraction of its rise times 0.6 as its **state**, which truncates to 0 and puts it out (the
    /// original's store into the wrong field, see the module documentation).
    ///
    /// # Panics
    ///
    /// As [`truncate_to_i32`], for a timer outside the rise (NaN, or beyond the `i32` range once scaled).
    #[doc(alias = "func_80800E28_chcoderoombits")]
    pub fn fade_glows(&mut self) {
        for glow in &mut self.glows {
            match glow.state {
                CodeChamberGlowState::RISING => {
                    let remaining = (RISE_SECONDS - glow.timer) / RISE_SECONDS;
                    glow.state = CodeChamberGlowState(truncate_to_i32(remaining * FADE_SECONDS));
                }
                CodeChamberGlowState::LIT => {
                    glow.state = CodeChamberGlowState::FADING;
                    glow.timer = 0.0;
                }
                _ => {}
            }
        }
    }
}

/// What the chamber asks of the rest of the game, one method per original callee that the oracle replaces by a
/// stub (R-reach).
pub trait ChamberServices {
    /// `func_80100094(actor, 0)`: the chamber's block.
    fn chamber(&mut self, actor: ActorIndex) -> &mut CodeChamber;
    /// `func_80100074(actor, 0, 0x182)`: makes the chamber's block (the progress of every code zero).
    fn allocate_chamber(&mut self, actor: ActorIndex);
    /// The ROM tables (state, not a call).
    fn chamber_tables(&self) -> Arc<ChamberTables>;
    /// The frame's time (`func_800D8FF8`'s source: the glow timers count by it).
    fn frame_time(&self) -> &FrameTime;
    /// `func_80101FDC`: starts a state of an actor.
    fn start_state(&mut self, actor: ActorIndex, state: ChamberState);
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `_subaddiefind_entrypoint_2(0x3CE, 0)`: the first live chamber actor; `None` where the original finds
    /// none.
    fn find_chamber(&mut self) -> Option<ActorIndex>;
    /// `func_800DA298`: a progress flag.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800C6E38`: whether the player has learned an ability.
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `func_800FC660`: plays a sound.
    fn play_sound(&mut self, sound: i32);
    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera at a point or at none
    /// (the last argument is the voice).
    fn say(
        &mut self,
        owner: MarkerId,
        text: u32,
        options: u32,
        position: Option<&Vec3>,
        voice: i32,
    );
    /// `_susubgame_entrypoint_0(actor, block, 1)`: starts the subgame's state in the chamber's block.
    fn subgame_init(&mut self, actor: ActorIndex);
    /// `_susubgame_entrypoint_12(block, &D_80801308_chcoderoombits)`: gives the subgame its row.
    fn subgame_configure(&mut self, actor: ActorIndex);
    /// `_susubgame_entrypoint_5(actor, block, 4, 0, 0)`: puts the subgame into its state 4.
    fn subgame_enter(&mut self, actor: ActorIndex);
    /// `_susubgame_entrypoint_4(actor, block)`: the subgame goes on after its dialog.
    fn subgame_resume(&mut self, actor: ActorIndex);
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F5A00`: where a player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F64A4`: whether the player's form is in the mask.
    fn player_has_transformation_in(
        &mut self,
        player: PlayerSlot,
        mask: TransformationMask,
    ) -> bool;
    /// `func_800F6478`: whether the actors may notice the player.
    fn player_is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6C5C`: whether the player stands firm.
    fn player_is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F52B8(player, 0)`: the player's current attack.
    fn player_attack_kind(&mut self, player: PlayerSlot) -> AttackKind;
    /// `func_800F5C94`: how the player moves.
    fn player_movement_class(&mut self, player: PlayerSlot) -> MovementClass;
    /// `func_8010C9B0`: whether a noticeable player is within a radius of a point.
    fn noticeable_player_within(&mut self, centre: &Vec3, radius: i32) -> bool;
    /// `func_800F497C`: resets the player's drone walk.
    fn drone_reset(&mut self, player: PlayerSlot);
    /// `func_800F49D4` with the arrival hook `func_8010D5DC`: the walk ends with the player's notice to the actor
    /// of the marker.
    fn drone_set_arrival(&mut self, player: PlayerSlot, marker: MarkerId);
    /// `func_800F4A8C`: makes the player walk to a point at a speed.
    fn drone_walk_to(&mut self, player: PlayerSlot, position: &Vec3, speed: f32);
    /// `func_800F4A00`: sets the drone's rest-on-arrival byte.
    fn drone_set_rest_on_arrival(&mut self, player: PlayerSlot, value: i32);
    /// `func_800F7F98`: freezes or releases the player's input.
    fn set_input_frozen(&mut self, player: PlayerSlot, frozen: bool);
    /// `func_800946C4(func_800F53D0(player), mode)`: sets the mode of the player's egg selection.
    fn set_egg_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800F7CF4`: sends the player an interrupt with a point.
    fn send_player_interrupt(&mut self, player: PlayerSlot, interrupt: i32, point: &Vec3);
    /// `func_800C064C`: the running dialog as stored (-1 for none).
    fn running_dialog(&mut self) -> i32;
    /// `func_800DBEFC(func_800BEC10(), index, out)`: a point of the map's model.
    fn map_point(&mut self, index: i32) -> Vec3;
    /// `func_800EC398`: where the hit marker is.
    fn hit_position(&mut self, hit: MarkerId) -> Vec3;
    /// `func_800BEA88(0)`: the mesh groups of the map's first layer; `None` for none.
    fn first_layer_mesh_groups(&mut self) -> Option<MeshGroupsRef>;
    /// `_glid_entrypoint_0(groups, letter, _chcoderoombits_entrypoint_2, marker)`: has the vertices of a mesh
    /// run through [`tint_letter`].
    fn register_letter_tint(&mut self, groups: MeshGroupsRef, letter: i32, marker: MarkerId);
    /// `_gcfrontend_entrypoint_3`: whether a frontend entry is unlocked.
    fn frontend_entry_unlocked(&mut self, entry: i32) -> bool;
    /// `_gcfrontend_entrypoint_9`: unlocks a frontend entry.
    fn unlock_frontend_entry(&mut self, entry: i32);
}

/// What the chamber's functions need of the world.
pub trait ChamberBounds: ActorWorld + CheatWorld + ChamberServices {}

impl<W> ChamberBounds for W where W: ActorWorld + CheatWorld + ChamberServices {}

/// F1. The chamber's descriptor (`chcoderoombits_entrypoint_0`): its id and its hooks. The rest of the descriptor
/// is initialised data of the build.
#[doc(alias = "chcoderoombits_entrypoint_0")]
pub fn kind_entry<W: ChamberBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: CODE_CHAMBER,
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The marker of an actor (the first word of its record).
///
/// # Panics
///
/// "code chamber: the actor has no marker" for an actor the spawn has not given one (none of the hooks runs for
/// one).
fn marker_of<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("code chamber: the actor has no marker")
}

/// The state number of an actor.
fn state_number<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// F2. The first update (`func_8080000C_chcoderoombits`): makes the block and starts the subgame in it.
#[doc(alias = "func_8080000C_chcoderoombits")]
pub fn first_update<W: ChamberBounds>(world: &mut W, actor: ActorIndex) {
    world.allocate_chamber(actor);
    world.subgame_init(actor);
    world.subgame_configure(actor);
}

/// F3. A frame of the chamber (`func_80800058_chcoderoombits`): the state's work, then the glows.
#[doc(alias = "func_80800058_chcoderoombits")]
pub fn update<W: ChamberBounds>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let player_position = world.player_position(player);
    match ChamberState::from_number(state_number(world, actor)) {
        Some(ChamberState::Waiting) => wait_for_player(world, actor, player, &player_position),
        Some(ChamberState::Aiming) => wait_for_aim(world, actor, player),
        Some(ChamberState::Idle) => {
            if world.player_movement_class(player) != MovementClass::FIRST_PERSON {
                world.start_state(actor, ChamberState::Waiting);
                world.set_egg_mode(player, 0);
            }
        }
        Some(ChamberState::Answering) => {
            if world.running_dialog() == -1 {
                world.start_state(actor, ChamberState::Idle);
            }
        }
        Some(ChamberState::Explaining) | None => {}
    }
    update_glows(world, actor);
}

/// State 1 of [`update`]: the chamber speaks to a player who comes near, and locks the player into aiming once the
/// player is close, able to aim and standing firm.
fn wait_for_player<W: ChamberBounds>(
    world: &mut W,
    actor: ActorIndex,
    player: PlayerSlot,
    player_position: &Vec3,
) {
    let position = world.actors().get(actor).position;
    let marker = marker_of(world, actor);
    if !world.progress_flag(PODIUM_SPOKEN) {
        if world.noticeable_player_within(&position, PODIUM_RADIUS)
            && world.player_has_transformation_in(player, EGG_AIM_FORMS)
        {
            let dialog = if world.ability_learned(EGG_AIM) {
                DIALOG_EXPLAIN
            } else {
                DIALOG_EXPLAIN_WITHOUT_AIM
            };
            world.subgame_enter(actor);
            world.say(marker, dialog, OPTIONS_EXPLAIN, Some(&position), 0);
            world.set_progress_flag(PODIUM_SPOKEN);
        }
    } else if world.ability_learned(EGG_AIM) && world.player_is_noticeable(player) {
        if distance(&position, player_position) > AIM_DISTANCE {
            world.chamber(actor).aiming = false;
        } else if !world.chamber(actor).aiming
            && world.player_is_stable(player)
            && world.player_has_transformation_in(player, EGG_AIM_FORMS)
            && world.player_attack_kind(player) != BLOCKING_ATTACK
        {
            world.drone_reset(player);
            world.drone_set_arrival(player, marker);
            world.drone_walk_to(player, &position, WALK_SPEED);
            world.drone_set_rest_on_arrival(player, 0);
            world.set_input_frozen(player, true);
            world.chamber(actor).reset_codes();
            world.start_state(actor, ChamberState::Aiming);
            world.chamber(actor).aiming = true;
        }
    }
}

/// State 2 of [`update`]: once the player aims, Cheato explains the codes the first time and the chamber goes on
/// taking hits.
fn wait_for_aim<W: ChamberBounds>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    if world.player_movement_class(player) != MovementClass::FIRST_PERSON {
        return;
    }
    if world.progress_flag(INSTRUCTIONS_GIVEN) {
        world.start_state(actor, ChamberState::Idle);
        world.set_input_frozen(player, false);
    } else {
        let marker = marker_of(world, actor);
        world.say(marker, DIALOG_INSTRUCTIONS, OPTIONS_SHORT, None, 0);
        world.set_progress_flag(INSTRUCTIONS_GIVEN);
        world.start_state(actor, ChamberState::Explaining);
    }
}

/// F4. The chamber's message hook (`func_8080033C_chcoderoombits`): the end of a dialog; the player's notice (the
/// walk to the podium is over: the player is sent into aiming at the grid's anchor and its eggs get mode 1); the
/// activation (the codes start over and the chamber waits again). The answer is whether the message was one of
/// these.
#[doc(alias = "func_8080033C_chcoderoombits")]
pub fn on_message<W: ChamberBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => {
            // The argument holds two halfwords: the dialog (the high half) and a second one that is not used.
            dialog_done(world, actor, i32::from((argument >> 16) as i16));
        }
        Message::PLAYER_NOTICE => {
            let point = world.map_point(GRID_POINT);
            let player = world.main_player();
            world.send_player_interrupt(player, LOOK_INTERRUPT, &point);
            let player = world.main_player();
            world.set_egg_mode(player, 1);
        }
        Message::ACTIVATED => {
            world.chamber(actor).reset_codes();
            world.start_state(actor, ChamberState::Waiting);
        }
        _ => return 0,
    }
    1
}

/// F4. The end of a dialog (`func_8080040C_chcoderoombits`): the explanations hand the subgame on; every other
/// dialog gives the player the input back and the chamber its hits.
#[doc(alias = "func_8080040C_chcoderoombits")]
pub fn dialog_done<W: ChamberBounds>(world: &mut W, actor: ActorIndex, dialog: i32) {
    const EXPLAIN: i32 = DIALOG_EXPLAIN as i32;
    const EXPLAIN_WITHOUT_AIM: i32 = DIALOG_EXPLAIN_WITHOUT_AIM as i32;
    const FIRST_CHEAT: i32 = DIALOG_FIRST_CHEAT as i32;
    match dialog {
        EXPLAIN | EXPLAIN_WITHOUT_AIM => world.subgame_resume(actor),
        // The instructions' dialog falls through into the first cheat's, which does nothing.
        FIRST_CHEAT => {}
        _ => {
            let player = world.main_player();
            world.set_input_frozen(player, false);
            world.start_state(actor, ChamberState::Idle);
        }
    }
}

/// F5. An egg hit the letter wall (`chcoderoombits_entrypoint_1`; 4b-1's hit node reaches it through
/// `CheatWorld::code_chamber_hit`, the original's unused first argument is dropped): while the chamber takes hits,
/// the hit's place gives a cell of the grid, and its letter is entered.
///
/// # Panics
///
/// "code chamber hit without a chamber" where the original reads through the null of the find (glitch candidate:
/// the hit node lies in the chamber's map only).
#[doc(alias = "chcoderoombits_entrypoint_1")]
pub fn code_chamber_hit<W: ChamberBounds>(world: &mut W, hit: MarkerId) {
    let chamber = world
        .find_chamber()
        .expect("code chamber hit without a chamber");
    if ChamberState::from_number(state_number(world, chamber)) != Some(ChamberState::Idle) {
        return;
    }
    let mut corner = world.map_point(GRID_POINT);
    corner.x -= GRID_CORNER.0;
    corner.y -= GRID_CORNER.1;
    let place = world.hit_position(hit);
    let column = truncate_to_i32((place.x - corner.x) * CELL_SIZE_INVERSE);
    let row = truncate_to_i32((place.y - corner.y) * CELL_SIZE_INVERSE);
    let (Ok(column), Ok(row)) = (usize::try_from(column), usize::try_from(row)) else {
        return;
    };
    if column >= GRID_COLUMNS || row >= GRID_ROWS {
        return;
    }
    let cell = world.chamber_tables().grid[row][column];
    if cell.letter != NO_LETTER && enter_letter(world, chamber, cell) {
        world.start_state(chamber, ChamberState::Answering);
        world.chamber(chamber).reset_codes();
    }
}

/// F6. Enters a letter (`func_8080052C_chcoderoombits`): every code that is available either advances on the
/// letter or starts over; a code that is finished is applied ([`finish_code`]) and the answer is whether it was a
/// code that counts (`true`) or the reversing code (`false`). Without a finished code the letter's glow starts for
/// the first plain code that matches, and the reversed mode follows what matched; a letter that matched nothing
/// starts everything over, and the first time it does so outside the reversed mode the chamber explains.
///
/// # Panics
///
/// "code chamber: a code's progress is outside its letters" and "code chamber: a letter's glow number is outside
/// 1 to 26" (glitch candidates: the original reads and writes beside them).
#[doc(alias = "func_8080052C_chcoderoombits")]
pub fn enter_letter<W: ChamberBounds>(
    world: &mut W,
    actor: ActorIndex,
    cell: CodeChamberCell,
) -> bool {
    let tables = world.chamber_tables();
    let mut plain_match = false;
    let mut reversed_match = false;
    let mut glow_started = false;
    for (index, row) in tables.rows.iter().enumerate() {
        if code_unavailable(world, row) {
            continue;
        }
        let chamber = world.chamber(actor);
        let step = usize::try_from(chamber.progress[index])
            .ok()
            .filter(|&step| step < row.letters.len())
            .expect("code chamber: a code's progress is outside its letters");
        if cell.letter != row.letters[step] || row.reversed != chamber.reversed {
            chamber.progress[index] = 0;
            continue;
        }
        if row.reversed {
            reversed_match = true;
        } else {
            plain_match = true;
        }
        chamber.progress[index] = chamber.progress[index].wrapping_add(1);
        if step + 1 == row.letters.len() {
            world.chamber(actor).reset_codes();
            return finish_code(world, actor, index);
        }
        if !row.reversed && !glow_started {
            glow_started = true;
            light_letter(world, actor, cell);
            world.play_sound(SOUND_LETTER);
        }
    }
    let was_reversed = world.chamber(actor).reversed;
    if !reversed_match && plain_match && was_reversed {
        world.chamber(actor).reset_reversed(&tables.rows);
    }
    if reversed_match && !plain_match {
        let chamber = world.chamber(actor);
        chamber.reset_plain(&tables.rows);
        chamber.fade_glows();
    }
    if !plain_match && !reversed_match {
        world.chamber(actor).reset_codes();
        if !was_reversed {
            world.play_sound(SOUND_WRONG);
            if !world.progress_flag(MISTAKE_EXPLAINED) {
                world.set_progress_flag(MISTAKE_EXPLAINED);
                let marker = marker_of(world, actor);
                world.say(marker, DIALOG_FIRST_MISTAKE, OPTIONS_SHORT, None, 0);
                let player = world.main_player();
                world.set_input_frozen(player, true);
                return true;
            }
        }
    }
    false
}

/// Lights the glow of a cell's letter.
///
/// # Panics
///
/// "code chamber: a letter's glow number is outside 1 to 26".
fn light_letter<W: ChamberBounds>(world: &mut W, actor: ActorIndex, cell: CodeChamberCell) {
    let glow = usize::from(cell.glow)
        .checked_sub(1)
        .filter(|&glow| glow < LETTER_COUNT)
        .expect("code chamber: a letter's glow number is outside 1 to 26");
    world.chamber(actor).glows[glow].light();
}

/// F7. Applies a finished code (`func_8080077C_chcoderoombits`): the reversing code (the table's first) switches
/// the reversed codes on and answers `false`; any other code plays its sound, does its action and says its dialog
/// (with a first-cheat dialog before it for the first cheat the player has), and answers `true`.
#[doc(alias = "func_8080077C_chcoderoombits")]
pub fn finish_code<W: ChamberBounds>(world: &mut W, actor: ActorIndex, row: usize) -> bool {
    if row == 0 {
        world.play_sound(SOUND_LETTER);
        world.chamber(actor).reversed = true;
        return false;
    }
    world.play_sound(SOUND_CODE);
    let tables = world.chamber_tables();
    let code = &tables.rows[row];
    match code.action {
        CodeAction::ToggleCheat => world.disable_cheat(Cheat(i32::from(code.argument))),
        CodeAction::UnlockEntry => world.unlock_frontend_entry(i32::from(code.argument)),
        CodeAction::UnlockAll => {
            for entry in UNLOCK_ALL_ENTRIES.into_iter().flatten() {
                world.unlock_frontend_entry(entry);
            }
            for flag in UNLOCK_ALL_FLAGS {
                world.set_progress_flag(flag);
            }
        }
        CodeAction::None => {}
    }
    if code.dialog != 0 {
        let marker = marker_of(world, actor);
        if unlocked_cheat_count(world) == 1 && !code.reversed {
            world.say(marker, DIALOG_FIRST_CHEAT, OPTIONS_SHORT, None, 0);
        }
        world.say(marker, u32::from(code.dialog), OPTIONS_SHORT, None, 0);
        let player = world.main_player();
        world.set_input_frozen(player, true);
    }
    true
}

/// F9. Whether a code is left out of the match (`func_80800B40_chcoderoombits`): a cheat code whose cheat the
/// player cannot enter (a reversed code needs it not disabled, a plain one needs it enterable), an entry code
/// whose entry is unlocked, and the code that unlocks all once everything is unlocked.
#[doc(alias = "func_80800B40_chcoderoombits")]
pub fn code_unavailable<W: ChamberBounds>(world: &mut W, row: &CodeRow) -> bool {
    let argument = i32::from(row.argument);
    match row.action {
        CodeAction::ToggleCheat if row.reversed => !world.cheat_not_disabled(Cheat(argument)),
        CodeAction::ToggleCheat => !world.cheat_enterable(Cheat(argument)),
        CodeAction::UnlockEntry => world.frontend_entry_unlocked(argument),
        CodeAction::UnlockAll => world.progress_flag(ALL_UNLOCKED),
        CodeAction::None => false,
    }
}

/// F10. How many cheats the player has found (`func_80800FDC_chcoderoombits`): the cheats 1 to 12 whose flag
/// `CheatWorld::cheat_disabled` reads is set (4b-4's name for the flag).
#[doc(alias = "func_80800FDC_chcoderoombits")]
pub fn unlocked_cheat_count<W: ChamberBounds>(world: &mut W) -> i32 {
    let mut count = 0;
    for id in CHEAT_IDS {
        if world.cheat_disabled(Cheat(id)) {
            count += 1;
        }
    }
    count
}

/// F11. Steps the glows (`func_80800BF4_chcoderoombits`): a dark glow has no brightness, a rising one counts up
/// to its lit state, a lit one is fully bright and a fading one counts down to dark; every letter's vertices are
/// registered with the map's first layer to be tinted ([`tint_letter`]) when the layer has mesh groups.
#[doc(alias = "func_80800BF4_chcoderoombits")]
pub fn update_glows<W: ChamberBounds>(world: &mut W, actor: ActorIndex) {
    let marker = marker_of(world, actor);
    let groups = world.first_layer_mesh_groups();
    let time = *world.frame_time();
    for letter in 0..LETTER_COUNT {
        let glow = &mut world.chamber(actor).glows[letter];
        match glow.state {
            CodeChamberGlowState::OFF => glow.value = 0.0,
            CodeChamberGlowState::RISING => {
                if time.count_up_to_limit(&mut glow.timer, RISE_SECONDS) {
                    glow.state = CodeChamberGlowState::LIT;
                }
                glow.value = remap_clamped(glow.timer, 0.0, RISE_SECONDS, 0.0, 1.0);
            }
            CodeChamberGlowState::LIT => glow.value = 1.0,
            CodeChamberGlowState::FADING => {
                if time.count_up_to_limit(&mut glow.timer, FADE_SECONDS) {
                    glow.state = CodeChamberGlowState::OFF;
                }
                glow.value = remap_clamped(glow.timer, 0.0, FADE_SECONDS, 1.0, 0.0);
            }
            _ => {}
        }
        if let Some(groups) = groups {
            world.register_letter_tint(groups, letter as i32 + 1, marker);
        }
    }
}

/// F11. The mesh callback that tints a letter's vertices (`chcoderoombits_entrypoint_2`): the colour of the first
/// source vertex blended towards the glow colour by the letter's brightness, written to every destination vertex.
/// The letter is 1 to 26; the marker is the one the registration gave.
///
/// # Panics
///
/// "code chamber: a letter's glow number is outside 1 to 26"; as [`lerp_rgb8`] for a brightness outside the
/// blend's domain.
#[doc(alias = "chcoderoombits_entrypoint_2")]
pub fn tint_letter<W: ChamberBounds>(
    world: &mut W,
    letter: i32,
    source: &[N64Vertex],
    destination: &mut [N64Vertex],
    marker: MarkerId,
) {
    let actor = world.actor_of_marker(marker);
    let glow = usize::try_from(letter)
        .ok()
        .and_then(|letter| letter.checked_sub(1))
        .filter(|&glow| glow < LETTER_COUNT)
        .expect("code chamber: a letter's glow number is outside 1 to 26");
    let value = world.chamber(actor).glows[glow].value;
    let glow_colour = world.chamber_tables().glow_colour;
    // The original blends from the first source vertex before it looks at the count: with no vertex there is
    // nothing to write.
    let Some(first) = source.first() else {
        return;
    };
    let [r, g, b, _] = first.color;
    let mut colour = Rgb8::new(0, 0, 0);
    lerp_rgb8(&mut colour, &Rgb8::new(r, g, b), &glow_colour, value);
    for (_, vertex) in source.iter().zip(destination) {
        let mut written = Rgb8::default();
        copy_rgb8(&mut written, &colour);
        vertex.color[..3].copy_from_slice(&[written.r, written.g, written.b]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorHook, KindRef, MessageHook};
    use crate::actors::framework::world::Framework;

    macro_rules! unreached {
        ($($name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {$(
            #[allow(unused_variables)]
            fn $name(&mut self $(, $arg: $ty)*) $(-> $ret)? {
                unreachable!(concat!(stringify!($name), " is not called by the unit tests"))
            }
        )*};
    }

    const ACTOR: ActorIndex = ActorIndex(0);

    /// A chamber world with two synthetic codes: the reversing one ("AB") and a plain one ("CD") that toggles a
    /// cheat and has a dialog.
    struct World {
        framework: Framework,
        chamber: CodeChamber,
        tables: Arc<ChamberTables>,
        time: FrameTime,
        log: Vec<String>,
        says: Vec<(u32, u32, i32)>,
        player_at: Vec3,
    }

    impl World {
        fn new() -> Self {
            let rows = vec![
                CodeRow {
                    letters: b"AB".to_vec(),
                    ..CodeRow::default()
                },
                CodeRow {
                    letters: b"CD".to_vec(),
                    action: CodeAction::ToggleCheat,
                    argument: 3,
                    dialog: 0x1234,
                    reversed: false,
                },
                CodeRow {
                    letters: b"EF".to_vec(),
                    action: CodeAction::UnlockEntry,
                    argument: 9,
                    dialog: 0,
                    reversed: true,
                },
            ];
            let mut grid = [[CodeChamberCell::default(); GRID_COLUMNS]; GRID_ROWS];
            grid[1][2] = CodeChamberCell {
                letter: b'C',
                glow: 5,
            };
            World {
                framework: Framework {
                    actors: Actors::from_actors(vec![Actor {
                        marker: Some(MarkerId(0)),
                        ..Actor::default()
                    }]),
                    ..Framework::default()
                },
                chamber: CodeChamber::new(rows.len()),
                tables: Arc::new(ChamberTables {
                    rows,
                    grid,
                    glow_colour: Rgb8::new(255, 0, 0),
                }),
                time: FrameTime::from_parts(0.1, 0),
                log: Vec::new(),
                says: Vec::new(),
                player_at: Vec3::default(),
            }
        }
    }

    impl ActorWorld for World {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("no kind is asked")
        }
    }

    impl CheatWorld for World {
        fn cheat_enterable(&mut self, _: Cheat) -> bool {
            true
        }
        fn cheat_not_disabled(&mut self, _: Cheat) -> bool {
            true
        }
        fn cheat_disabled(&mut self, cheat: Cheat) -> bool {
            cheat.0 == 3
        }
        fn disable_cheat(&mut self, cheat: Cheat) {
            self.log.push(format!("toggle {}", cheat.0));
        }
        unreached! {
            cheat_active(cheat: Cheat) -> bool;
            cheat_unlocked(cheat: Cheat) -> bool;
            cheat_text(cheat: Cheat) -> u16;
            apply_cheat_capacities(enable: i32);
            unlock_cheat(cheat: Cheat);
            set_cheat_active(cheat: Cheat, on: i32);
            code_chamber_hit(hit: MarkerId);
        }
    }

    impl ChamberServices for World {
        fn chamber(&mut self, _: ActorIndex) -> &mut CodeChamber {
            &mut self.chamber
        }
        fn chamber_tables(&self) -> Arc<ChamberTables> {
            Arc::clone(&self.tables)
        }
        fn frame_time(&self) -> &FrameTime {
            &self.time
        }
        fn play_sound(&mut self, sound: i32) {
            self.log.push(format!("sound {sound}"));
        }
        fn say(&mut self, _: MarkerId, text: u32, options: u32, _: Option<&Vec3>, voice: i32) {
            self.log.push(format!("say {text:#x}"));
            self.says.push((text, options, voice));
        }
        fn main_player(&mut self) -> PlayerSlot {
            PlayerSlot(0)
        }
        fn start_state(&mut self, _: ActorIndex, state: ChamberState) {
            self.log.push(format!("state {}", state.number()));
        }
        fn ability_learned(&mut self, _: AbilityId) -> bool {
            true
        }
        fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
            self.player_at
        }
        fn player_has_transformation_in(&mut self, _: PlayerSlot, _: TransformationMask) -> bool {
            true
        }
        fn player_is_noticeable(&mut self, _: PlayerSlot) -> bool {
            true
        }
        fn player_is_stable(&mut self, _: PlayerSlot) -> bool {
            true
        }
        fn player_attack_kind(&mut self, _: PlayerSlot) -> AttackKind {
            AttackKind(0)
        }
        fn drone_reset(&mut self, _: PlayerSlot) {
            self.log.push("drone reset".into());
        }
        fn drone_set_arrival(&mut self, _: PlayerSlot, _: MarkerId) {
            self.log.push("drone arrival".into());
        }
        fn drone_walk_to(&mut self, _: PlayerSlot, _: &Vec3, speed: f32) {
            self.log.push(format!("drone walk {speed}"));
        }
        fn drone_set_rest_on_arrival(&mut self, _: PlayerSlot, value: i32) {
            self.log.push(format!("drone rest {value}"));
        }
        fn set_input_frozen(&mut self, _: PlayerSlot, frozen: bool) {
            self.log.push(format!("frozen {frozen}"));
        }
        fn progress_flag(&mut self, _: GameFlag) -> bool {
            true
        }
        fn frontend_entry_unlocked(&mut self, _: i32) -> bool {
            false
        }
        fn unlock_frontend_entry(&mut self, entry: i32) {
            self.log.push(format!("entry {entry}"));
        }
        unreached! {
            allocate_chamber(actor: ActorIndex);
            actor_of_marker(marker: MarkerId) -> ActorIndex;
            find_chamber() -> Option<ActorIndex>;
            set_progress_flag(flag: GameFlag);
            subgame_init(actor: ActorIndex);
            subgame_configure(actor: ActorIndex);
            subgame_enter(actor: ActorIndex);
            subgame_resume(actor: ActorIndex);
            player_movement_class(player: PlayerSlot) -> MovementClass;
            noticeable_player_within(centre: &Vec3, radius: i32) -> bool;
            set_egg_mode(player: PlayerSlot, mode: i32);
            send_player_interrupt(player: PlayerSlot, interrupt: i32, point: &Vec3);
            running_dialog() -> i32;
            map_point(index: i32) -> Vec3;
            hit_position(hit: MarkerId) -> Vec3;
            first_layer_mesh_groups() -> Option<MeshGroupsRef>;
            register_letter_tint(groups: MeshGroupsRef, letter: i32, marker: MarkerId);
        }
    }

    fn cell(letter: u8) -> CodeChamberCell {
        CodeChamberCell { letter, glow: 5 }
    }

    #[test]
    fn the_descriptor_names_its_id_and_hooks() {
        let info = kind_entry::<World>();
        assert_eq!(info.actor_id, CODE_CHAMBER);
        assert!(
            info.update.is_some_and(|hook| std::ptr::fn_addr_eq(
                hook,
                update::<World> as ActorHook<World>
            ))
        );
        assert!(info.first_update.is_some_and(|hook| std::ptr::fn_addr_eq(
            hook,
            first_update::<World> as ActorHook<World>
        )));
        assert!(info.on_message.is_some_and(|hook| std::ptr::fn_addr_eq(
            hook,
            on_message::<World> as MessageHook<World>
        )));
        assert!(info.draw.is_none());
    }

    #[test]
    fn the_states_keep_their_numbers() {
        for number in 1..=5 {
            let state = ChamberState::from_number(number).expect("a state");
            assert_eq!(u32::from(state.number()), number);
        }
        assert_eq!(ChamberState::from_number(0), None);
        assert_eq!(ChamberState::from_number(6), None);
    }

    #[test]
    fn a_dark_glow_rises_and_a_fading_one_rises_from_where_it_was() {
        let mut dark = CodeChamberGlow {
            timer: 0.5,
            ..CodeChamberGlow::default()
        };
        dark.light();
        assert_eq!(
            (dark.state, dark.timer),
            (CodeChamberGlowState::RISING, 0.0)
        );
        let mut fading = CodeChamberGlow {
            timer: 0.3,
            state: CodeChamberGlowState::FADING,
            ..CodeChamberGlow::default()
        };
        fading.light();
        assert_eq!(fading.state, CodeChamberGlowState::RISING);
        assert!((fading.timer - 0.1).abs() < 1e-6);
        let mut lit = CodeChamberGlow {
            timer: 0.4,
            state: CodeChamberGlowState::LIT,
            ..CodeChamberGlow::default()
        };
        lit.light();
        assert_eq!((lit.state, lit.timer), (CodeChamberGlowState::LIT, 0.4));
    }

    #[test]
    fn a_lit_glow_fades_and_a_rising_one_goes_out() {
        let mut chamber = CodeChamber::new(0);
        chamber.glows[0].state = CodeChamberGlowState::LIT;
        chamber.glows[0].timer = 0.7;
        chamber.glows[1].state = CodeChamberGlowState::RISING;
        chamber.glows[1].timer = 0.1;
        // The glow bug: the fraction times 0.6 is stored into the state and truncates to 0.
        chamber.glows[2].state = CodeChamberGlowState::RISING;
        chamber.glows[2].timer = 0.7;
        chamber.fade_glows();
        assert_eq!(
            (chamber.glows[0].state, chamber.glows[0].timer),
            (CodeChamberGlowState::FADING, 0.0)
        );
        assert_eq!(chamber.glows[1].state, CodeChamberGlowState::OFF);
        assert_eq!(chamber.glows[2].state, CodeChamberGlowState(-1));
    }

    #[test]
    fn the_resets_start_the_right_codes_over() {
        let world = World::new();
        let rows = &world.tables.rows;
        let mut chamber = CodeChamber::new(3);
        chamber.progress = vec![1, 1, 1];
        chamber.reversed = true;
        chamber.reset_reversed(rows);
        assert_eq!(chamber.progress, [0, 1, 0]);
        assert!(!chamber.reversed);
        chamber.progress = vec![1, 1, 1];
        chamber.reset_plain(rows);
        assert_eq!(chamber.progress, [0, 0, 1]);
        chamber.reset_codes();
        assert_eq!(chamber.progress, [0, 0, 0]);
    }

    #[test]
    fn a_code_advances_on_its_letters_and_finishes() {
        let mut world = World::new();
        assert!(!enter_letter(&mut world, ACTOR, cell(b'C')));
        assert_eq!(world.chamber.progress, [0, 1, 0]);
        assert_eq!(world.chamber.glows[4].state, CodeChamberGlowState::RISING);
        assert_eq!(world.log, ["sound 14"]);
        world.log.clear();
        assert!(enter_letter(&mut world, ACTOR, cell(b'D')));
        assert_eq!(world.chamber.progress, [0, 0, 0]);
        assert_eq!(
            world.log,
            [
                "sound 16",
                "toggle 3",
                "say 0x115b",
                "say 0x1234",
                "frozen true"
            ]
        );
        assert_eq!(
            world.says,
            [(0x115b, OPTIONS_SHORT, 0), (0x1234, OPTIONS_SHORT, 0)]
        );
    }

    #[test]
    fn the_player_exactly_at_the_aim_distance_is_locked_in() {
        let mut world = World::new();
        world.player_at = Vec3 {
            x: AIM_DISTANCE,
            ..Vec3::default()
        };
        let player = world.main_player();
        let position = world.player_at;
        wait_for_player(&mut world, ACTOR, player, &position);
        assert_eq!(
            world.log,
            [
                "drone reset",
                "drone arrival",
                "drone walk 0.6",
                "drone rest 0",
                "frozen true",
                "state 2"
            ]
        );
        assert!(world.chamber.aiming);
        world.log.clear();
        world.player_at.x = AIM_DISTANCE + 0.5;
        let position = world.player_at;
        wait_for_player(&mut world, ACTOR, player, &position);
        assert!(world.log.is_empty());
        assert!(!world.chamber.aiming);
    }

    #[test]
    fn a_fresh_block_is_all_zero() {
        let chamber = CodeChamber::new(3);
        assert!(!chamber.aiming);
        assert!(!chamber.reversed);
        assert_eq!(chamber.progress, [0, 0, 0]);
        assert_eq!(chamber.subgame, CodeChamberSubGameBlock::default());
        assert!(
            chamber
                .glows
                .iter()
                .all(|glow| *glow == CodeChamberGlow::default())
        );
    }

    #[test]
    fn the_reversing_code_switches_the_reversed_codes_on() {
        let mut world = World::new();
        assert!(!enter_letter(&mut world, ACTOR, cell(b'A')));
        assert!(!enter_letter(&mut world, ACTOR, cell(b'B')));
        assert!(world.chamber.reversed);
        assert_eq!(world.log, ["sound 14", "sound 14"]);
    }

    #[test]
    fn a_wrong_letter_starts_everything_over() {
        let mut world = World::new();
        world.chamber.progress = vec![1, 1, 0];
        assert!(!enter_letter(&mut world, ACTOR, cell(b'Z')));
        assert_eq!(world.chamber.progress, [0, 0, 0]);
        assert_eq!(world.log, ["sound 15"]);
    }

    #[test]
    fn a_code_is_left_out_by_what_it_asks_of_the_game() {
        let mut world = World::new();
        let unlock_all = CodeRow {
            action: CodeAction::UnlockAll,
            ..CodeRow::default()
        };
        assert!(code_unavailable(&mut world, &unlock_all));
        let entry = CodeRow {
            action: CodeAction::UnlockEntry,
            ..CodeRow::default()
        };
        assert!(!code_unavailable(&mut world, &entry));
        assert!(!code_unavailable(&mut world, &CodeRow::default()));
    }

    #[test]
    fn a_glow_without_a_number_stops() {
        let mut world = World::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            enter_letter(
                &mut world,
                ACTOR,
                CodeChamberCell {
                    letter: b'C',
                    glow: 27,
                },
            )
        }));
        assert!(result.is_err());
    }
}
