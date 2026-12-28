use super::*;
use std::sync::atomic::AtomicUsize;
struct Case {
    name: &'static str,
    n: u64,
    m: u64,
    ptr: &'static [u64],
    rows: &'static [u64],
    vals: &'static [f64],
    rhs: &'static [f64],
    x: &'static [f64],
    len: [u64; 2],
    req: [u128; 2],
    floor: u128,
}
include!("gmres-case-table.rs");
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn lim(r: u64, w: u128) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: r,
        work_credits: w,
        payload_bytes: r,
        disk_bytes: 0,
        workers: 2,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 20,
        reservations: 12,
        pins: 24,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(r: u64, w: u128) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim(r, w)), slots(), &z()).unwrap()
}
fn job(c: &ResourceContextV1, r: u64, w: u128) -> JobBudgetV1 {
    let mut l = lim(r, w);
    l.workers = 1;
    c.open_job(l, &z()).unwrap()
}
fn policy0(m: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: m,
        max_iterations: 100,
        relative_tolerance: 1e-12,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn shape(n: u64) -> CscShapeV1 {
    CscShapeV1 { rows: n, cols: n }
}
fn source<'j>(
    j: &'j JobBudgetV1,
    a: &Case,
) -> (
    PinnedU64V1<'j>,
    PinnedU64V1<'j>,
    PinnedF64V1<'j>,
    PinnedF64V1<'j>,
) {
    (
        j.import_u64(a.ptr, &z()).unwrap().0,
        j.import_u64(a.rows, &z()).unwrap().0,
        j.import_f64(a.vals, &z()).unwrap().0,
        j.import_f64(a.rhs, &z()).unwrap().0,
    )
}
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        TEST_PROBE.with(|p| {
            p.replace(None);
        });
        TEST_RESERVE_EXTRA.with(|q| q.set(0));
    }
}
fn probe(f: impl FnMut(TestPoint) + 'static) -> Guard {
    TEST_PROBE.with(|p| {
        assert!(p.borrow().is_none());
        p.replace(Some(Box::new(f)));
    });
    Guard
}
fn clean(c: &ResourceContextV1, b: ResourceContextSnapshotV1) {
    let a = c.snapshot().unwrap();
    assert_eq!(a.committed_bytes, b.committed_bytes);
    assert_eq!(a.live_owners, b.live_owners);
    assert_eq!(a.live_pin_slots, b.live_pin_slots);
    assert_eq!(a.live_reservations, 0);
    assert_eq!(a.pending_bytes, 0);
}
fn site(e: TestPoint) -> bool {
    matches!(
        e,
        TestPoint::GmresAfterReservation
            | TestPoint::GmresBeforeNative { .. }
            | TestPoint::GmresAfterNative { .. }
            | TestPoint::GmresAfterMaterialization { .. }
            | TestPoint::GmresBeforeScratchDrop { .. }
            | TestPoint::GmresAfterScratchDrop { .. }
            | TestPoint::GmresAfterScratchRelease { .. }
            | TestPoint::GmresBeforeShell { .. }
            | TestPoint::GmresAfterShell { .. }
            | TestPoint::GmresBeforeCommit
            | TestPoint::GmresAfterCommit
            | TestPoint::GmresBeforeAction { .. }
            | TestPoint::GmresAfterAction { .. }
            | TestPoint::SpmvBeforeColumn { .. }
            | TestPoint::SpmvBeforeColumnData { .. }
            | TestPoint::SpmvBeforeEntries { .. }
            | TestPoint::SpmvBeforeEntriesData { .. }
    )
}
fn residual(a: &Case, x: &[f64]) -> f64 {
    let mut b = vec![0.; a.n as usize];
    for j in 0..a.n as usize {
        for s in a.ptr[j] as usize..a.ptr[j + 1] as usize {
            b[a.rows[s] as usize] += a.vals[s] * x[j];
        }
    }
    b.iter()
        .zip(a.rhs)
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f64>()
        .sqrt()
}
#[test]
fn gmres_resource_public_actual_generic_owner_work() {
    for a in CASES {
        let c = ctx(200000, 1_000_000);
        assert_eq!(c.metadata_quote().shell_bytes, 8192);
        let j = job(&c, 200000, 1_000_000);
        let (p, r, v, b) = source(&j, a);
        let wp = Arc::downgrade(&p.owner.inner);
        let wr = Arc::downgrade(&r.owner.inner);
        let wv = Arc::downgrade(&v.owner.inner);
        let wb = Arc::downgrade(&b.owner.inner);
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        let old = c.snapshot().unwrap();
        let trace = Arc::new(Mutex::new(Vec::new()));
        let t = Arc::clone(&trace);
        let c2 = c.clone();
        let g = probe(move |e| {
            if site(e) {
                t.lock().unwrap().push((e, c2.snapshot().unwrap()));
            }
        });
        let (out, rr) = j.gmres_csc(&view, &b, policy0(a.m), &z()).unwrap();
        drop(g);
        assert_eq!((rr.n, rr.nnz, rr.restart), (a.n, a.vals.len() as u64, a.m));
        assert_eq!(rr.lengths, a.len);
        assert_eq!(rr.requested_bytes, a.req);
        assert_eq!(rr.actual_capacity_bytes, a.req.map(|x| x as u64));
        assert_eq!(rr.owner, out.owner.inner.id);
        assert_eq!(rr.distinct_input_bytes, old.committed_bytes as u128);
        let true_r = residual(a, out.as_slice());
        let tol = f64::from_bits(rr.progress.tolerance_bits.unwrap());
        assert!(true_r <= tol * 1.02 + 1e-15);
        assert!(f64::from_bits(rr.progress.residual_norm_bits.unwrap()) <= tol);
        assert!(rr.progress.explicit_residuals >= 1);
        assert!(rr.progress.matvecs >= rr.progress.explicit_residuals);
        assert!(rr.progress.iterations <= 100);
        for (x, y) in out.as_slice().iter().zip(a.x) {
            assert!((x - y).abs() < 1e-10);
        }
        assert_eq!(rr.work.prepaid - rr.work.authorized, rr.work.unused as u128);
        assert_eq!(rr.work.barriers, 2);
        let end = c.snapshot().unwrap();
        assert_eq!(
            end.committed_bytes,
            old.committed_bytes + rr.actual_capacity_bytes[0]
        );
        assert_eq!(end.allocator_attempts - old.allocator_attempts, 2);
        assert_eq!(end.accepted_allocations - old.accepted_allocations, 2);
        assert_eq!(end.live_owners, old.live_owners + 1);
        assert_eq!(end.pending_bytes, 0);
        assert_eq!(
            end.peak_resident_bytes,
            old.peak_resident_bytes
                .max(old.committed_bytes + rr.actual_capacity_bytes.iter().sum::<u64>())
        );
        assert_eq!(end.work_spent - old.work_spent, rr.work.prepaid);
        let mut cap = [0; 2];
        let mut ptr = None;
        let mut paid = 0_u128;
        let mut acts = 0_u128;
        let mut materialized = 0;
        let mut dropped = 0;
        for (e, s) in trace.lock().unwrap().iter() {
            match *e {
                TestPoint::GmresAfterReservation => {
                    assert_eq!(s.pending_bytes, a.req.iter().sum::<u128>() as u64)
                }
                TestPoint::GmresAfterNative {
                    role,
                    requested_elements,
                    requested_bytes,
                    actual_capacity_elements,
                    actual_capacity_bytes,
                    ptr: p,
                } => {
                    assert_eq!(requested_elements, a.len[role]);
                    assert_eq!(requested_bytes, a.req[role] as u64);
                    assert_eq!(actual_capacity_elements, a.len[role]);
                    cap[role] = actual_capacity_bytes;
                    if role == 0 {
                        ptr = Some(p);
                    }
                }
                TestPoint::GmresAfterMaterialization { .. } => materialized += 1,
                TestPoint::GmresAfterAction {
                    cost,
                    authorized,
                    prepaid,
                    ..
                } => {
                    assert_eq!(materialized, 2);
                    paid += cost as u128;
                    acts += 1;
                    assert_eq!(authorized, paid);
                    assert_eq!(s.work_spent - old.work_spent, prepaid);
                }
                TestPoint::SpmvBeforeColumnData { work, .. }
                | TestPoint::SpmvBeforeEntriesData { work, .. } => {
                    paid += work;
                    acts += 1;
                }
                TestPoint::GmresAfterScratchDrop { role } => {
                    assert_eq!(role, 1);
                    assert_eq!(s.pending_bytes, cap.iter().sum::<u64>());
                }
                TestPoint::GmresAfterScratchRelease { role } => {
                    assert_eq!(role, 1);
                    assert_eq!(s.pending_bytes, cap[0]);
                    dropped += 1;
                }
                _ => {}
            }
        }
        assert_eq!(cap, rr.actual_capacity_bytes);
        assert_eq!(ptr, Some(out.as_slice().as_ptr() as usize));
        assert_eq!(dropped, 1);
        assert_eq!((paid, acts), (rr.work.authorized, rr.work.actions));
        if a.name == "zero_rhs" {
            assert_eq!(rr.work.authorized, a.floor);
            assert_eq!(rr.progress.iterations, 0);
            assert_eq!(rr.progress.matvecs, 1);
            assert_eq!(rr.progress.explicit_residuals, 1);
            assert!(out.as_slice().iter().all(|x| x.to_bits() == 0));
        }
        assert_eq!(p.as_slice(), a.ptr);
        assert_eq!(r.as_slice(), a.rows);
        assert_eq!(v.as_slice(), a.vals);
        assert_eq!(b.as_slice(), a.rhs);
        drop(p);
        drop(r);
        drop(v);
        drop(b);
        assert!(
            wp.upgrade().is_none()
                && wr.upgrade().is_none()
                && wv.upgrade().is_none()
                && wb.upgrade().is_none()
        );
        assert_eq!(
            c.snapshot().unwrap().committed_bytes,
            rr.actual_capacity_bytes[0]
        );
        let wo = Arc::downgrade(&out.owner.inner);
        drop(out);
        assert!(wo.upgrade().is_none());
        assert_eq!(c.snapshot().unwrap().committed_bytes, 0);
        println!(
            "gmres {} n{} m{} work{} authorized{} iterations{} matvec{} explicit{} residual{:.2e} cap{:?}",
            a.name,
            a.n,
            a.m,
            rr.work.prepaid,
            rr.work.authorized,
            rr.progress.iterations,
            rr.progress.matvecs,
            rr.progress.explicit_residuals,
            true_r,
            rr.actual_capacity_bytes
        );
    }
}
#[test]
fn gmres_resource_public_no_output_and_policy() {
    let c = ctx(200000, 1_000_000);
    let j = job(&c, 200000, 1_000_000);
    let a = CASES.iter().find(|x| x.name == "nonsym3").unwrap();
    let (p, r, v, b) = source(&j, a);
    let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
    for (p, field) in [
        (
            GmresPolicyV1 {
                max_iterations: 0,
                ..policy0(0)
            },
            GmresPolicyFieldV1::MaxIterations,
        ),
        (policy0(0), GmresPolicyFieldV1::Restart),
        (policy0(4), GmresPolicyFieldV1::Restart),
        (
            GmresPolicyV1 {
                relative_tolerance: f64::NAN,
                ..policy0(3)
            },
            GmresPolicyFieldV1::RelativeTolerance,
        ),
        (
            GmresPolicyV1 {
                absolute_tolerance: -1.,
                ..policy0(3)
            },
            GmresPolicyFieldV1::AbsoluteTolerance,
        ),
        (
            GmresPolicyV1 {
                orthogonality_tolerance: 0.,
                ..policy0(3)
            },
            GmresPolicyFieldV1::OrthogonalityTolerance,
        ),
        (
            GmresPolicyV1 {
                breakdown_tolerance: 1.,
                ..policy0(3)
            },
            GmresPolicyFieldV1::BreakdownTolerance,
        ),
        (
            GmresPolicyV1 {
                pivot_tolerance: 1.,
                ..policy0(3)
            },
            GmresPolicyFieldV1::PivotTolerance,
        ),
    ] {
        let old = c.snapshot().unwrap();
        let GmresErrorV1::Policy { field: f, .. } = j.gmres_csc(&view, &b, p, &z()).err().unwrap()
        else {
            panic!("policy")
        };
        assert_eq!(f, field);
        assert_eq!(c.snapshot().unwrap(), old);
    }
    let old = c.snapshot().unwrap();
    let pol = GmresPolicyV1 {
        max_iterations: 1,
        ..policy0(1)
    };
    let GmresErrorV1::Numerical {
        code,
        progress,
        work,
        ..
    } = j.gmres_csc(&view, &b, pol, &z()).err().unwrap()
    else {
        panic!("no convergence")
    };
    assert_eq!(code, GmresNumericalCodeV1::NoConvergence);
    assert_eq!(progress.iterations, 1);
    assert!(work.authorized > 0);
    clean(&c, old);
    let p = j.import_u64(&[0, 0, 0], &z()).unwrap().0;
    let r = j.import_u64(&[], &z()).unwrap().0;
    let v = j.import_f64(&[], &z()).unwrap().0;
    let rhs = j.import_f64(&[1., 2.], &z()).unwrap().0;
    let view = j.validate_csc(shape(2), &p, &r, &v, &z()).unwrap();
    let old = c.snapshot().unwrap();
    let GmresErrorV1::Numerical {
        code,
        operation,
        raw_word,
        ..
    } = j.gmres_csc(&view, &rhs, policy0(2), &z()).err().unwrap()
    else {
        panic!("zero matrix breakdown")
    };
    assert_eq!(
        (code, operation, raw_word),
        (GmresNumericalCodeV1::Breakdown, "givens_zero", Some(0))
    );
    clean(&c, old);
    // Public genuine orthogonality-refusal matrix disclosed by E, not protected cases.
    let p = j.import_u64(&[0, 2, 5, 7], &z()).unwrap().0;
    let r = j.import_u64(&[0, 1, 0, 1, 2, 1, 2], &z()).unwrap().0;
    let v = j
        .import_f64(&[4., -2., 1., 3., 1., 1., 2.], &z())
        .unwrap()
        .0;
    let rhs = j.import_f64(&[2., -5., 4.], &z()).unwrap().0;
    let view = j.validate_csc(shape(3), &p, &r, &v, &z()).unwrap();
    let old = c.snapshot().unwrap();
    let GmresErrorV1::Numerical { code, .. } = j
        .gmres_csc(
            &view,
            &rhs,
            GmresPolicyV1 {
                orthogonality_tolerance: 1e-30,
                max_iterations: 50,
                ..policy0(2)
            },
            &z(),
        )
        .err()
        .unwrap()
    else {
        panic!("orth")
    };
    assert_eq!(code, GmresNumericalCodeV1::Orthogonality);
    clean(&c, old);
}
#[test]
fn gmres_resource_public_all_tiny_cancel() {
    let a = CASES.iter().find(|x| x.name == "single").unwrap();
    let c = ctx(200000, 10_000_000);
    let j = job(&c, 200000, 10_000_000);
    let (p, r, v, b) = source(&j, a);
    let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
    let mut total = 0;
    for cut in 0.. {
        let old = c.snapshot().unwrap();
        let n = Arc::new(AtomicUsize::new(0));
        let flag = Arc::new(z());
        let f = Arc::clone(&flag);
        let selected = Arc::new(Mutex::new(None));
        let s = Arc::clone(&selected);
        let g = probe(move |e| {
            if site(e) && n.fetch_add(1, Ordering::AcqRel) == cut {
                *s.lock().unwrap() = Some(e);
                f.store(true, Ordering::Release);
            }
        });
        let result = j.gmres_csc(&view, &b, policy0(a.m), &flag);
        drop(g);
        if !flag.load(Ordering::Acquire) {
            assert!(result.is_ok());
            drop(result);
            total = cut;
            break;
        }
        if let Ok((out, _)) = result {
            assert_eq!(*selected.lock().unwrap(), Some(TestPoint::GmresAfterCommit));
            drop(out);
        }
        clean(&c, old);
        assert_eq!(b.as_slice(), a.rhs);
        assert!(cut < 1000);
    }
    println!("all GMRES tiny cancellation cuts {total}");
    assert!(total > 50);
}

