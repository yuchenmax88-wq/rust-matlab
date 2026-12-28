use super::*;
use crate::physics::NativeDcRankCodeV1 as Rank;
use NativeDcSolveErrorV2 as Dc;
use NativeDcSolveRoleV2 as Rl;
use NativeDcSolveStageV2 as St;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
struct Dc2Case {
    name: &'static str,
    nodes: u64,
    n: u64,
    nnz: u64,
    devices: u64,
    terms: u64,
    records: &'static [u64],
    parameters: &'static [u64],
    x: Option<&'static [u64]>,
    restart: u64,
    expected: &'static str,
    index: Option<u64>,
    source_bytes: [u64; 2],
    compiled_bytes: [u64; 4],
    roles: [u64; 9],
    lengths: [u64; 9],
    gmres: [u64; 2],
    d1_peak: u64,
    d2_peak: u64,
    csc_work: u128,
}
const CASES: &[Dc2Case] = include!("dc2-case-table.rs");
fn z() -> AtomicBool {
    AtomicBool::new(false)
}
fn lim(b: u64, w: u128, p: u64, workers: u32) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: b,
        work_credits: w,
        payload_bytes: p,
        disk_bytes: 0,
        workers,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 24,
        reservations: 16,
        pins: 32,
        metadata_bytes: u64::MAX,
    }
}
fn ctx(b: u64, w: u128, p: u64) -> ResourceContextV1 {
    create_resource_context_v1(
        ResourceRequestV1::ExplicitV1(lim(b, w, p, 2)),
        slots(),
        &z(),
    )
    .unwrap()
}
fn job(c: &ResourceContextV1, b: u64, w: u128, p: u64) -> JobBudgetV1 {
    c.open_job(lim(b, w, p, 1), &z()).unwrap()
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
fn near(a: f64, b: f64) {
    assert!(
        (a - b).abs() <= 2e-12 * b.abs().max(1.),
        "actual {a:?}, expected {b:?}"
    );
}
fn src<'j>(j: &'j JobBudgetV1, c: &Dc2Case) -> (PinnedU64V1<'j>, PinnedF64V1<'j>) {
    (
        j.import_u64(c.records, &z()).unwrap().0,
        j.import_f64(
            &c.parameters
                .iter()
                .map(|w| f64::from_bits(*w))
                .collect::<Vec<_>>(),
            &z(),
        )
        .unwrap()
        .0,
    )
}
fn compile<'j>(
    j: &'j JobBudgetV1,
    c: &Dc2Case,
    p: &'j PinnedU64V1<'j>,
    v: &'j PinnedF64V1<'j>,
) -> NativeDcCompiledV2<'j> {
    let model = j
        .compile_linear_dc_v2(c.nodes, p, v, &z())
        .unwrap_or_else(|e| panic!("D1 genuine fixture {}: {e:?}", c.name));
    let r = model.receipt();
    assert_eq!(
        (r.nodes, r.unknowns, r.nnz, r.devices, r.terms),
        (c.nodes, c.n, c.nnz, c.devices, c.terms),
        "{}",
        c.name
    );
    model
}
fn baseline(
    c: &ResourceContextV1,
    a: &Dc2Case,
    d: &NativeDcCompiledV2<'_>,
) -> ResourceContextSnapshotV1 {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.live_owners,
            s.live_pin_slots,
            s.pending_bytes,
            s.live_reservations
        ),
        (6, 6, 0, 0)
    );
    let source = [d.records.capacity_bytes(), d.parameters.capacity_bytes()];
    let compiled = [
        d.ptr.capacity_bytes(),
        d.rows.capacity_bytes(),
        d.values.capacity_bytes(),
        d.rhs.capacity_bytes(),
    ];
    assert_eq!(source, a.source_bytes);
    assert_eq!(compiled, a.compiled_bytes);
    assert_eq!(
        s.committed_bytes,
        source.into_iter().chain(compiled).sum::<u64>()
    );
    assert_eq!(s.peak_resident_bytes, a.d1_peak, "{}", a.name);
    assert_eq!(s.payload_spent, a.source_bytes.iter().sum::<u64>());
    s
}
#[derive(Debug, PartialEq, Eq)]
struct Original {
    ids: [ResourceOwnerIdV1; 6],
    words: Vec<u64>,
    pointers: [usize; 6],
}
fn orig(d: &NativeDcCompiledV2<'_>) -> Original {
    let mut words = d.records.as_slice().to_vec();
    words.extend(d.parameters.as_slice().iter().map(|x| x.to_bits()));
    words.extend(d.ptr.as_slice());
    words.extend(d.rows.as_slice());
    words.extend(d.values.as_slice().iter().map(|x| x.to_bits()));
    words.extend(d.rhs.as_slice().iter().map(|x| x.to_bits()));
    Original {
        ids: [
            d.records.owner_id(),
            d.parameters.owner_id(),
            d.ptr.owner_id(),
            d.rows.owner_id(),
            d.values.owner_id(),
            d.rhs.owner_id(),
        ],
        words,
        pointers: [
            d.records.as_slice().as_ptr() as usize,
            d.parameters.as_slice().as_ptr() as usize,
            d.ptr.as_slice().as_ptr() as usize,
            d.rows.as_slice().as_ptr() as usize,
            d.values.as_slice().as_ptr() as usize,
            d.rhs.as_slice().as_ptr() as usize,
        ],
    }
}
fn retained(c: &ResourceContextV1, b: ResourceContextSnapshotV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.payload_spent
        ),
        (
            b.committed_bytes,
            0,
            b.live_owners,
            b.live_pin_slots,
            0,
            b.payload_spent
        )
    );
    assert_eq!(s.health, ResourceLedgerHealthV1::Ready);
}
fn zero(c: &ResourceContextV1) {
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations
        ),
        (0, 0, 0, 0, 0)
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
type Trace = Vec<(TestPoint, ResourceContextSnapshotV1)>;
fn events(c: &ResourceContextV1) -> (Guard, Arc<Mutex<Trace>>) {
    let t = Arc::new(Mutex::new(Vec::new()));
    let v = t.clone();
    let c = c.clone();
    let g = probe(move |e| {
        if matches!(
            e,
            TestPoint::MnaSolveBeforeNative { .. }
                | TestPoint::MnaSolveAfterNative { .. }
                | TestPoint::MnaSolveAfterMaterialization { .. }
                | TestPoint::MnaSolveBeforeAction { .. }
                | TestPoint::MnaSolveAfterAction { .. }
                | TestPoint::MnaSolveAfterScratchDrop { .. }
                | TestPoint::MnaSolveAfterScratchRelease { .. }
                | TestPoint::MnaSolveBeforeCommit
                | TestPoint::MnaSolveAfterCommit
                | TestPoint::MnaSolveAfterVecDrop { .. }
                | TestPoint::MnaSolveAfterRollback
                | TestPoint::GmresBeforeNative { .. }
                | TestPoint::GmresAfterNative { .. }
                | TestPoint::GmresAfterAction { .. }
                | TestPoint::GmresAfterScratchDrop { .. }
                | TestPoint::GmresAfterScratchRelease { .. }
                | TestPoint::GmresBeforeCommit
                | TestPoint::GmresAfterCommit
                | TestPoint::GmresAfterRollback
                | TestPoint::AfterVecDrop { .. }
        ) {
            // Owner slots may be reserved but not committed. Count committed
            // flags directly only at publication boundaries in this test.
            let expected = match e {
                TestPoint::MnaSolveBeforeCommit => Some(6),
                TestPoint::MnaSolveAfterCommit | TestPoint::GmresBeforeCommit => Some(8),
                TestPoint::GmresAfterCommit => Some(9),
                _ => None,
            };
            if let Some(expected) = expected {
                let s = c.inner.diagnostic().unwrap();
                assert_eq!(
                    s.owners
                        .iter()
                        .filter(|slot| slot.entry.is_some_and(|x| x.committed))
                        .count(),
                    expected
                );
            }
            v.lock().unwrap().push((e, c.snapshot().unwrap()));
        }
    });
    (g, t)
}
fn count(t: &Trace, f: impl Fn(TestPoint) -> bool) -> usize {
    t.iter().filter(|(e, _)| f(*e)).count()
}
fn at(t: &Trace, f: impl Fn(TestPoint) -> bool) -> ResourceContextSnapshotV1 {
    t.iter().find(|(e, _)| f(*e)).expect("actual event").1
}
fn no_final(t: &Trace) {
    assert_eq!(
        count(t, |e| matches!(
            e,
            TestPoint::GmresBeforeCommit | TestPoint::GmresAfterCommit
        )),
        0
    );
}
fn ledger(e: Dc) -> E {
    match e {
        Dc::Ledger { error, .. }
        | Dc::Native { error, .. }
        | Dc::Csc {
            error: CscErrorV1::Ledger(error),
            ..
        }
        | Dc::Gmres(GmresErrorV1::Native { ledger: error, .. })
        | Dc::Gmres(GmresErrorV1::Ledger { error, .. }) => error,
        e => panic!("expected resource error, got {e:?}"),
    }
}
fn caperr(e: E, code: C, dim: D, cap: u128) {
    assert_eq!(e.code, code);
    assert_eq!(e.dimension, Some(dim));
    assert_eq!(e.layer, Some(ResourceLedgerLayerV1::Context));
    assert_eq!(e.need, Some(cap + 1));
    assert_eq!(e.cap, Some(cap));
}
fn delta(c: &ResourceContextV1, b: ResourceContextSnapshotV1, w: u128, accepted: u64) {
    let s = c.snapshot().unwrap();
    assert_eq!(s.work_spent - b.work_spent, w);
    assert_eq!(s.allocator_attempts - b.allocator_attempts, accepted);
    assert_eq!(s.allocator_returns - b.allocator_returns, accepted);
    assert_eq!(s.accepted_allocations - b.accepted_allocations, accepted);
    retained(c, b);
}
fn verify_actions(t: &Trace, b: ResourceContextSnapshotV1, r: &NativeDcSolveReceiptV2) {
    let mut rn = Vec::new();
    let mut audit = Vec::new();
    let (mut authorized, mut audit_authorized) = (0u128, 0u128);
    let mut gmres_prepaid = 0u128;
    let mut before_native = [false; 9];
    let mut after_actual = [false; 9];
    for &(e, s) in t {
        match e {
            TestPoint::MnaSolveBeforeNative {
                role,
                requested_elements,
                requested_bytes,
            } => {
                assert!(!before_native[role]);
                before_native[role] = true;
                assert_eq!(requested_elements, CASES[0].lengths[role]);
                assert_eq!(requested_bytes as u128, r.requested_bytes[role]);
            }
            TestPoint::MnaSolveAfterMaterialization { role } => {
                assert!(before_native[role]);
                after_actual[role] = true;
            }
            TestPoint::MnaSolveAfterAction {
                stage,
                cost,
                authorized: a,
                prepaid,
                index: _,
            } => match stage {
                St::Rank => {
                    assert!(after_actual[..4].iter().all(|v| *v));
                    authorized += cost as u128;
                    rn.push((stage, cost, a));
                    assert_eq!(a, authorized);
                    assert_eq!(s.work_spent - b.work_spent, 9 + prepaid);
                }
                St::Normalize => {
                    authorized += cost as u128;
                    rn.push((stage, cost, a));
                    assert_eq!(a, authorized);
                    assert_eq!(s.work_spent - b.work_spent, 9 + prepaid);
                    if authorized >= 57 {
                        assert!(after_actual[4] && after_actual[5]);
                    }
                }
                St::Audit => {
                    assert!(after_actual[6..].iter().all(|v| *v));
                    audit_authorized += cost as u128;
                    audit.push((stage, cost, a));
                    assert_eq!(a, audit_authorized);
                    assert_eq!(
                        s.work_spent - b.work_spent,
                        18 + r.rank_normalize_work.prepaid + gmres_prepaid + prepaid
                    );
                }
                _ => panic!("unexpected action stage {stage:?}"),
            },
            TestPoint::GmresAfterAction { prepaid, .. } => gmres_prepaid = prepaid,
            _ => {}
        }
    }
    let costs = [
        2, 2, 1, 2, 1, 1, 16, 16, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    ];
    assert_eq!(rn.len(), 25);
    let mut total = 0;
    for (i, cost) in costs.into_iter().enumerate() {
        total += cost as u128;
        assert_eq!(
            rn[i],
            (if i < 19 { St::Rank } else { St::Normalize }, cost, total)
        );
    }
    let costs = [1, 1, 1, 128, 128, 1, 1, 1, 1, 1];
    let mut total = 0;
    for (i, cost) in costs.into_iter().enumerate() {
        total += cost as u128;
        assert_eq!(audit[i], (St::Audit, cost, total));
    }
    assert_eq!(
        (
            r.rank_normalize_work.authorized,
            r.rank_normalize_work.actions,
            r.rank_normalize_work.barriers
        ),
        (58, 25, 1)
    );
    assert_eq!(
        (
            r.audit_work.authorized,
            r.audit_work.actions,
            r.audit_work.barriers
        ),
        (264, 10, 1)
    );
    assert_eq!(gmres_prepaid, r.solver.work.prepaid);
    assert_eq!(r.solver.work.authorized, 78);
}

