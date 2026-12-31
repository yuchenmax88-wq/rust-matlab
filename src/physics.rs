//! Bounded, grounded electrical circuits. Version 1 retains its staged device
//! limits; version 2 accepts mixed topology-driven circuits within the shared
//! node, branch and implicit-solver budgets.
mod ac;
mod bjt;
mod controlled;
mod dae_be;
mod diode;
mod native_mixed_lock;
mod network;
mod sensor;
mod sparse_dc;
mod stamped_be;
mod switch;
mod unified;
#[cfg(feature = "runtime-scalable-value-experimental")]
pub use unified::{
    NativeDcErrorV1, NativeDcInputV1, NativeDcRankCodeV1, NativeDcReceiptV1, NativeDcStageV1,
};

use crate::{
    Result, Trace, Unit, Waveforms, identifier, limits, number, ode, report::quote, units::Kind,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

pub const PHYSICS_LIMIT: usize = 64 * 1024;
pub const CANONICAL_ARITHMETIC: &str = "canonical-npn-expm1-fma-v1";
pub const PHYSICS_V3_RESULT_LIMIT: usize = 256 * 1024;
pub const PHYSICS_V3_AUDIT_LIMIT: usize = 24 * 1024 * 1024;
pub const PHYSICS_V3_RECEIPT_LIMIT: usize = 4096;

#[derive(Debug, Default)]
enum PhysicalArithmetic {
    #[default]
    PlatformNative,
    CanonicalNpnExpm1V1 {
        source_identity: String,
    },
}
const NODE_LIMIT: usize = 32;
const BRANCH_LIMIT: usize = 96;
const SOURCE_LIMIT: usize = 16;
const AUDIT_ROWS: usize = 1_000_000;
const AUDIT_BYTES: usize = PHYSICS_V3_AUDIT_LIMIT;
const NPN_CARDINALITY: &str = "P_LIMIT at most one NPN transistor";

#[derive(Clone, Copy, Debug)]
enum Element {
    R(f64),
    V(f64),
    I(f64),
    Sine(ac::Sinusoid),
    CurrentSine(ac::Sinusoid),
    C { value: f64, initial: f64 },
    L { value: f64, initial: f64 },
}

#[derive(Debug)]
struct Branch {
    from: String,
    to: String,
    device: Element,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SparseShockley {
    Passive,
    RailVccs,
}

#[derive(Debug, Default)]
pub struct Physics {
    ground: Option<String>,
    timing: Option<(f64, f64)>,
    unified: bool,
    arithmetic: PhysicalArithmetic,
    dae_be: bool,
    residual_be: bool,
    sparse_shockley: Option<SparseShockley>,
    sparse: Option<sparse_dc::Deck>,
    nodes: BTreeSet<String>,
    branches: BTreeMap<String, Branch>,
    controls: BTreeMap<String, controlled::Control>,
    sensors: BTreeMap<String, sensor::Probe>,
    switches: BTreeMap<String, switch::Switch>,
    diodes: Vec<(String, diode::Device)>,
    bjts: Vec<(String, bjt::Device)>,
}

fn name(s: &str) -> Result<String> {
    if s.len() <= 40 && identifier(s) {
        Ok(s.to_owned())
    } else {
        Err(format!("P_ID invalid name {s}"))
    }
}

fn finite(x: f64, label: &str) -> Result<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(format!("P_NUMERIC non-finite {label}"))
    }
}

fn mul(x: f64, y: f64, label: &str) -> Result<f64> {
    let z = finite(x * y, label)?;
    if z == 0. && x != 0. && y != 0. {
        return Err(format!("P_NUMERIC {label} underflows"));
    }
    Ok(z)
}

fn si(raw: &str, unit: &str, expected: &str) -> Result<f64> {
    let u = Unit::parse(unit).map_err(|e| format!("P_UNIT {e}"))?;
    if !u.matches_ordinary_linear(Unit::parse(expected)?) {
        return Err(format!("P_UNIT expected linear {expected}"));
    }
    let n = number(raw).map_err(|e| format!("P_NUMERIC {e}"))?;
    if n == 0.
        && raw
            .split(['e', 'E'])
            .next()
            .unwrap_or_default()
            .bytes()
            .any(|b| matches!(b, b'1'..=b'9'))
    {
        return Err("P_NUMERIC nonzero literal underflows".into());
    }
    u.to_si(n).map_err(|e| format!("P_NUMERIC {e}"))
}

fn positive(raw: &str, unit: &str, expected: &str) -> Result<f64> {
    let x = si(raw, unit, expected)?;
    if x <= 0. {
        return Err(format!("P_RANGE expected strictly positive {expected}"));
    }
    Ok(x)
}

