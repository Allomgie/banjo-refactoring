//! Angles and trigonometry: wrapping an angle into a turn, sine and cosine
//! from the game's sine table, tangent, arcsine, arccosine and the angle of
//! a vector.
//!
//! Ported from the hand-written assembly unit `core1/1E2B200.s` (the
//! non-C unit 1E2B200 of the mapping), which has no C source: all 19 of its
//! functions, plus the four extra entry points that lie inside them
//! (`func_800136E4`, `func_800138D0`, `func_80013970`, `func_80013B7C`, each
//! of which shares the body of the function it sits in and differs from it in
//! the constants it loads). About 70 TUs call them.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800136D0`, `func_800136E4` | [`normalize_radians`], [`normalize_degrees`] |
//! | `func_80013728` | [`normalize_degrees_signed`] |
//! | `func_80013798`, `func_800137D4`, `func_80013818` | [`sin_cos_radians`] |
//! | `func_800137AC`, `func_800137F4`, `func_80013818` | [`sin_cos_degrees`] |
//! | `func_80013788`, `func_800137C4` | the fields [`SinCos::cos`] and [`SinCos::sin`] |
//! | `func_800138BC`, `func_800138D0` | [`cos_radians`], [`cos_degrees`] |
//! | `func_8001395C`, `func_80013970` | [`sin_radians`], [`sin_degrees`] |
//! | `func_800139F8` | [`tan_degrees`] |
//! | `func_80013A5C`, `func_80013A7C` | [`arccos_radians`], [`arccos_degrees`] |
//! | `func_80013AA0`, `func_80013AAC`, `func_80013ABC` | [`arcsin_radians`], [`arcsin_degrees`] (the shared routine is private) |
//! | `func_80013B70`, `func_80013B7C` | [`atan2_degrees_with_hypot`], [`atan2_degrees`] |
//! | `func_80013C48` | [`atan2_radians_times_ten`] |
//!
//! `func_80013818` (the shared sine-and-cosine routine) and `func_80013ABC`
//! (the shared arcsine routine) have no caller outside the unit: the other
//! functions call them. They are private helpers here. No caller in the game
//! (decomp `dd255b2`).
//!
//! # The sine table (D-18)
//!
//! Sine and cosine are not computed: they are looked up in a table of the
//! original, `D_8003D3A0`, and interpolated linearly. The table holds 2,048
//! `f32` values for one full period (cell `k` is the sine of `k` times
//! 2π/2048), not 1,024 for half a period: the index mask of the lookup
//! keeps 11 bits. It is not `sin()`, so it is ROM content (R-1.1, R-1.10),
//! read from the ROM when the game starts and installed once with
//! [`SineTable::install`] (D-18, R-4.1). The values never appear in the
//! repository. Reading it before it is installed panics.
//!
//! The lookup reads the cell after the one it uses. After the last cell
//! the original reads the word that follows the table in its data section,
//! which is padding; the port wraps to cell 0 instead (sin 0 and sin 2π
//! agree). The two are the same bits in the build: the oracle test checks
//! that when it installs the table, and compares the last cell.
//!
//! # The index of the arcsine
//!
//! Arcsine and arccosine need a second table of the original, `D_8003CCA0`
//! (1,792 bytes), which maps an argument to the sine-table cell it falls in.
//! The code indexes it at run time (R-1.10), so it is ROM content as well.
//! [`ArcsineIndex`] parses it into typed parts when it is installed: a map
//! from the argument's bucket (steps of 1/64) to a range, a finer map for the
//! last two buckets, seven ranges (a start, a first cell and a shift) and
//! the table of cells. It is installed once like the sine table
//! ([`ArcsineIndex::install`]). **This is a second use of the pattern of
//! D-18 that the decision did not name; it is flagged for review in the
//! porting report.**
//!
//! The argument must lie in the table's domain: between -1 and 1, plus a
//! sliver beyond, up to scaled magnitude 262,145 (x below about
//! 1.0000076). Beyond that the original reads memory past the index table
//! and returns garbage; the port panics (a message with "outside").
//!
//! # Constants (R-1.10, hand-written assembly)
//!
//! A value the assembly loads from a fixed address as a single operand is the
//! counterpart of a C literal, so it is code. The scalar constants below
//! come from `D_800416B0` to `D_8004170C` and from immediates of the code.
//! Where the value is not a simple expression its bit pattern is given. The
//! oracle test checks every constant that comes from a word of the build
//! against that word; the values the code builds from immediates (360, 180,
//! 90, 270, 360/2048, 2^23, 2^18, 2^127) are checked through the functions
//! that use them. The unit also has two words at `D_8003CC90`, which it
//! writes: they are state, not constants (see below).
//!
//! # State
//!
//! `func_80013818` leaves its results in two words of the original, the
//! cosine at `D_8003CC90` and the sine at `D_8003CC94`, and the callers fetch
//! the one they did not get as the return value with `func_80013788` or
//! `func_800137C4` straight afterwards. The port has no such words:
//! [`sin_cos_radians`] and [`sin_cos_degrees`] return both values as a
//! [`SinCos`], and a caller reads the field it needs. The same words are
//! written by [`tan_degrees`] (it calls the shared routine); no caller reads
//! them after a tangent, which the port assumes (porting report, \[A\]). The
//! words start at 1.0 and 0.0 in the original's data (the cosine and sine of
//! zero); the port has no initial value because nothing reads them before a
//! call.
//!
//! # Equivalence decisions
//!
//! - **Float order.** Every operation is `f32`, in the order of the original
//!   (R-4.5a). The sine, cosine and arcsine interpolations multiply the
//!   difference of two cells by the fraction and then add the lower cell.
//! - **Float to int.** The original truncates the angle's number of periods
//!   with `trunc.w.s`, rounds the fraction of a period with `round.w.s`, and
//!   truncates the scaled arcsine argument. All three stop the game outside
//!   the `i32` range, for NaN and for infinity (R-4.5b); each uses
//!   [`truncate_to_i32`], which panics there. The rounding goes to nearest,
//!   ties to even.
//! - **Subnormal values (B-10).** The console flushes a subnormal product to
//!   zero. An angle of about 1e-38 makes the product of the first
//!   truncation subnormal, where the port's [`truncate_to_i32`] panics
//!   while the console goes on. Listed in `docs/DEVIATIONS.md` §5 by the
//!   porting report; no caller passes such an angle.
//! - **Tiny arcsine arguments.** The arcsine takes the branch for negative
//!   arguments when the scaled argument is 0 as well as when it is below 0.
//!   An argument of magnitude below 2^-18 therefore gives minus its
//!   magnitude (about), whatever its sign, and -0.0 for zero, where a test
//!   for non-negative would give the right sign. Kept (porting report, \[G\]).