#[test]
fn gmres_resource_public_actual_cap_extra_pressure_and_alias() {
    let a = CASES.iter().find(|x| x.name == "identity2").unwrap();
    let extra = [1usize, 2];
    let c = ctx(200000, 1_000_000);
    let j = job(&c, 200000, 1_000_000);
    let (p, r, v, b) = source(&j, a);
    let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
    let old = c.snapshot().unwrap();
    let g = probe(move |e| {
        if let TestPoint::GmresBeforeNative { role, .. } = e {
            TEST_RESERVE_EXTRA.with(|q| q.set(extra[role]));
        }
    });
    let (out, rr) = j.gmres_csc(&view, &b, policy0(a.m), &z()).unwrap();
    drop(g);
    let actual = [(a.len[0] + 1) * 8, (a.len[1] + 2) * 8];
    assert_eq!(rr.actual_capacity_bytes, actual);
    let peak = old.committed_bytes + actual.iter().sum::<u64>();
    assert_eq!(c.snapshot().unwrap().peak_resident_bytes, peak);
    assert_eq!(
        c.snapshot().unwrap().committed_bytes,
        old.committed_bytes + actual[0]
    );
    drop(out);
    clean(&c, old);
    for (cap, spare) in [
        (
            old.committed_bytes + a.req.iter().sum::<u128>() as u64 - 1,
            false,
        ),
        (peak - 1, true),
    ] {
        let c = ctx(cap, 1_000_000);
        let j = job(&c, cap, 1_000_000);
        let (p, r, v, b) = source(&j, a);
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        let old = c.snapshot().unwrap();
        let g = probe(move |e| {
            if spare && let TestPoint::GmresBeforeNative { role, .. } = e {
                TEST_RESERVE_EXTRA.with(|q| q.set(extra[role]));
            }
        });
        let GmresErrorV1::Native {
            phase,
            role,
            requested_bytes,
            actual_capacity_bytes,
            ledger,
            work,
        } = j.gmres_csc(&view, &b, policy0(a.m), &z()).err().unwrap()
        else {
            panic!("native cap")
        };
        drop(g);
        assert_eq!(ledger.code, C::ResidentLimit);
        assert_eq!(ledger.need, Some(cap as u128 + 1));
        assert_eq!(ledger.cap, Some(cap as u128));
        assert_eq!(requested_bytes, a.req);
        assert_eq!(work, None);
        if spare {
            assert_eq!((phase, role), (Phase::Actual, Some(1)));
            assert_eq!(actual_capacity_bytes, actual.map(Some));
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts - old.allocator_attempts,
                2
            );
            assert_eq!(
                c.snapshot().unwrap().accepted_allocations - old.accepted_allocations,
                1
            );
        } else {
            assert_eq!((phase, role), (Phase::Admission, None));
            assert_eq!(actual_capacity_bytes, [None, None]);
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts,
                old.allocator_attempts
            );
        }
        assert_eq!(c.snapshot().unwrap().work_spent, old.work_spent);
        clean(&c, old);
    }
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: lim(500000, 1_000_000),
            host_headroom: 0,
            disk_headroom: 0,
            facts: Facts {
                observation_id: 1,
                address_remaining: Fact::Known(200000),
                process_group_remaining: Fact::NotApplicable,
                commit_remaining: Fact::NotApplicable,
                physical_available: Fact::NotApplicable,
                disk_available: Fact::Known(0),
                workers_available: Fact::Known(2),
            },
        },
        slots(),
        &z(),
    )
    .unwrap();
    let j = job(&c, 500000, 1_000_000);
    let (p, r, v, b) = source(&j, a);
    let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
    let old = c.snapshot().unwrap();
    let g = probe(|e| {
        if let TestPoint::GmresBeforeNative { role: 1, .. } = e {
            TEST_RESERVE_EXTRA.with(|q| q.set(30000));
        }
    });
    let GmresErrorV1::Native {
        phase,
        role,
        actual_capacity_bytes,
        ledger,
        work,
        ..
    } = j.gmres_csc(&view, &b, policy0(a.m), &z()).err().unwrap()
    else {
        panic!("pressure")
    };
    drop(g);
    assert_eq!(
        (phase, role, ledger.code),
        (Phase::Actual, Some(1), C::HeadroomLimit)
    );
    assert_eq!(
        actual_capacity_bytes,
        [Some(a.len[0] * 8), Some((a.len[1] + 30000) * 8)]
    );
    assert_eq!(work, None);
    let now = c.snapshot().unwrap();
    assert!(now.pressure_unknown);
    assert_eq!(now.accepted_allocations - old.accepted_allocations, 1);
    assert_eq!(
        now.host_epoch_materialized - old.host_epoch_materialized,
        a.len[0] * 8
    );
    assert_eq!(now.host_epoch_unmaterialized, 0);
    assert_eq!(now.work_spent, old.work_spent);
    clean(&c, old);
    let c = ctx(200000, 1_000_000);
    let j = job(&c, 200000, 1_000_000);
    let (p, r, v, _) = source(&j, a);
    let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
    let old = c.snapshot().unwrap();
    let (o, rr) = j.gmres_csc(&view, &v, policy0(a.m), &z()).unwrap();
    assert_eq!(
        rr.distinct_input_bytes,
        (p.owner.inner.capacity + r.owner.inner.capacity + v.owner.inner.capacity) as u128
    );
    assert!(o.as_slice().iter().all(|x| (*x - 1.).abs() < 1e-12));
    drop(o);
    clean(&c, old);
}
#[test]
fn gmres_resource_public_initial_work_floor_and_foreign() {
    let a = CASES.iter().find(|x| x.name == "zero_rhs").unwrap();
    let baseline = {
        let c = ctx(200000, 1_000_000);
        let j = job(&c, 200000, 1_000_000);
        let (p, r, v, b) = source(&j, a);
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        assert_eq!(view.descriptor().nnz, a.vals.len() as u64);
        assert_eq!(b.as_slice(), a.rhs);
        c.snapshot().unwrap().work_spent
    };
    for allowed in [a.floor - 1, a.floor] {
        let cap = baseline + allowed;
        let c = ctx(200000, cap);
        let j = job(&c, 200000, cap);
        let (p, r, v, b) = source(&j, a);
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        let old = c.snapshot().unwrap();
        assert_eq!(old.work_spent, baseline);
        let out = j.gmres_csc(&view, &b, policy0(a.m), &z());
        if allowed < a.floor {
            let GmresErrorV1::Native {
                ledger,
                phase,
                work,
                ..
            } = out.err().unwrap()
            else {
                panic!("floor")
            };
            assert_eq!((ledger.code, phase), (C::WorkLimit, Phase::Admission));
            assert_eq!((ledger.need, ledger.cap), (Some(cap + 1), Some(cap)));
            assert_eq!(work, None);
            assert_eq!(
                c.snapshot().unwrap().allocator_attempts,
                old.allocator_attempts
            );
            assert_eq!(c.snapshot().unwrap().work_spent, baseline);
        } else {
            let (o, rr) = out.unwrap();
            assert_eq!(
                (rr.work.prepaid, rr.work.authorized, rr.work.unused),
                (a.floor, a.floor, 0)
            );
            assert!(o.as_slice().iter().all(|x| x.to_bits() == 0));
            drop(o);
            assert_eq!(c.snapshot().unwrap().work_spent, cap);
        }
        clean(&c, old);
    }
    let c = ctx(200000, 1_000_000);
    let j = job(&c, 200000, 1_000_000);
    let (p, r, v, b) = source(&j, a);
    let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
    let k = job(&c, 200000, 1_000_000);
    let other = k.import_f64(a.rhs, &z()).unwrap().0;
    let old = c.snapshot().unwrap();
    let GmresErrorV1::Input { operand, code, .. } = j
        .gmres_csc(&view, &other, policy0(a.m), &z())
        .err()
        .unwrap()
    else {
        panic!("other job")
    };
    assert_eq!(
        (operand, code),
        (GmresOperandV1::Rhs, GmresInputCodeV1::WrongJob)
    );
    let GmresErrorV1::Input { operand, code, .. } = k
        .gmres_csc(&view, &other, policy0(a.m), &z())
        .err()
        .unwrap()
    else {
        panic!("wrong matrix job")
    };
    assert_eq!(
        (operand, code),
        (GmresOperandV1::Matrix, GmresInputCodeV1::WrongJob)
    );
    assert_eq!(c.snapshot().unwrap(), old);
    let d = ctx(200000, 1_000_000);
    let dj = job(&d, 200000, 1_000_000);
    let rhs = dj.import_f64(a.rhs, &z()).unwrap().0;
    let old = c.snapshot().unwrap();
    let GmresErrorV1::Input { operand, code, .. } =
        j.gmres_csc(&view, &rhs, policy0(a.m), &z()).err().unwrap()
    else {
        panic!("foreign rhs")
    };
    assert_eq!(
        (operand, code),
        (GmresOperandV1::Rhs, GmresInputCodeV1::ForeignContext)
    );
    assert_eq!(c.snapshot().unwrap(), old);
    let cancel = AtomicBool::new(true);
    assert!(matches!(
        j.gmres_csc(&view, &b, policy0(a.m), &cancel).err().unwrap(),
        GmresErrorV1::Input {
            operand: GmresOperandV1::Matrix,
            code: GmresInputCodeV1::Ledger(_),
            ..
        }
    ));
    assert_eq!(c.snapshot().unwrap(), old);
}

