//! Private release-only A04-01b preregistered synthetic benchmark.
//! All paths use one actual public ordinary factor/solve API.
use ruat::content_digest::sha256;
use ruat::runtime_experimental::host::{Handle, factor_v1::*};
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    hint::black_box,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Instant,
};
type E = Box<dyn Error>;
type R<T> = Result<T, E>;
const SEED: u64 = 0x4E565F4130343031;
const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;
fn hx(data: &[u8]) -> String {
    data.iter().map(|x| format!("{x:02x}")).collect()
}
fn unhex32(s: &str) -> [u8; 32] {
    assert_eq!(s.len(), 64);
    let mut out = [0; 32];
    for (i, v) in out.iter_mut().enumerate() {
        *v = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}
fn next64(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}
fn mix(hash: &mut u64, word: u64) {
    for x in word.to_le_bytes() {
        *hash ^= u64::from(x);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}
fn ceil(a: u128, b: u128) -> u128 {
    a.div_ceil(b)
}
fn ns(t: Option<Instant>) -> u128 {
    t.map_or(0, |x| x.elapsed().as_nanos())
}
fn increment(dst: &mut u128, x: u128) {
    *dst = dst.checked_add(x).expect("bounded run timer sum");
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    R,
    F,
    M,
    W,
    WM,
}
impl Arm {
    fn name(self) -> &'static str {
        match self {
            Self::R => "R",
            Self::F => "F",
            Self::M => "M",
            Self::W => "W",
            Self::WM => "WM",
        }
    }
    fn parse(s: &str) -> R<Self> {
        match s {
            "R" => Ok(Self::R),
            "F" => Ok(Self::F),
            "M" => Ok(Self::M),
            "W" => Ok(Self::W),
            "WM" => Ok(Self::WM),
            _ => Err("invalid arm".into()),
        }
    }
    fn warm(self) -> bool {
        matches!(self, Self::W | Self::WM)
    }
    fn multi(self) -> bool {
        matches!(self, Self::M | Self::WM)
    }
}
#[derive(Clone, Copy)]
struct Comparison {
    tag: u64,
    name: &'static str,
    a: Arm,
    b: Arm,
}
impl Comparison {
    fn parse(s: &str) -> R<Self> {
        match s {
            "refactor-reuse" => Ok(Self {
                tag: 1,
                name: "refactor-reuse",
                a: Arm::R,
                b: Arm::F,
            }),
            "reuse-matrix" => Ok(Self {
                tag: 2,
                name: "reuse-matrix",
                a: Arm::F,
                b: Arm::M,
            }),
            "warm-matrix" => Ok(Self {
                tag: 3,
                name: "warm-matrix",
                a: Arm::W,
                b: Arm::WM,
            }),
            _ => Err("invalid comparison".into()),
        }
    }
}
type Contract = BTreeMap<String, String>;
fn field(c: &Contract, category: &str, name: &str) -> u64 {
    c[&format!("{category}.{name}")]
        .parse()
        .expect("frozen integer field")
}
fn assert_field(c: &Contract, category: &str, name: &str, actual: u64) {
    assert_eq!(actual, field(c, category, name), "{category}.{name}");
}
macro_rules! equal_fields{($c:expr,$category:expr,$v:expr;$($field:ident),+$(,)?)=>{$(assert_field($c,$category,stringify!($field),$v.$field);)+};}
macro_rules! count_fields{($c:expr,$category:expr,$v:expr,$sum:expr;$($field:ident),+$(,)?)=>{$(
    assert_field($c,$category,stringify!($field),$v.$field);
    $sum.$field=$sum.$field.checked_add($v.$field).expect("bounded actual counter accumulation");
)+};}
fn limits(c: &Contract, k: &str) -> LuLimitsV1 {
    LuLimitsV1 {
        resident_bytes: field(c, k, "resident_bytes"),
        work: field(c, k, "work"),
        payload_bytes: field(c, k, "payload_bytes"),
        response_bytes: field(c, k, "response_bytes"),
    }
}
fn check_fquote(c: &Contract, q: &LuFactorQuoteV1) {
    equal_fields!(c,"factor_quote",q;n,source_retained_full_bytes,packed_bytes,pivot_bytes,resident_bytes,work,payload_bytes,response_bytes,physical_scan,scale,normalize_pack,pivot_select_record,active_swap_max,multiplier,coefficient_update,growth_guard,signed_affine_address,metadata,source_hash,factor_hash,source_hash_bytes,factor_hash_bytes,source_hash_blocks,factor_hash_blocks,poll);
}
fn check_squote(c: &Contract, k: &str, q: &LuSolveQuoteV1) {
    equal_fields!(c,k,q;n,p,source_retained_full_bytes,packed_bytes,pivot_bytes,rhs_full_bytes,rhs_additional_resident_bytes,output_bytes,resident_bytes,work,payload_bytes,response_bytes,physical_scan,normalize,swap_max,forward,back_terms,back_cell,output_adopt_finite_scan,affine_address,metadata,poll);
    assert_field(
        c,
        k,
        "rhs_owner_shared_with_retained_a",
        u64::from(q.rhs_owner_shared_with_retained_a),
    );
}
fn read_checked(dir: &Path, c: &Contract, name: &str) -> R<Vec<u8>> {
    let bytes = fs::read(dir.join(name))?;
    assert_eq!(
        hx(&sha256(&bytes)),
        c[&format!("sha.{name}")],
        "frozen public {name}"
    );
    Ok(bytes)
}
fn words(bytes: &[u8]) -> R<Vec<f64>> {
    let (xs, tail) = bytes.as_chunks::<8>();
    if !tail.is_empty() {
        return Err("non-binary64-aligned input".into());
    }
    Ok(xs.iter().map(|w| f64::from_le_bytes(*w)).collect())
}
struct Fixture {
    n: usize,
    p: usize,
    label: String,
    c: Contract,
    a: Handle,
    single: Vec<Handle>,
    multi: Handle,
    expected: Vec<u64>,
    source_digest: [u8; 32],
    factor_digest: [u8; 32],
    scale: [u8; 8],
    eps: [u8; 8],
    lf: LuLimitsV1,
    l1: LuLimitsV1,
    lm: LuLimitsV1,
    cancel: AtomicBool,
}
impl Fixture {
    fn load(dir: &Path) -> R<Self> {
        let text = fs::read_to_string(dir.join("contract.tsv"))?;
        let mut c = Contract::new();
        for line in text.lines() {
            let (k, v) = line.split_once('\t').ok_or("bad contract row")?;
            assert!(c.insert(k.to_owned(), v.to_owned()).is_none());
        }
        let n: usize = c["n"].parse()?;
        let p: usize = c["p"].parse()?;
        if !matches!((n, p), (32, 1) | (128, 8) | (256, 16)) {
            return Err("not preregistered workload".into());
        }
        let label = format!("n{n}-p{p}");
        let a = Handle::dense_f64_nd(
            &[n as u64, n as u64],
            words(&read_checked(dir, &c, "a.f64le")?)?,
        )?;
        let bw = words(&read_checked(dir, &c, "b.f64le")?)?;
        assert_eq!(bw.len(), n * p);
        let mut single = Vec::with_capacity(p);
        for col in bw.chunks_exact(n) {
            single.push(Handle::dense_f64_nd(&[n as u64, 1], col.to_vec())?);
        }
        let multi = Handle::dense_f64_nd(&[n as u64, p as u64], bw)?;
        for (i, b) in single.iter().enumerate() {
            assert!(!a.shares_backing(b) && !multi.shares_backing(b));
            for other in &single[..i] {
                assert!(!other.shares_backing(b));
            }
            assert!(
                b.array_f64_span()?
                    .iter()
                    .zip(&multi.array_f64_span()?[i * n..(i + 1) * n])
                    .all(|(x, y)| x.to_bits() == y.to_bits())
            );
        }
        assert!(!a.shares_backing(&multi));
        for name in ["x-known.f64le", "lu-packed.f64le", "pivot.u64le"] {
            drop(read_checked(dir, &c, name)?);
        }
        let expected: Vec<u64> = words(&read_checked(dir, &c, "x-ordinary.f64le")?)?
            .into_iter()
            .map(f64::to_bits)
            .collect();
        assert_eq!(expected.len(), n * p);
        let scale = decode_le8(&c["scale_bits"]);
        let eps = decode_le8(&c["eps_bits"]);
        Ok(Self {
            n,
            p,
            label,
            a,
            single,
            multi,
            expected,
            source_digest: unhex32(&c["source_digest"]),
            factor_digest: unhex32(&c["factor_digest"]),
            scale,
            eps,
            lf: limits(&c, "factor_quote"),
            l1: limits(&c, "single_quote"),
            lm: limits(&c, "multi_quote"),
            c,
            cancel: AtomicBool::new(false),
        })
    }
    fn identity(&self, f: &DenseLuFactorV1) {
        assert_eq!(f.algorithm(), self.c["algorithm"]);
        assert_eq!(f.profile(), self.c["profile"]);
        assert_eq!(f.n(), self.n as u64);
        assert_eq!(f.source_digest(), self.source_digest);
        assert_eq!(f.factor_digest(), self.factor_digest);
        assert_eq!(f.scale().to_le_bytes(), self.scale);
        assert_eq!(f.eps().to_le_bytes(), self.eps);
        assert!(f.source_same_handle(&self.a) && f.source_shares_backing(&self.a));
        assert_eq!(f.source_descriptor(), self.a.array_descriptor().unwrap());
    }
    fn check_factor_quote(&self) -> R<()> {
        check_fquote(&self.c, &factor_quote(&self.a)?);
        Ok(())
    }
    fn warm_setup(&self, comparison: &str) -> R<DenseLuFactorV1> {
        // One actual factor remains resident only in warm workloads; log its
        // complete one-time cost separately, never include in warm group time.
        let mut stats = Stats::new();
        let f = new_factor(self, &mut stats, true)?;
        for b in &self.single {
            let q = f.solve_quote(b)?;
            check_squote(&self.c, "single_quote", &q);
        }
        check_squote(&self.c, "multi_quote", &f.solve_quote(&self.multi)?);
        log(
            self,
            comparison,
            "warm_setup",
            0,
            "single",
            Arm::W,
            1,
            &stats,
        );
        Ok(f)
    }
}
fn decode_le8(s: &str) -> [u8; 8] {
    assert_eq!(s.len(), 16);
    let mut a = [0; 8];
    for (i, v) in a.iter_mut().enumerate() {
        *v = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    a
}

struct Stats {
    factor_ns: u128,
    solve_ns: u128,
    drop_ns: u128,
    wall_ns: u128,
    factors: u64,
    solves: u64,
    factor_work: u64,
    solve_work: u64,
    factor_peak: u64,
    solve_peak: u64,
    checksum: u64,
    lanes: u64,
    fc: LuFactorCountsV1,
    sc: LuSolveCountsV1,
}
impl Stats {
    fn new() -> Self {
        Self {
            factor_ns: 0,
            solve_ns: 0,
            drop_ns: 0,
            wall_ns: 0,
            factors: 0,
            solves: 0,
            factor_work: 0,
            solve_work: 0,
            factor_peak: 0,
            solve_peak: 0,
            checksum: FNV_OFFSET,
            lanes: 0,
            fc: LuFactorCountsV1::default(),
            sc: LuSolveCountsV1::default(),
        }
    }
    fn factor(&mut self, d: &Fixture, r: &LuFactorReceiptV1) {
        let c = &d.c;
        count_fields!(c,"factor_counts",r.counts,self.fc;full_source_scan_words,source_visible_scale_words,normalization_attempts,normalized_coefficients,pivot_search_comparisons,pivots_completed,pivot_active_growth_checks,pivot_suffix_swaps,multiplier_divisions,coefficient_products,coefficient_subtractions,coefficient_growth_checks,affine_reads,polls,source_hash_bytes,factor_hash_bytes,packed_capacity_bytes,pivot_capacity_bytes);
        equal_fields!(c,"factor_quote",r;source_retained_full_bytes,packed_bytes,pivot_bytes);
        assert_field(c, "factor_quote", "work", r.reserved_work);
        assert_field(
            c,
            "factor_quote",
            "resident_bytes",
            r.factor_numeric_resident_bytes,
        );
        self.factors += 1;
        self.factor_work += r.reserved_work;
        self.factor_peak = self.factor_peak.max(r.factor_numeric_resident_bytes);
    }
    fn solve(&mut self, d: &Fixture, multi: bool, r: &LuSolveReceiptV1) {
        let c = &d.c;
        let k = if multi {
            "multi_counts"
        } else {
            "single_counts"
        };
        count_fields!(c,k,r.counts,self.sc;full_rhs_scan_words,rhs_normalization_attempts,normalized_rhs_words,forward_pivots_completed,forward_row_swaps,forward_products,forward_subtractions,back_products,back_adds,back_numerator_subtractions,back_divisions,back_rows_completed,affine_reads,polls,output_capacity_bytes,output_adopt_finite_scan,output_adoptions);
        let q = if multi { "multi_quote" } else { "single_quote" };
        equal_fields!(c,q,r;rhs_full_bytes,rhs_additional_resident_bytes,output_bytes);
        assert_field(
            c,
            q,
            "rhs_owner_shared_with_retained_a",
            u64::from(r.rhs_owner_shared_with_retained_a),
        );
        assert_field(c, q, "work", r.reserved_work);
        assert_field(c, q, "resident_bytes", r.solve_numeric_resident_bytes);
        self.solves += 1;
        self.solve_work += r.reserved_work;
        self.solve_peak = self.solve_peak.max(r.solve_numeric_resident_bytes);
    }
    fn total(&self) -> u128 {
        self.factor_ns + self.solve_ns + self.drop_ns
    }
}
fn new_factor(d: &Fixture, stats: &mut Stats, timed: bool) -> R<DenseLuFactorV1> {
    let t = timed.then(Instant::now);
    let (f, r) = factor(black_box(&d.a), d.lf, &d.cancel)?;
    black_box(&f);
    black_box(&r);
    increment(&mut stats.factor_ns, ns(t));
    d.identity(&f);
    stats.factor(d, &r);
    Ok(f)
}
fn destroy<T>(value: T, stats: &mut Stats, timed: bool) {
    let t = timed.then(Instant::now);
    drop(black_box(value));
    increment(&mut stats.drop_ns, ns(t));
}
fn solve_one(
    d: &Fixture,
    f: &DenseLuFactorV1,
    b: &Handle,
    start: usize,
    cols: usize,
    multi: bool,
    stats: &mut Stats,
    timed: bool,
    capture: &mut Option<Vec<u8>>,
) -> R<()> {
    let l = if multi { d.lm } else { d.l1 };
    let t = timed.then(Instant::now);
    let (x, r) = black_box(f).solve(black_box(b), l, &d.cancel)?;
    black_box(&x);
    black_box(&r);
    increment(&mut stats.solve_ns, ns(t));
    stats.solve(d, multi, &r);
    let desc = x.array_descriptor()?;
    assert_eq!(desc.rank, 2);
    assert_eq!(&desc.axes[..2], &[d.n as u64, cols as u64]);
    assert!(!desc.read_only_view);
    assert_eq!(desc.backing_bytes, (d.n * cols * 8) as u64);
    assert!(!x.shares_backing(&d.a) && !x.shares_backing(b));
    let actual = x.array_f64_span()?;
    assert_eq!(actual.len(), d.n * cols);
    for (v, &expected) in actual
        .iter()
        .zip(&d.expected[start * d.n..(start + cols) * d.n])
    {
        let word = v.to_bits();
        assert_eq!(word, expected, "actual output raw lane");
        mix(&mut stats.checksum, word);
        stats.lanes += 1;
        if let Some(buf) = capture.as_mut() {
            buf.extend_from_slice(&word.to_le_bytes());
        }
    }
    destroy(x, stats, timed);
    Ok(())
}
fn reuse(
    d: &Fixture,
    arm: Arm,
    f: &DenseLuFactorV1,
    stats: &mut Stats,
    timed: bool,
    capture: &mut Option<Vec<u8>>,
) -> R<()> {
    if arm.multi() {
        solve_one(d, f, &d.multi, 0, d.p, true, stats, timed, capture)
    } else {
        for (j, b) in d.single.iter().enumerate() {
            solve_one(d, f, b, j, 1, false, stats, timed, capture)?;
        }
        Ok(())
    }
}
fn group(
    d: &Fixture,
    arm: Arm,
    warm: Option<&DenseLuFactorV1>,
    stats: &mut Stats,
    timed: bool,
    capture: &mut Option<Vec<u8>>,
) -> R<()> {
    match arm {
        Arm::R => {
            for (j, b) in d.single.iter().enumerate() {
                let f = new_factor(d, stats, timed)?;
                solve_one(d, &f, b, j, 1, false, stats, timed, capture)?;
                destroy(f, stats, timed);
            }
        }
        Arm::F | Arm::M => {
            let f = new_factor(d, stats, timed)?;
            reuse(d, arm, &f, stats, timed, capture)?;
            destroy(f, stats, timed);
        }
        Arm::W | Arm::WM => reuse(
            d,
            arm,
            warm.ok_or("warm factor absent")?,
            stats,
            timed,
            capture,
        )?,
    }
    Ok(())
}
fn batch(
    d: &Fixture,
    arm: Arm,
    warm: Option<&DenseLuFactorV1>,
    n: usize,
    timed: bool,
    capture: &mut Option<Vec<u8>>,
) -> R<Stats> {
    let mut s = Stats::new();
    let t = timed.then(Instant::now);
    for _ in 0..n {
        group(d, arm, warm, &mut s, timed, capture)?;
    }
    s.wall_ns = ns(t);
    let k = n as u64;
    assert_eq!(
        s.factors,
        k * match arm {
            Arm::R => d.p as u64,
            Arm::F | Arm::M => 1,
            Arm::W | Arm::WM => 0,
        }
    );
    assert_eq!(s.solves, k * if arm.multi() { 1 } else { d.p as u64 });
    assert_eq!(s.lanes, k * d.n as u64 * d.p as u64);
    assert_eq!(
        s.factor_peak,
        if arm.warm() {
            0
        } else {
            field(&d.c, "factor_quote", "resident_bytes")
        }
    );
    assert_eq!(
        s.solve_peak,
        field(
            &d.c,
            if arm.multi() {
                "multi_quote"
            } else {
                "single_quote"
            },
            "resident_bytes"
        )
    );
    Ok(s)
}
fn counts_json_f(c: &LuFactorCountsV1) -> String {
    macro_rules! fields{($($n:ident),+)=>{{let pairs=[$(concat!("\"",stringify!($n),"\":").to_owned()+&c.$n.to_string()),+];format!("{{{}}}",pairs.join(","))}};}
    fields!(
        full_source_scan_words,
        source_visible_scale_words,
        normalization_attempts,
        normalized_coefficients,
        pivot_search_comparisons,
        pivots_completed,
        pivot_active_growth_checks,
        pivot_suffix_swaps,
        multiplier_divisions,
        coefficient_products,
        coefficient_subtractions,
        coefficient_growth_checks,
        affine_reads,
        polls,
        source_hash_bytes,
        factor_hash_bytes,
        packed_capacity_bytes,
        pivot_capacity_bytes
    )
}
fn counts_json_s(c: &LuSolveCountsV1) -> String {
    macro_rules! fields{($($n:ident),+)=>{{let pairs=[$(concat!("\"",stringify!($n),"\":").to_owned()+&c.$n.to_string()),+];format!("{{{}}}",pairs.join(","))}};}
    fields!(
        full_rhs_scan_words,
        rhs_normalization_attempts,
        normalized_rhs_words,
        forward_pivots_completed,
        forward_row_swaps,
        forward_products,
        forward_subtractions,
        back_products,
        back_adds,
        back_numerator_subtractions,
        back_divisions,
        back_rows_completed,
        affine_reads,
        polls,
        output_capacity_bytes,
        output_adopt_finite_scan,
        output_adoptions
    )
}
fn log(
    d: &Fixture,
    comparison: &str,
    phase: &str,
    pair: usize,
    order: &str,
    arm: Arm,
    n: usize,
    s: &Stats,
) {
    println!(
        "{{\"schema\":1,\"workload\":\"{}\",\"comparison\":\"{}\",\"phase\":\"{}\",\"pair\":{},\"order\":\"{}\",\"arm\":\"{}\",\"N\":{},\"factor_ns\":{},\"solve_ns\":{},\"drop_ns\":{},\"total_ns\":{},\"wall_ns\":{},\"factors\":{},\"solves\":{},\"factor_work\":{},\"solve_work\":{},\"factor_peak\":{},\"solve_peak\":{},\"lanes\":{},\"raw_checksum\":\"{:016x}\",\"factor_sha256\":\"{}\",\"expected_X_sha256\":\"{}\",\"factor_counts\":{},\"solve_counts\":{}}}",
        d.label,
        comparison,
        phase,
        pair,
        order,
        arm.name(),
        n,
        s.factor_ns,
        s.solve_ns,
        s.drop_ns,
        s.total(),
        s.wall_ns,
        s.factors,
        s.solves,
        s.factor_work,
        s.solve_work,
        s.factor_peak,
        s.solve_peak,
        s.lanes,
        s.checksum,
        d.c["factor_digest"],
        d.c["sha.x-ordinary.f64le"],
        counts_json_f(&s.fc),
        counts_json_s(&s.sc)
    );
}
fn pair(
    d: &Fixture,
    c: Comparison,
    phase: &str,
    i: usize,
    ab: bool,
    n: usize,
    timed: bool,
    warm: Option<&DenseLuFactorV1>,
) -> R<(u128, u128)> {
    let order = if ab { "AB" } else { "BA" };
    let arms = if ab { [c.a, c.b] } else { [c.b, c.a] };
    let mut times = [0; 2];
    for arm in arms {
        let s = batch(d, arm, warm, n, timed, &mut None)?;
        log(d, c.name, phase, i, order, arm, n, &s);
        times[usize::from(arm == c.b)] = s.total();
    }
    Ok((times[0], times[1]))
}
fn median5(mut a: [u128; 5]) -> u128 {
    a.sort_unstable();
    a[2]
}
fn timed_comparison(d: &Fixture, c: Comparison, warm: Option<&DenseLuFactorV1>) -> R<()> {
    // Five ignored/untimed single grouped warmup pairs, alternating.
    for i in 0..5 {
        pair(d, c, "warmup", i, i % 2 == 0, 1, false, warm)?;
    }
    let mut a = [0; 5];
    let mut b = [0; 5];
    for i in 0..5 {
        let (x, y) = pair(d, c, "calibration", i, i % 2 == 0, 1, true, warm)?;
        a[i] = x;
        b[i] = y;
    }
    let (a, b) = (median5(a), median5(b));
    let slow = a.max(b);
    let fast = a.min(b);
    let min_floor = 20_000_000u128;
    let target = 200_000_000u128;
    if fast == 0 {
        println!(
            "{{\"schema\":1,\"workload\":\"{}\",\"comparison\":\"{}\",\"phase\":\"feasibility\",\"status\":\"HOLD_ZERO_TIMER\"}}",
            d.label, c.name
        );
        return Ok(());
    }
    let n = ceil(target, slow).max(ceil(min_floor, fast)).clamp(1, 512) as usize;
    let predicted = (n as u128) * slow;
    let fast_predicted = (n as u128) * fast;
    let feasible = predicted <= 3_000_000_000 && fast_predicted >= min_floor;
    println!(
        "{{\"schema\":1,\"workload\":\"{}\",\"comparison\":\"{}\",\"phase\":\"feasibility\",\"status\":\"{}\",\"N\":{},\"median_A_pilot_ns\":{},\"median_B_pilot_ns\":{},\"predicted_slow_ns\":{},\"predicted_fast_ns\":{}}}",
        d.label,
        c.name,
        if feasible {
            "GO"
        } else {
            "HOLD_PRECISION_OR_COST"
        },
        n,
        a,
        b,
        predicted,
        fast_predicted
    );
    if !feasible {
        return Ok(());
    }
    for i in 0..5 {
        pair(d, c, "fixed_warmup", i, i % 2 == 0, n, false, warm)?;
    }
    let mut order = [false; 31];
    order[..16].fill(true);
    let mut rng = SEED ^ ((d.n as u64) << 32) ^ ((d.p as u64) << 8) ^ c.tag;
    for i in (1..31).rev() {
        order.swap(i, (next64(&mut rng) % ((i + 1) as u64)) as usize);
    }
    for (i, &ab) in order.iter().enumerate() {
        pair(d, c, "measure", i, ab, n, true, warm)?;
    }
    Ok(())
}
fn correctness(d: &Fixture, out: &Path) -> R<()> {
    fs::create_dir(out)?;
    let mut warm = None;
    for arm in [Arm::R, Arm::F, Arm::M, Arm::W, Arm::WM] {
        if arm == Arm::W {
            warm = Some(d.warm_setup("correctness")?);
        }
        let mut capture = Some(Vec::with_capacity(d.n * d.p * 8));
        let s = batch(d, arm, warm.as_ref(), 1, false, &mut capture)?;
        let raw = capture.take().unwrap();
        assert_eq!(hx(&sha256(&raw)), d.c["sha.x-ordinary.f64le"]);
        fs::write(out.join(format!("{}.f64le", arm.name())), raw)?;
        log(d, "correctness", "correctness", 0, "single", arm, 1, &s);
    }
    Ok(())
}
fn factor_only(d: &Fixture) -> R<()> {
    for _ in 0..5 {
        let mut s = Stats::new();
        let f = new_factor(d, &mut s, false)?;
        destroy(f, &mut s, false);
    }
    for i in 0..31 {
        let mut s = Stats::new();
        let f = new_factor(d, &mut s, true)?;
        destroy(f, &mut s, true);
        log(d, "factor-only", "measure", i, "single", Arm::F, 1, &s);
    }
    Ok(())
}
fn arg(args: &[String], key: &str) -> R<String> {
    let i = args
        .iter()
        .position(|x| x == key)
        .ok_or_else(|| format!("missing {key}"))?;
    Ok(args
        .get(i + 1)
        .ok_or_else(|| format!("missing value {key}"))?
        .clone())
}
fn main() -> R<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mode = arg(&args, "--mode")?;
    let path = PathBuf::from(arg(&args, "--data")?);
    let d = Fixture::load(&path)?;
    d.check_factor_quote()?;
    match mode.as_str() {
        "correctness" => correctness(&d, &PathBuf::from(arg(&args, "--out-dir")?)),
        "timing" => {
            let c = Comparison::parse(&arg(&args, "--comparison")?)?;
            let warm = if c.a.warm() {
                Some(d.warm_setup(c.name)?)
            } else {
                None
            };
            timed_comparison(&d, c, warm.as_ref())
        }
        "factor-only" => factor_only(&d),
        "cpu-rss" => {
            let arm = Arm::parse(&arg(&args, "--arm")?)?;
            let n: usize = arg(&args, "--groups")?.parse()?;
            if !(1..=512).contains(&n) {
                return Err("groups outside frozen protocol".into());
            }
            let warm = if arm.warm() {
                Some(d.warm_setup("cpu-rss")?)
            } else {
                None
            };
            let s = batch(&d, arm, warm.as_ref(), n, true, &mut None)?;
            log(&d, "cpu-rss", "cpu-rss", 0, "single", arm, n, &s);
            Ok(())
        }
        _ => Err("invalid mode".into()),
    }
}
