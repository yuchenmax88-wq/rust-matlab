use super::super::native_program::{ControlPhase, set_control_probe};
use super::*;
use crate::runtime_foundation::views_runtime::host::native_array_v1::NativeArrayHandleV1;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-c1-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}
struct Guards;
impl Drop for Guards {
    fn drop(&mut self) {
        set_control_probe(None);
        set_probe(None);
    }
}
fn limit(b: u64, w: u128, p: u64, d: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: b,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: d,
        workers: 1,
    }
}
fn dense(p: &Path, n: u64, m: u64, x: &[f64]) {
    let mut b = b"NVDENSE1".to_vec();
    b.extend(n.to_le_bytes());
    b.extend(m.to_le_bytes());
    for v in x {
        b.extend(v.to_bits().to_le_bytes());
    }
    std::fs::write(p, b).unwrap();
}
fn value(t: &str, k: &str) -> u128 {
    let key = format!("\"{k}\":");
    let s = t
        .split_once(&key)
        .unwrap_or_else(|| panic!("missing {k} {t}"))
        .1;
    let end = s.bytes().take_while(u8::is_ascii_digit).count();
    s[..end].parse().unwrap()
}
fn record(s: &mut NativeReplSession, q: &str) -> String {
    match s.submit(q, &AtomicBool::new(false)).unwrap() {
        TypedReplReply::Record(t) => t,
        v => panic!("{v:?}"),
    }
}
fn snapshot(s: &NativeReplSession) -> ResourceContextSnapshotV1 {
    s.context.snapshot().unwrap()
}
fn owner(
    s: &NativeReplSession,
    n: &str,
) -> crate::resource_context_v1::ledger_v1::ResourceOwnerIdV1 {
    NativeArrayHandleV1::from_value(&s.session.bindings[n])
        .unwrap()
        .descriptor()
        .owner
}
fn clean(s: &NativeReplSession) {
    let a = snapshot(s);
    assert_eq!(
        (
            a.pending_bytes,
            a.disk_reserved,
            a.active_jobs,
            a.live_reservations,
            a.live_pin_slots,
            a.workers_held
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
fn context_price(l: ResourceLimitsV1, owners: u32, pins: u32) -> u64 {
    let slots = LedgerSlotsV1 {
        jobs: 1,
        owners,
        reservations: 1,
        pins,
        metadata_bytes: 256 * 1024 * 1024,
    };
    let q = quote_native_program_context_v1(ResourceRequestV1::ExplicitV1(l), slots).unwrap();
    assert_eq!(q.metadata.shell_bytes, 16384);
    assert_eq!(
        q.metadata.metadata_bytes,
        q.metadata.table_bytes + 16384 + 256 * u64::from(owners)
    );
    q.metadata.metadata_bytes
}
fn setup(
    d: &Dir,
    a: &[f64],
    n: f64,
    aname: &str,
    l: ResourceLimitsV1,
    owners: u32,
    m: u64,
) -> NativeReplSession {
    let pa = d.path("a");
    let pn = d.path("n");
    dense(&pa, 1, a.len() as u64, a);
    dense(&pn, 1, 1, &[n]);
    NativeReplSession::new(
        l,
        owners,
        m,
        8192,
        &[(aname, &pa), ("N", &pn)],
        &AtomicBool::new(false),
    )
    .unwrap()
}
#[test]
fn c1_resource_r_cancel_prefix_and_real_owner_rollback() {
    use ControlPhase::*;
    let cuts = [
        (BeforeDispatchRepeat, None, 0, 0),
        (AfterDispatchRepeat, None, 1, 0),
        (BeforeScalarRead, None, 1, 0),
        (AfterScalarDebit, None, 2, 0),
        (AfterScalarRead, None, 2, 0),
        (BeforeIteration, Some(0), 2, 0),
        (AfterIterationDebit, Some(0), 3, 0),
        (AfterIterationComplete, Some(0), 15, 1),
        (AfterIterationComplete, Some(1), 28, 2),
        (BeforeControlFinal, None, 41, 3),
    ];
    for (phase, iteration, paid, alloc) in cuts {
        let d = Dir::new();
        let mut s = setup(
            &d,
            &[2., -4., 8.],
            3.,
            "Y",
            limit(80, 1000, 32, 0),
            4,
            1_000_000,
        );
        let begin = snapshot(&s);
        let orig = owner(&s, "Y");
        let orig_n = owner(&s, "N");
        let old = Arc::clone(&s.session.bindings["Y"]);
        let observed = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&observed);
        set_control_probe(Some(Box::new(move |e, ctx, cancel| {
            let a = ctx.snapshot().unwrap();
            if e.phase == phase && (iteration.is_none() || e.iteration == iteration) {
                capture.lock().unwrap().push((
                    a.work_spent - begin.work_spent,
                    a.accepted_allocations - begin.accepted_allocations,
                    e.raw_bits,
                    e.kernels_started,
                    e.operand,
                    e.operand_span.is_some(),
                    e.node,
                ));
                cancel.store(true, Ordering::Release);
            }
        })));
        let guard = Guards;
        let cancel = AtomicBool::new(false);
        let err = s
            .submit("repeat(N,3);Y=scale_f64(Y,-1);end", &cancel)
            .unwrap_err();
        drop(guard);
        assert_eq!(err.code, "R_CANCELLED", "{phase:?}");
        let obs = observed.lock().unwrap();
        assert_eq!(obs.len(), 1, "{phase:?}");
        assert_eq!((obs[0].0, obs[0].1), (paid, alloc), "{phase:?}");
        if phase == AfterScalarRead {
            assert_eq!(obs[0].2, Some(3f64.to_bits()));
            assert_eq!(obs[0].4, Some(0));
            assert!(obs[0].5);
        }
        if phase == AfterScalarDebit {
            assert_eq!(obs[0].2, None);
        }
        let after = snapshot(&s);
        assert_eq!(
            (
                after.work_spent - begin.work_spent,
                after.accepted_allocations - begin.accepted_allocations
            ),
            (paid, alloc),
            "{phase:?}"
        );
        assert_eq!(
            (
                after.committed_bytes,
                after.live_owners,
                after.payload_spent
            ),
            (32, 2, 32)
        );
        assert_eq!(owner(&s, "Y"), orig);
        assert_eq!(owner(&s, "N"), orig_n);
        assert!(Arc::ptr_eq(&old, &s.session.bindings["Y"]));
        drop(old);
        clean(&s);
        let t = record(&mut s, "repeat(N,3);Y=scale_f64(Y,-1);end");
        assert_eq!(value(&t, "operation_work_spent"), 41);
        assert_ne!(owner(&s, "Y"), orig);
        assert_eq!(owner(&s, "N"), orig_n);
        clean(&s);
    }
}
#[test]
fn c1_resource_r_persistent_capture_and_late_failure() {
    let d = Dir::new();
    let mut s = setup(
        &d,
        &[2., -4., 8.],
        4.,
        "A",
        limit(96, 1000, 32, 0),
        6,
        1_000_000,
    );
    let before = snapshot(&s);
    let original_a = owner(&s, "A");
    let original_n = owner(&s, "N");
    let t = record(
        &mut s,
        "Y=A;N_alias=N;repeat(N,8);N=scale_f64(N,0);Y=scale_f64(Y,-1);end",
    );
    for (key, want) in [
        ("operation_work_spent", 70),
        ("work_bound_credits", 138),
        ("resident_bound_bytes", 96),
        ("owner_bound_slots", 6),
        ("repeat_iterations_started", 4),
        ("repeat_iterations_completed", 4),
        ("scalar_reads", 1),
        ("kernels_started", 8),
        ("operation_accepted_allocations", 8),
        ("program_metadata_bytes", 215104),
    ] {
        assert_eq!(value(&t, key), want, "{key}");
    }
    assert_eq!(owner(&s, "A"), original_a);
    assert_eq!(owner(&s, "N_alias"), original_n);
    assert_ne!(owner(&s, "N"), original_n);
    assert_ne!(owner(&s, "Y"), original_a);
    let a = snapshot(&s);
    assert_eq!(
        (
            a.committed_bytes,
            a.live_owners,
            a.peak_resident_bytes,
            a.payload_spent
        ),
        (64, 4, 96, before.payload_spent)
    );
    clean(&s);
    drop(s);
    let d2 = Dir::new();
    let mut s = setup(
        &d2,
        &[f64::MAX / 4.],
        3.,
        "Y",
        limit(32, 1000, 16, 0),
        4,
        1_000_000,
    );
    let before = snapshot(&s);
    let old = owner(&s, "Y");
    let n = owner(&s, "N");
    let e = s
        .submit("repeat(N,3);Y=scale_f64(Y,2);end", &AtomicBool::new(false))
        .unwrap_err();
    assert_eq!(e.kernels_started, 3);
    let a = snapshot(&s);
    assert_eq!(a.work_spent - before.work_spent, 17);
    assert_eq!(a.accepted_allocations - before.accepted_allocations, 3);
    assert_eq!(
        (
            a.committed_bytes,
            a.live_owners,
            a.peak_resident_bytes,
            a.payload_spent
        ),
        (16, 2, 32, 16)
    );
    assert_eq!(owner(&s, "Y"), old);
    assert_eq!(owner(&s, "N"), n);
    clean(&s);
}
#[test]
fn c1_resource_r_metadata_exact_one_short_before_job() {
    let l = limit(80, 10000, 32, 0);
    let ctx = context_price(l, 4, 3);
    {
        let (q, price, work) = ("repeat(N,3);A=scale_f64(A,-1);end", 84769, 41);
        for short in [true, false] {
            let d = Dir::new();
            let mut s = setup(
                &d,
                &[2., -4., 8.],
                3.,
                "A",
                l,
                4,
                ctx + price - u64::from(short),
            );
            let before = snapshot(&s);
            assert_eq!(before.metadata_bytes, ctx);
            let orig = owner(&s, "A");
            let events = Arc::new(Mutex::new(Vec::new()));
            let a = Arc::clone(&events);
            set_probe(Some(Box::new(move |ev, _, _| a.lock().unwrap().push(ev))));
            let g = Guards;
            if short {
                let e = s.submit(q, &AtomicBool::new(false)).unwrap_err();
                assert_eq!(e.code, "R_NATIVE_METADATA_LIMIT");
                assert_eq!(snapshot(&s), before);
                assert_eq!(owner(&s, "A"), orig);
                assert!(
                    !events
                        .lock()
                        .unwrap()
                        .contains(&SessionEvent::BeforeRequestJob)
                );
            } else {
                for _ in 0..2 {
                    let t = record(&mut s, q);
                    assert_eq!(value(&t, "program_metadata_bytes"), u128::from(price));
                    assert_eq!(
                        value(&t, "effective_metadata_bytes"),
                        u128::from(ctx + price)
                    );
                    assert_eq!(value(&t, "operation_work_spent"), work);
                }
                assert_ne!(owner(&s, "A"), orig);
                assert!(
                    events
                        .lock()
                        .unwrap()
                        .contains(&SessionEvent::AfterRequestJob)
                );
            }
            drop(g);
            clean(&s);
        }
    }
    let d = Dir::new();
    let pa = d.path("a");
    dense(&pa, 1, 3, &[2., -4., 8.]);
    let mut s = NativeReplSession::new(
        l,
        4,
        ctx + 40209,
        8192,
        &[("A", &pa)],
        &AtomicBool::new(false),
    )
    .unwrap();
    let t = record(&mut s, "A=scale_f64(A,-2)");
    assert_eq!(value(&t, "program_metadata_bytes"), 40209);
    assert_eq!(value(&t, "operation_work_spent"), 12);
    let before = snapshot(&s);
    let old = owner(&s, "A");
    let events = Arc::new(Mutex::new(Vec::new()));
    let a = Arc::clone(&events);
    set_probe(Some(Box::new(move |ev, _, _| a.lock().unwrap().push(ev))));
    let g = Guards;
    assert_eq!(
        s.submit("A=scale_f64(A,-2) ", &AtomicBool::new(false))
            .unwrap_err()
            .code,
        "R_NATIVE_METADATA_LIMIT"
    );
    assert_eq!(snapshot(&s), before);
    assert_eq!(owner(&s, "A"), old);
    assert!(
        !events
            .lock()
            .unwrap()
            .contains(&SessionEvent::BeforeRequestJob)
    );
    drop(g);
    let t = record(&mut s, "A=A");
    assert_eq!(value(&t, "program_metadata_bytes"), 30211);
    assert_eq!(owner(&s, "A"), old);
    clean(&s);
}
#[test]
fn c1_resource_r_fresh_long_repeat_exact_and_caps() {
    let d = Dir::new();
    let pa = d.path("a");
    let pn = d.path("n");
    let out = d.path("out");
    dense(&pa, 1, 3, &[2., -4., 8.]);
    dense(&pn, 1, 1, &[10001.]);
    let q = "Y=A;repeat(N,10001);Y=scale_f64(Y,-1);end";
    let l = limit(80, 130039, 80, 48);
    let m = context_price(l, 4, 2) + 120361;
    let counts = Arc::new(Mutex::new((0u64, 0u64, 0u64)));
    let c = Arc::clone(&counts);
    set_control_probe(Some(Box::new(move |event, context, _| {
        let a = context.snapshot().unwrap();
        let mut x = c.lock().unwrap();
        x.0 = x.0.max(u64::from(a.live_owners));
        x.1 = x.1.max(a.committed_bytes + a.pending_bytes);
        if event.phase == ControlPhase::AfterIterationComplete {
            x.2 += 1;
        }
    })));
    let guard = Guards;
    let t = super::super::run_named(
        q,
        Some("Y"),
        &[("A", &pa), ("N", &pn)],
        Some(&out),
        NativeOutputFormatV1::NvDense1,
        l,
        m,
        &AtomicBool::new(false),
    )
    .unwrap();
    drop(guard);
    let s = counts.lock().unwrap();
    assert_eq!(*s, (4, 80, 10001));
    for (key, want) in [
        ("kernels_started", 10001),
        ("accepted_allocations", 10003),
        ("resident_peak_bytes", 80),
        ("work_spent", 130039),
        ("payload_spent", 80),
        ("repeat_iterations_started", 10001),
        ("repeat_iterations_completed", 10001),
        ("scalar_reads", 1),
        ("work_credits", 10003),
        ("work_bound_credits", 130039),
        ("resident_bound_bytes", 80),
        ("owner_bound_slots", 4),
        ("program_metadata_bytes", 120361),
    ] {
        assert_eq!(value(&t, key), want, "{key}");
    }
    let raw = std::fs::read(&out).unwrap();
    assert_eq!(raw.len(), 48);
    assert_eq!(&raw[..8], b"NVDENSE1");
    for (i, v) in [-2f64, 4., -8.].iter().enumerate() {
        assert_eq!(&raw[24 + 8 * i..32 + 8 * i], &v.to_bits().to_le_bytes());
    }
    std::fs::remove_file(&out).unwrap();
    // Poison numeric body after valid header. Known full bound must refuse first.
    dense(&pa, 1, 3, &[f64::NAN, -4., 8.]);
    dense(&pn, 1, 1, &[0.]);
    for (caps, meta, code) in [
        (limit(79, 130039, 80, 48), m, "R_NATIVE_RESIDENT_LIMIT"),
        (limit(80, 130038, 80, 48), m, "R_NATIVE_WORK_LIMIT"),
        (limit(80, 130039, 79, 48), m, "R_NATIVE_PAYLOAD_LIMIT"),
        (limit(80, 130039, 80, 47), m, "R_NATIVE_DISK_LIMIT"),
        (l, m - 1, "R_NATIVE_METADATA_LIMIT"),
    ] {
        let e = super::super::run_named(
            q,
            Some("Y"),
            &[("A", &pa), ("N", &pn)],
            Some(&out),
            NativeOutputFormatV1::NvDense1,
            caps,
            meta,
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert_eq!(e.code, code);
        assert_eq!(e.kernels_started, 0);
        assert!(!out.exists());
    }
}

fn fresh_case(
    label: &str,
    program: &str,
    selected: &str,
    inputs: Vec<(&str, u64, u64, Vec<f64>)>,
    bits: Vec<u64>,
    caps: ResourceLimitsV1,
    price: &[(&str, u128)],
) {
    let d = Dir::new();
    let paths: Vec<_> = inputs
        .iter()
        .map(|(name, r, c, x)| {
            let p = d.path(name);
            if x.is_empty() {
                let mut b = b"NVARRAY1".to_vec();
                b.extend(2u64.to_le_bytes());
                b.extend(r.to_le_bytes());
                b.extend(c.to_le_bytes());
                std::fs::write(&p, b).unwrap();
            } else {
                dense(&p, *r, *c, x);
            }
            p
        })
        .collect();
    let files: Vec<_> = inputs
        .iter()
        .zip(&paths)
        .map(|((name, _, _, _), p)| (*name, p.as_path()))
        .collect();
    let t = super::super::run_named(
        program,
        Some(selected),
        &files,
        None,
        NativeOutputFormatV1::NvDense1,
        caps,
        256 * 1024 * 1024,
        &AtomicBool::new(false),
    )
    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
    for (key, expected) in price {
        assert_eq!(value(&t, key), *expected, "{label} {key}");
    }
    let words = format!(
        "\"bits\":[{}]",
        bits.iter()
            .map(|v| format!("\"{v:016x}\""))
            .collect::<Vec<_>>()
            .join(",")
    );
    assert!(t.contains(&words), "{label}: raw words differ");
}
#[test]
fn c1_resource_r_fresh_public_oracle() {
    fresh_case(
        "branch_-1",
        "if lt(P,0);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("P", 1, 1, vec![-1.0])],
        vec![0x4010000000000000, 0xc020000000000000, 0x4030000000000000],
        limit(56, 29, 32, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 3),
            ("resident_peak_bytes", 56),
            ("work_spent", 29),
            ("payload_spent", 32),
            ("work_bound_credits", 29),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 1),
            ("if_false", 0),
            ("if_true", 1),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "branch_0",
        "if lt(P,0);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("P", 1, 1, vec![0.0])],
        vec![0xc018000000000000, 0x4028000000000000, 0xc038000000000000],
        limit(56, 29, 32, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 3),
            ("resident_peak_bytes", 56),
            ("work_spent", 29),
            ("payload_spent", 32),
            ("work_bound_credits", 29),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 1),
            ("if_false", 1),
            ("if_true", 0),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "branch_1",
        "if lt(P,0);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("P", 1, 1, vec![1.0])],
        vec![0xc018000000000000, 0x4028000000000000, 0xc038000000000000],
        limit(56, 29, 32, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 3),
            ("resident_peak_bytes", 56),
            ("work_spent", 29),
            ("payload_spent", 32),
            ("work_bound_credits", 29),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 1),
            ("if_false", 1),
            ("if_true", 0),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "branch_negzero",
        "if lt(P,0);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("P", 1, 1, vec![-0.0])],
        vec![0xc018000000000000, 0x4028000000000000, 0xc038000000000000],
        limit(56, 29, 32, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 3),
            ("resident_peak_bytes", 56),
            ("work_spent", 29),
            ("payload_spent", 32),
            ("work_bound_credits", 29),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 1),
            ("if_false", 1),
            ("if_true", 0),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "untaken_overflow",
        "if lt(0,1);Y=scale_f64(A,-1);else;Y=scale_f64(A,2);end",
        "Y",
        vec![("A", 1, 1, vec![f64::from_bits(0x7fefffffffffffff)])],
        vec![0xffefffffffffffff],
        limit(16, 9, 8, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 16),
            ("work_spent", 9),
            ("payload_spent", 8),
            ("work_bound_credits", 9),
            ("resident_bound_bytes", 16),
            ("owner_bound_slots", 2),
            ("if_entries", 1),
            ("if_false", 0),
            ("if_true", 1),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 0),
            ("work_credits", 1),
        ],
    );
    fresh_case(
        "empty_allocating_arm",
        "if lt(0,1);Y=scale_f64(A,2);else;Y=scale_f64(A,3);end",
        "Y",
        vec![("A", 0, 3, vec![])],
        vec![],
        limit(0, 1, 0, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 0),
            ("work_spent", 1),
            ("payload_spent", 0),
            ("work_bound_credits", 1),
            ("resident_bound_bytes", 0),
            ("owner_bound_slots", 2),
            ("if_entries", 1),
            ("if_false", 0),
            ("if_true", 1),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 0),
            ("work_credits", 1),
        ],
    );
    fresh_case(
        "same_scalar_twice",
        "if lt(P,P);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("P", 1, 1, vec![-1.0])],
        vec![0xc018000000000000, 0x4028000000000000, 0xc038000000000000],
        limit(56, 30, 32, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 3),
            ("resident_peak_bytes", 56),
            ("work_spent", 30),
            ("payload_spent", 32),
            ("work_bound_credits", 30),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 1),
            ("if_false", 1),
            ("if_true", 0),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 2),
            ("work_credits", 3),
        ],
    );
    fresh_case(
        "literal_only",
        "if lt(-1,0);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.])],
        vec![0x4010000000000000, 0xc020000000000000, 0x4030000000000000],
        limit(48, 25, 24, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 48),
            ("work_spent", 25),
            ("payload_spent", 24),
            ("work_bound_credits", 25),
            ("resident_bound_bytes", 48),
            ("owner_bound_slots", 2),
            ("if_entries", 1),
            ("if_false", 0),
            ("if_true", 1),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 0),
            ("work_credits", 1),
        ],
    );
    fresh_case(
        "loop_0_0",
        "Y=A;repeat(N,0);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![0.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(32, 17, 32, 0),
        &[
            ("kernels_started", 0),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 32),
            ("work_spent", 17),
            ("payload_spent", 32),
            ("work_bound_credits", 17),
            ("resident_bound_bytes", 32),
            ("owner_bound_slots", 2),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "loop_0_1",
        "Y=A;repeat(N,1);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![0.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(56, 30, 32, 0),
        &[
            ("kernels_started", 0),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 32),
            ("work_spent", 17),
            ("payload_spent", 32),
            ("work_bound_credits", 30),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "loop_1_1",
        "Y=A;repeat(N,1);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![1.0])],
        vec![0xc000000000000000, 0x4010000000000000, 0xc020000000000000],
        limit(56, 30, 32, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 3),
            ("resident_peak_bytes", 56),
            ("work_spent", 30),
            ("payload_spent", 32),
            ("work_bound_credits", 30),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 1),
            ("repeat_iterations_started", 1),
            ("scalar_reads", 1),
            ("work_credits", 3),
        ],
    );
    fresh_case(
        "loop_0_8",
        "Y=A;repeat(N,8);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![0.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(80, 121, 32, 0),
        &[
            ("kernels_started", 0),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 32),
            ("work_spent", 17),
            ("payload_spent", 32),
            ("work_bound_credits", 121),
            ("resident_bound_bytes", 80),
            ("owner_bound_slots", 4),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "loop_1_8",
        "Y=A;repeat(N,8);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![1.0])],
        vec![0xc000000000000000, 0x4010000000000000, 0xc020000000000000],
        limit(80, 121, 32, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 3),
            ("resident_peak_bytes", 56),
            ("work_spent", 30),
            ("payload_spent", 32),
            ("work_bound_credits", 121),
            ("resident_bound_bytes", 80),
            ("owner_bound_slots", 4),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 1),
            ("repeat_iterations_started", 1),
            ("scalar_reads", 1),
            ("work_credits", 3),
        ],
    );
    fresh_case(
        "loop_3_8",
        "Y=A;repeat(N,8);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![3.0])],
        vec![0xc000000000000000, 0x4010000000000000, 0xc020000000000000],
        limit(80, 121, 32, 0),
        &[
            ("kernels_started", 3),
            ("accepted_allocations", 5),
            ("resident_peak_bytes", 80),
            ("work_spent", 56),
            ("payload_spent", 32),
            ("work_bound_credits", 121),
            ("resident_bound_bytes", 80),
            ("owner_bound_slots", 4),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 3),
            ("repeat_iterations_started", 3),
            ("scalar_reads", 1),
            ("work_credits", 5),
        ],
    );
    fresh_case(
        "loop_8_8",
        "Y=A;repeat(N,8);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![8.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(80, 121, 32, 0),
        &[
            ("kernels_started", 8),
            ("accepted_allocations", 10),
            ("resident_peak_bytes", 80),
            ("work_spent", 121),
            ("payload_spent", 32),
            ("work_bound_credits", 121),
            ("resident_bound_bytes", 80),
            ("owner_bound_slots", 4),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 8),
            ("repeat_iterations_started", 8),
            ("scalar_reads", 1),
            ("work_credits", 10),
        ],
    );
    fresh_case(
        "loop_10001_10001",
        "Y=A;repeat(N,10001);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![10001.0])],
        vec![0xc000000000000000, 0x4010000000000000, 0xc020000000000000],
        limit(80, 130030, 32, 0),
        &[
            ("kernels_started", 10001),
            ("accepted_allocations", 10003),
            ("resident_peak_bytes", 80),
            ("work_spent", 130030),
            ("payload_spent", 32),
            ("work_bound_credits", 130030),
            ("resident_bound_bytes", 80),
            ("owner_bound_slots", 4),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 10001),
            ("repeat_iterations_started", 10001),
            ("scalar_reads", 1),
            ("work_credits", 10003),
        ],
    );
    fresh_case(
        "loop_10000_10001",
        "Y=A;repeat(N,10001);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![10000.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(80, 130030, 32, 0),
        &[
            ("kernels_started", 10000),
            ("accepted_allocations", 10002),
            ("resident_peak_bytes", 80),
            ("work_spent", 130017),
            ("payload_spent", 32),
            ("work_bound_credits", 130030),
            ("resident_bound_bytes", 80),
            ("owner_bound_slots", 4),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 10000),
            ("repeat_iterations_started", 10000),
            ("scalar_reads", 1),
            ("work_credits", 10002),
        ],
    );
    fresh_case(
        "huge_max_9007199254740993",
        "Y=A;repeat(N,9007199254740993);Y=A;end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![0.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(56, 9007199254741010, 32, 0),
        &[
            ("kernels_started", 0),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 32),
            ("work_spent", 17),
            ("payload_spent", 32),
            ("work_bound_credits", 9007199254741010),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "huge_max_18446744073709551615",
        "Y=A;repeat(N,18446744073709551615);Y=A;end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![0.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(56, 18446744073709551632, 32, 0),
        &[
            ("kernels_started", 0),
            ("accepted_allocations", 2),
            ("resident_peak_bytes", 32),
            ("work_spent", 17),
            ("payload_spent", 32),
            ("work_bound_credits", 18446744073709551632),
            ("resident_bound_bytes", 56),
            ("owner_bound_slots", 3),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "branch_phi",
        "if lt(P,0);Y=A;else;Y=B;end;Z=scale_f64(Y,2)",
        "Z",
        vec![
            ("A", 1, 3, vec![2., -4., 8.]),
            ("B", 1, 3, vec![2., -4., 8.]),
            ("P", 1, 1, vec![-1.0]),
        ],
        vec![0x4010000000000000, 0xc020000000000000, 0x4030000000000000],
        limit(104, 38, 56, 0),
        &[
            ("kernels_started", 1),
            ("accepted_allocations", 4),
            ("resident_peak_bytes", 80),
            ("work_spent", 38),
            ("payload_spent", 56),
            ("work_bound_credits", 38),
            ("resident_bound_bytes", 104),
            ("owner_bound_slots", 5),
            ("if_entries", 1),
            ("if_false", 0),
            ("if_true", 1),
            ("repeat_entries", 0),
            ("repeat_iterations_completed", 0),
            ("repeat_iterations_started", 0),
            ("scalar_reads", 1),
            ("work_credits", 2),
        ],
    );
    fresh_case(
        "nested_repeat_if",
        "Y=A;repeat(N,3);if lt(P,0);Y=scale_f64(Y,-1);else;Y=scale_f64(Y,1);end;end",
        "Y",
        vec![
            ("A", 1, 3, vec![2., -4., 8.]),
            ("N", 1, 1, vec![2.0]),
            ("P", 1, 1, vec![-1.0]),
        ],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(88, 65, 40, 0),
        &[
            ("kernels_started", 2),
            ("accepted_allocations", 5),
            ("resident_peak_bytes", 88),
            ("work_spent", 50),
            ("payload_spent", 40),
            ("work_bound_credits", 65),
            ("resident_bound_bytes", 88),
            ("owner_bound_slots", 5),
            ("if_entries", 2),
            ("if_false", 0),
            ("if_true", 2),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 2),
            ("repeat_iterations_started", 2),
            ("scalar_reads", 3),
            ("work_credits", 8),
        ],
    );
    fresh_case(
        "loop_two_scale_leaf",
        "Y=A;repeat(N,4);Y=scale_f64(Y,-1);Y=scale_f64(Y,-1);end",
        "Y",
        vec![("A", 1, 3, vec![2., -4., 8.]), ("N", 1, 1, vec![4.0])],
        vec![0x4000000000000000, 0xc010000000000000, 0x4020000000000000],
        limit(104, 117, 32, 0),
        &[
            ("kernels_started", 8),
            ("accepted_allocations", 10),
            ("resident_peak_bytes", 104),
            ("work_spent", 117),
            ("payload_spent", 32),
            ("work_bound_credits", 117),
            ("resident_bound_bytes", 104),
            ("owner_bound_slots", 5),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 4),
            ("repeat_iterations_started", 4),
            ("scalar_reads", 1),
            ("work_credits", 6),
        ],
    );
    fresh_case(
        "large_3_iterations",
        "Y=A;repeat(N,3);Y=scale_f64(Y,-1);end",
        "Y",
        vec![
            (
                "A",
                1,
                100003,
                (0..100003)
                    .map(|i| f64::from(i % 31 - 15) / 8.)
                    .collect::<Vec<_>>(),
            ),
            ("N", 1, 1, vec![3.0]),
        ],
        (0..100003)
            .map(|i| (-(f64::from(i % 31 - 15) / 8.)).to_bits())
            .collect::<Vec<_>>(),
        limit(2400080, 1600056, 800032, 0),
        &[
            ("kernels_started", 3),
            ("accepted_allocations", 5),
            ("resident_peak_bytes", 2400080),
            ("work_spent", 1600056),
            ("payload_spent", 800032),
            ("work_bound_credits", 1600056),
            ("resident_bound_bytes", 2400080),
            ("owner_bound_slots", 4),
            ("if_entries", 0),
            ("if_false", 0),
            ("if_true", 0),
            ("repeat_entries", 1),
            ("repeat_iterations_completed", 3),
            ("repeat_iterations_started", 3),
            ("scalar_reads", 1),
            ("work_credits", 5),
        ],
    );
}
#[test]
fn c1_resource_r_invalid_count_paid_before_refusal() {
    let cases = [
        (0xbff0000000000000, 8),
        (0x3fe0000000000000, 8),
        (0x4022000000000000, 8),
        (0x43f0000000000000, 1),
        (0x4340000000000001, 1),
        (0x43efffffffffffff, 1),
    ];
    for (raw, max) in cases {
        let d = Dir::new();
        let mut s = setup(
            &d,
            &[2., -4., 8.],
            f64::from_bits(raw),
            "A",
            limit(80, 1000, 32, 0),
            4,
            1_000_000,
        );
        let before = snapshot(&s);
        let source = format!("Y=A;repeat(N,{max});Y=scale_f64(Y,-1);end");
        let e = s.submit(&source, &AtomicBool::new(false)).unwrap_err();
        assert_eq!(
            (e.code, e.kernels_started, e.raw_bits, e.start, e.end),
            ("R_CONTROL_COUNT", 0, Some(raw), 11, 12)
        );
        let a = snapshot(&s);
        assert_eq!(
            (
                a.work_spent - before.work_spent,
                a.accepted_allocations - before.accepted_allocations,
                a.committed_bytes,
                a.live_owners
            ),
            (2, 0, 32, 2)
        );
        assert!(!s.session.bindings.contains_key("Y"));
        clean(&s);
    }
}

