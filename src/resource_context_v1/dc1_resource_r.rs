use super::*;
use crate::physics::{
    NativeDcErrorV1 as DcE, NativeDcInputV1 as Field, NativeDcRankCodeV1 as Rank,
    NativeDcStageV1 as Stage, Physics,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
const HEAD: &str = "ruat-physics 2\ntime 0.1 s 0.1 s\nground G\n";
const SIMPLE: &str = "node N\nresistor R N G 4 ohm\ncurrent I G N 0.75 A\n";
const VOLTAGE: &str = "node N\nresistor R N G 10 ohm\nvoltage V N G 5 V\n";
const CONTROLLED: &str = "node A\nnode B\nresistor RA A G 2 ohm\nresistor RB B G 4 ohm\ncurrent I G A 2 A\nvoltage-controlled-current C B G A G 0.125 S\n";
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn model(body: &str) -> Physics {
    Physics::parse(&format!("{HEAD}{body}")).expect("genuine public v2 deck")
}
fn lim(b: u64, w: u128, p: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: b,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 1,
        owners: 12,
        reservations: 8,
        pins: 16,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(b: u64, w: u128, p: u64) -> ResourceContextV1 {
    create_resource_context_v1(ResourceRequestV1::ExplicitV1(lim(b, w, p)), slots(), &z()).unwrap()
}
fn pol(m: u64) -> GmresPolicyV1 {
    GmresPolicyV1 {
        restart: m,
        max_iterations: 32,
        relative_tolerance: 1e-14,
        absolute_tolerance: 0.,
        orthogonality_tolerance: 1e-10,
        breakdown_tolerance: 1e-14,
        pivot_tolerance: 1e-14,
    }
}
fn clean(c: &ResourceContextV1) {
    let a = c.snapshot().unwrap();
    assert_eq!(
        (
            a.committed_bytes,
            a.pending_bytes,
            a.live_owners,
            a.live_pin_slots,
            a.live_reservations
        ),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(a.health, ResourceLedgerHealthV1::Ready);
}
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 2e-12 * b.abs().max(1.),
        "actual {a:?}, expected {b:?}"
    );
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
fn events(c: &ResourceContextV1) -> (Guard, Arc<Mutex<Trace>>) {
    let out = Arc::new(Mutex::new(Vec::new()));
    let save = out.clone();
    let c = c.clone();
    let g = probe(move |e| {
        if matches!(
            e,
            TestPoint::U64AfterNative { .. }
                | TestPoint::F64AfterNative { .. }
                | TestPoint::AfterCommit
                | TestPoint::GmresAfterNative { .. }
                | TestPoint::GmresAfterMaterialization { .. }
                | TestPoint::GmresAfterAction { .. }
                | TestPoint::GmresBeforeScratchDrop { .. }
                | TestPoint::GmresAfterScratchDrop { .. }
                | TestPoint::GmresAfterScratchRelease { .. }
                | TestPoint::GmresBeforeCommit
                | TestPoint::GmresAfterCommit
                | TestPoint::GmresAfterRollback
                | TestPoint::GmresAfterVecDrop { .. }
                | TestPoint::AfterVecDrop { .. }
        ) {
            if matches!(
                e,
                TestPoint::GmresBeforeCommit | TestPoint::GmresAfterCommit
            ) {
                // Occupied slots include a reserved but not yet published owner.
                // Inspect committed flags under the private diagnostic guard.
                let state = c.inner.diagnostic().unwrap();
                let committed = state
                    .owners
                    .iter()
                    .filter(|slot| slot.entry.is_some_and(|owner| owner.committed))
                    .count();
                assert_eq!(
                    committed,
                    if matches!(e, TestPoint::GmresBeforeCommit) {
                        4
                    } else {
                        5
                    }
                );
            }
            save.lock().unwrap().push((e, c.snapshot().unwrap()));
        }
    });
    (g, out)
}
type Trace = Vec<(TestPoint, ResourceContextSnapshotV1)>;
fn count(t: &Trace, f: impl Fn(TestPoint) -> bool) -> usize {
    t.iter().filter(|(e, _)| f(*e)).count()
}
fn at(t: &Trace, f: impl Fn(TestPoint) -> bool) -> ResourceContextSnapshotV1 {
    t.iter().find(|(e, _)| f(*e)).expect("actual event").1
}
fn no_publish(t: &Trace) {
    assert_eq!(
        count(t, |e| matches!(
            e,
            TestPoint::GmresBeforeCommit | TestPoint::GmresAfterCommit
        )),
        0
    );
}
fn ledger(e: DcE) -> ResourceLedgerErrorV1 {
    match e {
        DcE::Ledger { error, .. } => error,
        DcE::U64 {
            error: U64ErrorV1::Ledger(e),
            ..
        }
        | DcE::F64 {
            error: F64ErrorV1::Ledger(e),
            ..
        }
        | DcE::Csc(CscErrorV1::Ledger(e)) => e,
        DcE::Solve(GmresErrorV1::Native { ledger, .. })
        | DcE::Solve(GmresErrorV1::Ledger { error: ledger, .. }) => ledger,
        e => panic!("expected ledger refusal, got {e:?}"),
    }
}
fn caperr(e: ResourceLedgerErrorV1, code: C, dim: D, cap: u128) {
    assert_eq!(e.code, code);
    assert_eq!(e.dimension, Some(dim));
    assert_eq!(e.layer, Some(ResourceLedgerLayerV1::Context));
    assert_eq!(e.need, Some(cap + 1));
    assert_eq!(e.cap, Some(cap));
}

#[test]
fn dc1_resource_public_physical_and_owner_lifecycle() {
    // Values below from frozen independent Fraction/accounting oracle.
    let controls = [
        (SIMPLE, 1, 1, 1, 2, vec![3.], 2.25, 2.25, 0.),
        (VOLTAGE, 1, 2, 3, 2, vec![5., -0.5], 2.5, 2.5, 0.),
        (CONTROLLED, 2, 2, 3, 4, vec![4., -2.], 8., 9., -1.),
    ];
    for (body, k, n, m, s, x, delivered, resistor, controlled) in controls {
        let n = n as u64;
        let m = m as u64;
        let k = k as u64;
        let s = s as u128;
        let restart = n;
        let c = ctx(10_000, 100_000, 10_000);
        let j = c.open_job(lim(10_000, 100_000, 10_000), &z()).unwrap();
        let (g, t) = events(&c);
        let (out, r) = model(body)
            .solve_native_linear_dc_v1(&j, pol(restart), &z())
            .expect(body);
        drop(g);
        let t = t.lock().unwrap();
        assert_eq!((r.node_count, r.unknown_count, r.nnz), (k, n, m));
        for (a, b) in out.as_slice().iter().zip(x) {
            near(*a, b);
        }
        near(r.source_delivered_w, delivered);
        near(r.resistor_power_w, resistor);
        near(r.controlled_power_w, controlled);
        near(r.power_balance_w, 0.);
        near(r.max_kcl_a, 0.);
        let compile = 256 + 64 * (k as u128 + s);
        let eval = 1024 + 128 * n as u128 + 256 * s;
        let rank = 64 * (n as u128 + s + m as u128);
        let normalize = 16 * n as u128 + 64 * m as u128;
        let host = compile + 2 * eval + rank + normalize;
        let src = [8 * (n + 1), 8 * m, 8 * m, 8 * n];
        let requests = src.into_iter().sum::<u64>();
        assert_eq!(r.assembly_work_credits, host);
        assert_eq!(r.solver.owner, out.owner_id());
        assert_eq!(
            r.solver.distinct_input_bytes,
            r.source_capacity_bytes
                .iter()
                .map(|v| *v as u128)
                .sum::<u128>()
        );
        let caps: Vec<_> = t
            .iter()
            .filter_map(|(e, _)| match *e {
                TestPoint::U64AfterNative {
                    actual_capacity_bytes,
                    ..
                }
                | TestPoint::F64AfterNative {
                    actual_capacity_bytes,
                    ..
                } => Some(actual_capacity_bytes),
                _ => None,
            })
            .collect();
        assert_eq!(caps, r.source_capacity_bytes);
        for (a, b) in caps.iter().zip(src) {
            assert!(*a >= b);
        }
        let actual_src = caps.iter().sum::<u64>();
        let actual_output = r.solver.actual_capacity_bytes[0];
        let scratch = r.solver.actual_capacity_bytes[1];
        let physical_ptr = t
            .iter()
            .find_map(|(e, _)| match *e {
                TestPoint::GmresAfterNative { role: 0, ptr, .. } => Some(ptr),
                _ => None,
            })
            .unwrap();
        assert_eq!(out.as_slice().as_ptr() as usize, physical_ptr);
        let expected = host + 8 * n as u128 + 9 * m as u128 + 4 + r.solver.work.prepaid;
        let before_drop = at(&t, |e| {
            matches!(e, TestPoint::GmresBeforeScratchDrop { role: 1 })
        });
        assert_eq!(before_drop.work_spent, expected);
        assert_eq!(before_drop.committed_bytes, actual_src);
        assert_eq!(before_drop.pending_bytes, actual_output + scratch);
        let scratch_dropped = at(&t, |e| {
            matches!(e, TestPoint::GmresAfterScratchDrop { role: 1 })
        });
        let scratch_released = at(&t, |e| {
            matches!(e, TestPoint::GmresAfterScratchRelease { role: 1 })
        });
        assert_eq!(scratch_dropped.pending_bytes, actual_output + scratch);
        assert_eq!(scratch_released.pending_bytes, actual_output);
        let before = at(&t, |e| matches!(e, TestPoint::GmresBeforeCommit));
        assert_eq!(
            (
                before.committed_bytes,
                before.pending_bytes,
                before.live_owners
            ),
            (actual_src, actual_output, 5)
        );
        assert_eq!(before.work_spent, expected);
        let after = at(&t, |e| matches!(e, TestPoint::GmresAfterCommit));
        assert_eq!(
            (
                after.committed_bytes,
                after.pending_bytes,
                after.live_owners
            ),
            (actual_src + actual_output, 0, 5)
        );
        assert_eq!(count(&t, |e| matches!(e, TestPoint::AfterCommit)), 4);
        assert_eq!(count(&t, |e| matches!(e, TestPoint::GmresAfterCommit)), 1);
        let snap = c.snapshot().unwrap();
        assert_eq!(
            (
                snap.committed_bytes,
                snap.pending_bytes,
                snap.live_owners,
                snap.live_pin_slots,
                snap.live_reservations
            ),
            (actual_output, 0, 1, 1, 0)
        );
        assert_eq!(
            (
                snap.allocator_attempts,
                snap.allocator_returns,
                snap.accepted_allocations
            ),
            (6, 6, 6)
        );
        assert_eq!(
            snap.peak_resident_bytes,
            actual_src + actual_output + scratch
        );
        assert_eq!((snap.work_spent, snap.payload_spent), (expected, requests));
        // Physical source owner destruction happens before the scalar charge
        // is released. Four descending snapshots plus the final one-owner
        // snapshot independently recover the actual native source capacities.
        let mut drop_before: Vec<u64> = t
            .iter()
            .filter_map(|(e, s)| {
                matches!(e, TestPoint::AfterVecDrop { owner: Some(_) }).then_some(s.committed_bytes)
            })
            .collect();
        assert_eq!(drop_before.len(), 4);
        assert_eq!(drop_before[0], actual_src + actual_output);
        drop_before.push(actual_output);
        let mut released: Vec<u64> = drop_before
            .windows(2)
            .map(|w| w[0].checked_sub(w[1]).expect("source charge decreases"))
            .collect();
        released.sort_unstable();
        let mut source_caps = r.source_capacity_bytes;
        source_caps.sort_unstable();
        assert_eq!(released, source_caps);
        let weak = Arc::downgrade(&out.owner.inner);
        drop(out);
        assert!(weak.upgrade().is_none());
        clean(&c);
        println!(
            "DC physical {k}/{n}/{m} host={host} actual={actual_src}/{actual_output}/{scratch} peak={} paid={expected}",
            snap.peak_resident_bytes
        );
    }
}

#[test]
fn dc1_resource_public_exact_stage_caps() {
    let stage = [
        (Stage::Compile, 448),
        (Stage::Origin, 1664),
        (Stage::Rank, 256),
        (Stage::Normalize, 80),
    ];
    let mut spent = 0u128;
    for (s, w) in stage {
        let cap = spent + w - 1;
        let c = ctx(1000, cap, 1000);
        let j = c.open_job(lim(1000, cap, 1000), &z()).unwrap();
        let DcE::Ledger { stage, error } = model(SIMPLE)
            .solve_native_linear_dc_v1(&j, pol(1), &z())
            .err()
            .unwrap()
        else {
            panic!("stage")
        };
        assert_eq!(stage, s);
        caperr(error, C::WorkLimit, D::WorkCredits, cap);
        let a = c.snapshot().unwrap();
        assert_eq!(
            (a.work_spent, a.allocator_attempts, a.payload_spent),
            (spent, 0, 0)
        );
        clean(&c);
        spent += w;
    }
    assert_eq!(spent, 2448);
    let fields = [Field::Pointer, Field::RowIndex, Field::Values, Field::Rhs];
    let bytes = [16u64, 8, 8, 8];
    let work = [4u128, 2, 3, 3];
    let mut paid = 0u64;
    for (idx, field) in fields.into_iter().enumerate() {
        for (code, dim, cap) in [
            (
                C::ResidentLimit,
                D::ResidentBytes,
                (paid + bytes[idx] - 1) as u128,
            ),
            (
                C::PayloadLimit,
                D::PayloadBytes,
                (paid + bytes[idx] - 1) as u128,
            ),
            (C::WorkLimit, D::WorkCredits, spent + work[idx] - 1),
        ] {
            let b = if code == C::ResidentLimit {
                cap as u64
            } else {
                1000
            };
            let w = if code == C::WorkLimit { cap } else { 100_000 };
            let p = if code == C::PayloadLimit {
                cap as u64
            } else {
                1000
            };
            let c = ctx(b, w, p);
            let j = c.open_job(lim(b, w, p), &z()).unwrap();
            let e = model(SIMPLE)
                .solve_native_linear_dc_v1(&j, pol(1), &z())
                .err()
                .unwrap();
            match &e {
                DcE::U64 { field: f, .. } | DcE::F64 { field: f, .. } => assert_eq!(*f, field),
                e => panic!("source field {field:?}: {e:?}"),
            };
            caperr(ledger(e), code, dim, cap);
            let a = c.snapshot().unwrap();
            assert_eq!(
                (
                    a.work_spent,
                    a.payload_spent,
                    a.allocator_attempts,
                    a.accepted_allocations
                ),
                (spent, paid, idx as u64, idx as u64)
            );
            clean(&c);
        }
        paid += bytes[idx];
        spent += work[idx];
    }
    assert_eq!((spent, paid), (2460, 40));
    for (b, w, code, dim, cap, prefix, accepted, kind) in [
        (1000, 2468, C::WorkLimit, D::WorkCredits, 2468, 2460, 4, 0),
        (1000, 2496, C::WorkLimit, D::WorkCredits, 2496, 2469, 4, 1),
        (
            127,
            100_000,
            C::ResidentLimit,
            D::ResidentBytes,
            127,
            2469,
            4,
            1,
        ),
        (1000, 8228, C::WorkLimit, D::WorkCredits, 8228, 6565, 6, 2),
    ] {
        let c = ctx(b, w, 1000);
        let j = c.open_job(lim(b, w, 1000), &z()).unwrap();
        let (g, t) = events(&c);
        let e = model(SIMPLE)
            .solve_native_linear_dc_v1(&j, pol(1), &z())
            .err()
            .unwrap();
        drop(g);
        match (kind, &e) {
            (0, DcE::Csc(_))
            | (
                1,
                DcE::Solve(GmresErrorV1::Native {
                    phase: GroupPhaseV1::Admission,
                    ..
                }),
            )
            | (
                2,
                DcE::Ledger {
                    stage: Stage::Audit,
                    ..
                },
            ) => {}
            _ => panic!("unexpected cap phase {kind}: {e:?}"),
        };
        caperr(ledger(e), code, dim, cap);
        let a = c.snapshot().unwrap();
        assert_eq!(
            (
                a.work_spent,
                a.payload_spent,
                a.allocator_attempts,
                a.accepted_allocations
            ),
            (prefix, 40, accepted, accepted)
        );
        no_publish(&t.lock().unwrap());
        clean(&c);
    }
    let c = ctx(128, 8229, 40);
    let j = c.open_job(lim(128, 8229, 40), &z()).unwrap();
    let (out, r) = model(SIMPLE)
        .solve_native_linear_dc_v1(&j, pol(1), &z())
        .unwrap();
    assert_eq!(r.solver.work.prepaid, 4096);
    assert_eq!(c.snapshot().unwrap().work_spent, 8229);
    near(out.as_slice()[0], 3.);
    drop(out);
    clean(&c);
}

#[test]
fn dc1_resource_public_rank_and_scope_first_failure() {
    for (body, code, index, paid) in [
        (
            "node N\nvoltage A N G 5 V\nvoltage B N G 5 V\nresistor R N G 10 ohm\n",
            Rank::VoltageLoop,
            1,
            3392u128,
        ),
        (
            "node N\nresistor R N G 2 ohm\nvoltage-controlled-current C N G N G -1 S\n",
            Rank::NodalDominance,
            0,
            2368,
        ),
        (
            "node A\nnode B\nresistor R A B 1 ohm\nvoltage-controlled-current C A G A G 0.5 S\nvoltage-controlled-current D A G A G -0.5 S\n",
            Rank::Unanchored,
            0,
            3200,
        ),
    ] {
        let c = ctx(1000, 100_000, 1000);
        let j = c.open_job(lim(1000, 100_000, 1000), &z()).unwrap();
        let e = model(body)
            .solve_native_linear_dc_v1(&j, pol(1), &z())
            .err()
            .unwrap();
        assert_eq!(
            e,
            DcE::Uniqueness {
                code,
                index: Some(index)
            }
        );
        let a = c.snapshot().unwrap();
        assert_eq!(
            (a.work_spent, a.allocator_attempts, a.payload_spent),
            (paid, 0, 0)
        );
        clean(&c);
    }
    let rc = "node N\nresistor R N G 4 ohm\ncapacitor C N G 1 F 0 V\n";
    for old in [false, true] {
        let c = ctx(1000, 100_000, 1000);
        let j = c.open_job(lim(1000, 100_000, 1000), &z()).unwrap();
        let p = if old {
            Physics::parse(&format!("ruat-physics 1\ntime 0.1 s 0.1 s\nground G\n{rc}")).unwrap()
        } else {
            model(rc)
        };
        let e = p.solve_native_linear_dc_v1(&j, pol(1), &z()).err().unwrap();
        if old {
            assert!(matches!(e, DcE::Model(_)));
        } else {
            assert_eq!(
                e,
                DcE::Unsupported {
                    device: "capacitor",
                    label: "C".into()
                }
            );
        }
        let a = c.snapshot().unwrap();
        assert_eq!(
            (a.work_spent, a.allocator_attempts, a.payload_spent),
            (if old { 0 } else { 448 }, 0, 0)
        );
        clean(&c);
    }
    let body = "node N\nresistor R N G 1e-310 ohm\ncurrent I G N 1 A\n";
    let c = ctx(1000, 100_000, 1000);
    let j = c.open_job(lim(1000, 100_000, 1000), &z()).unwrap();
    match Physics::parse(&format!("{HEAD}{body}")) {
        Ok(p) => {
            let e = p.solve_native_linear_dc_v1(&j, pol(1), &z()).err().unwrap();
            assert!(matches!(e, DcE::Model(_)));
            assert_eq!(c.snapshot().unwrap().work_spent, 2112);
        }
        Err(e) => println!("legacy parser refused finite tiny R before bridge: {e}"),
    }
    assert_eq!(c.snapshot().unwrap().allocator_attempts, 0);
    clean(&c);
    assert!(
        Physics::parse(&format!("{HEAD}node N\ncurrent I G N 1 A\n"))
            .unwrap_err()
            .contains("P_FLOATING")
    );
}

#[test]
fn dc1_resource_public_audit_is_precommit_not_fake_success() {
    for loose in [true, false] {
        let w = if loose { 100_000 } else { 8228 };
        let c = ctx(1000, w, 1000);
        let j = c.open_job(lim(1000, w, 1000), &z()).unwrap();
        let mut p = pol(1);
        if loose {
            p.absolute_tolerance = 4.;
            p.relative_tolerance = 0.;
        }
        let (g, t) = events(&c);
        let e = model(SIMPLE)
            .solve_native_linear_dc_v1(&j, p, &z())
            .err()
            .unwrap();
        drop(g);
        if loose {
            assert!(matches!(e, DcE::Audit(_)), "lax solver result {e:?}");
        } else {
            let DcE::Ledger { stage, error } = e else {
                panic!("audit budget {e:?}")
            };
            assert_eq!(stage, Stage::Audit);
            caperr(error, C::WorkLimit, D::WorkCredits, 8228);
        }
        let t = t.lock().unwrap();
        no_publish(&t);
        assert_eq!(count(&t, |e| matches!(e, TestPoint::AfterCommit)), 4);
        assert_eq!(count(&t, |e| matches!(e, TestPoint::GmresAfterRollback)), 1);
        assert_eq!(
            count(&t, |e| matches!(
                e,
                TestPoint::GmresAfterVecDrop {
                    prepared: false,
                    ..
                }
            )),
            2
        );
        assert_eq!(
            count(&t, |e| matches!(
                e,
                TestPoint::AfterVecDrop { owner: Some(_) }
            )),
            4
        );
        let a = c.snapshot().unwrap();
        assert_eq!(
            (
                a.allocator_attempts,
                a.accepted_allocations,
                a.payload_spent
            ),
            (6, 6, 40)
        );
        assert_eq!(a.work_spent, if loose { 8229 } else { 6565 });
        clean(&c);
    }
    let c = ctx(1000, 100_000, 1000);
    let j = c.open_job(lim(1000, 100_000, 1000), &z()).unwrap();
    let mut p = pol(1);
    p.max_iterations = 1;
    let (g, t) = events(&c);
    let e = model(VOLTAGE)
        .solve_native_linear_dc_v1(&j, p, &z())
        .err()
        .unwrap();
    drop(g);
    let DcE::Solve(GmresErrorV1::Numerical { work, .. }) = e else {
        panic!("expected true iterative failure {e:?}")
    };
    assert_eq!(c.snapshot().unwrap().work_spent, 2959 + work.prepaid);
    no_publish(&t.lock().unwrap());
    clean(&c);
}

#[test]
fn dc1_resource_public_actual_extra_capacity_and_pressure() {
    for (cap, first_extra, gmres_extra) in [
        (16, true, false),
        (128, true, false),
        (1000, false, true),
        (151, false, true),
    ] {
        let c = ctx(cap, 100_000, 1000);
        let j = c.open_job(lim(cap, 100_000, 1000), &z()).unwrap();
        let first = Arc::new(AtomicUsize::new(0));
        let f = first.clone();
        let actual = Arc::new(Mutex::new(Vec::new()));
        let seen = actual.clone();
        let g = probe(move |e| match e {
            TestPoint::BeforeNative => {
                let extra = usize::from(first_extra && f.fetch_add(1, Ordering::Relaxed) == 0);
                TEST_RESERVE_EXTRA.with(|q| q.set(extra))
            }
            TestPoint::GmresBeforeNative { role, .. } => {
                TEST_RESERVE_EXTRA.with(|q| q.set(if gmres_extra { role + 1 } else { 0 }))
            }
            TestPoint::U64AfterNative {
                actual_capacity_bytes,
                ..
            }
            | TestPoint::F64AfterNative {
                actual_capacity_bytes,
                ..
            }
            | TestPoint::GmresAfterNative {
                actual_capacity_bytes,
                ..
            } => seen.lock().unwrap().push(actual_capacity_bytes),
            _ => {}
        });
        let result = model(SIMPLE).solve_native_linear_dc_v1(&j, pol(1), &z());
        drop(g);
        let actual = actual.lock().unwrap();
        let a = c.snapshot().unwrap();
        if cap == 1000 {
            let (out, r) = result.unwrap();
            assert_eq!(actual.as_slice(), [16, 8, 8, 8, 16, 96]);
            assert_eq!(r.solver.actual_capacity_bytes, [16, 96]);
            assert_eq!(a.peak_resident_bytes, 152);
            drop(out);
        } else {
            let e = result.err().unwrap();
            let err = ledger(e);
            assert_eq!(err.code, C::ResidentLimit);
            assert_eq!(err.cap, Some(cap as u128));
            match cap {
                16 => {
                    assert_eq!(actual.as_slice(), [24]);
                    assert_eq!(
                        (
                            a.allocator_attempts,
                            a.allocator_returns,
                            a.accepted_allocations,
                            a.payload_spent,
                            a.work_spent
                        ),
                        (1, 1, 0, 0, 2448)
                    );
                    assert_eq!(err.need, Some(24));
                }
                128 => {
                    assert_eq!(actual.as_slice(), [24, 8, 8, 8]);
                    assert_eq!(
                        (
                            a.allocator_attempts,
                            a.accepted_allocations,
                            a.payload_spent,
                            a.work_spent
                        ),
                        (4, 4, 40, 2469)
                    );
                    assert_eq!(err.need, Some(136));
                }
                151 => {
                    assert_eq!(actual.as_slice(), [16, 8, 8, 8, 16, 96]);
                    assert_eq!(
                        (
                            a.allocator_attempts,
                            a.accepted_allocations,
                            a.payload_spent,
                            a.work_spent
                        ),
                        (6, 5, 40, 2469)
                    );
                    assert_eq!(err.need, Some(152));
                }
                _ => unreachable!(),
            }
        }
        clean(&c);
    }
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: lim(500_000, 100_000, 1000),
            host_headroom: 0,
            disk_headroom: 0,
            facts: Facts {
                observation_id: 1,
                address_remaining: Fact::Known(200_000),
                process_group_remaining: Fact::NotApplicable,
                commit_remaining: Fact::NotApplicable,
                physical_available: Fact::NotApplicable,
                disk_available: Fact::Known(0),
                workers_available: Fact::Known(1),
            },
        },
        slots(),
        &z(),
    )
    .unwrap();
    let j = c.open_job(lim(500_000, 100_000, 1000), &z()).unwrap();
    let g = probe(|e| {
        if matches!(e, TestPoint::GmresBeforeNative { role: 1, .. }) {
            TEST_RESERVE_EXTRA.with(|q| q.set(30_000));
        }
    });
    let e = model(SIMPLE)
        .solve_native_linear_dc_v1(&j, pol(1), &z())
        .err()
        .unwrap();
    drop(g);
    let e = ledger(e);
    assert_eq!(e.code, C::HeadroomLimit);
    let a = c.snapshot().unwrap();
    assert_eq!(
        (
            a.allocator_attempts,
            a.allocator_returns,
            a.accepted_allocations,
            a.payload_spent,
            a.work_spent
        ),
        (6, 6, 5, 40, 2469)
    );
    assert!(a.pressure_unknown);
    clean(&c);
}

