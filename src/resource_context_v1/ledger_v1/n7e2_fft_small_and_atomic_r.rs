//! Genuine no-length-cap boundary, finite overflow and allocation/prepare cleanup.
//! Child ledger_v1.rs.
use super::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};
static NO: AtomicBool = AtomicBool::new(false);
fn ctx(
    res: u64,
    work: u128,
    payload: u64,
    owners: u32,
    pins: u32,
    reservations: u32,
) -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: res,
        work_credits: work,
        payload_bytes: payload,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners,
                pins,
                reservations,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn active(c: &ResourceContextV1) -> (usize, usize) {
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
fn clean(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
#[test]
fn n7e2_r_actual_empty_singleton_fresh_owners_and_exact_bits() {
    for inverse in [false, true] {
        for words in [vec![], vec![-0.], vec![f64::from_bits(1)]] {
            let n = words.len() as u64;
            let (c, l) = ctx(32, 100, 32, 3, 3, 2);
            let j = c.open_job(l, &NO).unwrap();
            let a = j.import_f64(&words, &NO).unwrap().0;
            let (out, r) = j.fft_native_f64_v1(&a, inverse, &NO).unwrap();
            assert_ne!(out[0].owner_id(), out[1].owner_id());
            assert_ne!(out[0].owner_id(), a.owner_id());
            assert_ne!(out[1].owner_id(), a.owner_id());
            assert_eq!(r.paid_work, 6 * n as u128);
            assert_eq!(
                out[0]
                    .as_slice()
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                words.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
            );
            assert_eq!(
                out[1]
                    .as_slice()
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                vec![0; n as usize]
            );
            assert_eq!(
                (
                    r.counts.copied_pairs,
                    r.counts.twiddles,
                    r.counts.butterflies,
                    r.counts.normalized_pairs,
                    r.counts.adoption_words
                ),
                (n, 0, 0, 0, 2 * n)
            );
            assert_eq!(active(&c), (3, 3));
            drop((out, a));
            drop(j);
            clean(&c);
        }
    }
}
#[test]
fn n7e2_r_actual_forward_and_inverse_represented_overflow_paid_prefix() {
    for inverse in [false, true] {
        let (c, l) = ctx(48, 100, 16, 3, 3, 2);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&[f64::MAX, f64::MAX], &NO).unwrap().0;
        let e = j.fft_native_f64_v1(&a, inverse, &NO).err().unwrap();
        assert_eq!(e.phase, NativeFftPhaseV1::Butterfly);
        assert!(
            matches!(e.cause,NativeFftCauseV1::Nonfinite{raw_bits}if raw_bits==f64::INFINITY.to_bits())
        );
        assert_eq!(
            (
                e.site.stage_length,
                e.site.j,
                e.site.block,
                e.site.offset,
                e.site.plane
            ),
            (Some(2), Some(0), Some(0), Some(0), Some(0))
        );
        assert_eq!(e.paid_work, 34);
        assert_eq!(
            (
                e.counts.copied_pairs,
                e.counts.twiddles,
                e.counts.butterflies,
                e.counts.normalized_pairs,
                e.counts.adoption_words
            ),
            (2, 1, 0, 0, 0)
        );
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.work_spent,
                s.payload_spent,
                s.committed_bytes,
                s.pending_bytes,
                s.live_owners,
                s.live_pin_slots,
                s.live_reservations
            ),
            (40, 16, 16, 0, 1, 1, 0)
        );
        assert_eq!(a.as_slice(), &[f64::MAX, f64::MAX]);
        drop(a);
        drop(j);
        clean(&c);
    }
}
#[test]
fn n7e2_r_actual_group_all_allocate_prepare_cuts_and_destructors() {
    for plane in 0..2 {
        for phase in 0..5 {
            cut(plane, phase)
        }
    }
}
#[inline(never)]
fn cut(plane: usize, phase: usize) {
    let (c, l) = ctx(96, 500, 32, 3, 3, 2);
    let j = c.open_job(l, &NO).unwrap();
    let a = j.import_f64(&[1.; 4], &NO).unwrap().0;
    let cancel = Rc::new(AtomicBool::new(false));
    let cc = cancel.clone();
    let hit = Rc::new(Cell::new(false));
    let hh = hit.clone();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let dd = drops.clone();
    let cl = c.clone();
    TEST_PROBE.with(|p| {
        *p.borrow_mut() = Some(Box::new(move |p| {
            let x = match p {
                TestPoint::NativeFftBeforeNative { plane: r, .. } => r == plane && phase == 0,
                TestPoint::NativeFftAfterNative {
                    plane: r,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ..
                } => {
                    assert_eq!(
                        (
                            requested_elements,
                            requested_bytes,
                            actual_capacity_elements,
                            actual_capacity_bytes
                        ),
                        (4, 32, 4, 32)
                    );
                    r == plane && phase == 1
                }
                TestPoint::NativeFftAfterMaterialized { plane: r } => r == plane && phase == 2,
                TestPoint::NativeFftBeforePrepare { plane: r } => r == plane && phase == 3,
                TestPoint::NativeFftAfterPrepare { plane: r } => r == plane && phase == 4,
                TestPoint::NativeFftAfterVecDrop { plane: r, prepared } => {
                    let s = cl.snapshot().unwrap();
                    assert_eq!(
                        (s.pending_bytes, s.committed_bytes, s.live_reservations),
                        (64, 32, 2)
                    );
                    assert_eq!(active(&cl), (1, 1));
                    dd.borrow_mut().push((r, prepared));
                    false
                }
                TestPoint::NativeFftAfterCommit { .. } => panic!("cancelled group committed"),
                _ => false,
            };
            if x {
                let s = cl.snapshot().unwrap();
                assert_eq!(
                    (
                        s.pending_bytes,
                        s.committed_bytes,
                        s.live_reservations,
                        s.work_spent
                    ),
                    (64, 32, 2, if phase < 3 { 12 } else { 136 })
                );
                assert_eq!(active(&cl), (1, 1));
                hh.set(true);
                cc.store(true, Ordering::Release);
            }
        }))
    });
    let e = j.fft_native_f64_v1(&a, false, &cancel).err().unwrap();
    TEST_PROBE.with(|p| *p.borrow_mut() = None);
    assert!(hit.get());
    assert!(matches!(e.cause,NativeFftCauseV1::Ledger(e)if e.code==C::Cancelled));
    assert_eq!(e.paid_work, if phase < 3 { 0 } else { 124 });
    assert!(drops.borrow().iter().any(|(r, _)| *r == plane));
    if phase == 4 {
        assert!(drops.borrow().contains(&(plane, true)));
    }
    if plane == 1 && phase >= 3 {
        assert!(drops.borrow().contains(&(0, true)));
    }
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations
        ),
        (32, 0, 1, 1, 0)
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
    drop(a);
    drop(j);
    clean(&c);
}
#[test]
fn n7e2_r_actual_second_native_capacity_failure_no_partial_publication() {
    for overflow in [false, true] {
        let (c, l) = ctx(96, 500, 32, 3, 3, 2);
        let j = c.open_job(l, &NO).unwrap();
        let a = j.import_f64(&[1.; 4], &NO).unwrap().0;
        let cl = c.clone();
        let drops = Rc::new(RefCell::new(Vec::new()));
        let d = drops.clone();
        TEST_PROBE.with(|p| {
            *p.borrow_mut() = Some(Box::new(move |p| match p {
                TestPoint::NativeFftBeforeNative { plane: 1, .. } => {
                    TEST_RESERVE_EXTRA.with(|x| x.set(if overflow { usize::MAX / 8 } else { 1 }))
                }
                TestPoint::NativeFftAfterNative {
                    plane: 1,
                    actual_capacity_bytes,
                    ..
                } => {
                    assert!(!overflow);
                    assert_eq!(actual_capacity_bytes, 40);
                }
                TestPoint::NativeFftAfterVecDrop { plane, prepared } => {
                    let s = cl.snapshot().unwrap();
                    assert_eq!(
                        (s.pending_bytes, s.committed_bytes, s.live_reservations),
                        (64, 32, 2)
                    );
                    assert!(!prepared);
                    d.borrow_mut().push(plane);
                }
                _ => {}
            }))
        });
        let e = j.fft_native_f64_v1(&a, false, &NO).err().unwrap();
        TEST_PROBE.with(|p| *p.borrow_mut() = None);
        TEST_RESERVE_EXTRA.with(|p| p.set(0));
        assert!(
            matches!(e.cause,NativeFftCauseV1::Ledger(e)if e.code==if overflow{C::Alloc}else{C::ResidentLimit})
        );
        assert_eq!(e.paid_work, 0);
        assert_eq!(*drops.borrow(), vec![0, 1]);
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.work_spent,
                s.payload_spent,
                s.committed_bytes,
                s.pending_bytes,
                s.live_owners,
                s.live_pin_slots,
                s.live_reservations,
                s.allocator_attempts,
                s.allocator_returns,
                s.accepted_allocations
            ),
            (12, 32, 32, 0, 1, 1, 0, 3, if overflow { 2 } else { 3 }, 2)
        );
        drop(a);
        drop(j);
        clean(&c);
    }
}