#[test]
fn c1_resource_r_metadata_token_boundary_and_alias() {
    let l = limit(80, 10000, 24, 0);
    let ctx = context_price(l, 4, 3);
    let d = Dir::new();
    let p = d.path("a");
    dense(&p, 1, 3, &[2., -4., 8.]);
    let mut s = NativeReplSession::new(
        l,
        4,
        ctx + 2142464,
        8192,
        &[("A", &p)],
        &AtomicBool::new(false),
    )
    .unwrap();
    let base = "\nA=scale_f64(A,-2)";
    let q = format!("%{}{base}", "x".repeat(8192 - base.len() - 1));
    let t = record(&mut s, &q);
    assert_eq!(value(&t, "program_metadata_bytes"), 2142464);
    assert_eq!(value(&t, "operation_work_spent"), 12);
    let before = snapshot(&s);
    let old = owner(&s, "A");
    let events = Arc::new(Mutex::new(Vec::new()));
    let a = Arc::clone(&events);
    set_probe(Some(Box::new(move |event, _, _| {
        a.lock().unwrap().push(event)
    })));
    let g = Guards;
    assert_eq!(
        s.submit(&format!("%x{}", &q[1..]), &AtomicBool::new(false))
            .unwrap_err()
            .code,
        "R_NATIVE_METADATA_LIMIT"
    );
    assert_eq!(snapshot(&s), before);
    assert_eq!(owner(&s, "A"), old);
    assert!(
        !events
            .lock()
            .unwrap()
            .contains(&SessionEvent::BeforeRequestJob)
    );
    drop(g);
    let t = record(&mut s, &q);
    assert_eq!(value(&t, "program_metadata_bytes"), 2142464);
    assert_ne!(owner(&s, "A"), old);
    clean(&s);
}
#[test]
fn c1_resource_r_fresh_exact_metadata_before_data() {
    let d = Dir::new();
    let a = d.path("a");
    let p = d.path("p");
    dense(&a, 1, 3, &[2., -4., 8.]);
    dense(&p, 1, 1, &[-1.]);
    for (source, price, owners, work, ram, bytes, named) in [
        ("Y=scale_f64(A,-2)", 40209, 2, 24, 48, 24, false),
        (
            "if lt(P,0);Y=scale_f64(A,2);else;Y=scale_f64(A,-3);end",
            137270,
            3,
            29,
            56,
            32,
            true,
        ),
    ] {
        let mut inputs = vec![("A", a.as_path())];
        if named {
            inputs.push(("P", p.as_path()));
        }
        let l = limit(ram, work, bytes, 0);
        let ctx = context_price(l, owners, 2);
        let m = ctx + price;
        let r = super::super::run_named(
            source,
            Some("Y"),
            &inputs,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            m,
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(value(&r, "program_metadata_bytes"), u128::from(price));
        assert_eq!(value(&r, "effective_metadata_bytes"), u128::from(m));
        dense(&a, 1, 3, &[f64::NAN, -4., 8.]);
        let e = super::super::run_named(
            source,
            Some("Y"),
            &inputs,
            None,
            NativeOutputFormatV1::NvDense1,
            l,
            m - 1,
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert_eq!(e.code, "R_NATIVE_METADATA_LIMIT");
        assert_eq!(e.kernels_started, 0);
        dense(&a, 1, 3, &[2., -4., 8.]);
    }
}
