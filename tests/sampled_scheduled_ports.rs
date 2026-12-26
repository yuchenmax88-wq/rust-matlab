use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
const ROOT: &str = include_str!("../validation/fixtures/g3_scheduled_bank/plant.physics");
const DB: &str = include_str!("../validation/fixtures/g3_scheduled_bank/plant.tsv");
const MAP: &str = include_str!("../validation/fixtures/g3_scheduled_bank/plant.lock");
const G: &str = include_str!("../validation/fixtures/g3_scheduled_bank/controller.graph");
const B: &str = include_str!("../validation/fixtures/g3_scheduled_bank/feedback.lock");
#[test]
fn scheduled_event_does_not_advance_graph_and_coincidence_has_one_right_solve() {
    use std::collections::BTreeMap;
    let plant = MixedWorkspace::pack(DB, ROOT, MAP).unwrap().encode();
    let trace = ClosedProject::pack(&plant, G, B).unwrap().run().unwrap();
    let mut lines = trace.lines();
    let head = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let (mut graph, mut resolves, mut switches, mut arrivals) = (0, 0, 0, 0);
    for line in lines {
        let f = head
            .iter()
            .copied()
            .zip(line.split(',').map(|s| s.parse::<f64>().unwrap()))
            .collect::<BTreeMap<_, _>>();
        graph += f["tick"] as usize;
        let count = f["switch_transitions"] as usize;
        resolves += usize::from(f["tick"] == 1. || count > 0);
        switches += count;
        arrivals += 1;
        assert_eq!(f["graph_updates"], graph as f64);
        assert_eq!(f["event_solves"], resolves as f64);
        for z in ["C1_V", "L1_A"] {
            assert!(
                (f[format!("state_{z}").as_str()] - f[format!("before_{z}").as_str()]).abs()
                    < 1e-12
            );
        }
        for name in ["W1", "W2"] {
            for side in ["left", "right"] {
                let c = f[format!("{side}_{name}_closed").as_str()];
                let unit = if c == 1. { "V" } else { "A" };
                assert!(f[format!("{side}_{name}_{unit}").as_str()].abs() < 1e-12);
            }
        }
    }
    assert_eq!((graph, resolves, switches, arrivals), (9, 13, 10, 260));
}
#[test]
fn schedule_requires_own_locked_format_and_times() {
    let plant = MixedWorkspace::pack(DB, ROOT, MAP).unwrap().encode();
    assert!(MixedWorkspace::pack(DB, &ROOT.replace("0.02349853515625", "0.024"), MAP).is_err());
    let v8 = B
        .replace("bindings 10", "bindings 8")
        .replace("sampled-scheduled", "sampled-linear")
        .replace(
            "merged-calendar-read-left-commit-right",
            "coincident-read-all-then-commit-all",
        )
        .replace("plant scheduled-switches", "plant linear");
    assert!(ClosedProject::pack(&plant, G, &v8).is_err());
}
