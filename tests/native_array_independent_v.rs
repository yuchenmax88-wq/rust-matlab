//! Native N-D affine views and materialization, independent coordinate oracle.
use ruat::resource_context_v1::ledger_v1::*;
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1};
use ruat::runtime_experimental::host::native_array_v1::*;
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
static YES: AtomicBool = AtomicBool::new(true);
enum Op {
    Permute(&'static [usize]),
    Slice(usize, u64, u64, i64),
    Broadcast(&'static [u64]),
    Reshape(&'static [u64]),
}
struct Step {
    shape: &'static [u64],
    strides: &'static [i64],
    offset: u64,
    words: &'static [u64],
}
struct Case {
    label: &'static str,
    base_shape: &'static [u64],
    base_words: &'static [u64],
    ops: &'static [Op],
    steps: &'static [Step],
}
const CASES: &[Case] = include!("fixtures/native-array-v1/table.rs");
fn limits(r: u64, w: u128, workers: u32) -> ResourceLimitsV1 {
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
        ResourceRequestV1::ExplicitV1(limits(32 << 20, 100_000_000, 2)),
        LedgerSlotsV1 {
            jobs: 2,
            owners: 10,
            reservations: 4,
            pins: 20,
            metadata_bytes: u64::MAX,
        },
        &NO,
    )
    .unwrap()
}
fn coords(mut q: u64, shape: &[u64]) -> Vec<u64> {
    shape
        .iter()
        .map(|&axis| {
            let v = q % axis;
            q /= axis;
            v
        })
        .collect()
}
fn canonical(shape: &[u64]) -> Vec<i64> {
    if shape.contains(&0) {
        return vec![0; shape.len()];
    }
    let mut n = 1i64;
    shape
        .iter()
        .map(|&v| {
            let old = n;
            n *= v as i64;
            old
        })
        .collect()
}
fn apply(h: &NativeArrayHandleV1, op: &Op) -> NativeArrayHandleV1 {
    match op {
        Op::Permute(v) => h.permute(v),
        Op::Slice(a, s, n, d) => h.slice(*a, *s, *n, *d),
        Op::Broadcast(v) => h.broadcast_to(v),
        Op::Reshape(v) => h.reshape(v),
    }
    .unwrap()
}
fn check_desc(h: &NativeArrayHandleV1, s: &Step, owner: ResourceOwnerIdV1, bytes: u64) {
    let d = h.descriptor();
    let rank = s.shape.len();
    assert_eq!(usize::from(d.rank), rank);
    assert_eq!(&d.axes[..rank], s.shape);
    assert_eq!(&d.strides[..rank], s.strides);
    assert!(d.axes[rank..].iter().all(|v| *v == 0));
    assert!(d.strides[rank..].iter().all(|v| *v == 0));
    assert_eq!(d.offset, s.offset);
    assert_eq!(d.logical_elements, s.words.len() as u64);
    assert_eq!(d.owner, owner);
    assert_eq!(d.backing_bytes, bytes);
}
#[test]
fn independent_affine_carrier() {
    for c in CASES {
        let ctx = context();
        let j = ctx.open_job(limits(32 << 20, 100_000_000, 1), &NO).unwrap();
        let input: Vec<_> = c.base_words.iter().copied().map(f64::from_bits).collect();
        let (backing, _) = j.import_f64(&input, &NO).unwrap();
        let owner = backing.owner_id();
        let bytes = backing.capacity_bytes();
        let mut h = NativeArrayHandleV1::from_pinned(c.base_shape, &backing).unwrap();
        for (i, s) in c.steps.iter().enumerate() {
            if i > 0 {
                h = apply(&h, &c.ops[i - 1]);
            }
            check_desc(&h, s, owner, bytes);
            assert!(matches!(
                h.word_at(&[]),
                Err(NativeArrayErrorV1::Layout(
                    NativeArrayLayoutCodeV1::Unpinned
                ))
            ));
            let pin = h.pin(&j, &NO).unwrap();
            assert_eq!(pin.descriptor(), h.descriptor());
            for (q, &w) in s.words.iter().enumerate() {
                assert_eq!(
                    pin.word_at(&coords(q as u64, s.shape)).unwrap(),
                    w,
                    "{} step{i} q{q}",
                    c.label
                );
            }
            assert!(matches!(
                pin.word_at(&vec![0; s.shape.len() + 1]),
                Err(NativeArrayErrorV1::Layout(NativeArrayLayoutCodeV1::Index))
            ));
            if s.words.is_empty() {
                assert!(matches!(
                    pin.word_at(&vec![0; s.shape.len()]),
                    Err(NativeArrayErrorV1::Layout(NativeArrayLayoutCodeV1::Index))
                ));
            }
            let before = ctx.snapshot().unwrap();
            let (out, r) = pin.materialize(&j, &NO).unwrap();
            let n = s.words.len() as u64;
            let w = u128::from(n) * (s.shape.len() as u128 + 2);
            assert_ne!(r.owner, owner);
            assert_eq!(r.logical_elements, n);
            assert_eq!(r.completed, n);
            assert_eq!(r.requested_bytes, 8 * n);
            assert_eq!(r.actual_capacity_bytes, out.descriptor().backing_bytes);
            assert!(r.actual_capacity_bytes >= 8 * n);
            assert_eq!(r.work.authorized, w);
            assert_eq!(r.work.prepaid, w);
            assert_eq!(r.work.unused, 0);
            let canonical_strides = canonical(s.shape);
            let d = out.descriptor();
            assert_eq!(&d.axes[..s.shape.len()], s.shape);
            assert_eq!(&d.strides[..s.shape.len()], canonical_strides);
            assert_eq!(d.offset, 0);
            assert_eq!(d.owner, r.owner);
            let p2 = out.pin(&j, &NO).unwrap();
            for (q, &v) in s.words.iter().enumerate() {
                assert_eq!(p2.word_at(&coords(q as u64, s.shape)).unwrap(), v);
            }
            drop(p2);
            drop(out);
            let after = ctx.snapshot().unwrap();
            assert_eq!(after.committed_bytes, before.committed_bytes);
            assert_eq!(after.live_owners, before.live_owners);
            assert_eq!(after.live_pin_slots, before.live_pin_slots);
            drop(pin);
            println!(
                "ND {} step={} rank={} logical={} work={}",
                c.label,
                i,
                s.shape.len(),
                n,
                w
            );
        }
        assert_eq!(
            backing
                .as_slice()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            c.base_words
        );
        drop(h);
        drop(backing);
        drop(j);
        assert_eq!(ctx.snapshot().unwrap().committed_bytes, 0);
        assert_eq!(ctx.snapshot().unwrap().live_owners, 0);
    }
}
fn is_layout<T>(r: Result<T, NativeArrayErrorV1>, code: NativeArrayLayoutCodeV1) {
    assert!(matches!(r,Err(NativeArrayErrorV1::Layout(c))if c==code));
}
#[test]
fn nd_layout_authority_and_resource() {
    let ctx = context();
    let j = ctx.open_job(limits(32 << 20, 1_000_000, 1), &NO).unwrap();
    let (a, _) = j.import_f64(&[1., 2., 3., 4., 5., 6.], &NO).unwrap();
    let h = NativeArrayHandleV1::from_pinned(&[2, 3], &a).unwrap();
    use NativeArrayLayoutCodeV1 as L;
    is_layout(NativeArrayHandleV1::from_pinned(&[1; 9], &a), L::Rank);
    is_layout(
        NativeArrayHandleV1::from_pinned(&[u64::MAX, 2], &a),
        L::ShapeOverflow,
    );
    is_layout(NativeArrayHandleV1::from_pinned(&[2, 4], &a), L::Length);
    is_layout(h.permute(&[1]), L::Permutation);
    is_layout(h.permute(&[0, 0]), L::Permutation);
    is_layout(h.permute(&[0, 2]), L::Permutation);
    is_layout(h.slice(2, 0, 1, 1), L::Slice);
    is_layout(h.slice(0, 0, 1, 0), L::Slice);
    is_layout(h.slice(0, 0, 2, -1), L::Slice);
    is_layout(h.slice(0, 2, 1, 1), L::Slice);
    is_layout(h.slice(1, 0, 1, i64::MIN), L::Overflow);
    let expanded = h.broadcast_to(&[2, 3, 2]).unwrap();
    assert_eq!(expanded.descriptor().axes[..3], [2, 3, 2]);
    assert_eq!(expanded.descriptor().strides[..3], [1, 2, 0]);
    assert!(expanded.same_backing(&h));
    is_layout(h.broadcast_to(&[2]), L::Broadcast);
    is_layout(h.broadcast_to(&[3, 3]), L::Broadcast);
    is_layout(h.reshape(&[7]), L::Reshape);
    is_layout(h.permute(&[1, 0]).unwrap().reshape(&[6]), L::Reshape);
    let d = h.as_dense().unwrap();
    let aa = d.as_array();
    assert_eq!(aa.descriptor(), h.descriptor());
    assert_eq!(d.descriptor().owner, a.owner_id());
    is_layout(h.permute(&[1, 0]).unwrap().as_dense(), L::Layout);
    let p = h.pin(&j, &NO).unwrap();
    is_layout(p.word_at(&[2, 0]), L::Index);
    is_layout(p.word_at(&[0, 3]), L::Index);
    let j2 = ctx.open_job(limits(32 << 20, 1_000_000, 1), &NO).unwrap();
    match p.materialize(&j2, &NO) {
        Err(NativeArrayErrorV1::Materialize(e)) => {
            assert_eq!(e.kind, NativeArrayMaterializeKindV1::WrongJob);
            assert_eq!(e.phase, NativeArrayMaterializePhaseV1::Entry);
            assert_eq!(e.completed, 0);
            assert_eq!(e.requested_bytes, None);
        }
        _ => panic!("pinned wrong job accepted"),
    }
    let c2 = context();
    let f = c2.open_job(limits(32 << 20, 1_000_000, 1), &NO).unwrap();
    match p.materialize(&f, &NO) {
        Err(NativeArrayErrorV1::Materialize(e)) => {
            assert_eq!(e.kind, NativeArrayMaterializeKindV1::ForeignContext)
        }
        _ => panic!("foreign accepted"),
    }
    match p.materialize(&j, &YES) {
        Err(NativeArrayErrorV1::Materialize(e)) => assert!(
            matches!(e.kind,NativeArrayMaterializeKindV1::Ledger(err)if err.code==ResourceLedgerCodeV1::Cancelled)
        ),
        _ => panic!("cancelled accepted"),
    }
    let (scalar, _) = j.import_f64(&[3.5], &NO).unwrap();
    let big = NativeArrayHandleV1::from_pinned(&[1], &scalar)
        .unwrap()
        .broadcast_to(&[u64::MAX])
        .unwrap();
    let bp = big.pin(&j, &NO).unwrap();
    assert_eq!(bp.word_at(&[u64::MAX - 1]).unwrap(), 3.5f64.to_bits());
    match bp.materialize(&j, &NO) {
        Err(NativeArrayErrorV1::Materialize(e)) => {
            assert_eq!(e.kind, NativeArrayMaterializeKindV1::Representation);
            assert_eq!(e.phase, NativeArrayMaterializePhaseV1::Admission);
            assert_eq!(e.requested_bytes, None);
        }
        _ => panic!("unaddressable materialization accepted"),
    }
    let (empty, _) = j.import_f64(&[], &NO).unwrap();
    let e = NativeArrayHandleV1::from_pinned(&[u64::MAX, 0, u64::MAX], &empty).unwrap();
    assert_eq!(e.descriptor().logical_elements, 0);
    assert_eq!(e.descriptor().strides, [0; 8]);
    drop(e);
    drop(empty);
    drop(bp);
    drop(big);
    drop(scalar);
    drop(p);
    drop(d);
    drop(aa);
    drop(a);
    drop(j);
    drop(j2);
    for (res, w, code) in [
        (96, 23, ResourceLedgerCodeV1::WorkLimit),
        (95, 24, ResourceLedgerCodeV1::ResidentLimit),
    ] {
        let j = ctx.open_job(limits(res, w, 1), &NO).unwrap();
        let p = h.pin(&j, &NO).unwrap();
        let before = ctx.snapshot().unwrap();
        match p.materialize(&j, &NO) {
            Err(NativeArrayErrorV1::Materialize(e)) => {
                assert!(
                    matches!(e.kind,NativeArrayMaterializeKindV1::Ledger(err)if err.code==code)
                );
                assert_eq!(e.phase, NativeArrayMaterializePhaseV1::Admission);
                assert_eq!(e.requested_bytes, Some(48));
                assert_eq!(e.actual_capacity_bytes, None);
                assert_eq!(e.completed, 0);
                assert_eq!(e.work.authorized, 0);
                assert_eq!(e.work.prepaid, 0);
                assert_eq!(e.span, None);
            }
            _ => panic!("one-short materialized"),
        };
        assert_eq!(ctx.snapshot().unwrap(), before);
    }
    let j = ctx.open_job(limits(96, 24, 1), &NO).unwrap();
    let (out, r) = h.materialize(&j, &NO).unwrap();
    assert_ne!(out.descriptor().owner, h.descriptor().owner);
    assert_eq!(r.work.prepaid, 24);
}
#[test]
fn actual_rank3_affine_large() {
    let n = 100_003u64;
    let ctx = context();
    let j = ctx.open_job(limits(32 << 20, 100_000_000, 1), &NO).unwrap();
    let value = |i: u64| ((i % 31) as f64 - 15.) / 2.;
    let a = (0..2 * n).map(value).collect::<Vec<_>>();
    let (native, _) = j.import_f64(&a, &NO).unwrap();
    let h = NativeArrayHandleV1::from_pinned(&[n, 2, 1], &native)
        .unwrap()
        .slice(0, n - 1, n, -1)
        .unwrap()
        .permute(&[1, 0, 2])
        .unwrap()
        .broadcast_to(&[2, n, 2])
        .unwrap();
    let d = h.descriptor();
    assert_eq!(&d.strides[..3], &[n as i64, -1, 0]);
    assert_eq!(d.offset, n - 1);
    assert_eq!(d.logical_elements, 4 * n);
    assert_eq!(d.owner, native.owner_id());
    let (m, r) = h.materialize(&j, &NO).unwrap();
    assert_eq!(r.logical_elements, 4 * n);
    assert_eq!(r.work.prepaid, u128::from(20 * n));
    let p = m.pin(&j, &NO).unwrap();
    for k in 0..2 {
        for i in 0..n {
            for c in 0..2 {
                let want = value(c * n + (n - 1 - i));
                assert_eq!(p.word_at(&[c, i, k]).unwrap(), want.to_bits());
            }
        }
    }
    assert!(
        native
            .as_slice()
            .iter()
            .enumerate()
            .all(|(i, v)| v.to_bits() == value(i as u64).to_bits())
    );
    println!(
        "ND_LARGE shape=2x{n}x2 logical={} source_bytes={} output_bytes={} work={}",
        4 * n,
        native.capacity_bytes(),
        r.actual_capacity_bytes,
        r.work.prepaid
    );
}
