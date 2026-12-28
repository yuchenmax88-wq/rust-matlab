// Independent actual retained structure and atomic pin set resource controls.
// Public synthetic cases only; no mathematical symbolic claim.
#![allow(clippy::result_large_err)]
use super::*;
use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
use std::sync::Barrier;
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn lim(r: u64, w: u128, p: u64, k: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: 100,
        workers: k,
    }
}
fn slots(pins: u32) -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 3,
        owners: 20,
        reservations: 12,
        pins,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(l: ResourceLimitsV1, pins: u32) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(pins), &z()).unwrap()
}
fn job(c: &ResourceContextV1, r: u64) -> JobBudgetV1 {
    c.open_job(lim(r, 100000, 100000, 1), &z()).unwrap()
}
fn shape(rows: u64, cols: u64) -> CscShapeV1 {
    CscShapeV1 { rows, cols }
}
fn source(j: &JobBudgetV1) -> (PinnedU64V1<'_>, PinnedU64V1<'_>, PinnedF64V1<'_>) {
    (
        j.import_u64(&[0, 1, 2, 3], &z()).unwrap().0,
        j.import_u64(&[0, 1, 2], &z()).unwrap().0,
        j.import_f64(&[2., 2., 2.], &z()).unwrap().0,
    )
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|x| x.set(0));
        TEST_PLAN_PIN_CANCEL_BEFORE_COMMIT.with(|x| x.set(false));
        TEST_PLAN_RETAIN_CANCEL_BEFORE_SHARE.with(|x| x.set(false));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
