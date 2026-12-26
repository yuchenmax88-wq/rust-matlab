use ruat::engineering_project::{Asset, EngineeringProject, SourceAssets};
fn model() -> String {
    let pending = ruat::Database::parse(include_str!(
        "../validation/fixtures/g3_project_review_carry/intended/pending.tsv"
    ))
    .unwrap();
    let (authored, _) = pending.review_pinned(D).unwrap();
    let reviewed = ruat::Database::parse(&authored).unwrap();
    ruat::Project::pack(
        &reviewed,
        include_str!("../validation/fixtures/g3_unified_engineering/model.ruat"),
        ["board=Filter@8", "input=Supply@2"],
    )
    .unwrap()
    .encode()
}
const D: &str =
    include_str!("../validation/fixtures/g3_project_review_carry/intended/decisions.tsv");
const R: &str =
    include_str!("../validation/fixtures/g3_project_review_carry/intended/receipt.json");
const OTHER: &str =
    include_str!("../validation/fixtures/g3_project_review_carry/other/receipt.json");
fn assets() -> SourceAssets {
    let mut a = SourceAssets::new(model()).unwrap();
    a.insert(Asset::ReviewDecisions, D.into()).unwrap();
    a.insert(Asset::ReviewReceipt, R.into()).unwrap();
    a
}
#[test]
fn portable_review_is_opt_in_and_its_external_receipt_checks_the_target() {
    let old = EngineeringProject::compile(SourceAssets::new(model()).unwrap()).unwrap();
    assert!(old.match_review_receipt(R).is_err());
    let v2 = EngineeringProject::compile(assets()).unwrap();
    assert!(v2.encode().starts_with("ruat-workbench 2\n"));
    assert!(v2.match_review_receipt(R).is_ok());
    assert!(v2.match_review_receipt(OTHER).is_err());
    assert_eq!(v2.detached_review_copy().unwrap().encode(), old.encode());
}
#[test]
fn changed_frozen_record_or_incomplete_envelope_is_not_valid_coverage() {
    let old = EngineeringProject::compile(assets()).unwrap();
    let archive = old.encode();
    assert!(EngineeringProject::open(&archive.replace("R=1000:ohm", "R=1100:ohm")).is_err());
    assert!(EngineeringProject::open(&archive.replacen("workbench 2", "workbench 1", 1)).is_err());
    assert!(EngineeringProject::open("ruat-workbench 2\nend\n").is_err());
}
