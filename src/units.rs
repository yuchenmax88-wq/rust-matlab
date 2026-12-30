//! Canonical SI exponents in the order kg, m, s, A, K, mol, cd.
//! Scale and affine offsets are applied at I/O, never in expression arithmetic.
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dimension([i16; 7]);
pub const ONE: Dimension = Dimension([0; 7]);
pub const SECOND: Dimension = Dimension([0, 0, 1, 0, 0, 0, 0]);

impl Dimension {
    pub fn exponents(self) -> [i16; 7] {
        self.0
    }
    /// Squared dimension for the input of a real square root. The existing
    /// ±64 exponent bound applies to both the output and its squared input.
    pub fn square(self) -> Result<Self> {
        let dims = self.0.map(|d| d * 2);
        if dims.iter().any(|d| d.abs() > 64) {
            return Err("unit exponent exceeds limit".into());
        }
        Ok(Self(dims))
    }
    pub fn combine(self, rhs: Self, op: u8) -> Result<Self> {
        match op {
            b'+' | b'-' if self == rhs => Ok(self),
            b'+' | b'-' => Err("addition/subtraction requires matching units".into()),
            b'*' => self.add_multiple(rhs, 1),
            b'/' => self.add_multiple(rhs, -1),
            _ => Err("unknown operator".into()),
        }
    }
    fn add_multiple(self, other: Self, n: i16) -> Result<Self> {
        let dims = std::array::from_fn(|i| self.0[i] + n * other.0[i]);
        if dims.iter().any(|d| d.abs() > 64) {
            return Err("unit exponent exceeds limit".into());
        }
        Ok(Self(dims))
    }
}

/// Named quantities add semantic checks beyond the seven SI exponents.
/// Unit parsing retains its legacy categories; graph ports also carry compound factors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Ordinary,
    AbsoluteTemperature,
    Angle,
    AngularSpeed,
    Frequency,
    Boolean,
    /// Graph-only supplementary angle/cycle exponents for an otherwise ordinary port.
    /// The fixed v2 canvas/UI headers project this to Ordinary; original primitive
    /// declarations remain the authority and their signatures are rebuilt on open.
    CompoundFactors([i16; 2]),
}
impl Kind {
    /// Coarse label used by legacy H2 displays, not a compatibility predicate.
    pub fn legacy_graph_kind(self) -> Self {
        match self {
            Self::CompoundFactors(_) => Self::Ordinary,
            kind => kind,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub kind: Kind,
    pub dimension: Dimension,
    scale: f64,
    offset: f64,
    kelvin: bool,
    ambiguous_signal: bool,
    labels: [i32; 2],
}

/// Identity of a parameter across database revisions and grid replacements.
/// Scale is deliberately absent (mV/deg and V/rad are the same quantity).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ParameterUnit {
    dimension: Dimension,
    kind: Kind,
    labels: [i32; 2],
}

// Compile-time quantities carry named angle/cycle factors even through intermediate
// products; SI exponents alone cannot distinguish cycles/s from radians/s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Quantity {
    dimension: Dimension,
    labels: [i32; 2],
    temperature: Temperature,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Temperature {
    Linear,
    Point,
    LegacyKelvin,
}
impl Quantity {
    pub(crate) fn linear(dimension: Dimension) -> Self {
        Self {
            dimension,
            labels: [0; 2],
            temperature: Temperature::Linear,
        }
    }
    pub(crate) fn from_unit(unit: Unit) -> Self {
        Self {
            dimension: unit.dimension,
            labels: unit.labels,
            temperature: if unit.affine() {
                Temperature::Point
            } else {
                Temperature::Linear
            },
        }
    }
    // A bare Kelvin declaration in an old model didn't record point vs interval.
    // Retain its direct display; never give this ambiguity to a computed difference.
    pub(crate) fn model_input(unit: Unit) -> Self {
        let mut q = Self::from_unit(unit);
        if unit.kelvin {
            q.temperature = Temperature::LegacyKelvin;
        }
        q
    }
    /// Full quantity signature actually inferred by the native equation
    /// compiler, including legacy Kelvin ambiguity. Not an ontology for
    /// physically different concepts that this model language cannot express.
    pub(crate) fn trace_signature(self) -> ([i16; 7], [i32; 2], &'static str) {
        let temperature = match self.temperature {
            Temperature::Linear => "linear",
            Temperature::Point => "absolute-point",
            Temperature::LegacyKelvin => "legacy-K-point-or-interval",
        };
        (self.dimension.exponents(), self.labels, temperature)
    }
    pub(crate) fn graph_kind(self, legacy: Kind) -> Result<Kind> {
        if self.labels == [0; 2] {
            return Ok(legacy);
        }
        // A parsed symbol has <=96 bytes and |atom exponent| <=64. An inferred
        // graph port combines at most two parsed symbols; even the loose bound
        // 2*96*64 fits i16. Keep broader expression arithmetic in i32; never truncate.
        let narrow = |v| i16::try_from(v).map_err(|_| "G_TYPE named graph exponent out of range");
        let factors = [narrow(self.labels[0])?, narrow(self.labels[1])?];
        Ok(if legacy == Kind::Ordinary {
            Kind::CompoundFactors(factors)
        } else {
            legacy
        })
    }

