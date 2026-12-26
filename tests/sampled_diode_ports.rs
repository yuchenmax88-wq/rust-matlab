use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const DB: &str = include_str!("../validation/fixtures/g3_diode_bank/plant.tsv");
const NET: &str = include_str!("../validation/fixtures/g3_diode_bank/plant.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_diode_bank/plant.lock");
const G: &str = include_str!("../validation/fixtures/g3_diode_bank/controller.graph");
const B: &str = include_str!("../validation/fixtures/g3_diode_bank/feedback.lock");
#[test]
fn native_diode_has_directed_voltage_current_loss_and_both_side_power_balance() {
    use std::collections::BTreeMap;
    let inner = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let p = ClosedProject::pack(&inner, G, B).unwrap().encode();
    let raw = ClosedProject::open(&p).unwrap().run().unwrap();
    let mut rows = raw.lines();
    let heads: Vec<_> = rows.next().unwrap().split(',').collect();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 5e-10, "{a} != {b}");
    let mut boundaries = 0;
    for row in rows {
        let q = heads
            .iter()
            .copied()
            .zip(row.split(',').map(|x| x.parse::<f64>().unwrap()))
            .collect::<BTreeMap<_, _>>();
        for s in ["left", "right"] {
            let v = |x: &str| q[format!("{s}_{x}").as_str()];
            close(v("D1_V"), -q["state_C1_V"]);
            close(v("D1_A"), 0.00018 * (v("D1_V") / 0.045).exp_m1());
            close(v("D1_W"), v("D1_V") * v("D1_A"));
            close(v("junction_W"), v("D1_W"));
            close(
                v("source_W"),
                v("resistor_W") + v("junction_W") + v("capacitor_W") + v("inductor_W"),
            );
        }
        close(q["state_C1_V"], q["before_C1_V"]);
        close(q["state_L1_A"], q["before_L1_A"]);
        assert!(q["newton_iterations"] >= 1.);
        boundaries += usize::from(q["tick"] == 1.);
    }
    assert_eq!(boundaries, 9);
}
#[test]
fn prior_linear_profile_refuses_diode_and_short_locked_budget_fails_at_native_run() {
    let inner = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let v8 = B
        .replace("bindings 9", "bindings 8")
        .replace("sampled-shockley-multiport", "sampled-linear-multiport")
        .replace("plant shockley", "plant linear");
    assert!(ClosedProject::pack(&inner, G, &v8).is_err());
    let db = DB.replace("jd0p2\t1\t64\t1", "jd0p2\t1\t1\t1");
    let net = NET.replace("max-iterations 64", "max-iterations 1");
    let inner = MixedWorkspace::pack(&db, &net, MAP).unwrap().encode();
    let packed = ClosedProject::pack(&inner, G, B).unwrap();
    assert!(
        packed
            .run()
            .unwrap_err()
            .contains("P_SOLVE_CONVERGENCE nonlinear iteration budget 1 exhausted")
    );
}
