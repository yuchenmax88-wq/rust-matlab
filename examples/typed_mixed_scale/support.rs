//! Public-only scale fixtures. No internal runtime APIs.
use ruat::runtime_experimental::host::mixed_v1::*;
use ruat::runtime_experimental::host::{Handle, InputSpec, Named, ValueKind};
use std::error::Error;
use std::fmt::Display;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const SOURCE: &str = "c57f967ca1e44b3ecd06f1ab69c2b2a559f159ed785a0dc5b1db7a28a9a05893";
#[derive(Clone, Copy)]
pub struct Case {
    pub label: &'static str,
    pub m: u64,
    pub max: u64,
    pub n: u64,
    pub calls: u64,
    pub k: f64,
    pub z: f64,
    pub shared: bool,
    pub external: bool,
    pub equal: bool,
}
impl Case {
    const fn new(label: &'static str, m: u64, max: u64, n: u64, calls: u64) -> Self {
        Self {
            label,
            m,
            max,
            n,
            calls,
            k: 0.5,
            z: 0.,
            shared: false,
            external: false,
            equal: false,
        }
    }
    pub fn ingress(self) -> u64 {
        16 * self.m + 24 + 8 * self.m * u64::from(self.external) - 8 * u64::from(self.shared)
    }
    pub fn roots(self) -> u64 {
        5 - u64::from(self.shared)
    }
}
pub const CORE: [Case; 10] = [
    Case::new("Z0", 128, 0, 0, 0),
    Case::new("R6_owned", 128, 6, 6, 6),
    Case {
        z: 6.,
        shared: true,
        ..Case::new("R6_shared", 128, 6, 6, 6)
    },
    Case {
        k: -0.5,
        ..Case::new("B6", 128, 6, 6, 1)
    },
    Case {
        equal: true,
        ..Case::new("E6", 128, 6, 6, 0)
    },
    Case::new("N0", 128, 6, 0, 0),
    Case::new("S1", 4096, 1, 1, 1),
    Case::new("S6", 4096, 6, 6, 6),
    Case::new("O6", 16384, 6, 6, 6),
    Case {
        external: true,
        ..Case::new("V6", 16384, 6, 6, 6)
    },
];
pub const BOUNDARY: [Case; 2] = [
    Case::new("X1", 100000, 1, 1, 1),
    Case::new("X2_refuse", 100000, 2, 0, 0),
];
pub const PIPE: Case = Case::new("pipeline_mixed", 4096, 6, 6, 6);