    // Preserve the historical canonical names of inferred gain inputs.
    pub(crate) fn port_kind(self) -> Kind {
        match (self.labels, self.dimension) {
            ([1, 0], ONE) => Kind::Angle,
            ([1, 0], Dimension([0, 0, -1, 0, 0, 0, 0])) => Kind::AngularSpeed,
            ([0, 1], Dimension([0, 0, -1, 0, 0, 0, 0])) => Kind::Frequency,
            _ => Kind::Ordinary,
        }
    }
    pub(crate) fn dimension(self) -> Dimension {
        self.dimension
    }
    pub(crate) fn accepts_display(self, unit: Unit) -> bool {
        self.dimension == unit.dimension
            && self.labels == unit.labels
            && (!unit.affine() || self.temperature != Temperature::Linear)
    }
    pub(crate) fn rate(self) -> Result<Self> {
        Self {
            temperature: Temperature::Linear,
            ..self
        }
        .combine(Self::linear(SECOND), b'/')
    }
    pub(crate) fn combine(self, rhs: Self, op: u8) -> Result<Self> {
        use Temperature::*;
        let dimension = self.dimension.combine(rhs.dimension, op)?;
        let (labels, temperature) = match op {
            b'+' | b'-' => {
                if self.labels != rhs.labels {
                    return Err("unit mismatch: incompatible named quantities".into());
                }
                let t = match (self.temperature, op, rhs.temperature) {
                    (Point, b'+', Point) => {
                        return Err("cannot add two absolute temperatures".into());
                    }
                    (Linear, b'-', Point) => {
                        return Err(
                            "cannot subtract an absolute temperature from an interval".into()
                        );
                    }
                    (Point | LegacyKelvin, b'-', Point | LegacyKelvin) => Linear,
                    (Point, _, _) | (_, _, Point) => Point,
                    (LegacyKelvin, _, _) | (_, _, LegacyKelvin) => LegacyKelvin,
                    _ => Linear,
                };
                (self.labels, t)
            }
            b'*' | b'/' => {
                if self.temperature == Point || rhs.temperature == Point {
                    return Err(
                        "absolute temperature is not a linear operand; take a difference first"
                            .into(),
                    );
                }
                let mut labels = [0; 2];
                for (i, label) in labels.iter_mut().enumerate() {
                    *label = if op == b'*' {
                        self.labels[i].checked_add(rhs.labels[i])
                    } else {
                        self.labels[i].checked_sub(rhs.labels[i])
                    }
                    .ok_or("named unit exponent exceeds limit")?;
                }
                (labels, Linear)
            }
            _ => unreachable!(),
        };
        Ok(Self {
            dimension,
            labels,
            temperature,
        })
    }
}
#[derive(Clone, Copy)]
enum AtomKind {
    Unity,
    Angle,
    Time,
    Frequency,
    Kelvin,
    Other,
}

impl AtomKind {
    fn of_base(name: &str) -> Self {
        match name {
            "1" => Self::Unity,
            "rad" | "deg" => Self::Angle,
            "s" => Self::Time,
            "Hz" => Self::Frequency,
            "K" => Self::Kelvin,
            _ => Self::Other,
        }
    }
}

fn base(name: &str) -> Option<[i16; 7]> {
    Some(match name {
        "1" | "rad" | "sr" => [0; 7],
        "kg" | "g" => [1, 0, 0, 0, 0, 0, 0],
        "m" => [0, 1, 0, 0, 0, 0, 0],
        "s" => SECOND.0,
        "A" => [0, 0, 0, 1, 0, 0, 0],
        "K" => [0, 0, 0, 0, 1, 0, 0],
        "mol" => [0, 0, 0, 0, 0, 1, 0],
        "cd" => [0, 0, 0, 0, 0, 0, 1],
        "Hz" => [0, 0, -1, 0, 0, 0, 0],
        "N" => [1, 1, -2, 0, 0, 0, 0],
        "Pa" => [1, -1, -2, 0, 0, 0, 0],
        "J" => [1, 2, -2, 0, 0, 0, 0],
        "W" => [1, 2, -3, 0, 0, 0, 0],
        "C" => [0, 0, 1, 1, 0, 0, 0],
        "V" => [1, 2, -3, -1, 0, 0, 0],
        "ohm" | "Ohm" | "Ω" => [1, 2, -3, -2, 0, 0, 0],
        "S" => [-1, -2, 3, 2, 0, 0, 0],
        "F" => [-1, -2, 4, 2, 0, 0, 0],
        "H" => [1, 2, -2, -2, 0, 0, 0],
        "Wb" => [1, 2, -2, -1, 0, 0, 0],
        "T" => [1, 0, -2, -1, 0, 0, 0],
        "L" => [0, 3, 0, 0, 0, 0, 0],
        _ => return None,
    })
}
fn try_atom(name: &str) -> Option<(Dimension, f64, AtomKind)> {
    let factor = |s: &str| if matches!(s, "g" | "L") { 1e-3 } else { 1. };
    if let Some(d) = base(name) {
        return Some((Dimension(d), factor(name), AtomKind::of_base(name)));
    }
    if name == "deg" {
        return Some((ONE, std::f64::consts::PI / 180., AtomKind::Angle));
    }
    for (prefix, scale) in [
        ("T", 1e12),
        ("G", 1e9),
        ("M", 1e6),
        ("k", 1e3),
        ("h", 1e2),
        ("da", 1e1),
        ("d", 1e-1),
        ("c", 1e-2),
        ("m", 1e-3),
        ("u", 1e-6),
        ("µ", 1e-6),
        ("μ", 1e-6),
        ("n", 1e-9),
        ("p", 1e-12),
        ("f", 1e-15),
    ] {
        if let Some(s) = name.strip_prefix(prefix)
            && !matches!(s, "kg" | "1")
            && let Some(d) = base(s)
        {
            return Some((Dimension(d), scale * factor(s), AtomKind::of_base(s)));
        }
    }
    None
}
fn atom(name: &str) -> Result<(Dimension, f64, AtomKind)> {
    try_atom(name).ok_or_else(|| format!("unknown unit {name}"))
}
#[cfg(feature = "runtime-scalable-value-experimental")]
pub(crate) fn ordinary_atom_scale(symbol: &str, expected: &str) -> Option<f64> {
    let (dimension, scale, kind) = try_atom(symbol)?;
    let (want, coherent, expected_kind) = try_atom(expected)?;
    (dimension == want
        && coherent == 1.
        && matches!(
            (kind, expected_kind),
            (AtomKind::Other, AtomKind::Other) | (AtomKind::Time, AtomKind::Time)
        ))
    .then_some(scale)
}

impl Unit {
    /// Flat products/quotients with signed integer powers, evaluated left to right.
    pub fn parse(s: &str) -> Result<Self> {
        if s.is_empty() || s.len() > 96 {
            return Err("empty or oversized unit".into());
        }
        if matches!(s, "degC" | "°C" | "degF" | "°F") {
            let (scale, offset) = if s.ends_with('C') {
                (1., 273.15)
            } else {
                (5. / 9., 459.67 * 5. / 9.)
            };
            return Ok(Self {
                kind: Kind::AbsoluteTemperature,
                dimension: Dimension([0, 0, 0, 0, 1, 0, 0]),
                scale,
                offset,
                kelvin: false,
                ambiguous_signal: false,
                labels: [0, 0],
            });
        }
        let mut dimension = ONE;
        let mut scale = 1.;
        let mut sign = 1i16;
        let (mut angle, mut time, mut frequency, mut kelvin) = (0i32, 0i32, 0i32, 0i32);
        let mut other = false;
        for part in s.split_inclusive(['*', '/']) {
            let item = part.trim_end_matches(['*', '/']);
            let (name, power) = if let Some((name, exp)) = item.split_once('^') {
                let n = exp.parse::<i16>().map_err(|_| "invalid unit power")?;
                if !(-64..=64).contains(&n) {
                    return Err("unit exponent exceeds limit".into());
                }
                (name, n * sign)
            } else {
                (item, sign)
            };
            let (d, f, primitive) = atom(name)?;
            let exponent = i32::from(power);
            match primitive {
                AtomKind::Unity => (),
                AtomKind::Angle => angle += exponent,
                AtomKind::Time => time += exponent,
                AtomKind::Frequency => frequency += exponent,
                AtomKind::Kelvin => kelvin += exponent,
                AtomKind::Other => other |= exponent != 0,
            }
            dimension = dimension.add_multiple(d, power)?;
            scale *= f.powi(power as i32);
            if !scale.is_normal() {
                return Err("unit scale out of range".into());
            }
            sign = if part.ends_with('/') { -1 } else { 1 };
        }
        if s.ends_with(['*', '/']) {
            return Err("trailing unit operator".into());
        }
        // Classify named quantities from their parsed factors. Bare reciprocal
        // seconds remain an ordinary rate; they do not specify cycles or radians.
        let kind = match (angle, time, frequency, kelvin, other) {
            (1, 0, 0, 0, false) => Kind::Angle,
            (1, -1, 0, 0, false) => Kind::AngularSpeed,
            (0, 0, 1, 0, false) => Kind::Frequency,
            _ => Kind::Ordinary,
        };
        Ok(Self {
            kind,
            dimension,
            scale,
            offset: 0.,
            kelvin: (angle, time, frequency, kelvin, other) == (0, 0, 0, 1, false),
            labels: [angle, frequency],
            ambiguous_signal: kind == Kind::Ordinary && (angle != 0 || frequency != 0),
        })
    }

