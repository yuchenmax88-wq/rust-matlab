use ruat::engineering_project::mixed_workspace::MixedWorkspace as W;
const DB: &str = include_str!("../validation/fixtures/g3_dc_sources/rail.tsv");
const SRC: &str = include_str!("../validation/fixtures/g3_dc_sources/rail.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_dc_sources/rail.lock");
#[test]
fn independently_driven_source_locks_are_distinct_signed_and_typed() {
    W::pack(DB, SRC, MAP).unwrap();
    for s in [
        SRC.replace("Vsrc U Z", "Vsrc Z U"),
        SRC.replace("Isrc T Z", "Isrc Z T"),
        SRC.replace("1.25 V", "-1.25 V"),
        SRC.replace("2 mA", "-2 mA"),
    ] {
        assert!(W::pack(DB, &s, MAP).is_err());
    }
    for m in [
        MAP.replace("dc-voltage", "dc-current"),
        MAP.replace("dc-current", "dc-voltage"),
        MAP.replace("dc-current", "transconductance"),
        MAP.replace("dc-voltage", "voltage-gain"),
        MAP.replace("bias@1", "bias@2"),
    ] {
        assert!(W::pack(DB, SRC, &m).is_err());
    }
    for d in [
        DB.replace("1.25\tV", "1.25\tA"),
        DB.replace("2\tmA", "2\tmV"),
    ] {
        assert!(W::pack(&d, SRC, MAP).is_err());
    }
    let db = DB.replace("bias\t1\t2\tmA", "bias\t4\t0.002\tA");
    W::pack(&db, SRC, &MAP.replace("bias@1", "bias@4")).unwrap();
}
