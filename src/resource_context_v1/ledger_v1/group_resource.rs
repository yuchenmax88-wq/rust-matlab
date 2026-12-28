// Independent public synthetic private group resource tests.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
use std::sync::Barrier;
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
const SMALL: GroupLengthsV1 = GroupLengthsV1 {
    scratch_u32: 5,
    final_u64: 3,
    final_f64: 2,
};
const B: u128 = 60;
fn lengths(s: u64, i: u64, f: u64) -> GroupLengthsV1 {
    GroupLengthsV1 {
        scratch_u32: s,
        final_u64: i,
        final_f64: f,
    }
}
fn lim(r: u64, w: u128, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: 100,
        disk_bytes: 100,
        workers: k,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 2,
        reservations: 3,
        pins: 2,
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
        - 512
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
// Exact typed diagnostic comparison; a helper argument per frozen field.
#[allow(clippy::too_many_arguments)]
fn error(
    phase: Phase,
    role: Option<Role>,
    total: u128,
    req: Option<u128>,
    actual: Option<u64>,
    code: C,
    dimension: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
) -> GroupErrorV1 {
    GroupErrorV1 {
        phase,
        role,
        group_requested_bytes: total,
        role_requested_bytes: req,
        role_actual_capacity_bytes: actual,
        ledger: E {
            code,
            dimension,
            layer,
            need,
            cap,
            requested_capacity: u64::try_from(req.unwrap_or(total)).ok(),
            actual_capacity: actual,
            policy_error: None,
        },
    }
}
#[allow(clippy::too_many_arguments)]
fn bound(
    phase: Phase,
    role: Option<Role>,
    req: Option<u128>,
    actual: Option<u64>,
    code: C,
    dim: D,
    layer: L,
    need: u128,
    cap: u128,
) -> GroupErrorV1 {
    error(
        phase,
        role,
        B,
        req,
        actual,
        code,
        Some(dim),
        Some(layer),
        Some(need),
        Some(cap),
    )
}
fn cancelled(
    phase: Phase,
    role: Option<Role>,
    req: Option<u128>,
    actual: Option<u64>,
) -> GroupErrorV1 {
    error(
        phase,
        role,
        B,
        req,
        actual,
        C::Cancelled,
        None,
        None,
        None,
        None,
    )
}
fn fail<T>(r: G<T>, want: GroupErrorV1) {
    assert_eq!(r.err().expect("refusal"), want)
}
fn assert_pair(
    pair: &GroupPinnedPair<'_>,
    l: GroupLengthsV1,
    caps: [u64; 3],
    bytes: [u64; 3],
    w: u128,
) {
    assert_eq!(
        pair.receipt,
        GroupReceiptV1 {
            lengths: l,
            group_requested_bytes: 4 * l.scratch_u32 as u128
                + 8 * l.final_u64 as u128
                + 8 * l.final_f64 as u128,
            actual_capacity_elements: caps,
            actual_capacity_bytes: bytes,
            index_owner: pair.indices.owner_id(),
            value_owner: pair.values.owner_id(),
            work_credits: w
        }
    );
    assert!(
        pair.indices
            .as_slice()
            .iter()
            .all(|x| *x == 0x0123456789abcdef)
    );
    assert!(
        pair.values
            .as_slice()
            .iter()
            .all(|x| x.to_bits() == (-1.25f64).to_bits())
    );
    assert_eq!(
        (pair.indices.len(), pair.values.len()),
        (l.final_u64, l.final_f64)
    );
    assert_ne!(pair.indices.owner_id(), pair.values.owner_id());
}
fn state_at(l: &[(TestPoint, Snap)], e: TestPoint) -> Snap {
    l.iter().find(|(p, _)| *p == e).expect("expected event").1
}
fn role_req(role: Role) -> u128 {
    match role {
        Role::ScratchU32 => 20,
        Role::FinalU64 => 24,
        Role::FinalF64 => 16,
    }
}
const ROLES: [Role; 3] = [Role::ScratchU32, Role::FinalU64, Role::FinalF64];
#[test]
fn group_resource_public_normal() {
    let l = lim(60, 30, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let (lg, g) = logged(&c);
    let pair = j.run_group_prototype(SMALL, &z()).unwrap();
    drop(g);
    assert_pair(&pair, SMALL, [5, 3, 2], [20, 24, 16], 10);
    let lg = lg.lock().unwrap();
    assert_eq!(
        counts(state_at(&lg, TestPoint::GroupAfterReservation)),
        (0, 60, 60, 0, 0, 0, 0, 3, 2, 2)
    );
    let mut pointers = [0; 3];
    for (k, role) in ROLES.into_iter().enumerate() {
        let e = lg
            .iter()
            .find_map(|(e, s)| {
                if let TestPoint::GroupAfterNative {
                    role: r,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ptr,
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
            (e.0, e.1, e.2, e.3),
            ([5, 3, 2][k], [20, 24, 16][k], [5, 3, 2][k], [20, 24, 16][k])
        );
        pointers[k] = e.4;
        assert_eq!(
            counts(e.5),
            (0, 60, 60, 0, k as u64 + 1, k as u64, k as u64, 3, 2, 2)
        );
        let s = state_at(&lg, TestPoint::GroupAfterMaterialization { role });
        assert_eq!(
            (
                s.allocator_attempts,
                s.allocator_returns,
                s.accepted_allocations
            ),
            (k as u64 + 1, k as u64 + 1, k as u64 + 1)
        );
    }
    assert_eq!(pair.indices.as_slice().as_ptr() as usize, pointers[1]);
    assert_eq!(pair.values.as_slice().as_ptr() as usize, pointers[2]);
    let mut work = 0;
    for (k, role) in ROLES.into_iter().enumerate() {
        let n = [5, 3, 2][k];
        let b = state_at(
            &lg,
            TestPoint::GroupBeforeChunk {
                role,
                offset: 0,
                elements: n,
                work: n as u128,
            },
        );
        assert_eq!((b.work_spent, b.accepted_allocations), (work, 3));
        work += n as u128;
        let a = state_at(
            &lg,
            TestPoint::GroupActualWrite {
                role,
                offset: 0,
                elements: n,
                ptr: pointers[k],
            },
        );
        assert_eq!((a.work_spent, a.accepted_allocations), (work, 3));
    }
    assert_eq!(
        counts(state_at(&lg, TestPoint::GroupAfterScratchDrop)),
        (0, 60, 60, 10, 3, 3, 3, 3, 2, 2)
    );
    assert_eq!(
        counts(state_at(&lg, TestPoint::GroupAfterScratchRelease)),
        (0, 40, 60, 10, 3, 3, 3, 2, 2, 2)
    );
    assert_eq!(
        counts(state_at(&lg, TestPoint::GroupBeforeCommit)),
        (0, 40, 60, 10, 3, 3, 3, 2, 2, 2)
    );
    assert_eq!(
        counts(state_at(&lg, TestPoint::GroupAfterCommit)),
        (40, 0, 60, 10, 3, 3, 3, 0, 2, 2)
    );
    drop(lg);
    let a = pair.indices.share();
    let weak = Arc::downgrade(&a.inner);
    let dup = j.pin_u64(&a, &z()).unwrap();
    assert!(a.same_owner(&dup.share()));
    assert_eq!(j.snapshot().unwrap().pinned_bytes, 40);
    drop(dup);
    drop(pair);
    assert!(weak.upgrade().is_some());
    assert_eq!(c.snapshot().unwrap().committed_bytes, 24);
    drop(a);
    assert!(weak.upgrade().is_none());
    assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
    let pair = j.run_group_prototype(lengths(0, 0, 0), &z()).unwrap();
    assert_pair(&pair, lengths(0, 0, 0), [0; 3], [0; 3], 0);
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.allocator_attempts,
            s.allocator_returns,
            s.accepted_allocations,
            s.work_spent
        ),
        (6, 6, 6, 10)
    );
}
#[test]
fn group_resource_public_admission() {
    for (l, jl, s, code, dim, layer, need, cap) in [
        (
            lim(59, 100, 1),
            lim(59, 100, 1),
            slots(),
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
            60,
            59,
        ),
        (
            lim(100, 100, 1),
            lim(59, 100, 1),
            slots(),
            C::ResidentLimit,
            D::ResidentBytes,
            L::Job,
            60,
            59,
        ),
        (
            lim(100, 9, 1),
            lim(100, 9, 1),
            slots(),
            C::WorkLimit,
            D::WorkCredits,
            L::Context,
            10,
            9,
        ),
        (
            lim(100, 100, 1),
            lim(100, 9, 1),
            slots(),
            C::WorkLimit,
            D::WorkCredits,
            L::Job,
            10,
            9,
        ),
        (
            lim(1, 1, 1),
            lim(1, 1, 1),
            LedgerSlotsV1 {
                reservations: 2,
                owners: 1,
                pins: 1,
                ..slots()
            },
            C::MetadataLimit,
            D::ReservationSlots,
            L::Metadata,
            3,
            2,
        ),
        (
            lim(1, 1, 1),
            lim(1, 1, 1),
            LedgerSlotsV1 {
                owners: 1,
                pins: 1,
                ..slots()
            },
            C::MetadataLimit,
            D::OwnerSlots,
            L::Metadata,
            2,
            1,
        ),
        (
            lim(1, 1, 1),
            lim(1, 1, 1),
            LedgerSlotsV1 { pins: 1, ..slots() },
            C::MetadataLimit,
            D::PinSlots,
            L::Metadata,
            2,
            1,
        ),
    ] {
        let c = ctx(l, s);
        let j = job(&c, jl);
        let before = c.snapshot().unwrap();
        fail(
            j.run_group_prototype(SMALL, &z()),
            bound(
                Phase::Admission,
                None,
                None,
                None,
                code,
                dim,
                layer,
                need,
                cap,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
        let st = c.inner.state.lock().unwrap();
        assert!(st.reservations.iter().all(|s| s.generation == 0));
        assert!(st.owners.iter().all(|s| s.generation == 0));
        assert!(st.pins.iter().all(|s| s.generation == 0));
    }
    let l = lim(100, 100, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let before = c.snapshot().unwrap();
    fail(
        j.run_group_prototype(SMALL, &AtomicBool::new(true)),
        cancelled(Phase::Entry, None, None, None),
    );
    let cap = isize::MAX as u128;
    for role in ROLES {
        let size = if role == Role::ScratchU32 { 4 } else { 8 };
        for n in [isize::MAX as u64 / size + 1, u64::MAX] {
            let a = match role {
                Role::ScratchU32 => lengths(n, 0, 0),
                Role::FinalU64 => lengths(0, n, 0),
                Role::FinalF64 => lengths(0, 0, n),
            };
            let wide = n as u128 * size as u128;
            fail(
                j.run_group_prototype(a, &z()),
                error(
                    Phase::Admission,
                    Some(role),
                    wide,
                    Some(wide),
                    None,
                    C::Representation,
                    Some(D::ResidentBytes),
                    None,
                    Some(wide),
                    Some(cap),
                ),
            );
        }
    }
    if usize::BITS == 64 {
        let a = lengths(
            isize::MAX as u64 / 4,
            isize::MAX as u64 / 8,
            isize::MAX as u64 / 8,
        );
        let wide = 4 * a.scratch_u32 as u128 + 8 * a.final_u64 as u128 + 8 * a.final_f64 as u128;
        fail(
            j.run_group_prototype(a, &z()),
            error(
                Phase::Admission,
                None,
                wide,
                None,
                None,
                C::Representation,
                Some(D::ResidentBytes),
                None,
                Some(wide),
                Some(u64::MAX as u128),
            ),
        );
        let a = lengths(isize::MAX as u64 / 4, isize::MAX as u64 / 8, 0);
        let wide = 4 * a.scratch_u32 as u128 + 8 * a.final_u64 as u128;
        fail(
            j.run_group_prototype(a, &z()),
            error(
                Phase::Admission,
                None,
                wide,
                None,
                None,
                C::ResidentLimit,
                Some(D::ResidentBytes),
                Some(L::Context),
                Some(wide),
                Some(100),
            ),
        );
    }
    assert_eq!(c.snapshot().unwrap(), before);
    let b = base(l);
    let c = adaptive(l, b + 571);
    let j = job(&c, l);
    let before = c.snapshot().unwrap();
    fail(
        j.run_group_prototype(SMALL, &z()),
        bound(
            Phase::Admission,
            None,
            None,
            None,
            C::HeadroomLimit,
            D::HostAdditionalBytes,
            L::Observed,
            (b + 572) as u128,
            (b + 571) as u128,
        ),
    );
    assert_eq!(c.snapshot().unwrap(), before);
}
#[test]
fn group_resource_public_excess_and_rollback() {
    for cap in [87, 103, 104] {
        let l = lim(cap, 100, 1);
        let c = ctx(l, slots());
        let j = job(&c, l);
        let lg = Arc::new(Mutex::new(Vec::new()));
        let a = lg.clone();
        let cc = c.clone();
        let g = probe(move |e| {
            if let TestPoint::GroupBeforeNative { role, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(if role == Role::ScratchU32 { 3 } else { 2 }));
            }
            a.lock().unwrap().push((e, cc.snapshot().unwrap()));
        });
        let r = j.run_group_prototype(SMALL, &z());
        if cap == 104 {
            let pair = r.unwrap();
            assert_pair(&pair, SMALL, [8, 5, 4], [32, 40, 32], 10);
            assert_eq!(
                counts(c.snapshot().unwrap()),
                (72, 0, 104, 10, 3, 3, 3, 0, 2, 2)
            );
            drop(pair);
        } else {
            let (role, req, actual, need, k, pending) = if cap == 87 {
                (Role::FinalU64, 24, 40, 88, 2, 72)
            } else {
                (Role::FinalF64, 16, 32, 104, 3, 88)
            };
            fail(
                r,
                bound(
                    Phase::Actual,
                    Some(role),
                    Some(req),
                    Some(actual),
                    C::ResidentLimit,
                    D::ResidentBytes,
                    L::Context,
                    need,
                    cap as u128,
                ),
            );
            let s = c.snapshot().unwrap();
            assert_eq!(counts(s), (0, 0, pending, 0, k, k, k - 1, 0, 0, 0));
            let lg = lg.lock().unwrap();
            assert!(
                !lg.iter()
                    .any(|(e, _)| matches!(e, TestPoint::GroupActualWrite { .. }))
            );
            let dropped: Vec<_> = lg
                .iter()
                .filter_map(|(e, s)| {
                    if let TestPoint::GroupAfterVecDrop { role, prepared } = e {
                        assert!(!prepared);
                        assert_eq!(s.pending_bytes, pending);
                        Some(*role)
                    } else {
                        None
                    }
                })
                .collect();
            assert_eq!(
                dropped,
                ROLES[..k as usize]
                    .iter()
                    .rev()
                    .copied()
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                state_at(&lg, TestPoint::GroupAfterRollback).pending_bytes,
                0
            );
        }
        drop(g);
    }
    for (k, role) in ROLES.into_iter().enumerate() {
        let l = lim(100, 100, 1);
        let c = ctx(l, slots());
        let j = job(&c, l);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if let TestPoint::GroupBeforeNative {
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
            j.run_group_prototype(SMALL, &f),
            error(
                Phase::Native,
                Some(role),
                B,
                Some(role_req(role)),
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
                s.work_spent,
                s.pending_bytes
            ),
            (k as u64 + 1, k as u64, k as u64, 0, 0)
        );
    }
    let l = lim(200, 100, 1);
    let b = base(l);
    for (head, role, req, actual, need, accepted, epoch) in [
        (572, Role::ScratchU32, 20, 32, 584, 0, 0),
        (599, Role::FinalU64, 24, 40, 600, 1, 32),
        (615, Role::FinalF64, 16, 32, 616, 2, 72),
    ] {
        let c = adaptive(l, b + head);
        let j = job(&c, l);
        let f = Arc::new(z());
        let f2 = f.clone();
        let g = probe(move |e| {
            if let TestPoint::GroupBeforeNative { role: r, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(if r == Role::ScratchU32 { 3 } else { 2 }));
            }
            if matches!(e,TestPoint::GroupAfterNative{role:r,..} if r==role) {
                f2.store(true, Ordering::Release);
            }
        });
        fail(
            j.run_group_prototype(SMALL, &f),
            bound(
                Phase::Actual,
                Some(role),
                Some(req),
                Some(actual),
                C::HeadroomLimit,
                D::HostAdditionalBytes,
                L::Observed,
                (b + need) as u128,
                (b + head) as u128,
            ),
        );
        drop(g);
        let s = c.snapshot().unwrap();
        assert_eq!(
            (
                s.accepted_allocations,
                s.host_epoch_materialized,
                s.host_epoch_unmaterialized,
                s.pressure_unknown,
                s.pending_bytes
            ),
            (accepted, b + epoch, 0, true, 0)
        );
    }
}
#[test]
fn group_resource_public_cancel() {
    let l = lim(100, 100, 1);
    let b = base(l);
    let mut cases = vec![
        (
            TestPoint::GroupAfterReservation,
            Phase::Native,
            Some(Role::ScratchU32),
            None,
            0,
            0,
            0,
        ),
        (
            TestPoint::GroupBeforeScratchDrop,
            Phase::ReleaseScratch,
            Some(Role::ScratchU32),
            Some(20),
            3,
            10,
            60,
        ),
        (
            TestPoint::GroupAfterScratchDrop,
            Phase::PrepareShell,
            Some(Role::FinalU64),
            Some(24),
            3,
            10,
            60,
        ),
        (
            TestPoint::GroupAfterScratchRelease,
            Phase::PrepareShell,
            Some(Role::FinalU64),
            Some(24),
            3,
            10,
            60,
        ),
        (
            TestPoint::GroupBeforeShell {
                role: Role::FinalU64,
            },
            Phase::PrepareShell,
            Some(Role::FinalU64),
            Some(24),
            3,
            10,
            60,
        ),
        (
            TestPoint::GroupAfterShell {
                role: Role::FinalU64,
            },
            Phase::PrepareShell,
            Some(Role::FinalF64),
            Some(16),
            3,
            10,
            316,
        ),
        (
            TestPoint::GroupBeforeShell {
                role: Role::FinalF64,
            },
            Phase::PrepareShell,
            Some(Role::FinalF64),
            Some(16),
            3,
            10,
            316,
        ),
        (
            TestPoint::GroupAfterShell {
                role: Role::FinalF64,
            },
            Phase::Commit,
            None,
            None,
            3,
            10,
            572,
        ),
        (
            TestPoint::GroupBeforeCommit,
            Phase::Commit,
            None,
            None,
            3,
            10,
            572,
        ),
    ];
    for (k, role) in ROLES.into_iter().enumerate() {
        let req = role_req(role) as u64;
        let n = [5, 3, 2][k];
        let cumulative = [20, 44, 60][k];
        cases.push((
            TestPoint::GroupBeforeNative {
                role,
                requested_elements: n,
                requested_bytes: req,
            },
            Phase::Actual,
            Some(role),
            Some(req),
            k as u64 + 1,
            0,
            cumulative,
        ));
        cases.push((
            TestPoint::GroupAfterMaterialization { role },
            Phase::Actual,
            Some(role),
            Some(req),
            k as u64 + 1,
            0,
            cumulative,
        ));
        cases.push((
            TestPoint::GroupBeforeChunk {
                role,
                offset: 0,
                elements: n,
                work: n as u128,
            },
            Phase::Initialize,
            Some(role),
            Some(req),
            3,
            [0, 5, 8][k],
            60,
        ));
    }
    cases.extend([
        (
            TestPoint::GroupBeforeData {
                role: Role::ScratchU32,
                offset: 0,
                elements: 5,
                work: 5,
            },
            Phase::Initialize,
            Some(Role::FinalU64),
            Some(24),
            3,
            5,
            60,
        ),
        (
            TestPoint::GroupBeforeData {
                role: Role::FinalU64,
                offset: 0,
                elements: 3,
                work: 3,
            },
            Phase::Initialize,
            Some(Role::FinalF64),
            Some(16),
            3,
            8,
            60,
        ),
        (
            TestPoint::GroupBeforeData {
                role: Role::FinalF64,
                offset: 0,
                elements: 2,
                work: 2,
            },
            Phase::ReleaseScratch,
            Some(Role::ScratchU32),
            Some(20),
            3,
            10,
            60,
        ),
    ]);
    for (cut, phase, role, actual, attempts, work, epoch) in cases {
        let c = adaptive(l, b + 572);
        let j = job(&c, l);
        let f = Arc::new(z());
        let f2 = f.clone();
        let a = Arc::new(Mutex::new(Vec::new()));
        let a2 = a.clone();
        let cc = c.clone();
        let g = probe(move |e| {
            a2.lock().unwrap().push((e, cc.snapshot().unwrap()));
            if e == cut {
                f2.store(true, Ordering::Release);
            }
        });
        fail(
            j.run_group_prototype(SMALL, &f),
            cancelled(phase, role, role.map(role_req), actual),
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
            (attempts, attempts, attempts, work, b + epoch, 0, 0, 0)
        );
        let a = a.lock().unwrap();
        let ds: Vec<_> = a
            .iter()
            .filter_map(|(e, s)| {
                if let TestPoint::GroupAfterVecDrop { role, .. } = e {
                    Some((*role, s.pending_bytes))
                } else {
                    None
                }
            })
            .collect();
        assert!(ds.windows(2).all(|w| w[0].1 == w[1].1));
        assert!(
            a.iter()
                .any(|(e, s)| *e == TestPoint::GroupAfterRollback && s.pending_bytes == 0)
        );
    }
    let c = adaptive(l, b + 572);
    let j = job(&c, l);
    let f = Arc::new(z());
    let f2 = f.clone();
    let g = probe(move |e| {
        if e == TestPoint::GroupAfterCommit {
            f2.store(true, Ordering::Release)
        }
    });
    let pair = j.run_group_prototype(SMALL, &f).unwrap();
    drop(g);
    assert_pair(&pair, SMALL, [5, 3, 2], [20, 24, 16], 10);
    assert_eq!(c.snapshot().unwrap().host_epoch_materialized, b + 572);
}
#[test]
fn group_resource_public_chunk_and_race() {
    let big = lengths(257, 513, 255);
    let l = lim(7172, 1025, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let (lg, g) = logged(&c);
    let pair = j.run_group_prototype(big, &z()).unwrap();
    drop(g);
    assert_pair(&pair, big, [257, 513, 255], [1028, 4104, 2040], 1025);
    let lg = lg.lock().unwrap();
    let got: Vec<_> = lg
        .iter()
        .filter_map(|(e, s)| {
            if let TestPoint::GroupActualWrite {
                role,
                offset,
                elements,
                ..
            } = e
            {
                Some((*role, *offset, *elements, s.work_spent))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        got,
        [
            (Role::ScratchU32, 0, 256, 256),
            (Role::ScratchU32, 256, 1, 257),
            (Role::FinalU64, 0, 256, 513),
            (Role::FinalU64, 256, 256, 769),
            (Role::FinalU64, 512, 1, 770),
            (Role::FinalF64, 0, 255, 1025)
        ]
    );
    assert_eq!(
        state_at(&lg, TestPoint::GroupAfterScratchRelease).pending_bytes,
        6144
    );
    let l = lim(60, 10, 2);
    let c = ctx(
        l,
        LedgerSlotsV1 {
            owners: 3,
            pins: 3,
            reservations: 4,
            ..slots()
        },
    );
    let j = job(&c, lim(60, 10, 1));
    let other = job(&c, lim(60, 10, 1));
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            let e = other.allocate_zeroed(1, &z()).err().unwrap();
            assert_eq!(
                (e.code, e.dimension, e.layer, e.need, e.cap),
                (
                    C::ResidentLimit,
                    Some(D::ResidentBytes),
                    Some(L::Context),
                    Some(61),
                    Some(60)
                )
            );
            b.wait();
        });
        let g = probe(move |e| {
            if e == TestPoint::GroupAfterReservation {
                b2.wait();
                b2.wait();
            }
        });
        let pair = j.run_group_prototype(SMALL, &z()).unwrap();
        drop(g);
        assert_pair(&pair, SMALL, [5, 3, 2], [20, 24, 16], 10);
    });
    let l = lim(60, 10, 2);
    let c = ctx(l, slots());
    let j = job(&c, lim(60, 10, 1));
    let other = job(&c, lim(60, 10, 1));
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            other.debit_work(5, &z()).unwrap();
            b.wait();
        });
        let g = probe(move |e| {
            if e == (TestPoint::GroupBeforeChunk {
                role: Role::FinalU64,
                offset: 0,
                elements: 3,
                work: 3,
            }) {
                b2.wait();
                b2.wait();
            }
        });
        fail(
            j.run_group_prototype(SMALL, &z()),
            bound(
                Phase::Initialize,
                Some(Role::FinalU64),
                Some(24),
                Some(24),
                C::WorkLimit,
                D::WorkCredits,
                L::Context,
                13,
                10,
            ),
        );
        drop(g);
    });
    assert_eq!(
        counts(c.snapshot().unwrap()),
        (0, 0, 60, 10, 3, 3, 3, 0, 0, 0)
    );
    assert_eq!(j.snapshot().unwrap().work_spent, 5);
}
#[test]
fn group_resource_public_generation_and_commit() {
    let l = lim(100, 100, 1);
    let c = ctx(l, slots());
    let j = job(&c, l);
    {
        let mut st = c.inner.state.lock().unwrap();
        for s in &mut st.reservations {
            s.generation = u64::MAX - 1;
        }
        for s in &mut st.owners {
            s.generation = u64::MAX - 1;
        }
        for s in &mut st.pins {
            s.generation = u64::MAX - 1;
        }
    }
    let pair = j.run_group_prototype(SMALL, &z()).unwrap();
    assert_eq!(pair.indices.owner_id().generation, u64::MAX);
    drop(pair);
    let s = c.snapshot().unwrap();
    assert_eq!(
        (s.retired_reservations, s.retired_owners, s.retired_pins),
        (3, 2, 2)
    );
    fail(
        j.run_group_prototype(SMALL, &z()),
        bound(
            Phase::Admission,
            None,
            None,
            None,
            C::MetadataLimit,
            D::ReservationSlots,
            L::Metadata,
            6,
            3,
        ),
    );
    assert_eq!(c.snapshot().unwrap(), s);
    let c = ctx(l, slots());
    let j = job(&c, l);
    let cc = c.clone();
    let g = probe(move |e| {
        if e == TestPoint::GroupBeforeCommit {
            let mut s = cc.inner.state.lock().unwrap();
            let owner = s.owners[1].entry.as_mut().unwrap();
            owner.capacity += 8;
        }
    });
    let e = j.run_group_prototype(SMALL, &z()).err().unwrap();
    drop(g);
    assert_eq!(
        (e.phase, e.role, e.ledger.code),
        (Phase::Commit, None, C::Unavailable)
    );
    let s = c.inner.state.lock().unwrap();
    assert_eq!(s.health, H::InvariantUnavailable);
    assert_eq!(s.committed, 0);
    assert!(
        s.owners
            .iter()
            .all(|x| x.entry.is_none_or(|o| !o.committed))
    );
    assert!(s.pins.iter().all(|x| x.entry.is_none_or(|p| !p.live)));
}