    /// Old project/database formats have no distinction between temperature
    /// scales and temperature intervals. Only those parameter APIs use this
    /// grouping, never graph ports (where K is linear).
    pub(crate) fn parameter_unit(self) -> ParameterUnit {
        ParameterUnit {
            dimension: self.dimension,
            kind: if self.kelvin {
                Kind::AbsoluteTemperature
            } else {
                self.kind
            },
            labels: self.labels,
        }
    }
    /// Native ordinary parameters are linear quantities; the legacy parameter
    /// table's temperature-point convention and special source fields do not apply.
    pub(crate) fn matches_ordinary_linear(self, expected: Self) -> bool {
        self.kind == Kind::Ordinary
            && expected.kind == Kind::Ordinary
            && !self.affine()
            && !expected.affine()
            && Quantity::from_unit(self) == Quantity::from_unit(expected)
    }

    pub(crate) fn coherent(s: &str) -> Result<Dimension> {
        let u = Self::parse(s)?;
        if u.scale != 1. || u.offset != 0. {
            return Err(format!("legacy catalog requires coherent SI units: {s}"));
        }
        Ok(u.dimension)
    }
    /// Returns the scale for differences; offsets are never multiplied by gains.
    pub fn scale(self) -> f64 {
        self.scale
    }
    pub fn affine(self) -> bool {
        self.offset != 0.
    }
    pub fn to_si(self, x: f64) -> Result<f64> {
        let y = x * self.scale + self.offset;
        if !y.is_finite() || (x != 0. && y == 0. && self.offset == 0.) {
            return Err("unit conversion out of range".into());
        }
        Ok(y)
    }
    pub fn from_si(self, x: f64) -> Result<f64> {
        let y = (x - self.offset) / self.scale;
        if !y.is_finite() || (x != self.offset && y == 0.) {
            return Err("unit conversion out of range".into());
        }
        Ok(y)
    }
    pub fn convert(self, x: f64, to: Self) -> Result<f64> {
        if self.dimension != to.dimension {
            return Err("incompatible units".into());
        }
        // A per-angle (or per-cycle) coefficient has no standalone conversion
        // to its numerator: that would require the missing physical factor.
        if (self.ambiguous_signal || to.ambiguous_signal)
            && self.parameter_unit() != to.parameter_unit()
        {
            return Err(
                "ambiguous angle or frequency units; use an explicit equivalent unit".into(),
            );
        }
        // A term with Kelvin dimensions is not necessarily a temperature
        // point. Only a declared point or the legacy pure-Kelvin scale may
        // cross an origin offset. Linear-to-linear conversion does not use it.
        if (self.affine() || to.affine()) && self.parameter_unit() != to.parameter_unit() {
            return Err(
                "absolute temperature conversion requires a declared temperature scale".into(),
            );
        }
        // The factor 2π is appropriate only for the explicitly named pair.
        // A decay constant 1/s is not necessarily a cycle frequency.
        // Form the per-revolution factor first (exactly 360 in degrees).
        let per_turn = |u: Self| std::f64::consts::TAU / u.scale;
        let z = match (self.kind, to.kind) {
            (Kind::Frequency, Kind::AngularSpeed) => x * (self.scale * per_turn(to)),
            (Kind::AngularSpeed, Kind::Frequency) => x / (to.scale * per_turn(self)),
            _ => return to.from_si(self.to_si(x)?),
        };
        if !z.is_finite() || (z == 0. && x != 0.) {
            return Err("unit conversion out of range".into());
        }
        Ok(z)
    }
}

pub(crate) fn validate_value(symbol: &str, value: f64) -> Result<()> {
    let unit = Unit::parse(symbol)?;
    let x = unit.to_si(value)?;
    // Legacy parameter tables have no constraints column. Keep their passive
    // component convention only for simple named units, not e.g. signed rad/s.
    // Signal values are not parameter fields and never go through this policy.
    if x <= 0.
        && (unit.kind == Kind::Frequency
            || (!symbol.contains(['*', '/', '^'])
                && ["ohm", "F", "H", "s"]
                    .iter()
                    .any(|s| base(s) == Some(unit.dimension.0))))
    {
        return Err(format!("{symbol} must be positive"));
    }
    Ok(())
}

#[cfg(test)]
mod graph_factor_range {
    use super::*;

