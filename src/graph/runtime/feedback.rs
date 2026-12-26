//! Private, locked sampled P or explicitly enrolled native PI controller. An input may be bound ONLY
//! here, after checking the entire graph, before its next calendar tick.
use super::*;
mod composition;
mod rates;

pub(crate) struct SampledController {
    session: GraphSession,
    rates: Option<rates::RatePorts>,
    senses: Vec<usize>,
    drivers: Vec<usize>,
    pi_slots: Option<[usize; 3]>,
    sampled_terms: Option<[f64; 3]>,
    memory_ports: Vec<(String, usize)>,
    last_memory: Vec<f64>,
}
impl SampledController {
    pub(crate) fn new(
        g: Graph,
        period: f64,
        end: f64,
        target: f64,
        gain: f64,
        sense_unit: &str,
    ) -> Result<Self> {
        if g.dt != period
            || g.end != end
            || g.method != Solver::Discrete
            || !g.guards.is_empty()
            || g.blocks.len() != 5
            || !g.states.is_empty()
            || g.sinks.len() != 1
        {
            return Err(
                "C7_GRAPH expected locked five-block discrete proportional controller".into(),
            );
        }
        let index = |id: &str| {
            g.blocks
                .iter()
                .position(|b| b.desc.id == id)
                .ok_or("C7_GRAPH missing controller block")
        };
        let [sense, reference, error, p, act] = [
            index("sense")?,
            index("reference")?,
            index("error")?,
            index("p")?,
            index("command")?,
        ];
        let [s, r, e, k, a] = [sense, reference, error, p, act].map(|i| &g.blocks[i]);
        let volt = Port::real("V")?;
        let sensed = Port::real(sense_unit)?;
        for (i, b) in g.blocks.iter().enumerate() {
            let command_side = i == p || i == act;
            let (display, out) = if command_side {
                ("V", volt)
            } else {
                (sense_unit, sensed)
            };
            let input = if i == act { volt } else { sensed };
            if b.desc.period.is_some()
                || b.desc.unit != display
                || b.desc.outputs.iter().any(|t| *t != out)
                || b.desc.inputs.iter().any(|t| *t != input)
            {
                return Err(if sense_unit == "V" {
                    "C7_PORT scalar ordinary voltage in V required"
                } else {
                    "C8_PORT ordinary signed A input and V output required"
                }
                .into());
            }
        }
        if sense_unit == "A" && k.desc.args.get(1).map(String::as_str) != Some("V/A") {
            return Err("C8_PORT explicitly signed transfer gain V/A required".into());
        }
        if !matches!(s.op, Op::Constant(x) if x == 0.)
            || !matches!(r.op, Op::Constant(x) if x == target)
            || !matches!(&e.op, Op::Sum(signs) if signs.as_slice() == [1., -1.])
            || !matches!(k.op, Op::Gain(x) if x == gain)
            || a.desc.kind != "scope"
            || e.inputs != [r.output, s.output]
            || k.inputs != [e.output]
            || a.inputs != [k.output]
        {
            return Err("C7_GRAPH controller lock, polarity or typed wiring differs".into());
        }
        let driver = k.output;
        Ok(Self {
            rates: None,
            pi_slots: None,
            sampled_terms: None,
            memory_ports: Vec::new(),
            last_memory: Vec::new(),
            drivers: vec![driver],
            session: GraphSession::new(g)?,
            senses: vec![sense],
        })
    }
    /// Fixed eight-block wiring; all state transitions belong to native
    /// DiscreteIntegrator. This adapter neither integrates nor computes a command.
    pub(crate) fn new_pi(
        g: Graph,
        period: f64,
        end: f64,
        values: [f64; 4],
        sense_unit: &str,
    ) -> Result<Self> {
        let [target, kp, ki, bias] = values;
        if g.dt != period
            || g.end != end
            || g.method != Solver::Discrete
            || !g.guards.is_empty()
            || !g.states.is_empty()
            || g.blocks.len() != 8
            || g.sinks.len() != 1
        {
            return Err("C10_GRAPH expected eight native scalar PI blocks and one clock".into());
        }
        let find = |id: &str| {
            g.blocks
                .iter()
                .position(|b| b.desc.id == id)
                .ok_or("C10_GRAPH missing PI block")
        };
        let [sense, r, e, p, k, i, sum, act] = [
            find("sense")?,
            find("reference")?,
            find("error")?,
            find("p")?,
            find("ki")?,
            find("integral")?,
            find("drive")?,
            find("command")?,
        ];
        let [s, r, e, p, k, acc, sum, act] = [sense, r, e, p, k, i, sum, act].map(|j| &g.blocks[j]);
        let v = Port::real("V")?;
        let slope = Port::real("V/s")?;
        let sensed = Port::real(sense_unit)?;
        let ki_unit = match sense_unit {
            "A" => "V/A/s",
            "V" => "1/s",
            _ => return Err("C11_PORT unsupported PI sensor quantity".into()),
        };
        for (j, b) in g.blocks.iter().enumerate() {
            let measurement = matches!(b.desc.id.as_str(), "sense" | "reference" | "error");
            let rate = b.desc.id == "ki";
            let (display, output) = if measurement {
                (sense_unit, sensed)
            } else if rate {
                ("V/s", slope)
            } else {
                ("V", v)
            };
            let input = if j == i {
                slope
            } else if measurement || matches!(b.desc.id.as_str(), "p" | "ki") {
                sensed
            } else {
                v
            };
            if b.desc.period != if j == i { Some(period) } else { None }
                || b.desc.unit != display
                || b.desc.outputs.iter().any(|x| *x != output)
                || b.desc.inputs.iter().any(|x| *x != input)
            {
                return Err((if sense_unit == "A" {
                    "C11_PORT PI requires ordinary A measurement, V output and V/s integration rate"
                } else {
                    "C10_PORT PI requires ordinary signed SI voltage and voltage/time"
                })
                .into());
            }
        }
        let kp_args_ok = if sense_unit == "A" {
            p.desc.args.get(1..).is_some_and(|a| a == ["V/A", "A"])
        } else {
            p.desc.args.len() == 1
        };
        if !matches!(s.op,Op::Constant(x) if x==0.)
            || !matches!(r.op,Op::Constant(x) if x==target)
            || !matches!(&e.op,Op::Sum(signs) if signs.as_slice()==[1.,-1.])
            || !matches!(p.op,Op::Gain(x) if x==kp)
            || !kp_args_ok
            || !matches!(k.op,Op::Gain(x) if x==ki)
            || k.desc
                .args
                .get(1..)
                .is_none_or(|a| a != [ki_unit, sense_unit])
            || !matches!(acc.op, Op::DiscreteIntegrator)
            || acc.desc.initial != [bias]
            || !matches!(&sum.op,Op::Sum(signs) if signs.as_slice()==[1.,1.])
            || act.desc.kind != "scope"
            || e.inputs != [r.output, s.output]
            || p.inputs != [e.output]
            || k.inputs != [e.output]
            || acc.inputs != [k.output]
            || sum.inputs != [p.output, acc.output]
            || act.inputs != [sum.output]
        {
            return Err(
                "C10_GRAPH PI revision, initial state, units or directed wiring differ".into(),
            );
        }
        let pi_slots = Some([e.output, p.output, acc.output]);
        let driver = sum.output;
        Ok(Self {
            session: GraphSession::new(g)?,
            senses: vec![sense],
            drivers: vec![driver],
            rates: None,
            pi_slots,
            sampled_terms: None,
            memory_ports: Vec::new(),
            last_memory: Vec::new(),
        })
    }
    pub(crate) fn rate_sample(&self) -> Option<rates::Latest<'_>> {
        self.rates.as_ref().map(|r| r.latest())
    }
    pub(crate) fn is_pi(&self) -> bool {
        self.pi_slots.is_some()
    }
    /// Last actual committed [error, proportional, integral] ports; never a plant input.
    pub(crate) fn pi_terms(&self) -> Option<[f64; 3]> {
        self.sampled_terms
    }
    pub(crate) fn memory_headers(&self) -> impl Iterator<Item = &str> {
        self.memory_ports.iter().map(|(name, _)| name.as_str())
    }
    pub(crate) fn memory_values(&self) -> &[f64] {
        &self.last_memory
    }
    pub(crate) fn tick(&mut self, t: f64, measured_si: f64) -> Result<f64> {
        self.tick_ports(t, &[measured_si])?
            .into_iter()
            .next()
            .ok_or_else(|| "C7_PORT missing command".into())
    }
    /// Commit one graph calendar event after installing the full sampled input bank.
    pub(crate) fn tick_ports(&mut self, t: f64, measurements: &[f64]) -> Result<Vec<f64>> {
        if measurements.len() != self.senses.len() {
            return Err("C14_PORT measurement cardinality".into());
        }
        if measurements.iter().any(|v| !v.is_finite()) {
            return Err("C7_PORT non-finite sensed value".into());
        }
        for (&pin, &v) in self.senses.iter().zip(measurements) {
            self.session.graph.blocks[pin].op = Op::Constant(v);
        }
        // Read the internal typed driver port from THIS successful sample,
        // never a published scope, CSV, inspector or external observation.
        let mut commands = Vec::with_capacity(self.drivers.len());
        let drivers = &self.drivers;
        let pi = self.pi_slots;
        let mut terms = None;
        let mem = &self.memory_ports;
        let mut values = Vec::with_capacity(mem.len());
        let mut sampled_inputs = Vec::new();
        let rates = self.rates.as_ref();
        let edge = self
            .session
            .advance_one_with(|ports| {
                commands.extend(drivers.iter().map(|&slot| ports[slot]));
                if let Some(r) = rates {
                    sampled_inputs.extend(r.inputs.iter().map(|(_, pin)| ports[*pin]));
                }
                terms = pi.map(|indices| indices.map(|index| ports[index]));
                values.extend(mem.iter().map(|(_, slot)| ports[*slot]));
            })?
            .ok_or("C7_CLOCK graph already ended")?;
        if edge.time != t || edge.kind != BoundaryKind::Calendar || edge.events != 0 {
            return Err("C7_CLOCK unmatched graph boundary".into());
        }
        if let Some(r) = &mut self.rates {
            r.update(t, &self.session.execution.out.ticks, sampled_inputs)?;
        }
        self.sampled_terms = terms;
        self.last_memory = values;
        if commands.len() != self.drivers.len() || commands.iter().any(|v| !v.is_finite()) {
            return Err("C7_PORT missing command".into());
        }
        Ok(commands)
    }
}
