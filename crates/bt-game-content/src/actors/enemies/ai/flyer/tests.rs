use super::*;

#[test]
fn the_flag_byte_holds_the_kind_and_the_way_home() {
    let mut flags = FlyerFlags(0x07);
    flags.set_kind(FlyerKind(0x1A));
    assert_eq!(flags.0, 0xA7, "the kind's low four bits; the others stay");
    assert_eq!(flags.kind(), FlyerKind(0xA));
    assert!(!flags.away_from_home());
    flags.set_away_from_home(true);
    assert_eq!(flags.0, 0xAF);
    assert!(flags.away_from_home());
    flags.set_away_from_home(false);
    assert_eq!(flags.0, 0xA7);
}