use std::fmt;
use std::sync::OnceLock;

use crate::math::float::truncate_to_i32;

/// 1 / (2π): the turns per radian. The bit pattern is that of the
/// nearest `f32`.
#[doc(alias = "D_800416B0")]
#[doc(alias = "D_800416C0")]
#[doc(alias = "D_800416CC")]
#[doc(alias = "D_800416DC")]
#[doc(alias = "D_800416EC")]
pub const INVERSE_TWO_PI: f32 = f32::from_bits(0x3E22_F983);

/// 2π as an `f32`, the radians per turn.
#[doc(alias = "D_800416B4")]
#[doc(alias = "D_800416C4")]
#[doc(alias = "D_800416D0")]
#[doc(alias = "D_800416E0")]
#[doc(alias = "D_800416F0")]
pub const TWO_PI: f32 = f32::from_bits(0x40C9_0FDB);

/// 1 / 360 as an `f32`, the turns per degree.
#[doc(alias = "D_800416B8")]
#[doc(alias = "D_800416BC")]
#[doc(alias = "D_800416C8")]
#[doc(alias = "D_800416D4")]
#[doc(alias = "D_800416E4")]
#[doc(alias = "D_800416F4")]
#[doc(alias = "D_800416FC")]
pub const INVERSE_360: f32 = f32::from_bits(0x3B36_0B61);

/// The step of the interpolation weight: the low 12 bits of the phase times
/// this give a weight from 0 up to just below 1, because the value is the
/// `f32` just below 1/4096.
#[doc(alias = "D_800416D8")]
#[doc(alias = "D_800416E8")]
#[doc(alias = "D_800416F8")]
pub const FRACTION_STEP: f32 = f32::from_bits(0x397F_FFFE);

/// π / 1024: the radians per cell of the sine table (2π / 2048).
#[doc(alias = "D_80041700")]
#[doc(alias = "D_80041708")]
pub const PI_OVER_1024: f32 = f32::from_bits(0x3B49_0FDB);

/// π / 2, the quarter turn in radians.
#[doc(alias = "D_80041704")]
pub const PI_OVER_2: f32 = f32::from_bits(0x3FC9_0FDB);

/// π / 18, the factor [`atan2_radians_times_ten`] multiplies its degrees by.
#[doc(alias = "D_8004170C")]
pub const PI_OVER_18: f32 = f32::from_bits(0x3E32_B8C2);

/// 360 degrees, the period of the degree functions.
pub const TURN_DEGREES: f32 = 360.0;
/// 180 degrees.
const HALF_TURN_DEGREES: f32 = 180.0;
/// 90 degrees.
const QUARTER_TURN_DEGREES: f32 = 90.0;
/// 270 degrees.
const THREE_QUARTER_TURN_DEGREES: f32 = 270.0;
/// The degrees per cell of the sine table, 360 / 2048.
const DEGREES_PER_CELL: f32 = 0.17578125;
/// 2^23: scales the fraction of a period (below 1) to the phase.
const PHASE_SCALE: f32 = 8_388_608.0;
/// 2^18: scales an arcsine argument to the index of the arcsine table.
const ARCSINE_SCALE: f32 = 262_144.0;
/// The tangent at a pole: 2^127, with the sign of the sine.
const TANGENT_LIMIT: f32 = f32::from_bits(0x7F00_0000);

/// Cells in the sine table: one full period.
pub const SINE_TABLE_LEN: usize = 2048;
/// Cells between a sine and the cosine of the same angle (a quarter period).
const COSINE_OFFSET: usize = SINE_TABLE_LEN / 4;
/// Words in the arcsine index table (1,792 bytes).
pub const ARCSINE_INDEX_WORDS: usize = 448;

/// Why a table could not be built from the words read from the ROM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableError {
    /// The wrong number of words.
    Length {
        table: &'static str,
        expected: usize,
        found: usize,
    },
    /// A value that the layout of the table does not allow.
    Layout {
        table: &'static str,
        what: &'static str,
    },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::Length {
                table,
                expected,
                found,
            } => write!(f, "{table}: expected {expected} words, found {found}"),
            TableError::Layout { table, what } => write!(f, "{table}: {what}"),
        }
    }
}

impl std::error::Error for TableError {}

/// A sine and a cosine of the same angle.
///
/// The original leaves the pair in two global words (cosine at
/// `D_8003CC90`, sine at `D_8003CC94`) after each call of the shared
/// routine, and the callers read the one they were not returned with
/// `func_80013788` (the cosine) or `func_800137C4` (the sine). The two
/// fields are those reads.
#[doc(alias = "D_8003CC90")]
#[doc(alias = "func_80013788")]
#[doc(alias = "func_800137C4")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SinCos {
    /// The sine.
    pub sin: f32,
    /// The cosine.
    pub cos: f32,
}

