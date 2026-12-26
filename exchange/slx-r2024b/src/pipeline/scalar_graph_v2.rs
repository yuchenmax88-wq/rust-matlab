//! Closed typed stateless scalar graph projection for the separately selected
//! Windows R2024b v2 source profile. No source expression is evaluated.
use super::super::DirectWire;
use super::{Event, LOW, Reject, Result, SYSTEM_PART, display_id, rect, scalar, scan, wire_port};
use std::collections::{BTreeMap, BTreeSet};
const MAX_NODES: usize = 5;
const MAX_EDGES: usize = 4;
const MAX_DEN: u8 = 24; // <= four numeric factors, each <= 6 binary fraction bits.

fn bad(reason: &'static str) -> Reject<'static> {
    Reject {
        part: SYSTEM_PART,
        reason,
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::pipeline) struct Dyadic {
    numerator: i128,
    power: u8,
}
impl Dyadic {
    fn exact(numerator: i128, power: u8) -> Result<'static, Self> {
        if power > MAX_DEN {
            return Err(bad("exact-arithmetic-range"));
        }
        if numerator == 0 {
            return Ok(Self {
                numerator: 0,
                power: 0,
            });
        }
        let remove = numerator.trailing_zeros().min(u32::from(power));
        let n = numerator >> remove;
        let denominator = power - remove as u8;
        // Removing all trailing zeros for the precision test also admits
        // large exactly representable integer multiples of powers of two.
        let a = n.unsigned_abs();
        let significand = a >> a.trailing_zeros();
        if significand.ilog2() >= 53 {
            return Err(bad("inexact-binary64-intermediate"));
        }
        // i128 bounds and denominator <= 2^24 guarantee normal finite nonzero.
        Ok(Self {
            numerator: n,
            power: denominator,
        })
    }
    fn literal(raw: &str) -> Result<'static, Self> {
        let fail = || bad("unsupported-exact-scalar-literal");
        let (negative, raw) = if let Some(t) = raw.strip_prefix('-') {
            (true, t)
        } else {
            (false, raw)
        };
        let (left, right) = match raw.split_once('.') {
            Some((l, r)) if !r.is_empty() && r.len() <= 6 => (l, r),
            Some(_) => return Err(fail()),
            None => (raw, ""),
        };
        if left.is_empty()
            || left.len() > 7
            || (left.len() > 1 && left.starts_with('0'))
            || !left
                .bytes()
                .chain(right.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(fail());
        }
        let digits = right.len() as u8;
        let scale = 10i128.pow(u32::from(digits));
        let whole = left.parse::<i128>().map_err(|_| fail())?;
        let frac = if right.is_empty() {
            0
        } else {
            right.parse::<i128>().map_err(|_| fail())?
        };
        // With bounded digits these operations are well within signed i128.
        let abs = whole * scale + frac;
        if abs > 1_000_000 * scale || (negative && abs == 0) {
            return Err(fail());
        }
        let five = 5i128.pow(u32::from(digits));
        if abs % five != 0 {
            return Err(fail());
        } // Non-dyadic decimal unproven.
        let n = abs / five;
        Self::exact(if negative { -n } else { n }, digits)
    }
    fn product(self, rhs: Self) -> Result<'static, Self> {
        if (self.numerator == 0 || rhs.numerator == 0)
            && ((self.numerator < 0) != (rhs.numerator < 0))
        {
            // Original MATLAB diagnostic gives -0; native source and result
            // contract does not yet prove that bit survives. Do not normalize.
            return Err(bad("negative-zero-unproven"));
        }
        let numerator = self
            .numerator
            .checked_mul(rhs.numerator)
            .ok_or(bad("exact-arithmetic-range"))?;
        Self::exact(
            numerator,
            self.power
                .checked_add(rhs.power)
                .ok_or(bad("exact-arithmetic-range"))?,
        )
    }
    fn add(self, rhs: Self) -> Result<'static, Self> {
        let power = self.power.max(rhs.power);
        let scaled = |x: Self| {
            x.numerator
                .checked_mul(1i128 << u32::from(power - x.power))
                .ok_or(bad("exact-arithmetic-range"))
        };
        let n = scaled(self)?
            .checked_add(scaled(rhs)?)
            .ok_or(bad("exact-arithmetic-range"))?;
        // Both inputs exclude negative zero. Under nearest-even binary64,
        // exact cancellation of opposite signs produces positive zero.
        Self::exact(n, power)
    }
    pub(in crate::pipeline) fn value(self) -> f64 {
        // Proven exact significand and denominator power of two.
        self.numerator as f64 / (1u64 << u32::from(self.power)) as f64
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::pipeline) enum NodeKind {
    Constant(Dyadic),
    Gain(Dyadic),
    Sum,
    Outport,
}
impl NodeKind {
    pub(in crate::pipeline) fn source_kind(self) -> &'static str {
        match self {
            Self::Constant(_) => "Constant",
            Self::Gain(_) => "Gain",
            Self::Sum => "Sum",
            Self::Outport => "Outport",
        }
    }
    pub(in crate::pipeline) fn native_kind(self) -> &'static str {
        match self {
            Self::Constant(_) => "constant",
            Self::Gain(_) => "gain",
            Self::Sum => "sum",
            Self::Outport => "log",
        }
    }
    pub(in crate::pipeline) fn inputs(self) -> usize {
        match self {
            Self::Constant(_) => 0,
            Self::Gain(_) | Self::Outport => 1,
            Self::Sum => 2,
        }
    }
    pub(in crate::pipeline) fn outputs(self) -> usize {
        usize::from(!matches!(self, Self::Outport))
    }
}
#[derive(Debug, Eq, PartialEq)]
pub(in crate::pipeline) struct Node {
    pub(in crate::pipeline) sid: u32,
    pub(in crate::pipeline) name: String,
    pub(in crate::pipeline) kind: NodeKind,
    pub(in crate::pipeline) rectangle: [i32; 4],
}
#[derive(Debug, Eq, PartialEq)]
pub(in crate::pipeline) struct GraphProof {
    pub(in crate::pipeline) nodes: Vec<Node>,
    pub(in crate::pipeline) wires: Vec<DirectWire>,
    pub(in crate::pipeline) exact_output: Dyadic,
}
struct Cursor<'a, 's> {
    events: &'a [Event<'s>],
    at: usize,
}
impl<'a, 's> Cursor<'a, 's> {
    fn take(&mut self) -> Option<&'a Event<'s>> {
        let x = self.events.get(self.at)?;
        self.at += 1;
        Some(x)
    }
    fn opening(&self, name: &str) -> bool {
        matches!(self.events.get(self.at),Some(Event::Open(n,_)) if *n==name)
    }
    fn open(&mut self, name: &str) -> Result<'static, &'a BTreeMap<&'s str, &'s str>> {
        match self.take() {
            Some(Event::Open(n, a)) if *n == name => Ok(a),
            _ => Err(bad("unexpected-system-record")),
        }
    }
    fn close(&mut self, name: &str) -> Result<'static, ()> {
        if matches!(self.take(),Some(Event::Close(n)) if *n==name) {
            Ok(())
        } else {
            Err(bad("unexpected-system-record"))
        }
    }
    fn prop(&mut self, name: &str) -> Result<'static, &'s str> {
        let a = self.open("P")?;
        if a.len() != 1 || a.get("Name") != Some(&name) {
            return Err(bad("unexpected-system-property"));
        }
        let v = match self.take() {
            Some(Event::Text(v)) => *v,
            _ => return Err(bad("unexpected-system-property")),
        };
        self.close("P")?;
        Ok(v)
    }
}
fn positive(raw: &str) -> Result<'static, u32> {
    scalar(raw)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
        .ok_or(bad("invalid-source-id"))
}
pub(in crate::pipeline) fn parse_graph_v2(raw: &[u8]) -> Result<'static, GraphProof> {
    let events = scan(raw, LOW, None).ok_or(bad("closed-system-xml"))?;
    let mut c = Cursor {
        events: &events,
        at: 0,
    };
    if !c.open("System")?.is_empty() {
        return Err(bad("unexpected-system-record"));
    }
    rect(c.prop("Location")?).ok_or(bad("invalid-system-location"))?;
    if c.prop("ReportName")? != "simulink-default.rpt" {
        return Err(bad("unsupported-system-report"));
    }
    let high = positive(c.prop("SIDHighWatermark")?)?;
    let mut nodes = Vec::new();
    let mut names = BTreeSet::new();
    let mut sids = BTreeSet::new();
    let mut zorders = BTreeSet::new();
    while c.opening("Block") {
        if nodes.len() == MAX_NODES {
            return Err(bad("graph-node-budget"));
        }
        let a = c.open("Block")?;
        if a.len() != 3 {
            return Err(bad("unexpected-block-attributes"));
        }
        let name = *a.get("Name").ok_or(bad("unexpected-block-attributes"))?;
        let class = *a
            .get("BlockType")
            .ok_or(bad("unexpected-block-attributes"))?;
        let sid = positive(a.get("SID").ok_or(bad("unexpected-block-attributes"))?)?;
        if !display_id(name, false) || !names.insert(name) || !sids.insert(sid) {
            return Err(bad("duplicate-or-invalid-block-id"));
        }
        if class == "Sum" {
            match c.take() {
                Some(Event::Empty("PortCounts", a))
                    if a.len() == 2 && a.get("in") == Some(&"2") && a.get("out") == Some(&"1") => {}
                _ => return Err(bad("unsupported-sum-ports")),
            }
        }
        let rectangle = rect(c.prop("Position")?).ok_or(bad("invalid-block-position"))?;
        if !zorders.insert(positive(c.prop("ZOrder")?)?) {
            return Err(bad("duplicate-block-zorder"));
        }
        let kind = match class {
            "Constant" => {
                let v = Dyadic::literal(c.prop("Value")?)?;
                if c.prop("SampleTime")? != "1" {
                    return Err(bad("unsupported-sample-time"));
                }
                NodeKind::Constant(v)
            }
            "Gain" => NodeKind::Gain(Dyadic::literal(c.prop("Gain")?)?),
            // Saved built-in omitted Inputs, verified ++ by the authentic
            // producer script and compiled two-input scalar trace; any extra
            // explicit override is outside the closed witnessed template.
            "Sum" => NodeKind::Sum,
            "Outport" if name == "Out1" => NodeKind::Outport,
            _ => return Err(bad("unsupported-block")),
        };
        c.close("Block")?;
        nodes.push(Node {
            sid,
            name: name.into(),
            kind,
            rectangle,
        });
    }
    if sids.last().copied() != Some(high) {
        return Err(bad("invalid-sid-high-watermark"));
    }
    let mut wires = Vec::new();
    let mut lz = BTreeSet::new();
    while c.opening("Line") {
        if wires.len() == MAX_EDGES {
            return Err(bad("graph-line-budget"));
        }
        if !c.open("Line")?.is_empty() {
            return Err(bad("unexpected-line-attributes"));
        }
        let z = positive(c.prop("ZOrder")?)?;
        if !lz.insert(z) {
            return Err(bad("duplicate-line-zorder"));
        }
        let src = wire_port(c.prop("Src")?, true).ok_or(bad("invalid-line-source"))?;
        let dst = wire_port(c.prop("Dst")?, false).ok_or(bad("invalid-line-destination"))?;
        c.close("Line")?;
        wires.push(DirectWire { src, dst });
    }
    c.close("System")?;
    if c.at != events.len() {
        return Err(bad("unexpected-system-tail"));
    }
    nodes.sort_by_key(|n| n.sid);
    prove_graph(nodes, wires)
}
fn prove_graph(nodes: Vec<Node>, wires: Vec<DirectWire>) -> Result<'static, GraphProof> {
    if !(2..=MAX_NODES).contains(&nodes.len()) || wires.len() + 1 != nodes.len() {
        return Err(bad("unsupported-graph-size"));
    }
    let out = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.kind == NodeKind::Outport)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    let &[sink] = out.as_slice() else {
        return Err(bad("expected-unique-out1"));
    };
    let index: BTreeMap<_, _> = nodes.iter().enumerate().map(|(i, n)| (n.sid, i)).collect();
    let mut inputs = vec![[None; 2]; nodes.len()];
    let mut used_output = vec![false; nodes.len()];
    for w in &wires {
        let src = *index.get(&w.src.sid).ok_or(bad("dangling-line"))?;
        let dst = *index.get(&w.dst.sid).ok_or(bad("dangling-line"))?;
        if src == dst
            || w.src.port != 1
            || nodes[src].kind.outputs() != 1
            || !(1..=nodes[dst].kind.inputs() as u32).contains(&w.dst.port)
        {
            return Err(bad("unsupported-line-port"));
        }
        let slot = &mut inputs[dst][w.dst.port as usize - 1];
        if std::mem::replace(&mut used_output[src], true) || slot.replace(src).is_some() {
            return Err(bad("duplicate-port-or-fanout"));
        }
    }
    for (i, n) in nodes.iter().enumerate() {
        if used_output[i] != (n.kind.outputs() == 1)
            || inputs[i][..n.kind.inputs()].iter().any(Option::is_none)
        {
            return Err(bad("unconnected-graph-port"));
        }
    }
    // Acyclic typed tree, exactly one sink, every other node has exactly
    // one outgoing edge. Topological evaluation proves all original values.
    let mut values = vec![None; nodes.len()];
    for _ in 0..nodes.len() {
        let mut progress = false;
        for (i, n) in nodes.iter().enumerate() {
            if values[i].is_some() {
                continue;
            }
            let arg = |j: usize| inputs[i][j].and_then(|k| values[k]);
            let v = match n.kind {
                NodeKind::Constant(v) => Some(v),
                NodeKind::Gain(g) => arg(0).map(|x: Dyadic| x.product(g)).transpose()?,
                NodeKind::Sum => match (arg(0), arg(1)) {
                    (Some(a), Some(b)) => Some(a.add(b)?),
                    _ => None,
                },
                NodeKind::Outport => arg(0),
            };
            if let Some(v) = v {
                values[i] = Some(v);
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    if values.iter().any(Option::is_none) {
        return Err(bad("graph-cycle-or-unproven-value"));
    }
    let exact_output = values[sink].ok_or(bad("unproven-output"))?;
    Ok(GraphProof {
        nodes,
        wires,
        exact_output,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    // Independent pre-frozen Python Fraction and binary64 words. They
    // cover both representable large integers and false-success ranges.
    #[test]
    fn exact_literal_and_intermediate_oracle() {
        let literals: &[(&str, Option<u64>)] = &[
            ("0", Some(0x0000000000000000)),
            ("-999999", Some(0xc12e847e00000000)),
            ("1000000", Some(0x412e848000000000)),
            ("1.25", Some(0x3ff4000000000000)),
            ("-0.5", Some(0xbfe0000000000000)),
            ("2.5", Some(0x4004000000000000)),
            ("-1.5", Some(0xbff8000000000000)),
            ("0.75", Some(0x3fe8000000000000)),
            ("0.015625", Some(0x3f90000000000000)),
            ("99.125", Some(0x4058c80000000000)),
            ("1.250000", Some(0x3ff4000000000000)),
            ("0.125", Some(0x3fc0000000000000)),
            ("-0", None),
            ("-0.000000", None),
            ("01", None),
            ("+1", None),
            ("1e3", None),
            ("1.", None),
            (" .5", None),
            (".5", None),
            ("NaN", None),
            ("Inf", None),
            ("0.1", None),
            ("0.3", None),
            ("1/2", None),
            ("2+3", None),
            ("1000000.000001", None),
            ("1.0000001", None),
            ("1.234567", None),
        ];
        for &(raw, want) in literals {
            let actual = Dyadic::literal(raw).ok().map(|x| x.value().to_bits());
            assert_eq!(actual, want, "literal {raw}");
        }
        let products: &[(&[&str], Option<u64>)] = &[
            (&["1000000", "1000000", "1000000"], Some(0x43abc16d674ec800)),
            (&["1000000", "1000000", "1000000", "1000000"], None),
            (&["999999", "999999", "999999"], None),
            (&["999999", "999999"], Some(0x426d1a90d1702000)),
            (
                &["0.015625", "0.015625", "0.015625", "0.015625"],
                Some(0x3e70000000000000),
            ),
            (&["-1000000", "0.015625", "-0.5"], Some(0x40be848000000000)),
            (
                &["1000000", "-1000000", "1.25", "2.5"],
                Some(0xc286bcc41e900000),
            ),
        ];
        for &(tokens, want) in products {
            let mut d = Dyadic::literal(tokens[0]);
            for t in &tokens[1..] {
                d = d.and_then(|v| v.product(Dyadic::literal(t)?));
            }
            assert_eq!(d.ok().map(|v| v.value().to_bits()), want, "{tokens:?}");
        }
        assert_eq!(
            Dyadic::literal("0")
                .unwrap()
                .product(Dyadic::literal("-2").unwrap())
                .unwrap_err()
                .reason,
            "negative-zero-unproven"
        );
        assert_eq!(
            Dyadic::literal("-2")
                .unwrap()
                .product(Dyadic::literal("0").unwrap())
                .unwrap_err()
                .reason,
            "negative-zero-unproven"
        );
        assert_eq!(
            Dyadic::literal("0")
                .unwrap()
                .product(Dyadic::literal("2").unwrap())
                .unwrap()
                .value()
                .to_bits(),
            0
        );
        assert_eq!(
            Dyadic::literal("1.25")
                .unwrap()
                .add(Dyadic::literal("-1.25").unwrap())
                .unwrap()
                .value()
                .to_bits(),
            0
        );
        assert!(
            Dyadic::exact(1i128 << 126, 0)
                .unwrap()
                .product(Dyadic::literal("4").unwrap())
                .is_err()
        );
        let sums: &[(i128, u8, i128, u8, Option<u64>)] = &[
            (1000000000000, 0, 1, 6, Some(0x426d1a94a2000080)),
            (1000000000000000000, 0, 1, 6, None),
            (999998000001, 0, 1, 6, Some(0x426d1a90d1702080)),
            (
                1000000000000000000,
                0,
                -1000000000000000000,
                0,
                Some(0x0000000000000000),
            ),
        ];
        for &(a, ap, b, bp, want) in sums {
            let r = Dyadic::exact(a, ap)
                .unwrap()
                .add(Dyadic::exact(b, bp).unwrap());
            assert_eq!(r.ok().map(|v| v.value().to_bits()), want);
        }
    }
    fn node(cls: &str, name: &str, sid: u32, fields: &str) -> String {
        let portcounts = if cls == "Sum" {
            r#"<PortCounts in="2" out="1"/>"#
        } else {
            ""
        };
        format!(
            r#"<Block BlockType="{cls}" Name="{name}" SID="{sid}">{portcounts}<P Name="Position">[1, 2, 3, 4]</P><P Name="ZOrder">{sid}</P>{fields}</Block>"#
        )
    }
    fn constant(name: &str, sid: u32, v: &str) -> String {
        node(
            "Constant",
            name,
            sid,
            &format!(r#"<P Name="Value">{v}</P><P Name="SampleTime">1</P>"#),
        )
    }
    fn gain(name: &str, sid: u32, v: &str) -> String {
        node("Gain", name, sid, &format!(r#"<P Name="Gain">{v}</P>"#))
    }
    fn wire(sid: u32, dst: u32, port: u32, z: u32) -> String {
        format!(
            r#"<Line><P Name="ZOrder">{z}</P><P Name="Src">{sid}#out:1</P><P Name="Dst">{dst}#in:{port}</P></Line>"#
        )
    }
    fn system(high: u32, blocks: &[String], wires: &[String]) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?><System><P Name="Location">[0, 0, 100, 100]</P><P Name="ReportName">simulink-default.rpt</P><P Name="SIDHighWatermark">{high}</P>{}{}</System>"#,
            blocks.concat(),
            wires.concat()
        )
    }
    fn check_native(raw: &str, want: u64) {
        let graph = parse_graph_v2(raw.as_bytes()).unwrap();
        assert_eq!(graph.exact_output.value().to_bits(), want);
        let archive = crate::pipeline::native::encode_graph(&graph, &"0".repeat(64)).unwrap();
        let p = ruat::engineering_project::EngineeringProject::open(&archive).unwrap();
        assert_eq!(
            p.canvas_check(),
            ruat::engineering_project::CanvasCheck::Matched
        );
        let result = p.run().unwrap();
        assert_eq!(result.exit(), 3);
        assert_eq!(result.waves.time(), &[0., 1., 2., 3.]);
        let [out] = result.waves.channels() else {
            panic!("unexpected logs")
        };
        assert_eq!(out.name, "Out1");
        assert!(out.values.iter().all(|v| v.to_bits() == want));
    }
    #[test]
    fn compositional_semantic_and_native_leaveouts() {
        // Synthetic source-only graphs. Different names, non-contiguous source
        // SID, reordered source node declarations, exact values never observed
        // in the original carrier. Native source is executed, not replaced.
        let g = system(
            37,
            &[
                gain("OtherGain", 20, "8"),
                constant("Fresh", 11, "3.125"),
                node("Outport", "Out1", 37, ""),
            ],
            &[wire(20, 37, 1, 4), wire(11, 20, 1, 2)],
        );
        check_native(&g, 25f64.to_bits());
        let only = system(
            8,
            &[constant("A", 3, "0"), node("Outport", "Out1", 8, "")],
            &[wire(3, 8, 1, 1)],
        );
        check_native(&only, 0);
        let cancel = system(
            11,
            &[
                constant("One", 1, "1.25"),
                constant("Neg", 2, "-1.25"),
                node("Sum", "Join", 7, ""),
                node("Outport", "Out1", 11, ""),
            ],
            &[wire(1, 7, 2, 1), wire(2, 7, 1, 2), wire(7, 11, 1, 3)],
        );
        check_native(&cancel, 0);
        let large = system(
            4,
            &[
                constant("A", 1, "1000000"),
                gain("B", 2, "1000000"),
                gain("C", 3, "1000000"),
                node("Outport", "Out1", 4, ""),
            ],
            &[wire(1, 2, 1, 1), wire(2, 3, 1, 2), wire(3, 4, 1, 3)],
        );
        check_native(&large, 0x43abc16d674ec800);
        let inexact = large.replace("1000000", "999999");
        assert_eq!(
            parse_graph_v2(inexact.as_bytes()).unwrap_err().reason,
            "inexact-binary64-intermediate"
        );
        let zero = system(
            3,
            &[
                constant("A", 1, "0"),
                gain("B", 2, "-2"),
                node("Outport", "Out1", 3, ""),
            ],
            &[wire(1, 2, 1, 1), wire(2, 3, 1, 2)],
        );
        assert_eq!(
            parse_graph_v2(zero.as_bytes()).unwrap_err().reason,
            "negative-zero-unproven"
        );
        let positive = zero.replace(">-2</P>", ">2</P>");
        check_native(&positive, 0);
    }
    #[test]
    fn closed_topology_and_types_no_false_acceptance() {
        let good = system(
            5,
            &[
                constant("A", 1, "2.5"),
                constant("B", 2, "0.75"),
                gain("G", 3, "-1.5"),
                node("Sum", "Join", 4, ""),
                node("Outport", "Out1", 5, ""),
            ],
            &[
                wire(1, 3, 1, 1),
                wire(3, 4, 1, 2),
                wire(2, 4, 2, 3),
                wire(4, 5, 1, 4),
            ],
        );
        check_native(&good, (-3f64).to_bits());
        for (a, b) in [
            ("BlockType=\"Gain\"", "BlockType=\"Integrator\""),
            ("SID=\"3\"", "SID=\"2\""),
            ("Name=\"G\"", "Name=\"A\""),
            ("Name=\"Out1\"", "Name=\"Out2\""),
            ("SIDHighWatermark\">5", "SIDHighWatermark\">6"),
            ("PortCounts in=\"2\"", "PortCounts in=\"3\""),
            ("2#out:1", "2#out:2"),
            ("2#out:1", "8#out:1"),
            ("4#in:2", "4#in:1"),
            ("4#in:2", "4#in:3"),
            ("3#out:1", "1#out:1"),
            ("5#in:1", "3#in:1"),
            ("SampleTime\">1", "SampleTime\">2"),
            (">2.5</P>", ">2+3</P>"),
            (">-1.5</P>", ">0.1</P>"),
            (
                ">-1.5</P>",
                ">-1.5</P><P Name=\"OutDataTypeStr\">single</P>",
            ),
            ("</System>", "<P Name=\"InitFcn\">inert</P></System>"),
            (
                "<PortCounts in=\"2\" out=\"1\"/>",
                "<PortCounts in=\"2\" out=\"1\"/><P Name=\"Inputs\">+-</P>",
            ),
        ] {
            let bad = good.replacen(a, b, 1);
            assert_ne!(bad, good, "fixture mutation {a}");
            assert!(
                parse_graph_v2(bad.as_bytes()).is_err(),
                "accepted {a} -> {b}"
            );
        }
        let isolated = system(
            4,
            &[
                constant("A", 1, "1"),
                gain("G", 2, "2"),
                constant("Unused", 3, "4"),
                node("Outport", "Out1", 4, ""),
            ],
            &[wire(1, 2, 1, 1), wire(2, 4, 1, 2)],
        );
        assert!(parse_graph_v2(isolated.as_bytes()).is_err());
        let cycle = system(
            4,
            &[
                gain("G", 1, "2"),
                gain("H", 2, "3"),
                constant("Other", 3, "1"),
                node("Outport", "Out1", 4, ""),
            ],
            &[wire(1, 2, 1, 1), wire(2, 1, 1, 2), wire(3, 4, 1, 3)],
        );
        assert_eq!(
            parse_graph_v2(cycle.as_bytes()).unwrap_err().reason,
            "graph-cycle-or-unproven-value"
        );
    }
}