#[test]
fn dc2_resource_public_physical_and_actual_owner_lifecycle() {
    for a in CASES.iter().filter(|a| a.expected == "ok") {
        let c = ctx(10000, 100000, 10000);
        let j = job(&c, 10000, 100000, 10000);
        let (p, v) = src(&j, a);
        let d = compile(&j, a, &p, &v);
        let b = baseline(&c, a, &d);
        let raw = orig(&d);
        let (g, t) = events(&c);
        let (out, r) = j
            .solve_native_dc_v2(&d, pol(a.restart), &z())
            .unwrap_or_else(|e| panic!("{}: {e:?}", a.name));
        drop(g);
        let t = t.lock().unwrap();
        assert_eq!((r.nodes, r.unknowns, r.nnz), (a.nodes, a.n, a.nnz));
        assert_eq!(r.source_owner_ids, d.receipt().source_owner_ids);
        assert_eq!(r.compiled_owner_ids, d.receipt().owner_ids);
        assert_eq!(r.requested_bytes, a.roles.map(u128::from));
        assert_eq!(r.actual_capacity_bytes, a.roles);
        assert_eq!(r.solver.actual_capacity_bytes, a.gmres);
        assert_eq!(r.solver.owner, out.owner_id());
        assert_eq!(out.len(), a.n);
        for (x, y) in out.as_slice().iter().zip(a.x.unwrap()) {
            near(*x, f64::from_bits(*y));
        }
        near(r.max_kcl_a, 0.);
        near(r.power_balance_w, 0.);
        let (source, resistor, controlled) = match a.name {
            "one_node" => (2.25, 2.25, 0.),
            "controlled" => (8., 9., -1.),
            _ => (0., 0., 0.),
        };
        near(r.source_delivered_w, source);
        near(r.resistor_power_w, resistor);
        near(r.controlled_power_w, controlled);
        let mut caps = [0; 9];
        let mut roles = Vec::new();
        let mut releases = Vec::new();
        for &(e, s) in t.iter() {
            match e {
                TestPoint::MnaSolveAfterNative {
                    role,
                    actual_capacity_bytes,
                    requested_elements,
                    ..
                } => {
                    roles.push(role);
                    caps[role] = actual_capacity_bytes;
                    assert_eq!(requested_elements, a.lengths[role]);
                }
                TestPoint::MnaSolveAfterScratchDrop { role } => {
                    let x = at(
                        &t,
                        |e| matches!(e,TestPoint::MnaSolveAfterScratchRelease{role:r} if r==role),
                    );
                    assert_eq!(s.pending_bytes - x.pending_bytes, caps[role]);
                    releases.push(role);
                }
                _ => {}
            }
        }
        assert_eq!(roles, (0..9).collect::<Vec<_>>());
        assert_eq!(caps, r.actual_capacity_bytes);
        assert_eq!(releases, [0, 1, 3, 2, 6, 7, 8]);
        let norm = caps[4] + caps[5];
        let source = b.committed_bytes;
        let oc = a.gmres[0];
        let pre = at(&t, |e| matches!(e, TestPoint::MnaSolveBeforeCommit));
        assert_eq!(
            (pre.committed_bytes, pre.pending_bytes, pre.live_owners),
            (source, norm, 8)
        );
        let post = at(&t, |e| matches!(e, TestPoint::MnaSolveAfterCommit));
        assert_eq!(
            (post.committed_bytes, post.pending_bytes, post.live_owners),
            (source + norm, 0, 8)
        );
        let final_pre = at(&t, |e| matches!(e, TestPoint::GmresBeforeCommit));
        assert_eq!(
            (
                final_pre.committed_bytes,
                final_pre.pending_bytes,
                final_pre.live_owners
            ),
            (source + norm, oc, 9)
        );
        let final_post = at(&t, |e| matches!(e, TestPoint::GmresAfterCommit));
        assert_eq!(
            (
                final_post.committed_bytes,
                final_post.pending_bytes,
                final_post.live_owners
            ),
            (source + norm + oc, 0, 9)
        );
        let ptr = t
            .iter()
            .find_map(|(e, _)| match *e {
                TestPoint::GmresAfterNative { role: 0, ptr, .. } => Some(ptr),
                _ => None,
            })
            .unwrap();
        assert_eq!(ptr, out.as_slice().as_ptr() as usize);
        let end = c.snapshot().unwrap();
        assert_eq!(
            (
                end.committed_bytes,
                end.live_owners,
                end.live_pin_slots,
                end.pending_bytes
            ),
            (source + oc, 7, 7, 0)
        );
        assert_eq!(
            (
                end.allocator_attempts - b.allocator_attempts,
                end.allocator_returns - b.allocator_returns,
                end.accepted_allocations - b.accepted_allocations
            ),
            (11, 11, 11)
        );
        assert_eq!(
            end.peak_resident_bytes,
            b.peak_resident_bytes.max(a.d2_peak)
        );
        assert_eq!(end.payload_spent, b.payload_spent);
        assert_eq!(
            end.work_spent - b.work_spent,
            2 * a.csc_work
                + r.rank_normalize_work.prepaid
                + r.solver.work.prepaid
                + r.audit_work.prepaid
        );
        assert_eq!(orig(&d), raw);
        // Temporary normalized owners physically drop before their charges release.
        let mut normalized_drop: Vec<_> = t
            .iter()
            .filter_map(|(e, s)| match e {
                TestPoint::AfterVecDrop { owner: Some(id) }
                    if r.normalized_owner_ids.contains(id) =>
                {
                    Some(s.committed_bytes)
                }
                _ => None,
            })
            .collect();
        assert_eq!(normalized_drop.len(), 2);
        assert_eq!(normalized_drop[0], source + norm + oc);
        normalized_drop.push(source + oc);
        let mut drop_caps: Vec<_> = normalized_drop.windows(2).map(|w| w[0] - w[1]).collect();
        drop_caps.sort_unstable();
        let mut expected = [caps[4], caps[5]];
        expected.sort_unstable();
        assert_eq!(drop_caps, expected);
        if a.name == "one_node" {
            assert_eq!(b.work_spent, 4122);
            verify_actions(&t, b, &r);
            assert_eq!(end.work_spent - b.work_spent, 12306);
        }
        println!(
            "D2 {} actual {} peak {} paid {} rank/audit {}/{}",
            a.name,
            end.committed_bytes,
            end.peak_resident_bytes,
            end.work_spent - b.work_spent,
            r.rank_normalize_work.authorized,
            r.audit_work.authorized
        );
        drop(out);
        retained(&c, b);
        drop(d);
        assert_eq!(
            c.snapshot().unwrap().committed_bytes,
            a.source_bytes.iter().sum::<u64>()
        );
        drop(v);
        drop(p);
        zero(&c);
    }
}

