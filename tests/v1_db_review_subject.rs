use ruat::Database;
const HEADER: &str = "id\trevision\tvalue\tunit\treview\tsource\tconditions\n";
const DECISIONS: &str = "record\ttarget_sha256_v1\tdecision\treviewer\tevidence\n";
fn input(value: &str, conditions: &str) -> Database {
    Database::parse(&format!(
        "{HEADER}Sample\t7\t{value}\tV\tpending\tLab\t{conditions}\n"
    ))
    .unwrap()
}
#[test]
fn authorized_decision_target_is_not_its_record_name_alone() {
    let inspected = input("1.0", "20 C")
        .inspect_review_target("Sample@7")
        .unwrap();
    let pin = inspected
        .split_once("\"target_sha256_v1\":\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let decisions = format!("{DECISIONS}Sample@7\t{pin}\treviewed\tRole\tEvidence\n");
    assert!(input("1.0", "20 C").review_pinned(&decisions).is_ok());
    for d in [input("1", "20 C"), input("1.0", "25 C")] {
        assert!(
            d.review_pinned(&decisions)
                .unwrap_err()
                .contains("C24_REVIEW_TARGET")
        );
    }
}
#[test]
fn protected_batch_rejects_unbound_decisions() {
    let decision = "record\tdecision\treviewer\tevidence\nSample@7\treviewed\tRole\tEvidence\n";
    assert!(input("1", "20 C").review_pinned(decision).is_err());
    let (old, _) = input("1", "20 C").review(decision).unwrap();
    assert!(
        Database::parse(&old)
            .unwrap()
            .inspect_review_target("Sample@7")
            .is_err()
    );
}
