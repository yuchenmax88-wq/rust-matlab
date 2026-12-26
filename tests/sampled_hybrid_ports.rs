use ruat::engineering_project::{mixed_workspace::MixedWorkspace, sampled_feedback::ClosedProject};
use std::collections::BTreeMap;
const NET: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/plant.physics");
const DB: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/plant.tsv");
const MAP: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/plant.lock");
const GRAPH: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/controller.graph");
const BIND: &str = include_str!("../validation/fixtures/g3_hybrid_multirate/feedback.lock");
const OLD_NET: &str = include_str!("../validation/fixtures/g3_multirate/plant.physics");
const OLD_DB: &str = include_str!("../validation/fixtures/g3_multirate/plant.tsv");
const OLD_MAP: &str = include_str!("../validation/fixtures/g3_multirate/plant.lock");
#[test]
fn versioned_hybrid_allows_only_explicit_crossed_capabilities() {
    let p = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let legacy_v11 = BIND
        .replace("bindings 12", "bindings 11")
        .replace(
            "sampled-native-hybrid-multirate",
            "sampled-native-multirate",
        )
        .replace("plant hybrid-timed-holds", "plant timed-holds");
    assert!(
        ClosedProject::pack(&p, GRAPH, &legacy_v11)
            .err()
            .unwrap()
            .contains("C16_SCOPE")
    );
    let legacy_v9 = BIND
        .replace("bindings 12", "bindings 9")
        .replace(
            "sampled-native-hybrid-multirate",
            "sampled-shockley-multiport",
        )
        .replace(
            "phase-zero-native-holds-merged-events",
            "coincident-read-all-then-commit-all",
        )
        .replace("plant hybrid-timed-holds", "plant shockley");
    assert!(
        ClosedProject::pack(&p, GRAPH, &legacy_v9)
            .err()
            .unwrap()
            .contains("C15_SCOPE")
    );
    let no_diode = MixedWorkspace::pack(OLD_DB, OLD_NET, OLD_MAP)
        .unwrap()
        .encode();
    assert!(
        ClosedProject::pack(&no_diode, GRAPH, BIND)
            .err()
            .unwrap()
            .contains("C79_HYBRID_SCOPE")
    );
    let wrong = BIND.replace("plant hybrid-timed-holds", "plant timed-holds");
    assert!(
        ClosedProject::pack(&p, GRAPH, &wrong)
            .err()
            .unwrap()
            .contains("C79_HYBRID_PLANT")
    );
    assert!(ClosedProject::pack(&p, GRAPH, BIND).is_ok());
}
#[test]
fn hybrid_left_right_audit_clocks_and_energy() {
    let p = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let raw = ClosedProject::pack(&p, GRAPH, BIND).unwrap().run().unwrap();
    let mut lines = raw.lines();
    let h = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let (mut ticks, mut right_solves, mut rows) = (0usize, 0usize, 0usize);
    let mut previous: Option<(f64, f64, f64, f64)> = None;
    for line in lines {
        let vals = line
            .split(',')
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(h.len(), vals.len());
        assert!(vals.iter().all(|v| v.is_finite()));
        let q = h.iter().copied().zip(vals).collect::<BTreeMap<_, _>>();
        rows += 1;
        let t = q["time_s"] * 32.;
        let k = t as usize;
        let edge = k as f64 == t;
        ticks += usize::from(edge);
        for (field, rate) in [
            ("sample_C1", 2),
            ("sample_L1", 3),
            ("update_S1", 3),
            ("update_S2", 2),
            ("update_mem_previous_V", 3),
        ] {
            assert_eq!(q[field], f64::from(edge && k.is_multiple_of(rate)));
        }
        right_solves += usize::from(
            q["update_S1"] != 0. || q["update_S2"] != 0. || q["switch_transitions"] != 0.,
        );
        assert_eq!(q["graph_updates"], ticks as f64);
        assert_eq!(q["event_solves"], right_solves as f64);
        assert!((q["state_C1_V"] - q["before_C1_V"]).abs() < 2e-11);
        assert!((q["state_L1_A"] - q["before_L1_A"]).abs() < 2e-11);
        for side in ["left", "right"] {
            let get = |s: &str| q[format!("{side}_{s}").as_str()];
            let v = get("D1_V");
            let i = get("D1_A");
            let power = get("D1_W");
            assert!((i - 0.00018 * (v / 0.045).exp_m1()).abs() < 2e-9);
            assert!((power - v * i).abs() < 2e-9);
            assert!(
                (get("source_W")
                    - get("resistor_W")
                    - get("capacitor_W")
                    - get("inductor_W")
                    - get("junction_W")
                    - get("ideal_W"))
                .abs()
                    < 2e-9
            );
        }
        let time = q["time_s"];
        let a = q["state_C1_V"];
        let i = q["state_L1_A"];
        let e = q["capacitor_J"] + q["inductor_J"];
        if let Some((old_t, old_a, old_i, old_e)) = previous {
            assert!(time > old_t);
            let h = time - old_t;
            let d = (0.1875 * (a - old_a).powi(2) + 0.4375 * (i - old_i).powi(2)) / 2.;
            let defect = h
                * (q["left_source_W"]
                    - q["left_resistor_W"]
                    - q["left_junction_W"]
                    - q["left_ideal_W"])
                - (e - old_e)
                - d;
            assert!(defect.abs() < 3e-11, "energy at {time}: {defect}");
        }
        previous = Some((time, a, i, e));
        if t == 6. {
            assert_eq!(q["switch_transitions"], 2.);
            assert_eq!(q["update_S1"] + q["update_S2"], 2.);
        }
        if t == 8. {
            assert_eq!(q["before_S1_V"], q["command_S1_V"]);
            assert_eq!(q["update_S2"], 1.);
        }
    }
    assert_eq!((ticks, right_solves), (9, 11));
    assert!(rows > 256);
}

