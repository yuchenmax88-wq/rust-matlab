//! Enrollment of a permitted typed discrete graph. No graph is synthesized
//! from a wiring template; evaluation and state transition stay in GraphSession.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

impl SampledController {
    pub(crate) fn composed(
        g: Graph,
        clock: [f64; 2],
        pins: [&str; 2],
        measured: &str,
        locks: BTreeMap<String, (String, f64)>,
        observe: BTreeMap<String, String>,
    ) -> Result<Self> {
        Self::composed_ports(g, clock, &[(pins[0], measured)], &[pins[1]], locks, observe)
    }
    pub(crate) fn composed_ports(
        g: Graph,
        clock: [f64; 2],
        inputs: &[(&str, &str)],
        outputs: &[&str],
        locks: BTreeMap<String, (String, f64)>,
        observe: BTreeMap<String, String>,
    ) -> Result<Self> {
        Self::enroll_ports(g, clock, inputs, outputs, locks, observe, false)
    }
    pub(crate) fn enroll_ports(
        g: Graph,
        clock: [f64; 2],
        inputs: &[(&str, &str)],
        outputs: &[&str],
        mut locks: BTreeMap<String, (String, f64)>,
        observe: BTreeMap<String, String>,
        multirate: bool,
    ) -> Result<Self> {
        if [g.dt, g.end] != clock
            || g.method != Solver::Discrete
            || !g.states.is_empty()
            || !g.guards.is_empty()
            || g.blocks.len() > 32
        {
            return Err("C12_GRAPH requires <=32 blocks, native discrete common clock, no continuous state or guards".into());
        }
        let id = |name: &str| {
            g.blocks
                .iter()
                .position(|b| b.desc.id == name)
                .ok_or_else(|| "C12_PORT missing graph endpoint".to_owned())
        };
        let senses = inputs
            .iter()
            .map(|(name, _)| id(name))
            .collect::<Result<Vec<_>>>()?;
        let acts = outputs
            .iter()
            .map(|name| id(name))
            .collect::<Result<Vec<_>>>()?;
        let mut distinct = BTreeSet::new();
        if senses.is_empty()
            || acts.is_empty()
            || senses.len() > 4
            || acts.len() > 4
            || senses.iter().chain(&acts).any(|i| !distinct.insert(*i))
        {
            return Err("C12_PORT invalid native sensor placeholder or actuator output".into());
        }
        for (&i, (_, measured)) in senses.iter().zip(inputs) {
            let src = &g.blocks[i];
            if !matches!(src.op,Op::Constant(v) if v==0.)
                || src.desc.unit != *measured
                || src.desc.outputs != [Port::real(measured)?]
            {
                return Err("C12_PORT invalid native sensor placeholder or actuator output".into());
            }
        }
        for &i in &acts {
            let dst = &g.blocks[i];
            if dst.desc.unit != "V" || dst.desc.outputs != [Port::real("V")?] {
                return Err("C12_PORT invalid native sensor placeholder or actuator output".into());
            }
        }
        let capture = |m: &mut BTreeMap<String, (String, f64)>,
                       id: &str,
                       field: &str,
                       unit: &str,
                       value: f64|
         -> Result<()> {
            let key = format!("{id}.{field}");
            if m.remove(&key).is_none_or(|(u, x)| u != unit || x != value) {
                return Err(format!(
                    "C12_PARAMETER missing or mismatched {key} [{unit}]"
                ));
            }
            Ok(())
        };
        let mut owners = BTreeMap::new();
        for (j, b) in g.blocks.iter().enumerate() {
            let d = &b.desc;
            let unit = d.unit.as_str();
            if !matches!(unit, "V" | "A" | "V/s" | "1")
                || d.outputs.len() > 1
                || d.inputs
                    .iter()
                    .chain(&d.outputs)
                    .any(|p| p.width != 1 || p.kind != Kind::Ordinary)
                || (!multirate
                    && d.period
                        != match b.op {
                            Op::Delay | Op::DiscreteIntegrator => Some(clock[0]),
                            _ => None,
                        })
            {
                return Err(
                    "C12_TYPE unsupported scalar kind, width, display or memory clock".into(),
                );
            }
            if !d.outputs.is_empty() {
                owners.insert(b.output, j);
            }
            let mut lock =
                |name: &str, unit: &str, x: f64| capture(&mut locks, &d.id, name, unit, x);
            if multirate {
                match b.op {
                    Op::Hold | Op::Delay | Op::DiscreteIntegrator => {
                        let p = d.period.ok_or("C17_RATE sampled operation lacks period")?;
                        rates::multiple(p, clock[0])?;
                        lock("period", "s", p)?;
                    }
                    _ if d.period.is_some() => {
                        return Err("C17_RATE unsupported periodic op".into());
                    }
                    _ => {}
                }
            }
            match &b.op {
                Op::Hold if multirate => {}
                Op::Constant(x) if !senses.contains(&j) => lock("value", unit, *x)?,
                Op::Constant(_) | Op::Sum(_) => {}
                Op::Gain(x) => {
                    let gu=match d.args.as_slice() {
                        [_]=>"1",
                        [_,gu,input] if matches!(gu.as_str(),"1"|"V/A"|"1/s"|"V/A/s") && matches!(input.as_str(),"1"|"V"|"A"|"V/s")=>gu.as_str(),
                        _=>return Err("C12_TYPE expected declared signed scalar transfer gain and canonical input".into()),
                    };
                    lock("gain", gu, *x)?;
                }
                Op::Delay | Op::DiscreteIntegrator => lock("initial", unit, d.initial[0])?,
                Op::Saturation(lo, hi) => {
                    lock("lower", unit, *lo)?;
                    lock("upper", unit, *hi)?;
                }
                Op::Sink if d.kind == "scope" => {}
                _ => return Err(format!("C12_BLOCK unsupported operation {}", d.kind)),
            }
        }
        if !locks.is_empty() {
            return Err("C12_PARAMETER unconsumed parameter roles".into());
        }
        // Walk through memory edges too. Native graph scheduling independently
        // rejects instantaneous algebraic cycles. Reachability is not gain/stability.
        let mut cone = BTreeSet::new();
        for &act in &acts {
            let mut each = BTreeSet::new();
            let mut queue = vec![act];
            while let Some(j) = queue.pop() {
                if each.insert(j) {
                    for p in &g.blocks[j].inputs {
                        queue.push(*owners.get(p).ok_or("C12_PORT disconnected dependency")?);
                    }
                }
            }
            if !senses.iter().any(|i| each.contains(i)) {
                return Err("C12_DEPENDENCY sensor must feed actuator; isolated active subgraphs are not enrolled".into());
            }
            cone.extend(each);
        }
        if senses.iter().any(|i| !cone.contains(i))
            || g.blocks.iter().enumerate().any(|(j, b)| {
                if matches!(b.op, Op::Sink) {
                    b.inputs
                        .iter()
                        .any(|x| owners.get(x).is_none_or(|i| !cone.contains(i)))
                } else {
                    !cone.contains(&j)
                }
            })
        {
            return Err("C12_DEPENDENCY sensor must feed actuator; isolated active subgraphs are not enrolled".into());
        }
        let mut memory_ports = Vec::new();
        let mut seen = BTreeSet::new();
        for (alias, node) in observe {
            let i = id(&node)?;
            let b = &g.blocks[i];
            if !cone.contains(&i)
                || !matches!(b.op, Op::Delay | Op::DiscreteIntegrator)
                || !seen.insert(i)
            {
                return Err(
                    "C12_OBSERVE expected a distinct registered memory in the actuator cone".into(),
                );
            }
            memory_ports.push((format!("mem_{alias}_{}", b.desc.unit), b.output));
        }
        let drivers = acts.iter().map(|i| g.blocks[*i].output).collect();
        let session = GraphSession::new(g)?;
        let rates = if multirate {
            Some(rates::RatePorts::new(
                &session,
                &senses,
                &acts,
                &memory_ports,
            )?)
        } else {
            None
        };
        Ok(Self {
            rates,
            session,
            senses,
            drivers,
            pi_slots: None,
            sampled_terms: None,
            memory_ports,
            last_memory: Vec::new(),
        })
    }
}
