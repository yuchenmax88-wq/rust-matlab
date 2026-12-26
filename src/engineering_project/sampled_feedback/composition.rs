//! Versioned single- and multi-port manifests. Controller data never come from a viewer or outside path.
use super::*;

pub(super) const PREFIX: &str = "ruat-feedback-bindings 6\nprofile sampled-graph-ports\nsolver native-unified-dense-be-zoh-1\nclock coincident-read-state-then-hold-right\nexternal-observation read-only\n";

pub(super) const LINEAR_PREFIX: &str = "ruat-feedback-bindings 7\nprofile sampled-linear-graph-ports\nsolver native-unified-dense-be-zoh-1\nclock coincident-read-state-then-hold-right\nexternal-observation read-only\n";
pub(super) const MULTI_PREFIX: &str = "ruat-feedback-bindings 8\nprofile sampled-linear-multiport\nsolver native-unified-dense-be-zoh-1\nclock coincident-read-all-then-commit-all\nexternal-observation read-only\n";
pub(super) const DIODE_PREFIX: &str = "ruat-feedback-bindings 9\nprofile sampled-shockley-multiport\nsolver native-unified-dense-be-zoh-1\nclock coincident-read-all-then-commit-all\nexternal-observation read-only\n";
pub(super) const SCHEDULED_PREFIX: &str = "ruat-feedback-bindings 10\nprofile sampled-scheduled-multiport\nsolver native-unified-dense-be-zoh-1\nclock merged-calendar-read-left-commit-right\nexternal-observation read-only\n";
pub(super) const RATES_PREFIX: &str = "ruat-feedback-bindings 11\nprofile sampled-native-multirate\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\n";
pub(super) const HYBRID_PREFIX: &str = "ruat-feedback-bindings 12\nprofile sampled-native-hybrid-multirate\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\n";
pub(super) const BRANCH_PREFIX: &str = "ruat-feedback-bindings 13\nprofile sampled-native-hybrid-branch-readings\nsolver native-unified-dense-be-zoh-1\nclock phase-zero-native-holds-merged-events\nexternal-observation read-only\n";
pub(super) enum Mode {
    BranchReadings,
    Hybrid,
    MultiRate,
    Scheduled,
    Diode,
    Legacy,
    Linear,
    Bank,
}
pub(super) fn compile<'a>(
    p: &'a ClosedProject<'_>,
    tail: &str,
    mode: Mode,
) -> Result<(FeedbackPlant<'a>, SampledController)> {
    let (decl, db) = tail
        .split_once("\n[controller-database]\n")
        .ok_or("C12_LOCK missing scalar database")?;
    let db = Database::parse(db)?;
    let mut lines = decl.lines();
    let mut words = || -> Result<Vec<&str>> {
        Ok(lines
            .next()
            .ok_or("C12_FORMAT incomplete port manifest")?
            .split(' ')
            .collect())
    };
    let branch_readings = matches!(mode, Mode::BranchReadings);
    let hybrid = branch_readings || matches!(mode, Mode::Hybrid);
    let diode = hybrid || matches!(mode, Mode::Diode);
    let rates = hybrid || matches!(mode, Mode::MultiRate);
    let switches = hybrid || matches!(mode, Mode::Scheduled);
    let bank = rates || matches!(mode, Mode::Bank | Mode::Diode | Mode::Scheduled);
    let linear = matches!(mode, Mode::Linear);
    let mut sensors = Vec::new();
    let mut drives = Vec::new();
    let period_id;
    if bank {
        if words()?.as_slice()
            != [
                "plant",
                if branch_readings {
                    "hybrid-timed-branch-readings"
                } else if hybrid {
                    "hybrid-timed-holds"
                } else if rates {
                    "timed-holds"
                } else if switches {
                    "scheduled-switches"
                } else if diode {
                    "shockley"
                } else {
                    "linear"
                },
                "multiport",
            ]
        {
            if branch_readings {
                return Err(
                    "C80_BRANCH_SCOPE expected hybrid-timed-branch-readings multiport".into(),
                );
            }
            if hybrid {
                return Err("C79_HYBRID_PLANT expected hybrid-timed-holds multiport".into());
            }
            if rates {
                return Err("C17_PLANT expected timed-holds multiport".into());
            }
            if switches {
                return Err("C16_PLANT expected scheduled-switches multiport".into());
            }
            return Err("C14_PLANT expected linear multiport".into());
        }
        loop {
            let row = words()?;
            match row.as_slice() {
                ["sense", unit, sb, sp, sn, "->", sg] if sensors.len() < 4 => {
                    let k = match *unit {
                        "capacitor-voltage" => {
                            FeedbackSensor::Storage(FeedbackProfile::LinearVoltage)
                        }
                        "inductor-current" => {
                            FeedbackSensor::Storage(FeedbackProfile::LinearCurrent)
                        }
                        "resistor-current" if branch_readings => {
                            FeedbackSensor::Branch(BranchRead::Current)
                        }
                        _ => return Err("C14_PORT unsupported sensor quantity".into()),
                    };
                    sensors.push(([*sb, *sp, *sn], *sg, k));
                }
                ["drive", dg, "->", dbi, dp, dn] if drives.len() < 4 => {
                    drives.push(([*dbi, *dp, *dn], *dg))
                }
                ["period", id] => {
                    period_id = *id;
                    break;
                }
                _ => return Err("C14_PORT unknown or excess physical port".into()),
            }
        }
        if sensors.len() < 2 || drives.len() < 2 {
            return Err("C14_PORT requires 2..4 sensors and 2..4 actuators".into());
        }
        sensors.sort_by_key(|v| v.0[0]);
        drives.sort_by_key(|v| v.0[0]);
        if sensors.windows(2).any(|v| v[0].0[0] == v[1].0[0])
            || drives.windows(2).any(|v| v[0].0[0] == v[1].0[0])
        {
            return Err("C14_PORT duplicate physical endpoint".into());
        }
    } else {
        let kind = match (linear, words()?.as_slice()) {
            (true, ["plant", "linear", "capacitor-voltage"]) => FeedbackProfile::LinearVoltage,
            (true, ["plant", "linear", "inductor-current"]) => FeedbackProfile::LinearCurrent,
            (false, ["plant", "RC", "capacitor-voltage"]) => FeedbackProfile::RcVoltage,
            (false, ["plant", "RL", "inductor-current"]) => FeedbackProfile::RlCurrent,
            (false, ["plant", "RLC", "capacitor-voltage"]) => FeedbackProfile::RlcVoltage,
            _ => return Err("C12_PLANT unsupported storage/port profile".into()),
        };
        let sense = words()?;
        let ["sense", sb, sp, sn, "->", sg] = sense.as_slice() else {
            return Err("C12_PORT expected sense BRANCH POS NEG -> INPUT".into());
        };
        let drive = words()?;
        let ["drive", dg, "->", dbi, dp, dn] = drive.as_slice() else {
            return Err("C12_PORT expected drive OUTPUT -> BRANCH POS NEG".into());
        };
        let t = words()?;
        let ["period", id] = t.as_slice() else {
            return Err("C12_CLOCK missing period revision".into());
        };
        period_id = *id;
        sensors.push(([*sb, *sp, *sn], *sg, FeedbackSensor::Storage(kind)));
        drives.push(([*dbi, *dp, *dn], *dg));
    }
    let mut used = BTreeSet::new();
    let mut scalar = |id: &str, role: &str| -> Result<(String, f64)> {
        if !used.insert(id.to_owned()) {
            return Err("C12_LOCK reused scalar revision".into());
        }
        let mut parts = BTreeMap::new();
        db.0.get(id)
            .ok_or("C12_LOCK missing exact scalar revision")?
            .bind("x", &mut parts)?;
        let x = parts
            .get("x")
            .filter(|_| parts.len() == 1)
            .ok_or("C12_LOCK expected ordinary single scalar record")?;
        if x.provenance.as_ref().is_none_or(|v| {
            v.record != id
                || v.conditions
                    .split_once("; ")
                    .is_none_or(|(field, conditions)| {
                        field != format!("role={role}") || conditions.trim().is_empty()
                    })
        }) {
            return Err(
                "C12_LOCK scalar applicability must name the exact bound role and condition".into(),
            );
        }
        Ok((x.symbol.clone(), x.value))
    };
    let (ut, period) = scalar(period_id, "clock.period")?;
    if ut != "s" {
        return Err("C12_CLOCK period must be locked in seconds".into());
    }
    let mut locks = BTreeMap::new();
    let mut observe = BTreeMap::new();
    for line in lines {
        let cols = line.split(' ').collect::<Vec<_>>();
        if let ["observe", alias, node] = cols.as_slice() {
            if !crate::identifier(alias)
                || alias.len() > 32
                || observe.len() >= 8
                || observe
                    .insert(alias.to_string(), node.to_string())
                    .is_some()
            {
                return Err(
                    "C12_OBSERVE invalid, duplicate or oversized memory observation".into(),
                );
            }
            continue;
        }
        let ["parameter", key, id] = cols.as_slice() else {
            return Err("C12_LOCK unknown manifest row".into());
        };
        if locks.insert(key.to_string(), scalar(id, key)?).is_some() {
            return Err("C12_LOCK duplicate parameter role".into());
        }
    }
    if used.len() != db.0.len() {
        return Err("C12_LOCK extra or unused database revision".into());
    }
    let phys = sensors.iter().map(|v| (v.0, v.2)).collect::<Vec<_>>();
    let source = drives.iter().map(|v| v.0).collect::<Vec<_>>();
    let plant = FeedbackPlant::new_ports(
        p.plant.model(),
        &phys,
        &source,
        period,
        if branch_readings {
            FeedbackMode::HybridBranchReadings
        } else if hybrid {
            FeedbackMode::HybridMultirate
        } else if rates {
            FeedbackMode::MultiRate
        } else if switches {
            FeedbackMode::Scheduled
        } else if diode {
            FeedbackMode::Shockley
        } else if bank {
            FeedbackMode::Bank
        } else {
            FeedbackMode::Single
        },
    )?;
    let g = Graph::parse(p.graph)?;
    let ctl = if bank {
        let ins = sensors
            .iter()
            .map(|v| (v.1, v.2.unit()))
            .collect::<Vec<_>>();
        let outs = drives.iter().map(|v| v.1).collect::<Vec<_>>();
        SampledController::enroll_ports(
            g,
            [period, plant.end()],
            &ins,
            &outs,
            locks,
            observe,
            rates,
        )?
    } else {
        SampledController::composed(
            g,
            [period, plant.end()],
            [sensors[0].1, drives[0].1],
            sensors[0].2.unit(),
            locks,
            observe,
        )?
    };
    Ok((plant, ctl))
}
