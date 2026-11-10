//! Acceptance test of `bt_assets::sound` against the developer's ROM (R-1.6):
//! the start-up code reads the instrument table within the capacities the
//! port keeps (R-4.11), every wave of every instrument has a slot in the
//! lookup table, and the wave records lie inside the sample table. Skipped
//! without a ROM: set `BT_ROM` to the path of the NTSC-U ROM (a `.z64` file).
//! Nothing of the ROM is written anywhere. That the port reads it exactly as
//! the original does is the oracle test of the runner
//! (`port_tests/tests/assets_sound.rs`).

use bt_assets::sound::{
    INSTRUMENT_CAPACITY, INSTRUMENT_TABLE_ROM, Pool, PoolLimits, SAMPLE_DATA_ROM, SoundBanks,
    WAVE_INDEX_CAPACITY, WAVE_RECORD_SIZE, WAVE_SLOTS,
};
use bt_core::time::FrameCounter;
use bt_rom::read::RomImage;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

#[test]
fn the_instrument_table_fits_the_capacities_and_every_wave_can_be_cached() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let image = RomImage(&bytes);
    // Each pool gets the whole cache here: the test loads every wave it
    // can without eviction. The game's limits come from the core2 data and
    // are compared by the oracle test.
    let all = WAVE_SLOTS as i32;
    let limits = PoolLimits::from_words([0, 0], [all, all]).unwrap();
    let mut banks = SoundBanks::new(limits);
    banks.init(&image);

    let count = banks.instrument_count();
    assert!(
        (1..=INSTRUMENT_CAPACITY as i32).contains(&count),
        "{count} instruments"
    );
    let mut total = 0i32;
    for index in 0..count as usize {
        let waves = i32::from(banks.instrument_wave_count(index));
        assert!(waves >= 0, "instrument {index}");
        assert_eq!(
            i32::from(banks.first_wave[index]),
            total,
            "instrument {index}"
        );
        total += waves;
    }
    assert!(
        total as usize <= WAVE_INDEX_CAPACITY,
        "{total} waves in the table, capacity {WAVE_INDEX_CAPACITY}"
    );
    println!(
        "{count} instruments, {total} waves (capacities {INSTRUMENT_CAPACITY} and {WAVE_INDEX_CAPACITY})"
    );

    // The wave records end where the sample data begin, or before.
    let records_end = u64::from(banks.wave_records_rom) + total as u64 * WAVE_RECORD_SIZE as u64;
    assert!(
        records_end <= u64::from(SAMPLE_DATA_ROM),
        "wave records end at {records_end:#x}"
    );
    assert!(banks.wave_records_rom > INSTRUMENT_TABLE_ROM);

    // Every wave loads (in a pool of its own, so that nothing is evicted) and
    // its sample address points into the sample data.
    let frames = FrameCounter::from_frames(1);
    for pool in [Pool::SoundEffects, Pool::Sequences] {
        let mut banks = banks.clone();
        let mut loaded = 0usize;
        'instruments: for instrument in 0..count {
            for wave in 0..i32::from(banks.instrument_wave_count(instrument as usize)) {
                if loaded == limits.capacity(pool) as usize {
                    break 'instruments;
                }
                let slot = banks.wave(&image, &frames, instrument, wave, pool);
                let address = banks.waves[slot.index()].sample_address();
                assert!(
                    address >= SAMPLE_DATA_ROM,
                    "instrument {instrument} wave {wave}"
                );
                assert!((address as usize) < bytes.len());
                loaded += 1;
            }
        }
        assert_eq!(banks.used_count[pool.index()] as usize, loaded);
    }
}