fn owner_capacity<T: NativeElement>(owner: &Arc<OwnerInner<T>>) -> u64 {
    let v = owner.bytes.as_ref().expect("actual native owner");
    let measured = v.capacity() as u128 * size_of::<T>() as u128;
    assert_eq!(owner.capacity as u128, measured);
    assert!(owner.committed);
    owner.capacity
}
fn measured(p: &TrackedSymbolicPlanPrototypeV1) -> u64 {
    let source = owner_capacity(&p.source.ptr.inner)
        + if Arc::ptr_eq(&p.source.ptr.inner, &p.source.rows.inner) {
            0
        } else {
            owner_capacity(&p.source.rows.inner)
        };
    let finals: u64 = match &p.owners {
        PlanOwnersV1::Compact(x) => x.iter().map(owner_capacity).sum(),
        PlanOwnersV1::Wide(x) => x.iter().map(owner_capacity).sum(),
    };
    let n = source + finals;
    assert_eq!(p.distinct_backing_bytes(), n as u128);
    n
}
fn first(v: &TrackedSymbolicPlanPrototypeV1) -> Key {
    v.source.ptr.inner.id
}
fn error(
    code: C,
    dimension: Option<D>,
    layer: Option<L>,
    need: Option<u128>,
    cap: Option<u128>,
    role: Option<PinRoleV1>,
) -> PinPlanErrorV1 {
    PinPlanErrorV1 {
        role,
        ledger: E {
            code,
            dimension,
            layer,
            need,
            cap,
            requested_capacity: None,
            actual_capacity: None,
            policy_error: None,
        },
    }
}
fn cancelled() -> PinPlanErrorV1 {
    error(C::Cancelled, None, None, None, None, None)
}
fn fail<T>(r: Result<T, PinPlanErrorV1>, e: PinPlanErrorV1) {
    assert_eq!(r.err().expect("expected refusal"), e)
}
fn pin_refs(c: &ResourceContextV1, j: &JobBudgetV1, k: Key) -> u64 {
    let s = c.inner.state.lock().unwrap();
    s.pins
        .iter()
        .filter_map(|slot| slot.entry)
        .find(|p| p.job == j.key && p.owner == k && p.live)
        .map_or(0, |p| p.ref_count)
}
fn actual_caps(c: &ResourceContextV1) -> Vec<(u64, u64, bool)> {
    let s = c.inner.state.lock().unwrap();
    s.pins
        .iter()
        .map(|p| (p.generation, p.entry.map_or(0, |v| v.ref_count), p.retired))
        .collect()
}
fn same_ledger_except_pins(c: &ResourceContextV1, mut before: ResourceContextSnapshotV1) {
    let after = c.snapshot().unwrap();
    before.live_pin_slots = after.live_pin_slots;
    before.retired_pins = after.retired_pins;
    assert_eq!(after, before);
}
fn make(
    c: &ResourceContextV1,
    width: SymbolicGroupWidthV1,
    alias: bool,
) -> TrackedSymbolicPlanPrototypeV1 {
    let j = job(c, 2000);
    if alias {
        let p = j.import_u64(&[0, 2], &z()).unwrap().0;
        let v = j.import_f64(&[1., 2.], &z()).unwrap().0;
        let view = j.validate_csc(shape(3, 1), &p, &p, &v, &z()).unwrap();
        j.run_symbolic_group_plan_prototype(&view, width, &z())
            .unwrap()
    } else {
        let (p, r, v) = source(&j);
        let view = j.validate_csc(shape(3, 3), &p, &r, &v, &z()).unwrap();
        j.run_symbolic_group_plan_prototype(&view, width, &z())
            .unwrap()
    }
}
fn verify_pin(p: &PinnedSymbolicPlanPrototypeV1<'_>, alias: bool) {
    assert_eq!(
        p.source[0].as_slice(),
        if alias {
            &[0, 2][..]
        } else {
            &[0, 1, 2, 3][..]
        }
    );
    assert_eq!(
        p.source[1].as_slice(),
        if alias { &[0, 2][..] } else { &[0, 1, 2][..] }
    );
    let numbers = [1u64, 2, 7, 8, 9, 10];
    let lengths = [3, 3, 4, 3, 4, 0];
    match &p.owners {
        PlanPinsV1::Compact(x) => {
            for i in 0..6 {
                assert_eq!(x[i].as_slice().len(), lengths[i]);
                assert!(x[i].as_slice().iter().all(|a| *a as u64 == numbers[i]));
            }
        }
        PlanPinsV1::Wide(x) => {
            for i in 0..6 {
                assert_eq!(x[i].as_slice().len(), lengths[i]);
                assert!(x[i].as_slice().iter().all(|a| *a == numbers[i]));
            }
        }
    }
}
#[test]
fn plan_resource_public_retention_lifecycle() {
    for width in [
        SymbolicGroupWidthV1::CompactU32,
        SymbolicGroupWidthV1::WideU64,
    ] {
        let c = ctx(lim(2000, 100000, 100000, 3), 12);
        let (plan, pw, rw, vw) = {
            let j = job(&c, 2000);
            let (p, r, v) = source(&j);
            let pw = Arc::downgrade(&p.owner.inner);
            let rw = Arc::downgrade(&r.owner.inner);
            let vw = Arc::downgrade(&v.owner.inner);
            let before = (
                Arc::strong_count(&p.owner.inner),
                Arc::strong_count(&r.owner.inner),
                Arc::strong_count(&v.owner.inner),
            );
            let view = j.validate_csc(shape(3, 3), &p, &r, &v, &z()).unwrap();
            assert_eq!(
                (
                    Arc::strong_count(&p.owner.inner),
                    Arc::strong_count(&r.owner.inner),
                    Arc::strong_count(&v.owner.inner)
                ),
                before
            );
            let snap = c.snapshot().unwrap();
            let pin_state = actual_caps(&c);
            let seen = Arc::new(AtomicBool::new(false));
            let a = seen.clone();
            let g = probe(move |e| {
                if matches!(e, TestPoint::PlanRetainAfterSuccess) {
                    a.store(true, Ordering::Release)
                }
                assert!(!matches!(
                    e,
                    TestPoint::CscActualRead { .. }
                        | TestPoint::AfterNative { .. }
                        | TestPoint::U64AfterNative { .. }
                        | TestPoint::F64AfterNative { .. }
                ));
            });
            let ret = j.retain_structure(&view, &z()).unwrap();
            drop(g);
            assert!(seen.load(Ordering::Acquire));
            assert_eq!(c.snapshot().unwrap(), snap);
            assert_eq!(actual_caps(&c), pin_state);
            assert_eq!(
                (
                    Arc::strong_count(&p.owner.inner),
                    Arc::strong_count(&r.owner.inner),
                    Arc::strong_count(&v.owner.inner)
                ),
                (before.0 + 1, before.1 + 1, before.2)
            );
            assert_eq!((ret.shape, ret.nnz), (shape(3, 3), 3));
            assert!(ret.ptr.same_owner(&p.share()));
            assert!(ret.rows.same_owner(&r.share()));
            drop(ret);
            let plan = j
                .run_symbolic_group_plan_prototype(&view, width, &z())
                .unwrap();
            assert!(plan.source.ptr.same_owner(&p.share()));
            assert!(plan.source.rows.same_owner(&r.share()));
            assert_eq!(Arc::strong_count(&v.owner.inner), before.2);
            assert_eq!(j.snapshot().unwrap().distinct_pins, 3);
            let value_id = v.owner_id();
            let prior = c.snapshot().unwrap().committed_bytes;
            let vc = v.capacity_bytes();
            let cc = c.clone();
            let seen = Arc::new(AtomicBool::new(false));
            let marked = seen.clone();
            let g = probe(move |e| {
                if e == (TestPoint::AfterVecDrop {
                    owner: Some(value_id),
                }) {
                    assert_eq!(cc.snapshot().unwrap().committed_bytes, prior);
                    marked.store(true, Ordering::Release);
                }
            });
            drop(v);
            drop(g);
            assert!(seen.load(Ordering::Acquire));
            assert_eq!(c.snapshot().unwrap().committed_bytes, prior - vc);
            (plan, pw, rw, vw)
        };
        assert!(vw.upgrade().is_none());
        assert!(pw.upgrade().is_some());
        assert!(rw.upgrade().is_some());
        let bytes = measured(&plan);
        eprintln!("PLAN_LIFECYCLE_MEASURED width={width:?} bytes={bytes}");
        assert_eq!(c.snapshot().unwrap().committed_bytes, bytes);
        assert_eq!(c.snapshot().unwrap().live_owners, 8);
        assert_eq!(c.snapshot().unwrap().live_pin_slots, 0);
        {
            let j = job(&c, bytes - 1);
            let before = c.snapshot().unwrap();
            fail(
                j.pin_plan_prototype(&plan, &z()),
                error(
                    C::ResidentLimit,
                    Some(D::ResidentBytes),
                    Some(L::Job),
                    Some(bytes as u128),
                    Some((bytes - 1) as u128),
                    None,
                ),
            );
            assert_eq!(c.snapshot().unwrap(), before);
        }
        let j = job(&c, bytes);
        let before = c.snapshot().unwrap();
        let p = j.pin_plan_prototype(&plan, &z()).unwrap();
        same_ledger_except_pins(&c, before);
        verify_pin(&p, false);
        assert_eq!(j.snapshot().unwrap().pinned_bytes, bytes);
        assert_eq!(j.snapshot().unwrap().distinct_pins, 8);
        drop(plan);
        assert!(pw.upgrade().is_some());
        verify_pin(&p, false);
        drop(p);
        assert!(pw.upgrade().is_none());
        assert!(rw.upgrade().is_none());
        assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
    }
}
#[test]
fn plan_resource_public_atomic_caps_and_refs() {
    let c = ctx(lim(2000, 100000, 100000, 3), 9);
    let p = make(&c, SymbolicGroupWidthV1::CompactU32, false);
    let bytes = measured(&p);
    {
        let j = job(&c, bytes - 1);
        let before = c.snapshot().unwrap();
        let gens = actual_caps(&c);
        fail(
            j.pin_plan_prototype(&p, &z()),
            error(
                C::ResidentLimit,
                Some(D::ResidentBytes),
                Some(L::Job),
                Some(bytes as u128),
                Some((bytes - 1) as u128),
                None,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
        assert_eq!(actual_caps(&c), gens);
    }
    let other = job(&c, 2000);
    let a = other.allocate_zeroed(0, &z()).unwrap().0;
    let b = other.allocate_zeroed(0, &z()).unwrap().0;
    {
        let j = job(&c, bytes - 1);
        let before = c.snapshot().unwrap();
        let gens = actual_caps(&c);
        fail(
            j.pin_plan_prototype(&p, &z()),
            error(
                C::MetadataLimit,
                Some(D::PinSlots),
                Some(L::Metadata),
                Some(10),
                Some(9),
                None,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
        assert_eq!(actual_caps(&c), gens);
    }
    drop(b);
    {
        let j = job(&c, bytes);
        let before = c.snapshot().unwrap();
        let pin = j.pin_plan_prototype(&p, &z()).unwrap();
        verify_pin(&pin, false);
        same_ledger_except_pins(&c, before);
        let ids = p.owner_ids();
        let gens = actual_caps(&c);
        for k in ids {
            assert_eq!(pin_refs(&c, &j, k), 1);
        }
        let q = j.pin_plan_prototype(&p, &z()).unwrap();
        assert_eq!(j.snapshot().unwrap().pinned_bytes, bytes);
        assert_eq!(j.snapshot().unwrap().distinct_pins, 8);
        for k in ids {
            assert_eq!(pin_refs(&c, &j, k), 2);
        }
        assert_eq!(
            actual_caps(&c).iter().map(|x| x.0).collect::<Vec<_>>(),
            gens.iter().map(|x| x.0).collect::<Vec<_>>()
        );
        drop(pin);
        for k in ids {
            assert_eq!(pin_refs(&c, &j, k), 1);
        }
        drop(q);
        assert_eq!(j.snapshot().unwrap().pinned_bytes, 0);
    }
    drop(a);
    drop(other);
    {
        let j = job(&c, bytes - 1);
        let a = j.pin_u64(&p.source.ptr, &z()).unwrap();
        let b = j.pin_u64(&p.source.rows, &z()).unwrap();
        let before = c.snapshot().unwrap();
        let keys = actual_caps(&c);
        fail(
            j.pin_plan_prototype(&p, &z()),
            error(
                C::ResidentLimit,
                Some(D::ResidentBytes),
                Some(L::Job),
                Some(bytes as u128),
                Some((bytes - 1) as u128),
                None,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
        assert_eq!(actual_caps(&c), keys);
        assert_eq!(pin_refs(&c, &j, a.owner_id()), 1);
        assert_eq!(pin_refs(&c, &j, b.owner_id()), 1);
    }
    {
        let j = job(&c, bytes);
        let a = j.pin_u64(&p.source.ptr, &z()).unwrap();
        let b = j.pin_u64(&p.source.rows, &z()).unwrap();
        let q = j.pin_plan_prototype(&p, &z()).unwrap();
        assert_eq!(j.snapshot().unwrap().pinned_bytes, bytes);
        assert_eq!(
            (
                pin_refs(&c, &j, a.owner_id()),
                pin_refs(&c, &j, b.owner_id())
            ),
            (2, 2)
        );
        drop(q);
        assert_eq!(
            (
                pin_refs(&c, &j, a.owner_id()),
                pin_refs(&c, &j, b.owner_id())
            ),
            (1, 1)
        );
    }
}
#[test]
fn plan_resource_public_alias_and_jobs() {
    let c = ctx(lim(4000, 100000, 100000, 3), 16);
    let p = make(&c, SymbolicGroupWidthV1::CompactU32, true);
    let bytes = measured(&p);
    assert!(p.source.ptr.same_owner(&p.source.rows));
    assert_eq!(p.owner_ids()[0], p.owner_ids()[1]);
    {
        let j = job(&c, bytes);
        let a = j.pin_plan_prototype(&p, &z()).unwrap();
        verify_pin(&a, true);
        assert_eq!(j.snapshot().unwrap().distinct_pins, 7);
        assert_eq!(pin_refs(&c, &j, first(&p)), 2);
        let b = j.pin_u64(&p.source.ptr, &z()).unwrap();
        assert_eq!(pin_refs(&c, &j, first(&p)), 3);
        drop(a);
        assert_eq!(pin_refs(&c, &j, first(&p)), 1);
        drop(b);
        assert_eq!(j.snapshot().unwrap().pinned_bytes, 0);
    }
    let x = make(&c, SymbolicGroupWidthV1::WideU64, false);
    let bytes = measured(&x);
    let a = job(&c, bytes);
    let b = job(&c, bytes);
    let pa = a.pin_plan_prototype(&x, &z()).unwrap();
    let pb = b.pin_plan_prototype(&x, &z()).unwrap();
    assert_eq!(
        (
            a.snapshot().unwrap().pinned_bytes,
            b.snapshot().unwrap().pinned_bytes
        ),
        (bytes, bytes)
    );
    drop(pa);
    assert_eq!(a.snapshot().unwrap().pinned_bytes, 0);
    verify_pin(&pb, false);
    drop(pb);
}
#[test]
fn plan_resource_public_cancellation_and_authority() {
    let c = ctx(lim(2000, 100000, 100000, 3), 16);
    let j = job(&c, 2000);
    let other = job(&c, 2000);
    let (p, r, v) = source(&j);
    let view = j.validate_csc(shape(3, 3), &p, &r, &v, &z()).unwrap();
    let before = c.snapshot().unwrap();
    let a = other.retain_structure(&view, &z()).err().unwrap();
    assert!(a.role.is_none());
    assert!(matches!(a.code, PlanAuthorityCodeV1::WrongJob));
    assert_eq!(c.snapshot().unwrap(), before);
    let foreign = ctx(lim(2000, 100000, 100000, 1), 12);
    let fj = job(&foreign, 2000);
    let e = fj.retain_structure(&view, &z()).err().unwrap();
    assert!(e.role.is_none());
    assert!(matches!(e.code, PlanAuthorityCodeV1::ForeignContext));
    for cut in [0, 1, 2] {
        let f = Arc::new(z());
        let f2 = f.clone();
        let b = c.snapshot().unwrap();
        let refs = Arc::strong_count(&p.owner.inner);
        let g = probe(move |e| {
            if cut == 1 && e == TestPoint::PlanRetainBeforeLock {
                f2.store(true, Ordering::Release)
            }
            if cut == 2 && e == TestPoint::PlanRetainAfterSuccess {
                f2.store(true, Ordering::Release)
            }
        });
        if cut == 0 {
            TEST_PLAN_RETAIN_CANCEL_BEFORE_SHARE.with(|x| x.set(true));
        }
        let a = j.retain_structure(&view, &f);
        if cut == 2 {
            drop(a.unwrap());
        } else {
            let e = a.err().unwrap();
            assert!(matches!(
                e.code,
                PlanAuthorityCodeV1::Ledger(E {
                    code: C::Cancelled,
                    ..
                })
            ));
        }
        drop(g);
        assert_eq!(c.snapshot().unwrap(), b);
        assert_eq!(Arc::strong_count(&p.owner.inner), refs);
    }
    let plan = j
        .run_symbolic_group_plan_prototype(&view, SymbolicGroupWidthV1::CompactU32, &z())
        .unwrap();
    fail(
        fj.pin_plan_prototype(&plan, &z()),
        error(
            C::ForeignOwner,
            None,
            None,
            None,
            None,
            Some(PinRoleV1::SourcePtr),
        ),
    );
    for cut in [0, 1, 2] {
        let f = Arc::new(z());
        let f2 = f.clone();
        let before = c.snapshot().unwrap();
        let keys = actual_caps(&c);
        let g = probe(move |e| {
            if cut == 1 && e == TestPoint::PlanPinBeforeLock {
                f2.store(true, Ordering::Release)
            }
            if cut == 2 && e == TestPoint::PlanPinAfterCommit {
                f2.store(true, Ordering::Release)
            }
        });
        if cut == 0 {
            TEST_PLAN_PIN_CANCEL_BEFORE_COMMIT.with(|x| x.set(true));
        }
        let q = other.pin_plan_prototype(&plan, &f);
        if cut == 2 {
            verify_pin(&q.unwrap(), false);
        } else {
            fail(q, cancelled());
        }
        drop(g);
        if cut != 2 {
            assert_eq!(c.snapshot().unwrap(), before);
            assert_eq!(actual_caps(&c), keys);
        } else {
            same_ledger_except_pins(&c, before);
        }
    }
}
#[test]
fn plan_resource_public_pressure_generation_overflow() {
    let l = lim(2000, 100000, 100000, 3);
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: l,
            host_headroom: 0,
            disk_headroom: 0,
            facts: facts(1, 100000),
        },
        slots(16),
        &z(),
    )
    .unwrap();
    let p = make(&c, SymbolicGroupWidthV1::CompactU32, false);
    let bytes = measured(&p);
    c.refresh_observation_v1(facts(2, 264), &z()).unwrap();
    let j = job(&c, 2000);
    TEST_RESERVE_EXTRA.with(|q| q.set(1));
    let g = probe(|_| {});
    let F64ErrorV1::Ledger(e) = j.allocate_f64_fill(1, 2.0, &z()).err().unwrap() else {
        panic!("ledger error");
    };
    assert_eq!(
        (e.code, e.need, e.cap),
        (C::HeadroomLimit, Some(272), Some(264))
    );
    drop(g);
    assert!(c.snapshot().unwrap().pressure_unknown);
    let before = c.snapshot().unwrap();
    let q = j.pin_plan_prototype(&p, &z()).unwrap();
    same_ledger_except_pins(&c, before);
    assert_eq!(j.snapshot().unwrap().pinned_bytes, bytes);
    let k = first(&p);
    {
        let mut s = c.inner.state.lock().unwrap();
        let x = s
            .pins
            .iter_mut()
            .find(|a| a.entry.is_some_and(|p| p.job == j.key && p.owner == k))
            .unwrap();
        let e = x.entry.as_mut().unwrap();
        e.ref_count = u64::MAX;
    };
    let before = actual_caps(&c);
    let e = j.pin_plan_prototype(&p, &z()).err().unwrap();
    assert_eq!(
        (e.role, e.ledger.code, e.ledger.dimension, e.ledger.layer),
        (
            Some(PinRoleV1::SourcePtr),
            C::Overflow,
            Some(D::PinSlots),
            Some(L::Job)
        )
    );
    assert_eq!(actual_caps(&c), before);
    {
        let mut s = c.inner.state.lock().unwrap();
        s.pins
            .iter_mut()
            .find(|a| a.entry.is_some_and(|p| p.job == j.key && p.owner == k))
            .unwrap()
            .entry
            .as_mut()
            .unwrap()
            .ref_count = 1;
    }
    drop(q);
    drop(j);
    let c = ctx(l, 9);
    let p = make(&c, SymbolicGroupWidthV1::CompactU32, false);
    let j = job(&c, 2000);
    {
        let mut s = c.inner.state.lock().unwrap();
        for x in &mut s.pins[..8] {
            x.generation = u64::MAX - 1;
        }
    }
    let q = j.pin_plan_prototype(&p, &z()).unwrap();
    drop(q);
    assert_eq!(c.snapshot().unwrap().retired_pins, 8);
    let before = actual_caps(&c);
    fail(
        j.pin_plan_prototype(&p, &z()),
        error(
            C::MetadataLimit,
            Some(D::PinSlots),
            Some(L::Metadata),
            Some(16),
            Some(9),
            None,
        ),
    );
    assert_eq!(actual_caps(&c), before);
}
fn facts(id: u64, host: u64) -> Facts {
    Facts {
        observation_id: id,
        address_remaining: Fact::Known(host),
        process_group_remaining: Fact::NotApplicable,
        commit_remaining: Fact::NotApplicable,
        physical_available: Fact::NotApplicable,
        disk_available: Fact::Known(100),
        workers_available: Fact::Known(3),
    }
}

#[test]
fn plan_resource_public_spare_and_distinct_source() {
    let l = lim(4000, 100000, 100000, 3);
    let c = ctx(l, 16);
    let plan = {
        let j = job(&c, 2000);
        TEST_RESERVE_EXTRA.with(|x| x.set(1));
        let g = probe(|_| {});
        let p = j.import_u64(&[0, 1, 2, 3], &z()).unwrap().0;
        drop(g);
        TEST_RESERVE_EXTRA.with(|x| x.set(1));
        let g = probe(|_| {});
        let r = j.import_u64(&[0, 1, 2], &z()).unwrap().0;
        drop(g);
        let v = j.import_f64(&[2.0; 3], &z()).unwrap().0;
        let view = j.validate_csc(shape(3, 3), &p, &r, &v, &z()).unwrap();
        let g = probe(|e| {
            if let TestPoint::SymbolicBeforeNative { role, .. } = e {
                use group_native::SymbolicRoleV1 as S;
                TEST_RESERVE_EXTRA.with(|q| {
                    q.set(match role {
                        S::P | S::IncPairs => 1,
                        S::LRows => 2,
                        _ => 0,
                    })
                });
            }
        });
        let plan = j
            .run_symbolic_group_plan_prototype(&view, SymbolicGroupWidthV1::CompactU32, &z())
            .unwrap();
        drop(g);
        plan
    };
    let bytes = measured(&plan);
    eprintln!("PLAN_SPARE_MEASURED bytes={bytes}");
    assert_eq!(c.snapshot().unwrap().committed_bytes, bytes);
    {
        let j = job(&c, bytes - 1);
        let before = c.snapshot().unwrap();
        fail(
            j.pin_plan_prototype(&plan, &z()),
            error(
                C::ResidentLimit,
                Some(D::ResidentBytes),
                Some(L::Job),
                Some(bytes as u128),
                Some((bytes - 1) as u128),
                None,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
    }
    {
        let j = job(&c, bytes);
        let q = j.pin_plan_prototype(&plan, &z()).unwrap();
        verify_pin(&q, false);
        assert_eq!(j.snapshot().unwrap().pinned_bytes, bytes);
    }
    drop(plan);
    let (a, b) = {
        let j = job(&c, 2000);
        let (p, r, v) = source(&j);
        let view = j.validate_csc(shape(3, 3), &p, &r, &v, &z()).unwrap();
        let a = j
            .run_symbolic_group_plan_prototype(&view, SymbolicGroupWidthV1::CompactU32, &z())
            .unwrap();
        let b = j
            .run_symbolic_group_plan_prototype(&view, SymbolicGroupWidthV1::CompactU32, &z())
            .unwrap();
        (a, b)
    };
    assert_eq!(&a.owner_ids()[..2], &b.owner_ids()[..2]);
    assert_ne!(&a.owner_ids()[2..], &b.owner_ids()[2..]);
    let ab = measured(&a) + measured(&b)
        - a.source.ptr.capacity_bytes()
        - a.source.rows.capacity_bytes();
    assert_eq!(c.snapshot().unwrap().committed_bytes, ab);
    let j = job(&c, ab);
    let a1 = j.pin_plan_prototype(&a, &z()).unwrap();
    let b1 = j.pin_plan_prototype(&b, &z()).unwrap();
    assert_eq!(
        (
            j.snapshot().unwrap().pinned_bytes,
            j.snapshot().unwrap().distinct_pins,
            pin_refs(&c, &j, first(&a))
        ),
        (ab, 14, 2)
    );
    drop(a1);
    drop(b1);
    drop(a);
    drop(b);
    let p = {
        let j = job(&c, 2000);
        let p = j.import_u64(&[0, 2], &z()).unwrap().0;
        let r = j.import_u64(&[0, 2], &z()).unwrap().0;
        let v = j.import_f64(&[1.0, 2.0], &z()).unwrap().0;
        let view = j.validate_csc(shape(3, 1), &p, &r, &v, &z()).unwrap();
        j.run_symbolic_group_plan_prototype(&view, SymbolicGroupWidthV1::CompactU32, &z())
            .unwrap()
    };
    assert!(!p.source.ptr.same_owner(&p.source.rows));
    let bytes = measured(&p);
    let j2 = job(&c, bytes);
    let q = j2.pin_plan_prototype(&p, &z()).unwrap();
    assert_eq!(j2.snapshot().unwrap().distinct_pins, 8);
    assert_eq!(j2.snapshot().unwrap().pinned_bytes, bytes);
    assert_ne!(q.source[0].owner_id(), q.source[1].owner_id());
}
#[test]
fn plan_resource_public_atomic_race_and_late_invariant() {
    let c = ctx(lim(2000, 100000, 100000, 3), 9);
    let p = make(&c, SymbolicGroupWidthV1::CompactU32, false);
    let bytes = measured(&p);
    let j = job(&c, bytes);
    let other = job(&c, 2000);
    let a = other.allocate_zeroed(0, &z()).unwrap().0;
    let b = Arc::new(Barrier::new(2));
    let b2 = b.clone();
    std::thread::scope(|s| {
        s.spawn(|| {
            b.wait();
            let x = other.allocate_zeroed(0, &z()).unwrap().0;
            b.wait();
            b.wait();
            drop(x);
        });
        let g = probe(move |e| {
            if e == TestPoint::PlanPinBeforeLock {
                b2.wait();
                b2.wait();
            }
        });
        fail(
            j.pin_plan_prototype(&p, &z()),
            error(
                C::MetadataLimit,
                Some(D::PinSlots),
                Some(L::Metadata),
                Some(10),
                Some(9),
                None,
            ),
        );
        drop(g);
        assert_eq!(j.snapshot().unwrap().distinct_pins, 0);
        b.wait();
    });
    drop(a);
    drop(other);
    let cc = c.clone();
    let k = j.key;
    let ids = p.owner_ids();
    let g = probe(move |e| {
        let s = cc.inner.state.lock().unwrap();
        if e == TestPoint::PlanPinBeforeLock {
            assert!(s.pins.iter().all(|x| x.entry.is_none_or(|p| p.job != k)));
        }
        if e == TestPoint::PlanPinAfterCommit {
            for id in ids {
                assert!(s.pins.iter().any(|x| {
                    x.entry
                        .is_some_and(|p| p.live && p.job == k && p.owner == id && p.ref_count == 1)
                }));
            }
        }
    });
    let q = j.pin_plan_prototype(&p, &z()).unwrap();
    drop(g);
    drop(q);
    let source = j.pin_u64(&p.source.ptr, &z()).unwrap();
    let last = p.owner_ids()[7];
    {
        let mut s = c.inner.state.lock().unwrap();
        item_mut(&mut s.owners, last).unwrap().capacity += 8;
    }
    let keys = actual_caps(&c);
    let e = j.pin_plan_prototype(&p, &z()).err().unwrap();
    assert_eq!(
        (e.role, e.ledger.code),
        (Some(PinRoleV1::IncPairs), C::Unavailable)
    );
    assert_eq!(actual_caps(&c), keys);
    {
        let mut s = c.inner.state.lock().unwrap();
        assert_eq!(s.health, H::InvariantUnavailable);
        item_mut(&mut s.owners, last).unwrap().capacity -= 8;
    }
    drop(source);
}
#[test]
fn plan_resource_public_postretain_and_static() {
    let roles = plan_roles();
    assert!(roles.into_iter().all(|r| r <= SHELL_BYTES as usize));
    eprintln!("PLAN_ACTUAL_METADATA roles={roles:?}");
    let c = ctx(lim(2000, 100000, 100000, 1), 12);
    let j = job(&c, 2000);
    let (p, r, v) = source(&j);
    let view = j.validate_csc(shape(3, 3), &p, &r, &v, &z()).unwrap();
    let before = c.snapshot().unwrap();
    let refs = (
        Arc::strong_count(&p.owner.inner),
        Arc::strong_count(&r.owner.inner),
        Arc::strong_count(&v.owner.inner),
    );
    let f = Arc::new(z());
    let f2 = f.clone();
    let g = probe(move |e| {
        if e == TestPoint::PlanRetainAfterSuccess {
            f2.store(true, Ordering::Release);
        }
    });
    let a = j
        .run_symbolic_group_plan_prototype(&view, SymbolicGroupWidthV1::CompactU32, &f)
        .err()
        .unwrap();
    drop(g);
    assert!(matches!(a, PlanPrototypeErrorV1::Group(_)));
    assert_eq!(c.snapshot().unwrap(), before);
    assert_eq!(
        (
            Arc::strong_count(&p.owner.inner),
            Arc::strong_count(&r.owner.inner),
            Arc::strong_count(&v.owner.inner)
        ),
        refs
    );
    let f = Arc::new(z());
    let f2 = f.clone();
    let g = probe(move |e| {
        if e == TestPoint::SymbolicAfterCommit {
            f2.store(true, Ordering::Release);
        }
    });
    let plan = j
        .run_symbolic_group_plan_prototype(&view, SymbolicGroupWidthV1::CompactU32, &f)
        .unwrap();
    drop(g);
    assert!(f.load(Ordering::Acquire));
    assert_eq!(plan.owner_ids().len(), 8);
    assert_eq!(j.snapshot().unwrap().distinct_pins, 3);
}

#[test]
fn plan_resource_public_alias_slot_and_unrelated_value() {
    let l = lim(2000, 100000, 100000, 3);
    let c = ctx(l, 9);
    let p = make(&c, SymbolicGroupWidthV1::CompactU32, true);
    let bytes = measured(&p);
    eprintln!("PLAN_ALIAS_MEASURED bytes={bytes}");
    let other = job(&c, 2000);
    let a = other.allocate_zeroed(0, &z()).unwrap().0;
    let b = other.allocate_zeroed(0, &z()).unwrap().0;
    let d = other.allocate_zeroed(0, &z()).unwrap().0;
    {
        let j = job(&c, bytes);
        let before = c.snapshot().unwrap();
        fail(
            j.pin_plan_prototype(&p, &z()),
            error(
                C::MetadataLimit,
                Some(D::PinSlots),
                Some(L::Metadata),
                Some(10),
                Some(9),
                None,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
    }
    drop(d);
    {
        let j = job(&c, bytes - 1);
        let before = c.snapshot().unwrap();
        fail(
            j.pin_plan_prototype(&p, &z()),
            error(
                C::ResidentLimit,
                Some(D::ResidentBytes),
                Some(L::Job),
                Some(bytes as u128),
                Some((bytes - 1) as u128),
                None,
            ),
        );
        assert_eq!(c.snapshot().unwrap(), before);
    }
    {
        let j = job(&c, bytes);
        let q = j.pin_plan_prototype(&p, &z()).unwrap();
        assert_eq!(pin_refs(&c, &j, first(&p)), 2);
        assert_eq!(j.snapshot().unwrap().distinct_pins, 7);
        assert_eq!(j.snapshot().unwrap().pinned_bytes, bytes);
        drop(q);
    }
    drop(a);
    drop(b);
    drop(other);
    drop(p);
    let p = make(&c, SymbolicGroupWidthV1::CompactU32, false);
    let bytes = measured(&p);
    let j = job(&c, bytes + 23);
    let a = j.pin_u64(&p.source.ptr, &z()).unwrap();
    let b = j.pin_u64(&p.source.rows, &z()).unwrap();
    let v = j.allocate_f64_fill(3, 2.0, &z()).unwrap().0;
    let vb = v.capacity_bytes();
    let before = c.snapshot().unwrap();
    let keys = actual_caps(&c);
    fail(
        j.pin_plan_prototype(&p, &z()),
        error(
            C::ResidentLimit,
            Some(D::ResidentBytes),
            Some(L::Job),
            Some((bytes + vb) as u128),
            Some((bytes + 23) as u128),
            None,
        ),
    );
    assert_eq!(c.snapshot().unwrap(), before);
    assert_eq!(actual_caps(&c), keys);
    assert_eq!(
        (
            pin_refs(&c, &j, a.owner_id()),
            pin_refs(&c, &j, b.owner_id())
        ),
        (1, 1)
    );
}
