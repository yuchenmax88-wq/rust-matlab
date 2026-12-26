//! Scope is a versioned native workbench file, not a generic DAE or compatibility test.
use ruat::engineering_project::{
    EngineeringProject, SourceAssets, native_physics::NativePhysicsProject,
};
const EQUATION: &str = include_str!("../projects/rc-locked.ruat");
const DECK: &str = include_str!("../validation/fixtures/locked_native_rc/circuit.physics");
const BINDINGS: &str = include_str!("../validation/fixtures/locked_native_rc/branches.lock");
fn old() -> String {
    SourceAssets::new(EQUATION.to_owned()).unwrap().encode()
}
#[test]
fn reopen_preserves_both_engine_inputs_and_never_auto_runs() {
    let old = old();
    let v = NativePhysicsProject::migrate(&old, DECK, BINDINGS).unwrap();
    let bytes = v.encode();
    let reopened = NativePhysicsProject::open(&bytes).unwrap();
    assert_eq!(reopened.legacy_bytes(), old);
    assert_eq!(reopened.encode(), bytes);
    assert!(reopened.inspect().unwrap().contains(r#""executed":false"#));
    assert!(EngineeringProject::open(&bytes).is_err());
    assert_eq!(reopened.run_native().unwrap().waves.time().len(), 501);
}
#[test]
fn rows_are_semantic_locks_on_actual_compiled_values() {
    let old = old();
    for bad in [
        BINDINGS.replace("R1k@1", "R1k@2"),
        BINDINGS.replace("C N2 G", "C G N2"),
        BINDINGS.replace("resistance R", "capacitance R"),
        BINDINGS.replace("Drive Supply G voltage Vin V5@1\n", ""),
        format!("{BINDINGS}C N2 G capacitance C C1u@1\n"),
    ] {
        assert!(NativePhysicsProject::migrate(&old, DECK, &bad).is_err());
    }
    assert!(
        NativePhysicsProject::migrate(&old, &DECK.replace("1 kohm", "2 kohm"), BINDINGS).is_err()
    );
    assert!(
        NativePhysicsProject::migrate(&old, &DECK.replace("1 kohm", "1000 ohm"), BINDINGS).is_ok()
    );
}
#[test]
fn independent_encoding_rejects_each_truncation_and_future_version() {
    let old = old();
    let bytes = NativePhysicsProject::migrate(&old, DECK, BINDINGS)
        .unwrap()
        .encode();
    assert!(
        NativePhysicsProject::open(
            &bytes.replace("ruat-workbench-physics 1", "ruat-workbench-physics 2")
        )
        .is_err()
    );
    for n in 0..bytes.len() {
        if let Some(s) = bytes.get(..n) {
            assert!(NativePhysicsProject::open(s).is_err());
        }
    }
}