    #[test]
    fn graph_projection_never_wraps_a_wider_expression_factor() {
        let quantity = |labels| Quantity {
            labels,
            ..Quantity::linear(ONE)
        };
        for legacy in [Kind::Ordinary, Kind::Angle] {
            for pair in [[32768, 0], [0, -32769], [i32::MAX, 1], [1, i32::MIN]] {
                assert!(quantity(pair).graph_kind(legacy).is_err());
            }
        }
        assert_eq!(
            quantity([32767, -32768])
                .graph_kind(Kind::Ordinary)
                .unwrap(),
            Kind::CompoundFactors([i16::MAX, i16::MIN])
        );
        // All expression steps retain wider checked i32 arithmetic, independent
        // of graph storage. A representable intermediate outside i16 cannot
        // disappear by projection; overflowing the wider sum fails separately.
        assert!(
            quantity([i32::MAX, 0])
                .combine(quantity([1, 0]), b'*')
                .is_err()
        );
        assert!(
            quantity([i32::MIN, 0])
                .combine(quantity([1, 0]), b'/')
                .is_err()
        );
        let wide = quantity([32767, 0])
            .combine(quantity([1, 0]), b'*')
            .unwrap();
        assert!(wide.graph_kind(Kind::Ordinary).is_err());
        let restored = wide.combine(quantity([1, 0]), b'/').unwrap();
        assert_eq!(
            restored.graph_kind(Kind::Ordinary).unwrap(),
            Kind::CompoundFactors([32767, 0])
        );
    }
}
