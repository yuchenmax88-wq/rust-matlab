//! Experimental overlay. Opening the three original byte assets is read-only;
//! an explicitly named run is the sole entry into the joint native clock.
use super::{
    mixed_workspace::MixedWorkspace,
    native_physics::{self, encode_assets, field},
};
use crate::{
    Database, Result,
    graph::{Graph, SampledController},
    physics::{BranchRead, FeedbackMode, FeedbackPlant, FeedbackProfile, FeedbackSensor},
};
use std::collections::{BTreeMap, BTreeSet};

mod composition;
pub mod result;
pub const HEADER: &str = "ruat-sampled-feedback 1";
pub const SMALL: usize = 8192;
pub const LIMIT: usize = native_physics::LIMIT + 2 * SMALL + 512;
const PROFILE: &str = "ruat-feedback-bindings 1\nprofile sampled-voltage-RC-P\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-voltage-directed\nclock coincident-read-state-then-hold-right\nexternal-observation read-only\n";
const CURRENT_PROFILE: &str = "ruat-feedback-bindings 2\nprofile sampled-current-RL-P\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-current-to-voltage-directed\nclock coincident-read-state-then-hold-right\nexternal-observation read-only\n";
const RLC_PROFILE: &str = "ruat-feedback-bindings 3\nprofile sampled-voltage-RLC-P\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-dual-storage-capacitor-feedback-directed\nclock coincident-read-state-then-hold-right\nexternal-observation read-only\n";
const PI_PROFILE: &str = "ruat-feedback-bindings 4\nprofile sampled-voltage-RC-PI\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-voltage-directed\nclock coincident-read-state-then-hold-right\nintegrator native-discrete-delayed-rectangle\nexternal-observation read-only\n";
const CURRENT_PI_PROFILE: &str = "ruat-feedback-bindings 5\nprofile sampled-current-RL-PI\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-current-to-voltage-directed\nclock coincident-read-state-then-hold-right\nintegrator native-discrete-delayed-rectangle\nexternal-observation read-only\n";
pub struct ClosedProject<'a> {
    plant: MixedWorkspace<'a>,
    nested: &'a str,
    graph: &'a str,
    bindings: &'a str,
}
impl<'a> ClosedProject<'a> {
    pub fn pack(nested: &'a str, graph: &'a str, bindings: &'a str) -> Result<Self> {
        if nested.len() > native_physics::LIMIT || graph.len() > SMALL || bindings.len() > SMALL {
            return Err("C7_LIMIT oversized asset".into());
        }
        let project = Self {
            plant: MixedWorkspace::open(nested)?,
            nested,
            graph,
            bindings,
        };
        project.compile()?;
        Ok(project)
    }
    fn compile(&self) -> Result<(FeedbackPlant<'_>, SampledController)> {
        if let Some(s) = self.bindings.strip_prefix(composition::PREFIX) {
            return composition::compile(self, s, composition::Mode::Legacy);
        }
        if let Some(s) = self.bindings.strip_prefix(composition::LINEAR_PREFIX) {
            return composition::compile(self, s, composition::Mode::Linear);
        }
        if let Some(s) = self.bindings.strip_prefix(composition::MULTI_PREFIX) {
            return composition::compile(self, s, composition::Mode::Bank);
        }
        if let Some(s) = self.bindings.strip_prefix(composition::DIODE_PREFIX) {
            return composition::compile(self, s, composition::Mode::Diode);
        }
        if let Some(s) = self.bindings.strip_prefix(composition::SCHEDULED_PREFIX) {
            return composition::compile(self, s, composition::Mode::Scheduled);
        }
        if let Some(s) = self.bindings.strip_prefix(composition::RATES_PREFIX) {
            return composition::compile(self, s, composition::Mode::MultiRate);
        }
        if let Some(s) = self.bindings.strip_prefix(composition::HYBRID_PREFIX) {
            return composition::compile(self, s, composition::Mode::Hybrid);
        }
        if let Some(s) = self.bindings.strip_prefix(composition::BRANCH_PREFIX) {
            return composition::compile(self, s, composition::Mode::BranchReadings);
        }
        let current_pi = self.bindings.starts_with(CURRENT_PI_PROFILE);
        let pi = current_pi || self.bindings.starts_with(PI_PROFILE);
        let (quantity, raw) = if let Some(s) = self.bindings.strip_prefix(PROFILE) {
            (FeedbackProfile::RcVoltage, s)
        } else if let Some(s) = self.bindings.strip_prefix(CURRENT_PROFILE) {
            (FeedbackProfile::RlCurrent, s)
        } else if let Some(s) = self.bindings.strip_prefix(RLC_PROFILE) {
            (FeedbackProfile::RlcVoltage, s)
        } else if let Some(s) = self.bindings.strip_prefix(CURRENT_PI_PROFILE) {
            (FeedbackProfile::RlCurrent, s)
        } else if let Some(s) = self.bindings.strip_prefix(PI_PROFILE) {
            (FeedbackProfile::RcVoltage, s)
        } else {
            return Err("C7_PROFILE unsupported solver, clock or observation mode".into());
        };
        let (s, raw) = raw.split_once('\n').ok_or("C7_PORT missing sense line")?;
        let (d, raw) = raw.split_once('\n').ok_or("C7_PORT missing drive line")?;
        let port = |s: &str| -> Result<Vec<String>> {
            let v = s.split(' ').map(str::to_owned).collect::<Vec<_>>();
            if v.len() != 3 || v.iter().any(String::is_empty) {
                return Err("C7_PORT expected branch, positive and negative terminal".into());
            }
            Ok(v)
        };
        let s = port(
            s.strip_prefix("sense storage-to-graph ")
                .ok_or("C7_PORT sense direction")?,
        )?;
        let d = port(
            d.strip_prefix("drive graph-to-source ")
                .ok_or("C7_PORT drive direction")?,
        )?;
        let (ids, db) = raw
            .split_once("\n[controller-database]\n")
            .ok_or("C7_LOCK missing controller database")?;
        let db = Database::parse(db)?;
        let (prefix, n) = if pi {
            ("period-reference-kp-ki-integral0 ", 5)
        } else {
            ("period-reference-gain ", 3)
        };
        let ids = ids
            .strip_prefix(prefix)
            .ok_or(if pi {
                "C10_LOCK missing five controller revisions"
            } else {
                "C7_LOCK missing three revisions"
            })?
            .split(' ')
            .collect::<Vec<_>>();
        if ids.len() != n || db.0.len() != n || ids.iter().collect::<BTreeSet<_>>().len() != n {
            return Err(if pi {
                "C10_LOCK exactly five distinct controller revisions required"
            } else {
                "C7_LOCK exactly three distinct controller records required"
            }
            .into());
        }
        let scalar = |idx: usize, symbol: &str| -> Result<f64> {
            let mut mapped = BTreeMap::new();
            db.0.get(ids[idx])
                .ok_or("C7_LOCK missing exact controller revision")?
                .bind("x", &mut mapped)?;
            let p = mapped
                .get("x")
                .filter(|p| mapped.len() == 1 && p.symbol == symbol)
                .ok_or("C7_LOCK scalar SI unit or quantity kind mismatch")?;
            Ok(p.value)
        };
        let period = scalar(0, "s")?;
        let plant = FeedbackPlant::new(
            self.plant.model(),
            [&s[0], &s[1], &s[2]],
            [&d[0], &d[1], &d[2]],
            period,
            quantity,
        )?;
        let graph = Graph::parse(self.graph)?;
        let controller = if pi {
            SampledController::new_pi(
                graph,
                period,
                plant.end(),
                [
                    scalar(1, quantity.unit())?,
                    scalar(2, quantity.gain_unit())?,
                    scalar(3, if current_pi { "V/A/s" } else { "1/s" })?,
                    scalar(4, "V")?,
                ],
                quantity.unit(),
            )?
        } else {
            SampledController::new(
                graph,
                period,
                plant.end(),
                scalar(1, quantity.unit())?,
                scalar(2, quantity.gain_unit())?,
                quantity.unit(),
            )?
        };
        Ok((plant, controller))
    }
    pub fn encode(&self) -> String {
        encode_assets(
            HEADER,
            [
                ("locked-plant", self.nested),
                ("native-controller", self.graph),
                ("closed-loop-bindings", self.bindings),
            ],
        )
    }
    pub fn open(raw: &'a str) -> Result<Self> {
        if raw.len() > LIMIT {
            return Err("C7_LIMIT project too large".into());
        }
        let mut rest = raw
            .strip_prefix(HEADER)
            .and_then(|s| s.strip_prefix('\n'))
            .ok_or("C7_FORMAT unsupported project")?;
        let p = field(&mut rest, "locked-plant", native_physics::LIMIT)?;
        let g = field(&mut rest, "native-controller", SMALL)?;
        let b = field(&mut rest, "closed-loop-bindings", SMALL)?;
        if rest != "end\n" {
            return Err("C7_FORMAT unexpected asset; observation cannot drive".into());
        }
        Self::pack(p, g, b)
    }
    pub fn run(&self) -> Result<String> {
        let (plant, controller) = self.compile()?;
        plant.execute(controller)
    }
}

