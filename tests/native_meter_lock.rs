use ruat::engineering_project::mixed_workspace::MixedWorkspace as W;
const DB: &str = include_str!("../validation/fixtures/g3_meter_control/meter.tsv");
const DECK: &str = include_str!("../validation/fixtures/g3_meter_control/meter.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_meter_control/meter.lock");
#[test]
fn named_current_meter_is_a_structural_port_not_a_dummy_scalar() {
    let p = W::pack(DB, DECK, MAP).unwrap();
    let info = p.inspect().unwrap();
    assert!(info.contains("native-oriented-with-meters"));
    assert!(info.contains("\"checked_scalar_locks\":14"));
    for m in [
        MAP.replace("current-meter M X Z\n", ""),
        MAP.replace("current-meter M2 K Z", "current-meter M K Z"),
        MAP.replace("current-meter M2 K Z", "current-meter M2 Z K"),
        MAP.replace(
            "current-meter M X Z\ncurrent-meter M2 K Z",
            "current-meter M2 K Z\ncurrent-meter M X Z",
        ),
        MAP.replace(
            "ruat-mixed-bindings 3\nprofile native-oriented-with-meters",
            "ruat-mixed-bindings 2\nprofile native-oriented-scalars",
        ),
    ] {
        assert!(W::pack(DB, DECK, &m).is_err());
    }
}
#[test]
fn gain_dimensions_roles_terminals_and_reference_id_cannot_be_swapped() {
    for m in [
        MAP.replace("F:Z:Y:meter:M:X:Z", "F:Y:Z:meter:M:X:Z"),
        MAP.replace("H:W:Z:meter:M:X:Z", "H:W:Z:meter:M2:K:Z"),
        MAP.replace("transresistance", "transconductance"),
    ] {
        assert!(W::pack(DB, DECK, &m).is_err());
    }
    for d in [
        DB.replace("-300\tV/A", "-300\tohm"),
        DB.replace("-300\tV/A", "-300\tV*A^-1"),
        DB.replace("-1.25\t1", "-1.25\trad"),
        DB.replace("-300\tV/A", "-300\tS"),
        DB.replace("-300\tV/A", "-300\t1"),
    ] {
        assert!(W::pack(&d, DECK, MAP).is_err());
    }
    let bad = DECK.replace("F Z Y M -1.25", "F Z Y M2 -1.25");
    assert!(W::pack(DB, &bad, MAP).is_err());
    W::pack(
        DB,
        &bad,
        &MAP.replace("F:Z:Y:meter:M:X:Z", "F:Z:Y:meter:M2:K:Z"),
    )
    .unwrap();
}
