//! The cue scripts of the story cues and the effect cues (`in/antab.c`): one static [`CueScript`] per cue set.
//! The case labels, the times of single pushes, the callbacks' words and the delays are code; the arrays of times are
//! ROM data and appear only as a symbol and a count ([`RomTimes`]).

use super::{CueScript, CueSet, CueStep, CueTemplate, LightArgument, RomTimes, ShakePreset};
use crate::subsystems::cutscene::intro::cue_drivers::{AudioTarget, FxCue, LightCommand};

/// The story cues (`func_80800020_inantab`): the script of a cue set, `None` for a set the switch has no case for.
#[doc(alias = "func_80800020_inantab")]
pub fn story_cue_script(set: CueSet) -> Option<CueScript> {
    let script: CueScript = match set.0 {
        1 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F80_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F8C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806F98_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FA4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(0),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80806FD8_inantab",
                    count: 2,
                },
                CueTemplate::Audio {
                    cue: 1,
                    target: AudioTarget(-2),
                },
            ),
        ],
        2 => &[],
        3 => &[],
        4 => &[],
        5 => &[],
        6 => &[],
        7 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_80807038_inantab",
                count: 2,
            },
            CueTemplate::Audio {
                cue: 2,
                target: AudioTarget(-2),
            },
        )],
        8 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807040_inantab",
                    count: 3,
                },
                CueTemplate::SetSlot { slot: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080704C_inantab",
                    count: 3,
                },
                CueTemplate::SetSlot { slot: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807058_inantab",
                    count: 3,
                },
                CueTemplate::SetSlot { slot: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807064_inantab",
                    count: 3,
                },
                CueTemplate::SetSlot { slot: 1, value: 0 },
            ),
        ],
        9 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x10000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(-1362362624),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807070_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080707C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807088_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807094_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808070C8_inantab",
                    count: 2,
                },
                CueTemplate::Audio {
                    cue: 1,
                    target: AudioTarget(-2),
                },
            ),
        ],
        10 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_808070D0_inantab",
                count: 1,
            },
            CueTemplate::Lights {
                command: LightCommand(0x60000),
                argument: LightArgument::Word(16711680),
                extra: 256,
            },
        )],
        11 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 9, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 10, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 11, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 0 }),
        ],
        12 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
        ],
        13 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808071C8_inantab",
                    count: 28,
                },
                CueTemplate::Fx {
                    fx: FxCue(1),
                    bone: 4,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808071C8_inantab",
                    count: 28,
                },
                CueTemplate::Fx {
                    fx: FxCue(1),
                    bone: 13,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808071C8_inantab",
                    count: 28,
                },
                CueTemplate::Fx {
                    fx: FxCue(3),
                    bone: 5,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807238_inantab",
                    count: 4,
                },
                CueTemplate::Fx {
                    fx: FxCue(2),
                    bone: 7,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807248_inantab",
                    count: 2,
                },
                CueTemplate::Fx {
                    fx: FxCue(2),
                    bone: 8,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807250_inantab",
                    count: 4,
                },
                CueTemplate::Fx {
                    fx: FxCue(2),
                    bone: 9,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807260_inantab",
                    count: 3,
                },
                CueTemplate::Fx {
                    fx: FxCue(2),
                    bone: 10,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080726C_inantab",
                    count: 2,
                },
                CueTemplate::Fx {
                    fx: FxCue(2),
                    bone: 11,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807274_inantab",
                    count: 3,
                },
                CueTemplate::Fx {
                    fx: FxCue(2),
                    bone: 12,
                },
            ),
        ],
        14 => &[CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 1 })],
        15 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x70000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807280_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080728C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807298_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072A4_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x80000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072D8_inantab",
                    count: 2,
                },
                CueTemplate::Audio {
                    cue: 1,
                    target: AudioTarget(-2),
                },
            ),
        ],
        16 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(
                0.001,
                CueTemplate::CameraShake {
                    preset: ShakePreset(2),
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808072E0_inantab",
                    count: 11,
                },
                CueTemplate::Fx {
                    fx: FxCue(4),
                    bone: 4,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080730C_inantab",
                    count: 18,
                },
                CueTemplate::Fx {
                    fx: FxCue(4),
                    bone: 5,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807354_inantab",
                    count: 21,
                },
                CueTemplate::Fx {
                    fx: FxCue(4),
                    bone: 6,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808073A8_inantab",
                    count: 44,
                },
                CueTemplate::Fx {
                    fx: FxCue(5),
                    bone: 7,
                },
            ),
        ],
        17 => &[
            CueStep::At(
                0.697,
                CueTemplate::CameraShake {
                    preset: ShakePreset(3),
                },
            ),
            CueStep::At(
                0.99,
                CueTemplate::CameraShake {
                    preset: ShakePreset(3),
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807458_inantab",
                    count: 21,
                },
                CueTemplate::Fx {
                    fx: FxCue(5),
                    bone: 8,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808074AC_inantab",
                    count: 12,
                },
                CueTemplate::Fx {
                    fx: FxCue(5),
                    bone: 8,
                },
            ),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
        ],
        18 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808074DC_inantab",
                    count: 3,
                },
                CueTemplate::Fx {
                    fx: FxCue(5),
                    bone: 8,
                },
            ),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
        ],
        19 => &[CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 1 })],
        20 => &[CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 1 })],
        21 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(
                0.44,
                CueTemplate::CameraShake {
                    preset: ShakePreset(4),
                },
            ),
        ],
        22 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807534_inantab",
                    count: 10,
                },
                CueTemplate::Fx {
                    fx: FxCue(21),
                    bone: 4,
                },
            ),
            CueStep::At(
                0.8,
                CueTemplate::CameraShake {
                    preset: ShakePreset(5),
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080755C_inantab",
                    count: 1,
                },
                CueTemplate::Fx {
                    fx: FxCue(8),
                    bone: 4,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080755C_inantab",
                    count: 1,
                },
                CueTemplate::Fx {
                    fx: FxCue(8),
                    bone: 4,
                },
            ),
        ],
        23 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 1, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 2, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 3, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 4, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 5, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 1 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::SkyPart { part: 6, value: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(2093743872),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x20000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x40000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x50000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807560_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x60000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080756C_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x60000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807578_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x60000),
                    argument: LightArgument::Word(-1783628032),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807584_inantab",
                    count: 3,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x60000),
                    argument: LightArgument::Word(1837629184),
                    extra: 25,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808075B8_inantab",
                    count: 2,
                },
                CueTemplate::Audio {
                    cue: 1,
                    target: AudioTarget(-2),
                },
            ),
        ],
        24 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_808075C0_inantab",
                count: 3,
            },
            CueTemplate::Fx {
                fx: FxCue(9),
                bone: 4,
            },
        )],
        25 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(6),
            },
        )],
        26 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808074E8_inantab",
                    count: 19,
                },
                CueTemplate::Fx {
                    fx: FxCue(10),
                    bone: 10,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808074E8_inantab",
                    count: 19,
                },
                CueTemplate::Fx {
                    fx: FxCue(10),
                    bone: 11,
                },
            ),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
        ],
        27 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_808075CC_inantab",
                count: 9,
            },
            CueTemplate::Fx {
                fx: FxCue(11),
                bone: 4,
            },
        )],
        28 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_8080761C_inantab",
                count: 9,
            },
            CueTemplate::Fx {
                fx: FxCue(12),
                bone: 4,
            },
        )],
        29 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807120_inantab",
                    count: 9,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 5,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807120_inantab",
                    count: 9,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 6,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807144_inantab",
                    count: 10,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 5,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807144_inantab",
                    count: 10,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 6,
                },
            ),
        ],
        30 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080716C_inantab",
                    count: 9,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 5,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080716C_inantab",
                    count: 9,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 6,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807190_inantab",
                    count: 10,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 5,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807190_inantab",
                    count: 10,
                },
                CueTemplate::Fx {
                    fx: FxCue(13),
                    bone: 6,
                },
            ),
        ],
        31 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(
                0.33,
                CueTemplate::CameraShake {
                    preset: ShakePreset(3),
                },
            ),
            CueStep::At(
                0.669,
                CueTemplate::CameraShake {
                    preset: ShakePreset(3),
                },
            ),
        ],
        32 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
        ],
        33 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
        ],
        34 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.03, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.426, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.934, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.934, CueTemplate::SetSlot { slot: 4, value: 0 }),
        ],
        35 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
        ],
        36 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807664_inantab",
                    count: 8,
                },
                CueTemplate::Fx {
                    fx: FxCue(14),
                    bone: 4,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807664_inantab",
                    count: 8,
                },
                CueTemplate::Fx {
                    fx: FxCue(14),
                    bone: 5,
                },
            ),
        ],
        40 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(7),
            },
        )],
        41 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_808075F0_inantab",
                count: 9,
            },
            CueTemplate::Fx {
                fx: FxCue(16),
                bone: 4,
            },
        )],
        42 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(3),
            },
        )],
        43 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 0 }),
        ],
        44 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 0 }),
        ],
        45 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 0 }),
        ],
        46 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 0 }),
        ],
        47 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 0 }),
        ],
        48 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 1 }),
        ],
        49 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 1 }),
        ],
        50 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 1 }),
        ],
        51 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 1 }),
        ],
        52 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 9, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 10, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 11, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 0 }),
        ],
        53 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 9, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 10, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 11, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 0 }),
        ],
        54 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 9, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 10, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 11, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 0 }),
        ],
        56 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 9, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 10, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 11, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 0 }),
        ],
        57 => &[],
        58 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(8),
            },
        )],
        59 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(9),
            },
        )],
        60 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(10),
            },
        )],
        61 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(11),
            },
        )],
        62 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(12),
            },
        )],
        68 => &[CueStep::At(
            0.01,
            CueTemplate::CameraShake {
                preset: ShakePreset(13),
            },
        )],
        69 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_80807614_inantab",
                count: 1,
            },
            CueTemplate::Fx {
                fx: FxCue(17),
                bone: 4,
            },
        )],
        70 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_80807618_inantab",
                count: 1,
            },
            CueTemplate::Fx {
                fx: FxCue(18),
                bone: 4,
            },
        )],
        74 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 1, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 2, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 8, value: 0 }),
        ],
        75 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 1, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 2, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 1 }),
        ],
        81 => &[CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 })],
        82 => &[CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 })],
        83 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 3, value: 2 },
        )],
        86 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 2 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
        ],
        87 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 6, value: 1 }),
        ],
        88 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_80807640_inantab",
                count: 9,
            },
            CueTemplate::Fx {
                fx: FxCue(22),
                bone: 4,
            },
        )],
        89 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
            CueStep::At(0.08, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.97, CueTemplate::SetSlot { slot: 3, value: 0 }),
        ],
        90 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 9, value: 1 }),
            CueStep::At(0.98, CueTemplate::SetSlot { slot: 9, value: 0 }),
        ],
        91 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 8, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 9, value: 0 }),
        ],
        92 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
        ],
        93 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808070D4_inantab",
                    count: 9,
                },
                CueTemplate::Fx {
                    fx: FxCue(23),
                    bone: 6,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808070F8_inantab",
                    count: 10,
                },
                CueTemplate::Fx {
                    fx: FxCue(23),
                    bone: 6,
                },
            ),
            CueStep::At(
                0.9152,
                CueTemplate::CameraShake {
                    preset: ShakePreset(3),
                },
            ),
        ],
        94 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 2 }),
        ],
        95 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 1 }),
        ],
        96 => &[CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 })],
        98 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 9, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 10, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 11, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 6, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 7, value: 1 }),
        ],
        99 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(
                0.001,
                CueTemplate::CameraShake {
                    preset: ShakePreset(1),
                },
            ),
        ],
        100 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808071B8_inantab",
                    count: 2,
                },
                CueTemplate::Fx {
                    fx: FxCue(25),
                    bone: 4,
                },
            ),
        ],
        101 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_808071C0_inantab",
                count: 2,
            },
            CueTemplate::Fx {
                fx: FxCue(25),
                bone: 4,
            },
        )],
        102 => &[
            CueStep::At(0.66, CueTemplate::MapPart { part: 4, value: 1 }),
            CueStep::At(0.66, CueTemplate::MapPart { part: 3, value: 0 }),
        ],
        106 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 50, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 51, value: 1 }),
        ],
        107 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 9, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 10, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 11, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 5, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 6, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 7, value: 0 }),
        ],
        _ => return None,
    };
    Some(script)
}

