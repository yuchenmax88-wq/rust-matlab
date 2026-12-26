use ruat::engineering_project::{
    mixed_workspace::MixedWorkspace,
    sampled_feedback::{
        ClosedProject,
        result::{ResultProject, capture},
    },
};
use std::collections::BTreeMap;
const NET: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/plant.physics");
const DB: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/plant.tsv");
const MAP: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/controller.graph");
const LOCK: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/feedback.lock");
const P12: &str = "ruat-feedback-bindings 12\nprofile sampled-native-hybrid-multirate\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\nplant hybrid-timed-holds multiport\n";
const P13: &str = "ruat-feedback-bindings 13\nprofile sampled-native-hybrid-branch-readings\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\nplant hybrid-timed-branch-readings multiport\n";
fn controller() -> (String, String) {
    assert!(LOCK.starts_with(P12));
    let graph=GRAPH.replace("block alpha sum V ++++\n","block alpha sum V +++++\n").replace("wire capHold lag\n","block feedI constant A 0\nblock feedHold hold A 0.0625\nblock feedGain gain V -0.5 V/A A\nwire feedI feedHold\nwire feedHold feedGain\nwire feedGain alpha.4\nwire capHold lag\n");
    let lock=LOCK.replacen(P12,P13,1).replace("drive leftAct -> S1 U G\n","sense resistor-current R0 U A -> feedI\ndrive leftAct -> S1 U G\n").replace("[controller-database]\n","parameter feedHold.period branchClock@1\nparameter feedGain.gain branchGain@1\n[controller-database]\n")+"branchClock\t1\t0.0625\ts\tdemo\tSynthetic branch reading\trole=feedHold.period; Shared clock\nbranchGain\t1\t-0.5\tV/A\tdemo\tSynthetic branch reading\trole=feedGain.gain; Signed conversion\n";
    (graph, lock)
}
fn rows(raw: &str) -> Vec<BTreeMap<&str, f64>> {
    let mut lines = raw.lines();
    let header: Vec<_> = lines.next().unwrap().split(',').collect();
    lines
        .map(|l| {
            let r: BTreeMap<_, _> = header
                .iter()
                .copied()
                .zip(l.split(',').map(|x| x.parse::<f64>().unwrap()))
                .collect();
            assert_eq!(r.len(), header.len());
            r
        })
        .collect()
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 2e-9, "{a} != {b}");
}
#[test]
fn native_branch_sample_is_accepted_left_point_not_post_drive() {
    let (g, b) = controller();
    let plant = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let source = ClosedProject::pack(&plant, &g, &b).unwrap().encode();
    let project = ClosedProject::open(&source).unwrap();
    assert_eq!(project.encode(), source);
    let raw = project.run().unwrap();
    let r = rows(&raw);
    assert_eq!(r.len(), 260);
    near(r[0]["input_R0_A"], -0.028);
    near(r[0]["applied_S1_V"], 0.529625);
    let mut previous = f64::NAN;
    let mut samples = 0;
    let mut jump = false;
    for p in &r {
        let left = (p["before_S1_V"] - p["before_C1_V"]) / 3.125;
        let right = (p["applied_S1_V"] - p["state_C1_V"]) / 3.125;
        if p["sample_R0"] == 1. {
            samples += 1;
            near(p["input_R0_A"], left);
            jump |= (left - right).abs() > 0.01;
        } else {
            assert_eq!(p["input_R0_A"].to_bits(), previous.to_bits());
        }
        previous = p["input_R0_A"];
    }
    assert_eq!(samples, 5);
    assert!(jump);
    assert_eq!(r.last().unwrap()["event_solves"], 11.);
    assert_eq!(r.last().unwrap()["graph_updates"], 9.);
    let select = "ruat-wave-selection 1\nleft before current R0 U A A\nright after current R0 U A A\nheld after sampled-input R0 U A A\n";
    let sealed = capture(&source, select).unwrap();
    let packed = ResultProject::open(&sealed).unwrap();
    let (report, _) = packed.recheck().unwrap();
    assert_eq!(report.exit(), 3);
    let l = report.waves.signal("left").unwrap();
    let rr = report.waves.signal("right").unwrap();
    let h = report.waves.signal("held").unwrap();
    assert_eq!(h.unit(), "A");
    near(l.values()[0], -0.028);
    near(rr.values()[0], 0.24148);
    for (p, v) in r.iter().zip(h.values()) {
        assert_eq!(p["input_R0_A"].to_bits(), v.to_bits());
    }
}
#[test]
fn signed_branch_order_and_admission_stay_explicit() {
    let (g, b) = controller();
    for (net, db, map, bind, key, expected) in [
        (
            NET.replace("R0 U A", "A0 U A"),
            DB.replace("R0:U:A:", "A0:U:A:"),
            MAP.replace("R0:U:A:", "A0:U:A:"),
            b.replace("R0 U A", "A0 U A"),
            "input_A0_A",
            -0.028,
        ),
        (
            NET.replace("R0 U A", "R0 A U"),
            DB.replace("R0:U:A:", "R0:A:U:"),
            MAP.replace("R0:U:A:", "R0:A:U:"),
            b.replace("R0 U A", "R0 A U"),
            "input_R0_A",
            0.028,
        ),
    ] {
        let p = MixedWorkspace::pack(&db, &net, &map).unwrap().encode();
        let raw = ClosedProject::pack(&p, &g, &bind).unwrap().run().unwrap();
        let r = rows(&raw);
        near(r[0][key], expected);
    }
    let plant = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let err = ClosedProject::pack(&plant, &g, &b.replacen(P13, P12, 1))
        .err()
        .expect("old version must refuse branch role");
    assert!(err.contains("C14_PORT"));
    for wrong in [
        b.replace("R0 U A", "R0 A U"),
        b.replace("R0 U A", "S1 U G"),
        b.replace("R0 U A", "ZZ U A"),
        b.replace("sense resistor-current R0 U A -> feedI\n", ""),
        b.replace(
            "sense resistor-current R0 U A -> feedI\n",
            "sense resistor-current R0 U A -> feedI\nsense resistor-current R0 U A -> feedI\n",
        ),
        b.replace("branchGain@1", "branchGain@2"),
        b.replace("\t-0.5\tV/A\t", "\t-0.5\t1\t"),
    ] {
        assert!(ClosedProject::pack(&plant, &g, &wrong).is_err());
    }
    for wrong in [
        g.replace("feedI constant A 0", "feedI constant V 0"),
        g.replace("feedHold hold A 0.0625", "feedHold hold A 0.045"),
        g.replace("wire feedHold feedGain", "wire feedI feedGain"),
    ] {
        assert!(ClosedProject::pack(&plant, &wrong, &b).is_err());
    }
    assert!(ClosedProject::pack(&plant, GRAPH, &LOCK.replacen(P12, P13, 1)).is_err());
}
