//! Genuine paid traversal cuts and atomic output publication. Child ledger_v1.rs.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
const N: usize = 1024;
const INGRESS: u128 = 6144;
const PAYLOAD: u64 = 16384;
const FEE: u128 = 132092;
fn ctx() -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: 32768,
        work_credits: INGRESS + FEE,
        payload_bytes: PAYLOAD,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 4,
                pins: 4,
                reservations: 2,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn source<'a>(j: &'a JobBudgetV1) -> [PinnedF64V1<'a>; 2] {
    [
        j.import_f64(&[1.; N], &NO).unwrap().0,
        j.import_f64(&[2.; N], &NO).unwrap().0,
    ]
}
fn flags(c: &ResourceContextV1) -> (usize, usize) {
    let s = c.inner.diagnostic().unwrap();
    (
        s.owners
            .iter()
            .filter(|x| x.entry.is_some_and(|o| o.committed))
            .count(),
        s.pins
            .iter()
            .filter(|x| x.entry.is_some_and(|p| p.live))
            .count(),
    )
}
fn pending(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations
        ),
        (16384, 16384, 4, 4, 2)
    );
    assert_eq!(flags(c), (2, 2));
}
fn clean(c: &ResourceContextV1, paid: u128) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.work_spent,
            s.payload_spent
        ),
        (16384, 0, 2, 2, 0, INGRESS + paid, PAYLOAD)
    );
    assert_eq!(flags(c), (2, 2));
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
fn tuple(c: NativeFftCountsV1) -> (u64, u64, u128, u64, u64) {
    (
        c.copied_pairs,
        c.twiddles,
        c.butterflies,
        c.normalized_pairs,
        c.adoption_words,
    )
}
#[test]
fn n7e2_r_actual_copy_twiddle_butterfly_normalize_second_plane_paid_prefix() {
    use NativeFftPhaseV1::*;
    for (phase, offset, stage, j, block, plane, expected_paid, expected_counts) in [
        (
            Copy,
            Some(256),
            None,
            None,
            None,
            None,
            2560,
            (256, 0, 0, 0, 0),
        ),
        (
            Twiddle,
            None,
            Some(4),
            Some(1),
            None,
            None,
            22028,
            (1024, 2, 768, 0, 0),
        ),
        (
            Butterfly,
            None,
            Some(2),
            Some(0),
            Some(256),
            None,
            16388,
            (1024, 1, 256, 0, 0),
        ),
        (
            Normalize,
            Some(256),
            None,
            None,
            None,
            None,
            125948,
            (1024, 1023, 5120, 256, 0),
        ),
        (
            Adopt,
            Some(256),
            None,
            None,
            None,
            Some(1),
            131580,
            (1024, 1023, 5120, 1024, 1280),
        ),
    ] {
        cut_paid(
            phase,
            offset,
            stage,
            j,
            block,
            plane,
            expected_paid,
            expected_counts,
        );
    }
}
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn cut_paid(
    phase: NativeFftPhaseV1,
    offset: Option<u64>,
    stage: Option<u64>,
    j: Option<u64>,
    block: Option<u64>,
    plane: Option<usize>,
    expected_paid: u128,
    expected_counts: (u64, u64, u128, u64, u64),
) {
    let (c, l) = ctx();
    let job = c.open_job(l, &NO).unwrap();
    let src = source(&job);
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let h = hit.clone();
    let cl = c.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let d = drops.clone();
    TEST_PROBE.with(|p| {
        *p.borrow_mut() = Some(Box::new(move |p| match p {
            TestPoint::NativeFftAfterPay {
                phase: actual,
                site,
                counts,
                paid_work,
                ..
            } if actual == phase
                && offset.is_none_or(|x| site.offset == Some(x))
                && stage.is_none_or(|x| site.stage_length == Some(x))
                && j.is_none_or(|x| site.j == Some(x))
                && block.is_none_or(|x| site.block == Some(x))
                && plane.is_none_or(|x| site.plane == Some(x)) =>
            {
                pending(&cl);
                assert_eq!(paid_work, expected_paid);
                assert_eq!(tuple(counts), expected_counts);
                assert_eq!(cl.snapshot().unwrap().work_spent, INGRESS + expected_paid);
                h.set(true);
                cc.store(true, Ordering::Release);
            }
            TestPoint::NativeFftAfterVecDrop { plane, prepared } => {
                pending(&cl);
                d.borrow_mut().push((plane, prepared));
            }
            TestPoint::NativeFftAfterCommit { .. } => panic!("cancelled traversal committed pair"),
            _ => {}
        }))
    });
    let e = job.fft_native_c64_v1(&src, true, &cancel).err().unwrap();
    TEST_PROBE.with(|p| *p.borrow_mut() = None);
    assert!(hit.get(), "{phase:?}");
    assert!(matches!(e.cause,NativeFftCauseV1::Ledger(e)if e.code==C::Cancelled));
    assert_eq!(e.phase, phase);
    assert_eq!(e.paid_work, expected_paid);
    assert_eq!(tuple(e.counts), expected_counts);
    assert_eq!(*drops.borrow(), vec![(0, false), (1, false)]);
    clean(&c, expected_paid);
    assert!(
        src[0].as_slice().iter().all(|x| *x == 1.) && src[1].as_slice().iter().all(|x| *x == 2.)
    );
    drop(src);
    drop(job);
}
#[test]
fn n7e2_r_actual_before_after_commit_pair_atomic_and_cancel_irrevocable() {
    for before in [true, false] {
        let (c, l) = ctx();
        let j = c.open_job(l, &NO).unwrap();
        let src = source(&j);
        let cancel = Rc::new(AtomicBool::new(false));
        let cc = cancel.clone();
        let cl = c.clone();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        let drops = Rc::new(RefCell::new(Vec::new()));
        let dd = drops.clone();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |p| match p {
                TestPoint::NativeFftBeforeCommit { counts, paid_work } => {
                    pending(&cl);
                    assert_eq!(tuple(counts), (1024, 1023, 5120, 1024, 2048));
                    assert_eq!(paid_work, FEE);
                    if before {
                        h.set(true);
                        cc.store(true, Ordering::Release);
                    }
                }
                TestPoint::NativeFftAfterCommit { counts, paid_work } => {
                    assert!(!before);
                    let s = cl.snapshot().unwrap();
                    assert_eq!(
                        (s.committed_bytes, s.pending_bytes, s.live_reservations),
                        (32768, 0, 0)
                    );
                    assert_eq!(flags(&cl), (4, 4));
                    assert_eq!(tuple(counts), (1024, 1023, 5120, 1024, 2048));
                    assert_eq!(paid_work, FEE);
                    h.set(true);
                    cc.store(true, Ordering::Release);
                }
                TestPoint::NativeFftAfterVecDrop { plane, prepared } => {
                    pending(&cl);
                    dd.borrow_mut().push((plane, prepared));
                }
                _ => {}
            }))
        });
        let r = j.fft_native_c64_v1(&src, true, &cancel);
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        assert!(hit.get());
        if before {
            let e = r.err().unwrap();
            assert!(matches!(e.cause,NativeFftCauseV1::Ledger(e)if e.code==C::Cancelled));
            assert_eq!(e.paid_work, FEE);
            assert_eq!(*drops.borrow(), vec![(0, true), (1, true)]);
        } else {
            let (out, r) = r.unwrap();
            assert_ne!(out[0].owner_id(), out[1].owner_id());
            assert_eq!(r.paid_work, FEE);
            drop(out);
            assert!(drops.borrow().is_empty());
        }
        clean(&c, FEE);
        drop(src);
        drop(j);
    }
}
