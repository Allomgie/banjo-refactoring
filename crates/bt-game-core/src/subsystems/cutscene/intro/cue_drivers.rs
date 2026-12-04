//! `subsystems::cutscene::intro::cue_drivers` (TUs `in/drv_audio.c`, `in/drv_fx.c`, `in/drv_lights.c`, overlays
//! `indrv_audio`, `indrv_fx`, `indrv_lights`): the cue actions that make the effects of an animation's cue
//! script ([`super::anim_cues`]). A sound cue ([`cue_audio`]) plays every ROM row with the cue's id at a bone
//! point, at the actor or without a position (quieter when the camera looks away); an effect cue
//! ([`cue_fx`]) spawns a particle script's particles at a bone point or at the actor; a light command
//! ([`cue_lights`]) fades, sets, switches, sizes or moves a scene light.
//!
//! # What is ported
//!
//! The 6 functions of the three TUs (`l2/anim_cues.md` C70 to C75): the sound cue with its two helpers
//! ([`cue_audio`], [`play_cue_sound`], [`play_flat_cue_sound`]), the effect cue with its helper ([`cue_fx`],
//! [`spawn_cue_fx`]) and the light command ([`cue_lights`]).
//!
//! # Equivalence decisions
//!
//! - **The tables**: the rows of sound cues (`D_808014A4`, 181 rows) and the base sound script (`D_80801478`)
//!   are ROM data read through [`CueAudioServices`]; the effect cue's table of 31 cases (a count and a particle
//!   script by symbol) is code ([`FxCue::row`]), as the original's `switch`.
//! - **The services** are narrow traits with one method per original callee ([`CuePoints`],
//!   [`CueAudioServices`], [`CueFxServices`], [`CueLightServices`]); the concrete world forwards each.
//! - **The marker's points**: the original reads the marker word as a pointer (the actor's position, the bone
//!   points); the port's [`CuePoints`] methods read them for a [`MarkerId`].
//! - **The result register** of `indrv_fx_entrypoint_0` (declared `int` without a return) is not ported.
//! - **The glitch**: a sound cue without a main player reads the word before the roster in the original
//!   (P1-21); the port does not panic: the concrete world's `main_player_camera` stands for that read.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::progress::GameFlag;
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::Vec3;

use crate::subsystems::camera::CameraRef;

/// The number of rows of the sound cue table (`D_808014A4`).
const SOUND_CUE_ROWS: usize = 181;

/// T18. Where a sound cue plays (the third word of `indrv_audio_entrypoint_0`): the special values below, else a
/// bone of the marker's model (O2: not closed).
/// Declared by `l2/anim_seq` because its cue actions hold one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioTarget(pub i32);

impl AudioTarget {
    /// Without a position, at full volume (`func_808000BC`).
    pub const FLAT: Self = Self(-2);
    /// At the marker's actor, when its points are valid.
    pub const IF_POINTS_VALID: Self = Self(-3);
    /// At the marker's actor, when the game flag 0xE is set.
    pub const IF_FLAG_E: Self = Self(-4);
    /// At the marker's actor.
    pub const POSITION: Self = Self(-1);
}

/// The game flag [`AudioTarget::IF_FLAG_E`] tests.
const SOUND_FLAG: GameFlag = GameFlag(0xE);

/// A sound script of the overlay's data as the row holds it: the original's pointer word, resolved by the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundScript(pub u32);

/// T19. A row of the table of sound cues (`D_808014A4`, 8 bytes): the cue id and the script it plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioCueRow {
    /// +0: the cue id.
    pub cue: u16,
    /// +4: the script.
    pub script: SoundScript,
}

/// T20. An effect cue: 0 to 30 a row of the code table ([`FxCue::row`]); others nothing.
/// Declared by `l2/anim_seq` because its cue actions hold one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FxCue(pub u32);

/// A row of the effect cue table: how many particles and which particle script (by symbol of the overlay's
/// data).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FxRow {
    /// The number of particles.
    pub count: i32,
    /// The overlay symbol of the particle script.
    pub script: &'static str,
}

