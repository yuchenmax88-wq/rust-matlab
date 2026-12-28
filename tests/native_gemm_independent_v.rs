//! Independent public native GEMM numerical and ownership tests.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
enum Expected {
    Good(&'static [u64]),
    NonFinite(u64, u64, u64, u64),
}
struct Case {
    label: &'static str,
    m: u64,
    k: u64,
    n: u64,
    a: &'static [u64],
    b: &'static [u64],
    w: u128,
    expected: Expected,
}
const CASES: &[Case] = include!("fixtures/native-gemm-v1/table.rs");
fn l(r: u64, w: u128, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 32 << 20,
        disk_bytes: 0,
        workers,
    }
}
fn context() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(l(32 << 20, 100_000_000, 2)),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 8,
            reservations: 4,
            pins: 12,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn words(xs: &[f64], want: &[u64]) {
    assert_eq!(xs.len(), want.len());
    for (i, (a, b)) in xs.iter().zip(want).enumerate() {
        assert_eq!(a.to_bits(), *b, "word {i}");
    }
}
fn f64s(xs: &[u64]) -> Vec<f64> {
    xs.iter().copied().map(f64::from_bits).collect()
}
#[test]
fn independent_fraction_gemm() {
    for c in CASES {
        let ctx = context();
        let j = ctx.open_job(l(32 << 20, 100_000_000, 1), &NO).unwrap();
        let (a, _) = j.import_f64(&f64s(c.a), &NO).unwrap();
        let (b, _) = j.import_f64(&f64s(c.b), &NO).unwrap();
        let before = ctx.snapshot().unwrap();
        let result = j.gemm_f64(&a, [c.m, c.k], &b, [c.k, c.n], &NO);
        match (&c.expected, result) {
            (Expected::Good(want), Ok((out, r))) => {
                words(out.as_slice(), want);
                assert_eq!(r.shape, [c.m, c.n]);
                assert_eq!(r.inner, c.k);
                assert_eq!(r.owner, out.owner_id());
                assert_ne!(r.owner, a.owner_id());
                assert_ne!(r.owner, b.owner_id());
                assert_eq!(r.requested_bytes, 8 * c.m * c.n);
                assert_eq!(r.actual_capacity_bytes, out.capacity_bytes());
                assert!(r.actual_capacity_bytes >= r.requested_bytes);
                assert_eq!(r.work.authorized, c.w);
                assert_eq!(r.work.prepaid, c.w);
                assert_eq!(r.work.unused, 0);
                assert_eq!(
                    r.completed,
                    [
                        u128::from(c.m * c.k),
                        u128::from(c.k * c.n),
                        u128::from(c.m * c.n),
                        u128::from(c.m * c.k * c.n),
                        u128::from(c.m * c.n)
                    ]
                );
                let mut after = before;
                after.committed_bytes += r.actual_capacity_bytes;
                after.live_owners += 1;
                after.live_pin_slots += 1;
                after.peak_resident_bytes = after.peak_resident_bytes.max(after.committed_bytes);
                after.allocator_attempts += 1;
                after.allocator_returns += 1;
                after.accepted_allocations += 1;
                after.work_spent += r.work.prepaid;
                assert_eq!(ctx.snapshot().unwrap(), after, "{}", c.label);
                println!("GEMM {} {} {}", c.label, want.len(), r.work.authorized);
                drop(out);
                after.committed_bytes -= r.actual_capacity_bytes;
                after.live_owners -= 1;
                after.live_pin_slots -= 1;
                assert_eq!(ctx.snapshot().unwrap(), after);
            }
            (Expected::NonFinite(offset, row, col, raw), Err(e)) => {
                assert_eq!(format!("{:?}", e.phase), "Core(Finalize)");
                match e.kind {
                    NativeGemmErrorKindV1::Kernel(GemmCoreRejectV1::NonFinite {
                        phase,
                        offset: o,
                        row: r,
                        col: l,
                        raw_word,
                    }) => {
                        assert_eq!(format!("{phase:?}"), "Finalize");
                        assert_eq!(
                            (o as u64, r as u64, l as u64, raw_word),
                            (*offset, *row, *col, *raw)
                        );
                    }
                    other => panic!("{}: {other:?}", c.label),
                }
                let after = ctx.snapshot().unwrap();
                assert_eq!(after.committed_bytes, before.committed_bytes);
                assert_eq!(after.live_owners, before.live_owners);
                assert_eq!(after.live_pin_slots, before.live_pin_slots);
                println!(
                    "NONFINITE {} {} {} {} {:016x}",
                    c.label, offset, row, col, raw
                );
            }
            (_, Err(e)) => panic!("{}: {e:?}", c.label),
            (_, Ok(_)) => panic!("{}: unexpected success", c.label),
        }
        words(a.as_slice(), c.a);
        words(b.as_slice(), c.b);
        drop(b);
        drop(a);
        drop(j);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
    }
}
#[test]
fn native_gemm_extent_authority_and_caps() {
    let ctx = context();
    let j = ctx.open_job(l(32 << 20, 1_000_000, 1), &NO).unwrap();
    let (a, _) = j.import_f64(&[1., 2., 3., 4.], &NO).unwrap();
    let (t, _) = j.import_f64(&[2., 0., 0., 2.], &NO).unwrap();
    let before = ctx.snapshot().unwrap();
    for (shape, bshape, kind, operand, need, cap) in [
        ([0, 4], [4, 1], "Shape", None, None, None),
        ([2, 2], [1, 4], "Shape", None, None, None),
        ([1, 3], [3, 1], "Length", Some("Left"), Some(3), Some(4)),
        ([2, 2], [2, 1], "Length", Some("Right"), Some(2), Some(4)),
        (
            [u64::MAX, 1],
            [1, 4],
            "Representation",
            Some("Left"),
            Some(u128::from(u64::MAX)),
            Some((isize::MAX as u128 / 8).min(u128::from(u64::MAX / 8))),
        ),
    ] {
        let e = j
            .gemm_f64(&a, shape, &t, bshape, &NO)
            .err()
            .expect("refusal");
        assert_eq!(format!("{:?}", e.kind), kind);
        assert_eq!(format!("{:?}", e.phase), "Admission");
        assert_eq!(e.operand.map(|v| format!("{v:?}")).as_deref(), operand);
        assert_eq!((e.need, e.cap), (need, cap));
        assert!(e.requested_bytes.is_none() && e.actual_capacity_bytes.is_none());
        assert_eq!(e.completed, [0; 5]);
        assert_eq!(e.work.authorized, 0);
        assert_eq!(ctx.snapshot().unwrap(), before);
    }
    let e = j.gemm_f64(&a, [2, 2], &t, [2, 2], &YES).err().unwrap();
    assert!(
        matches!(e.kind,NativeGemmErrorKindV1::Ledger(e) if e.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(format!("{:?}", e.phase), "Entry");
    assert_eq!(e.operand, None);
    let j2 = ctx.open_job(l(32 << 20, 10_000, 1), &NO).unwrap();
    let (b, _) = j2.import_f64(&[1., 0., 0., 1.], &NO).unwrap();
    let e = j.gemm_f64(&a, [2, 2], &b, [2, 2], &NO).err().unwrap();
    assert!(matches!(e.kind, NativeGemmErrorKindV1::WrongJob));
    assert_eq!(format!("{:?}", e.operand), "Some(Right)");
    let foreign = context();
    let fj = foreign.open_job(l(32 << 20, 10_000, 1), &NO).unwrap();
    let (f, _) = fj.import_f64(&[1., 0., 0., 1.], &NO).unwrap();
    let e = j.gemm_f64(&f, [2, 2], &a, [2, 2], &NO).err().unwrap();
    assert!(matches!(e.kind, NativeGemmErrorKindV1::ForeignContext));
    assert_eq!(format!("{:?}", e.operand), "Some(Left)");
    drop(b);
    drop(j2);
    let (o, r) = j.gemm_f64(&a, [2, 2], &a, [2, 2], &NO).unwrap();
    assert_eq!(o.as_slice(), [7., 10., 15., 22.]);
    assert_eq!(r.work.authorized, 32);
    drop(o);
    let at = a.share();
    let tt = t.share();
    drop(a);
    drop(t);
    drop(j);
    for (resident, work, code) in [
        (96, 31, ResourceLedgerCodeV1::WorkLimit),
        (95, 32, ResourceLedgerCodeV1::ResidentLimit),
    ] {
        let j = ctx.open_job(l(resident, work, 1), &NO).unwrap();
        let (a, b) = (j.pin_f64(&at, &NO).unwrap(), j.pin_f64(&tt, &NO).unwrap());
        let before = ctx.snapshot().unwrap();
        let e = j.gemm_f64(&a, [2, 2], &b, [2, 2], &NO).err().unwrap();
        assert!(matches!(e.kind,NativeGemmErrorKindV1::Ledger(e) if e.code==code));
        assert_eq!(e.requested_bytes, Some(32));
        assert_eq!(e.actual_capacity_bytes, None);
        assert_eq!(e.completed, [0; 5]);
        assert_eq!(e.work.authorized, 0);
        assert_eq!(ctx.snapshot().unwrap(), before);
    }
    let j = ctx.open_job(l(96, 32, 1), &NO).unwrap();
    let (a, b) = (j.pin_f64(&at, &NO).unwrap(), j.pin_f64(&tt, &NO).unwrap());
    let (o, r) = j.gemm_f64(&a, [2, 2], &b, [2, 2], &NO).unwrap();
    assert_eq!(o.as_slice(), [2., 4., 6., 8.]);
    assert_eq!(r.work.prepaid, 32);
}
#[test]
fn actual_large_nonconstant_rectangular_gemm() {
    // Formula independent of kernel: B columns [2,-3,1] and [-1,1,2].
    // Every operand and result is a small exact integer.
    let m = 100_003u64;
    let mut av = Vec::with_capacity((3 * m) as usize);
    for i in 0..m {
        av.push((i % 11) as f64 - 5.);
    }
    for i in 0..m {
        av.push((i % 7) as f64 - 3.);
    }
    for i in 0..m {
        av.push((i % 13) as f64 - 6.);
    }
    let ctx = context();
    let j = ctx.open_job(l(32 << 20, 100_000_000, 1), &NO).unwrap();
    let (a, _) = j.import_f64(&av, &NO).unwrap();
    let (b, _) = j.import_f64(&[2., -3., 1., -1., 1., 2.], &NO).unwrap();
    drop(av);
    let (o, r) = j.gemm_f64(&a, [m, 3], &b, [3, 2], &NO).unwrap();
    assert_eq!(r.shape, [m, 2]);
    assert_eq!(r.work.authorized, 19 * u128::from(m) + 6);
    assert_eq!(
        r.completed,
        [
            3 * u128::from(m),
            6,
            2 * u128::from(m),
            6 * u128::from(m),
            2 * u128::from(m)
        ]
    );
    let mut energy = 0i128;
    for i in 0..m {
        let (x, y, z) = ((i % 11) as i64 - 5, (i % 7) as i64 - 3, (i % 13) as i64 - 6);
        for (col, v) in [(0, 2 * x - 3 * y + z), (1, -x + y + 2 * z)] {
            let got = o.as_slice()[(col * m + i) as usize];
            assert_eq!(got.to_bits(), (v as f64).to_bits());
            energy += i128::from(v * v);
        }
    }
    assert_eq!(energy, 16_000_740);
    assert_eq!(r.work.prepaid, r.work.authorized);
    assert_eq!(r.work.unused, 0);
    println!(
        "GEMM large {} actual_capacity={} energy={}",
        2 * m,
        r.actual_capacity_bytes,
        energy
    );
    drop(o);
    drop(a);
    drop(b);
    drop(j);
    assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
}
