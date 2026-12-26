//! Projection of the same native left/right Point; never parses the legacy CSV.
use super::*;
use crate::limits;
use crate::report::quote;
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
enum Read {
    Branch(usize, BranchRead),
    Input(usize),
    Command(usize),
    Source,
    Cap,
    Coil,
}
struct Column {
    end: bool,
    read: Read,
    trace: Trace,
}
pub(super) struct Recorder {
    columns: Vec<Column>,
    time: Vec<f64>,
    desc: String,
}
impl Recorder {
    pub(super) fn new(p: &FeedbackPlant<'_>, selection: &str) -> Result<Self> {
        if !p.bank {
            return Err(
                "C18_SCOPE result capture requires native multiport (binding v8..11)".into(),
            );
        }
        let mut lines = selection
            .strip_suffix('\n')
            .ok_or("C18_SELECTION missing final LF")?
            .split('\n');
        if lines.next() != Some("ruat-wave-selection 1") {
            return Err("C18_SELECTION unknown format".into());
        }
        let mut columns = Vec::new();
        let mut ids = BTreeSet::new();
        let mut desc = Vec::new();
        for line in lines {
            let words: Vec<_> = line.split(' ').collect();
            let [alias, side, role, branch, from, to, symbol] = words.as_slice() else {
                return Err("C18_SELECTION expected alias side role branch from to unit".into());
            };
            if !crate::identifier(alias)
                || *alias == "time_s"
                || !ids.insert(*alias)
                || ids.len() > limits::CHANNELS
            {
                return Err("C18_SELECTION duplicate, invalid or too many channels".into());
            }
            let end = match *side {
                "after" => true,
                "before" => false,
                _ => return Err("C18_SIDE before or after".into()),
            };
            let (read, unit, kind) = if *branch == "-" {
                if (*from, *to) != ("-", "-") {
                    return Err("C18_DIRECTION aggregate has no endpoints".into());
                }
                match *role {
                    "source-delivered" => (Read::Source, "W", "aggregate"),
                    "capacitor-energy" => (Read::Cap, "J", "aggregate"),
                    "inductor-energy" => (Read::Coil, "J", "aggregate"),
                    _ => return Err("C18_ROLE unsupported aggregate".into()),
                }
            } else {
                let (idx, s) =
                    p.c.slots
                        .iter()
                        .enumerate()
                        .find(|(_, s)| s.label == *branch)
                        .ok_or("C18_BRANCH absent")?;
                if (p.c.names[s.ports[0]], p.c.names[s.ports[1]]) != (*from, *to) {
                    return Err("C18_DIRECTION does not match locked terminal pair".into());
                }
                let (read, unit) = match *role {
                    "voltage" | "current" | "absorbed-power" => {
                        let read = match *role {
                            "voltage" => BranchRead::Voltage,
                            "current" => BranchRead::Current,
                            _ => BranchRead::AbsorbedPower,
                        };
                        (Read::Branch(idx, read), read.unit())
                    }
                    "sampled-input" if end => {
                        let (j, (_, q)) = p
                            .pins
                            .iter()
                            .enumerate()
                            .find(|(_, v)| v.0 == idx)
                            .ok_or("C18_PORT branch not a bound input")?;
                        (Read::Input(j), q.unit())
                    }
                    "command" if end => {
                        let j = p
                            .sources
                            .iter()
                            .position(|i| *i == idx)
                            .ok_or("C18_PORT branch not a bound output")?;
                        (Read::Command(j), "V")
                    }
                    _ => return Err("C18_ROLE unsupported branch channel or graph side".into()),
                };
                (read, unit, s.device.kind())
            };
            if unit != *symbol {
                return Err("C18_UNIT require exact SI symbol for role".into());
            }
            desc.push(format!(r#"{{"name":{},"side":{},"role":{},"branch":{},"from":{},"to":{},"device":{},"unit":{}}}"#,quote(alias),quote(side),quote(role),quote(branch),quote(from),quote(to),quote(kind),quote(unit)));
            columns.push(Column {
                end,
                read,
                trace: Trace {
                    name: alias.to_string(),
                    unit: unit.into(),
                    values: Vec::new(),
                },
            });
        }
        let n = p.calendar.len();
        if columns.is_empty()
            || n > limits::MATRIX_ELEMENTS
            || n.checked_mul(columns.len() + 1)
                .is_none_or(|v| v > limits::WORKSPACE_SCALARS)
        {
            return Err("C18_LIMIT native workspace scalar or shape budget".into());
        }
        Ok(Self {
            columns,
            time: Vec::with_capacity(n),
            desc: format!("[{}]", desc.join(",")),
        })
    }
    pub(super) fn push(
        &mut self,
        t: f64,
        left: &Point,
        right: &Point,
        inputs: &[f64],
        drives: &[f64],
    ) -> Result<()> {
        self.time.push(t);
        for c in &mut self.columns {
            let point = if c.end { right } else { left };
            let v = match c.read {
                Read::Branch(i, read) => read.value(point.readings[i]),
                Read::Input(j) => *inputs.get(j).ok_or("C18_PORT missing native observation")?,
                Read::Command(j) => *drives.get(j).ok_or("C18_PORT missing native command")?,
                Read::Source => point.source_delivered,
                Read::Cap => point.capacitor_stored,
                Read::Coil => point.inductor_stored,
            };
            c.trace.values.push(v);
        }
        Ok(())
    }
    #[cfg(test)]
    pub(super) fn last_time_for_test(&self) -> Option<f64> {
        self.time.last().copied()
    }
    pub(super) fn finish(self) -> Result<(Waveforms, String)> {
        Ok((
            Waveforms::new(
                self.time,
                self.columns.into_iter().map(|c| c.trace).collect(),
            )?,
            self.desc,
        ))
    }
}