impl FxCue {
    /// The row of the cue (the original's `switch`, 31 cases), `None` for a cue past the last.
    pub fn row(self) -> Option<FxRow> {
        let (count, script) = match self.0 {
            0 => (2, "D_808005B0_indrv_fx"),
            1 => (5, "D_80800608_indrv_fx"),
            2 => (5, "D_80800648_indrv_fx"),
            3 => (1, "D_80800684_indrv_fx"),
            4 => (4, "D_808006E4_indrv_fx"),
            5 => (1, "D_80800720_indrv_fx"),
            6 => (3, "D_808007E0_indrv_fx"),
            7 => (6, "D_80800818_indrv_fx"),
            8 => (32, "D_80800870_indrv_fx"),
            9 => (1, "D_808008C0_indrv_fx"),
            10 => (1, "D_80800780_indrv_fx"),
            11 => (1, "D_80800920_indrv_fx"),
            12 => (1, "D_80800964_indrv_fx"),
            13 => (1, "D_808009A8_indrv_fx"),
            14 => (2, "D_808009F4_indrv_fx"),
            15 => (2, "D_80800A4C_indrv_fx"),
            16 => (3, "D_80800AA4_indrv_fx"),
            17 => (1, "D_80800AFC_indrv_fx"),
            18 => (1, "D_80800B2C_indrv_fx"),
            19 => (1, "D_80800B5C_indrv_fx"),
            20 => (30, "D_80800BA0_indrv_fx"),
            21 => (6, "D_80800BE8_indrv_fx"),
            22 => (1, "D_80800C3C_indrv_fx"),
            23 => (1, "D_80800CA4_indrv_fx"),
            24 => (32, "D_80800CF0_indrv_fx"),
            25 => (1, "D_80800D30_indrv_fx"),
            26 => (32, "D_80800D6C_indrv_fx"),
            27 => (32, "D_80800DBC_indrv_fx"),
            28 => (32, "D_80800E0C_indrv_fx"),
            29 => (32, "D_80800E5C_indrv_fx"),
            30 => (32, "D_80800EAC_indrv_fx"),
            _ => return None,
        };
        Some(FxRow { count, script })
    }
}

/// T21. A light command: the light in the high half, the operation in the low half.
/// Declared by `l2/anim_seq` because its cue actions hold one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightCommand(pub u32);

/// T22. What a light command does (the low half of the command, closed: 0 to 6; anything else does nothing).
/// The argument words' meaning depends on it (O3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightOp {
    /// 0: fade to the colour in the argument's top three bytes, at a rate of `extra / 256`.
    FadeColour,
    /// 1: switch the light on.
    On,
    /// 2: switch the light off.
    Off,
    /// 3: fade the radii (`extra`'s low half, the argument's low half) at a rate of `extra / 256`.
    FadeRadii,
    /// 4: set the radii (the same pair).
    SetRadii,
    /// 5: set the colour.
    SetColour,
    /// 6: move the light to the marker (the argument) or to its bone `extra`.
    MoveTo,
    /// Any other operation.
    Other,
}

impl LightCommand {
    /// The light's index (the high half).
    pub fn light(self) -> u32 {
        (self.0 & 0xFFFF_0000) >> 16
    }

    /// The operation (the low half).
    pub fn op(self) -> LightOp {
        match self.0 & 0xFFFF {
            0 => LightOp::FadeColour,
            1 => LightOp::On,
            2 => LightOp::Off,
            3 => LightOp::FadeRadii,
            4 => LightOp::SetRadii,
            5 => LightOp::SetColour,
            6 => LightOp::MoveTo,
            _ => LightOp::Other,
        }
    }
}