#[test]
fn dc1_resource_public_cancel_and_retry() {
    for cut in 0..8 {
        let c = ctx(1000, 100_000, 1000);
        let j = c.open_job(lim(1000, 100_000, 1000), &z()).unwrap();
        let cancel = Arc::new(AtomicBool::new(cut == 0));
        let flag = cancel.clone();
        let imports = Arc::new(AtomicUsize::new(0));
        let imp = imports.clone();
        let commit = Arc::new(AtomicUsize::new(0));
        let cm = commit.clone();
        let g = probe(move |e| {
            if matches!(e, TestPoint::GmresAfterCommit) {
                cm.fetch_add(1, Ordering::Relaxed);
            }
            let hit = match cut {
                1 => {
                    matches!(e, TestPoint::AfterCommit) && imp.fetch_add(1, Ordering::Relaxed) == 1
                }
                2 => matches!(e, TestPoint::GmresAfterMaterialization { role: 1 }),
                3 => matches!(e, TestPoint::GmresBeforeAction { .. }),
                4 => matches!(e, TestPoint::GmresAfterAction { .. }),
                5 => matches!(e, TestPoint::GmresBeforeScratchDrop { role: 1 }),
                6 => matches!(e, TestPoint::GmresBeforeCommit),
                7 => matches!(e, TestPoint::GmresAfterCommit),
                _ => false,
            };
            if hit {
                flag.store(true, Ordering::Release);
            }
        });
        let result = model(SIMPLE).solve_native_linear_dc_v1(&j, pol(1), &cancel);
        drop(g);
        assert!(cancel.load(Ordering::Acquire), "cut {cut} not reached");
        if cut == 7 {
            let (out, r) = result.unwrap();
            near(out.as_slice()[0], 3.);
            assert_eq!(r.assembly_work_credits, 4112);
            assert_eq!(commit.load(Ordering::Relaxed), 1);
            drop(out);
        } else {
            let e = result.err().expect("precommit cancellation");
            assert_eq!(ledger(e).code, C::Cancelled, "cut {cut}");
            assert_eq!(commit.load(Ordering::Relaxed), 0);
        }
        let a = c.snapshot().unwrap();
        if cut == 0 {
            assert_eq!(
                (a.work_spent, a.payload_spent, a.allocator_attempts),
                (0, 0, 0)
            );
        }
        if cut == 1 {
            assert_eq!(
                (a.work_spent, a.payload_spent, a.accepted_allocations),
                (2454, 24, 2)
            );
        }
        if cut == 2 || cut == 3 {
            assert_eq!(a.work_spent, 2469);
        }
        if cut == 4 {
            assert_eq!(a.work_spent, 6565);
        }
        if cut >= 5 {
            assert_eq!(a.work_spent, 8229);
        }
        clean(&c);
        let (out, _) = model(SIMPLE)
            .solve_native_linear_dc_v1(&j, pol(1), &z())
            .unwrap();
        near(out.as_slice()[0], 3.);
        drop(out);
        clean(&c);
    }
}
