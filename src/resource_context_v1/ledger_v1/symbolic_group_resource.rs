// Independent synthetic staged typed resource gate.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
use SymbolicRoleV1 as S;
use std::sync::Barrier;
const LS: [u64; 10] = [3, 3, 3, 3, 3, 3, 4, 3, 4, 0];
const FS: [usize; 6] = [0, 1, 6, 7, 8, 9];
const RS: [S; 10] = [
    S::P,
    S::Q,
    S::Parent,
    S::Ancestor,
    S::Mark,
    S::Count,
    S::LPtr,
    S::LRows,
    S::IncPtr,
    S::IncPairs,
];
const ST: [Stage; 10] = [
    Stage::Tree,
    Stage::Tree,
    Stage::Tree,
    Stage::Tree,
    Stage::Count,
    Stage::Count,
    Stage::Emit,
    Stage::Emit,
    Stage::Incidence,
    Stage::Incidence,
];
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn w(width: Width) -> u64 {
    if width == Width::CompactU32 { 4 } else { 8 }
}
fn lim(r: u64, work: u128, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: work,
        payload_bytes: 100,
        disk_bytes: 100,
        workers: k,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 6,
        reservations: 7,
        pins: 6,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(l: ResourceLimitsV1, s: LedgerSlotsV1) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), s, &z()).unwrap()
}
fn job(c: &ResourceContextV1, l: ResourceLimitsV1) -> JobBudgetV1 {
    c.open_job(l, &z()).unwrap()
}
fn fact(id: u64, host: u64) -> Facts {
    Facts {
        observation_id: id,
        address_remaining: Fact::Known(host),
        process_group_remaining: Fact::NotApplicable,
        commit_remaining: Fact::NotApplicable,
        physical_available: Fact::NotApplicable,
        disk_available: Fact::Known(100),
        workers_available: Fact::Known(2),
    }
}
fn base(l: ResourceLimitsV1) -> u64 {
    quote_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots())
        .unwrap()
        .metadata
        .metadata_bytes
        - 1536
}
fn adaptive(l: ResourceLimitsV1, host: u64) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: l,
            host_headroom: 0,
            disk_headroom: 0,
            facts: fact(1, host),
        },
        slots(),
        &z(),
    )
    .unwrap()
}
type Snap = ResourceContextSnapshotV1;
fn counts(s: Snap) -> (u64, u64, u64, u128, u64, u64, u64, u32, u32, u32) {
    (
        s.committed_bytes,
        s.pending_bytes,
        s.peak_resident_bytes,
        s.work_spent,
        s.allocator_attempts,
        s.allocator_returns,
        s.accepted_allocations,
        s.live_reservations,
        s.live_owners,
        s.live_pin_slots,
    )
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
type Log = Arc<Mutex<Vec<(TestPoint, Snap)>>>;
fn logged(c: &ResourceContextV1) -> (Log, Guard) {
    let a = Arc::new(Mutex::new(Vec::new()));
    let b = a.clone();
    let cc = c.clone();
    let g = probe(move |e| {
        b.lock().unwrap().push((e, cc.snapshot().unwrap()));
    });
    (a, g)
}
fn at(l: &[(TestPoint, Snap)], e: TestPoint) -> Snap {
    l.iter().find(|(p, _)| *p == e).expect("expected event").1
}
fn idx(role: S) -> usize {
    RS.iter().position(|x| *x == role).unwrap()
}
fn stage_elems(s: Stage) -> u128 {
    match s {
        Stage::Tree => 12,
        Stage::Count => 6,
        Stage::Emit => 7,
        Stage::Incidence => 4,
        Stage::Commit => 17,
    }
}
#[allow(clippy::too_many_arguments)]
fn err(
    width: Width,
    stage: Stage,
    phase: Phase,
    role: Option<S>,
    actual: Option<u64>,
    code: C,
    dimension: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
) -> SymbolicGroupErrorV1 {
    let group_requested_bytes = stage_elems(stage) * w(width) as u128;
    let role_requested_bytes = role.map(|r| LS[idx(r)] as u128 * w(width) as u128);
    SymbolicGroupErrorV1 {
        stage,
        phase,
        role,
        group_requested_bytes,
        role_requested_bytes,
        role_actual_capacity_bytes: actual,
        ledger: E {
            code,
            dimension,
            layer,
            need,
            cap,
            requested_capacity: u64::try_from(
                role_requested_bytes.unwrap_or(group_requested_bytes),
            )
            .ok(),
            actual_capacity: actual,
            policy_error: None,
        },
    }
}
#[allow(clippy::too_many_arguments)]
fn bound(
    width: Width,
    stage: Stage,
    phase: Phase,
    role: Option<S>,
    actual: Option<u64>,
    code: C,
    dim: D,
    layer: L,
    need: u128,
    cap: u128,
) -> SymbolicGroupErrorV1 {
    err(
        width,
        stage,
        phase,
        role,
        actual,
        code,
        Some(dim),
        Some(layer),
        Some(need),
        Some(cap),
    )
}
fn cancel(
    width: Width,
    stage: Stage,
    phase: Phase,
    role: Option<S>,
    actual: Option<u64>,
) -> SymbolicGroupErrorV1 {
    err(
        width,
        stage,
        phase,
        role,
        actual,
        C::Cancelled,
        None,
        None,
        None,
        None,
    )
}
fn fail<T>(r: SG<T>, e: SymbolicGroupErrorV1) {
    assert_eq!(r.err().expect("refusal"), e)
}
fn receipt<T: IndexWord + PartialEq + std::fmt::Debug>(
    b: &SymbolicBundle<'_, T>,
    width: Width,
    cap: [u64; 10],
    ptr: Option<[usize; 10]>,
) {
    let ww = w(width);
    assert_eq!(
        b.receipt,
        SymbolicGroupReceiptV1 {
            width,
            lengths: LS,
            stage_requested_bytes: [12, 6, 7, 4].map(|n| n * ww as u128),
            actual_capacity_elements: cap,
            actual_capacity_bytes: cap.map(|n| n * ww),
            final_owner_ids: b.owners.each_ref().map(|o| o.owner_id()),
            work_credits: 29
        }
    );
    for (i, r) in FS.into_iter().enumerate() {
        let x = &b.owners[i];
        assert_eq!(
            (
                x.as_slice().len() as u64,
                x.capacity_elements(),
                x.capacity_bytes()
            ),
            (LS[r], cap[r], cap[r] * ww)
        );
        assert!(x.as_slice().iter().all(|v| *v == T::from(r as u32 + 1)));
        if let Some(ptr) = ptr {
            assert_eq!(x.as_slice().as_ptr() as usize, ptr[r]);
        }
        for other in b.owners.iter().take(i) {
            assert_ne!(x.owner_id(), other.owner_id());
        }
    }
}
fn bundle(b: &SymbolicGroupBundleV1<'_>, width: Width, cap: [u64; 10], ptr: Option<[usize; 10]>) {
    match b {
        SymbolicGroupBundleV1::Compact(x) => {
            assert_eq!(width, Width::CompactU32);
            receipt(x, width, cap, ptr)
        }
        SymbolicGroupBundleV1::Wide(x) => {
            assert_eq!(width, Width::WideU64);
            receipt(x, width, cap, ptr)
        }
    }
}
#[test]
fn symbolic_group_resource_public_normal() {
    for width in [Width::CompactU32, Width::WideU64] {
        let ww = w(width);
        let l = lim(22 * ww, 29, 1);
        let c = ctx(l, slots());
        let j = job(&c, l);
        let (lg, g) = logged(&c);
        let b = j.run_symbolic_group_prototype(width, &z()).unwrap();
        drop(g);
        let lg = lg.lock().unwrap();
        let mut ptr = [0; 10];
        for (i, role) in RS.into_iter().enumerate() {
            let (requested, bytes, actual, abytes, p, s) = lg
                .iter()
                .find_map(|(e, s)| {
                    if let TestPoint::SymbolicAfterNative {
                        role: r,
                        requested_elements,
                        requested_bytes,
                        actual_capacity_elements,
                        actual_capacity_bytes,
                        ptr,
                        ..
                    } = e
                    {
                        (*r == role).then_some((
                            *requested_elements,
                            *requested_bytes,
                            *actual_capacity_elements,
                            *actual_capacity_bytes,
                            *ptr,
                            *s,
                        ))
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(
                (requested, bytes, actual, abytes),
                (LS[i], LS[i] * ww, LS[i], LS[i] * ww)
            );
            assert_eq!(
                (
                    s.allocator_attempts,
                    s.allocator_returns,
                    s.accepted_allocations
                ),
                (i as u64 + 1, i as u64, i as u64)
            );
            ptr[i] = p;
        }
        bundle(&b, width, LS, Some(ptr));
        assert_eq!(
            counts(c.snapshot().unwrap()),
            (17 * ww, 0, 22 * ww, 29, 10, 10, 10, 0, 6, 6)
        );
        for (stage, pending, res, owners, work) in [
            (Stage::Tree, 12, 4, 2, 0),
            (Stage::Count, 15, 5, 2, 12),
            (Stage::Emit, 22, 7, 4, 18),
            (Stage::Incidence, 20, 7, 6, 25),
        ] {
            let s = at(&lg, TestPoint::SymbolicAfterStageReservation { stage });
            assert_eq!(
                (
                    s.pending_bytes,
                    s.live_reservations,
                    s.live_owners,
                    s.live_pin_slots,
                    s.work_spent
                ),
                (pending * ww, res, owners, owners, work)
            );
        }
        for (stage, role, before, after, res) in [
            (Stage::Tree, S::Ancestor, 12, 9, 3),
            (Stage::Emit, S::Parent, 22, 19, 6),
            (Stage::Emit, S::Mark, 19, 16, 5),
            (Stage::Incidence, S::Count, 20, 17, 6),
        ] {
            assert_eq!(
                at(&lg, TestPoint::SymbolicAfterScratchDrop { stage, role }).pending_bytes,
                before * ww
            );
            let s = at(&lg, TestPoint::SymbolicAfterScratchRelease { stage, role });
            assert_eq!((s.pending_bytes, s.live_reservations), (after * ww, res));
        }
        let mut paid = 0;
        for i in 0..9 {
            let role = RS[i];
            let stage = ST[i];
            let elements = LS[i];
            let before = at(
                &lg,
                TestPoint::SymbolicBeforeChunk {
                    stage,
                    role,
                    offset: 0,
                    elements,
                    work: elements as u128,
                },
            );
            assert_eq!(before.work_spent, paid);
            let accepted = [4, 4, 4, 4, 6, 6, 8, 8, 10][i];
            assert_eq!(before.accepted_allocations, accepted);
            paid += elements as u128;
            let after = at(
                &lg,
                TestPoint::SymbolicActualWrite {
                    stage,
                    role,
                    offset: 0,
                    elements,
                    ptr: ptr[i],
                },
            );
            assert_eq!(after.work_spent, paid);
        }
        assert!(!lg.iter().any(|(e, _)| matches!(
            e,
            TestPoint::SymbolicActualWrite {
                role: S::IncPairs,
                ..
            } | TestPoint::GroupAfterReservation
        )));
        assert_eq!(
            counts(at(&lg, TestPoint::SymbolicBeforeCommit)),
            (0, 17 * ww, 22 * ww, 29, 10, 10, 10, 6, 6, 6)
        );
        assert_eq!(
            counts(at(&lg, TestPoint::SymbolicAfterCommit)),
            (17 * ww, 0, 22 * ww, 29, 10, 10, 10, 0, 6, 6)
        );
        let st = c.inner.state.lock().unwrap();
        assert_eq!(
            st.reservations
                .iter()
                .map(|s| s.generation)
                .collect::<Vec<_>>(),
            [1, 1, 2, 3, 1, 1, 1]
        );
        assert!(
            st.owners
                .iter()
                .all(|s| s.generation == 1 && s.entry.is_some_and(|o| o.committed))
        );
        assert!(
            st.pins
                .iter()
                .all(|s| s.generation == 1 && s.entry.is_some_and(|p| p.live && p.ref_count == 1))
        );
        drop(st);
        drop(lg);
        drop(b);
        assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
    }
}
#[test]
fn symbolic_group_resource_public_admission() {
    for width in [Width::CompactU32, Width::WideU64] {
        let ww = w(width);
        for (stage, rc, work, code, dim, need, cap, native, paid) in [
            (
                Stage::Tree,
                11 * ww,
                100,
                C::ResidentLimit,
                D::ResidentBytes,
                12 * ww as u128,
                11 * ww as u128,
                0,
                0,
            ),
            (
                Stage::Count,
                14 * ww,
                100,
                C::ResidentLimit,
                D::ResidentBytes,
                15 * ww as u128,
                14 * ww as u128,
                4,
                12,
            ),
            (
                Stage::Emit,
                21 * ww,
                100,
                C::ResidentLimit,
                D::ResidentBytes,
                22 * ww as u128,
                21 * ww as u128,
                6,
                18,
            ),
            (
                Stage::Tree,
                1000,
                11,
                C::WorkLimit,
                D::WorkCredits,
                12,
                11,
                0,
                0,
            ),
            (
                Stage::Count,
                1000,
                17,
                C::WorkLimit,
                D::WorkCredits,
                18,
                17,
                4,
                12,
            ),
            (
                Stage::Emit,
                1000,
                24,
                C::WorkLimit,
                D::WorkCredits,
                25,
                24,
                6,
                18,
            ),
            (
                Stage::Incidence,
                1000,
                28,
                C::WorkLimit,
                D::WorkCredits,
                29,
                28,
                8,
                25,
            ),
        ] {
            let l = lim(rc, work, 1);
            let c = ctx(l, slots());
            let j = job(&c, l);
            fail(
                j.run_symbolic_group_prototype(width, &z()),
                bound(
                    width,
                    stage,
                    Phase::Admission,
                    None,
                    None,
                    code,
                    dim,
                    L::Context,
                    need,
                    cap,
                ),
            );
            let s = c.snapshot().unwrap();
            assert_eq!(
                (
                    s.pending_bytes,
                    s.committed_bytes,
                    s.allocator_attempts,
                    s.allocator_returns,
                    s.accepted_allocations,
                    s.work_spent
                ),
                (0, 0, native, native, native, paid)
            );
        }
        for (stage, sl, dim, need, cap, native, paid) in [
            (
                Stage::Tree,
                LedgerSlotsV1 {
                    reservations: 3,
                    ..slots()
                },
                D::ReservationSlots,
                4,
                3,
                0,
                0,
            ),
            (
                Stage::Count,
                LedgerSlotsV1 {
                    reservations: 4,
                    ..slots()
                },
                D::ReservationSlots,
                5,
                4,
                4,
                12,
            ),
            (
                Stage::Emit,
                LedgerSlotsV1 {
                    reservations: 6,
                    ..slots()
                },
                D::ReservationSlots,
                7,
                6,
                6,
                18,
            ),
            (
                Stage::Tree,
                LedgerSlotsV1 {
                    owners: 1,
                    ..slots()
                },
                D::OwnerSlots,
                2,
                1,
                0,
                0,
            ),
            (
                Stage::Emit,
                LedgerSlotsV1 {
                    owners: 3,
                    ..slots()
                },
                D::OwnerSlots,
                4,
                3,
                6,
                18,
            ),
            (
                Stage::Incidence,
                LedgerSlotsV1 { pins: 5, ..slots() },
                D::PinSlots,
                6,
                5,
                8,
                25,
            ),
        ] {
            let l = lim(1000, 100, 1);
            let c = ctx(l, sl);
            let j = job(&c, l);
            fail(
                j.run_symbolic_group_prototype(width, &z()),
                bound(
                    width,
                    stage,
                    Phase::Admission,
                    None,
                    None,
                    C::MetadataLimit,
                    dim,
                    L::Metadata,
                    need,
                    cap,
                ),
            );
            let s = c.snapshot().unwrap();
            assert_eq!(
                (s.pending_bytes, s.allocator_attempts, s.work_spent),
                (0, native, paid)
            );
        }
    }
}
fn extra(role: S, last: usize) -> usize {
    match role {
        S::P => 1,
        S::Ancestor => 2,
        S::Mark => 1,
        S::LRows => 2,
        S::IncPairs => last,
        _ => 0,
    }
}
#[test]
fn symbolic_group_resource_public_actual_excess() {
    for width in [Width::CompactU32, Width::WideU64] {
        let ww = w(width);
        for (cap, last, stage, role, phase, need, attempts, accepted, paid, pending) in [
            (
                14,
                1,
                Stage::Tree,
                Some(S::Ancestor),
                Phase::Actual,
                15,
                4,
                3,
                0,
                13,
            ),
            (23, 1, Stage::Emit, None, Phase::Admission, 24, 6, 6, 18, 17),
            (
                25,
                1,
                Stage::Emit,
                Some(S::LRows),
                Phase::Actual,
                26,
                8,
                7,
                18,
                24,
            ),
            (
                30,
                8,
                Stage::Incidence,
                Some(S::IncPairs),
                Phase::Actual,
                31,
                10,
                9,
                25,
                23,
            ),
            (26, 1, Stage::Commit, None, Phase::Commit, 0, 10, 10, 29, 0),
        ] {
            let l = lim(cap * ww, 100, 1);
            let c = ctx(l, slots());
            let j = job(&c, l);
            let lg = Arc::new(Mutex::new(Vec::new()));
            let a = lg.clone();
            let cc = c.clone();
            let g = probe(move |e| {
                if let TestPoint::SymbolicBeforeNative { role, .. } = e {
                    TEST_RESERVE_EXTRA.with(|q| q.set(extra(role, last)));
                }
                a.lock().unwrap().push((e, cc.snapshot().unwrap()));
            });
            let result = j.run_symbolic_group_prototype(width, &z());
            if stage == Stage::Commit {
                let b = result.unwrap();
                bundle(&b, width, [4, 3, 3, 5, 4, 3, 4, 5, 4, 1], None);
                let s = c.snapshot().unwrap();
                assert_eq!(
                    (
                        s.committed_bytes,
                        s.pending_bytes,
                        s.peak_resident_bytes,
                        s.work_spent
                    ),
                    (21 * ww, 0, 26 * ww, 29)
                );
            } else {
                let actual = role.map(|r| (LS[idx(r)] + extra(r, last) as u64) * ww);
                fail(
                    result,
                    bound(
                        width,
                        stage,
                        phase,
                        role,
                        actual,
                        C::ResidentLimit,
                        D::ResidentBytes,
                        L::Context,
                        (need * ww) as u128,
                        (cap * ww) as u128,
                    ),
                );
                let s = c.snapshot().unwrap();
                assert_eq!(
                    (
                        s.pending_bytes,
                        s.committed_bytes,
                        s.allocator_attempts,
                        s.allocator_returns,
                        s.accepted_allocations,
                        s.work_spent
                    ),
                    (0, 0, attempts, attempts, accepted, paid)
                );
                let lg = lg.lock().unwrap();
                let drops: Vec<_> = lg
                    .iter()
                    .filter_map(|(e, s)| {
                        if let TestPoint::SymbolicAfterVecDrop { role, prepared } = e {
                            assert!(!prepared);
                            assert_eq!(s.pending_bytes, pending * ww);
                            Some(idx(*role))
                        } else {
                            None
                        }
                    })
                    .collect();
                assert!(drops.windows(2).all(|a| a[0] > a[1]));
                assert!(!lg.iter().any(
                    |(e, _)| matches!(e,TestPoint::SymbolicActualWrite{stage:s,..} if *s==stage)
                ));
            }
            drop(g);
        }
        for role in [S::P, S::Count, S::LRows, S::IncPairs] {
            let k = idx(role);
            let stage = ST[k];
            let l = lim(1000, 100, 1);
            let c = ctx(l, slots());
            let j = job(&c, l);
            let f = Arc::new(z());
            let f2 = f.clone();
            let g = probe(move |e| {
                if let TestPoint::SymbolicBeforeNative {
                    role: r,
                    requested_elements,
                    ..
                } = e
                    && r == role
                {
                    TEST_RESERVE_EXTRA.with(|q| q.set(usize::MAX - requested_elements as usize));
                    f2.store(true, Ordering::Release);
                }
            });
            fail(
                j.run_symbolic_group_prototype(width, &f),
                err(
                    width,
                    stage,
                    Phase::Native,
                    Some(role),
                    None,
                    C::Alloc,
                    Some(D::ResidentBytes),
                    None,
                    None,
                    None,
                ),
            );
            drop(g);
            let s = c.snapshot().unwrap();
            assert_eq!(
                (
                    s.allocator_attempts,
                    s.allocator_returns,
                    s.accepted_allocations,
                    s.work_spent
                ),
                (
                    k as u64 + 1,
                    k as u64,
                    k as u64,
                    match stage {
                        Stage::Tree => 0,
                        Stage::Count => 12,
                        Stage::Emit => 18,
                        Stage::Incidence => 25,
                        _ => unreachable!(),
                    }
                )
            );
        }
    }
}
#[test]
fn symbolic_group_resource_public_observed() {
    for width in [Width::CompactU32, Width::WideU64] {
        let ww = w(width);
        let l = lim(26 * ww, 100, 1);
        let b = base(l);
        let c = adaptive(l, b + 29 * ww + 1536);
        let j = job(&c, l);
        let (lg, g) = logged(&c);
        let pair = j.run_symbolic_group_prototype(width, &z()).unwrap();
        drop(g);
        let lg = lg.lock().unwrap();
        for (k, r) in FS.into_iter().enumerate() {
            let s = at(&lg, TestPoint::SymbolicAfterShell { role: RS[r] });
            assert_eq!(
                (s.host_epoch_materialized, s.host_epoch_unmaterialized),
                (
                    b + 29 * ww + 256 * (k as u64 + 1),
                    1536 - 256 * (k as u64 + 1)
                )
            );
        }
        drop(lg);
        drop(pair);
        assert_eq!(
            c.snapshot().unwrap().host_epoch_materialized,
            b + 29 * ww + 1536
        );
        let c = adaptive(l, b + 29 * ww + 1535);
        let j = job(&c, l);
        fail(
            j.run_symbolic_group_prototype(width, &z()),
            bound(
                width,
                Stage::Incidence,
                Phase::Admission,
                None,
                None,
                C::HeadroomLimit,
                D::HostAdditionalBytes,
                L::Observed,
                (b + 29 * ww + 1536) as u128,
                (b + 29 * ww + 1535) as u128,
            ),
        );
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.host_epoch_materialized,
                s.host_epoch_unmaterialized,
                s.work_spent,
                s.accepted_allocations
            ),
            (b + 25 * ww, 0, 25, 8)
        );
        let c = adaptive(l, b + 36 * ww + 1535);
        let j = job(&c, l);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if let TestPoint::SymbolicBeforeNative { role, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(extra(role, 1)));
            }
            if matches!(
                e,
                TestPoint::SymbolicAfterNative {
                    role: S::IncPairs,
                    ..
                }
            ) {
                f2.store(true, Ordering::Release);
            }
        });
        fail(
            j.run_symbolic_group_prototype(width, &f),
            bound(
                width,
                Stage::Incidence,
                Phase::Actual,
                Some(S::IncPairs),
                Some(ww),
                C::HeadroomLimit,
                D::HostAdditionalBytes,
                L::Observed,
                (b + 36 * ww + 1536) as u128,
                (b + 36 * ww + 1535) as u128,
            ),
        );
        drop(g);
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.host_epoch_materialized,
                s.host_epoch_unmaterialized,
                s.work_spent,
                s.accepted_allocations,
                s.pressure_unknown
            ),
            (b + 35 * ww, 0, 25, 9, true)
        );
    }
}
#[test]
fn symbolic_group_resource_public_cancellation() {
    for width in [Width::CompactU32, Width::WideU64] {
        let ww = w(width);
        let l = lim(22 * ww, 100, 1);
        let b = base(l);
        let mut cases = Vec::new();
        for (stage, r, k, paid) in [
            (Stage::Tree, S::P, 0, 0),
            (Stage::Count, S::Mark, 4, 12),
            (Stage::Emit, S::LPtr, 6, 18),
            (Stage::Incidence, S::IncPtr, 8, 25),
        ] {
            cases.push((
                TestPoint::SymbolicAfterStageReservation { stage },
                stage,
                Phase::Native,
                Some(r),
                None,
                k,
                paid,
                LS[..k].iter().sum::<u64>() * ww,
            ));
        }
        for k in 0..10 {
            let role = RS[k];
            let stage = ST[k];
            let bytes = LS[k] * ww;
            let paid = [0, 0, 0, 0, 12, 12, 18, 18, 25, 25][k];
            let epoch = LS[..=k].iter().sum::<u64>() * ww;
            cases.push((
                TestPoint::SymbolicBeforeNative {
                    stage,
                    role,
                    requested_elements: LS[k],
                    requested_bytes: bytes,
                },
                stage,
                Phase::Actual,
                Some(role),
                Some(bytes),
                k + 1,
                paid,
                epoch,
            ));
            cases.push((
                TestPoint::SymbolicAfterMaterialization { stage, role },
                stage,
                Phase::Actual,
                Some(role),
                Some(bytes),
                k + 1,
                paid,
                epoch,
            ));
            if k < 9 {
                let accepted = [4, 4, 4, 4, 6, 6, 8, 8, 10][k];
                cases.push((
                    TestPoint::SymbolicBeforeChunk {
                        stage,
                        role,
                        offset: 0,
                        elements: LS[k],
                        work: LS[k] as u128,
                    },
                    stage,
                    Phase::Initialize,
                    Some(role),
                    Some(bytes),
                    accepted,
                    LS[..k].iter().sum::<u64>(),
                    LS[..accepted].iter().sum::<u64>() * ww,
                ));
            }
        }
        for (stage, role, k, paid, epoch, next_stage, next_phase, next_role, next_actual) in [
            (
                Stage::Tree,
                S::Ancestor,
                4,
                12,
                12,
                Stage::Count,
                Phase::Admission,
                None,
                None,
            ),
            (
                Stage::Emit,
                S::Parent,
                8,
                25,
                25,
                Stage::Emit,
                Phase::ReleaseScratch,
                Some(S::Mark),
                Some(3 * ww),
            ),
            (
                Stage::Emit,
                S::Mark,
                8,
                25,
                25,
                Stage::Incidence,
                Phase::Admission,
                None,
                None,
            ),
            (
                Stage::Incidence,
                S::Count,
                10,
                29,
                29,
                Stage::Commit,
                Phase::PrepareShell,
                Some(S::P),
                Some(3 * ww),
            ),
        ] {
            cases.push((
                TestPoint::SymbolicBeforeScratchDrop { stage, role },
                stage,
                Phase::ReleaseScratch,
                Some(role),
                Some(3 * ww),
                k,
                paid,
                epoch * ww,
            ));
            for cut in [
                TestPoint::SymbolicAfterScratchDrop { stage, role },
                TestPoint::SymbolicAfterScratchRelease { stage, role },
            ] {
                cases.push((
                    cut,
                    next_stage,
                    next_phase,
                    next_role,
                    next_actual,
                    k,
                    paid,
                    epoch * ww,
                ));
            }
        }
        for (i, r) in FS.into_iter().enumerate() {
            let role = RS[r];
            let epoch = 29 * ww + 256 * i as u64;
            cases.push((
                TestPoint::SymbolicBeforeShell { role },
                Stage::Commit,
                Phase::PrepareShell,
                Some(role),
                Some(LS[r] * ww),
                10,
                29,
                epoch,
            ));
            let (next_phase, next_role, next_actual) = if i == 5 {
                (Phase::Commit, None, None)
            } else {
                let n = FS[i + 1];
                (Phase::PrepareShell, Some(RS[n]), Some(LS[n] * ww))
            };
            cases.push((
                TestPoint::SymbolicAfterShell { role },
                Stage::Commit,
                next_phase,
                next_role,
                next_actual,
                10,
                29,
                epoch + 256,
            ));
        }
        cases.push((
            TestPoint::SymbolicBeforeCommit,
            Stage::Commit,
            Phase::Commit,
            None,
            None,
            10,
            29,
            29 * ww + 1536,
        ));
        for (cut, stage, phase, role, actual, attempts, paid, epoch) in cases {
            let c = adaptive(l, b + 29 * ww + 1536);
            let j = job(&c, l);
            let f = Arc::new(z());
            let f2 = f.clone();
            let g = probe(move |e| {
                if e == cut {
                    f2.store(true, Ordering::Release);
                }
            });
            fail(
                j.run_symbolic_group_prototype(width, &f),
                cancel(width, stage, phase, role, actual),
            );
            drop(g);
            let s = c.snapshot().unwrap();
            assert_eq!(
                (
                    s.allocator_attempts,
                    s.allocator_returns,
                    s.accepted_allocations,
                    s.work_spent,
                    s.host_epoch_materialized,
                    s.host_epoch_unmaterialized,
                    s.pending_bytes,
                    s.committed_bytes
                ),
                (
                    attempts as u64,
                    attempts as u64,
                    attempts as u64,
                    paid as u128,
                    b + epoch,
                    0,
                    0,
                    0
                ),
                "{cut:?}"
            );
        }
    }
}
#[test]
fn symbolic_group_resource_public_race_and_invariant() {
    let width = Width::CompactU32;
    let l = lim(1000, 29, 2);
    let c = ctx(l, slots());
    let j = job(&c, lim(1000, 29, 1));
    let other = job(&c, lim(1000, 29, 1));
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            other.debit_work(5, &z()).unwrap();
            b.wait();
        });
        let g = probe(move |e| {
            if matches!(e, TestPoint::SymbolicBeforeChunk { role: S::LRows, .. }) {
                b2.wait();
                b2.wait();
            }
        });
        fail(
            j.run_symbolic_group_prototype(width, &z()),
            bound(
                width,
                Stage::Emit,
                Phase::Initialize,
                Some(S::LRows),
                Some(12),
                C::WorkLimit,
                D::WorkCredits,
                L::Context,
                30,
                29,
            ),
        );
        drop(g);
    });
    assert_eq!(j.snapshot().unwrap().work_spent, 22);
    assert_eq!(c.snapshot().unwrap().work_spent, 27);
    let l = lim(88, 100, 2);
    let c = ctx(
        l,
        LedgerSlotsV1 {
            reservations: 8,
            owners: 7,
            pins: 7,
            ..slots()
        },
    );
    let j = job(&c, lim(88, 100, 1));
    let other = job(&c, lim(88, 100, 1));
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            let e = other.allocate_zeroed(1, &z()).err().unwrap();
            assert_eq!(
                (e.code, e.need, e.cap),
                (C::ResidentLimit, Some(89), Some(88))
            );
            b.wait();
        });
        let g = probe(move |e| {
            if e == (TestPoint::SymbolicAfterStageReservation { stage: Stage::Emit }) {
                b2.wait();
                b2.wait();
            }
        });
        let pair = j.run_symbolic_group_prototype(width, &z()).unwrap();
        drop(g);
        bundle(&pair, width, LS, None);
    });
    let l = lim(1000, 100, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let cc = c.clone();
    let g = probe(move |e| {
        if e == TestPoint::SymbolicBeforeCommit {
            cc.inner.state.lock().unwrap().owners[5]
                .entry
                .as_mut()
                .unwrap()
                .capacity += 4;
        }
    });
    let e = j.run_symbolic_group_prototype(width, &z()).err().unwrap();
    drop(g);
    assert_eq!(
        (e.stage, e.phase, e.ledger.code),
        (Stage::Commit, Phase::Commit, C::Unavailable)
    );
    let s = c.inner.state.lock().unwrap();
    assert_eq!(s.committed, 0);
    assert!(
        s.owners
            .iter()
            .all(|x| x.entry.is_none_or(|o| !o.committed))
    );
    assert!(s.pins.iter().all(|x| x.entry.is_none_or(|p| !p.live)));
    let roles32 = symbolic_roles::<u32>();
    let roles64 = symbolic_roles::<u64>();
    assert!(roles32.into_iter().chain(roles64).all(|n| n <= 4096));
    eprintln!("SYMBOLIC_RESOURCE_METADATA compact={roles32:?} wide={roles64:?}");
}