#[test]
fn hybrid_result_seal_replays_channels_and_original_source_identity() {
    use ruat::engineering_project::sampled_feedback::result::{ResultProject, seal};
    let p = MixedWorkspace::pack(DB, NET, MAP).unwrap().encode();
    let packed = ClosedProject::pack(&p, GRAPH, BIND).unwrap().encode();
    let view = concat!(
        "ruat-wave-selection 1\n",
        "dV after voltage D1 A G V\n",
        "dI before current D1 A G A\n",
        "dP after absorbed-power D1 A G W\n",
        "w1 before current W1 X G A\n",
        "w2 after voltage W2 B Y V\n",
        "cap after voltage C1 A G V\n",
        "coil after current L1 B W A\n",
        "input after sampled-input L1 B W A\n",
        "command after command S2 W G V\n"
    );
    let raw = seal(&packed, view).unwrap();
    let result = ResultProject::open(&raw).unwrap();
    let id = result.content_id().unwrap();
    result.require_pin(id).unwrap();
    let (report, _) = result.recheck().unwrap();
    assert_eq!(report.exit(), 3);
    assert_eq!(report.waves.time().len(), 260);
    assert_eq!(report.waves.signal("dP").unwrap().unit(), "W");
    assert_eq!(
        ResultProject::recover_source(&raw, id, "closed-loop-bindings").unwrap(),
        (BIND, 3)
    );
    assert!(
        seal(&packed, &view.replace("D1 A G V", "D1 G A V"))
            .unwrap_err()
            .contains("C18_DIRECTION")
    );
    let modified = seal(&packed, &view.replace("dP after", "other after")).unwrap();
    assert!(
        ResultProject::open(&modified)
            .unwrap()
            .require_pin(id)
            .is_err()
    );
}

#[test]
fn hybrid_late_ideal_clamp_refuses_without_returning_a_trace() {
    let net = format!("{NET}switch W3 A G schedule open 0.125 s closed\n");
    let lock = format!(
        "{MAP}W3:A:G:initial-closed late0@1\nW3:A:G:event:1:time late1@1\nW3:A:G:event:1:closed late2@1\n"
    );
    let db = format!(
        "{DB}late0\t1\t0\t1\tdemo\tSynthetic late ideal clamp\tW3:A:G:initial-closed fixed predeclared input\nlate1\t1\t0.125\ts\tdemo\tSynthetic late ideal clamp\tW3:A:G:event:1:time fixed predeclared input\nlate2\t1\t1\t1\tdemo\tSynthetic late ideal clamp\tW3:A:G:event:1:closed fixed predeclared input\n"
    );
    let p = MixedWorkspace::pack(&db, &net, &lock).unwrap().encode();
    let project = ClosedProject::pack(&p, GRAPH, BIND).unwrap();
    let err = project.run().unwrap_err();
    assert!(err.contains("P_SOLVE_"), "{err}");
}
