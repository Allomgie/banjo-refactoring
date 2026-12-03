//! Unit tests of the talon trot's own helpers (the behaviour against the original is the oracle's).

use super::*;

#[test]
fn the_scratch_views_keep_their_places() {
    let mut scratch = StateScratch::default();
    set_trot_landing_phase(&mut scratch, 3);
    set_trot_on_wall(&mut scratch, true);
    set_trot_end_requested(&mut scratch, true);
    set_trot_slide_lock(&mut scratch, 0.5);
    assert_eq!(scratch.words[..3], [3, 1, 1]);
    assert_eq!(scratch.floats[0], 0.5);
    assert_eq!(trot_landing_phase(&scratch), 3);
    assert!(trot_on_wall(&scratch));
    assert!(trot_end_requested(&scratch));
    assert_eq!(trot_slide_lock(&scratch), 0.5);
}

#[test]
fn any_nonzero_word_counts_as_set() {
    let mut scratch = StateScratch::default();
    scratch.words[1] = 0x100;
    scratch.words[2] = u32::MAX;
    assert!(trot_on_wall(&scratch));
    assert!(trot_end_requested(&scratch));
    set_trot_on_wall(&mut scratch, false);
    set_trot_end_requested(&mut scratch, false);
    assert_eq!(scratch.words[..3], [0, 0, 0]);
}

#[test]
fn a_landing_phase_beyond_the_arms_stays_as_it_is() {
    let mut scratch = StateScratch::default();
    set_trot_landing_phase(&mut scratch, u32::MAX);
    assert_eq!(trot_landing_phase(&scratch), u32::MAX);
}

#[test]
fn the_states_names_are_the_tables_rows() {
    assert_eq!(PlayerStateId::TALON_TROT_IDLE, PlayerStateId(0x15));
    assert_eq!(PlayerStateId::TALON_TROT_WALK, PlayerStateId(0x16));
    assert_eq!(PlayerStateId::TALON_TROT_JUMP, PlayerStateId(8));
    assert_eq!(PlayerStateId::TALON_TROT_END, PlayerStateId(0x17));
    assert_eq!(PlayerStateId::TALON_TROT_SLIDE, PlayerStateId(0x45));
    assert_eq!(PlayerStateId::TALON_TROT_FALL, PlayerStateId(0x71));
}