/// The sine table of the original: the sine of `k` times 2π/2048 for `k` in
/// `0..2048`, read from the ROM (D-18).
///
/// Build it with [`SineTable::from_words`] from the words at the table's
/// address and install it with [`SineTable::install`]; the functions of this
/// module read the installed table.
#[doc(alias = "D_8003D3A0")]
#[derive(Clone)]
pub struct SineTable {
    values: Box<[f32; SINE_TABLE_LEN]>,
}

impl SineTable {
    /// Builds the table from its words as the ROM holds them (the bit
    /// patterns of the `f32` values, in order).
    ///
    /// # Errors
    ///
    /// If there are not exactly [`SINE_TABLE_LEN`] words.
    pub fn from_words(words: &[u32]) -> Result<SineTable, TableError> {
        if words.len() != SINE_TABLE_LEN {
            return Err(TableError::Length {
                table: "sine table",
                expected: SINE_TABLE_LEN,
                found: words.len(),
            });
        }
        let mut values = Box::new([0.0f32; SINE_TABLE_LEN]);
        for (value, word) in values.iter_mut().zip(words) {
            *value = f32::from_bits(*word);
        }
        Ok(SineTable { values })
    }

    /// Installs the table for the whole program, once (D-18, R-4.1).
    ///
    /// Installing the same table again is accepted and does nothing.
    ///
    /// # Panics
    ///
    /// If a different table is installed already.
    pub fn install(self) {
        let installed = SINE_TABLE.get_or_init(|| self.clone());
        assert!(
            *installed == self,
            "a different sine table is installed already"
        );
    }

    /// The installed table.
    ///
    /// # Panics
    ///
    /// If no table has been installed (D-18): the game installs it at
    /// start-up from the ROM.
    pub fn installed() -> &'static SineTable {
        SINE_TABLE
            .get()
            .expect("the sine table is not installed: install it from the ROM at start-up (D-18)")
    }

    /// Linear interpolation between a cell and the next one, which wraps
    /// from the last cell to the first: the cell's value plus the difference
    /// to the next cell times `fraction`.
    fn interpolate(&self, cell: usize, fraction: f32) -> f32 {
        let lower = self.values[cell];
        let upper = self.values[(cell + 1) % SINE_TABLE_LEN];
        (upper - lower) * fraction + lower
    }
}

impl PartialEq for SineTable {
    fn eq(&self, other: &SineTable) -> bool {
        self.values
            .iter()
            .zip(other.values.iter())
            .all(|(a, b)| a.to_bits() == b.to_bits())
    }
}

impl fmt::Debug for SineTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SineTable({SINE_TABLE_LEN} cells)")
    }
}

static SINE_TABLE: OnceLock<SineTable> = OnceLock::new();

// The layout of the arcsine index table (byte offsets in its 1,792 bytes).
/// Buckets of the argument: steps of 1/64 from 0 to 1 inclusive.
const BUCKET_COUNT: usize = 65;
/// Entries of the finer map, which follows the buckets.
const REFINED_COUNT: usize = 65;
/// Byte offset of the finer map.
const REFINED_OFFSET: usize = 0x41;
/// The first bucket that the finer map handles; its 64 slots start at
/// scaled magnitude 63 * 4096, in steps of 64.
const FIRST_REFINED_BUCKET: usize = 63;
/// Ranges of the table.
const RANGE_COUNT: usize = 7;
/// Byte offset of the first range; each takes 16 bytes (three words and a
/// word that is not used).
const RANGES_OFFSET: usize = 0x84;
const RANGE_STRIDE: usize = 16;
/// Cells (16-bit sine-table indices) and the byte offset of the first.
const CELL_COUNT: usize = 774;
const CELLS_OFFSET: usize = 0xF4;

/// One range of the arcsine index: which cells a stretch of arguments maps
/// to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct IndexRange {
    /// The scaled magnitude where the range starts.
    start: u32,
    /// The index of the first entry of the range in the cell table.
    first_cell: u32,
    /// The shift that turns an offset in the range into a cell step.
    shift: u32,
}

/// The index of the arcsine of the original (`D_8003CCA0`), read from the
/// ROM and parsed into its typed parts (R-1.10, R-4.8).
///
/// For an argument scaled by 2^18 to a magnitude `m`, bucket `m >> 12`
/// names a range, or says to ask the finer map (slot `(m >> 6)` minus
/// 4032); the range gives `((m - start) >> shift) + first_cell`, which
/// indexes a table of sine-table cells.
#[doc(alias = "D_8003CCA0")]
#[derive(Clone, PartialEq, Eq)]
pub struct ArcsineIndex {
    /// The range of each bucket, `None` where the finer map decides.
    buckets: [Option<u8>; BUCKET_COUNT],
    refined: [u8; REFINED_COUNT],
    ranges: [IndexRange; RANGE_COUNT],
    cells: [u16; CELL_COUNT],
}

