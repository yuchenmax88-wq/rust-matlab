use ruat::engineering_project::mixed_workspace::MixedWorkspace as W;
const DB: &str = include_str!("../validation/fixtures/g3_sine_sources/mixed.tsv");
const DECK: &str = include_str!("../validation/fixtures/g3_sine_sources/mixed.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_sine_sources/mixed.lock");
#[test]
fn harmonic_quantities_require_their_physical_kind_and_exact_si_conversion() {
    W::pack(DB, DECK, MAP).unwrap();
    let aliases = DB
        .replace("47\tHz", "0.047\tkHz")
        .replace("30\tdeg", &format!("{}\trad", 30.0_f64.to_radians()))
        .replace(
            "240\trad/s",
            &format!("{}\tHz", 240.0 / std::f64::consts::TAU),
        )
        .replace("-0.4\tmA", "-0.0004\tA");
    W::pack(&aliases, DECK, MAP).unwrap();
    for bad in [
        DB.replace("47\tHz", "47\t1/s"),
        DB.replace("47\tHz", "47\trad/s"),
        DB.replace("30\tdeg", "30\t1"),
        DB.replace("30\tdeg", "30\trad"),
        DB.replace("240\trad/s", "240\tHz"),
        DB.replace("240\trad/s", "240\t1/s"),
        DB.replace("-0.75\trad", "-0.75\t1"),
        DB.replace("vRate\t1", "vRate\t2"),
    ] {
        assert!(W::pack(&bad, DECK, MAP).is_err());
    }
}
#[test]
fn harmonic_sources_retain_ports_sampling_and_ranges() {
    for bad in [
        DECK.replace("Vdrive U Z", "Vdrive Z U"),
        DECK.replace("Idrive T Z", "Idrive Z T"),
        DECK.replace("1.3 V", "-1.3 V"),
        DECK.replace("47 Hz", "0 Hz"),
        DECK.replace("30 deg", "361 deg"),
        DECK.replace("240 rad/s", "240 1/s"),
        DECK.replace("0.000030517578125 s", "0.001 s"),
    ] {
        assert!(W::pack(DB, &bad, MAP).is_err());
    }
    for bad in [
        MAP.replace("voltage-sine:peak", "dc-voltage"),
        MAP.replace("current-sine:offset", "voltage-sine:offset"),
        MAP.replace("current-sine:frequency", "current-sine:phase"),
        MAP.replace("current-sine:phase", "phase"),
    ] {
        assert!(W::pack(DB, DECK, &bad).is_err());
    }
}
#[test]
fn frequency_lock_compares_both_retained_coordinates_not_a_rounded_surrogate() {
    let a = 47_f64;
    assert_eq!(
        a * std::f64::consts::TAU,
        a.next_up() * std::f64::consts::TAU
    );
    let original = 240_f64;
    assert_eq!(
        original / std::f64::consts::TAU,
        original.next_up() / std::f64::consts::TAU
    );
    assert!(W::pack(&DB.replace("47\tHz", "47.00000000000001\tHz"), DECK, MAP).is_err());
    assert!(
        W::pack(
            &DB.replace("240\trad/s", "240.00000000000003\trad/s"),
            DECK,
            MAP
        )
        .is_err()
    );
}