impl Physics {
    /// Query a native, parsed component for a workbench parameter lock; the
    /// file adapter separately restricts this first format to passive RLC + DC V.
    pub(crate) fn native_branch_count(&self) -> usize {
        self.branches.len()
    }
    pub(crate) fn native_branch_parameter(
        &self,
        name: &str,
        from: &str,
        to: &str,
        kind: &str,
    ) -> Result<(f64, &'static str)> {
        let b = self.branches.get(name).ok_or("unknown native branch")?;
        if b.from != from || b.to != to {
            return Err("native branch orientation or endpoint mismatch".into());
        }
        match (kind, b.device) {
            ("voltage", Element::V(v)) => Ok((v, "V")),
            ("resistance", Element::R(v)) => Ok((v, "ohm")),
            ("capacitance", Element::C { value, .. }) => Ok((value, "F")),
            ("inductance", Element::L { value, .. }) => Ok((value, "H")),
            _ => Err("native parameter kind mismatch".into()),
        }
    }
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > PHYSICS_LIMIT {
            return Err("P_LIMIT physics text exceeds 64 KiB".into());
        }
        if text.contains('\0') {
            return Err("P_SYNTAX NUL is not allowed".into());
        }
        let original_text = text;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if let Some((i, _)) = text.lines().enumerate().find(|(_, line)| line.len() > 1024) {
            return Err(format!("line {}: P_LIMIT line exceeds 1024 bytes", i + 1));
        }
        let mut lines = text
            .lines()
            .enumerate()
            .map(|(i, s)| (i + 1, s.split('#').next().unwrap_or_default().trim()))
            .filter(|(_, s)| !s.is_empty())
            .peekable();
        let (unified, arithmetic) = match lines.next().map(|(_, s)| s) {
            Some("ruat-physics 1") => (false, PhysicalArithmetic::PlatformNative),
            Some("ruat-physics 2") => (true, PhysicalArithmetic::PlatformNative),
            Some("ruat-physics 3") => {
                if !lines.next().is_some_and(|(_, row)| {
                    row.split_whitespace()
                        .eq(["arithmetic", CANONICAL_ARITHMETIC])
                }) {
                    return Err("P_ARITHMETIC_PROFILE version 3 requires explicit canonical-npn-expm1-fma-v1".into());
                }
                (
                    true,
                    PhysicalArithmetic::CanonicalNpnExpm1V1 {
                        source_identity: crate::content_digest::addressed_bytes(
                            "physics-source-v3",
                            original_text.as_bytes(),
                        ),
                    },
                )
            }
            _ => return Err("P_VERSION expected ruat-physics 1 or 2".into()),
        };
        if !unified
            && lines
                .peek()
                .is_some_and(|(_, row)| row.split_whitespace().eq(["analysis", "sparse-dc"]))
        {
            lines.next();
            let sparse = sparse_dc::Deck::parse(lines)?;
            return Ok(Self {
                sparse: Some(sparse),
                ..Self::default()
            });
        }
        let sparse_shockley = (!unified)
            .then(|| lines.peek())
            .flatten()
            .and_then(|(_, row)| {
                let mut words = row.split_whitespace();
                match (words.next(), words.next(), words.next()) {
                    (Some("analysis"), Some("residual-be-sparse"), None) => {
                        Some(SparseShockley::Passive)
                    }
                    (Some("analysis"), Some("residual-be-sparse-rail-vccs"), None) => {
                        Some(SparseShockley::RailVccs)
                    }
                    _ => None,
                }
            });
        let residual_be = sparse_shockley.is_some()
            || (!unified
                && lines.peek().is_some_and(|(_, row)| {
                    row.split_whitespace().eq(["analysis", "residual-be"])
                }));
        if residual_be {
            lines.next();
        }
        let mut circuit = Self {
            residual_be,
            sparse_shockley,
            unified,
            arithmetic,
            ..Self::default()
        };
        for (i, line) in lines {
            let words = line.split_whitespace().collect::<Vec<_>>();
            circuit.statement(&words).map_err(|e| {
                if e == NPN_CARDINALITY {
                    e
                } else {
                    format!("line {i}: {e}")
                }
            })?;
        }
        circuit.validate()?;
        Ok(circuit)
    }

    fn statement(&mut self, s: &[&str]) -> Result<()> {
        if self.unified && matches!(s, ["analysis", _]) {
            return Err("P_SYNTAX version 2 selects the solver from the devices; analysis statements are not accepted".into());
        }
        match s {
            ["analysis", "dae-be"] if !self.dae_be => self.dae_be = true,
            ["time", step, us, end, ue] if self.timing.is_none() => {
                let h = si(step, us, "s")?;
                let end = si(end, ue, "s")?;
                if h <= 0. || end < 0. {
                    return Err("P_TIME positive step and nonnegative end required".into());
                }
                self.timing = Some((h, end));
            }
            ["ground", n] if self.ground.is_none() => self.ground = Some(name(n)?),
            ["node", n] => {
                let key = name(n)?;
                if self.nodes.contains(&key) {
                    return Err(format!("P_ID duplicate node {n}"));
                }
                if self.nodes.len() == NODE_LIMIT {
                    return Err("P_LIMIT at most 32 non-reference nodes".into());
                }
                self.nodes.insert(key);
            }
            [
                kind @ ("resistor" | "voltage"),
                branch,
                from,
                to,
                value,
                unit,
            ] => {
                let device = if *kind == "resistor" {
                    Element::R(positive(value, unit, "ohm")?)
                } else {
                    Element::V(si(value, unit, "V")?)
                };
                self.add_branch(branch, from, to, device)?;
            }
            ["current", branch, from, to, value, unit] => {
                if !self.unified {
                    return Err(
                        "P_VERSION independent current sources require ruat-physics 2".into(),
                    );
                }
                self.add_branch(branch, from, to, Element::I(si(value, unit, "A")?))?;
            }
            [
                "current-sine",
                branch,
                from,
                to,
                offset,
                ou,
                amplitude,
                au,
                freq,
                fu,
                phase,
                pu,
            ] => {
                if !self.unified {
                    return Err(
                        "P_VERSION independent current sources require ruat-physics 2".into(),
                    );
                }
                let wave = ac::Sinusoid::parse(
                    [offset, ou],
                    [amplitude, au],
                    [freq, fu],
                    [phase, pu],
                    "A",
                )?;
                self.add_branch(branch, from, to, Element::CurrentSine(wave))?;
            }
            [
                "voltage-sine",
                branch,
                from,
                to,
                offset,
                ou,
                amplitude,
                au,
                freq,
                fu,
                phase,
                pu,
            ] => {
                let wave = ac::Sinusoid::parse(
                    [offset, ou],
                    [amplitude, au],
                    [freq, fu],
                    [phase, pu],
                    "V",
                )?;
                self.add_branch(branch, from, to, Element::Sine(wave))?;
            }
            [
                kind @ ("voltage-controlled-voltage" | "voltage-controlled-current"),
                branch,
                from,
                to,
                cp,
                cn,
                gain,
                unit,
            ] => {
                let key = name(branch)?;
                if self.branches.contains_key(&key)
                    || self.controls.contains_key(&key)
                    || self.sensors.contains_key(&key)
                    || self.switches.contains_key(&key)
                    || self.diodes.iter().any(|(label, _)| label == &key)
                    || self.bjts.iter().any(|(label, _)| label == &key)
                {
                    return Err(format!("P_ID duplicate branch {key}"));
                }
                if self.branches.len()
                    + self.controls.len()
                    + self.sensors.len()
                    + self.switches.len()
                    + self.diodes.len()
                    + self.bjts.len()
                    == BRANCH_LIMIT
                {
                    return Err("P_LIMIT at most 96 branches".into());
                }
                let device =
                    controlled::Control::parse(kind, &key, [from, to], [cp, cn], gain, unit)?;
                self.controls.insert(key, device);
            }
            [
                kind @ ("current-controlled-current" | "current-controlled-voltage"),
                branch,
                from,
                to,
                meter,
                gain,
                unit,
            ] => {
                let key = name(branch)?;
                if self.branches.contains_key(&key)
                    || self.controls.contains_key(&key)
                    || self.sensors.contains_key(&key)
                    || self.switches.contains_key(&key)
                    || self.diodes.iter().any(|(label, _)| label == &key)
                    || self.bjts.iter().any(|(label, _)| label == &key)
                {
                    return Err(format!("P_ID duplicate branch {key}"));
                }
                if self.branches.len()
                    + self.controls.len()
                    + self.sensors.len()
                    + self.switches.len()
                    + self.diodes.len()
                    + self.bjts.len()
                    == BRANCH_LIMIT
                {
                    return Err("P_LIMIT at most 96 branches".into());
                }
                let device =
                    controlled::Control::parse_current(kind, &key, [from, to], meter, gain, unit)?;
                self.controls.insert(key, device);
            }
            [kind @ ("voltage-sensor" | "current-sensor"), tag, from, to] => {
                let key = name(tag)?;
                let probe = sensor::Probe::parse(kind, &key, from, to)?;
                if self.branches.contains_key(&key)
                    || self.controls.contains_key(&key)
                    || self.sensors.contains_key(&key)
                    || self.switches.contains_key(&key)
                    || self.diodes.iter().any(|(label, _)| label == &key)
                    || self.bjts.iter().any(|(label, _)| label == &key)
                {
                    return Err(format!("P_ID duplicate branch {key}"));
                }
                if self.branches.len()
                    + self.controls.len()
                    + self.sensors.len()
                    + self.switches.len()
                    + self.diodes.len()
                    + self.bjts.len()
                    == BRANCH_LIMIT
                {
                    return Err("P_LIMIT at most 96 branches".into());
                }
                if self.sensors.len() == sensor::LIMIT {
                    return Err("P_LIMIT at most 16 sensors".into());
                }
                self.sensors.insert(key, probe);
            }
            ["switch", label, from, to, "schedule", initial, program @ ..] => {
                if !self.unified {
                    return Err("P_VERSION scheduled switches require ruat-physics 2".into());
                }
                let key = name(label)?;
                let physical = switch::Switch::parse_scheduled(&key, from, to, initial, program)?;
                if self.branches.contains_key(&key)
                    || self.controls.contains_key(&key)
                    || self.sensors.contains_key(&key)
                    || self.switches.contains_key(&key)
                    || self.diodes.iter().any(|(label, _)| label == &key)
                    || self.bjts.iter().any(|(label, _)| label == &key)
                {
                    return Err(format!("P_ID duplicate branch {key}"));
                }
                if self.branches.len()
                    + self.controls.len()
                    + self.sensors.len()
                    + self.switches.len()
                    + self.diodes.len()
                    + self.bjts.len()
                    == BRANCH_LIMIT
                {
                    return Err("P_LIMIT at most 96 branches".into());
                }
                if self.switches.len() == switch::LIMIT {
                    return Err("P_LIMIT at most 16 switches".into());
                }
                self.switches.insert(key, physical);
            }
            ["switch", label, from, to, state] => {
                let key = name(label)?;
                let physical = switch::Switch::parse(&key, from, to, state)?;
                if self.branches.contains_key(&key)
                    || self.controls.contains_key(&key)
                    || self.sensors.contains_key(&key)
                    || self.switches.contains_key(&key)
                    || self.diodes.iter().any(|(label, _)| label == &key)
                    || self.bjts.iter().any(|(label, _)| label == &key)
                {
                    return Err(format!("P_ID duplicate branch {key}"));
                }
                if self.branches.len()
                    + self.controls.len()
                    + self.sensors.len()
                    + self.switches.len()
                    + self.diodes.len()
                    + self.bjts.len()
                    == BRANCH_LIMIT
                {
                    return Err("P_LIMIT at most 96 branches".into());
                }
                if self.switches.len() == switch::LIMIT {
                    return Err("P_LIMIT at most 16 switches".into());
                }
                self.switches.insert(key, physical);
            }
            [
                "bjt-npn",
                label,
                collector,
                base,
                emitter,
                sat,
                ua,
                scale,
                uv,
                af,
                auf,
                ar,
                aur,
                options @ ..,
            ] => {
                let budget = match options {
                    [] => None,
                    ["max-iterations", n] => Some(*n),
                    _ => {
                        return Err(
                            "P_SYNTAX invalid, repeated or unsupported DC physics statement".into(),
                        );
                    }
                };
                let key = name(label)?;
                if !self.unified && !self.bjts.is_empty() {
                    return Err(NPN_CARDINALITY.into());
                }
                for (id, value) in &self.bjts {
                    if id == &key {
                        return Err(format!("P_ID duplicate branch {key}"));
                    }
                    // The version-1 NPN diagnostic historically takes
                    // precedence over a duplicate label.
                    if !self.unified && value.budget == 64 {
                        return Err(NPN_CARDINALITY.into());
                    }
                }
                if self.branches.contains_key(&key)
                    || self.controls.contains_key(&key)
                    || self.sensors.contains_key(&key)
                    || self.switches.contains_key(&key)
                    || self.diodes.iter().any(|(label, _)| label == &key)
                {
                    return Err(format!("P_ID duplicate branch {key}"));
                }
                let device = bjt::Device::parse(
                    &key,
                    [collector, base, emitter],
                    [[sat, ua], [scale, uv], [af, auf], [ar, aur]],
                    budget,
                )?;
                self.bjts.push((key, device));
            }
            ["diode", label, from, to, sat, ua, scale, uv, options @ ..] => {
                let budget = match options {
                    [] => None,
                    ["max-iterations", n] => Some(*n),
                    _ => {
                        return Err(
                            "P_SYNTAX invalid, repeated or unsupported DC physics statement".into(),
                        );
                    }
                };
                let key = name(label)?;
                if self.branches.contains_key(&key)
                    || self.controls.contains_key(&key)
                    || self.sensors.contains_key(&key)
                    || self.switches.contains_key(&key)
                    || self.diodes.iter().any(|(label, _)| label == &key)
                    || self.bjts.iter().any(|(label, _)| label == &key)
                {
                    return Err(format!("P_ID duplicate branch {key}"));
                }
                if !self.unified && !self.diodes.is_empty() {
                    return Err("P_LIMIT at most one Shockley diode".into());
                }
                if self.branches.len()
                    + self.controls.len()
                    + self.sensors.len()
                    + self.switches.len()
                    + self.bjts.len()
                    == BRANCH_LIMIT
                {
                    return Err("P_LIMIT at most 96 branches".into());
                }
                let d = diode::Device::parse(&key, [from, to], [sat, ua], [scale, uv], budget)?;
                self.diodes.push((key, d));
            }
            [
                kind @ ("capacitor" | "inductor"),
                branch,
                from,
                to,
                value,
                unit,
                initial,
                iu,
            ] => {
                let device = if *kind == "capacitor" {
                    Element::C {
                        value: positive(value, unit, "F")?,
                        initial: si(initial, iu, "V")?,
                    }
                } else {
                    Element::L {
                        value: positive(value, unit, "H")?,
                        initial: si(initial, iu, "A")?,
                    }
                };
                self.add_branch(branch, from, to, device)?;
            }
            _ => {
                return Err(
                    "P_SYNTAX invalid, repeated or unsupported DC physics statement".into(),
                );
            }
        }
        Ok(())
    }

    fn add_branch(&mut self, key: &str, from: &str, to: &str, device: Element) -> Result<()> {
        let key = name(key)?;
        if from == to {
            return Err(format!("P_PORT {key}: identical electrical terminals"));
        }
        let (from, to) = (name(from)?, name(to)?);
        if self.branches.contains_key(&key)
            || self.controls.contains_key(&key)
            || self.sensors.contains_key(&key)
            || self.switches.contains_key(&key)
            || self.diodes.iter().any(|(label, _)| label == &key)
            || self.bjts.iter().any(|(label, _)| label == &key)
        {
            return Err(format!("P_ID duplicate branch {key}"));
        }
        if self.branches.len()
            + self.controls.len()
            + self.sensors.len()
            + self.switches.len()
            + self.diodes.len()
            + self.bjts.len()
            == BRANCH_LIMIT
        {
            return Err("P_LIMIT at most 96 branches".into());
        }
        self.branches.insert(key, Branch { from, to, device });
        Ok(())
    }

    fn reachable(&self, omit_l: bool) -> Result<BTreeSet<&str>> {
        let ground = self
            .ground
            .as_deref()
            .ok_or("P_GROUND missing electrical reference")?;
        let mut reached = BTreeSet::from([ground]);
        loop {
            let prior = reached.len();
            for b in self.branches.values() {
                if omit_l && matches!(b.device, Element::L { .. }) {
                    continue;
                }
                if reached.contains(b.from.as_str()) || reached.contains(b.to.as_str()) {
                    reached.extend([b.from.as_str(), b.to.as_str()]);
                }
            }
            if reached.len() == prior {
                return Ok(reached);
            }
        }
    }

    fn validate(&self) -> Result<()> {
        if self.residual_be {
            return stamped_be::validate(self);
        }
        if self.unified {
            return unified::validate(self);
        }
        if let Some((tag, device)) = self.bjts.first() {
            return bjt::validate(self, tag, device);
        }
        if self.dae_be {
            return dae_be::validate(self);
        }
        if let Some((label, d)) = self.diodes.first() {
            return diode::validate(self, label, d);
        }
        if !self.controls.is_empty() || !self.sensors.is_empty() || !self.switches.is_empty() {
            return controlled::validate(self);
        }
        let ground = self
            .ground
            .as_deref()
            .ok_or("P_GROUND missing electrical reference")?;
        if self.timing.is_none() {
            return Err("P_TIME missing time declaration".into());
        }
        if self.nodes.is_empty() {
            return Err("P_LIMIT need at least one non-reference node".into());
        }
        if self.nodes.contains(ground) {
            return Err(format!("P_ID ground {ground} is also declared as a node"));
        }
        let (mut nc, mut nl, mut nv) = (0, 0, 0);
        let (mut ns, mut nr) = (0, 0);
        for (name, b) in &self.branches {
            for terminal in [&b.from, &b.to] {
                if terminal.as_str() != ground && !self.nodes.contains(terminal) {
                    return Err(format!(
                        "P_PORT {name}: unknown electrical terminal {terminal}"
                    ));
                }
            }
            match b.device {
                Element::C { .. } => nc += 1,
                Element::L { .. } => nl += 1,
                Element::V(_) => nv += 1,
                Element::Sine(_) => ns += 1,
                Element::R(_) => nr += 1,
                Element::I(_) => {
                    return Err(
                        "P_VERSION independent current sources require ruat-physics 2".into(),
                    );
                }
                Element::CurrentSine(_) => {
                    return Err(
                        "P_VERSION independent current sources require ruat-physics 2".into(),
                    );
                }
            }
        }
        if nc > 1 || nl > 1 || nv > SOURCE_LIMIT {
            return Err(
                "P_LIMIT at most one capacitor, one inductor and 16 independent DC sources".into(),
            );
        }
        if ns != 0 {
            if ns != 1 || nv != 0 {
                return Err("P_AC_SOURCE only one sinusoidal ideal voltage source and no other ideal source is supported".into());
            }
            if (nc == 0) != (nl == 0) || (nc == 0 && nr == 0) {
                return Err("P_AC_TOPOLOGY use positive fixed resistors only or exactly one capacitor and one inductor".into());
            }
        } else if nc + nl == 0 {
            return Err("P_DYNAMIC need an independent capacitor or inductor".into());
        }
        let connected = self.reachable(false)?;
        let floating = self
            .nodes
            .iter()
            .filter(|s| !connected.contains(s.as_str()))
            .map(String::as_str)
            .collect::<Vec<_>>();
        if !floating.is_empty() {
            return Err(format!(
                "P_FLOATING no path to {ground}: {}",
                floating.join(", ")
            ));
        }
        let return_path = self.reachable(true)?;
        for (name, b) in &self.branches {
            if let Element::L { initial, .. } = b.device
                && (!return_path.contains(b.from.as_str()) || !return_path.contains(b.to.as_str()))
            {
                if initial != 0. {
                    return Err(format!(
                        "P_INITIAL {name}: nonzero inductor current has no return path"
                    ));
                }
                return Err(format!(
                    "P_INDUCTOR_CONSTRAINT {name}: prescribed inductor current has no return path"
                ));
            }
        }
        Ok(())
    }

    /// Only explicitly authored physical v3 decks have a canonical arithmetic identity.
    pub fn canonical_source_identity(&self) -> Option<&str> {
        match &self.arithmetic {
            PhysicalArithmetic::PlatformNative => None,
            PhysicalArithmetic::CanonicalNpnExpm1V1 { source_identity } => Some(source_identity),
        }
    }
    fn contracted(&self, backend: &str, result: Result<PhysicsRun>) -> Result<PhysicsRun> {
        let Some(source) = self.canonical_source_identity() else {
            return result;
        };
        let mut run = result.map_err(|message| {
            format!("{message} [profile={CANONICAL_ARITHMETIC} source={source} backend={backend}]")
        })?;
        // Use the exact native numerical body; source/version are an explicit
        // envelope, not a second physical implementation or rewritten outputs.
        let body = run
            .json
            .strip_prefix(r#"{"schema":1,"format":"ruat-physics 2","#)
            .ok_or("P_OUTPUT invalid canonical base result")?;
        run.json = format!(
            concat!(
                r#"{{"schema":2,"format":"ruat-physics 3","arithmetic":{{"#,
                r#""contract":{},"scope":"unified-npn-forward-reverse-expm1","fused_add":"binary64-rn-even","#,
                r#""other_transcendentals":"platform-native","source_identity":{},"backend":{}}},{}"#
            ),
            quote(CANONICAL_ARITHMETIC),
            quote(source),
            quote(backend),
            body,
        );
        run.canonical = true;
        Ok(run)
    }
    fn reject_canonical_backend(&self, backend: &str) -> Result<()> {
        if let Some(source) = self.canonical_source_identity() {
            return Err(format!(
                "P_ARITHMETIC_SCOPE unsupported backend {backend} [profile={CANONICAL_ARITHMETIC} source={source}]"
            ));
        }
        Ok(())
    }

    /// Opt-in bounded sparse Newton corrections for ruat-physics 2 only.
    /// No fallback, default change, automatic status promotion, or relaxed resource caps.
    pub fn simulate_original_trial(&self) -> Result<PhysicsRun> {
        self.reject_canonical_backend("sparse-original-trial")?;
        if !self.unified {
            return Err("P_BACKEND sparse-original-trial requires ruat-physics 2".into());
        }
        unified::run_original_trial(self)
    }
    /// Certify each submitted linear correction on the original physical rows.
    /// Never changes a correction or promotes the whole simulation to verified.
    pub fn simulate_sparse_certified(&self) -> Result<PhysicsRun> {
        if !self.unified {
            return Err("P_BACKEND sparse-certified-experimental requires ruat-physics 2".into());
        }
        self.contracted(
            "sparse-certified-experimental",
            unified::run_certified(self),
        )
    }
    /// Opt-in bounded exact decision on an inconclusive submitted correction.
    pub fn simulate_sparse_certified_small(&self) -> Result<PhysicsRun> {
        if !self.unified {
            return Err(
                "P_BACKEND sparse-certified-small-exact-trial requires ruat-physics 2".into(),
            );
        }
        self.contracted(
            "sparse-certified-small-exact-trial",
            unified::run_certified_small(self),
        )
    }
    pub fn simulate_sparse_experimental(&self) -> Result<PhysicsRun> {
        self.reject_canonical_backend("sparse-experimental")?;
        if !self.unified {
            return Err("P_BACKEND sparse-experimental requires ruat-physics 2".into());
        }
        unified::run_sparse_experimental(self)
    }

    /// Opt-in geometric hyperedge representation; same deterministic ordering and LU as free.
    pub fn simulate_sparse_hyper_experimental(&self) -> Result<PhysicsRun> {
        self.reject_canonical_backend("sparse-hyper-experimental")?;
        if !self.unified {
            return Err("P_BACKEND sparse-hyper-experimental requires ruat-physics 2".into());
        }
        unified::run_sparse_hyper_experimental(self)
    }

    /// Opt-in deterministic ordering of the structural free block only.
    /// Same nonlinear equations and ordinary bounds; never retries another policy.
    pub fn simulate_sparse_free_experimental(&self) -> Result<PhysicsRun> {
        self.reject_canonical_backend("sparse-free-experimental")?;
        if !self.unified {
            return Err("P_BACKEND sparse-free-experimental requires ruat-physics 2".into());
        }
        unified::run_sparse_free_experimental(self)
    }

    /// Distinct opt-in: active-column factorization and charged structural ordering.
    /// Normal public model limits apply. Never retries legacy sparse or dense.
    pub fn simulate_sparse_ordered_experimental(&self) -> Result<PhysicsRun> {
        self.reject_canonical_backend("sparse-ordered-experimental")?;
        if !self.unified {
            return Err("P_BACKEND sparse-ordered-experimental requires ruat-physics 2".into());
        }
        unified::run_sparse_ordered_experimental(self)
    }

    pub fn simulate(&self) -> Result<PhysicsRun> {
        if let Some(sparse) = &self.sparse {
            return sparse.run();
        }
        if self.unified {
            return self.contracted("native-unified-default", unified::run(self));
        }
        self.validate()?;
        if self.residual_be {
            return stamped_be::run(self);
        }
        if let Some((tag, device)) = self.bjts.first() {
            return bjt::run(self, tag, device);
        }
        if self.dae_be {
            return dae_be::run(self);
        }
        if let Some((label, d)) = self.diodes.first() {
            return diode::run(self, label, d);
        }
        if !self.controls.is_empty() || !self.sensors.is_empty() || !self.switches.is_empty() {
            return controlled::run(self);
        }
        if let Some((name, wave)) = self.sinusoid() {
            return self.simulate_ac(name, wave);
        }
        let (step, end) = self.timing.ok_or("P_TIME missing time")?;
        let grid = grid(step, end)?;
        if grid
            .len()
            .saturating_mul(self.nodes.len() + self.branches.len() + 1)
            > AUDIT_ROWS
        {
            return Err("P_LIMIT electrical audit row budget exceeded".into());
        }
        let circuit = network::Prepared::new(self)?;
        circuit.check_steps(&grid)?;
        let [vc0, il0] = circuit.initial();
        let initial_energy = circuit.stored(vc0, il0)?;
        let output = ode::solve(ode::Solver::Rk4, &grid, &[vc0, il0, 0., 0.], |_, state| {
            let s = circuit.at(state[0], state[1])?;
            Ok(vec![s.dvc, s.dil, s.delivered, s.loss])
        })
        .map_err(|e| format!("P_DYNAMIC {e}"))?;
        let names = [
            ("Vc", "V"),
            ("IL", "A"),
            ("IC", "A"),
            ("VL", "V"),
            ("E_source", "J"),
            ("E_resistor", "J"),
            ("E_capacitor", "J"),
            ("E_inductor", "J"),
            ("E_balance", "J"),
        ];
        let mut traces = names.map(|(name, unit)| Trace {
            name: name.into(),
            unit: unit.into(),
            values: Vec::with_capacity(grid.len()),
        });
        let mut audit = String::from("time_s,kind,label,from,to,voltage_V,current_A,power_W\n");
        let (mut max_kcl, mut max_power, mut max_energy) = (0_f64, 0_f64, 0_f64);
        for (&t, x) in grid.iter().zip(&output) {
            let p = circuit.at(x[0], x[1])?;
            let [ec, el] = circuit.stored(x[0], x[1])?;
            let defect = finite(
                x[2] - x[3] + (initial_energy[0] - ec) + (initial_energy[1] - el),
                "energy ledger",
            )?;
            max_kcl = max_kcl.max(p.kcl);
            max_power = max_power.max(p.power_error);
            max_energy = max_energy.max(defect.abs());
            let budget = finite(
                x[2].abs() + x[3].abs() + ec + el + initial_energy[0] + initial_energy[1],
                "energy residual scale",
            )?;
            if defect.abs() > 1e-11 + 1e-7 * budget {
                return Err("P_ENERGY signed electrical ledger did not close".into());
            }
            for (trace, v) in traces
                .iter_mut()
                .zip([x[0], x[1], p.ic, p.vl, x[2], x[3], ec, el, defect])
            {
                trace.values.push(v);
            }
            circuit.append_audit(&mut audit, t, &p)?;
        }
        let final_state = output.last().ok_or("P_TIME empty output grid")?;
        let final_sample = circuit.at(final_state[0], final_state[1])?;
        let (nodes, branches) = circuit.final_json(&final_sample);
        let variant = match (circuit.capacitor(), circuit.inductor()) {
            (Some(_), Some(_)) => "dynamic_rlc",
            (Some(_), None) => "dynamic_rc",
            (None, Some(_)) => "dynamic_rl",
            _ => return Err("P_DYNAMIC missing authorized storage".into()),
        };
        let storage_name = |s: Option<&str>| s.map_or_else(|| "null".to_owned(), quote);
        let json = format!(
            concat!(
                r#"{{"schema":1,"format":"ruat-physics 1","variant":"{}","status":"unchecked","samples":{},"#,
                r#""capacitor":{},"inductor":{},"initial_energy_j":{},"max_kcl_a":{},"#,
                r#""max_abs_power_balance_w":{},"max_abs_energy_defect_j":{},"#,
                r#""final_source_energy_j":{},"final_resistor_energy_j":{},"final_voltages_v":{{{}}},"final_branches":{{{}}}}}"#
            ),
            variant,
            grid.len(),
            storage_name(circuit.capacitor()),
            storage_name(circuit.inductor()),
            finite(initial_energy[0] + initial_energy[1], "initial energy")?,
            max_kcl,
            max_power,
            max_energy,
            final_state[2],
            final_state[3],
            nodes,
            branches
        );
        Ok(PhysicsRun {
            waves: Waveforms::new(grid, traces.into())?,
            audit,
            json,
            canonical: false,
        })
    }
}