impl ArcsineIndex {
    /// Parses the table from its words as the ROM holds them (the table as
    /// 448 big-endian words, converted to their numeric value).
    ///
    /// # Errors
    ///
    /// If the number of words is wrong, or a value does not fit the layout:
    /// a range number that does not exist, a bucket before the 63rd that asks
    /// for the finer map, or a cell beyond the sine table.
    pub fn from_words(words: &[u32]) -> Result<ArcsineIndex, TableError> {
        const NAME: &str = "arcsine index";
        let layout = |what| TableError::Layout { table: NAME, what };
        if words.len() != ARCSINE_INDEX_WORDS {
            return Err(TableError::Length {
                table: NAME,
                expected: ARCSINE_INDEX_WORDS,
                found: words.len(),
            });
        }
        let byte = |offset: usize| (words[offset / 4] >> (24 - 8 * (offset % 4))) as u8;
        let word = |offset: usize| words[offset / 4];
        let half = |offset: usize| (words[offset / 4] >> (16 - 16 * ((offset / 2) % 2))) as u16;

        // A range number is stored as the byte offset of its record.
        let range_number = |stored: u8| -> Result<u8, TableError> {
            if stored.is_multiple_of(RANGE_STRIDE as u8)
                && usize::from(stored) / RANGE_STRIDE < RANGE_COUNT
            {
                Ok(stored / RANGE_STRIDE as u8)
            } else {
                Err(layout("a range number that does not exist"))
            }
        };

        let mut buckets = [None; BUCKET_COUNT];
        for (bucket, slot) in buckets.iter_mut().enumerate() {
            let stored = byte(bucket);
            if stored >= 0x80 {
                if bucket < FIRST_REFINED_BUCKET {
                    return Err(layout("an early bucket asks for the finer map"));
                }
            } else {
                *slot = Some(range_number(stored)?);
            }
        }
        let mut refined = [0; REFINED_COUNT];
        for (slot, entry) in refined.iter_mut().enumerate() {
            *entry = range_number(byte(REFINED_OFFSET + slot))?;
        }
        let mut ranges = [IndexRange {
            start: 0,
            first_cell: 0,
            shift: 0,
        }; RANGE_COUNT];
        for (number, range) in ranges.iter_mut().enumerate() {
            let at = RANGES_OFFSET + number * RANGE_STRIDE;
            *range = IndexRange {
                start: word(at),
                first_cell: word(at + 4),
                shift: word(at + 8),
            };
        }
        let mut cells = [0; CELL_COUNT];
        for (index, cell) in cells.iter_mut().enumerate() {
            *cell = half(CELLS_OFFSET + 2 * index);
            if usize::from(*cell) + 1 >= SINE_TABLE_LEN {
                return Err(layout("a cell beyond the sine table"));
            }
        }
        Ok(ArcsineIndex {
            buckets,
            refined,
            ranges,
            cells,
        })
    }

    /// Installs the index for the whole program, once (D-18, R-4.1).
    ///
    /// Installing the same index again is accepted and does nothing.
    ///
    /// # Panics
    ///
    /// If a different index is installed already.
    pub fn install(self) {
        let installed = ARCSINE_INDEX.get_or_init(|| self.clone());
        assert!(
            *installed == self,
            "a different arcsine index is installed already"
        );
    }

    /// The installed index.
    ///
    /// # Panics
    ///
    /// If no index has been installed.
    pub fn installed() -> &'static ArcsineIndex {
        ARCSINE_INDEX.get().expect(
            "the arcsine index is not installed: install it from the ROM at start-up (D-18)",
        )
    }

    /// The sine-table cell an argument of scaled magnitude `magnitude` falls
    /// in.
    ///
    /// # Panics
    ///
    /// For a magnitude beyond the table's domain, where the original reads
    /// memory past the table.
    fn cell_of(&self, magnitude: u32) -> usize {
        let Some(&bucket) = self.buckets.get((magnitude >> 12) as usize) else {
            outside_the_index()
        };
        let range_number = match bucket {
            Some(number) => number,
            None => {
                let slot = (magnitude >> 6).checked_sub(64 * FIRST_REFINED_BUCKET as u32);
                let Some(&number) = slot.and_then(|slot| self.refined.get(slot as usize)) else {
                    outside_the_index()
                };
                number
            }
        };
        let range = self.ranges[usize::from(range_number)];
        let index = (magnitude.wrapping_sub(range.start) >> (range.shift & 31))
            .wrapping_add(range.first_cell);
        let Some(&cell) = self.cells.get(index as usize) else {
            outside_the_index()
        };
        usize::from(cell)
    }
}

/// Where the original reads memory past the index table.
fn outside_the_index() -> ! {
    panic!("the arcsine argument is outside the index table, which the original reads past")
}

impl fmt::Debug for ArcsineIndex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ArcsineIndex({CELL_COUNT} cells)")
    }
}

static ARCSINE_INDEX: OnceLock<ArcsineIndex> = OnceLock::new();

/// Rounds to the nearest integer, ties to even, like `round.w.s`; panics
/// where the console stops the game (outside the `i32` range, NaN, infinity).
fn round_to_i32(value: f32) -> i32 {
    truncate_to_i32(value.round_ties_even())
}

/// The part of an angle that the table lookup uses: the remainder after
/// whole periods, as a fraction of a period, scaled by 2^23 and rounded.
///
/// The low 12 bits are the interpolation weight and the next 11 bits the
/// cell of the table (a negative remainder wraps in two's complement, so
/// it selects the cells at the end of the table).
fn phase(angle: f32, inverse_period: f32, period: f32) -> u32 {
    let whole_periods = truncate_to_i32(angle * inverse_period) as f32;
    let remainder = angle - whole_periods * period;
    let fraction_of_period = remainder * inverse_period;
    round_to_i32(fraction_of_period * PHASE_SCALE) as u32
}

/// The interpolation weight of a phase: its low 12 bits as a number from 0
/// up to just below 1.
fn weight(phase: u32) -> f32 {
    (phase & 0xFFF) as f32 * FRACTION_STEP
}

/// The sine-table cell of a phase.
fn sine_cell(phase: u32) -> usize {
    ((phase >> 12) & 0x7FF) as usize
}

/// The cell of the cosine: a quarter period on.
fn cosine_cell(phase: u32) -> usize {
    (sine_cell(phase) + COSINE_OFFSET) % SINE_TABLE_LEN
}

/// Wraps `angle` into one period: the remainder after the whole periods
/// that fit (truncated towards zero), moved up by a period if negative.
fn wrap_to_period(angle: f32, inverse_period: f32, period: f32) -> f32 {
    let whole_periods = truncate_to_i32(angle * inverse_period) as f32;
    let remainder = angle - whole_periods * period;
    if remainder < 0.0 {
        remainder + period
    } else {
        remainder
    }
}