#[test]
fn dc2_resource_public_rank_normalize_and_true_audit_refusal() {
    for a in CASES.iter().filter(|a| a.expected != "ok") {
        let c = ctx(10000, 100000, 10000);
        let j = job(&c, 10000, 100000, 10000);
        let (p, v) = src(&j, a);
        let d = match j.compile_linear_dc_v2(a.nodes, &p, &v, &z()) {
            Ok(d) => d,
            Err(e) if a.expected.starts_with("Normalize") => {
                println!("D1 earlier physical boundary {}: {e:?}", a.name);
                continue;
            }
            Err(e) => panic!("rank fixture {} D1 failed: {e:?}", a.name),
        };
        let b = baseline(&c, a, &d);
        let raw = orig(&d);
        let (g, t) = events(&c);
        let e = j
            .solve_native_dc_v2(&d, pol(a.restart), &z())
            .err()
            .unwrap();
        drop(g);
        let t = t.lock().unwrap();
        match a.expected {
            "VoltageLoop" | "NodalDominance" | "Unanchored" => {
                let Dc::Rank { code, index, work } = e else {
                    panic!("{} {e:?}", a.name)
                };
                let expected = match a.expected {
                    "VoltageLoop" => Rank::VoltageLoop,
                    "NodalDominance" => Rank::NodalDominance,
                    _ => Rank::Unanchored,
                };
                assert_eq!(code, expected);
                assert_eq!(Some(index), a.index);
                delta(&c, b, a.csc_work + work.prepaid, 4);
            }
            "NormalizeValue" | "NormalizeRhs" => {
                let Dc::Physics {
                    stage,
                    index,
                    message,
                    work,
                } = e
                else {
                    panic!("{} {e:?}", a.name)
                };
                assert_eq!(stage, St::Normalize);
                assert_eq!(index, a.index);
                let expected = match a.name {
                    "normalize_value_erasure" => {
                        "P_NUMERIC unified MNA coefficient scaling underflows"
                    }
                    "normalize_rhs_erasure" => "P_NUMERIC unified MNA RHS scaling underflows",
                    _ => "P_NUMERIC non-finite unified MNA RHS scaling",
                };
                assert_eq!(message, expected);
                delta(&c, b, a.csc_work + work.prepaid, 6);
            }
            _ => unreachable!(),
        }
        assert_eq!(
            count(&t, |e| matches!(
                e,
                TestPoint::MnaSolveBeforeCommit | TestPoint::MnaSolveAfterCommit
            )),
            0
        );
        no_final(&t);
        assert_eq!(orig(&d), raw);
    }
    let a = &CASES[0];
    let c = ctx(1000, 100000, 1000);
    let j = job(&c, 1000, 100000, 1000);
    let (p, v) = src(&j, a);
    let d = compile(&j, a, &p, &v);
    let b = baseline(&c, a, &d);
    let raw = orig(&d);
    let mut policy = pol(1);
    policy.relative_tolerance = 0.;
    policy.absolute_tolerance = 4.;
    let (g, t) = events(&c);
    let e = j.solve_native_dc_v2(&d, policy, &z()).err().unwrap();
    drop(g);
    let Dc::Physics {
        stage,
        index,
        message,
        work,
    } = e
    else {
        panic!("lax result {e:?}")
    };
    assert_eq!((stage, index), (St::Audit, Some(0)));
    assert!(message.contains("componentwise backward-error"));
    assert_eq!(work.prepaid, 4096);
    delta(&c, b, 12306, 11);
    let t = t.lock().unwrap();
    assert_eq!(
        count(&t, |e| matches!(e, TestPoint::MnaSolveAfterCommit)),
        1
    );
    no_final(&t);
    assert_eq!(
        count(&t, |e| matches!(
            e,
            TestPoint::MnaSolveAfterVecDrop {
                role: 6..=8,
                prepared: false
            }
        )),
        3
    );
    assert_eq!(count(&t, |e| matches!(e, TestPoint::GmresAfterRollback)), 1);
    assert_eq!(orig(&d), raw);
}

