use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
use std::collections::BTreeMap;
const NET: &str = include_str!("../validation/fixtures/g3_multirate/plant.physics");
const DB: &str = include_str!("../validation/fixtures/g3_multirate/plant.tsv");
const MAP: &str = include_str!("../validation/fixtures/g3_multirate/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_multirate/controller.graph");
const BIND: &str = include_str!("../validation/fixtures/g3_multirate/feedback.lock");
#[test]
fn native_multirate_masks_and_final_non_due_source_hold() {
    let p = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let s = ClosedProject::pack(&p, GRAPH, BIND).unwrap().run().unwrap();
    let mut lines = s.lines();
    let header = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let mut base = 0;
    let mut right = 0;
    for l in lines {
        let q = header
            .iter()
            .copied()
            .zip(l.split(',').map(|d| d.parse::<f64>().unwrap()))
            .collect::<BTreeMap<_, _>>();
        let t = q["time_s"] * 32.;
        let n = t as usize;
        let base_edge = (n as f64) == t;
        if base_edge {
            base += 1;
        }
        for (field, div) in [
            ("sample_C1", 2),
            ("sample_L1", 3),
            ("update_S1", 3),
            ("update_S2", 2),
            ("update_mem_previous_V", 3),
        ] {
            assert_eq!(q[field], f64::from(base_edge && n.is_multiple_of(div)));
        }
        right += usize::from(
            q["update_S1"] != 0. || q["update_S2"] != 0. || q["switch_transitions"] != 0.,
        );
        assert_eq!(q["graph_updates"], base as f64);
        assert_eq!(q["event_solves"], right as f64);
        if t == 6. {
            assert_eq!(q["switch_transitions"], 2.);
            assert_eq!(q["update_S1"] + q["update_S2"], 2.);
        }
        if t == 8. {
            assert_eq!(q["before_S1_V"], q["command_S1_V"]);
            assert_eq!(q["update_S2"], 1.);
        }
    }
    assert_eq!((base, right), (9, 11));
}
#[test]
fn bypassing_a_native_sensor_hold_is_not_a_multirate_graph() {
    let p = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let bypass = GRAPH.replace("wire capHold lag", "wire cap lag");
    assert!(
        ClosedProject::pack(&p, &bypass, BIND)
            .err()
            .unwrap()
            .contains("C17_PORT")
    );
    let bad = BIND.replace("role=capHold.period", "role=coilHold.period");
    assert!(
        ClosedProject::pack(&p, GRAPH, &bad)
            .err()
            .unwrap()
            .contains("C12_LOCK")
    );
}