/// Wraps an angle in radians into `[0, 2π]`.
///
/// The result can equal 2π: a remainder just below zero is moved up by 2π
/// and rounds to it. Used by the wave effects.
///
/// # Panics
///
/// If the angle is so large that its number of turns does not fit an `i32`
/// (about 1.35e10 radians), where the console stops (R-4.5b).
#[doc(alias = "func_800136D0")]
pub fn normalize_radians(angle: f32) -> f32 {
    wrap_to_period(angle, INVERSE_TWO_PI, TWO_PI)
}

/// Wraps an angle in degrees into `[0, 360]` (the original's header calls
/// it `mlNormalizeAngle`).
///
/// The result can equal 360, as for [`normalize_radians`]. About 330
/// call sites.
///
/// # Panics
///
/// If the number of turns does not fit an `i32` (about 7.7e11 degrees).
#[doc(alias = "func_800136E4")]
pub fn normalize_degrees(angle: f32) -> f32 {
    wrap_to_period(angle, INVERSE_360, TURN_DEGREES)
}

/// Wraps an angle in degrees into `[-180, 180)`: the remainder after whole
/// turns, then 360 subtracted from 180 or more and added to less than -180.
/// The original's header calls it `mlAbsNormalized`, but it keeps the sign.
///
/// # Panics
///
/// As [`normalize_degrees`].
#[doc(alias = "func_80013728")]
pub fn normalize_degrees_signed(angle: f32) -> f32 {
    let whole_turns = truncate_to_i32(angle * INVERSE_360) as f32;
    let remainder = angle - whole_turns * TURN_DEGREES;
    if remainder < HALF_TURN_DEGREES {
        if remainder < -HALF_TURN_DEGREES {
            remainder + TURN_DEGREES
        } else {
            remainder
        }
    } else {
        remainder - TURN_DEGREES
    }
}

/// The sine and cosine of an angle, from the table, for a period given by
/// its inverse and its length.
#[doc(alias = "func_80013818")]
fn sin_cos(angle: f32, inverse_period: f32, period: f32) -> SinCos {
    let table = SineTable::installed();
    let phase = phase(angle, inverse_period, period);
    let weight = weight(phase);
    SinCos {
        sin: table.interpolate(sine_cell(phase), weight),
        cos: table.interpolate(cosine_cell(phase), weight),
    }
}

/// The sine and cosine of an angle in radians.
///
/// `func_80013798` returns the cosine and `func_800137D4` the sine; both
/// leave the pair in the global words that [`SinCos`] describes.
///
/// # Panics
///
/// If the angle's number of turns does not fit an `i32` (about 1.35e10
/// radians), or if no sine table is installed.
#[doc(alias = "func_80013798")]
#[doc(alias = "func_800137D4")]
pub fn sin_cos_radians(angle: f32) -> SinCos {
    sin_cos(angle, INVERSE_TWO_PI, TWO_PI)
}

/// The sine and cosine of an angle in degrees.
///
/// `func_800137AC` returns the cosine and `func_800137F4` the sine; both
/// leave the pair in the global words that [`SinCos`] describes.
///
/// # Panics
///
/// If the angle's number of turns does not fit an `i32` (about 7.7e11
/// degrees), or if no sine table is installed.
#[doc(alias = "func_800137AC")]
#[doc(alias = "func_800137F4")]
pub fn sin_cos_degrees(angle: f32) -> SinCos {
    sin_cos(angle, INVERSE_360, TURN_DEGREES)
}

/// The cosine of an angle in radians; leaves the global words alone.
///
/// # Panics
///
/// As [`sin_cos_radians`].
#[doc(alias = "func_800138BC")]
pub fn cos_radians(angle: f32) -> f32 {
    let phase = phase(angle, INVERSE_TWO_PI, TWO_PI);
    SineTable::installed().interpolate(cosine_cell(phase), weight(phase))
}

/// The cosine of an angle in degrees; leaves the global words alone.
///
/// # Panics
///
/// As [`sin_cos_degrees`].
#[doc(alias = "func_800138D0")]
pub fn cos_degrees(angle: f32) -> f32 {
    let phase = phase(angle, INVERSE_360, TURN_DEGREES);
    SineTable::installed().interpolate(cosine_cell(phase), weight(phase))
}

/// The sine of an angle in radians; leaves the global words alone.
///
/// # Panics
///
/// As [`sin_cos_radians`].
#[doc(alias = "func_8001395C")]
pub fn sin_radians(angle: f32) -> f32 {
    let phase = phase(angle, INVERSE_TWO_PI, TWO_PI);
    SineTable::installed().interpolate(sine_cell(phase), weight(phase))
}

/// The sine of an angle in degrees; leaves the global words alone. About
/// 130 call sites.
///
/// # Panics
///
/// As [`sin_cos_degrees`].
#[doc(alias = "func_80013970")]
pub fn sin_degrees(angle: f32) -> f32 {
    let phase = phase(angle, INVERSE_360, TURN_DEGREES);
    SineTable::installed().interpolate(sine_cell(phase), weight(phase))
}

/// The tangent of an angle in degrees: the sine over the cosine, and at a
/// pole (a cosine that is exactly zero) plus or minus 2^127 by the sign of
/// the sine.
///
/// The original also leaves the sine and cosine in the global words that
/// [`SinCos`] describes; no caller reads them after a tangent, and the port
/// does not model that write.
///
/// # Panics
///
/// As [`sin_cos_degrees`].
#[doc(alias = "func_800139F8")]
pub fn tan_degrees(angle: f32) -> f32 {
    let SinCos { sin, cos } = sin_cos_degrees(angle);
    if cos == 0.0 {
        if sin < 0.0 {
            -TANGENT_LIMIT
        } else {
            TANGENT_LIMIT
        }
    } else {
        sin / cos
    }
}