#[test]
fn dc2_resource_public_exact_work_caps_and_dynamic_audit() {
    let a = &CASES[0];
    for (kind, cap, w, accepted) in [
        (0, 4130, 0, 0),
        (1, 4171, 9, 0),
        (2, 4188, 66, 4),
        (3, 8235, 4105, 6),
        (4, 8263, 4114, 6),
        (5, 12590, 8210, 8),
        (6, 12595, 8473, 11),
    ] {
        let c = ctx(1000, cap, 1000);
        let j = job(&c, 1000, cap, 1000);
        let (p, v) = src(&j, a);
        let d = compile(&j, a, &p, &v);
        let b = baseline(&c, a, &d);
        assert_eq!(b.work_spent, 4122);
        let (g, t) = events(&c);
        let e = j.solve_native_dc_v2(&d, pol(1), &z()).err().unwrap();
        drop(g);
        match (kind, &e) {
            (
                0,
                Dc::Csc {
                    normalized: false, ..
                },
            )
            | (
                1,
                Dc::Native {
                    stage: St::Rank,
                    phase: Phase::Admission,
                    role: None,
                    ..
                },
            )
            | (
                2,
                Dc::Native {
                    stage: St::Normalize,
                    phase: Phase::Admission,
                    role: None,
                    ..
                },
            )
            | (
                3,
                Dc::Csc {
                    normalized: true, ..
                },
            )
            | (
                4,
                Dc::Gmres(GmresErrorV1::Native {
                    phase: Phase::Admission,
                    ..
                }),
            )
            | (
                5,
                Dc::Native {
                    stage: St::Audit,
                    phase: Phase::Admission,
                    role: None,
                    ..
                },
            )
            | (
                6,
                Dc::Ledger {
                    stage: St::Audit,
                    index: None,
                    ..
                },
            ) => {}
            _ => panic!("work cap {cap}: {e:?}"),
        }
        caperr(ledger(e), C::WorkLimit, D::WorkCredits, cap);
        delta(&c, b, w, accepted);
        no_final(&t.lock().unwrap());
    }
    let c = ctx(288, 12596, 96);
    let j = job(&c, 288, 12596, 96);
    let (p, v) = src(&j, a);
    let d = compile(&j, a, &p, &v);
    let b = baseline(&c, a, &d);
    assert_eq!(b.work_spent, 4122);
    let (out, r) = j.solve_native_dc_v2(&d, pol(1), &z()).unwrap();
    near(out.as_slice()[0], 3.);
    assert_eq!(
        (
            r.rank_normalize_work.prepaid,
            r.solver.work.prepaid,
            r.audit_work.prepaid,
            r.audit_work.unused
        ),
        (4096, 4096, 264, 0)
    );
    assert_eq!(c.snapshot().unwrap().work_spent, 12596);
    drop(out);
    retained(&c, b);
}

