use ruat::engineering_project::mixed_workspace::MixedWorkspace;
const DECK: &str = include_str!("../validation/fixtures/g3_vcvs_transient/load.physics");
const DB: &str = include_str!("../validation/fixtures/g3_vcvs_transient/load.tsv");
const MAP: &str = include_str!("../validation/fixtures/g3_vcvs_transient/load.lock");
#[test]
fn vcvs_is_an_oriented_voltage_ratio_not_an_alias_for_transconductance() {
    MixedWorkspace::pack(DB, DECK, MAP).unwrap();
    for bad in [
        DECK.replace("Eamp U Z S Z", "Eamp Z U S Z"),
        DECK.replace("Eamp U Z S Z", "Eamp U Z Z S"),
        DECK.replace("-1.75 1", "1.75 1"),
        DECK.replace("voltage-controlled-voltage", "voltage-controlled-current")
            .replace("-1.75 1", "-1.75 S"),
    ] {
        assert!(MixedWorkspace::pack(DB, &bad, MAP).is_err());
    }
    for bad in [
        DB.replace("-1.75\t1", "-1.75\tS"),
        DB.replace("-1.75\t1", "-1.75\trad"),
        DB.replace("driveGain\t1", "driveGain\t2"),
    ] {
        assert!(MixedWorkspace::pack(&bad, DECK, MAP).is_err());
    }
    for bad in [
        MAP.replace("voltage-gain", "transconductance"),
        MAP.replace(":sense:S:Z:", ":sense:Z:S:"),
        MAP.replace(":sense:S:Z:", ":sense:S:T:"),
    ] {
        assert!(MixedWorkspace::pack(DB, DECK, &bad).is_err());
    }
}
