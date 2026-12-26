//! Typed projection of already parsed native elements. Connectivity is data,
//! not a filename or a list of known circuits. Numerical dispatch stays in Physics.
use super::ac::canonical_frequency;
use super::{Element, Physics, Result, controlled::Law};
use crate::units::{Kind, Unit};
use std::collections::BTreeMap;
pub(crate) enum NativeFact {
    Ordinary(f64, &'static str),
    Angle(f64),
    TransferOhms(f64),
    SourceFrequency { hz: f64, omega: f64 },
}
impl NativeFact {
    pub(crate) fn matches_record(&self, value: f64, symbol: &str) -> Result<bool> {
        let u = Unit::parse(symbol)?;
        match *self {
            Self::Ordinary(expected, unit) => Ok(u.matches_ordinary_linear(Unit::parse(unit)?)
                && u.to_si(value)? == expected
                && (unit != "1" || symbol == "1")),
            // A signed V/A transfer coefficient is not a passive ohm field.
            Self::TransferOhms(expected) => Ok((symbol == "V/A"
                || (symbol == "ohm" && value > 0.))
                && u.matches_ordinary_linear(Unit::parse("ohm")?)
                && u.to_si(value)? == expected),
            Self::Angle(phase) => Ok(matches!(symbol, "deg" | "rad")
                && u.kind == Kind::Angle
                && u.to_si(value)? == phase),
            Self::SourceFrequency { hz, omega } => {
                Ok(canonical_frequency(value, symbol, u)? == (hz, omega))
            }
        }
    }
}

pub(crate) struct NativeLockFacts {
    pub ground: String,
    pub nodes: String,
    pub values: BTreeMap<String, NativeFact>,
    pub meter_contract: String,
}
impl Physics {
    pub(crate) fn native_lock_facts(&self) -> Result<NativeLockFacts> {
        if !self.unified {
            return Err("unsupported native lock component or solver".into());
        }
        let ground = self.ground.clone().ok_or("missing reference node")?;
        let nodes = self.nodes.iter().cloned().collect::<Vec<_>>().join(" ");
        let (dt, end) = self.timing.ok_or("missing clock for lock")?;
        let mut special = BTreeMap::new();
        let mut f = BTreeMap::from([
            ("clock:step".into(), (dt, "s")),
            ("clock:end".into(), (end, "s")),
        ]);
        // Native identifiers exclude ':'; key fields cannot masquerade as extra ports.
        for (key, b) in &self.branches {
            let k = format!("{key}:{}:{}", b.from, b.to);
            match b.device {
                Element::R(x) => {
                    f.insert(format!("{k}:resistance"), (x, "ohm"));
                }
                Element::L { value, initial } => {
                    f.insert(format!("{k}:inductance"), (value, "H"));
                    f.insert(format!("{k}:initial-current"), (initial, "A"));
                }
                Element::C { value, initial } => {
                    f.insert(format!("{k}:capacitance"), (value, "F"));
                    f.insert(format!("{k}:initial-voltage"), (initial, "V"));
                }
                Element::V(v) => {
                    f.insert(format!("{k}:dc-voltage"), (v, "V"));
                }
                Element::I(i) => {
                    f.insert(format!("{k}:dc-current"), (i, "A"));
                }
                Element::Sine(wave) | Element::CurrentSine(wave) => {
                    let (kind, unit) = if matches!(b.device, Element::Sine(_)) {
                        ("voltage-sine", "V")
                    } else {
                        ("current-sine", "A")
                    };
                    f.insert(format!("{k}:{kind}:offset"), (wave.offset, unit));
                    f.insert(format!("{k}:{kind}:peak"), (wave.peak, unit));
                    special.insert(
                        format!("{k}:{kind}:frequency"),
                        NativeFact::SourceFrequency {
                            hz: wave.frequency_hz,
                            omega: wave.omega_rad_s,
                        },
                    );
                    special.insert(
                        format!("{k}:{kind}:phase"),
                        NativeFact::Angle(wave.phase_rad),
                    );
                }
            }
        }
        for (key, d) in &self.diodes {
            let [from, to] = d.terminals();
            let k = format!("{key}:{from}:{to}");
            f.insert(format!("{k}:saturation-current"), (d.saturation, "A"));
            f.insert(format!("{k}:thermal-voltage"), (d.scale, "V"));
            f.insert(
                format!("{k}:max-newton-iterations"),
                (d.budget() as f64, "1"),
            );
        }
        for (key, d) in &self.bjts {
            // C, B and E are distinct *ordered* terminals. The two junction
            // voltages used by Physics are B-E and B-C; neither is a new port.
            let [collector, base, emitter] = &d.ends;
            let prefix = format!("{key}:{collector}:{base}:{emitter}:npn");
            for (role, fact) in [
                ("saturation-current", (d.saturation, "A")),
                ("thermal-voltage", (d.scale, "V")),
                ("alpha-forward", (d.alpha[0], "1")),
                ("alpha-reverse", (d.alpha[1], "1")),
                ("max-newton-iterations", (d.budget as f64, "1")),
            ] {
                f.insert(format!("{prefix}:{role}"), fact);
            }
        }
        // Ideal through-current meters have connectivity but no scalar fit parameter.
        // Bind their ordered terminals directly instead of synthesizing a database gain.
        let mut meter_contract = String::new();
        for (key, probe) in &self.sensors {
            if !probe.is_current() {
                return Err("native lock has no independent voltage-probe declaration".into());
            }
            let [from, to] = &probe.ends;
            meter_contract.push_str(&format!("current-meter {key} {from} {to}\n"));
        }
        for (key, c) in &self.controls {
            let [p, q] = &c.out;
            let (connection, field, unit) = match &c.law {
                Law::Vccs([a, b]) => (format!("sense:{a}:{b}"), "transconductance", "S"),
                Law::Vcvs([a, b]) => (format!("sense:{a}:{b}"), "voltage-gain", "1"),
                Law::Cccs(meter) | Law::Ccvs(meter) => {
                    let probe = self
                        .sensors
                        .get(meter)
                        .filter(|probe| probe.is_current())
                        .ok_or(
                            "native current control requires a declared through-current meter",
                        )?;
                    let [a, b] = &probe.ends;
                    let connection = format!("meter:{meter}:{a}:{b}");
                    if matches!(c.law, Law::Cccs(_)) {
                        (connection, "current-gain", "1")
                    } else {
                        (connection, "transresistance", "ohm")
                    }
                }
            };
            let role = format!("{key}:{p}:{q}:{connection}:{field}");
            if matches!(c.law, Law::Ccvs(_)) {
                special.insert(role, NativeFact::TransferOhms(c.gain));
            } else {
                f.insert(role, (c.gain, unit));
            }
        }
        for (key, s) in &self.switches {
            let [a, b] = &s.ends;
            let k = format!("{key}:{a}:{b}");
            f.insert(
                format!("{k}:initial-closed"),
                (f64::from(s.is_closed()), "1"),
            );
            for (i, event) in s.transitions().iter().enumerate() {
                let j = i + 1;
                f.insert(format!("{k}:event:{j}:time"), (event.at, "s"));
                f.insert(
                    format!("{k}:event:{j}:closed"),
                    (f64::from(event.closed), "1"),
                );
            }
        }
        Ok(NativeLockFacts {
            ground,
            nodes,
            meter_contract,
            values: f
                .into_iter()
                .map(|(k, (v, u))| (k, NativeFact::Ordinary(v, u)))
                .chain(special)
                .collect(),
        })
    }
}
