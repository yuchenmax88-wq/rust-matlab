//! Bounded explicit-axis scalar projection. Structural validation only.
//! Every token borrows the original bytes. There is no conversion, sort,
//! join, interpolation, expression engine, review or graph execution API.
//!
//! A current trace cannot be supplied to a voltage consumer:
//! ```compile_fail
//! use ruat_recorded_scalar_probe::{Current, Series, Voltage};
//! fn voltage_view(_: &Series<'_, Voltage>) {}
//! let amps = Series::<Current>::parse(b"time_s,IC_A\n0,0\n").unwrap();
//! voltage_view(&amps);
//! ```
use std::{cmp::Ordering, marker::PhantomData};

pub const MAX_BYTES: usize = 1 << 20;
pub const MAX_SAMPLES: usize = 8192;

mod sealed {
    pub trait Sealed {}
}
pub trait Quantity: sealed::Sealed {
    const HEADER: &'static str;
    const KIND: &'static str;
    const UNIT: &'static str;
}
pub enum Voltage {}
pub enum Current {}
impl sealed::Sealed for Voltage {}
impl sealed::Sealed for Current {}
impl Quantity for Voltage {
    const HEADER: &'static str = "time_s,Vc_V";
    const KIND: &'static str = "voltage";
    const UNIT: &'static str = "V";
}
impl Quantity for Current {
    const HEADER: &'static str = "time_s,IC_A";
    const KIND: &'static str = "current";
    const UNIT: &'static str = "A";
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Fault { Bytes, Encoding, LineEnding, Channel, Width, Decimal, Clock, Rows }
#[derive(Copy, Clone)]
pub struct Seconds<'a>(&'a str);
impl<'a> Seconds<'a> {
    pub fn text(self) -> &'a str { self.0 }
}
pub struct Magnitude<'a, Q: Quantity>(&'a str, PhantomData<Q>);
impl<'a, Q: Quantity> Magnitude<'a, Q> {
    pub fn text(&self) -> &'a str { self.0 }
}
pub struct Sample<'a, Q: Quantity> { t: Seconds<'a>, v: Magnitude<'a,Q> }
impl<'a,Q: Quantity> Sample<'a,Q> {
    pub fn time(&self) -> Seconds<'a> { self.t }
    pub fn value(&self) -> &Magnitude<'a,Q> { &self.v }
}
pub struct Series<'a,Q: Quantity> { points: Vec<Sample<'a,Q>> }

// Grammar is intentionally narrower than numeric Rust syntax. Values accept
// a minus sign; time is nonnegative with no sign. Mantissa and fraction are
// bounded; no exponent, locale forms, NaN or scientific interpolation.
fn check_token(s: &str, signed: bool) -> Result<(), Fault> {
    let s = if signed { s.strip_prefix('-').unwrap_or(s) } else { s };
    let (int, frac) = s.split_once('.').map_or((s, None), |(i,f)| (i,Some(f)));
    if int.is_empty() || int.len() > 12 || (int.len() > 1 && int.starts_with('0'))
        || !int.bytes().all(|c| c.is_ascii_digit())
        || frac.is_some_and(|f| f.is_empty() || f.len()>80 || !f.bytes().all(|c| c.is_ascii_digit())) {
        return Err(Fault::Decimal);
    }
    Ok(())
}

