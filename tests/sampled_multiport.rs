use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};

const DB: &str = include_str!("../validation/fixtures/g3_multiport/plant.tsv");
const NET: &str = include_str!("../validation/fixtures/g3_multiport/plant.physics");
const MAP: &str = include_str!("../validation/fixtures/g3_multiport/plant.lock");
const G: &str = include_str!("../validation/fixtures/g3_multiport/controller.graph");
const B: &str = include_str!("../validation/fixtures/g3_multiport/feedback.lock");
fn pack() -> String {
    MixedWorkspace::pack(DB, NET, MAP).unwrap().encode()
}

#[test]
fn simultaneous_native_commands_use_one_shared_measurement_and_queued_memory() {
    use std::collections::BTreeMap;
    let inner = pack();
    let p = ClosedProject::pack(&inner, G, B).unwrap().encode();
    let rows = ClosedProject::open(&p).unwrap().run().unwrap();
    let mut rows = rows.lines();
    let labels: Vec<_> = rows.next().unwrap().split(',').collect();
    let mut last = (-0.3125, 0.375);
    let mut prev_x = -0.1625;
    let mut samples = 0;
    let mut held = (0., 0.);
    let close = |a: f64, b: f64| assert!((a - b).abs() < 2e-12);
    for line in rows {
        let row = labels
            .iter()
            .copied()
            .zip(line.split(',').map(|v| v.parse::<f64>().unwrap()))
            .collect::<BTreeMap<_, _>>();
        close(row["state_C1_V"], row["before_C1_V"]);
        close(row["state_L1_A"], row["before_L1_A"]);
        close(row["before_S1_V"], last.0);
        close(row["before_S2_V"], last.1);
        if row["tick"] == 1. {
            samples += 1;
            let v = row["before_C1_V"];
            let i = row["before_L1_A"];
            held = (v, i);
            close(row["mem_previous_V"], prev_x);
            last = (
                0.3375 - 0.625 * v + 1.125 * i + 0.375 * prev_x,
                -0.21875 + 0.3125 * v - 0.875 * i,
            );
            prev_x = v;
        }
        close(row["input_C1_V"], held.0);
        close(row["input_L1_A"], held.1);
        close(row["command_S1_V"], last.0);
        close(row["applied_S1_V"], last.0);
        close(row["command_S2_V"], last.1);
        close(row["applied_S2_V"], last.1);
    }
    assert_eq!(samples, 9);
}
#[test]
fn controller_bank_requires_unique_typed_sensors_and_live_distinct_actuators() {
    let p = pack();
    for b in [
        B.replace(" -> coil", " -> cap"),
        B.replace("drive beta ->", "drive alpha ->"),
        B.replace("inductor-current", "capacitor-voltage"),
        B.replace("drive alpha ->", "drive view0 ->"),
        B.replace("sense inductor-current L1 B W -> coil\n", ""),
        B.replace("commit-all", "commit-sequentially"),
    ] {
        assert!(ClosedProject::pack(&p, G, &b).is_err());
    }
}
