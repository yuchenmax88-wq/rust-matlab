//! This adapter reads actual native held ports and native local tick logs.
//! It schedules no state transition and does not define new rate semantics.
use super::*;
use crate::portable_float::PortableFloat;
use std::collections::{BTreeMap, BTreeSet};
pub(super) fn multiple(p: f64, base: f64) -> Result<usize> {
    let n = (p / base).nearest_away();
    if !(1. ..=64.).contains(&n) || n * base != p {
        return Err(
            "C17_RATE periods must be exact 1..64 multiples of the base clock; phase zero only"
                .into(),
        );
    }
    Ok(n as usize)
}
pub(super) struct RatePorts {
    pub(super) inputs: Vec<(String, usize)>,
    outputs: Vec<String>,
    memories: Vec<String>,
    values: Vec<f64>,
    sensor_due: Vec<bool>,
    drive_due: Vec<bool>,
    state_due: Vec<bool>,
}
pub(super) type Latest<'a> = (&'a [f64], &'a [bool], &'a [bool], &'a [bool]);
impl RatePorts {
    pub(super) fn new(
        session: &GraphSession,
        raw: &[usize],
        acts: &[usize],
        memory: &[(String, usize)],
    ) -> Result<Self> {
        let g = &session.graph;
        let mut intervals = BTreeSet::new();
        let mut check = |i: usize| -> Result<_> {
            let b = &g.blocks[i];
            if !matches!(b.op, Op::Hold) {
                return Err(
                    "C17_PORT every sensed or driven port requires an explicit native hold".into(),
                );
            }
            intervals.insert(multiple(
                b.desc.period.ok_or("C17_RATE missing hold period")?,
                g.dt,
            )?);
            Ok((b.desc.id.clone(), b.output))
        };
        let mut inputs = Vec::new();
        for &r in raw {
            let port = g.blocks[r].output;
            let mut consumers = g
                .blocks
                .iter()
                .enumerate()
                .filter(|(_, b)| b.inputs.contains(&port));
            let Some((i, _)) = consumers.next() else {
                return Err("C17_PORT unconnected raw sensor".into());
            };
            if consumers.next().is_some() {
                return Err(
                    "C17_PORT raw sensor must have exactly one consumer: its native input hold"
                        .into(),
                );
            }
            inputs.push(check(i)?);
        }
        let outputs = acts
            .iter()
            .map(|&i| Ok(check(i)?.0))
            .collect::<Result<Vec<_>>>()?;
        if intervals.len() < 2 {
            return Err("C17_RATE requires distinct physical port periods".into());
        }
        let memories = memory
            .iter()
            .map(|(_, s)| {
                g.blocks
                    .iter()
                    .find(|b| b.output == *s)
                    .map(|b| b.desc.id.clone())
                    .ok_or_else(|| "C17_MEMORY missing native state".to_owned())
            })
            .collect::<Result<Vec<_>>>()?;
        let cal = &session.execution.calendar;
        let n = (g.end / g.dt).nearest_away();
        if !(1. ..=2048.).contains(&n)
            || n * g.dt != g.end
            || cal.len() != n as usize + 1
            || cal.iter().enumerate().any(|(j, &t)| t != j as f64 * g.dt)
        {
            return Err(
                "C17_CLOCK native graph calendar does not exactly match the base lattice".into(),
            );
        }
        // The original graph calendar canonicalizes near times. Refuse if that
        // tolerance would silently tick a port on a different integer edge.
        for p in g.blocks.iter().filter_map(|b| b.desc.period) {
            let mult = multiple(p, g.dt)?;
            if cal
                .iter()
                .enumerate()
                .any(|(j, &t)| due(t, p) != j.is_multiple_of(mult))
            {
                return Err("C17_CLOCK native due predicate aliases distinct times".into());
            }
        }
        Ok(Self {
            inputs,
            outputs,
            memories,
            values: Vec::new(),
            sensor_due: Vec::new(),
            drive_due: Vec::new(),
            state_due: Vec::new(),
        })
    }
    pub(super) fn update(
        &mut self,
        t: f64,
        ticks: &BTreeMap<String, Vec<f64>>,
        values: Vec<f64>,
    ) -> Result<()> {
        if values.len() != self.inputs.len() || values.iter().any(|v| !v.is_finite()) {
            return Err("C17_PORT missing native sampled observation".into());
        }
        let due = |id: &str| {
            ticks
                .get(id)
                .and_then(|v| v.last())
                .is_some_and(|v| *v == t)
        };
        self.sensor_due = self.inputs.iter().map(|(id, _)| due(id)).collect();
        self.drive_due = self.outputs.iter().map(|id| due(id)).collect();
        self.state_due = self.memories.iter().map(|id| due(id)).collect();
        self.values = values;
        Ok(())
    }
    pub(super) fn latest(&self) -> Latest<'_> {
        (
            &self.values,
            &self.sensor_due,
            &self.drive_due,
            &self.state_due,
        )
    }
}
