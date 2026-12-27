//! Frozen C7c same-binary compile-amortization and separate RSS modes.
use super::support::*;
use ruat::runtime_experimental::host::mixed_v1::*;
use std::hint::black_box;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
const SEED: u64 = 0xC7C20261228;
#[derive(Clone, Copy)]
enum Arm {
    A,
    B,
}
impl Arm {
    fn tag(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Sample {
    plan: u128,
    execute: u128,
    drop_ns: u128,
}
impl Sample {
    fn total(self) -> u128 {
        self.plan + self.execute + self.drop_ns
    }
    fn add(&mut self, r: Self) {
        self.plan += r.plan;
        self.execute += r.execute;
        self.drop_ns += r.drop_ns;
    }
}
struct Workload {
    case: Case,
    input: Given,
    reuse: VerifiedMixedPlanV1,
    limits: MixedJobLimitsV1,
    flag: AtomicBool,
}
impl Workload {
    fn new(c: Case) -> Result<Self> {
        let flag = AtomicBool::new(false);
        let reuse = compile_for_timing(c.m, c.max, &flag)?;
        assert_plan(&reuse, c.m, c.max);
        let input = given(c, Seed::Raw, None)?;
        assert_given(c, &input)?;
        let q = reuse.quote(c.ingress())?;
        assert_eq!(q, expected_quote(c.m, c.max, c.ingress()));
        Ok(Self {
            case: c,
            input,
            reuse,
            limits: limits(q),
            flag,
        })
    }
    fn warm(&self, a: Arm, n: u64) -> Result<()> {
        for _ in 0..n {
            let fresh = match a {
                Arm::A => Some(compile_for_timing(self.case.m, self.case.max, &self.flag)?),
                Arm::B => None,
            };
            let p = fresh.as_ref().unwrap_or(&self.reuse);
            let r = p.execute(&self.input.vals, self.limits, &self.flag)?;
            assert_result(self.case, &self.input, p, &r)?;
            drop(black_box(r));
            drop(black_box(fresh));
        }
        Ok(())
    }
    fn timed(&self, a: Arm) -> Result<Sample> {
        let t0 = Instant::now();
        let fresh = match a {
            Arm::A => Some(compile_for_timing(self.case.m, self.case.max, &self.flag)?),
            Arm::B => None,
        };
        let p = fresh.as_ref().unwrap_or(&self.reuse);
        let tm = Instant::now();
        let r = p.execute(&self.input.vals, self.limits, &self.flag)?;
        let t1 = Instant::now();
        // Independent all-lane and actual receipt validation deliberately excluded.
        assert_result(self.case, &self.input, p, &r)?;
        let t2 = Instant::now();
        drop(black_box(r));
        drop(black_box(fresh));
        let t3 = Instant::now();
        Ok(Sample {
            plan: (tm - t0).as_nanos(),
            execute: (t1 - tm).as_nanos(),
            drop_ns: (t3 - t2).as_nanos(),
        })
    }
    fn batch(&self, a: Arm, n: u64) -> Result<Sample> {
        let mut total = Sample::default();
        for _ in 0..n {
            total.add(self.timed(a)?);
        }
        Ok(total)
    }
    fn compile_only(&self) -> Result<Sample> {
        let t0 = Instant::now();
        let p = compile_for_timing(self.case.m, self.case.max, &self.flag)?;
        let t1 = Instant::now();
        assert_plan(&p, self.case.m, self.case.max);
        let t2 = Instant::now();
        drop(black_box(p));
        let t3 = Instant::now();
        Ok(Sample {
            plan: (t1 - t0).as_nanos(),
            execute: 0,
            drop_ns: (t3 - t2).as_nanos(),
        })
    }
}
fn step(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}
fn order() -> [bool; 31] {
    let mut a = [true; 31];
    a[16..].fill(false);
    let mut state = SEED;
    for i in (1..31).rev() {
        let j = (step(&mut state) % (i as u64 + 1)) as usize;
        a.swap(i, j);
    }
    a
}
fn arms(ab: bool) -> [Arm; 2] {
    if ab {
        [Arm::A, Arm::B]
    } else {
        [Arm::B, Arm::A]
    }
}
fn label(ab: bool) -> &'static str {
    if ab { "AB" } else { "BA" }
}
fn record(e: &mut Evidence, phase: &str, i: usize, a: Arm, n: u64, s: Sample) -> Result<()> {
    let key = format!("{phase}_{i:02}_{}", a.tag());
    e.field(&key, "TIME", "phase", phase)?;
    e.field(&key, "TIME", "pair", i)?;
    e.field(&key, "TIME", "arm", a.tag())?;
    e.field(&key, "TIME", "N", n)?;
    e.field(&key, "TIME", "plan_ns", s.plan)?;
    e.field(&key, "TIME", "execute_ns", s.execute)?;
    e.field(&key, "TIME", "operation_ns", s.plan + s.execute)?;
    e.field(&key, "TIME", "drop_ns", s.drop_ns)?;
    e.field(&key, "TIME", "elapsed_ns", s.total())?;
    e.flush()
}
fn warm_record(e: &mut Evidence, phase: &str, i: usize, a: Arm, n: u64) -> Result<()> {
    let key = format!("{phase}_{i:02}_{}", a.tag());
    e.field(&key, "WARMUP", "phase", phase)?;
    e.field(&key, "WARMUP", "pair", i)?;
    e.field(&key, "WARMUP", "arm", a.tag())?;
    e.field(&key, "WARMUP", "N", n)?;
    // Contract calls warmups untimed; preserve actual execution order/count and
    // explicitly mark no measurement rather than invent elapsed durations.
    e.field(&key, "WARMUP", "elapsed_ns", "-")?;
    e.flush()
}
fn median(v: &mut [u128]) -> u128 {
    v.sort_unstable();
    v[v.len() / 2]
}
pub fn bench(workload: &str, e: &mut Evidence) -> Result<()> {
    let c = match workload {
        "m128" => CORE[1],
        "m16384" => CORE[8],
        _ => return Err("unknown frozen workload".into()),
    };
    let w = Workload::new(c)?;
    plan_record(e, "BENCH", c.m, c.max, c.ingress(), &w.reuse)?;
    e.field("BENCH", "META", "workload", workload)?;
    e.field("BENCH", "META", "seed", SEED)?;
    e.field("BENCH", "META", "pairs", 31)?;
    for i in 0..5 {
        for a in [Arm::A, Arm::B] {
            w.warm(a, 1)?;
            warm_record(e, "prewarm", i, a, 1)?;
        }
    }
    let mut pa = [0u128; 5];
    let mut pb = [0u128; 5];
    for i in 0..5 {
        let ab = i % 2 == 0;
        let key = format!("pilot_{i:02}");
        e.field(&key, "ORDER", "order", label(ab))?;
        for a in arms(ab) {
            let s = w.batch(a, 8)?;
            match a {
                Arm::A => pa[i] = s.total(),
                Arm::B => pb[i] = s.total(),
            }
            record(e, "pilot", i, a, 8, s)?;
        }
    }
    let ma = median(&mut pa);
    let mb = median(&mut pb);
    let fast = ma.min(mb);
    let n = if fast == 0 {
        512
    } else {
        (1_200_000_000u128.div_ceil(fast)).clamp(1, 512) as u64
    };
    let pilot_ok = fast > 0 && fast * 512 >= 20_000_000 * 8;
    for (key, value) in [
        ("pilot_A_median_ns", ma),
        ("pilot_B_median_ns", mb),
        ("N", u128::from(n)),
        ("pilot_precision", u128::from(pilot_ok)),
    ] {
        e.field("BENCH", "META", key, value)?;
    }
    for i in 0..5 {
        let ab = i % 2 == 0;
        let key = format!("warm_{i:02}");
        e.field(&key, "ORDER", "order", label(ab))?;
        for a in arms(ab) {
            w.warm(a, n)?;
            warm_record(e, "warm", i, a, n)?;
        }
    }
    let o = order();
    assert_eq!(
        o,
        [
            true, true, false, true, true, false, false, false, true, false, true, true, false,
            false, false, true, false, false, false, false, true, false, false, false, true, true,
            true, true, true, true, true
        ]
    );
    let mut ra = [0u128; 31];
    let mut rb = [0u128; 31];
    for (i, ab) in o.into_iter().enumerate() {
        let key = format!("measure_{i:02}");
        e.field(&key, "ORDER", "order", label(ab))?;
        for a in arms(ab) {
            let s = w.batch(a, n)?;
            match a {
                Arm::A => ra[i] = s.total(),
                Arm::B => rb[i] = s.total(),
            }
            record(e, "measure", i, a, n, s)?;
        }
        println!(
            "C7C_TIMING|{workload}|pair={i}|order={}|N={n}|A_ns={}|B_ns={}",
            label(ab),
            ra[i],
            rb[i]
        );
    }
    for i in 0..31 {
        let s = w.compile_only()?;
        record(e, "compile", i, Arm::A, 1, s)?;
    }
    let fa = median(&mut ra);
    let fb = median(&mut rb);
    e.field("BENCH", "META", "final_A_median_ns", fa)?;
    e.field("BENCH", "META", "final_B_median_ns", fb)?;
    e.field(
        "BENCH",
        "META",
        "final_precision",
        u8::from(fa.min(fb) >= 20_000_000),
    )?;
    e.status("BENCH", "raw-complete")
}
pub fn rss(mode: &str, m: u64, max: u64) -> Result<()> {
    if m != 16384 || max != 6 {
        return Err("RSS freeze requires --m 16384 --max 6".into());
    }
    let c = CORE[8];
    if mode == "compile-hold" {
        let p = compile_for_timing(m, max, &AtomicBool::new(false))?;
        assert_plan(&p, m, max);
        let q = p.quote(c.ingress())?;
        println!(
            "C7C_RSS|mode=compile-hold|m={m}|MAX={max}|actual_jobs=0|hypothetical_B={}|hypothetical_P={}",
            q.backing_bytes, q.payload_bytes
        );
        black_box(&p);
        return Ok(());
    }
    if mode != "reuse-drop" && mode != "retain-one" {
        return Err("unknown frozen RSS mode".into());
    }
    let w = Workload::new(c)?;
    let mut retained = None;
    for j in 0..8 {
        let r = w.reuse.execute(&w.input.vals, w.limits, &w.flag)?;
        assert_result(c, &w.input, &w.reuse, &r)?;
        let a = r.receipt;
        println!(
            "C7C_RSS|mode={mode}|m={m}|MAX={max}|job={j}|B={}|P={}|peak={}|final={}",
            a.quote.backing_bytes, a.quote.payload_bytes, a.progress.peak, a.progress.final_live
        );
        if mode == "retain-one" && j == 0 {
            retained = Some(black_box(r));
        } else {
            drop(black_box(r));
        }
    }
    if let Some(r) = retained {
        assert_result(c, &w.input, &w.reuse, &r)?;
        drop(black_box(r));
    }
    Ok(())
}
