use ruat::engineering_project::{
    mixed_workspace::MixedWorkspace, native_physics::NativePhysicsProject,
};
const DECK: &str = include_str!("../validation/fixtures/g2_mixed_m1/case.physics");
const DB: &str = include_str!("../validation/fixtures/native_m1_workspace/locked.tsv");
const MAP: &str = include_str!("../validation/fixtures/native_m1_workspace/parameters.lock");
#[test]
fn full_lock_is_data_native_and_read_only_until_run() {
    let project = MixedWorkspace::pack(DB, DECK, MAP).unwrap();
    let saved = project.encode();
    let p = MixedWorkspace::open(&saved).unwrap();
    assert_eq!(p.encode(), saved);
    assert_eq!(p.database_bytes(), DB);
    assert!(
        p.inspect()
            .unwrap()
            .contains(r#""checked_scalar_locks":12"#)
    );
    assert!(p.inspect().unwrap().contains(r#""executed":false"#));
    assert!(NativePhysicsProject::open(&saved).is_err());
}
#[test]
fn each_record_revision_and_actual_semantic_field_is_checked() {
    for line in MAP.lines().skip(3) {
        let (field, id) = line.split_once(' ').unwrap();
        for changed in [
            MAP.replace(line, &format!("{field} {id}@9")),
            MAP.replace(line, &format!("{field}.other {id}")),
            MAP.replace(&format!("{line}\n"), ""),
            format!("{MAP}{line}\n"),
        ] {
            assert!(MixedWorkspace::pack(DB, DECK, &changed).is_err(), "{line}");
        }
    }
    for (a, b) in [
        ("5e-7 s", "4e-7 s"),
        ("0.001 s", "0.002 s"),
        ("0.02 A", "0.03 A"),
        ("0.6 V", "0.5 V"),
        ("0.05 V", "0.05 V max-iterations 63"),
        ("F X G Y G", "F X G G Y"),
        ("F X G Y G", "F G X Y G"),
        ("D Y G", "D G Y"),
        ("R X Y", "R Y X"),
    ] {
        assert!(
            MixedWorkspace::pack(DB, &DECK.replace(a, b), MAP).is_err(),
            "{a}"
        );
    }
}
#[test]
fn declared_revisions_may_change_only_if_record_snapshot_also_changes() {
    let db = DB.replace("sourceG\t1\t0.005\tS", "sourceG\t2\t5\tmS");
    assert!(MixedWorkspace::pack(&db, DECK, MAP).is_err());
    let new_map = MAP.replace("sourceG@1", "sourceG@2");
    let new_project = MixedWorkspace::pack(&db, DECK, &new_map).unwrap();
    assert_eq!(new_project.database_bytes(), db);
    assert!(new_project.inspect().unwrap().contains("sourceG@2"));
}