/// The arcsine of `x` as a number of sine-table cells times `unit`: the
/// cell `x` falls in, plus the fraction of the way to the next cell,
/// times `unit`. A negative `x` gives the negative of the result for its
/// magnitude.
///
/// # Panics
///
/// If the scaled argument does not fit an `i32` (|x| of about 8192 and
/// more), or lies outside the table's domain (see the module
/// documentation), or if a table is not installed.
#[doc(alias = "func_80013ABC")]
fn arcsin_cells(x: f32, unit: f32) -> f32 {
    let index = ArcsineIndex::installed();
    let table = SineTable::installed();
    let scaled = truncate_to_i32(ARCSINE_SCALE * x);
    let (x, unit, magnitude) = if scaled > 0 {
        (x, unit, scaled as u32)
    } else {
        (x.abs(), -unit, (scaled as u32).wrapping_neg())
    };
    let cell = index.cell_of(magnitude);
    let lower = table.values[cell];
    let upper = table.values[cell + 1];
    let offset = x - lower;
    let step = upper - lower;
    let position = offset / step + cell as f32;
    position * unit
}

/// The arccosine of `x` in radians: a quarter turn minus [`arcsin_radians`].
///
/// # Panics
///
/// As [`arcsin_radians`].
#[doc(alias = "func_80013A5C")]
pub fn arccos_radians(x: f32) -> f32 {
    PI_OVER_2 - arcsin_cells(x, PI_OVER_1024)
}

/// The arccosine of `x` in degrees: 90 minus [`arcsin_degrees`].
///
/// # Panics
///
/// As [`arcsin_degrees`].
#[doc(alias = "func_80013A7C")]
pub fn arccos_degrees(x: f32) -> f32 {
    QUARTER_TURN_DEGREES - arcsin_cells(x, DEGREES_PER_CELL)
}

/// The arcsine of `x` in radians, from the sine table and the arcsine
/// index: between -π/2 and π/2 for `x` between -1 and 1.
///
/// An `x` of magnitude below 2^-18 gives about minus its magnitude, whatever
/// its sign, and -0.0 for zero (see the module documentation).
///
/// # Panics
///
/// If `x` scaled by 2^18 does not fit an `i32` (about 8192 and more, or
/// NaN), or lies beyond the table's domain (see the module documentation),
/// or if a table is not installed.
#[doc(alias = "func_80013AA0")]
pub fn arcsin_radians(x: f32) -> f32 {
    arcsin_cells(x, PI_OVER_1024)
}

/// The arcsine of `x` in degrees: between -90 and 90 for `x` between -1 and
/// 1. Otherwise as [`arcsin_radians`].
///
/// # Panics
///
/// As [`arcsin_radians`].
#[doc(alias = "func_80013AAC")]
pub fn arcsin_degrees(x: f32) -> f32 {
    arcsin_cells(x, DEGREES_PER_CELL)
}

/// The angle of the vector (`x`, `y`) in degrees, from 0 to 360, where
/// `hypot` is the vector's length as the caller has it: the arcsine of
/// `y / hypot`, mirrored for a negative `x`. The original's header calls it
/// `atan2?` with the amplitude as the third argument; the stick code passes
/// the stick's distance.
///
/// The axes are handled first: `y == 0` gives 0 (180 for a negative `x`),
/// and otherwise `x == 0` gives 90 (270 for `y` not above zero). The result
/// can equal 360, as for [`normalize_degrees`].
///
/// # Panics
///
/// As [`arcsin_degrees`] for `y / hypot`: a `hypot` smaller than `|y|` takes
/// the argument out of the table's domain.
#[doc(alias = "func_80013B70")]
pub fn atan2_degrees_with_hypot(y: f32, x: f32, hypot: f32) -> f32 {
    if y == 0.0 {
        return if 0.0 <= x { 0.0 } else { HALF_TURN_DEGREES };
    }
    if x == 0.0 {
        return if 0.0 < y {
            QUARTER_TURN_DEGREES
        } else {
            THREE_QUARTER_TURN_DEGREES
        };
    }
    let mut angle = arcsin_cells(y / hypot, DEGREES_PER_CELL);
    if x < 0.0 {
        angle = HALF_TURN_DEGREES - angle;
    }
    if angle < 0.0 {
        TURN_DEGREES + angle
    } else {
        angle
    }
}

/// The angle of the vector (`x`, `y`) in degrees, from 0 to 360, with the
/// vector's length computed here (square root of the sum of squares).
///
/// # Panics
///
/// As [`atan2_degrees_with_hypot`] (the computed length cannot be smaller
/// than `|y|`, except where the squares overflow or underflow).
#[doc(alias = "func_80013B7C")]
pub fn atan2_degrees(y: f32, x: f32) -> f32 {
    let hypot = (x * x + y * y).sqrt();
    atan2_degrees_with_hypot(y, x, hypot)
}