#[test]
fn group_resource_public_actual_metadata() {
    let roles = [
        size_of::<ContextInner>()
            + size_of::<GroupRequestV1>() * 2
            + size_of::<GroupReservation<'static>>()
            + size_of::<ResolvedResourcePolicyV1>() * 2
            + size_of::<JobEntry>() * 2
            + size_of::<ReservationEntry>() * 3
            + size_of::<OwnerEntry>() * 2
            + size_of::<PinEntry>() * 2
            + size_of::<GroupErrorV1>() * 2
            + size_of::<E>() * 3
            + size_of::<[Key; 7]>()
            + size_of::<[u64; 3]>()
            + size_of::<[u128; 8]>()
            + size_of::<[usize; 24]>(),
        size_of::<ContextInner>()
            + size_of::<GroupDraft<'static>>()
            + size_of::<GroupReceiptV1>()
            + size_of::<Reservation<'static>>()
            + size_of::<ResolvedResourcePolicyV1>() * 2
            + size_of::<JobEntry>() * 2
            + size_of::<ReservationEntry>() * 3
            + size_of::<OwnerEntry>() * 2
            + size_of::<PinEntry>() * 2
            + size_of::<GroupErrorV1>() * 2
            + size_of::<E>() * 3
            + size_of::<RoleRecord>() * 3
            + size_of::<Vec<u32>>()
            + size_of::<Vec<u64>>()
            + size_of::<Vec<f64>>()
            + size_of::<[u128; 8]>()
            + size_of::<[usize; 24]>(),
        size_of::<ContextInner>()
            + size_of::<GroupDraft<'static>>()
            + size_of::<GroupPinnedPair<'static>>()
            + size_of::<OwnerInner<u64>>()
            + size_of::<OwnerInner<f64>>()
            + size_of::<GroupReceiptV1>()
            + size_of::<Reservation<'static>>()
            + size_of::<JobEntry>() * 2
            + size_of::<ReservationEntry>() * 3
            + size_of::<OwnerEntry>() * 2
            + size_of::<PinEntry>() * 2
            + size_of::<RoleRecord>() * 3
            + size_of::<GroupErrorV1>() * 2
            + size_of::<E>() * 3
            + size_of::<[Key; 4]>()
            + size_of::<[u64; 10]>()
            + size_of::<[usize; 24]>(),
    ];
    let each = [
        size_of::<OwnerInner<u64>>()
            + 2 * size_of::<usize>()
            + std::mem::align_of::<OwnerInner<u64>>(),
        size_of::<OwnerInner<f64>>()
            + 2 * size_of::<usize>()
            + std::mem::align_of::<OwnerInner<f64>>(),
    ];
    let tables = [
        size_of::<Slot<JobEntry>>(),
        size_of::<Slot<OwnerEntry>>(),
        size_of::<Slot<ReservationEntry>>(),
        size_of::<Slot<PinEntry>>(),
    ];
    assert!(roles.into_iter().all(|v| v <= 4096));
    assert!(each.into_iter().all(|v| v <= 256));
    eprintln!("GROUP_ACTUAL_METADATA roles={roles:?} owner={each:?} table_slots={tables:?}");
}

