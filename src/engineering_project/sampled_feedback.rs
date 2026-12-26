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