fn grid(step: f64, end: f64) -> Result<Vec<f64>> {
    let n = (end / step).ceil();
    if !n.is_finite() || n >= limits::SAMPLES as f64 {
        return Err("P_LIMIT electrical sample budget exceeded".into());
    }
    let mut times = (0..(n as usize).max(usize::from(end > 0.)))
        .map(|i| i as f64 * step)
        .take_while(|&t| t < end)
        .collect::<Vec<_>>();
    times.push(if end == 0. { 0. } else { end });
    if times[0] != 0. || times.windows(2).any(|w| w[0] >= w[1]) {
        return Err("P_TIME no distinct representable output grid".into());
    }
    Ok(times)
}

#[derive(Debug)]
pub struct PhysicsRun {
    pub waves: Waveforms,
    audit: String,
    json: String,
    canonical: bool,
}

impl PhysicsRun {
    pub fn audit_csv(&self) -> &str {
        &self.audit
    }
    pub fn json(&self) -> &str {
        &self.json
    }
    pub(crate) fn bind_canonical_lock(&mut self, identity: &str) -> Result<()> {
        if !self.canonical || self.json.pop() != Some('}') {
            return Err("P_ARITHMETIC_PROFILE canonical lock result absent".into());
        }
        write!(
            self.json,
            r#","locked_project_identity":{}}}"#,
            quote(identity)
        )
        .map_err(|_| "P_LIMIT result capacity exceeded".into())
    }
    /// Produce the same ordinary waveform CSV as the old publisher.
    /// Only an explicitly authored v3 run has a content-only receipt.
    pub fn publication(&self) -> Result<(String, Option<String>)> {
        let wave = self.waves.csv();
        let receipt = if self.canonical {
            Some(canonical_receipt(&self.json, &self.audit, &wave)?.0)
        } else {
            None
        };
        Ok((wave, receipt))
    }
}

