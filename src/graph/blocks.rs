use super::*;

#[derive(Debug)]
pub(super) enum Rounding {
    Floor,
    Ceil,
    NearestAwayFromZero,
    TowardZero,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ExtremumMode {
    Min,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RealUnary {
    Exp,
    Log,
    Log10,
    Pow2,
    Pow10,
    Square,
    Reciprocal,
    TrigSin,
    TrigCos,
}

impl RealUnary {
    pub(super) fn evaluate(self, x: f64) -> Result<f64> {
        let value = match self {
            Self::Exp => x.exp(),
            Self::Log => x.ln(),
            Self::Log10 => x.log10(),
            Self::Pow2 => 2.0_f64.powf(x),
            Self::Pow10 => 10.0_f64.powf(x),
            Self::Square => x * x,
            Self::Reciprocal => {
                if x == 0.0 {
                    return Err("division by zero in reciprocal".into());
                }
                1.0 / x
            }
            Self::TrigSin => x.sin(),
            Self::TrigCos => x.cos(),
        };
        // Do not expose NaN/Infs from real exp/log/reciprocal or a square
        // overflow to the bounded graph. Negative log inputs are rejected
        // explicitly rather than returned as a domain error value.
        if !value.is_finite() {
            return Err(match self {
                Self::Log | Self::Log10 if x < 0.0 => "logarithm of negative input",
                Self::Log | Self::Log10 if x == 0.0 => "logarithm of zero",
                Self::Reciprocal => "reciprocal overflow",
                _ => "non-finite unary math output",
            }
            .into());
        }
        Ok(value)
    }
}

#[derive(Debug)]
pub(super) enum Op {
    Constant(f64),
    Step(f64, f64, f64),
    Ramp(f64, f64),
    Sine(f64, f64, f64, f64),
    Pulse(f64, f64, f64, f64),
    Random(u64, f64, f64),
    Gain(f64),
    Sum(Vec<f64>),
    Product,
    Divide,
    Abs,
    Signum,
    Sqrt,
    Power(i32),
    Round(Rounding),
    Extremum(ExtremumMode),
    RealUnary(RealUnary),
    Integrator,
    Derivative(f64),
    Linear(StateSpace),
    Delay,
    Hold,
    DiscreteIntegrator,
    SampledIntegrator(Reset),
    Saturation(f64, f64),
    DeadZone(f64, f64),
    Relay(f64, f64, f64, f64),
    NativeRelay(f64, f64, f64, f64),
    Rate(f64, f64),
    And,
    Or,
    Not,
    Compare(String),
    Switch,
    NativeSwitch(SwitchCriterion, f64),
    Selector(usize),
    Mux,
    Demux,
    Pid(Pid),
    SampledPid(Pid),
    Sink,
}
impl Op {
    pub fn continuous(&self) -> bool {
        matches!(
            self,
            Self::Integrator | Self::Derivative(_) | Self::Linear(_) | Self::Pid(_)
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reset {
    None,
    Rising,
    Falling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SwitchCriterion {
    Greater,
    GreaterOrEqual,
    NotEqualZero,
}

fn positive(s: &str) -> Result<f64> {
    let x = number(s)?;
    if x <= 0. {
        return Err("must be positive".into());
    }
    Ok(x)
}
fn vector(s: &str) -> Result<Vec<f64>> {
    s.split(',').map(number).collect()
}
fn width(s: &str) -> Result<usize> {
    s.parse::<usize>()
        .ok()
        .filter(|w| (2..=WIDTH).contains(w))
        .ok_or("expected width 2..16".into())
}
fn linear(u: &str) -> Result<Port> {
    let p = Port::real(u)?;
    if p.kind == Kind::AbsoluteTemperature {
        return Err("affine units require an explicit difference".into());
    }
    Ok(p)
}
fn bounds(a: f64, b: f64) -> Result<(f64, f64)> {
    if a >= b {
        return Err("lower bound must precede upper".into());
    }
    Ok((a, b))
}

impl Block {
    pub(super) fn new(id: &str, k: &str, u: &str, args: &[&str]) -> Result<Self> {
        use Op::*;
        let unit = Unit::parse(u)?;
        let p = Port::real(u)?;
        let quantity = Quantity::from_unit(unit);
        let val = |s: &str| unit.to_si(number(s)?);
        let scaled = |s: &str| {
            let input = number(s)?;
            let x = input * unit.scale();
            if !x.is_finite() || (x == 0. && input != 0.) {
                return Err("non-finite or underflowing scaled input".to_string());
            }
            Ok(x)
        };
        let mut initial = vec![];
        let mut period = None;
        let mut outputs = vec![p];
        let logic = Port::boolean();
        if unit.affine()
            && !matches!(
                k,
                "constant"
                    | "step"
                    | "ramp"
                    | "scope"
                    | "display"
                    | "log"
                    | "saturation"
                    | "delay"
                    | "hold"
                    | "switch"
            )
        {
            return Err(
                "absolute temperature is not a linear quantity; use K for differences".into(),
            );
        }
        let (op, inputs) = match (k, args) {
            ("constant", [v]) => (Constant(val(v)?), vec![]),
            ("step", [t, a, b]) => (Step(number(t)?, val(a)?, val(b)?), vec![]),
            ("ramp", [s, b]) => (Ramp(scaled(s)?, val(b)?), vec![]),
            ("sine", [amp, hz, phase, bias]) => (
                Sine(scaled(amp)?, positive(hz)?, number(phase)?, val(bias)?),
                vec![],
            ),
            ("pulse", [t, per, on, off]) => {
                let per = positive(per)?;
                let t = positive(t)?;
                if t >= per {
                    return Err("pulse needs 0 < width < period".into());
                }
                (Pulse(t, per, val(on)?, val(off)?), vec![])
            }
            ("random", [per, seed, lo, hi]) => {
                period = Some(positive(per)?);
                let (lo, hi) = bounds(val(lo)?, val(hi)?)?;
                (
                    Random(seed.parse().map_err(|_| "invalid seed")?, lo, hi),
                    vec![],
                )
            }
            ("gain", [v]) => (Gain(number(v)?), vec![p]),
            ("gain", [v, g, rest @ ..]) if rest.len() <= 1 => {
                let gain = Unit::parse(g)?;
                if gain.affine() {
                    return Err("affine gain".into());
                }
                // Derive input = output/gain, including the named angle/cycle
                // factors. A motor constant may cancel radians; plain gain
                // cannot silently rename Hz.
                let wanted = quantity.combine(Quantity::from_unit(gain), b'/')?;
                let src = if let Some(symbol) = rest.first() {
                    let src = linear(symbol)?;
                    if !wanted.accepts_display(Unit::parse(symbol)?) {
                        return Err("G_TYPE incompatible gain unit".into());
                    }
                    src
                } else {
                    Port::from_quantity(wanted, wanted.port_kind())?
                };
                (Gain(gain.to_si(number(v)?)?), vec![src])
            }
            ("sum", [signs])
                if !signs.is_empty()
                    && signs.len() <= WIDTH
                    && signs.bytes().all(|c| matches!(c, b'+' | b'-')) =>
            {
                (
                    Sum(signs
                        .bytes()
                        .map(|c| if c == b'+' { 1. } else { -1. })
                        .collect()),
                    vec![p; signs.len()],
                )
            }
            ("difference", [src]) => {
                let q = Port::real(src)?;
                if q.kind != Kind::AbsoluteTemperature || p != Port::real("K")? {
                    return Err("G_TYPE expected temperature difference".into());
                }
                (Sum(vec![1., -1.]), vec![q, q])
            }
            ("product" | "divide", [a, b]) => {
                let source = (
                    Quantity::from_unit(Unit::parse(a)?),
                    Quantity::from_unit(Unit::parse(b)?),
                );
                let (a, b) = (linear(a)?, linear(b)?);
                let div = k == "divide";
                if !source
                    .0
                    .combine(source.1, if div { b'/' } else { b'*' })?
                    .accepts_display(unit)
                {
                    return Err("G_TYPE incompatible product unit".into());
                }
                (if div { Divide } else { Product }, vec![a, b])
            }
            ("abs", []) => (Abs, vec![p]),
            ("signum", []) => (Signum, vec![p]),
            // Integer-valued operations retain the real scalar's dimension.
            // Affine display units are excluded above: a rounded Celsius value
            // is not a rounded thermodynamic temperature in kelvin.
            ("floor" | "ceil" | "round" | "fix", []) => {
                let mode = match k {
                    "floor" => Rounding::Floor,
                    "ceil" => Rounding::Ceil,
                    "round" => Rounding::NearestAwayFromZero,
                    "fix" => Rounding::TowardZero,
                    _ => return Err("invalid rounding mode".into()),
                };
                (Round(mode), vec![p])
            }
            ("minimum" | "maximum", []) => {
                let mode = if k == "minimum" {
                    ExtremumMode::Min
                } else {
                    ExtremumMode::Max
                };
                (Extremum(mode), vec![p, p])
            }
            ("exp" | "ln" | "log10" | "pow2" | "pow10" | "square" | "reciprocal", []) => {
                if unit.dimension != ONE || p.kind != Kind::Ordinary {
                    return Err("G_TYPE real transcendental and reciprocal operations require an ordinary dimensionless scalar".into());
                }
                let op = match k {
                    "exp" => self::RealUnary::Exp,
                    "ln" => self::RealUnary::Log,
                    "log10" => self::RealUnary::Log10,
                    "pow2" => self::RealUnary::Pow2,
                    "pow10" => self::RealUnary::Pow10,
                    "square" => self::RealUnary::Square,
                    "reciprocal" => self::RealUnary::Reciprocal,
                    _ => return Err("invalid unary real math operation".into()),
                };
                (RealUnary(op), vec![p])
            }
            ("sqrt", []) => {
                if p.kind.legacy_graph_kind() != Kind::Ordinary {
                    return Err("G_TYPE sqrt requires an ordinary real output unit".into());
                }
                // A square root is real only for a compatible squared input
                // dimension. The graph keeps SI values; the declared output
                // unit supplies display scaling only. Boolean, angular and
                // other special kinds are not inferred through this operator.
                (
                    Sqrt,
                    vec![Port::from_quantity(
                        quantity.combine(quantity, b'*')?,
                        Kind::Ordinary,
                    )?],
                )
            }
            // Native Trigonometry requires radians. These graph operators
            // likewise take a real SI angle: a declared degree angle converts
            // at its input, while the ordinary numeric output is not an angle.
            ("sin" | "cos", []) => {
                let input = if p.kind == Kind::Angle {
                    // A declared rad/deg quantity converts to an SI angle at
                    // the input; sin/cos returns an ordinary dimensionless
                    // scalar, never an angle in the declared output unit.
                    outputs[0] = Port::derived(ONE);
                    Port::real("rad")?
                } else if p.kind == Kind::Ordinary && p.dimension == ONE {
                    // Native SLX numeric channels are unitless; their real
                    // radians convention is also represented by `1`.
                    outputs[0] = p;
                    p
                } else {
                    return Err("G_TYPE sin/cos require radians or degrees, or a dimensionless ordinary scalar".into());
                };
                let op = if k == "sin" {
                    self::RealUnary::TrigSin
                } else {
                    self::RealUnary::TrigCos
                };
                (RealUnary(op), vec![input])
            }
            ("power", [src, exp]) => {
                let source = Quantity::from_unit(Unit::parse(src)?);
                let src = linear(src)?;
                let n = exp
                    .parse::<i32>()
                    .ok()
                    .filter(|n| (-16..=16).contains(n))
                    .ok_or("expected integer exponent -16..16")?;
                let mut q = Quantity::linear(ONE);
                for _ in 0..n.abs() {
                    q = q.combine(source, if n < 0 { b'/' } else { b'*' })?;
                }
                if !q.accepts_display(unit) {
                    return Err("G_TYPE incompatible power unit".into());
                }
                (Power(n), vec![src])
            }
            ("integrator", [x]) | ("discrete_integrator", [_, x]) => {
                initial.push(val(x)?);
                let input = if p.kind == Kind::Angle {
                    Port::real("rad/s")?
                } else {
                    Port::from_quantity(quantity.rate()?, Kind::Ordinary)?
                };
                let op = if k == "integrator" {
                    Integrator
                } else {
                    period = Some(positive(args[0])?);
                    DiscreteIntegrator
                };
                (op, vec![input])
            }
            ("sampled_integrator", [per, reset, bias]) => {
                let reset = match *reset {
                    "none" => Reset::None,
                    "rising" => Reset::Rising,
                    "falling" => Reset::Falling,
                    _ => {
                        return Err(
                            "sampled_integrator reset must be none, rising or falling".into()
                        );
                    }
                };
                period = Some(positive(per)?);
                initial.push(val(bias)?);
                let rate = Port::from_quantity(quantity.rate()?, Kind::Ordinary)?;
                let mut inputs = vec![rate, Port::real("1")?];
                if reset == Reset::None {
                    inputs.pop();
                }
                (SampledIntegrator(reset), inputs)
            }
            ("derivative", [tau]) => {
                initial.push(0.);
                let input = if p.kind == Kind::AngularSpeed {
                    Port::real("rad")?
                } else {
                    Port::from_quantity(
                        quantity.combine(Quantity::linear(SECOND), b'*')?,
                        Kind::Ordinary,
                    )?
                };
                (Derivative(positive(tau)?), vec![input])
            }
            ("transfer", [src, num, den]) => {
                let sys = Transfer::new(vector(num)?, vector(den)?)?.state_space()?;
                initial = vec![0.; sys.order()];
                (Linear(sys), vec![linear(src)?])
            }
            ("state_space", [src, a, b, c, d, x]) => {
                let sys = StateSpace::new(vector(a)?, vector(b)?, vector(c)?, number(d)?)?;
                initial = vector(x)?;
                if initial.len() != sys.order() {
                    return Err("wrong initial state dimension".into());
                }
                (Linear(sys), vec![linear(src)?])
            }
            ("delay", [per, v]) => {
                initial.push(val(v)?);
                period = Some(positive(per)?);
                (Delay, vec![p])
            }
            ("hold", [per]) => {
                period = Some(positive(per)?);
                (Hold, vec![p])
            }
            ("saturation" | "dead_zone", [lo, hi]) => {
                let (lo, hi) = bounds(val(lo)?, val(hi)?)?;
                (
                    if k == "saturation" {
                        Saturation(lo, hi)
                    } else {
                        DeadZone(lo, hi)
                    },
                    vec![p],
                )
            }
            ("relay", [lo, hi, off, on]) => {
                let (lo, hi) = bounds(val(lo)?, val(hi)?)?;
                initial.push(val(off)?);
                (Relay(lo, hi, val(off)?, val(on)?), vec![p])
            }
            ("native_relay", [lo, hi, off, on]) => {
                // Native inclusive thresholds, with an initial decision on the
                // first input. Keep old relay's strict bounds and off state.
                let (lo, hi) = (val(lo)?, val(hi)?);
                if lo > hi {
                    return Err("native relay lower threshold must not exceed upper".into());
                }
                (NativeRelay(lo, hi, val(off)?, val(on)?), vec![p])
            }
            ("rate_limit", [per, fall, rise, x]) => {
                period = Some(positive(per)?);
                initial.push(val(x)?);
                let (fall, rise) = (scaled(fall)?, scaled(rise)?);
                if fall <= 0. || rise <= 0. {
                    return Err("rates must be positive".into());
                }
                (Rate(fall, rise), vec![p])
            }
            ("compare", [src, op])
                if u == "1" && matches!(*op, "lt" | "le" | "eq" | "ne" | "ge" | "gt") =>
            {
                outputs[0] = logic;
                (Compare(op.to_string()), vec![Port::real(src)?; 2])
            }
            ("and" | "or" | "not", []) if u == "1" => {
                outputs[0] = logic;
                (
                    match k {
                        "and" => And,
                        "or" => Or,
                        _ => Not,
                    },
                    vec![logic; if k == "not" { 1 } else { 2 }],
                )
            }
            ("switch", []) => (Switch, vec![logic, p, p]),
            ("native_switch", [criterion, threshold])
                if matches!(*criterion, "gt" | "ge" | "ne") =>
            {
                // Native Simulink switch port order: true, control, false.
                // Keep the separate strict/thresholded conditions apart from
                // the legacy boolean-control `switch`; only gt/ge compare
                // with the literal threshold. `ne` always compares to zero.
                let criterion = match *criterion {
                    "gt" => SwitchCriterion::Greater,
                    "ge" => SwitchCriterion::GreaterOrEqual,
                    "ne" => SwitchCriterion::NotEqualZero,
                    _ => unreachable!(),
                };
                (NativeSwitch(criterion, val(threshold)?), vec![p; 3])
            }
            ("mux", [w]) => {
                let w = width(w)?;
                outputs[0].width = w;
                (Mux, vec![p; w])
            }
            ("demux", [w]) => {
                let w = width(w)?;
                outputs = vec![p; w];
                (Demux, vec![Port { width: w, ..p }])
            }
            ("selector", [w, i]) => {
                let width = width(w)?;
                let i = i
                    .parse()
                    .ok()
                    .filter(|i: &usize| *i < width)
                    .ok_or("selector index out of bounds")?;
                (Selector(i), vec![Port { width, ..p }])
            }
            ("pid", [src, kp, ki, kd, tau, lo, hi])
            | ("sampled_pid", [_, src, kp, ki, kd, tau, lo, hi]) => {
                let pid = crate::control::Pid::new(
                    number(kp)?,
                    number(ki)?,
                    number(kd)?,
                    number(tau)?,
                    val(lo)?,
                    val(hi)?,
                )?;
                initial = vec![0.; 2];
                let op = if k == "pid" {
                    Pid(pid)
                } else {
                    period = Some(positive(args[0])?);
                    SampledPid(pid)
                };
                (op, vec![linear(src)?])
            }
            ("scope" | "display" | "log", []) => {
                outputs.clear();
                (Sink, vec![p])
            }
            _ => return Err(format!("invalid {k} configuration")),
        };
        let direct = match &op {
            Integrator | Delay | DiscreteIntegrator | SampledIntegrator(_) => false,
            Linear(sys) => sys.direct(),
            _ => !inputs.is_empty(),
        };
        let wires = vec![0; inputs.len()];
        Ok(Self {
            desc: Description {
                id: id.into(),
                kind: k.into(),
                unit: u.into(),
                args: args.iter().map(|s| s.to_string()).collect(),
                inputs,
                outputs,
                direct,
                period,
                initial,
            },
            op,
            unit,
            output: 0,
            state: 0,
            inputs: wires,
        })
    }
}