#[test]
fn symbolic_group_resource_public_paid_generation_recovery() {
    for width in [Width::CompactU32, Width::WideU64] {
        let ww = w(width);
        let l = lim(22 * ww, 100, 1);
        for i in 0..9 {
            let stage = ST[i];
            let role = RS[i];
            let n = LS[i];
            let paid = LS[..=i].iter().sum::<u64>() as u128;
            let (ns, np, nr) = match i {
                3 => (Stage::Tree, Phase::ReleaseScratch, Some(S::Ancestor)),
                5 => (Stage::Emit, Phase::Admission, None),
                7 => (Stage::Emit, Phase::ReleaseScratch, Some(S::Parent)),
                8 => (Stage::Incidence, Phase::Initialize, Some(S::IncPairs)),
                _ => (ST[i + 1], Phase::Initialize, Some(RS[i + 1])),
            };
            let actual = nr.map(|r| LS[idx(r)] * ww);
            let c = ctx(l, slots());
            let j = job(&c, l);
            let f = Arc::new(z());
            let f2 = f.clone();
            let seen = Arc::new(AtomicBool::new(false));
            let seen2 = seen.clone();
            let cc = c.clone();
            let g = probe(move |e| {
                if e == (TestPoint::SymbolicBeforeData {
                    stage,
                    role,
                    offset: 0,
                    elements: n,
                    work: n as u128,
                }) {
                    f2.store(true, Ordering::Release)
                }
                if matches!(e,TestPoint::SymbolicActualWrite{role:r,..} if r==role) {
                    assert_eq!(cc.snapshot().unwrap().work_spent, paid);
                    seen2.store(true, Ordering::Release);
                }
            });
            fail(
                j.run_symbolic_group_prototype(width, &f),
                cancel(width, ns, np, nr, actual),
            );
            drop(g);
            assert!(seen.load(Ordering::Acquire));
            assert_eq!(c.snapshot().unwrap().work_spent, paid);
        }
        let c = ctx(l, slots());
        let j = job(&c, l);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if e == TestPoint::SymbolicAfterCommit {
                f2.store(true, Ordering::Release)
            }
        });
        let pair = j.run_symbolic_group_prototype(width, &f).unwrap();
        drop(g);
        bundle(&pair, width, LS, None);
        match pair {
            SymbolicGroupBundleV1::Compact(b) => {
                let a = b.owners[0].owner.clone();
                let weak = Arc::downgrade(&a);
                drop(b);
                assert_eq!(c.snapshot().unwrap().committed_bytes, 3 * ww);
                assert!(weak.upgrade().is_some());
                drop(a);
                assert!(weak.upgrade().is_none());
            }
            SymbolicGroupBundleV1::Wide(b) => {
                let a = b.owners[0].owner.clone();
                let weak = Arc::downgrade(&a);
                drop(b);
                assert_eq!(c.snapshot().unwrap().committed_bytes, 3 * ww);
                assert!(weak.upgrade().is_some());
                drop(a);
                assert!(weak.upgrade().is_none());
            }
        }
        assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
        let c = ctx(l, slots());
        let j = job(&c, l);
        {
            let mut s = c.inner.state.lock().unwrap();
            for k in &mut s.reservations {
                k.generation = u64::MAX - 1;
            }
        }
        fail(
            j.run_symbolic_group_prototype(width, &z()),
            bound(
                width,
                Stage::Emit,
                Phase::Admission,
                None,
                None,
                C::MetadataLimit,
                D::ReservationSlots,
                L::Metadata,
                8,
                7,
            ),
        );
        let s = c.snapshot().unwrap();
        assert_eq!(
            (s.retired_reservations, s.work_spent, s.allocator_attempts),
            (6, 18, 6)
        );
        let st = c.inner.state.lock().unwrap();
        assert_eq!(st.reservations[6].generation, u64::MAX - 1);
        assert!(!st.reservations[6].retired);
        drop(st);

        let l = lim(7 + 26 * ww, 100, 1);
        let s = LedgerSlotsV1 {
            owners: 7,
            pins: 7,
            ..slots()
        };
        let b = quote_resource_context_v1(ResourceRequestV1::ExplicitV1(l), s)
            .unwrap()
            .metadata
            .metadata_bytes
            - 1792;
        let c = create_resource_context_v1(
            ResourceRequestV1::AdaptiveLocalV1 {
                ceilings: l,
                host_headroom: 0,
                disk_headroom: 0,
                facts: fact(1, b + 263 + 36 * ww + 1535),
            },
            s,
            &z(),
        )
        .unwrap();
        let old = {
            let j = job(&c, l);
            let x = j.allocate_zeroed(7, &z()).unwrap().0;
            let a = x.share();
            let g = probe(move |e| {
                if let TestPoint::SymbolicBeforeNative { role, .. } = e {
                    TEST_RESERVE_EXTRA.with(|q| q.set(extra(role, 1)));
                }
            });
            fail(
                j.run_symbolic_group_prototype(width, &z()),
                bound(
                    width,
                    Stage::Incidence,
                    Phase::Actual,
                    Some(S::IncPairs),
                    Some(ww),
                    C::HeadroomLimit,
                    D::HostAdditionalBytes,
                    L::Observed,
                    (b + 263 + 36 * ww + 1536) as u128,
                    (b + 263 + 36 * ww + 1535) as u128,
                ),
            );
            drop(g);
            assert_eq!(c.snapshot().unwrap().committed_bytes, 7);
            a
        };
        c.refresh_observation_v1(fact(2, 29 * ww + 1536), &z())
            .unwrap();
        let j = job(&c, l);
        let pin = j.pin(&old, &z()).unwrap();
        let pair = j.run_symbolic_group_prototype(width, &z()).unwrap();
        bundle(&pair, width, LS, None);
        assert_eq!(
            (
                c.snapshot().unwrap().committed_bytes,
                c.snapshot().unwrap().host_epoch_materialized
            ),
            (7 + 17 * ww, 29 * ww + 1536)
        );
        assert_eq!(pin.as_slice(), [0; 7]);
    }
}