fn raw_hex(data: &[u8]) -> String {
    let mut result = String::with_capacity(64);
    for b in crate::content_digest::sha256_direct(data) {
        let _ = write!(result, "{b:02x}");
    }
    result
}
// Check the fixed, generated scope/identity header, not arbitrary JSON or
// physical semantics. The receipt hashes every byte regardless of this check.
fn canonical_header(result: &str) -> bool {
    let prefix = concat!(
        r#"{"schema":2,"format":"ruat-physics 3","arithmetic":{"contract":"canonical-npn-expm1-fma-v1","#,
        r#""scope":"unified-npn-forward-reverse-expm1","fused_add":"binary64-rn-even","#,
        r#""other_transcendentals":"platform-native","source_identity":""#
    );
    let Some(rest) = result.strip_prefix(prefix) else {
        return false;
    };
    let Some((id, tail)) = rest.split_once(r#"","backend":""#) else {
        return false;
    };
    let Some((backend, body)) = tail.split_once(r#""},"status":"unchecked","#) else {
        return false;
    };
    id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && matches!(
            backend,
            "native-unified-default"
                | "sparse-certified-experimental"
                | "sparse-certified-small-exact-trial"
        )
        && body.starts_with(r#""samples":"#)
        && result.ends_with('}')
}
fn canonical_receipt(result: &str, audit: &str, wave: &str) -> Result<(String, String)> {
    if result.len() > PHYSICS_V3_RESULT_LIMIT
        || audit.len() > PHYSICS_V3_AUDIT_LIMIT
        || wave.len() > limits::WAVE_BYTES
        || !canonical_header(result)
    {
        return Err("P_RESULT_ID unsupported or oversized canonical result".into());
    }
    let body = format!(
        concat!(
            r#"{{"schema":"ruat-physical-result-artifacts/1","#,
            r#""result_json":{{"bytes":{},"sha256":{}}},"#,
            r#""audit_csv":{{"bytes":{},"sha256":{}}},"#,
            r#""waveforms_csv":{{"bytes":{},"sha256":{}}}}}"#
        ),
        result.len(),
        quote(&raw_hex(result.as_bytes())),
        audit.len(),
        quote(&raw_hex(audit.as_bytes())),
        wave.len(),
        quote(&raw_hex(wave.as_bytes())),
    );
    let identity = crate::content_digest::addressed("physics-run-artifacts-v1", &body);
    let receipt = format!(
        r#"{{"schema":"ruat-physical-result-receipt/1","artifacts":{},"identity":{},"numerical_status":"unchecked","author_authenticated":false}}"#,
        body,
        quote(&identity),
    );
    Ok((receipt, identity))
}
/// Content-only comparison against an independently retained expected identity.
/// Does not parse or execute a historical deck or grant numerical verification.
pub fn check_canonical_result_pin(
    result: &str,
    audit: &str,
    wave: &str,
    receipt: &str,
    expected: &str,
) -> Result<String> {
    if receipt.len() > PHYSICS_V3_RECEIPT_LIMIT
        || expected.len() != 64
        || !expected
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("P_RESULT_ID invalid expected identity or receipt".into());
    }
    let (actual, id) = canonical_receipt(result, audit, wave)?;
    if actual != receipt || id != expected {
        return Err("P_RESULT_ID canonical artifact or expected identity mismatch".into());
    }
    Ok(format!(
        r#"{{"schema":"ruat-physical-result-check/1","identity":{},"matches_supplied_pin":true,"numerical_status":"unchecked","author_authenticated":false,"executed":false,"semantic_validated":false}}"#,
        quote(&id),
    ))
}

pub(crate) use unified::{
    BranchRead, FeedbackMode, FeedbackPlant, FeedbackProfile, FeedbackSensor,
};

#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) use unified::{
    ImplicitDiscretization, JacobianEntries, LinearPowerClass, LinearStampFaultKind,
    NATIVE_CONTROLLED_READING_ROLE_BYTES, NATIVE_CURRENT_CONTROLLED_READING_ROLE_BYTES,
    NATIVE_DIODE_ROLE_BYTES, NATIVE_VCVS_READING_ROLE_BYTES, NativeDiodeLawError,
    NativeImplicitCoefficientFault, NativeMnaDevice, NativeMnaDeviceKind, NativeRlcReading,
    ResidualEvaluation, ResidualMethod, Stamp, add as mna_add, check_jacobian_stamp,
    native_controlled_reading, native_current_controlled_reading, native_diode_law,
    native_diode_stamp, native_diode_voltage, native_implicit_coefficients, native_linear_reading,
    native_measured_branch_column, native_mna_stamp, native_rlc_reading, native_vcvs_reading,
    normalized_value, stamp_scale, stamp_sum, upper_stamp_sum,
};
