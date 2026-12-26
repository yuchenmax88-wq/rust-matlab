use ruat::engineering_project::sampled_feedback::result::{ResultProject, capture, seal};
const S: &str = include_str!("../validation/fixtures/g3_result_identity/linear.ruaf");
const V: &str = include_str!("../validation/fixtures/g3_result_identity/linear.view");
#[test]
fn v3_pin_and_legacy_default_have_distinct_evidence() {
    let bytes = seal(S, V).unwrap();
    let p = ResultProject::open(&bytes).unwrap();
    let id = p.content_id().unwrap();
    assert_eq!(id.len(), 64);
    p.require_pin(id).unwrap();
    assert!(p.require_pin(&"0".repeat(64)).is_err());
    assert!(p.require_pin("").is_err());
    assert_eq!(p.recheck().unwrap().0.exit(), 3);
    let v2 = capture(S, V).unwrap();
    let legacy = ResultProject::open(&v2).unwrap();
    assert!(legacy.content_id().is_err());
    assert!(legacy.require_pin(id).is_err());
}
#[test]
fn reauthored_valid_project_is_not_prior_pinned_project() {
    let source = seal(S, V).unwrap();
    let changed = seal(S, &V.replace("capEnergy", "storedC")).unwrap();
    let p = ResultProject::open(&source).unwrap();
    let alt = ResultProject::open(&changed).unwrap();
    assert!(alt.require_pin(p.content_id().unwrap()).is_err());
    assert_eq!(alt.recheck().unwrap().0.exit(), 3);
}