/// The effect cues (`func_808057BC_inantab`): the script of a cue set, `None` for a set the switch has no case for.
#[doc(alias = "func_808057BC_inantab")]
pub fn effect_cue_script(set: CueSet) -> Option<CueScript> {
    let script: CueScript = match set.0 {
        37 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.0348, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.418, CueTemplate::SetSlot { slot: 3, value: 0 }),
        ],
        38 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807684_inantab",
                    count: 21,
                },
                CueTemplate::Fx {
                    fx: FxCue(14),
                    bone: 4,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807684_inantab",
                    count: 21,
                },
                CueTemplate::Fx {
                    fx: FxCue(14),
                    bone: 5,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808076D8_inantab",
                    count: 17,
                },
                CueTemplate::Fx {
                    fx: FxCue(14),
                    bone: 4,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808076D8_inantab",
                    count: 17,
                },
                CueTemplate::Fx {
                    fx: FxCue(14),
                    bone: 5,
                },
            ),
        ],
        39 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080771C_inantab",
                    count: 9,
                },
                CueTemplate::Fx {
                    fx: FxCue(15),
                    bone: 4,
                },
            ),
            CueStep::At(
                0.1,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.15,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.2,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.25,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.3,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.35,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.4,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.45,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.5,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.55,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.6,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.65,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.7,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.75,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.8,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.85,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.9,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.95,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
            CueStep::At(
                0.99,
                CueTemplate::Lights {
                    command: LightCommand(0x70006),
                    argument: LightArgument::Marker,
                    extra: 4,
                },
            ),
        ],
        55 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 0 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.03, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.426, CueTemplate::SetSlot { slot: 4, value: 1 }),
            CueStep::At(0.934, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.934, CueTemplate::SetSlot { slot: 4, value: 0 }),
        ],
        63 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 2, value: 3 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 4, value: 1 }),
        ],
        64 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 2, value: 1 },
        )],
        65 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 4, value: 2 },
        )],
        66 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 3, value: 2 },
        )],
        67 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 2, value: 2 },
        )],
        71 => &[
            CueStep::At(
                0.0,
                CueTemplate::RandomDuration {
                    apply: 0,
                    min: 256,
                    max: 512,
                },
            ),
            CueStep::At(
                0.5,
                CueTemplate::RandomDuration {
                    apply: 0,
                    min: 256,
                    max: 512,
                },
            ),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 1, value: 0 }),
            CueStep::At(0.5, CueTemplate::SetSlot { slot: 1, value: 1 }),
            CueStep::At(-1.0, CueTemplate::RandomSlot { slot: 2, max: 4 }),
        ],
        72 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_80807740_inantab",
                count: 9,
            },
            CueTemplate::Fx {
                fx: FxCue(19),
                bone: -1,
            },
        )],
        73 => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807764_inantab",
                    count: 1,
                },
                CueTemplate::Fx {
                    fx: FxCue(20),
                    bone: -1,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807768_inantab",
                    count: 1,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(-256),
                    extra: 0,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080776C_inantab",
                    count: 1,
                },
                CueTemplate::Lights {
                    command: LightCommand(0x30000),
                    argument: LightArgument::Word(0),
                    extra: 76,
                },
            ),
        ],
        76 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 3, value: 0 },
        )],
        77 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 3, value: 0 },
        )],
        78 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 3, value: 0 },
        )],
        79 => &[CueStep::At(
            0.01,
            CueTemplate::SetSlot { slot: 3, value: 0 },
        )],
        80 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80807770_inantab",
                    count: 3,
                },
                CueTemplate::Fx {
                    fx: FxCue(24),
                    bone: 4,
                },
            ),
        ],
        84 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
        ],
        85 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 1 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 0 }),
        ],
        97 => &[
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.0, CueTemplate::SetSlot { slot: 5, value: 1 }),
        ],
        103 => &[
            CueStep::At(0.01, CueTemplate::SetSlot { slot: 3, value: 0 }),
            CueStep::At(0.0312, CueTemplate::SetSlot { slot: 3, value: 1 }),
        ],
        104 => &[
            CueStep::At(
                0.1,
                CueTemplate::Fx {
                    fx: FxCue(26),
                    bone: 4,
                },
            ),
            CueStep::At(
                0.2,
                CueTemplate::Fx {
                    fx: FxCue(27),
                    bone: 5,
                },
            ),
            CueStep::At(
                0.3,
                CueTemplate::Fx {
                    fx: FxCue(28),
                    bone: 6,
                },
            ),
            CueStep::At(
                0.4,
                CueTemplate::Fx {
                    fx: FxCue(29),
                    bone: 7,
                },
            ),
            CueStep::At(
                0.5,
                CueTemplate::Fx {
                    fx: FxCue(30),
                    bone: 8,
                },
            ),
            CueStep::At(
                0.15,
                CueTemplate::Fx {
                    fx: FxCue(26),
                    bone: 6,
                },
            ),
            CueStep::At(
                0.25,
                CueTemplate::Fx {
                    fx: FxCue(27),
                    bone: 9,
                },
            ),
            CueStep::At(
                0.35,
                CueTemplate::Fx {
                    fx: FxCue(28),
                    bone: 10,
                },
            ),
            CueStep::At(
                0.6,
                CueTemplate::Fx {
                    fx: FxCue(29),
                    bone: 11,
                },
            ),
            CueStep::At(
                0.7,
                CueTemplate::Fx {
                    fx: FxCue(30),
                    bone: 12,
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080777C_inantab",
                    count: 1,
                },
                CueTemplate::Audio {
                    cue: 181,
                    target: AudioTarget(-2),
                },
            ),
        ],
        _ => return None,
    };
    Some(script)
}