// Positive decimal strings only, already validated. Compare integer lengths,
// integer lexemes, then fractional digits sans insignificant trailing zero.
// Borrowed originals are untouched, including spelling of significant zeros.
fn order(a: &str, b: &str) -> Ordering {
    let (ai,af) = a.split_once('.').unwrap_or((a,""));
    let (bi,bf) = b.split_once('.').unwrap_or((b,""));
    ai.len().cmp(&bi.len()).then_with(|| ai.cmp(bi))
        .then_with(|| af.trim_end_matches('0').cmp(bf.trim_end_matches('0')))
}
impl<'a,Q: Quantity> Series<'a,Q> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Fault> {
        if bytes.len() > MAX_BYTES { return Err(Fault::Bytes); }
        let raw = std::str::from_utf8(bytes).map_err(|_| Fault::Encoding)?;
        let raw = raw.strip_suffix('\n').ok_or(Fault::LineEnding)?;
        let mut lines = raw.split('\n');
        if lines.next()!=Some(Q::HEADER) { return Err(Fault::Channel); }
        let mut points: Vec<Sample<'a,Q>> = Vec::new();
        for line in lines {
            if points.len() == MAX_SAMPLES { return Err(Fault::Rows); }
            let (t,v)=line.split_once(',').ok_or(Fault::Width)?;
            if v.contains(',') { return Err(Fault::Width); }
            check_token(t,false)?;
            check_token(v,true)?;
            let valid=points.last().map_or_else(|| order(t,"0")==Ordering::Equal,
                                                 |p| order(p.t.0,t)==Ordering::Less);
            if !valid { return Err(Fault::Clock); }
            points.push(Sample{t:Seconds(t),v:Magnitude(v,PhantomData)});
        }
        if points.is_empty() { return Err(Fault::Rows); }
        Ok(Self{points})
    }
    pub fn samples(&self) -> &[Sample<'a,Q>] { &self.points }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_f64_aliases_are_distinct_and_preserved() {
        let raw=b"time_s,Vc_V\n0.0000,-0.00\n1.00000000000000001,0.1200\n1.00000000000000002,-0.00030\n";
        let s=Series::<Voltage>::parse(raw).unwrap();
        assert_eq!(s.samples()[2].time().text(),"1.00000000000000002");
        assert_eq!(s.samples()[0].value().text(),"-0.00");
        assert_eq!(s.samples()[1].value().text(),"0.1200");
    }
    #[test]
    fn identical_bad_axes_and_headers() {
        for s in ["0,1\n0.000,3", "0,1\n2,0\n1.99,0", "1,0", "-0,1", "0,1\n0.9,1\n0.9000,1"] {
            assert!(Series::<Current>::parse(format!("time_s,IC_A\n{s}\n").as_bytes()).is_err());
        }
        assert_eq!(Series::<Current>::parse(b"time_s,Vc_V\n0,3\n").err(),Some(Fault::Channel));
        assert_eq!(Series::<Voltage>::parse(b"time_s,Vc_V\n").err(),Some(Fault::Rows));
        assert!(Series::<Voltage>::parse(b"time_s,Vc_V\r\n0,1\r\n").is_err());
    }
    #[test]
    fn strict_grammar_and_bounds() {
        for s in ["+1","1.",".9","00"," 1","-","1e9","NaN","-Inf","1,2","2\r","\u{00b2}"] {
            assert!(Series::<Current>::parse(format!("time_s,IC_A\n0,{s}\n").as_bytes()).is_err());
        }
        for n in [80,81] {
            let s=format!("time_s,IC_A\n0,0.{}\n", "7".repeat(n));
            assert_eq!(Series::<Current>::parse(s.as_bytes()).is_ok(),n==80);
        }
        assert_eq!(Series::<Voltage>::parse(&vec![b'x';MAX_BYTES+1]).err(),Some(Fault::Bytes));
        assert_eq!(Series::<Voltage>::parse(b"time_s,Vc_V\n0,3").err(),Some(Fault::LineEnding));
        assert_eq!(Series::<Voltage>::parse(b"time_s,Vc_V\n0,\xff\n").err(),Some(Fault::Encoding));
    }
    #[test]
    fn sample_limit_inclusive() {
        use std::fmt::Write;
        let mut data=String::from("time_s,IC_A\n");
        for n in 0..MAX_SAMPLES { writeln!(data,"{n},0").unwrap(); }
        assert_eq!(Series::<Current>::parse(data.as_bytes()).unwrap().samples().len(),MAX_SAMPLES);
        writeln!(data,"{MAX_SAMPLES},0").unwrap();
        assert_eq!(Series::<Current>::parse(data.as_bytes()).err(),Some(Fault::Rows));
    }
}