/// The angle of the vector (`x`, `y`) in radians times ten: the angle in
/// degrees from [`atan2_degrees`] times π/18. The only caller computes the
/// coefficient of a low-pass filter from the cutoff and the sample rate.
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_80013C48")]
pub fn atan2_radians_times_ten(y: f32, x: f32) -> f32 {
    atan2_degrees(y, x) * PI_OVER_18
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sine table of the tests: `f32::sin`, with the quarter points
    /// exact. Not the game's table.
    fn synthetic_sine_words() -> Vec<u32> {
        (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect()
    }

    fn put_byte(words: &mut [u32], offset: usize, value: u8) {
        let shift = 24 - 8 * (offset % 4);
        words[offset / 4] = (words[offset / 4] & !(0xFF << shift)) | (u32::from(value) << shift);
    }

    fn put_half(words: &mut [u32], offset: usize, value: u16) {
        let shift = 16 - 16 * ((offset / 2) % 2);
        words[offset / 4] = (words[offset / 4] & !(0xFFFF << shift)) | (u32::from(value) << shift);
    }

    /// An index of the tests: one range for everything, 512 steps over the
    /// argument 0 to 1, each mapped to the cell of the synthetic table below
    /// its start. Not the game's table.
    fn synthetic_index_words(sine: &[u32]) -> Vec<u32> {
        let mut words = vec![0u32; ARCSINE_INDEX_WORDS];
        for bucket in FIRST_REFINED_BUCKET..BUCKET_COUNT {
            put_byte(&mut words, bucket, 0xFF);
        }
        // Range 0: start 0, first cell 0, shift 9 (words at 0x84, 0x88, 0x8C).
        words[RANGES_OFFSET / 4 + 2] = 9;
        for index in 0..=513usize {
            let argument = index as f32 / 512.0;
            let cell = (0..512usize)
                .rev()
                .find(|&c| f32::from_bits(sine[c]) <= argument)
                .unwrap_or(0)
                .min(511);
            put_half(&mut words, CELLS_OFFSET + 2 * index, cell as u16);
        }
        words
    }

    fn install_synthetic() {
        let sine = synthetic_sine_words();
        let index = synthetic_index_words(&sine);
        SineTable::from_words(&sine).unwrap().install();
        ArcsineIndex::from_words(&index).unwrap().install();
    }

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn constants_match_their_expressions() {
        let pi = std::f32::consts::PI;
        assert!(close(INVERSE_TWO_PI, 1.0 / (2.0 * pi), 1e-8));
        assert!(close(TWO_PI, 2.0 * pi, 1e-6));
        assert!(close(INVERSE_360, 1.0 / 360.0, 1e-10));
        assert!(close(PI_OVER_2, pi / 2.0, 1e-6));
        assert!(close(PI_OVER_18, pi / 18.0, 5e-8));
        assert!(close(PI_OVER_1024, pi / 1024.0, 1e-9));
        let step = std::hint::black_box(FRACTION_STEP);
        assert!(step < 1.0 / 4096.0 && step > 0.999 / 4096.0);
        assert_eq!(DEGREES_PER_CELL, 360.0 / SINE_TABLE_LEN as f32);
        assert_eq!(TANGENT_LIMIT, 2f32.powi(127));
        assert_eq!(PHASE_SCALE, 2f32.powi(23));
        assert_eq!(ARCSINE_SCALE, 2f32.powi(18));
    }

    #[test]
    fn normalizes_into_one_turn() {
        assert_eq!(normalize_degrees(370.0), 10.0);
        assert_eq!(normalize_degrees(-10.0), 350.0);
        assert_eq!(normalize_degrees(720.0), 0.0);
        assert_eq!(normalize_degrees(0.0).to_bits(), 0);
        // A remainder just below zero is moved up and can round to a full turn.
        assert_eq!(normalize_degrees(-1e-9), 360.0);
        assert_eq!(normalize_radians(-1e-9), TWO_PI);
        let wrapped = normalize_radians(7.0);
        assert!(close(wrapped, 7.0 - TWO_PI, 1e-6));
    }

    #[test]
    fn normalizes_into_a_signed_turn() {
        assert_eq!(normalize_degrees_signed(190.0), -170.0);
        assert_eq!(normalize_degrees_signed(-190.0), 170.0);
        assert_eq!(normalize_degrees_signed(180.0), -180.0);
        assert_eq!(normalize_degrees_signed(-180.0), -180.0);
        assert_eq!(normalize_degrees_signed(540.0), -180.0);
        assert_eq!(normalize_degrees_signed(179.0), 179.0);
        assert_eq!(normalize_degrees_signed(-359.0), 1.0);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn normalizing_a_huge_angle_traps() {
        normalize_degrees(1.0e12);
    }

    #[test]
    fn sine_and_cosine_from_the_table() {
        install_synthetic();
        let quarter = sin_cos_degrees(90.0);
        assert_eq!(quarter.sin, 1.0);
        assert_eq!(quarter.cos, 0.0);
        let half = sin_cos_degrees(180.0);
        assert_eq!(half.sin, 0.0);
        assert_eq!(half.cos, -1.0);
        let radians = sin_cos_radians(1.0);
        assert!(close(radians.sin, 1.0f32.sin(), 1e-5));
        assert!(close(radians.cos, 1.0f32.cos(), 1e-5));
        // The single-value versions agree with the pair.
        for angle in [-700.0, -90.0, -0.01, 0.0, 0.1, 45.0, 359.99, 400.0] {
            let pair = sin_cos_degrees(angle);
            assert_eq!(sin_degrees(angle).to_bits(), pair.sin.to_bits());
            assert_eq!(cos_degrees(angle).to_bits(), pair.cos.to_bits());
        }
        for angle in [-7.0, -0.001, 0.0, 1.0, 6.0, 9.0] {
            let pair = sin_cos_radians(angle);
            assert_eq!(sin_radians(angle).to_bits(), pair.sin.to_bits());
            assert_eq!(cos_radians(angle).to_bits(), pair.cos.to_bits());
        }
    }

    #[test]
    fn the_last_cell_interpolates_towards_the_first() {
        install_synthetic();
        // 359.99 degrees lies in the last cell, whose upper neighbour is cell 0.
        let value = sin_degrees(359.99);
        assert!(close(value, -(0.01f32.to_radians()), 1e-4), "{value}");
        assert!(value < 0.0);
        let cosine = cos_degrees(359.99);
        assert!(close(cosine, 1.0, 1e-5));
    }

    #[test]
    fn a_negative_angle_uses_the_cells_below_the_period() {
        install_synthetic();
        assert!(close(sin_degrees(-30.0), -0.5, 1e-4));
        assert!(close(cos_degrees(-60.0), 0.5, 1e-4));
        assert!(close(sin_degrees(750.0), 0.5, 1e-4));
    }

    #[test]
    fn the_tangent_clamps_at_a_pole() {
        install_synthetic();
        assert!(close(tan_degrees(45.0), 1.0, 1e-3));
        // The synthetic table has an exact zero where the cosine of 90 is.
        assert_eq!(tan_degrees(90.0), TANGENT_LIMIT);
        assert_eq!(tan_degrees(270.0), -TANGENT_LIMIT);
    }

    #[test]
    fn arcsine_and_arccosine_from_the_index() {
        install_synthetic();
        assert!(
            close(arcsin_degrees(0.5), 30.0, 0.01),
            "{}",
            arcsin_degrees(0.5)
        );
        assert!(close(arcsin_degrees(-0.5), -30.0, 0.01));
        assert!(close(arccos_degrees(0.5), 60.0, 0.01));
        assert!(close(
            arcsin_radians(0.5),
            std::f32::consts::FRAC_PI_6,
            1e-4
        ));
        assert!(close(
            arccos_radians(0.5),
            std::f32::consts::FRAC_PI_3,
            1e-4
        ));
        // Odd function, bit for bit apart from the sign.
        for x in [0.001, 0.1, 0.3, 0.7, 0.9, 0.99] {
            assert_eq!(
                arcsin_degrees(-x).to_bits(),
                (-arcsin_degrees(x)).to_bits(),
                "{x}"
            );
        }
        // A magnitude below 2^-18 takes the branch of negative arguments:
        // minus the magnitude for both signs, -0.0 for both zeros.
        assert_eq!(arcsin_degrees(0.0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(arcsin_degrees(-0.0).to_bits(), (-0.0f32).to_bits());
        assert!(arcsin_degrees(1.0e-6) < 0.0);
        assert!(arcsin_degrees(-1.0e-6) < 0.0);
        assert!(arcsin_degrees(5.0e-6) > 0.0);
    }

    #[test]
    fn the_angle_of_a_vector() {
        install_synthetic();
        assert_eq!(atan2_degrees(0.0, 1.0), 0.0);
        assert_eq!(atan2_degrees(0.0, -1.0), 180.0);
        assert_eq!(atan2_degrees(1.0, 0.0), 90.0);
        assert_eq!(atan2_degrees(-1.0, 0.0), 270.0);
        assert!(close(atan2_degrees(1.0, 1.0), 45.0, 0.05));
        assert!(close(atan2_degrees(1.0, -1.0), 135.0, 0.05));
        assert!(close(atan2_degrees(-1.0, -1.0), 225.0, 0.05));
        assert!(close(atan2_degrees(-1.0, 1.0), 315.0, 0.05));
        assert!(close(
            atan2_degrees_with_hypot(3.0, 4.0, 5.0),
            36.869_9,
            0.05
        ));
        assert!(close(
            atan2_radians_times_ten(1.0, 1.0),
            45.0 * PI_OVER_18,
            0.01
        ));
    }

    #[test]
    #[should_panic(expected = "outside")]
    fn an_arcsine_argument_beyond_the_domain_panics() {
        install_synthetic();
        arcsin_degrees(1.01);
    }

    #[test]
    fn installing_twice_is_fine_and_a_different_table_is_refused() {
        install_synthetic();
        install_synthetic();
        let mut words = synthetic_sine_words();
        words[3] ^= 1;
        let different = SineTable::from_words(&words).unwrap();
        let refused = std::panic::catch_unwind(|| different.install());
        assert!(refused.is_err());
    }

    #[test]
    fn tables_are_checked_when_they_are_built() {
        assert_eq!(
            SineTable::from_words(&[0; 5]).unwrap_err(),
            TableError::Length {
                table: "sine table",
                expected: SINE_TABLE_LEN,
                found: 5
            }
        );
        let sine = synthetic_sine_words();
        let good = synthetic_index_words(&sine);
        assert!(ArcsineIndex::from_words(&good).is_ok());
        assert!(matches!(
            ArcsineIndex::from_words(&good[1..]),
            Err(TableError::Length { .. })
        ));
        // A range number that does not exist (record 7).
        let mut bad = good.clone();
        put_byte(&mut bad, 3, 0x70);
        assert!(matches!(
            ArcsineIndex::from_words(&bad),
            Err(TableError::Layout { .. })
        ));
        // An early bucket that asks for the finer map.
        let mut bad = good.clone();
        put_byte(&mut bad, 5, 0xFF);
        assert!(matches!(
            ArcsineIndex::from_words(&bad),
            Err(TableError::Layout { .. })
        ));
        // A cell beyond the sine table (a cell is used with the one after it).
        let mut bad = good.clone();
        put_half(&mut bad, CELLS_OFFSET + 4, 2047);
        assert!(matches!(
            ArcsineIndex::from_words(&bad),
            Err(TableError::Layout { .. })
        ));
        // The last cell that has a neighbour, and the lowest byte that asks for
        // the finer map, are accepted.
        let mut edge = good;
        put_half(&mut edge, CELLS_OFFSET + 4, 2046);
        put_byte(&mut edge, FIRST_REFINED_BUCKET, 0x80);
        assert!(ArcsineIndex::from_words(&edge).is_ok());
    }

    #[test]
    fn a_different_arcsine_index_is_refused() {
        install_synthetic();
        let sine = synthetic_sine_words();
        let mut words = synthetic_index_words(&sine);
        // One cell of the index differs.
        put_half(&mut words, CELLS_OFFSET + 2 * 10, 3);
        let different = ArcsineIndex::from_words(&words).unwrap();
        let refused = std::panic::catch_unwind(|| different.install());
        assert!(refused.is_err());
    }

    #[test]
    fn rounding_goes_to_the_nearest_even() {
        assert_eq!(round_to_i32(0.5), 0);
        assert_eq!(round_to_i32(1.5), 2);
        assert_eq!(round_to_i32(2.5), 2);
        assert_eq!(round_to_i32(-0.5), 0);
        assert_eq!(round_to_i32(-1.5), -2);
        assert_eq!(round_to_i32(-2.5), -2);
    }
}