/// The points of a cue marker, one method per read of the original.
pub trait CuePoints {
    /// `func_80106790`: the actor a marker belongs to.
    fn marker_actor(&mut self, marker: MarkerId) -> ActorIndex;
    /// The actor's activity bit 12 (`unk7C_12`): whether its points are valid.
    fn points_valid(&mut self, actor: ActorIndex) -> bool;
    /// The actor's position.
    fn actor_position(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_800DBEFC`: the point of a bone of the marker's model.
    fn bone_point(&mut self, marker: MarkerId, bone: i32) -> Vec3;
    /// `func_800EE88C`: the position of the marker's prop.
    fn prop_position(&mut self, marker: MarkerId) -> Vec3;
}

/// What the sound cues ask of the rest of the game, one method per original callee.
pub trait CueAudioServices {
    /// Row `index` of the table of sound cues (`D_808014A4`).
    fn sound_cue_row(&mut self, index: usize) -> AudioCueRow;
    /// The base sound script (`D_80801478`).
    fn base_sound_script(&mut self) -> SoundScript;
    /// `func_800C4350`: runs a sound script on a source (a new one for [`SourceId::NONE`]), positional with a
    /// position; returns the source.
    fn run_sound_script(
        &mut self,
        source: SourceId,
        position: Option<&Vec3>,
        script: SoundScript,
    ) -> SourceId;
    /// `func_8008FFE8`: the main player's camera. Without a main player the original's read is unchecked
    /// (P1-21); the concrete world does not panic.
    fn main_player_camera(&mut self) -> CameraRef;
    /// `func_8010FFB0`: the camera's position and rotation.
    fn camera_pose(&mut self, camera: CameraRef) -> (Vec3, Vec3);
    /// `func_800F1DF4`: the yaw from the first point to the second.
    fn yaw_between_points(&mut self, from: &Vec3, to: &Vec3) -> f32;
    /// `func_800F20BC`: whether the angle `to` is within `tolerance` degrees of the angle `from`.
    fn is_angle_within(&mut self, to: f32, from: f32, tolerance: f32) -> bool;
    /// `func_800C3AE0`: scales the volume of a source.
    fn scale_source_volume(&mut self, source: SourceId, scale: f32);
    /// `func_800C3BDC`: starts a source's voice.
    fn play_source(&mut self, source: SourceId);
    /// `func_800DA298`: a game flag.
    fn game_flag(&mut self, flag: GameFlag) -> bool;
}

/// What the effect cues ask of the rest of the game.
pub trait CueFxServices {
    /// `func_800BBCB8`: creates an emitter at the position (it is also the script's point), runs the particle
    /// script of the overlay's data (by symbol) on it and spawns `count` particles.
    fn spawn_particles(&mut self, position: &Vec3, scale: f32, count: i32, script: &'static str);
}

/// What the light commands ask of the rest of the game.
pub trait CueLightServices {
    /// `_sulights_entrypoint_1`: fades a light to a colour at a rate.
    fn fade_light_colour(&mut self, light: u32, colour: [u8; 3], rate: f32);
    /// `func_800C8E84`: sets a light's colour.
    fn set_light_colour(&mut self, light: u32, colour: [u8; 3]);
    /// `func_800C8FE0`: switches a light on or off.
    fn set_light_lit(&mut self, light: u32, lit: bool);
    /// `_sulights_entrypoint_3`: fades a light's radii at a rate.
    fn fade_light_radii(&mut self, light: u32, radii: [f32; 2], rate: f32);
    /// `func_800C8D4C`: sets a light's radii.
    fn set_light_radii(&mut self, light: u32, radii: [f32; 2]);
    /// `func_800C8CB8`: moves a light.
    fn set_light_position(&mut self, light: u32, position: &Vec3);
}

/// Plays a sound script at a point (`func_80800000_indrv_audio`): the point is the marker's bone `bone`, or, for a
/// negative bone, the marker's prop. A source runs the base script, then the script; the source's volume is
/// quartered when the main camera does not look within 50 degrees of the point; then it plays.
#[doc(alias = "func_80800000_indrv_audio")]
pub fn play_cue_sound<W: CuePoints + CueAudioServices>(
    world: &mut W,
    marker: MarkerId,
    bone: i32,
    script: SoundScript,
) {
    let position = if bone >= 0 {
        world.bone_point(marker, bone)
    } else {
        world.prop_position(marker)
    };
    let base = world.base_sound_script();
    let source = world.run_sound_script(SourceId::NONE, Some(&position), base);
    world.run_sound_script(source, Some(&position), script);
    let camera = world.main_player_camera();
    let (camera_position, rotation) = world.camera_pose(camera);
    let yaw = world.yaw_between_points(&position, &camera_position);
    if !world.is_angle_within(rotation.y, yaw, 50.0) {
        world.scale_source_volume(source, 0.25);
    }
    world.play_source(source);
}

/// Plays a sound script without a position (`func_808000BC_indrv_audio`; the first word is unread).
#[doc(alias = "func_808000BC_indrv_audio")]
pub fn play_flat_cue_sound<W: CueAudioServices>(world: &mut W, script: SoundScript) {
    let base = world.base_sound_script();
    let source = world.run_sound_script(SourceId::NONE, None, base);
    world.run_sound_script(source, None, script);
    world.play_source(source);
}

/// An event action: plays every row of the sound cue table with the cue's id, in order (`indrv_audio_entrypoint_0`).
/// The row plays at the target: [`AudioTarget::IF_POINTS_VALID`] at the marker's prop when the actor's points are
/// valid, [`AudioTarget::FLAT`] without a position, [`AudioTarget::IF_FLAG_E`] at the prop when the flag is set,
/// any other target at the marker's bone of that number.
#[doc(alias = "indrv_audio_entrypoint_0")]
#[doc(alias = "_indrv_audio_entrypoint_0")]
pub fn cue_audio<W: CuePoints + CueAudioServices>(
    world: &mut W,
    marker: MarkerId,
    cue: i32,
    target: AudioTarget,
) {
    for index in 0..SOUND_CUE_ROWS {
        let row = world.sound_cue_row(index);
        if cue != i32::from(row.cue) {
            continue;
        }
        match target {
            AudioTarget::IF_POINTS_VALID => {
                let actor = world.marker_actor(marker);
                if world.points_valid(actor) {
                    play_cue_sound(world, marker, -2, row.script);
                }
            }
            AudioTarget::FLAT => play_flat_cue_sound(world, row.script),
            AudioTarget::IF_FLAG_E => {
                if world.game_flag(SOUND_FLAG) {
                    play_cue_sound(world, marker, -1, row.script);
                }
            }
            AudioTarget(bone) => play_cue_sound(world, marker, bone, row.script),
        }
    }
}

/// Spawns a particle script's particles at the marker's bone, or at its prop for the bone -1
/// (`func_80800000_indrv_fx`): nothing when the actor's points are not valid and the bone is not -1.
#[doc(alias = "func_80800000_indrv_fx")]
pub fn spawn_cue_fx<W: CuePoints + CueFxServices>(
    world: &mut W,
    marker: MarkerId,
    bone: i32,
    scale: f32,
    count: i32,
    script: &'static str,
) {
    let actor = world.marker_actor(marker);
    if world.points_valid(actor) || bone == -1 {
        let position = if bone != -1 {
            world.bone_point(marker, bone)
        } else {
            world.prop_position(marker)
        };
        world.spawn_particles(&position, scale, count, script);
    }
}

/// An event action: spawns the particles of the effect cue (`indrv_fx_entrypoint_0`), nothing for a cue past 30.
#[doc(alias = "indrv_fx_entrypoint_0")]
#[doc(alias = "_indrv_fx_entrypoint_0")]
pub fn cue_fx<W: CuePoints + CueFxServices>(world: &mut W, marker: MarkerId, fx: FxCue, bone: i32) {
    if let Some(row) = fx.row() {
        spawn_cue_fx(world, marker, bone, 1.0, row.count, row.script);
    }
}

/// The colour bytes of a light argument: its top three bytes.
fn colour_bytes(argument: i32) -> [u8; 3] {
    let word = argument as u32;
    [(word >> 24) as u8, (word >> 16) as u8, (word >> 8) as u8]
}

/// An event action: a light command (`indrv_lights_entrypoint_0`; the light is the command's high half). The
/// `argument` holds the colour (operations 0 and 5), a radius (3 and 4) or the marker (6); `extra` the rate
/// times 256 (0 and 3), the other radius (3 and 4) or the bone (6; -1 for the actor itself).
#[doc(alias = "indrv_lights_entrypoint_0")]
#[doc(alias = "_indrv_lights_entrypoint_0")]
pub fn cue_lights<W: CuePoints + CueLightServices>(
    world: &mut W,
    command: LightCommand,
    argument: i32,
    extra: i32,
) {
    let light = command.light();
    match command.op() {
        LightOp::FadeColour => {
            world.fade_light_colour(light, colour_bytes(argument), extra as f32 * 0.003_906_25);
        }
        LightOp::SetColour => world.set_light_colour(light, colour_bytes(argument)),
        LightOp::On => world.set_light_lit(light, true),
        LightOp::Off => world.set_light_lit(light, false),
        LightOp::FadeRadii => {
            let radii = [
                (extra as u32 & 0xFFFF) as f32,
                (argument as u32 & 0xFFFF) as f32,
            ];
            world.fade_light_radii(light, radii, extra as f32 * 0.003_906_25);
        }
        LightOp::SetRadii => {
            let radii = [
                (extra as u32 & 0xFFFF) as f32,
                (argument as u32 & 0xFFFF) as f32,
            ];
            world.set_light_radii(light, radii);
        }
        LightOp::MoveTo => {
            let marker = MarkerId(argument as u8);
            let actor = world.marker_actor(marker);
            if !world.points_valid(actor) || extra == -1 {
                let position = world.actor_position(actor);
                world.set_light_position(light, &position);
            } else {
                let position = world.bone_point(marker, extra);
                world.set_light_position(light, &position);
            }
        }
        LightOp::Other => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world that logs the service calls as text (made-up values).
    struct Log {
        calls: Vec<String>,
        rows: Vec<AudioCueRow>,
        valid: bool,
        flag: bool,
        /// The camera's rotation (the pitch word `y` is the one the cue tests).
        camera_yaw: f32,
        camera_position: Vec3,
        /// What the yaw to the camera is.
        yaw_to: f32,
    }

    impl Log {
        fn new() -> Self {
            Self {
                calls: Vec::new(),
                rows: Vec::new(),
                valid: true,
                flag: true,
                camera_yaw: 90.0,
                camera_position: Vec3 {
                    x: 0.0,
                    y: 0.0,
                    z: 100.0,
                },
                yaw_to: 90.0,
            }
        }
    }

    fn at(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    fn show(v: &Vec3) -> String {
        format!("({} {} {})", v.x, v.y, v.z)
    }

    impl CuePoints for Log {
        fn marker_actor(&mut self, marker: MarkerId) -> ActorIndex {
            self.calls.push(format!("actor {}", marker.0));
            ActorIndex(usize::from(marker.0))
        }
        fn points_valid(&mut self, _: ActorIndex) -> bool {
            self.valid
        }
        fn actor_position(&mut self, actor: ActorIndex) -> Vec3 {
            self.calls.push(format!("actor_position {}", actor.0));
            at(1.0, 2.0, 3.0)
        }
        fn bone_point(&mut self, marker: MarkerId, bone: i32) -> Vec3 {
            self.calls.push(format!("bone {} {bone}", marker.0));
            at(10.0, 20.0, 30.0)
        }
        fn prop_position(&mut self, marker: MarkerId) -> Vec3 {
            self.calls.push(format!("prop {}", marker.0));
            at(0.0, 0.0, 0.0)
        }
    }

    impl CueAudioServices for Log {
        fn sound_cue_row(&mut self, index: usize) -> AudioCueRow {
            self.rows.get(index).copied().unwrap_or(AudioCueRow {
                cue: 0xFFFF,
                script: SoundScript(0),
            })
        }
        fn base_sound_script(&mut self) -> SoundScript {
            SoundScript(0xBA5E)
        }
        fn run_sound_script(
            &mut self,
            source: SourceId,
            position: Option<&Vec3>,
            script: SoundScript,
        ) -> SourceId {
            self.calls.push(format!(
                "run {} {} {:#x}",
                source.0,
                position.map_or("none".to_string(), show),
                script.0
            ));
            SourceId(5)
        }
        fn main_player_camera(&mut self) -> CameraRef {
            self.calls.push("camera".into());
            CameraRef(0)
        }
        fn camera_pose(&mut self, _: CameraRef) -> (Vec3, Vec3) {
            (self.camera_position, at(0.0, self.camera_yaw, 0.0))
        }
        fn yaw_between_points(&mut self, from: &Vec3, to: &Vec3) -> f32 {
            self.calls.push(format!("yaw {} {}", show(from), show(to)));
            self.yaw_to
        }
        fn is_angle_within(&mut self, to: f32, from: f32, tolerance: f32) -> bool {
            self.calls.push(format!("within {to} {from} {tolerance}"));
            (to - from).abs() < tolerance
        }
        fn scale_source_volume(&mut self, source: SourceId, scale: f32) {
            self.calls.push(format!("scale {} {scale}", source.0));
        }
        fn play_source(&mut self, source: SourceId) {
            self.calls.push(format!("play {}", source.0));
        }
        fn game_flag(&mut self, flag: GameFlag) -> bool {
            self.calls.push(format!("flag {:#x}", flag.0));
            self.flag
        }
    }

    impl CueFxServices for Log {
        fn spawn_particles(
            &mut self,
            position: &Vec3,
            scale: f32,
            count: i32,
            script: &'static str,
        ) {
            self.calls.push(format!(
                "particles {} {scale} {count} {script}",
                show(position)
            ));
        }
    }

    impl CueLightServices for Log {
        fn fade_light_colour(&mut self, light: u32, colour: [u8; 3], rate: f32) {
            self.calls
                .push(format!("fade_colour {light} {colour:?} {rate}"));
        }
        fn set_light_colour(&mut self, light: u32, colour: [u8; 3]) {
            self.calls.push(format!("colour {light} {colour:?}"));
        }
        fn set_light_lit(&mut self, light: u32, lit: bool) {
            self.calls.push(format!("lit {light} {lit}"));
        }
        fn fade_light_radii(&mut self, light: u32, radii: [f32; 2], rate: f32) {
            self.calls
                .push(format!("fade_radii {light} {radii:?} {rate}"));
        }
        fn set_light_radii(&mut self, light: u32, radii: [f32; 2]) {
            self.calls.push(format!("radii {light} {radii:?}"));
        }
        fn set_light_position(&mut self, light: u32, position: &Vec3) {
            self.calls.push(format!("move {light} {}", show(position)));
        }
    }

    #[test]
    fn the_audio_targets_have_the_plans_values() {
        assert_eq!(AudioTarget::FLAT.0, -2);
        assert_eq!(AudioTarget::IF_POINTS_VALID.0, -3);
        assert_eq!(AudioTarget::IF_FLAG_E.0, -4);
        assert_eq!(AudioTarget::POSITION.0, -1);
    }

    #[test]
    fn a_light_command_has_the_light_above_and_the_operation_below() {
        let command = LightCommand(0x0007_0003);
        assert_eq!(command.light(), 7);
        assert_eq!(command.op(), LightOp::FadeRadii);
        let ops: Vec<LightOp> = (0..=7).map(|op| LightCommand(op).op()).collect();
        assert_eq!(
            ops,
            [
                LightOp::FadeColour,
                LightOp::On,
                LightOp::Off,
                LightOp::FadeRadii,
                LightOp::SetRadii,
                LightOp::SetColour,
                LightOp::MoveTo,
                LightOp::Other
            ]
        );
        assert_eq!(LightCommand(0x0001_0007).op(), LightOp::Other);
        assert_eq!(
            LightCommand(0x0001_0100).op(),
            LightOp::Other,
            "the whole low half selects"
        );
        assert_eq!(LightCommand(0x0001_0106).op(), LightOp::Other);
        assert_eq!(LightCommand(0xFFFF_0000).light(), 0xFFFF);
    }

    #[test]
    fn the_effect_table_has_31_rows() {
        assert!((0..31).all(|n| FxCue(n).row().is_some()));
        assert_eq!(FxCue(31).row(), None);
        assert_eq!(FxCue(u32::MAX).row(), None);
        let mut scripts: Vec<&str> = (0..31).map(|n| FxCue(n).row().unwrap().script).collect();
        scripts.sort_unstable();
        scripts.dedup();
        assert_eq!(scripts.len(), 31, "every row has a script of its own");
    }

    #[test]
    fn an_effect_cue_spawns_at_the_bone_or_the_prop() {
        let mut world = Log::new();
        let row = FxCue(30).row().unwrap();
        cue_fx(&mut world, MarkerId(2), FxCue(30), 5);
        assert_eq!(
            world.calls,
            [
                "actor 2".to_string(),
                "bone 2 5".to_string(),
                format!("particles (10 20 30) 1 {} {}", row.count, row.script)
            ]
        );
        world.calls.clear();
        cue_fx(&mut world, MarkerId(2), FxCue(0), -1);
        assert_eq!(world.calls[1], "prop 2");
        world.calls.clear();
        cue_fx(&mut world, MarkerId(2), FxCue(31), 5);
        assert!(world.calls.is_empty(), "a cue past 30 does nothing");
    }

    #[test]
    fn an_effect_cue_needs_valid_points_unless_the_bone_is_minus_1() {
        let mut world = Log::new();
        world.valid = false;
        cue_fx(&mut world, MarkerId(2), FxCue(1), 5);
        assert_eq!(world.calls, ["actor 2"]);
        world.calls.clear();
        cue_fx(&mut world, MarkerId(2), FxCue(1), -1);
        assert_eq!(world.calls.len(), 3);
        assert_eq!(world.calls[1], "prop 2");
        world.calls.clear();
        world.valid = true;
        cue_fx(&mut world, MarkerId(2), FxCue(1), 0);
        assert_eq!(world.calls[1], "bone 2 0", "bone 0 is a bone");
        world.calls.clear();
        cue_fx(&mut world, MarkerId(2), FxCue(1), -2);
        assert_eq!(world.calls[1], "bone 2 -2", "only -1 is the prop");
    }

    #[test]
    fn a_sound_cue_runs_the_base_script_then_the_script_and_plays() {
        let mut world = Log::new();
        play_cue_sound(&mut world, MarkerId(4), 3, SoundScript(0x77));
        assert_eq!(
            world.calls,
            [
                "bone 4 3",
                "run 0 (10 20 30) 0xba5e",
                "run 5 (10 20 30) 0x77",
                "camera",
                "yaw (10 20 30) (0 0 100)",
                "within 90 90 50",
                "play 5"
            ]
        );
    }

    #[test]
    fn a_sound_cue_with_a_negative_bone_plays_at_the_prop() {
        let mut world = Log::new();
        play_cue_sound(&mut world, MarkerId(4), -1, SoundScript(0x77));
        assert_eq!(world.calls[0], "prop 4");
        world.calls.clear();
        play_cue_sound(&mut world, MarkerId(4), 0, SoundScript(0x77));
        assert_eq!(world.calls[0], "bone 4 0", "bone 0 is a bone");
    }

    #[test]
    fn a_sound_is_quieter_when_the_camera_looks_more_than_50_degrees_away() {
        let mut world = Log::new();
        let play = |world: &mut Log, yaw: f32| {
            world.calls.clear();
            world.camera_yaw = yaw;
            play_cue_sound(world, MarkerId(1), -1, SoundScript(1));
            world.calls.iter().any(|c| c.starts_with("scale"))
        };
        assert!(!play(&mut world, 90.0));
        assert!(!play(&mut world, 139.0));
        assert!(!play(&mut world, 41.0));
        assert!(play(&mut world, 141.0));
        assert!(play(&mut world, 39.0));
        assert!(play(&mut world, 270.0));
        // The angle test gets the camera's yaw, the yaw to the camera and 50; the points are the sound's and the
        // camera's, in that order.
        assert_eq!(
            world.calls[4..7],
            [
                "yaw (0 0 0) (0 0 100)".to_string(),
                "within 270 90 50".to_string(),
                "scale 5 0.25".to_string()
            ]
        );
        assert_eq!(world.calls[7], "play 5", "the source plays after the scale");
    }

    #[test]
    fn a_flat_sound_has_no_position_and_no_camera() {
        let mut world = Log::new();
        play_flat_cue_sound(&mut world, SoundScript(0x77));
        assert_eq!(
            world.calls,
            ["run 0 none 0xba5e", "run 5 none 0x77", "play 5"]
        );
    }

    fn rows(cues: &[u16]) -> Vec<AudioCueRow> {
        cues.iter()
            .enumerate()
            .map(|(n, cue)| AudioCueRow {
                cue: *cue,
                script: SoundScript(0x100 + n as u32),
            })
            .collect()
    }

    #[test]
    fn a_sound_cue_plays_every_row_with_its_id_in_order() {
        let mut world = Log::new();
        world.rows = rows(&[7, 8, 7, 9]);
        cue_audio(&mut world, MarkerId(1), 7, AudioTarget(2));
        let scripts: Vec<&String> = world
            .calls
            .iter()
            .filter(|c| c.starts_with("run 5"))
            .collect();
        assert_eq!(scripts.len(), 2);
        assert!(scripts[0].ends_with("0x100"));
        assert!(scripts[1].ends_with("0x102"));
        world.calls.clear();
        cue_audio(&mut world, MarkerId(1), 6, AudioTarget(2));
        assert!(world.calls.is_empty(), "no row has the id");
    }

    #[test]
    fn a_sound_cue_reads_the_whole_table_of_181_rows() {
        let mut world = Log::new();
        let mut table = rows(&[0; 181]);
        table[180].cue = 33;
        world.rows = table;
        cue_audio(&mut world, MarkerId(1), 33, AudioTarget(0));
        assert!(
            world.calls.iter().any(|c| c.ends_with("0x1b4")),
            "row 180 plays"
        );
        // A row past the table is not read: the test table answers the cue 0xFFFF there.
        world.calls.clear();
        cue_audio(&mut world, MarkerId(1), 0xFFFF, AudioTarget(0));
        assert!(world.calls.is_empty());
    }

    #[test]
    fn a_sound_cue_target_selects_where_it_plays() {
        let mut world = Log::new();
        world.rows = rows(&[1]);
        // A bone.
        cue_audio(&mut world, MarkerId(1), 1, AudioTarget(6));
        assert_eq!(world.calls[0], "bone 1 6");
        // The marker's actor: the prop.
        world.calls.clear();
        cue_audio(&mut world, MarkerId(1), 1, AudioTarget::POSITION);
        assert_eq!(world.calls[0], "prop 1");
        // Flat: no position.
        world.calls.clear();
        cue_audio(&mut world, MarkerId(1), 1, AudioTarget::FLAT);
        assert_eq!(world.calls[0], "run 0 none 0xba5e");
        // With valid points: the prop; without: nothing.
        world.calls.clear();
        cue_audio(&mut world, MarkerId(1), 1, AudioTarget::IF_POINTS_VALID);
        assert_eq!(world.calls[..2], ["actor 1", "prop 1"]);
        world.calls.clear();
        world.valid = false;
        cue_audio(&mut world, MarkerId(1), 1, AudioTarget::IF_POINTS_VALID);
        assert_eq!(world.calls, ["actor 1"]);
        // With the flag: the prop; without: nothing.
        world.calls.clear();
        cue_audio(&mut world, MarkerId(1), 1, AudioTarget::IF_FLAG_E);
        assert_eq!(world.calls[..2], ["flag 0xe", "prop 1"]);
        world.calls.clear();
        world.flag = false;
        cue_audio(&mut world, MarkerId(1), 1, AudioTarget::IF_FLAG_E);
        assert_eq!(world.calls, ["flag 0xe"]);
    }

    #[test]
    fn a_light_fades_to_the_top_three_bytes_of_the_word() {
        let mut world = Log::new();
        cue_lights(&mut world, LightCommand(0x0003_0000), 0x1122_3344, 512);
        cue_lights(
            &mut world,
            LightCommand(0x0003_0005),
            0xAABB_CCDDu32 as i32,
            0,
        );
        assert_eq!(
            world.calls,
            ["fade_colour 3 [17, 34, 51] 2", "colour 3 [170, 187, 204]"]
        );
    }

    #[test]
    fn a_light_goes_on_and_off() {
        let mut world = Log::new();
        cue_lights(&mut world, LightCommand(0x0009_0001), 0, 0);
        cue_lights(&mut world, LightCommand(0x0009_0002), 0, 0);
        assert_eq!(world.calls, ["lit 9 true", "lit 9 false"]);
    }

    #[test]
    fn a_light_takes_its_radii_from_the_low_halves() {
        let mut world = Log::new();
        cue_lights(
            &mut world,
            LightCommand(0x0001_0003),
            0x0002_0102,
            0x0004_0304,
        );
        cue_lights(
            &mut world,
            LightCommand(0x0001_0004),
            0x0002_0102,
            0x0004_0304,
        );
        assert_eq!(
            world.calls,
            [
                format!(
                    "fade_radii 1 [772.0, 258.0] {}",
                    0x0004_0304 as f32 * 0.003_906_25
                ),
                "radii 1 [772.0, 258.0]".to_string()
            ]
        );
    }

    #[test]
    fn a_light_moves_to_the_actor_or_to_a_bone() {
        let mut world = Log::new();
        // Valid points and a bone: the bone.
        cue_lights(&mut world, LightCommand(0x0002_0006), 5, 7);
        assert_eq!(world.calls, ["actor 5", "bone 5 7", "move 2 (10 20 30)"]);
        // Extra -1: the actor, even with valid points.
        world.calls.clear();
        cue_lights(&mut world, LightCommand(0x0002_0006), 5, -1);
        assert_eq!(
            world.calls,
            ["actor 5", "actor_position 5", "move 2 (1 2 3)"]
        );
        // Invalid points: the actor.
        world.calls.clear();
        world.valid = false;
        cue_lights(&mut world, LightCommand(0x0002_0006), 5, 7);
        assert_eq!(
            world.calls,
            ["actor 5", "actor_position 5", "move 2 (1 2 3)"]
        );
    }

    #[test]
    fn a_light_with_another_operation_does_nothing() {
        let mut world = Log::new();
        cue_lights(&mut world, LightCommand(0x0002_0007), 5, 7);
        assert!(world.calls.is_empty());
    }
}