pub struct Evidence {
    dir: Option<PathBuf>,
    log: Option<BufWriter<File>>,
}
impl Evidence {
    pub fn new(dir: Option<&Path>) -> Result<Self> {
        if let Some(path) = dir {
            fs::create_dir(path)?;
            let mut log = BufWriter::new(File::create_new(path.join("records.tsv"))?);
            writeln!(log, "C7C_EVIDENCE_V1")?;
            Ok(Self {
                dir: Some(path.to_owned()),
                log: Some(log),
            })
        } else {
            Ok(Self {
                dir: None,
                log: None,
            })
        }
    }
    pub fn field(&mut self, case: &str, tag: &str, key: &str, value: impl Display) -> Result<()> {
        if let Some(w) = &mut self.log {
            writeln!(w, "{case}\t{tag}\t{key}\t{value}")?;
        }
        Ok(())
    }
    pub fn flush(&mut self) -> Result<()> {
        if let Some(w) = &mut self.log {
            w.flush()?;
        }
        Ok(())
    }
    pub fn words(
        &mut self,
        case: &str,
        tag: &str,
        key: &str,
        values: impl IntoIterator<Item = u64>,
    ) -> Result<()> {
        if let Some(dir) = &self.dir {
            // Only fixed, internally assigned case/tag/binding ASCII names reach this path.
            let mut w = BufWriter::new(File::create_new(
                dir.join(format!("{case}.{tag}.{key}.u64le")),
            )?);
            for x in values {
                w.write_all(&x.to_le_bytes())?;
            }
            w.flush()?;
        }
        Ok(())
    }
    pub fn bytes(&mut self, case: &str, tag: &str, key: &str, values: &[u8]) -> Result<()> {
        if let Some(dir) = &self.dir {
            let mut w = BufWriter::new(File::create_new(
                dir.join(format!("{case}.{tag}.{key}.u64le")),
            )?);
            w.write_all(values)?;
            w.flush()?;
        }
        Ok(())
    }
    pub fn status(&mut self, case: &str, status: &str) -> Result<()> {
        self.field(case, "STATUS", "status", status)?;
        self.flush()?;
        println!("C7C|{case}|{status}");
        Ok(())
    }
}
pub fn seq(p: impl IntoIterator<Item = MixedPieceV1>) -> Result<MixedSequenceV1> {
    let mut s = MixedSequenceV1::new();
    for p in p {
        s.push(p)?;
    }
    Ok(s)
}
pub fn build(m: u64, max: u64, cancel: &AtomicBool) -> Result<VerifiedMixedPlanV1> {
    build_inner(m, max, cancel, true)
}
pub fn compile_for_timing(m: u64, max: u64, cancel: &AtomicBool) -> Result<VerifiedMixedPlanV1> {
    build_inner(m, max, cancel, false)
}
fn build_inner(
    m: u64,
    max: u64,
    cancel: &AtomicBool,
    preflight: bool,
) -> Result<VerifiedMixedPlanV1> {
    let mut t = MixedBuilderV1::new();
    let a = t.numeric("Saved=X; P=Z;")?;
    let b = t.numeric("P=gemm_f64(H,X);")?;
    let c = t.numeric("Y=X;")?;
    let d = t.numeric("R=gemm_f64(V,U);")?;
    let cond = MixedPieceV1::if_else(
        "P",
        "Z",
        seq([MixedPieceV1::call("step", &["K", "X"], "X")?])?,
        seq([MixedPieceV1::identity()])?,
    )?;
    let root = seq([a, MixedPieceV1::repeat("N", max, seq([b, cond])?)?, c])?;
    let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([d])?)?;
    let specs = [
        InputSpec::dense("H", [1, m], 8 * m, false),
        InputSpec::dense("X", [m, 1], 16 * m, true),
        InputSpec::dense("K", [1, 1], 8, false),
        InputSpec::dense("Z", [1, 1], 8, false),
        InputSpec::dense("N", [1, 1], 8, false),
    ];
    if preflight {
        assert_eq!(
            t.compile_quote()?,
            MixedCompileQuoteV1 {
                source_bytes: 53,
                work: 48080256,
                payload_bytes: 1034880
            }
        );
    }
    Ok(t.compile(root, child, &specs, cancel)?)
}
fn hex(id: [u8; 32]) -> String {
    id.iter().map(|v| format!("{v:02x}")).collect()
}
fn ids(m: u64, l: u64) -> (&'static str, &'static str, &'static str) {
    match (m, l) {
        (128, 0) => (
            "7ad8ea95d6d4a5355a5f7099a36a64fd22a6e2791d1611996e97bbb2aaba81fd",
            "f3482b81f6516fb3442a6a6a345ec2eaf3c9f6edd7c8555be1f339a3c358a7ff",
            "d4c2f2b5a1f310a1984905376c453bb0a0f43d5c219168d1ccb2b9cb5f6bb921",
        ),
        (128, 6) => (
            "3a31b0c22c3222c5e80e62751ef101bf770cd9f6d749bc65e31b251e22aa4b2e",
            "553ee398e548a1d4f8e5d1c1ef17098926a5f054f58fef98b75edc3045db2774",
            "542b9d7144ba3f2f0bab17b10bc34c5ca554fde267a8409d60f2b019b1ef9c15",
        ),
        (4096, 1) => (
            "4e39534265eae965993cc6da525b4ca56334288a281bf5337dbe47c651d14cba",
            "c3ef03096338a42f8409d6c7a1dcb559d83e4cf068b02ba9e1480f27e25b44a0",
            "617c5bdcaee81a0affc19d8a9be10b21ad442766b431f04f57dcc870e38e82f7",
        ),
        (4096, 6) => (
            "fefead61608c4b2f6c1500b3eba872d942a5a34e42118ef54adbbed711b83806",
            "7bf775077063e7a4332583beaed6f9df33e4390afb20e89418fac5108b9dd144",
            "dc90324fdf4e9e7ccf0febef46e4c0c2171926bb54291ae6eb2d834c70709c24",
        ),
        (16384, 6) => (
            "c0d68140c9bf447cc8b1fd8a40db18f837f39de2a8a5faf222a5ba2691f19204",
            "501648619eaef0224f08851b61b44fa682e0ae2a4c63e0a5e278efd99414f4e3",
            "71f6a58d24cb4755a49550121d750963a6b6890103d8589342f84cc6fe324c20",
        ),
        (100000, 1) => (
            "953ee973e3e6dc075c791f26601baba69c0d521e0a80bc5382b7cbc7fd8b426d",
            "168b355ba58414cdf08dc4f0d2fcd1d4b122df2909f541561d9baf680fa6ebcd",
            "1c8ddf3527a8a9ae8cc210185c5498b2f0d6aca79c271bce32958ec0e386c45c",
        ),
        (100000, 2) => (
            "39a43ae9e2898d3735471c6863ffe54f9d9b4cf1a378c223b70607d690daa7ca",
            "1be5b8cf127ca9dd47a0364dc553dbe635963a414755cfe3ae17f57a40aae3c6",
            "4d7aabb7264d6a87617086e75ee6721c8189ac6ee3cba35305f32be67974b445",
        ),
        (33259, 6) => (
            "41d240d73a27c8ab5555767f07f86c935854e7f50cb1ba999f28080d126a4292",
            "105b4109df54a585fc153f931e9626929c5af275b120cc341664cb94cbb2c613",
            "4699b76c5c960eec8aa645466b6e187445393a004d492fe7c8de2b30dab104e9",
        ),
        (33260, 6) => (
            "8ad61de7e22b66f3977d6ace3e1be5f495ca11b02fe5c6a6d8a4e5ec7a647645",
            "4e61fe8d73d047c1965df9920067b172c79d44b4a7ccf059340399b956fc5625",
            "a2123a25fda038d746b1b1fec51054a70caf7233b2dd9cefeb0f1d0d5f959807",
        ),
        _ => unreachable!("not a frozen plan"),
    }
}
pub fn assert_plan(p: &VerifiedMixedPlanV1, m: u64, l: u64) {
    let (a, b, c) = ids(m, l);
    assert_eq!(hex(p.source_sha256()), SOURCE);
    assert_eq!(hex(p.request_id()), a);
    assert_eq!(hex(p.identity()), b);
    assert_eq!(hex(p.price_id()), c);
    assert_eq!(*p.price(), expected_price(m, l));
}
pub fn expected_price(m: u64, l: u64) -> MixedPriceV1 {
    let wa = 153194 + 2 * m;
    let we = 21 * m + 14982 + l * (43 * m + 19900);
    MixedPriceV1 {
        compile_work: 48080256,
        compile_payload: 1034880,
        source_bytes: 53,
        source_fragments: 4,
        sites: 4,
        input_records: 21,
        instructions: 23,
        bindings: 5,
        weighted_bindings: 3 + 2 * l,
        blocks: 11,
        edges: 12,
        maps: 76,
        closure_limit: 15,
        closure_passes: 1,
        declared_roots: 5,
        final_slots: 8,
        max_region_instructions: 8,
        max_ingress_bytes: 24 * m + 24,
        generated_bytes: 8 * l * (m + 1),
        legacy_payload_without_ingress: 56 * m + 304 + l * (72 * m + 328),
        edge_payload: 352 + 864 * l,
        execution_metadata_payload: 6720,
        response_metadata: 0,
        root_binding_work: 2 * m + 53,
        initial_ledger_work: 20,
        initial_reference_work: 20,
        execution_base_work: 21 * m + 1350 + l * (43 * m + 2044),
        execution_layout_work: 128 * (72 + 90 * l),
        execution_dispatch_work: 64 * (4 + 7 * l),
        execution_probe_work: 32 * (30 + 34 * l),
        execution_transition_work: 32 * (10 + 16 * l),
        execution_instruction_work: 64 * (12 + 11 * l),
        execution_binding_work: 64 * (3 + 2 * l),
        execution_edge_work: 64 * (22 + 54 * l),
        execution_result_work: 512,
        source_hash_blocks: 1,
        numeric_hash_blocks: 237,
        structural_hash_blocks: 195,
        price_hash_blocks: 8,
        source_hash_bytes: 53,
        numeric_hash_bytes: 7496,
        structural_hash_bytes: 12442,
        price_hash_bytes: 450,
        hash_work: 48665,
        admission_metadata_work: 104432,
        admission_work: wa,
        execution_work: we,
        total_work: wa + we,
        payload_without_ingress: 56 * m + 7376 + l * (72 * m + 1192),
    }
}
pub fn expected_quote(m: u64, l: u64, i: u64) -> MixedJobQuoteV1 {
    let p = expected_price(m, l);
    MixedJobQuoteV1 {
        ingress_bytes: i,
        backing_bytes: i + p.generated_bytes,
        admission_work: p.admission_work,
        execution_work: p.execution_work,
        total_work: p.total_work,
        payload_bytes: i + p.payload_without_ingress,
        response_bytes: 0,
    }
}
pub fn limits(q: MixedJobQuoteV1) -> MixedJobLimitsV1 {
    MixedJobLimitsV1 {
        resident_bytes: q.backing_bytes,
        work: q.total_work,
        payload_bytes: q.payload_bytes,
        response_bytes: q.response_bytes,
    }
}
macro_rules! fields {
    ($e:expr,$case:expr,$tag:expr,$val:expr; $($field:ident),+ $(,)?) => {{
        $($e.field($case,$tag,stringify!($field),$val.$field)?;)+
        Ok::<(),Box<dyn Error>>(())
    }};
}
pub fn quote_record(e: &mut Evidence, label: &str, tag: &str, q: MixedJobQuoteV1) -> Result<()> {
    fields!(e,label,tag,q; ingress_bytes,backing_bytes,admission_work,execution_work,total_work,payload_bytes,response_bytes)
}
pub fn plan_record(
    e: &mut Evidence,
    label: &str,
    m: u64,
    l: u64,
    i: u64,
    p: &VerifiedMixedPlanV1,
) -> Result<MixedJobQuoteV1> {
    let q = p.quote(i)?;
    e.field(label, "PLAN", "m", m)?;
    e.field(label, "PLAN", "max", l)?;
    e.field(label, "PLAN", "source_sha256", hex(p.source_sha256()))?;
    e.field(label, "PLAN", "request_id", hex(p.request_id()))?;
    e.field(label, "PLAN", "structure_id", hex(p.identity()))?;
    e.field(label, "PLAN", "price_id", hex(p.price_id()))?;
    let price = p.price();
    fields!(e,label,"PRICE",price;
        compile_work,compile_payload,source_bytes,source_fragments,sites,input_records,instructions,bindings,weighted_bindings,blocks,edges,maps,closure_limit,closure_passes,declared_roots,final_slots,max_region_instructions,max_ingress_bytes,generated_bytes,legacy_payload_without_ingress,edge_payload,execution_metadata_payload,response_metadata,root_binding_work,initial_ledger_work,initial_reference_work,execution_base_work,execution_layout_work,execution_dispatch_work,execution_probe_work,execution_transition_work,execution_instruction_work,execution_binding_work,execution_edge_work,execution_result_work,source_hash_blocks,numeric_hash_blocks,structural_hash_blocks,price_hash_blocks,source_hash_bytes,numeric_hash_bytes,structural_hash_bytes,price_hash_bytes,hash_work,admission_metadata_work,admission_work,execution_work,total_work,payload_without_ingress)?;
    quote_record(e, label, "QUOTE", q)?;
    e.flush()?;
    assert_plan(p, m, l);
    assert_eq!(q, expected_quote(m, l, i));
    Ok(q)
}
pub fn vector(m: u64, mut f: impl FnMut(u64) -> f64) -> Vec<f64> {
    let mut v = Vec::with_capacity(m as usize);
    for i in 0..m {
        v.push(f(i));
    }
    v
}
pub fn raw_x(i: u64, equal: bool) -> f64 {
    if i == 0 {
        if equal { -0. } else { -8. }
    } else if i % 257 == 1 {
        -0.
    } else {
        ((17 * i % 63) as i64 - 31) as f64 / 8.
    }
}
pub fn canonical(v: f64) -> f64 {
    if v == 0. { 0. } else { v }
}
pub fn diagonal(i: u64) -> f64 {
    match i % 3 {
        0 => 2.,
        1 => -1.,
        _ => 0.5,
    }
}
#[derive(Clone, Copy)]
pub enum Seed {
    Raw,
    Diagonal,
}
impl Seed {
    pub fn word(self, c: Case, i: u64) -> f64 {
        match self {
            Self::Raw => raw_x(i, c.equal),
            Self::Diagonal => canonical(diagonal(i) * raw_x(i, false)),
        }
    }
}
pub struct Given {
    pub vals: Named,
    pub parent: Option<Handle>,
    pub seed: Seed,
}
impl Given {
    pub fn get(&self, n: &str) -> &Handle {
        &self
            .vals
            .iter()
            .find(|(key, _)| key == n)
            .expect("ingress name")
            .1
    }
}
pub fn h(shape: [u64; 2], v: Vec<f64>) -> Result<Handle> {
    Ok(Handle::dense(shape, v)?)
}
pub fn given(c: Case, seed: Seed, passed_x: Option<Handle>) -> Result<Given> {
    let m = c.m;
    let parent = if c.external {
        Some(h(
            [m, 2],
            vector(2 * m, |i| {
                if i < m {
                    (100 + i % 31) as f64
                } else {
                    seed.word(c, i - m)
                }
            }),
        )?)
    } else {
        None
    };
    let x = match (&parent, passed_x) {
        (Some(p), None) => p.column(2)?,
        (None, None) => h([m, 1], vector(m, |i| seed.word(c, i)))?,
        (None, Some(x)) => x,
        _ => return Err("external view and direct handoff conflict".into()),
    };
    let z = h([1, 1], vec![c.z])?;
    let n = if c.shared {
        assert_eq!(c.z, c.n as f64);
        z.clone()
    } else {
        h([1, 1], vec![c.n as f64])?
    };
    Ok(Given {
        vals: vec![
            (
                "H".into(),
                h([1, m], vector(m, |i| if i == 0 { 1. } else { 0. }))?,
            ),
            ("X".into(), x),
            ("K".into(), h([1, 1], vec![c.k])?),
            ("Z".into(), z),
            ("N".into(), n),
        ],
        parent,
        seed,
    })
}
pub fn assert_words(h: &Handle, len: u64, mut expected: impl FnMut(u64) -> f64) -> Result<()> {
    let words = h.as_f64()?;
    assert_eq!(words.len() as u64, len);
    for (i, v) in words.iter().enumerate() {
        assert_eq!(v.to_bits(), expected(i as u64).to_bits(), "lane {i}");
    }
    Ok(())
}
pub fn snapshot(e: &mut Evidence, label: &str, tag: &str, key: &str, h: &Handle) -> Result<()> {
    let d = h.descriptor()?;
    let kind = match d.kind {
        ValueKind::Dense => "dense",
        ValueKind::Coo => "coo",
        ValueKind::Csc => "csc",
    };
    for (suffix, value) in [
        ("rows", d.shape[0]),
        ("cols", d.shape[1]),
        ("stored", d.stored_entries),
        ("backing", d.backing_bytes),
        ("view", u64::from(d.column_view)),
    ] {
        e.field(label, tag, &format!("{key}.{suffix}"), value)?;
    }
    e.field(label, tag, &format!("{key}.kind"), kind)?;
    if d.kind == ValueKind::Dense {
        let v = h.as_f64()?;
        e.field(label, tag, &format!("{key}.offset"), h.offset_bytes()?)?;
        e.field(label, tag, &format!("{key}.words"), v.len())?;
        e.words(label, tag, key, v.iter().map(|v| v.to_bits()))?;
    }
    Ok(())
}