#[test]
fn dc2_resource_public_resident_phase_caps_and_competitor() {
    let a = &CASES[0];
    for (cap, accepted) in [(239, 6), (287, 8)] {
        let c = ctx(cap, 100000, 1000);
        let j = job(&c, cap, 100000, 1000);
        let (p, v) = src(&j, a);
        let d = compile(&j, a, &p, &v);
        let b = baseline(&c, a, &d);
        let (g, t) = events(&c);
        let e = j.solve_native_dc_v2(&d, pol(1), &z()).err().unwrap();
        drop(g);
        if accepted == 6 {
            assert!(matches!(
                e,
                Dc::Gmres(GmresErrorV1::Native {
                    phase: Phase::Admission,
                    ..
                })
            ));
        } else {
            assert!(matches!(
                e,
                Dc::Native {
                    stage: St::Audit,
                    phase: Phase::Admission,
                    role: None,
                    ..
                }
            ));
        }
        caperr(ledger(e), C::ResidentLimit, D::ResidentBytes, cap as u128);
        delta(&c, b, if accepted == 6 { 4114 } else { 8210 }, accepted);
        no_final(&t.lock().unwrap());
    }
    for (a, extra, stage, paid, accepted) in [
        (&CASES[0], 349, St::Rank, 9, 0),
        (&CASES[2], 177, St::Normalize, 4124, 4),
    ] {
        let c = ctx(512, 100000, 1000);
        let j = job(&c, 512, 100000, 1000);
        let (p, v) = src(&j, a);
        let d = compile(&j, a, &p, &v);
        baseline(&c, a, &d);
        let other = job(&c, 512, 100000, 1000);
        let (competitor, _) = other.allocate_zeroed(extra, &z()).unwrap();
        let b = c.snapshot().unwrap();
        let raw = orig(&d);
        let e = j
            .solve_native_dc_v2(&d, pol(a.restart), &z())
            .err()
            .unwrap();
        let Dc::Native {
            stage: s,
            role: None,
            phase: Phase::Admission,
            error,
            work,
            ..
        } = e
        else {
            panic!("competitor {e:?}")
        };
        assert_eq!(s, stage);
        caperr(error, C::ResidentLimit, D::ResidentBytes, 512);
        // For controlled n2/M3 CSC W20; rank pool grants exactly4096.
        let w = if accepted == 0 {
            paid
        } else {
            a.csc_work + work.prepaid
        };
        if accepted == 4 {
            assert_eq!(w, 4116);
        }
        delta(&c, b, w, accepted);
        assert_eq!(orig(&d), raw);
        assert_eq!(competitor.as_slice().len() as u64, extra);
    }
}

