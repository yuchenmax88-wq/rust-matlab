//! Authentic private G0 and gauge proof, frozen independently before product.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
type S = NativeMnaVoltageGaugeStageV1;
type R = NativeMnaVoltageGaugeRoleV1;
type Cause = NativeMnaVoltageGaugeCauseV1;
type Site = NativeMnaVoltageGaugeSiteV1;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
fn lim() -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: 4 << 20,
        work_credits: 10_000_000,
        payload_bytes: 2 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn make() -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(lim()),
        LedgerSlotsV1 {
            jobs: 1,
            owners: 64,
            pins: 96,
            reservations: 32,
            metadata_bytes: 1_000_000,
        },
        &NO,
    )
    .unwrap()
}
fn clean(b: ResourceContextSnapshotV1, a: ResourceContextSnapshotV1) {
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations,
            a.payload_spent,
            a.active_jobs
        ),
        (
            b.committed_bytes,
            b.pending_bytes,
            b.live_owners,
            b.live_pin_slots,
            b.live_reservations,
            b.payload_spent,
            b.active_jobs
        )
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
fn chain(n: u64) -> (Vec<u64>, Vec<f64>) {
    let mut r = Vec::new();
    for i in 0..n {
        r.extend([10, i, i + 1, X, X]);
    }
    (r, vec![1.; n as usize])
}
#[test]
fn n5b1b1_r_actual_zero_source_paid_and_noop_probes() {
    for bits in [0u64, (-0f64).to_bits()] {
        let c = make();
        let j = c.open_job(lim(), &NO).unwrap();
        let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
        let p = j.import_f64(&[f64::from_bits(bits)], &NO).unwrap().0;
        let x = j.import_f64(&[f64::MAX, -f64::MAX], &NO).unwrap().0;
        let seen = Rc::new(Cell::new((0u64, 0u64, 0u64)));
        let d = seen.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| match pt {
                TestPoint::MnaSourceParameterRead {
                    record: 0,
                    ordinal: 0,
                    offset: 0,
                    raw_word,
                } => {
                    assert_eq!(raw_word, bits);
                    let (a, b, c) = d.get();
                    d.set((a + 1, b, c));
                }
                TestPoint::MnaEvaluationOpenConductanceNoOp { record, raw_bits } => {
                    assert_eq!((record, raw_bits), (0, bits));
                    let (a, b, c) = d.get();
                    d.set((a, b + 1, c));
                }
                TestPoint::MnaPhysicalOpenConductanceNoOp { record, raw_bits } => {
                    assert_eq!((record, raw_bits), (0, bits));
                    let (a, b, c) = d.get();
                    d.set((a, b, c + 1));
                }
                _ => {}
            }))
        });
        let b = c.snapshot().unwrap();
        let s = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
        assert_eq!(s.receipt().work.authorized, 16);
        assert_eq!(seen.get(), (1, 0, 0));
        assert!(s.receipt().descriptor.has_open_conductance);
        assert_eq!(j.snapshot().unwrap().work_spent - b.work_spent, 16);
        let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
        let e = j
            .evaluate_native_mna_mode_v1(&st, &x, NativeMnaEvaluationModeV1::Initial, &NO)
            .unwrap();
        assert_eq!(seen.get(), (1, 1, 0));
        assert!(e.jacobian_values().as_slice().is_empty());
        let q = j.audit_native_mna_physical_v1(&e, &NO).unwrap();
        assert_eq!(q.physical.resistor_absorbed_w, 0.);
        assert_eq!(seen.get(), (1, 1, 1));
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
    }
    for lane in 0..2 {
        let c = make();
        let j = c.open_job(lim(), &NO).unwrap();
        let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
        let p = j.import_f64(&[-0.], &NO).unwrap().0;
        let b = c.snapshot().unwrap();
        let f = Arc::new(AtomicBool::new(false));
        let fc = f.clone();
        let count = Rc::new(Cell::new(0));
        let d = count.clone();
        TEST_PROBE.with(|q| {
            *q.borrow_mut() = Some(Box::new(move |pt| match pt {
                TestPoint::MnaStructureBeforeAction {
                    phase: NativeMnaPhaseV1::SourceBind,
                    stage: NativeMnaStageV1::Validate,
                    index: Some(0),
                    cost: 16,
                    ..
                } if lane == 0 => fc.store(true, Ordering::SeqCst),
                TestPoint::MnaSourceParameterRead {
                    record: 0,
                    ordinal: 0,
                    offset: 0,
                    raw_word,
                } => {
                    assert_eq!(raw_word, (-0f64).to_bits());
                    d.set(d.get() + 1);
                    if lane == 1 {
                        fc.store(true, Ordering::SeqCst);
                    }
                }
                _ => {}
            }))
        });
        let got = j.bind_native_mna_source_v3(2, &t, &p, &f);
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let e = match got {
            Ok(_) => panic!("cancelled flag publication"),
            Err(e) => e,
        };
        let NativeMnaErrorV1::Ledger {
            stage,
            index,
            error,
            work,
            ..
        } = e
        else {
            panic!("actual cancel")
        };
        assert_eq!(error.code, ResourceLedgerCodeV1::Cancelled);
        assert_eq!(
            (stage, index, work.authorized, count.get()),
            if lane == 0 {
                (NativeMnaStageV1::Validate, Some(0), 0, 0)
            } else {
                (NativeMnaStageV1::Seal, None, 16, 1)
            }
        );
        let a = c.snapshot().unwrap();
        clean(b, a);
        assert_eq!(a.work_spent - b.work_spent, work.prepaid);
    }
}
#[test]
fn n5b1b1_r_actual_gauge_allocation_and_edge_lifecycle() {
    let c = make();
    let j = c.open_job(lim(), &NO).unwrap();
    let n = 8;
    let (r, p) = chain(n);
    let t = j.import_u64(&r, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(n, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let e = j
        .evaluate_native_mna_mode_v1(&st, &x, NativeMnaEvaluationModeV1::Initial, &NO)
        .unwrap();
    let base = c.snapshot().unwrap();
    let cc = c.clone();
    let life = Rc::new(RefCell::new(
        Vec::<(u8, R, u64, ResourceContextSnapshotV1)>::new(),
    ));
    let lc = life.clone();
    let edges = Rc::new(Cell::new((0u64, 0u64, 0u64, 0u64)));
    let ec = edges.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let l = match pt {
                TestPoint::NativeMnaVoltageGaugeBeforeNative {
                    role,
                    requested_elements,
                    requested_bytes,
                } => {
                    assert_eq!(requested_elements, n + 1);
                    assert_eq!(
                        requested_bytes,
                        if role == R::Parent {
                            8 * (n + 1)
                        } else {
                            n + 1
                        }
                    );
                    Some((0, role, requested_bytes))
                }
                TestPoint::NativeMnaVoltageGaugeAfterNative {
                    role,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ptr,
                } => {
                    assert_eq!(requested_elements, n + 1);
                    assert!(
                        actual_capacity_elements > n
                            && actual_capacity_bytes >= requested_bytes
                            && ptr != 0
                    );
                    Some((1, role, actual_capacity_bytes))
                }
                TestPoint::NativeMnaVoltageGaugeBeforeScratchDrop { role } => Some((2, role, 0)),
                TestPoint::NativeMnaVoltageGaugeAfterScratchDrop { role } => Some((3, role, 0)),
                TestPoint::NativeMnaVoltageGaugeAfterScratchRelease { role } => Some((4, role, 0)),
                TestPoint::NativeMnaVoltageGaugeDeviceRead {
                    record,
                    tag,
                    parameter_offset,
                    raw_base_bits,
                    effective_bits,
                    mode,
                } => {
                    let (a, b, c, d) = ec.get();
                    assert_eq!(
                        (
                            record,
                            tag,
                            parameter_offset,
                            raw_base_bits,
                            effective_bits,
                            mode
                        ),
                        (
                            a,
                            10,
                            a,
                            1f64.to_bits(),
                            1f64.to_bits(),
                            NativeMnaEvaluationMethodV1::Initial
                        )
                    );
                    ec.set((a + 1, b, c, d));
                    None
                }
                TestPoint::NativeMnaVoltageGaugeEdge {
                    record,
                    from,
                    to,
                    merged,
                } => {
                    let (a, b, c, d) = ec.get();
                    assert_eq!((record, from, to, merged), (b, b, b + 1, true));
                    ec.set((a, b + 1, c, d));
                    None
                }
                TestPoint::NativeMnaVoltageGaugeGroundRoot { root } => {
                    let (a, b, c, d) = ec.get();
                    assert_eq!(root, 0);
                    ec.set((a, b, c + 1, d));
                    None
                }
                TestPoint::NativeMnaVoltageGaugeNodeCheck {
                    node,
                    root,
                    ground_root,
                } => {
                    let (a, b, c, d) = ec.get();
                    assert_eq!((node, root, ground_root), (d, 0, 0));
                    ec.set((a, b, c, d + 1));
                    None
                }
                _ => None,
            };
            if let Some((k, r, b)) = l {
                lc.borrow_mut().push((k, r, b, cc.snapshot().unwrap()));
            }
        }))
    });
    let r = j.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let after = c.snapshot().unwrap();
    clean(base, after);
    assert_eq!(edges.get(), (n, n, 1, n));
    assert_eq!(r.work.authorized, 25 * u128::from(n) + 66);
    let l = life.borrow();
    for (i, role) in [R::Parent, R::Rank].into_iter().enumerate() {
        let pos = |k| l.iter().position(|x| x.0 == k && x.1 == role).unwrap();
        let q = [pos(0), pos(1), pos(2), pos(3), pos(4)];
        assert!(q.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(l[q[1]].2, r.actual_capacity_bytes[i].unwrap());
        assert_eq!(l[q[2]].3.pending_bytes, l[q[3]].3.pending_bytes);
        assert_eq!(l[q[3]].3.pending_bytes - l[q[4]].3.pending_bytes, l[q[1]].2);
    }
    assert!(l.iter().all(|x| x.3.live_owners == base.live_owners
        && x.3.live_pin_slots == base.live_pin_slots
        && x.3.committed_bytes == base.committed_bytes));
}
#[derive(Clone, Copy)]
enum Cut {
    Before(S),
    AfterPay(S),
    Device,
    Edge,
    Ground,
    Node,
    BeforeNative(R),
    AfterNative(R),
    BeforeDrop(R),
    BeforeSeal,
    AfterSeal,
}
#[inline(never)]
fn cancel_lane(cut: Cut) {
    let c = make();
    let j = c.open_job(lim(), &NO).unwrap();
    let n = 8;
    let (r, p) = chain(n);
    let t = j.import_u64(&r, &NO).unwrap().0;
    let p = j.import_f64(&p, &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(n, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let e = j
        .evaluate_native_mna_mode_v1(&st, &x, NativeMnaEvaluationModeV1::Initial, &NO)
        .unwrap();
    let b = c.snapshot().unwrap();
    let cc = c.clone();
    let f = Arc::new(AtomicBool::new(false));
    let fc = f.clone();
    let hit = Rc::new(Cell::new(
        None::<(ResourceContextSnapshotV1, Option<WorkPrepayReceiptV1>)>,
    ));
    let hc = hit.clone();
    let trace = Rc::new(RefCell::new(Vec::<(u8, S, Site, u64)>::new()));
    let tc = trace.clone();
    let counts = Rc::new(Cell::new((0u64, 0u64, 0u64, 0u64)));
    let rc = counts.clone();
    TEST_PROBE.with(|q| {
        *q.borrow_mut() = Some(Box::new(move |pt| {
            let mut w = None;
            let selected = match pt {
                TestPoint::NativeMnaVoltageGaugeBeforeAction { stage, site, cost } => {
                    tc.borrow_mut().push((0, stage, site, cost));
                    matches!(cut,Cut::Before(s)if s==stage)
                }
                TestPoint::NativeMnaVoltageGaugeAfterAction {
                    stage,
                    site,
                    cost,
                    work,
                } => {
                    tc.borrow_mut().push((1, stage, site, cost));
                    w = Some(work);
                    matches!(cut,Cut::AfterPay(s)if s==stage)
                }
                TestPoint::NativeMnaVoltageGaugeDeviceRead { .. } => {
                    let (a, b, c, d) = rc.get();
                    rc.set((a + 1, b, c, d));
                    matches!(cut, Cut::Device)
                }
                TestPoint::NativeMnaVoltageGaugeEdge { .. } => {
                    let (a, b, c, d) = rc.get();
                    rc.set((a, b + 1, c, d));
                    matches!(cut, Cut::Edge)
                }
                TestPoint::NativeMnaVoltageGaugeGroundRoot { .. } => {
                    let (a, b, c, d) = rc.get();
                    rc.set((a, b, c + 1, d));
                    matches!(cut, Cut::Ground)
                }
                TestPoint::NativeMnaVoltageGaugeNodeCheck { .. } => {
                    let (a, b, c, d) = rc.get();
                    rc.set((a, b, c, d + 1));
                    matches!(cut, Cut::Node)
                }
                TestPoint::NativeMnaVoltageGaugeBeforeNative { role, .. } => {
                    matches!(cut,Cut::BeforeNative(r)if r==role)
                }
                TestPoint::NativeMnaVoltageGaugeAfterNative { role, .. } => {
                    matches!(cut,Cut::AfterNative(r)if r==role)
                }
                TestPoint::NativeMnaVoltageGaugeBeforeScratchDrop { role } => {
                    matches!(cut,Cut::BeforeDrop(r)if r==role)
                }
                TestPoint::NativeMnaVoltageGaugeBeforeSeal { work } => {
                    w = Some(work);
                    matches!(cut, Cut::BeforeSeal)
                }
                TestPoint::NativeMnaVoltageGaugeAfterSeal { work } => {
                    w = Some(work);
                    matches!(cut, Cut::AfterSeal)
                }
                _ => false,
            };
            if selected && hc.get().is_none() {
                hc.set(Some((cc.snapshot().unwrap(), w)));
                fc.store(true, Ordering::SeqCst);
            }
        }))
    });
    let got = j.diagnose_native_mna_voltage_gauge_v1(&e, &f).unwrap_err();
    TEST_PROBE.with(|q| *q.borrow_mut() = None);
    let after = c.snapshot().unwrap();
    clean(b, after);
    let (at, w) = hit.get().expect("actual selected cut");
    assert!(
        matches!(got.cause,Cause::Ledger{error}|Cause::Native{error,..}if error.code==ResourceLedgerCodeV1::Cancelled)
    );
    assert_eq!(after.work_spent, at.work_spent);
    assert_eq!(after.work_spent - b.work_spent, got.work.prepaid);
    if let Some(w) = w {
        assert_eq!(got.work, w);
    }
    let t = trace.borrow();
    assert_eq!(
        t.iter().filter(|x| x.0 == 1).count() as u128,
        got.work.actions
    );
    if let Cut::Before(s) | Cut::AfterPay(s) = cut {
        assert_eq!(got.stage, s);
        assert_eq!(
            t.last().unwrap().0,
            if matches!(cut, Cut::AfterPay(_)) {
                1
            } else {
                0
            }
        );
    }
    let read = counts.get();
    assert_eq!((got.constraint_edges, got.checked_nodes), (read.1, read.3));
    if matches!(cut, Cut::Device) {
        assert_eq!(read, (1, 0, 0, 0));
        assert_eq!(got.records_scanned, 0);
    }
    if matches!(cut, Cut::Edge) {
        assert_eq!(read, (1, 1, 0, 0));
    }
    if matches!(cut, Cut::Ground) {
        assert_eq!(read, (n, n, 1, 0));
    }
    if matches!(cut, Cut::Node) {
        assert_eq!(read, (n, n, 1, 1));
    }
    if matches!(cut, Cut::BeforeSeal | Cut::AfterSeal) {
        assert_eq!(got.stage, S::Seal);
        assert_eq!(at.pending_bytes, 0);
        assert_eq!(
            got.work.barriers,
            if matches!(cut, Cut::AfterSeal) { 2 } else { 1 }
        );
    }
}
#[test]
fn n5b1b1_r_actual_gauge_cancellation_phase_and_seal() {
    for stage in [
        S::Metadata,
        S::Initialize,
        S::Device,
        S::Union,
        S::Ground,
        S::Verify,
    ] {
        cancel_lane(Cut::Before(stage));
        cancel_lane(Cut::AfterPay(stage));
    }
    for cut in [
        Cut::Device,
        Cut::Edge,
        Cut::Ground,
        Cut::Node,
        Cut::BeforeSeal,
        Cut::AfterSeal,
    ] {
        cancel_lane(cut);
    }
    for role in [R::Parent, R::Rank] {
        cancel_lane(Cut::BeforeNative(role));
        cancel_lane(Cut::AfterNative(role));
        cancel_lane(Cut::BeforeDrop(role));
    }
}