#[test]
fn group_resource_public_adaptive_priority_and_recovery() {
    // Distinct original fixture: finite project cap wins over observed one-short.
    let l = lim(100, 100, 1);
    let b = base(l);
    let c = adaptive(l, b + 615);
    let j = job(&c, l);
    let g = probe(|e| {
        if let TestPoint::GroupBeforeNative { role, .. } = e {
            TEST_RESERVE_EXTRA.with(|q| q.set(if role == Role::ScratchU32 { 3 } else { 2 }));
        }
    });
    fail(
        j.run_group_prototype(SMALL, &z()),
        bound(
            Phase::Actual,
            Some(Role::FinalF64),
            Some(16),
            Some(32),
            C::ResidentLimit,
            D::ResidentBytes,
            L::Context,
            104,
            100,
        ),
    );
    drop(g);
    let ss = c.snapshot().unwrap();
    assert_eq!(
        (
            ss.host_epoch_materialized,
            ss.host_epoch_unmaterialized,
            ss.pressure_unknown,
            ss.pending_bytes
        ),
        (b + 72, 0, true, 0)
    );

    // Fresh mock fact does not double count old retained owner or stale group epoch.
    let l = lim(67, 100, 1);
    let s = LedgerSlotsV1 {
        owners: 3,
        pins: 3,
        ..slots()
    };
    let b = quote_resource_context_v1(ResourceRequestV1::ExplicitV1(l), s)
        .unwrap()
        .metadata
        .metadata_bytes
        - 768;
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: l,
            host_headroom: 0,
            disk_headroom: 0,
            facts: fact(1, b + 835),
        },
        s,
        &z(),
    )
    .unwrap();
    let old = {
        let j = job(&c, l);
        let x = j.allocate_zeroed(7, &z()).unwrap().0;
        let share = x.share();
        let g = probe(|e| {
            if matches!(
                e,
                TestPoint::GroupBeforeNative {
                    role: Role::ScratchU32,
                    ..
                }
            ) {
                TEST_RESERVE_EXTRA.with(|q| q.set(3));
            }
        });
        // Context cap also one-short for returned extra in this retained-owner scenario.
        fail(
            j.run_group_prototype(SMALL, &z()),
            bound(
                Phase::Actual,
                Some(Role::ScratchU32),
                Some(20),
                Some(32),
                C::ResidentLimit,
                D::ResidentBytes,
                L::Context,
                79,
                67,
            ),
        );
        drop(g);
        let ss = c.snapshot().unwrap();
        assert_eq!(
            (
                ss.committed_bytes,
                ss.host_epoch_materialized,
                ss.host_epoch_unmaterialized,
                ss.pressure_unknown
            ),
            (7, b + 263, 0, true)
        );
        share
    };
    c.refresh_observation_v1(fact(2, 572), &z()).unwrap();
    assert_eq!(c.snapshot().unwrap().host_epoch_materialized, 0);
    let j = job(&c, l);
    let x = j.pin(&old, &z()).unwrap();
    let pair = j.run_group_prototype(SMALL, &z()).unwrap();
    assert_pair(&pair, SMALL, [5, 3, 2], [20, 24, 16], 10);
    assert_eq!(
        (
            c.snapshot().unwrap().committed_bytes,
            c.snapshot().unwrap().host_epoch_materialized
        ),
        (47, 572)
    );
    assert_eq!(x.as_slice(), [0; 7]);
    drop(pair);
    drop(x);
    drop(old);
    assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
    assert_eq!(c.snapshot().unwrap().host_epoch_materialized, 572);
}
