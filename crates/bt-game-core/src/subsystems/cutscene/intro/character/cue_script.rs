//! The cue scripts of the character's animations (`func_8080071C_chintrochar`): one static [`CueScript`] per
//! animation id. The case labels, the times of single pushes, the callbacks' words and the delays are code; the
//! arrays of times are ROM data and appear only as a symbol and a count ([`RomTimes`]). GENERATED.

use crate::subsystems::cutscene::intro::anim_cues::{CueScript, CueStep, CueTemplate, RomTimes};
use crate::subsystems::cutscene::intro::cue_drivers::AudioTarget;

/// The script of an animation's cues (`func_8080071C_chintrochar`'s switch); `None` for an animation without a case.
pub fn character_cue_script(animation: i32) -> Option<CueScript> {
    let script: CueScript = match animation {
        0xB3 => &[],
        0xB4 => &[
            CueStep::At(0.2262, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.7165, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x190 => &[CueStep::At(
            0.55,
            CueTemplate::Audio {
                cue: 102,
                target: AudioTarget(-1),
            },
        )],
        0x1E6 => &[
            CueStep::At(0.0, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.5, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x1E7 => &[],
        0x1E9 => &[CueStep::At(
            0.1,
            CueTemplate::Audio {
                cue: 101,
                target: AudioTarget(-1),
            },
        )],
        0x264 => &[
            CueStep::At(0.0295, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.5199, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x39B => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_80805270_chintrochar",
                    count: 3,
                },
                CueTemplate::StepMessage { foot: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_8080527C_chintrochar",
                    count: 3,
                },
                CueTemplate::StepMessage { foot: 1 },
            ),
        ],
        0x39C => &[
            CueStep::At(
                0.2942,
                CueTemplate::Audio {
                    cue: 6,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9053,
                CueTemplate::Audio {
                    cue: 7,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x39D => &[],
        0x39E => &[],
        0x3AB => &[
            CueStep::At(
                0.1312,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.1602,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2172,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2306,
                CueTemplate::Audio {
                    cue: 91,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2512,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2578,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2725,
                CueTemplate::Audio {
                    cue: 91,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2827,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2913,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2948,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3109,
                CueTemplate::Audio {
                    cue: 91,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3176,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3433,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3539,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.378,
                CueTemplate::Audio {
                    cue: 91,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4003,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4154,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x408 => &[],
        0x40C => &[
            CueStep::At(
                0.5316,
                CueTemplate::Audio {
                    cue: 14,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.02,
                CueTemplate::Audio {
                    cue: 15,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x40D => &[
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808052A4_chintrochar",
                    count: 2,
                },
                CueTemplate::Audio {
                    cue: 14,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808052AC_chintrochar",
                    count: 2,
                },
                CueTemplate::Audio {
                    cue: 15,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.17,
                CueTemplate::Audio {
                    cue: 16,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x40F => &[
            CueStep::At(
                0.6331,
                CueTemplate::Audio {
                    cue: 39,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6818,
                CueTemplate::Audio {
                    cue: 39,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7217,
                CueTemplate::Audio {
                    cue: 39,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7217,
                CueTemplate::Audio {
                    cue: 39,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x410 => &[
            CueStep::At(
                0.2456,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2613,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2664,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2777,
                CueTemplate::Audio {
                    cue: 91,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2883,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2965,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3141,
                CueTemplate::Audio {
                    cue: 91,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.348,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3668,
                CueTemplate::Audio {
                    cue: 91,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3908,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4052,
                CueTemplate::Audio {
                    cue: 34,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x411 => &[
            CueStep::At(
                0.6963,
                CueTemplate::Audio {
                    cue: 41,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.99,
                CueTemplate::Audio {
                    cue: 43,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x414 => &[
            CueStep::At(0.6171, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.0604, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x415 => &[
            CueStep::At(0.6171, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.0604, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x417 => &[
            CueStep::At(
                0.2363,
                CueTemplate::Audio {
                    cue: 53,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2363,
                CueTemplate::Audio {
                    cue: 92,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x418 => &[CueStep::At(
            0.7346,
            CueTemplate::Audio {
                cue: 54,
                target: AudioTarget(-1),
            },
        )],
        0x41A => &[
            CueStep::At(0.4917, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.9823, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x41C => &[CueStep::At(
            0.65,
            CueTemplate::Audio {
                cue: 55,
                target: AudioTarget(-1),
            },
        )],
        0x41E => &[
            CueStep::At(
                0.0435,
                CueTemplate::Audio {
                    cue: 64,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3748,
                CueTemplate::Audio {
                    cue: 65,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x420 => &[CueStep::At(
            0.1112,
            CueTemplate::Audio {
                cue: 66,
                target: AudioTarget(-1),
            },
        )],
        0x421 => &[CueStep::At(
            0.0,
            CueTemplate::Audio {
                cue: 56,
                target: AudioTarget(-1),
            },
        )],
        0x422 => &[CueStep::At(
            0.8051,
            CueTemplate::Audio {
                cue: 119,
                target: AudioTarget(-1),
            },
        )],
        0x425 => &[CueStep::At(
            0.0976,
            CueTemplate::Audio {
                cue: 57,
                target: AudioTarget(-1),
            },
        )],
        0x445 => &[],
        0x446 => &[
            CueStep::At(
                0.3201,
                CueTemplate::Audio {
                    cue: 72,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.661,
                CueTemplate::Audio {
                    cue: 72,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x447 => &[
            CueStep::At(
                0.0,
                CueTemplate::Audio {
                    cue: 44,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.35,
                CueTemplate::Audio {
                    cue: 45,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4363,
                CueTemplate::Audio {
                    cue: 46,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7912,
                CueTemplate::Audio {
                    cue: 48,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x44C => &[
            CueStep::At(
                0.5425,
                CueTemplate::Audio {
                    cue: 10,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6254,
                CueTemplate::Audio {
                    cue: 10,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x44F => &[
            CueStep::At(0.0, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.5, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x450 => &[
            CueStep::At(
                0.7324,
                CueTemplate::Audio {
                    cue: 76,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808052D8_chintrochar",
                    count: 4,
                },
                CueTemplate::StepMessage { foot: 0 },
            ),
            CueStep::EachTime(
                RomTimes {
                    symbol: "D_808052E8_chintrochar",
                    count: 4,
                },
                CueTemplate::StepMessage { foot: 1 },
            ),
        ],
        0x451 => &[
            CueStep::At(
                0.0352,
                CueTemplate::Audio {
                    cue: 77,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.0623,
                CueTemplate::Audio {
                    cue: 78,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.0623,
                CueTemplate::Audio {
                    cue: 79,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4408,
                CueTemplate::Audio {
                    cue: 82,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x455 => &[
            CueStep::At(
                0.1078,
                CueTemplate::Audio {
                    cue: 11,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2643,
                CueTemplate::Audio {
                    cue: 12,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.294,
                CueTemplate::Audio {
                    cue: 13,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x457 => &[
            CueStep::At(
                0.5518,
                CueTemplate::Audio {
                    cue: 58,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6288,
                CueTemplate::Audio {
                    cue: 58,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7087,
                CueTemplate::Audio {
                    cue: 58,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9147,
                CueTemplate::Audio {
                    cue: 60,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x45A => &[
            CueStep::At(
                0.3607,
                CueTemplate::Audio {
                    cue: 59,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6853,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7503,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.805,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x45B => &[CueStep::At(
            0.0,
            CueTemplate::Audio {
                cue: 69,
                target: AudioTarget(-1),
            },
        )],
        0x45C => &[
            CueStep::At(
                0.3423,
                CueTemplate::Audio {
                    cue: 70,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6316,
                CueTemplate::Audio {
                    cue: 71,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9195,
                CueTemplate::Audio {
                    cue: 71,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x45E => &[
            CueStep::At(
                0.3607,
                CueTemplate::Audio {
                    cue: 59,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6853,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7503,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.805,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x45F => &[
            CueStep::At(0.401, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.8978, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x460 => &[
            CueStep::At(
                0.7838,
                CueTemplate::Audio {
                    cue: 89,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8626,
                CueTemplate::Audio {
                    cue: 90,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x462 => &[
            CueStep::At(0.2262, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.7165, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x463 => &[CueStep::At(
            0.5708,
            CueTemplate::Audio {
                cue: 17,
                target: AudioTarget(-1),
            },
        )],
        0x465 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_808052B4_chintrochar",
                count: 3,
            },
            CueTemplate::Audio {
                cue: 23,
                target: AudioTarget(-1),
            },
        )],
        0x466 => &[
            CueStep::At(
                0.1,
                CueTemplate::Audio {
                    cue: 19,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.536,
                CueTemplate::Audio {
                    cue: 176,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5727,
                CueTemplate::Audio {
                    cue: 177,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6092,
                CueTemplate::Audio {
                    cue: 178,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x467 => &[
            CueStep::At(
                0.0423,
                CueTemplate::Audio {
                    cue: 24,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.174,
                CueTemplate::Audio {
                    cue: 25,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2292,
                CueTemplate::Audio {
                    cue: 25,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x468 => &[
            CueStep::At(
                0.6787,
                CueTemplate::Audio {
                    cue: 26,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9612,
                CueTemplate::Audio {
                    cue: 27,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9668,
                CueTemplate::Audio {
                    cue: 25,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.98,
                CueTemplate::Audio {
                    cue: 28,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x46A => &[
            CueStep::At(
                0.109,
                CueTemplate::Audio {
                    cue: 29,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2597,
                CueTemplate::Audio {
                    cue: 25,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.22806,
                CueTemplate::Audio {
                    cue: 25,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x46B => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_808052C0_chintrochar",
                count: 6,
            },
            CueTemplate::Audio {
                cue: 31,
                target: AudioTarget(-1),
            },
        )],
        0x46C => &[CueStep::At(
            0.0384,
            CueTemplate::Audio {
                cue: 32,
                target: AudioTarget(-1),
            },
        )],
        0x46E => &[CueStep::At(
            0.8038,
            CueTemplate::Audio {
                cue: 33,
                target: AudioTarget(-1),
            },
        )],
        0x470 => &[CueStep::At(
            0.4592,
            CueTemplate::Audio {
                cue: 30,
                target: AudioTarget(-1),
            },
        )],
        0x474 => &[CueStep::EachTime(
            RomTimes {
                symbol: "D_80805288_chintrochar",
                count: 7,
            },
            CueTemplate::Audio {
                cue: 100,
                target: AudioTarget(-1),
            },
        )],
        0x48C => &[
            CueStep::At(
                0.01,
                CueTemplate::Audio {
                    cue: 120,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.58,
                CueTemplate::Audio {
                    cue: 103,
                    target: AudioTarget(-2),
                },
            ),
            CueStep::At(
                0.7,
                CueTemplate::Audio {
                    cue: 176,
                    target: AudioTarget(-2),
                },
            ),
            CueStep::At(
                0.73,
                CueTemplate::Audio {
                    cue: 177,
                    target: AudioTarget(-2),
                },
            ),
            CueStep::At(
                0.76,
                CueTemplate::Audio {
                    cue: 178,
                    target: AudioTarget(-2),
                },
            ),
        ],
        0x492 => &[
            CueStep::At(
                0.6206,
                CueTemplate::Audio {
                    cue: 83,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6861,
                CueTemplate::Audio {
                    cue: 83,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7631,
                CueTemplate::Audio {
                    cue: 83,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9322,
                CueTemplate::Audio {
                    cue: 85,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x4A0 => &[],
        0x4B0 => &[
            CueStep::At(0.0556, CueTemplate::StepMessage { foot: 0 }),
            CueStep::At(0.5594, CueTemplate::StepMessage { foot: 1 }),
        ],
        0x4DB => &[],
        0x4DC => &[
            CueStep::At(
                0.01,
                CueTemplate::Audio {
                    cue: 162,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.31,
                CueTemplate::Audio {
                    cue: 131,
                    target: AudioTarget(-2),
                },
            ),
        ],
        0x4EC => &[
            CueStep::At(
                0.0459,
                CueTemplate::Audio {
                    cue: 132,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8119,
                CueTemplate::Audio {
                    cue: 133,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8661,
                CueTemplate::Audio {
                    cue: 133,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x4ED => &[CueStep::At(
            0.7114,
            CueTemplate::Audio {
                cue: 134,
                target: AudioTarget(-1),
            },
        )],
        0x4F1 => &[CueStep::At(
            0.2404,
            CueTemplate::Audio {
                cue: 130,
                target: AudioTarget(-1),
            },
        )],
        0x4F2 => &[
            CueStep::At(
                0.0957,
                CueTemplate::Audio {
                    cue: 136,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.1513,
                CueTemplate::Audio {
                    cue: 136,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2234,
                CueTemplate::Audio {
                    cue: 136,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3048,
                CueTemplate::Audio {
                    cue: 137,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3715,
                CueTemplate::Audio {
                    cue: 137,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x4F4 => &[
            CueStep::At(
                0.1268,
                CueTemplate::Audio {
                    cue: 138,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.855,
                CueTemplate::Audio {
                    cue: 139,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9178,
                CueTemplate::Audio {
                    cue: 140,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x4FC => &[CueStep::At(
            0.3064,
            CueTemplate::Audio {
                cue: 121,
                target: AudioTarget(-1),
            },
        )],
        0x4FE => &[CueStep::At(
            0.2319,
            CueTemplate::Audio {
                cue: 122,
                target: AudioTarget(-1),
            },
        )],
        0x500 => &[
            CueStep::Delay(1),
            CueStep::At(
                0.3456,
                CueTemplate::Audio {
                    cue: 123,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x501 => &[
            CueStep::Delay(1),
            CueStep::At(
                0.7473,
                CueTemplate::Audio {
                    cue: 128,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x502 => &[
            CueStep::At(
                0.2169,
                CueTemplate::Audio {
                    cue: 141,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5548,
                CueTemplate::Audio {
                    cue: 143,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x50A => &[
            CueStep::At(
                0.1049,
                CueTemplate::Audio {
                    cue: 155,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2766,
                CueTemplate::Audio {
                    cue: 155,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4496,
                CueTemplate::Audio {
                    cue: 155,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x50E => &[
            CueStep::At(
                0.3607,
                CueTemplate::Audio {
                    cue: 59,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6853,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7503,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.805,
                CueTemplate::Audio {
                    cue: 61,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x511 => &[CueStep::At(
            0.6686,
            CueTemplate::Audio {
                cue: 152,
                target: AudioTarget(-1),
            },
        )],
        0x512 => &[
            CueStep::At(
                0.8164,
                CueTemplate::Audio {
                    cue: 153,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9059,
                CueTemplate::Audio {
                    cue: 153,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9972,
                CueTemplate::Audio {
                    cue: 153,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.1483,
                CueTemplate::Audio {
                    cue: 153,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2543,
                CueTemplate::Audio {
                    cue: 153,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x513 => &[
            CueStep::At(
                0.2147,
                CueTemplate::Audio {
                    cue: 147,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8433,
                CueTemplate::Audio {
                    cue: 148,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x519 => &[
            CueStep::At(
                0.7,
                CueTemplate::Audio {
                    cue: 166,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9152,
                CueTemplate::Audio {
                    cue: 151,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9152,
                CueTemplate::Audio {
                    cue: 170,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x51F => &[
            CueStep::At(
                0.0588,
                CueTemplate::Audio {
                    cue: 144,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.063,
                CueTemplate::Audio {
                    cue: 156,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2207,
                CueTemplate::Audio {
                    cue: 144,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.226,
                CueTemplate::Audio {
                    cue: 158,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3848,
                CueTemplate::Audio {
                    cue: 144,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.389,
                CueTemplate::Audio {
                    cue: 157,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5445,
                CueTemplate::Audio {
                    cue: 144,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5495,
                CueTemplate::Audio {
                    cue: 156,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7007,
                CueTemplate::Audio {
                    cue: 144,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7059,
                CueTemplate::Audio {
                    cue: 157,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8867,
                CueTemplate::Audio {
                    cue: 145,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8907,
                CueTemplate::Audio {
                    cue: 131,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x521 => &[
            CueStep::At(
                0.2218,
                CueTemplate::Audio {
                    cue: 174,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3564,
                CueTemplate::Audio {
                    cue: 125,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4507,
                CueTemplate::Audio {
                    cue: 175,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7054,
                CueTemplate::Audio {
                    cue: 126,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x523 => &[CueStep::At(
            0.5449,
            CueTemplate::Audio {
                cue: 120,
                target: AudioTarget(-1),
            },
        )],
        0x533 => &[
            CueStep::At(
                0.0621,
                CueTemplate::Audio {
                    cue: 163,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.1569,
                CueTemplate::Audio {
                    cue: 164,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5547,
                CueTemplate::Audio {
                    cue: 164,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.91,
                CueTemplate::Audio {
                    cue: 165,
                    target: AudioTarget(-4),
                },
            ),
            CueStep::At(
                0.91,
                CueTemplate::Audio {
                    cue: 171,
                    target: AudioTarget(-4),
                },
            ),
        ],
        0x535 => &[
            CueStep::At(
                0.65,
                CueTemplate::Audio {
                    cue: 165,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.65,
                CueTemplate::Audio {
                    cue: 171,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x536 => &[
            CueStep::At(
                0.0469,
                CueTemplate::Audio {
                    cue: 159,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.1034,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.1074,
                CueTemplate::Audio {
                    cue: 156,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2039,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2079,
                CueTemplate::Audio {
                    cue: 157,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3116,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3156,
                CueTemplate::Audio {
                    cue: 158,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.441,
                CueTemplate::Audio {
                    cue: 161,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.445,
                CueTemplate::Audio {
                    cue: 156,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6096,
                CueTemplate::Audio {
                    cue: 161,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6136,
                CueTemplate::Audio {
                    cue: 157,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7606,
                CueTemplate::Audio {
                    cue: 161,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.7646,
                CueTemplate::Audio {
                    cue: 158,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9055,
                CueTemplate::Audio {
                    cue: 162,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.9095,
                CueTemplate::Audio {
                    cue: 131,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x538 => &[
            CueStep::At(
                0.0567,
                CueTemplate::Audio {
                    cue: 167,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.0567,
                CueTemplate::Audio {
                    cue: 157,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2458,
                CueTemplate::Audio {
                    cue: 168,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2458,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2458,
                CueTemplate::Audio {
                    cue: 156,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3446,
                CueTemplate::Audio {
                    cue: 168,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3446,
                CueTemplate::Audio {
                    cue: 158,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.3446,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4654,
                CueTemplate::Audio {
                    cue: 168,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4654,
                CueTemplate::Audio {
                    cue: 156,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.4654,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5848,
                CueTemplate::Audio {
                    cue: 168,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5848,
                CueTemplate::Audio {
                    cue: 157,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.5848,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6758,
                CueTemplate::Audio {
                    cue: 168,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6758,
                CueTemplate::Audio {
                    cue: 158,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6758,
                CueTemplate::Audio {
                    cue: 160,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8244,
                CueTemplate::Audio {
                    cue: 169,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8244,
                CueTemplate::Audio {
                    cue: 156,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.8244,
                CueTemplate::Audio {
                    cue: 162,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x53B => &[
            CueStep::At(
                0.1744,
                CueTemplate::Audio {
                    cue: 172,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.6107,
                CueTemplate::Audio {
                    cue: 172,
                    target: AudioTarget(-1),
                },
            ),
        ],
        0x540 => &[CueStep::At(
            0.66,
            CueTemplate::Audio {
                cue: 179,
                target: AudioTarget(-1),
            },
        )],
        0x541 => &[
            CueStep::At(
                0.1273,
                CueTemplate::Audio {
                    cue: 180,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2008,
                CueTemplate::Audio {
                    cue: 180,
                    target: AudioTarget(-1),
                },
            ),
            CueStep::At(
                0.2438,
                CueTemplate::Audio {
                    cue: 180,
                    target: AudioTarget(-1),
                },
            ),
        ],
        _ => return None,
    };
    Some(script)
}