fn desc(h: &Handle, shape: [u64; 2], bytes: u64, view: bool, offset: u64) -> Result<()> {
    let d = h.descriptor()?;
    assert_eq!(
        (
            d.kind,
            d.shape,
            d.stored_entries,
            d.backing_bytes,
            d.column_view,
            h.offset_bytes()?
        ),
        (ValueKind::Dense, shape, 0, bytes, view, offset)
    );
    Ok(())
}
pub fn assert_given(c: Case, g: &Given) -> Result<()> {
    let m = c.m;
    assert_eq!(g.vals.len(), 5);
    desc(g.get("H"), [1, m], 8 * m, false, 0)?;
    desc(
        g.get("X"),
        [m, 1],
        8 * m * (1 + u64::from(c.external)),
        c.external,
        8 * m * u64::from(c.external),
    )?;
    for s in ["K", "Z", "N"] {
        desc(g.get(s), [1, 1], 8, false, 0)?;
    }
    assert_words(g.get("H"), m, |i| if i == 0 { 1. } else { 0. })?;
    assert_words(g.get("X"), m, |i| g.seed.word(c, i))?;
    assert_words(g.get("K"), 1, |_| c.k)?;
    assert_words(g.get("Z"), 1, |_| c.z)?;
    assert_words(g.get("N"), 1, |_| c.n as f64)?;
    assert_eq!(g.get("Z").same_handle(g.get("N")), c.shared);
    if let Some(p) = &g.parent {
        assert!(g.get("X").shares_backing(p));
        assert!(!g.get("X").same_handle(p));
        desc(p, [m, 2], 16 * m, false, 0)?;
        assert_words(p, 2 * m, |i| {
            if i < m {
                (100 + i % 31) as f64
            } else {
                g.seed.word(c, i - m)
            }
        })?;
    } else {
        assert!(!c.external);
    }
    Ok(())
}
fn y(c: Case, seed: Seed, i: u64) -> f64 {
    let v = seed.word(c, i);
    if c.calls == 0 {
        v
    } else if c.k < 0. {
        canonical(-v / 2.)
    } else {
        canonical(v / (1u64 << c.calls) as f64)
    }
}
fn predicate(c: Case, seed: Seed) -> f64 {
    if c.n == 0 {
        return c.z;
    }
    let v = seed.word(c, 0);
    if c.calls == 0 {
        canonical(v)
    } else if c.k < 0. && c.n > 1 {
        canonical(-v / 2.)
    } else if c.k < 0. {
        canonical(v)
    } else {
        canonical(v / (1u64 << (c.n - 1)) as f64)
    }
}
fn expected_progress(c: Case) -> MixedProgressV1 {
    let i = c.ingress();
    let m = c.m;
    let n = c.n;
    let k = c.calls;
    let peak = i + match (n, k) {
        (0, _) => 0,
        (1, 0) => 8,
        (_, 0) => 16,
        (1, 1) => 8 * m + 8,
        (_, 1) => 8 * m + 16,
        _ => 16 * m + 8,
    };
    MixedProgressV1 {
        kernels: n + k,
        regions: 2 + n + k,
        started: k,
        returned: k,
        latches: n,
        predicates: n,
        peak,
        final_live: i + 8 * u64::from(n > 0) + 8 * m * u64::from(k > 0),
        edge_pairs: 22 + 35 * n + 5 * k,
        edges: 3 + 5 * n + 2 * k,
        max_depth: u64::from(k > 0),
        frame_copy_bytes: 0,
        return_copy_bytes: 0,
    }
}
fn expected_storage(c: Case) -> MixedStorageV1 {
    let n = c.n;
    let k = c.calls;
    let m = c.m;
    MixedStorageV1 {
        cow_detaches: 0,
        cow_copied_bytes: 0,
        cow_written_bytes: 0,
        view_ops: 0,
        view_numeric_bytes_copied: 0,
        created_dense_buffers: n + k,
        created_dense_capacity: 8 * n + 8 * m * k,
        plan_literal_refs: 0,
        plan_literal_capacity: 0,
        view_adapter_calls: 0,
        view_adapter_bytes: 0,
        gemm_calls: n + k,
        gemm_work: (4 * m + 1) * (n + k),
        gemm_borrowed_bytes: 16 * m * n + 8 * (m + 1) * k,
        gemm_input_copy_bytes: 0,
        gemm_scratch_heap_peak: 0,
        gemm_output_bytes: 8 * n + 8 * m * k,
        gemm_adopted_buffers: n + k,
        gemm_coeff_sum: 4 * m * n + 4 * k,
    }
}
fn named_aliases<'a>(
    g: &'a Given,
    r: &'a MixedResultV1,
) -> Vec<(String, &'a Handle, &'static str, &'static str)> {
    let mut v = Vec::with_capacity(14);
    let same_x = r.receipt.progress.started == 0;
    let same_p = r.receipt.progress.latches == 0;
    let shared = g.get("Z").same_handle(g.get("N"));
    for (name, h) in &g.vals {
        let group = match name.as_str() {
            "H" => "H",
            "X" => "X",
            "K" => "K",
            "Z" => "Z",
            "N" if shared => "Z",
            "N" => "N",
            _ => unreachable!(),
        };
        v.push((format!("in.{name}"), h, group, group));
    }
    if let Some(p) = &g.parent {
        v.push(("parent.Parent".into(), p, "Parent", "X"));
    }
    for (name, h) in r.bindings() {
        let group = match name {
            "Saved" => "X",
            "X" | "Y" if same_x => "X",
            "X" | "Y" => "Y",
            "P" if same_p => "Z",
            "P" => "P",
            "H" => "H",
            "K" => "K",
            "Z" => "Z",
            "N" if shared => "Z",
            "N" => "N",
            _ => unreachable!(),
        };
        v.push((format!("out.{name}"), h, group, group));
    }
    v
}
pub fn assert_result(c: Case, g: &Given, p: &VerifiedMixedPlanV1, r: &MixedResultV1) -> Result<()> {
    let m = c.m;
    assert_plan(p, m, c.max);
    assert_given(c, g)?;
    assert_eq!(r.receipt.schema, 1);
    assert_eq!(r.receipt.request_id, p.request_id());
    assert_eq!(r.receipt.price_id, p.price_id());
    assert_eq!(r.receipt.quote, expected_quote(m, c.max, c.ingress()));
    assert_eq!(r.receipt.progress, expected_progress(c));
    assert_eq!(r.receipt.storage, expected_storage(c));
    let cuts = 5 + 2 * c.n + 4 * c.calls;
    let cand = 47 + 22 * c.n + 38 * c.calls;
    assert_eq!(
        (
            r.receipt.census_cuts,
            r.receipt.census_candidates,
            r.receipt.census_references,
            r.receipt.ingress_unique_roots
        ),
        (cuts, cand, c.roots() * cuts + cand, c.roots())
    );
    assert_eq!(
        r.bindings().map(|(n, _)| n).collect::<Vec<_>>(),
        ["H", "K", "N", "P", "Saved", "X", "Y", "Z"]
    );
    for name in ["H", "K", "Z", "N"] {
        let h = r.get(name).expect("retained");
        assert!(h.same_handle(g.get(name)));
        assert_eq!(h.descriptor()?, g.get(name).descriptor()?);
        assert!(
            h.as_f64()?.iter().map(|v| v.to_bits()).eq(g
                .get(name)
                .as_f64()?
                .iter()
                .map(|v| v.to_bits()))
        );
    }
    let s = r.get("Saved").expect("saved");
    assert!(s.same_handle(g.get("X")));
    desc(
        s,
        [m, 1],
        8 * m * (1 + u64::from(c.external)),
        c.external,
        8 * m * u64::from(c.external),
    )?;
    assert_words(s, m, |i| g.seed.word(c, i))?;
    let x = r.get("X").expect("X");
    let out = r.get("Y").expect("Y");
    assert!(out.same_handle(x));
    for h in [x, out] {
        let view = c.external && c.calls == 0;
        desc(
            h,
            [m, 1],
            8 * m * (1 + u64::from(view)),
            view,
            8 * m * u64::from(view),
        )?;
        assert_words(h, m, |i| y(c, g.seed, i))?;
    }
    let pred = r.get("P").expect("P");
    desc(pred, [1, 1], 8, false, 0)?;
    assert_words(pred, 1, |_| predicate(c, g.seed))?;
    let aliases = named_aliases(g, r);
    for (i, a) in aliases.iter().enumerate() {
        for b in &aliases[i..] {
            assert_eq!(a.1.same_handle(b.1), a.2 == b.2, "{} same {}", a.0, b.0);
            assert_eq!(
                a.1.shares_backing(b.1),
                a.3 == b.3,
                "{} backing {}",
                a.0,
                b.0
            );
        }
    }
    Ok(())
}
pub fn given_record(e: &mut Evidence, label: &str, tag: &str, g: &Given) -> Result<()> {
    for (n, h) in &g.vals {
        snapshot(e, label, tag, n, h)?;
    }
    if let Some(p) = &g.parent {
        snapshot(e, label, tag, "Parent", p)?;
    }
    e.flush()
}
pub fn result_record(e: &mut Evidence, label: &str, g: &Given, r: &MixedResultV1) -> Result<()> {
    for (n, h) in r.bindings() {
        snapshot(e, label, "OUT", n, h)?;
    }
    given_record(e, label, "AFTER", g)?;
    let s = r.receipt;
    e.field(label, "RECEIPT", "schema", s.schema)?;
    e.field(label, "RECEIPT", "request_id", hex(s.request_id))?;
    e.field(label, "RECEIPT", "price_id", hex(s.price_id))?;
    quote_record(e, label, "ACTUAL_QUOTE", s.quote)?;
    fields!(e,label,"RECEIPT",s;census_cuts,census_candidates,census_references,ingress_unique_roots)?;
    let p = s.progress;
    fields!(e,label,"PROGRESS",p;kernels,regions,started,returned,latches,predicates,peak,final_live,edge_pairs,edges,max_depth,frame_copy_bytes,return_copy_bytes)?;
    let t = s.storage;
    fields!(e,label,"STORAGE",t;cow_detaches,cow_copied_bytes,cow_written_bytes,view_ops,view_numeric_bytes_copied,created_dense_buffers,created_dense_capacity,plan_literal_refs,plan_literal_capacity,view_adapter_calls,view_adapter_bytes,gemm_calls,gemm_work,gemm_borrowed_bytes,gemm_input_copy_bytes,gemm_scratch_heap_peak,gemm_output_bytes,gemm_adopted_buffers,gemm_coeff_sum)?;
    let aliases = named_aliases(g, r);
    for (i, a) in aliases.iter().enumerate() {
        for b in &aliases[i..] {
            e.field(
                label,
                "ALIAS",
                &format!("{}:{}:same", a.0, b.0),
                u8::from(a.1.same_handle(b.1)),
            )?;
            e.field(
                label,
                "ALIAS",
                &format!("{}:{}:backing", a.0, b.0),
                u8::from(a.1.shares_backing(b.1)),
            )?;
        }
    }
    e.flush()
}
fn stage(s: MixedStageV1) -> &'static str {
    match s {
        MixedStageV1::Draft => "Draft",
        MixedStageV1::Compile => "Compile",
        MixedStageV1::Seal => "Seal",
        MixedStageV1::Run => "Run",
    }
}
fn phase(s: MixedPhaseV1) -> &'static str {
    match s {
        MixedPhaseV1::Entry => "Entry",
        MixedPhaseV1::BeforeCount => "BeforeCount",
        MixedPhaseV1::AfterCount => "AfterCount",
        MixedPhaseV1::RegionEntry => "RegionEntry",
        MixedPhaseV1::KernelBefore => "KernelBefore",
        MixedPhaseV1::KernelAfter => "KernelAfter",
        MixedPhaseV1::RegionBoundary => "RegionBoundary",
        MixedPhaseV1::Head => "Head",
        MixedPhaseV1::BeforePredicate => "BeforePredicate",
        MixedPhaseV1::AfterPredicate => "AfterPredicate",
        MixedPhaseV1::BeforeEnter => "BeforeEnter",
        MixedPhaseV1::AfterEnter => "AfterEnter",
        MixedPhaseV1::BeforeReturn => "BeforeReturn",
        MixedPhaseV1::AfterReturn => "AfterReturn",
        MixedPhaseV1::BeforeLatch => "BeforeLatch",
        MixedPhaseV1::BeforeCommit => "BeforeCommit",
    }
}
fn opt(n: Option<u64>) -> String {
    n.map_or_else(|| "-".into(), |x| x.to_string())
}
pub fn diagnostic(e: &mut Evidence, label: &str, d: &MixedDiagnosticV1) -> Result<()> {
    e.field(label, "DIAG", "code", d.code)?;
    e.field(label, "DIAG", "stage", stage(d.stage))?;
    e.field(label, "DIAG", "phase", d.phase.map_or("-", phase))?;
    let location = match d.location {
        None => "-".into(),
        Some(MixedSourceLocationV1::Raw {
            fragment,
            local_start,
            local_end,
        }) => format!("raw:{fragment}:{local_start}:{local_end}"),
        Some(MixedSourceLocationV1::Synthetic { fragment, position }) => {
            format!("synthetic:{fragment}:{position}")
        }
    };
    e.field(label, "DIAG", "location", location)?;
    e.field(
        label,
        "DIAG",
        "block",
        d.block
            .map_or_else(|| "-".into(), |(a, b)| format!("{a}:{b}")),
    )?;
    e.field(label, "DIAG", "instruction", opt(d.instruction))?;
    e.field(label, "DIAG", "occurrence", opt(d.occurrence))?;
    fields!(e,label,"DIAG",d;start,end,iteration,frame_call_id,frame_depth,entry_prefix,kernels_started,calls_started,calls_completed,latches,regions,predicates)?;
    e.flush()
}
pub fn assert_refusal(
    d: &MixedDiagnosticV1,
    code: &str,
    stage: MixedStageV1,
    phase: Option<MixedPhaseV1>,
) {
    assert_eq!((d.code, d.stage, d.phase), (code, stage, phase));
    assert_eq!(
        (
            d.start,
            d.end,
            d.location,
            d.block,
            d.instruction,
            d.occurrence
        ),
        (0, 0, None, None, None, None)
    );
    assert_eq!(
        [
            d.iteration,
            d.frame_call_id,
            d.frame_depth,
            d.entry_prefix,
            d.kernels_started,
            d.calls_started,
            d.calls_completed,
            d.latches,
            d.regions,
            d.predicates
        ],
        [0; 10]
    );
}
