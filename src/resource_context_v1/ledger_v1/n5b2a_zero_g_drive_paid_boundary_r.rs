//! Independent actual private paid chunk/cancel boundaries. Integrate as ledger_v1 child.
use super::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
const X: u64 = u64::MAX;
fn live(c: &ResourceContextV1) -> (u64, u64, u32, u32, u32, u64) {
    let s = c.snapshot().unwrap();
    (
        s.committed_bytes,
        s.pending_bytes,
        s.live_owners,
        s.live_pin_slots,
        s.live_reservations,
        s.payload_spent,
    )
}
#[test]
fn n5b2a_r_actual_v3_paid_chunk_and_seal_cancel() {
    for lane in 0..4 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 64,
                pins: 64,
                reservations: 32,
                metadata_bytes: 1_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(l, &no).unwrap();
        let raw = j
            .import_u64(&[1, 0, 2, X, X, 2, 2, 1, X, X, 10, 1, 2, X, X], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[1., -2., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v2(2, &raw, &par, &no).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let o = j.import_u64(&[0, 1, 2], &no).unwrap().0;
        let t = j
            .import_f64(&(0..200).map(f64::from).collect::<Vec<_>>(), &no)
            .unwrap()
            .0;
        let mut v = Vec::new();
        for _ in 0..200 {
            v.extend([-0., -2., -0.]);
        }
        let v = j.import_f64(&v, &no).unwrap().0;
        let b = live(&c);
        let before = j.snapshot().unwrap().work_spent;
        let paid = Rc::new(Cell::new(0u128));
        let observed = Rc::new(Cell::new(0u64));
        let p = paid.clone();
        let ob = observed.clone();
        let sig = flag.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| match point {
                TestPoint::MnaDriveBeforeAction {
                    stage: NativeMnaDriveStageV1::Values,
                    index: Some(256),
                    cost: 2304,
                    work,
                } if lane == 0 => {
                    assert_eq!(work.authorized, 3952);
                    p.set(work.prepaid);
                    sig.store(true, Ordering::SeqCst);
                }
                TestPoint::MnaDriveAfterAction {
                    stage: NativeMnaDriveStageV1::Values,
                    index: Some(256),
                    cost: 2304,
                    work,
                } if lane == 1 => {
                    assert_eq!(work.authorized, 6256);
                    p.set(work.prepaid);
                    sig.store(true, Ordering::SeqCst);
                }
                TestPoint::MnaDriveBeforeData {
                    stage: NativeMnaDriveStageV1::Values,
                    index: Some(_),
                    cost: 2304 | 792,
                } => {
                    assert!(!sig.load(Ordering::SeqCst));
                    ob.set(ob.get() + 1);
                }
                TestPoint::MnaDriveAfterSeal {
                    stage: NativeMnaDriveStageV1::Values,
                    work,
                } if lane == 2 => {
                    assert_eq!(work.authorized, 7048);
                    p.set(work.prepaid);
                    sig.store(true, Ordering::SeqCst);
                }
                _ => {}
            }));
        });
        let res = j.bind_native_mna_drive_program_v3(&a, &o, &t, &v, &flag);
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        if lane == 3 {
            let (pr, r) = res.unwrap();
            assert_eq!(pr.descriptor().schema_version, 3);
            assert_eq!(r.scan_work.authorized, 7048);
            assert_eq!(observed.get(), 3);
            assert_eq!(j.snapshot().unwrap().work_spent - before, 64 + 7048);
        } else {
            let e = res.unwrap_err();
            assert_eq!(e.stage, NativeMnaDriveStageV1::Values);
            assert!(
                matches!(e.cause,NativeMnaDriveCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
            );
            let w = e.active_work.unwrap();
            let (auth, prepaid, count) = match lane {
                0 => (3952, 4096, 1),
                1 => (6256, 7048, 1),
                _ => (7048, 7048, 3),
            };
            assert_eq!(
                (w.authorized, w.prepaid, observed.get()),
                (auth, prepaid, count)
            );
            assert_eq!(paid.get(), prepaid);
            assert_eq!(e.completed.metadata_work.unwrap().authorized, 64);
            assert_eq!(j.snapshot().unwrap().work_spent - before, 64 + prepaid);
        }
        assert_eq!(live(&c), b);
        drop(a);
        drop(raw);
        drop(par);
        drop(o);
        drop(t);
        drop(v);
        assert_eq!(live(&c).0, 0);
        assert_eq!(live(&c).2, 0);
    }
}
// Supplement to exact prereg: use the three newly supplied test-only
// actual data boundaries, not an inferred or fabricated cell.
#[test]
fn n5b2a_r_actual_v3_cell_data_identity_cancel() {
    for lane in 0..3 {
        let no = AtomicBool::new(false);
        let flag = Arc::new(AtomicBool::new(false));
        let l = ResourceLimitsV1 {
            resident_bytes: 2 << 20,
            work_credits: 1_000_000,
            payload_bytes: 1 << 20,
            disk_bytes: 0,
            workers: 1,
        };
        let c = create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 64,
                pins: 64,
                reservations: 32,
                metadata_bytes: 1_000_000,
            },
            &no,
        )
        .unwrap();
        let j = c.open_job(l, &no).unwrap();
        let raw = j
            .import_u64(&[1, 0, 2, X, X, 2, 2, 1, X, X, 10, 1, 2, X, X], &no)
            .unwrap()
            .0;
        let par = j.import_f64(&[1., -2., 1.], &no).unwrap().0;
        let src = j.bind_native_mna_source_v2(2, &raw, &par, &no).unwrap();
        let a = j.compile_native_mna_structure_v1(&src, &no).unwrap();
        let o = j.import_u64(&[0, 1, 2], &no).unwrap().0;
        let t = j
            .import_f64(&(0..200).map(f64::from).collect::<Vec<_>>(), &no)
            .unwrap()
            .0;
        let mut v = Vec::new();
        for _ in 0..200 {
            v.extend([-0., -2., -0.]);
        }
        // Target actual G cell 299 is invalid; cancellation before or at its
        // real read boundaries must win over the pending domain rejection.
        v[299] = -f64::from_bits(1);
        let v = j.import_f64(&v, &no).unwrap().0;
        let b = live(&c);
        let before = j.snapshot().unwrap().work_spent;
        let counters = Rc::new(Cell::new([0u64; 3]));
        let seen = counters.clone();
        let sig = flag.clone();
        TEST_PROBE.with(|q| {
            assert!(q.borrow().is_none());
            *q.borrow_mut() = Some(Box::new(move |point| {
                let (phase, index) = match point {
                    TestPoint::MnaDriveV2BeforeCellData { index } => (0, index),
                    TestPoint::MnaDriveV2AfterCellValue { index, raw_word } => {
                        let expected = if index == 299 {
                            -f64::from_bits(1)
                        } else {
                            [-0., -2., -0.][index as usize % 3]
                        };
                        assert_eq!(raw_word, f64::to_bits(expected));
                        (1, index)
                    }
                    TestPoint::MnaDriveV2AfterCellIdentity {
                        index,
                        ordinal,
                        tag,
                    } => {
                        assert_eq!(ordinal, index % 3);
                        assert_eq!(tag, [1, 2, 10][index as usize % 3]);
                        (2, index)
                    }
                    _ => return,
                };
                assert!(
                    !sig.load(Ordering::SeqCst),
                    "actual cell accessed after cancellation"
                );
                let mut n = seen.get();
                assert_eq!(n[phase], index);
                n[phase] += 1;
                seen.set(n);
                if index == 299 && phase == lane {
                    sig.store(true, Ordering::SeqCst);
                }
            }));
        });
        let result = j.bind_native_mna_drive_program_v3(&a, &o, &t, &v, &flag);
        TEST_PROBE.with(|q| *q.borrow_mut() = None);
        let e = result.unwrap_err();
        assert_eq!(e.stage, NativeMnaDriveStageV1::Values);
        assert!(
            matches!(e.cause,NativeMnaDriveCauseV1::Ledger{error}if error.code==ResourceLedgerCodeV1::Cancelled)
        );
        let w = e.active_work.unwrap();
        assert_eq!(
            (
                w.authorized,
                w.prepaid,
                w.actions,
                w.refills,
                w.unused,
                w.barriers
            ),
            (6256, 7048, 205, 2, 792, 1)
        );
        assert_eq!(
            counters.get(),
            match lane {
                0 => [300, 299, 299],
                1 => [300, 300, 299],
                _ => [300, 300, 300],
            }
        );
        assert_eq!(e.completed.metadata_work.unwrap().authorized, 64);
        assert_eq!(j.snapshot().unwrap().work_spent - before, 64 + 7048);
        assert_eq!(live(&c), b);
        drop(a);
        drop(raw);
        drop(par);
        drop(o);
        drop(t);
        drop(v);
        assert_eq!(live(&c).0, 0);
        assert_eq!(live(&c).2, 0);
    }
}
