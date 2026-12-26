//! Ordinary electrical inputs must not erase supplementary angle/cycle factors.
use ruat::{
    engineering_project::{
        SourceAssets, mixed_workspace::MixedWorkspace, native_physics::NativePhysicsProject,
    },
    physics::Physics,
};
const RC: &str = include_str!("../validation/fixtures/locked_native_rc/circuit.physics");
const M1: &str = include_str!("../validation/fixtures/g2_mixed_m1/case.physics");
const DB: &str = include_str!("../validation/fixtures/native_m1_workspace/locked.tsv");
const MAP: &str = include_str!("../validation/fixtures/native_m1_workspace/parameters.lock");

#[test]
fn native_branch_and_clock_units_require_the_whole_linear_quantity() {
    for (field, bad) in [
        ("1 kohm", "1 kohm/deg"),
        ("1 kohm", "1 kohm/rad"),
        ("1 uF", "1 uF/Hz/s"),
        ("5 V", "5 V*rad"),
        ("0.005 s", "0.005 s/rad"),
    ] {
        assert!(Physics::parse(&RC.replace(field, bad)).is_err(), "{bad}");
    }
    for (field, ok) in [
        ("1 kohm", "1000 V/A"),
        ("1 kohm", "1 kohm*deg/deg"),
        ("1 uF", "1000 nF"),
    ] {
        assert!(Physics::parse(&RC.replace(field, ok)).is_ok(), "{ok}");
    }
    assert!(Physics::parse(&M1.replace("0.02 A", "0.02 A/rad")).is_err());
}

#[test]
fn matching_numeric_si_or_two_identical_wrong_labels_do_not_validate_a_physics_lock() {
    for (from, to) in [
        ("1000\tohm\t", "1000\tohm/rad\t"),
        ("0.005\tS\t", "0.005\tS/Hz/s\t"),
    ] {
        assert!(MixedWorkspace::pack(&DB.replace(from, to), M1, MAP).is_err());
    }
    assert!(
        MixedWorkspace::pack(
            &DB.replace("0.02\tA\t", "0.02\tA/rad\t"),
            &M1.replace("0.02 A", "0.02 A/rad"),
            MAP
        )
        .is_err()
    );
    assert!(
        MixedWorkspace::pack(&DB.replace("1000\tohm\t", "1000\tohm*rad/rad\t"), M1, MAP).is_ok()
    );
}

#[test]
fn a_valid_locked_sensitivity_is_not_a_resistor_even_at_a_one_radian_state() {
    let original = include_str!("../projects/rc-locked.ruat");
    let map = include_str!("../validation/fixtures/locked_native_rc/branches.lock");
    let model = original.replace("1000\tohm\t", "1000\tohm/rad\t");
    assert!(ruat::Project::parse(&model).is_err()); // Invalid rate/trace dimensions.
    let rhs = "state theta 1 rad\nlet R_eff = R * theta\nlet I = (Vin - Vc) / R_eff\nrate theta = (theta - theta) / (R_eff * C)";
    let compensated = model.replace("let I = (Vin - Vc) / R", rhs);
    assert!(ruat::Project::parse(&compensated).unwrap().run().is_ok());
    let original = SourceAssets::new(original.into()).unwrap().encode();
    let correct_sensitivity = SourceAssets::new(compensated).unwrap().encode();
    assert!(NativePhysicsProject::migrate(&original, RC, map).is_ok());
    assert!(NativePhysicsProject::migrate(&correct_sensitivity, RC, map).is_err());
}
