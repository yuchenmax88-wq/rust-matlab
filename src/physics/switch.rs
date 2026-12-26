//! Authored ideal branches. Version 1 only accepts fixed states; the unified
//! kernel also reads explicit, finite-horizon state schedules.
use super::{Result, name, quote, si};
use std::collections::BTreeMap;

pub(super) const LIMIT: usize = 16;
pub(super) const TRANSITIONS_LIMIT: usize = 128;
pub(super) const EVENTS_LIMIT: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Open,
    Closed,
}

#[derive(Debug)]
pub(super) struct Transition {
    pub(super) at: f64,
    pub(super) closed: bool,
}

#[derive(Debug)]
pub(super) struct Switch {
    pub(super) ends: [String; 2],
    state: State,
    schedule: Vec<Transition>,
}

impl Switch {
    fn literal(label: &str, state: &str) -> Result<State> {
        match state {
            "open" => Ok(State::Open),
            "closed" => Ok(State::Closed),
            _ => Err(format!(
                "P_SWITCH_STATE {label}: expected literal open or closed"
            )),
        }
    }

    fn assemble(
        label: &str,
        from: &str,
        to: &str,
        state: State,
        schedule: Vec<Transition>,
    ) -> Result<Self> {
        if from == to {
            return Err(format!("P_PORT {label}: identical switch terminals"));
        }
        Ok(Self {
            ends: [name(from)?, name(to)?],
            state,
            schedule,
        })
    }

    pub(super) fn parse(label: &str, from: &str, to: &str, state: &str) -> Result<Self> {
        let state = Self::literal(label, state)?;
        Self::assemble(label, from, to, state, Vec::new())
    }

    /// Parse `initial (time unit state)+`, retaining the authored sequence.
    /// Event times are checked again against the simulation end by the
    /// unified validator, which owns timing declarations.
    pub(super) fn parse_scheduled(
        label: &str,
        from: &str,
        to: &str,
        initial: &str,
        program: &[&str],
    ) -> Result<Self> {
        let mut state = Self::literal(label, initial)?;
        if program.is_empty() || !program.len().is_multiple_of(3) {
            return Err(format!(
                "P_SYNTAX {label}: scheduled switch needs time unit state triples"
            ));
        }
        if program.len() / 3 > TRANSITIONS_LIMIT {
            return Err(format!(
                "P_LIMIT at most {TRANSITIONS_LIMIT} scheduled transitions per switch"
            ));
        }
        let mut schedule = Vec::with_capacity(program.len() / 3);
        let mut previous_time = 0.;
        for change in program.as_chunks::<3>().0 {
            let (time, unit, value) = (change[0], change[1], change[2]);
            let at = si(time, unit, "s")?;
            if at <= previous_time {
                return Err(format!(
                    "P_SWITCH_SCHEDULE {label}: transition times must be finite, strictly increasing and greater than zero"
                ));
            }
            let next = Self::literal(label, value)?;
            if next == state {
                return Err(format!(
                    "P_SWITCH_SCHEDULE {label}: transition at {at:.17e} s repeats the previous state"
                ));
            }
            schedule.push(Transition {
                at,
                closed: next == State::Closed,
            });
            state = next;
            previous_time = at;
        }
        Self::assemble(label, from, to, Self::literal(label, initial)?, schedule)
    }

    /// The declared state at t=0. A later scheduled transition is not an
    /// initial closed branch and cannot anchor the initial operating point.
    pub(super) fn is_closed(&self) -> bool {
        matches!(self.state, State::Closed)
    }

    pub(super) fn is_scheduled(&self) -> bool {
        !self.schedule.is_empty()
    }

    pub(super) fn transitions(&self) -> &[Transition] {
        &self.schedule
    }

    /// State for a solve at `time`. During a pre-event step ending exactly at
    /// an event, `left_limit` keeps the old topology up to the arrival state.
    /// The post-event reinitialization and ordinary output reads use the new
    /// right-continuous state at the event time.
    pub(super) fn closed_at(&self, time: f64, left_limit: bool) -> bool {
        let mut closed = self.is_closed();
        for transition in &self.schedule {
            let applies = if left_limit {
                transition.at < time
            } else {
                transition.at <= time
            };
            if !applies {
                break;
            }
            closed = transition.closed;
        }
        closed
    }
}

pub(super) fn json(switches: &BTreeMap<String, Switch>) -> String {
    let fields = switches
        .iter()
        .map(|(tag, device)| {
            let [from, to] = &device.ends;
            let state = if device.is_closed() { "closed" } else { "open" };
            format!(
                r#"{}:{{"state":"{state}","from":{},"to":{}}}"#,
                quote(tag),
                quote(from),
                quote(to)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(r#""switches":{{{fields}}},"#)
}