#[cfg(test)]
mod sparse_feedback_trial_tests {
    use super::*;
    const NET: &str = include_str!("../../validation/fixtures/g3_hybrid_multirate/plant.physics");
    const DB: &str = include_str!("../../validation/fixtures/g3_hybrid_multirate/plant.tsv");
    const MAP: &str = include_str!("../../validation/fixtures/g3_hybrid_multirate/plant.lock");
    const GRAPH: &str =
        include_str!("../../validation/fixtures/g3_hybrid_multirate/controller.graph");
    const LOCK: &str = include_str!("../../validation/fixtures/g3_hybrid_multirate/feedback.lock");
    const VIEW: &str = "ruat-wave-selection 1\nleft before current R0 U A A\nright after current R0 U A A\nheld after sampled-input R0 U A A\n";
    fn fixture(n: usize, sign: i32, clamp: bool) -> (String, String, String) {
        let dt = match n {
            8 => "0.00390625",
            32 => "0.0009765625",
            _ => panic!("fixed grid"),
        };
        let mut net = NET.replace("time 0.0009765625 s", &format!("time {dt} s"));
        let mut db = DB.replace("field0\t1\t0.0009765625\ts", &format!("field0\t1\t{dt}\ts"));
        let mut map = MAP.to_owned();
        if sign == -1 {
            net = net.replace("diode D1 A G ", "diode D1 G A ");
            db = db.replace("D1:A:G:", "D1:G:A:");
            map = map.replace("D1:A:G:", "D1:G:A:");
        }
        if clamp {
            net.push_str("switch W3 A G schedule open 0.125 s closed\n");
            map.push_str("W3:A:G:initial-closed late0@1\nW3:A:G:event:1:time late1@1\nW3:A:G:event:1:closed late2@1\n");
            db.push_str("late0\t1\t0\t1\tdemo\tSynthetic late ideal clamp\tW3:A:G:initial-closed fixed predeclared input\nlate1\t1\t0.125\ts\tdemo\tSynthetic late ideal clamp\tW3:A:G:event:1:time fixed predeclared input\nlate2\t1\t1\t1\tdemo\tSynthetic late ideal clamp\tW3:A:G:event:1:closed fixed predeclared input\n");
        }
        let graph=GRAPH.replace("block alpha sum V ++++\n","block alpha sum V +++++\n").replace("wire capHold lag\n","block feedI constant A 0\nblock feedHold hold A 0.0625\nblock feedGain gain V -0.5 V/A A\nwire capHold lag\n")+"wire feedI feedHold\nwire feedHold feedGain\nwire feedGain alpha.4\n";
        let binds=LOCK.replacen(composition::HYBRID_PREFIX,composition::BRANCH_PREFIX,1).replace("plant hybrid-timed-holds multiport","plant hybrid-timed-branch-readings multiport").replace("drive leftAct -> S1 U G\n","sense resistor-current R0 U A -> feedI\ndrive leftAct -> S1 U G\n").replace("[controller-database]\n","parameter feedHold.period branchClock@1\nparameter feedGain.gain branchGain@1\n[controller-database]\n")+"branchClock\t1\t0.0625\ts\tdemo\tSynthetic branch reading\trole=feedHold.period; Shared clock\nbranchGain\t1\t-0.5\tV/A\tdemo\tSynthetic branch reading\trole=feedGain.gain; Signed conversion\n";
        (
            MixedWorkspace::pack(&db, &net, &map).unwrap().encode(),
            graph,
            binds,
        )
    }
    fn digest(text: &str) -> String {
        crate::content_digest::sha256(text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join("")
    }
    fn rows(raw: &str) -> Vec<BTreeMap<&str, f64>> {
        let mut lines = raw.lines();
        let h: Vec<_> = lines.next().unwrap().split(',').collect();
        assert_eq!(h.len(), 64);
        assert_eq!(h.iter().collect::<BTreeSet<_>>().len(), h.len());
        lines
            .map(|l| {
                let vals: Vec<_> = l.split(',').map(|s| s.parse::<f64>().unwrap()).collect();
                assert_eq!(vals.len(), h.len());
                assert!(vals.iter().all(|v| v.is_finite()));
                h.iter().copied().zip(vals).collect()
            })
            .collect()
    }
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 2e-9, "{a} != {b}")
    }
    #[test]
    fn native_sparse_feedback_shared_calendar_and_readings() {
        for sign in [1, -1] {
            for n in [8, 32] {
                let (plant, graph, bindings) = fixture(n, sign, false);
                let p = ClosedProject::pack(&plant, &graph, &bindings).unwrap();
                let dense = p.run().unwrap();
                let (native, ctl) = p.compile().unwrap();
                let (trial, receipt, calls) = native.sparse_feedback_trial(ctl);
                let sparse = trial.unwrap_or_else(|e| {
                    panic!("actual sparse refusal sign={sign} grid={n}: {e}; {receipt}")
                });
                let case = format!("orientation{sign:+}-n{n}");
                println!("SPARSE_FEEDBACK_RECEIPT {case} {receipt}");
                println!("DENSE_FEEDBACK_SHA {case} {}", digest(&dense));
                println!(
                    "SPARSE_FEEDBACK_RAW_BEGIN {case} {} {}",
                    sparse.len(),
                    digest(&sparse)
                );
                print!("{sparse}");
                println!("SPARSE_FEEDBACK_RAW_END {case}");
                let d = rows(&dense);
                let s = rows(&sparse);
                assert_eq!(d.len(), s.len());
                assert_eq!(s.len(), if n == 8 { 68 } else { 260 });
                assert!(calls >= s.len() + 11);
                for (old, new) in d.iter().zip(&s) {
                    assert_eq!(
                        old.keys().collect::<Vec<_>>(),
                        new.keys().collect::<Vec<_>>()
                    );
                    for (&key, &x) in old {
                        let y = new[key];
                        if matches!(
                            key,
                            "newton_iterations" | "newton_evaluations" | "newton_backtracks"
                        ) {
                            assert!(y >= 0. && y.fract() == 0.);
                            continue;
                        }
                        if matches!(
                            key,
                            "time_s"
                                | "tick"
                                | "switch_transitions"
                                | "graph_updates"
                                | "event_solves"
                        ) || key.starts_with("sample_")
                            || key.starts_with("update_")
                            || key.ends_with("_closed")
                        {
                            assert_eq!(x.to_bits(), y.to_bits(), "{key}");
                        } else {
                            near(x, y);
                        }
                    }
                }
                assert_eq!(s.last().unwrap()["graph_updates"], 9.);
                assert_eq!(s.last().unwrap()["event_solves"], 11.);
                assert_eq!(s.iter().filter(|r| r["sample_R0"] == 1.).count(), 5);
                near(s[0]["input_R0_A"], -0.028);
                if n == 32 && sign == 1 {
                    let (native, ctl) = p.compile().unwrap();
                    let (captured, witness, last) = native.sparse_capture_trial(ctl, VIEW);
                    let (waves, _) = captured
                        .unwrap_or_else(|e| panic!("sparse capture refusal: {e}; {witness}"));
                    assert_eq!(last, Some(0.25));
                    assert_eq!(waves.time().len(), s.len());
                    let held = waves.signal("held").unwrap();
                    let left = waves.signal("left").unwrap();
                    let right = waves.signal("right").unwrap();
                    assert_eq!(held.unit(), "A");
                    for (k, r) in s.iter().enumerate() {
                        assert_eq!(waves.time()[k].to_bits(), r["time_s"].to_bits());
                        assert_eq!(held.values()[k].to_bits(), r["input_R0_A"].to_bits());
                        near(
                            left.values()[k],
                            (r["before_S1_V"] - r["before_C1_V"]) / 3.125,
                        );
                        near(
                            right.values()[k],
                            (r["applied_S1_V"] - r["state_C1_V"]) / 3.125,
                        );
                    }
                    println!("SPARSE_FEEDBACK_CAPTURE_RECEIPT {witness}");
                }
            }
        }
    }
    #[test]
    fn native_sparse_feedback_late_event_refusal_is_not_fallback() {
        let (plant, graph, bindings) = fixture(32, 1, true);
        let p = ClosedProject::pack(&plant, &graph, &bindings).unwrap();
        let d = p.run().unwrap_err();
        assert!(d.contains("P_SOLVE_"), "{d}");
        let (native, ctl) = p.compile().unwrap();
        let (actual, witness, last) = native.sparse_capture_trial(ctl, VIEW);
        let err = actual.expect_err("must refuse without waveforms");
        println!("SPARSE_FEEDBACK_LATE_REFUSAL last={last:?} diagnostic={err} receipt={witness}");
        assert!(err.contains("P_SOLVE_"), "{err}");
        assert_eq!(last, Some(0.1240234375));
        let (plant, graph, bindings) = fixture(32, 1, false);
        assert!(
            ClosedProject::pack(
                &plant,
                &graph,
                &bindings
                    .replacen(composition::BRANCH_PREFIX, composition::HYBRID_PREFIX, 1)
                    .replace(
                        "hybrid-timed-branch-readings multiport",
                        "hybrid-timed-holds multiport"
                    )
            )
            .is_err()
        );
        assert!(
            ClosedProject::pack(
                &plant,
                &graph,
                &bindings.replace(
                    "native-unified-dense-be-zoh-1",
                    "native-unified-sparse-be-zoh-1"
                )
            )
            .is_err()
        );
    }
}