#[test]
fn dc2_resource_public_actual_excess_and_pressure() {
    let a = &CASES[0];
    let expected = [24, 3, 16, 3, 16, 24, 64, 16, 16];
    let extras = [1, 1, 1, 1, 1, 2, 1, 1, 1];
    for cap in [360, 359] {
        let c = ctx(cap, 100000, 1000);
        let j = job(&c, cap, 100000, 1000);
        let (p, v) = src(&j, a);
        let d = compile(&j, a, &p, &v);
        let b = baseline(&c, a, &d);
        let actual = Arc::new(Mutex::new([0u64; 9]));
        let seen = actual.clone();
        let g = probe(move |e| match e {
            TestPoint::MnaSolveBeforeNative { role, .. } => {
                TEST_RESERVE_EXTRA.with(|q| q.set(extras[role]))
            }
            TestPoint::GmresBeforeNative { .. } => TEST_RESERVE_EXTRA.with(|q| q.set(0)),
            TestPoint::MnaSolveAfterNative {
                role,
                actual_capacity_bytes,
                ..
            } => seen.lock().unwrap()[role] = actual_capacity_bytes,
            _ => {}
        });
        let result = j.solve_native_dc_v2(&d, pol(1), &z());
        drop(g);
        assert_eq!(*actual.lock().unwrap(), expected);
        if cap == 360 {
            let (out, r) = result.unwrap();
            assert_eq!(r.actual_capacity_bytes, expected);
            assert_eq!(c.snapshot().unwrap().peak_resident_bytes, 360);
            drop(out);
            retained(&c, b);
        } else {
            let Dc::Native {
                stage: St::Audit,
                role: Some(Rl::AuditKcl),
                phase: Phase::Actual,
                error,
                requested_bytes,
                actual_capacity_bytes,
                ..
            } = result.err().unwrap()
            else {
                panic!("actual audit cap")
            };
            caperr(error, C::ResidentLimit, D::ResidentBytes, 359);
            assert_eq!(requested_bytes, a.roles.map(u128::from));
            assert_eq!(actual_capacity_bytes, expected.map(Some));
            let s = c.snapshot().unwrap();
            assert_eq!(
                (
                    s.allocator_attempts - b.allocator_attempts,
                    s.allocator_returns - b.allocator_returns,
                    s.accepted_allocations - b.accepted_allocations
                ),
                (11, 11, 10)
            );
            assert_eq!(s.work_spent - b.work_spent, 8210);
            retained(&c, b);
        }
    }
    use crate::resource_context_v1::{EnvironmentFactsV1 as Facts, ResourceFactV1 as Fact};
    let c = create_resource_context_v1(
        ResourceRequestV1::AdaptiveLocalV1 {
            ceilings: lim(500000, 100000, 1000, 2),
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
    let j = job(&c, 500000, 100000, 1000);
    let (p, v) = src(&j, a);
    let d = compile(&j, a, &p, &v);
    let b = baseline(&c, a, &d);
    let g = probe(|e| match e {
        TestPoint::MnaSolveBeforeNative { role, .. } => {
            TEST_RESERVE_EXTRA.with(|q| q.set(if role == 8 { 30000 } else { 0 }))
        }
        TestPoint::GmresBeforeNative { .. } => TEST_RESERVE_EXTRA.with(|q| q.set(0)),
        _ => {}
    });
    let e = j.solve_native_dc_v2(&d, pol(1), &z()).err().unwrap();
    drop(g);
    let Dc::Native {
        stage: St::Audit,
        role: Some(Rl::AuditKcl),
        phase: Phase::Actual,
        error,
        actual_capacity_bytes,
        ..
    } = e
    else {
        panic!("observed pressure {e:?}")
    };
    assert_eq!(error.code, C::HeadroomLimit);
    assert_eq!(error.layer, Some(ResourceLedgerLayerV1::Observed));
    assert_eq!(actual_capacity_bytes[8], Some(240008));
    let s = c.snapshot().unwrap();
    assert!(s.pressure_unknown);
    assert_eq!(
        (
            s.allocator_attempts - b.allocator_attempts,
            s.allocator_returns - b.allocator_returns,
            s.accepted_allocations - b.accepted_allocations
        ),
        (11, 11, 10)
    );
    assert_eq!(s.work_spent - b.work_spent, 8210);
    retained(&c, b);
}

#[test]
fn dc2_resource_public_same_job_authority_and_all_cancel_sites() {
    let a = &CASES[0];
    let c = ctx(1000, 1000000, 1000);
    let j = job(&c, 1000, 1000000, 1000);
    let (p, v) = src(&j, a);
    let d = compile(&j, a, &p, &v);
    let raw = orig(&d);
    let other = job(&c, 1000, 1000000, 1000);
    let foreign = ctx(1000, 1000000, 1000);
    let foreign_job = job(&foreign, 1000, 1000000, 1000);
    let b = c.snapshot().unwrap();
    let fb = foreign.snapshot().unwrap();
    for (jj, code) in [
        (&other, NativeDcSolveInputCodeV2::WrongJob),
        (&foreign_job, NativeDcSolveInputCodeV2::ForeignContext),
    ] {
        assert_eq!(
            jj.solve_native_dc_v2(&d, pol(1), &z()).err().unwrap(),
            Dc::Input {
                operand: NativeDcSolveOperandV2::Topology,
                code
            }
        );
        assert_eq!(c.snapshot().unwrap(), b);
        assert_eq!(foreign.snapshot().unwrap(), fb);
        let e = jj
            .solve_native_dc_v2(&d, pol(1), &AtomicBool::new(true))
            .err()
            .unwrap();
        assert!(matches!(
            e,
            Dc::Ledger {
                stage: St::Entry,
                ..
            }
        ));
        assert_eq!(ledger(e).code, C::Cancelled);
    }
    drop(other);
    for cut in 0..17 {
        let b = c.snapshot().unwrap();
        let flag = Arc::new(AtomicBool::new(cut == 0));
        let f = flag.clone();
        let committed = Arc::new(AtomicUsize::new(0));
        let cc = committed.clone();
        let g = probe(move |e| {
            if matches!(e, TestPoint::GmresAfterCommit) {
                cc.fetch_add(1, Ordering::Relaxed);
            }
            let hit = match cut {
                1 => matches!(e, TestPoint::MnaSolveAfterMaterialization { role: 3 }),
                2 => matches!(
                    e,
                    TestPoint::MnaSolveBeforeAction {
                        stage: St::Rank,
                        ..
                    }
                ),
                3 => matches!(
                    e,
                    TestPoint::MnaSolveAfterAction {
                        stage: St::Rank,
                        ..
                    }
                ),
                4 => matches!(e, TestPoint::MnaSolveAfterScratchDrop { role: 0 }),
                5 => matches!(e, TestPoint::MnaSolveAfterMaterialization { role: 5 }),
                6 => matches!(e, TestPoint::MnaSolveBeforeCommit),
                7 => matches!(e, TestPoint::MnaSolveAfterCommit),
                8 => matches!(e, TestPoint::GmresAfterMaterialization { role: 1 }),
                9 => matches!(e, TestPoint::GmresBeforeAction { .. }),
                10 => matches!(e, TestPoint::GmresAfterAction { .. }),
                11 => matches!(e, TestPoint::MnaSolveAfterMaterialization { role: 8 }),
                12 => matches!(
                    e,
                    TestPoint::MnaSolveBeforeAction {
                        stage: St::Audit,
                        ..
                    }
                ),
                13 => matches!(
                    e,
                    TestPoint::MnaSolveAfterAction {
                        stage: St::Audit,
                        ..
                    }
                ),
                14 => matches!(e, TestPoint::MnaSolveAfterScratchDrop { role: 6 }),
                15 => matches!(e, TestPoint::GmresBeforeCommit),
                16 => matches!(e, TestPoint::GmresAfterCommit),
                _ => false,
            };
            if hit {
                f.store(true, Ordering::Release);
            }
        });
        let result = j.solve_native_dc_v2(&d, pol(1), &flag);
        drop(g);
        assert!(flag.load(Ordering::Acquire), "cut {cut}");
        if cut == 16 {
            let (out, _) = result.unwrap();
            near(out.as_slice()[0], 3.);
            assert_eq!(committed.load(Ordering::Relaxed), 1);
            drop(out);
        } else {
            let e = result.err().expect("precommit cancel");
            if cut == 7 {
                assert!(matches!(
                    e,
                    Dc::Csc {
                        normalized: true,
                        ..
                    }
                ));
            }
            assert_eq!(ledger(e).code, C::Cancelled, "cut {cut}");
            assert_eq!(committed.load(Ordering::Relaxed), 0);
        }
        let s = c.snapshot().unwrap();
        let expected = match cut {
            0 => 0,
            1 | 2 => 9,
            3..=7 => 4105,
            8 | 9 => 4114,
            10..=12 => 8210,
            13..=16 => 12306,
            _ => unreachable!(),
        };
        assert_eq!(s.work_spent - b.work_spent, expected, "cut {cut}");
        retained(&c, b);
        assert_eq!(orig(&d), raw);
    }
    let (out, _) = j.solve_native_dc_v2(&d, pol(1), &z()).unwrap();
    near(out.as_slice()[0], 3.);
    drop(out);
    retained(&c, b);
    assert_eq!(orig(&d), raw);
}