#[test]
fn gmres_resource_public_dynamic_competing_work() {
    let a = CASES.iter().find(|x| x.name == "zero_rhs").unwrap();
    let baseline = {
        let c = ctx(200000, 1_000_000);
        let j = job(&c, 200000, 1_000_000);
        let (p, r, v, b) = source(&j, a);
        let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
        assert_eq!(view.descriptor().nnz, a.vals.len() as u64);
        assert_eq!(b.as_slice(), a.rhs);
        c.snapshot().unwrap().work_spent
    };
    let cap = baseline + a.floor;
    let c = ctx(200000, cap);
    let j = job(&c, 200000, cap);
    let (p, r, v, b) = source(&j, a);
    let view = j.validate_csc(shape(a.n), &p, &r, &v, &z()).unwrap();
    let other = job(&c, 200000, cap);
    let old = c.snapshot().unwrap();
    let mut once = false;
    let g = probe(move |e| {
        if !once && matches!(e, TestPoint::GmresBeforeAction { .. }) {
            other.debit_work(1, &z()).unwrap();
            once = true;
        }
    });
    let GmresErrorV1::Ledger {
        error,
        operation,
        progress,
        work,
        ..
    } = j.gmres_csc(&view, &b, policy0(a.m), &z()).err().unwrap()
    else {
        panic!("dynamic work")
    };
    drop(g);
    assert_eq!(error.code, C::WorkLimit);
    assert_eq!((error.need, error.cap), (Some(cap + 1), Some(cap)));
    assert_eq!(
        (work.prepaid, work.authorized, work.unused),
        (a.floor - 1, a.floor - 1, 0)
    );
    assert_eq!(operation, "residual_norm");
    assert_eq!(progress.explicit_residuals, 0);
    assert_eq!(
        c.snapshot().unwrap().allocator_attempts - old.allocator_attempts,
        2
    );
    assert_eq!(c.snapshot().unwrap().work_spent, cap);
    clean(&c, old);
}
