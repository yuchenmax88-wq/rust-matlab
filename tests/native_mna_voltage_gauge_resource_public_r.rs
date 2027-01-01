//! Independent authentic G0 diagnostic/gauge work and ownership proof.
#![cfg(feature = "runtime-scalable-value-experimental")]
use ruat::resource_context_v1::{ResourceLimitsV1, ResourceRequestV1, ledger_v1::*};
use std::sync::atomic::AtomicBool;
static NO: AtomicBool = AtomicBool::new(false);
const X: u64 = u64::MAX;
type S = NativeMnaVoltageGaugeStageV1;
type C = NativeMnaVoltageGaugeCauseV1;
type O = NativeMnaVoltageGaugeOutcomeV1;
fn lim(resident: u64) -> ResourceLimitsV1 {
    ResourceLimitsV1 {
        resident_bytes: resident,
        work_credits: 1_000_000_000,
        payload_bytes: 64 << 20,
        disk_bytes: 0,
        workers: 1,
    }
}
fn slots() -> LedgerSlotsV1 {
    LedgerSlotsV1 {
        jobs: 2,
        owners: 96,
        pins: 128,
        reservations: 64,
        metadata_bytes: 2_000_000,
    }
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
fn err<T, E>(r: Result<T, E>) -> E {
    match r {
        Ok(_) => panic!("unexpected authority"),
        Err(e) => e,
    }
}
fn chain(n: u64, open: bool) -> (Vec<u64>, Vec<f64>) {
    let mut t = Vec::new();
    let mut p = Vec::new();
    for i in 0..n {
        t.extend([10, i, i + 1, X, X]);
        p.push(if open && i + 1 == n { -0. } else { 1. });
    }
    (t, p)
}
// Independent prescribed chain action counts: first union two root finds,
// later union first endpoint has one hop; ground and node checks actual
// root0. No matrix solver and no generic union implementation copied.
fn tariff(n: u64, open: bool, cap: u128) -> WorkPrepayReceiptV1 {
    let m = n + 1;
    let h = 1 + u64::from(m.ilog2());
    let ceiling = 64
        + 2 * u128::from(m)
        + 16 * u128::from(n)
        + 2 * u128::from(n) * (2 * u128::from(h) + 1)
        + u128::from(m) * u128::from(h)
        + u128::from(n);
    let mut r = WorkPrepayReceiptV1::default();
    let mut act = |c: u64| {
        if r.unused < c {
            let g = (4096 - r.unused) as u128;
            let grant = g.min(cap - r.prepaid).min(ceiling - r.prepaid);
            assert!(grant >= u128::from(c - r.unused));
            r.prepaid += grant;
            r.unused += grant as u64;
            r.refills += 1;
        }
        r.unused -= c;
        r.authorized += u128::from(c);
        r.actions += 1;
    };
    act(64);
    for _ in 0..m {
        act(2);
    }
    for i in 0..n {
        act(16);
        if !open || i + 1 < n {
            for _ in 0..if i == 0 { 3 } else { 4 } {
                act(1);
            }
        }
    }
    for _ in 0..if open { 1 } else { 2 } {
        act(1);
    }
    for i in 0..if open { 1 } else { n } {
        for _ in 0..if i == 0 { 2 } else { 3 } {
            act(1);
        }
    }
    r.barriers = 2;
    r
}
#[derive(Clone, Copy)]
enum Cap {
    Free,
    ResidentExact,
    ResidentShort,
    WorkExact,
    WorkShort,
}
#[inline(never)]
fn actual_chain(n: u64, open: bool, cap: Cap) {
    let resident = if matches!(cap, Cap::ResidentExact) {
        (1 << 20) + 1
    } else if matches!(cap, Cap::ResidentShort) {
        1 << 20
    } else {
        128 << 20
    };
    let l = lim(resident);
    let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let (t, p) = chain(n, open);
    let r = j.import_u64(&t, &NO).unwrap().0;
    let v = j.import_f64(&p, &NO).unwrap().0;
    let src = j.bind_native_mna_source_v3(n, &r, &v, &NO).unwrap();
    assert_eq!(src.receipt().descriptor.has_open_conductance, open);
    assert_eq!(src.receipt().work.authorized, 16 * u128::from(n));
    assert_eq!(
        src.receipt().descriptor.source_owner_ids,
        [r.owner_id(), v.owner_id()]
    );
    let st = j.compile_native_mna_structure_v1(&src, &NO).unwrap();
    assert_eq!(st.receipt().source, src.receipt().descriptor);
    let x = j.import_f64(&vec![0.; n as usize], &NO).unwrap().0;
    let e = j
        .evaluate_native_mna_mode_v1(&st, &x, NativeMnaEvaluationModeV1::Initial, &NO)
        .unwrap();
    assert!(e.residual().as_slice().iter().all(|v| *v == 0.));
    assert_eq!(e.receipt().descriptor.source.has_open_conductance, open);
    let wanted = if open {
        22 * u128::from(n) + 64
    } else {
        25 * u128::from(n) + 66
    };
    let need = 9 * (n + 1);
    let pad = if matches!(cap, Cap::ResidentExact | Cap::ResidentShort) {
        let b = c.snapshot().unwrap();
        let leave = need - u64::from(matches!(cap, Cap::ResidentShort));
        let bytes = resident - b.committed_bytes - leave;
        assert_eq!(bytes % 8, 0);
        let p = j.import_u64(&vec![0; bytes as usize / 8], &NO).unwrap().0;
        assert_eq!(p.capacity_bytes(), bytes);
        Some(p)
    } else {
        None
    };
    if matches!(cap, Cap::WorkExact | Cap::WorkShort) {
        let before = j.snapshot().unwrap();
        let leave = wanted - u128::from(matches!(cap, Cap::WorkShort));
        j.debit_work(l.work_credits - before.work_spent - leave, &NO)
            .unwrap();
    }
    let b = c.snapshot().unwrap();
    let jb = j.snapshot().unwrap();
    let result = j.diagnose_native_mna_voltage_gauge_v1(&e, &NO);
    let a = c.snapshot().unwrap();
    let ja = j.snapshot().unwrap();
    clean(b, a);
    if matches!(cap, Cap::ResidentShort | Cap::WorkShort) {
        let er = result.unwrap_err();
        assert_eq!(a.work_spent - b.work_spent, er.work.prepaid);
        assert_eq!(
            er.requested_bytes,
            [8 * u128::from(n + 1), u128::from(n + 1)]
        );
        if matches!(cap, Cap::ResidentShort) {
            assert_eq!(er.stage, S::Admit);
            assert!(
                matches!(er.cause,C::Native{error,..}|C::Ledger{error}if error.code==ResourceLedgerCodeV1::ResidentLimit)
            );
            assert_eq!(er.work.authorized, 64);
            assert_eq!(er.actual_capacity_bytes, [None; 2]);
            assert_eq!(a.allocator_attempts, b.allocator_attempts);
        } else {
            assert_eq!(er.stage, S::Verify);
            assert!(
                matches!(er.cause,C::Ledger{error}if error.code==ResourceLedgerCodeV1::WorkLimit)
            );
            assert_eq!(er.work.authorized, wanted - 1);
            assert_eq!(er.work.prepaid, wanted - 1);
            assert_eq!(er.work.unused, 0);
            assert_eq!(er.checked_nodes, n - 1);
        }
    } else {
        let r = result.unwrap();
        assert_eq!(r.descriptor, e.receipt().descriptor);
        assert_eq!(
            r.outcome,
            if open {
                O::Floating {
                    node: 0,
                    component_root: 0,
                    ground_root: n,
                }
            } else {
                O::Referenced { ground_root: 0 }
            }
        );
        assert_eq!(
            (
                r.records_scanned,
                r.open_devices,
                r.constraint_edges,
                r.merged_edges,
                r.checked_nodes
            ),
            (
                n,
                u64::from(open),
                n - u64::from(open),
                n - u64::from(open),
                if open { 1 } else { n }
            )
        );
        let work = tariff(n, open, l.work_credits - jb.work_spent);
        assert_eq!(work.authorized, wanted);
        assert_eq!(r.work, work);
        assert_eq!(ja.work_spent - jb.work_spent, work.prepaid);
        assert_eq!(a.work_spent - b.work_spent, work.prepaid);
        assert_eq!(
            r.requested_bytes,
            [8 * u128::from(n + 1), u128::from(n + 1)]
        );
        let scratch = r
            .actual_capacity_bytes
            .iter()
            .map(|v| v.unwrap())
            .sum::<u64>();
        assert!(scratch >= need);
        assert_eq!(
            a.peak_resident_bytes,
            b.peak_resident_bytes.max(b.committed_bytes + scratch)
        );
        assert_eq!(a.allocator_attempts - b.allocator_attempts, 2);
        assert_eq!(a.accepted_allocations - b.accepted_allocations, 2);
    }
    drop(pad);
    assert_eq!(st.source_parameters().as_slice(), p);
}
#[test]
fn n5b1b1_r_actual_chain_100k_referenced_and_floating() {
    for n in [8, 100_000] {
        for open in [false, true] {
            actual_chain(n, open, Cap::Free);
        }
    }
}
#[test]
fn n5b1b1_r_actual_gauge_exact_and_one_short() {
    for cap in [
        Cap::ResidentExact,
        Cap::ResidentShort,
        Cap::WorkExact,
        Cap::WorkShort,
    ] {
        actual_chain(8, false, cap);
    }
}

#[derive(Debug)]
struct OldDescriptor {
    nodes: u64,
    devices: u64,
    unknowns: u64,
    voltage_sources: u64,
    branch_unknowns: u64,
    storage_devices: u64,
    source_owner_ids: [ResourceOwnerIdV1; 2],
    family: NativeMnaStructureFamilyV1,
}
#[test]
fn n5b1b1_r_actual_source_flags_identity_and_old_debug() {
    let l = lim(1 << 20);
    let c = create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    for g in [0., -0., 1., -1., -f64::from_bits(1)] {
        let p = j.import_f64(&[g], &NO).unwrap().0;
        let b = c.snapshot().unwrap();
        let old = err(j.bind_native_mna_source_v1(1, &t, &p, &NO));
        assert!(
            matches!(old,NativeMnaErrorV1::Input{code:NativeMnaInputCodeV1::Kind,index:Some(0),raw_word:Some(10),work,..}if work.authorized==16)
        );
        if g <= 0. {
            let e = err(j.bind_native_mna_source_v2(1, &t, &p, &NO));
            assert!(
                matches!(e,NativeMnaErrorV1::Input{code:NativeMnaInputCodeV1::NonPositiveConductance,index:Some(0),raw_word:Some(w),work,..}if w==g.to_bits()&&work.authorized==16)
            );
        }
        let q = j.bind_native_mna_source_v3(1, &t, &p, &NO);
        if g < 0. {
            let e = err(q);
            assert!(
                matches!(e,NativeMnaErrorV1::Input{code:NativeMnaInputCodeV1::NegativeConductance,index:Some(0),raw_word:Some(w),field:None,work,..}if w==g.to_bits()&&work.authorized==16)
            );
        } else {
            let s = q.unwrap();
            let d = s.receipt().descriptor;
            assert_eq!(d.has_open_conductance, g == 0.);
            assert_eq!(d.source_owner_ids, [t.owner_id(), p.owner_id()]);
            assert_eq!(s.parameters().as_slice()[0].to_bits(), g.to_bits());
            assert_eq!(s.receipt().work.authorized, 16);
            assert_eq!(s.receipt().work.actions, 1);
            assert_eq!(
                size_of::<NativeMnaSourceDescriptorV1>(),
                size_of::<OldDescriptor>()
            );
            assert_eq!(
                align_of::<NativeMnaSourceDescriptorV1>(),
                align_of::<OldDescriptor>()
            );
            let old = OldDescriptor {
                nodes: d.nodes,
                devices: d.devices,
                unknowns: d.unknowns,
                voltage_sources: d.voltage_sources,
                branch_unknowns: d.branch_unknowns,
                storage_devices: d.storage_devices,
                source_owner_ids: d.source_owner_ids,
                family: d.family,
            };
            let expected = format!(
                "NativeMnaSourceDescriptorV1 {{ nodes: {}, devices: {}, unknowns: {}, voltage_sources: {}, branch_unknowns: {}, storage_devices: {}, source_owner_ids: {:?}, family: {:?} }}",
                old.nodes,
                old.devices,
                old.unknowns,
                old.voltage_sources,
                old.branch_unknowns,
                old.storage_devices,
                old.source_owner_ids,
                old.family
            );
            if g == 0. {
                assert!(format!("{d:?}").contains("has_open_conductance: true"));
            } else {
                assert_eq!(format!("{d:?}"), expected);
                let v2 = j.bind_native_mna_source_v2(1, &t, &p, &NO).unwrap();
                assert_eq!(v2.receipt(), s.receipt());
            }
        }
        clean(b, c.snapshot().unwrap());
    }
}
fn policy() -> (GmresPolicyV1, NativeMnaNonlinearPolicyV1) {
    (
        GmresPolicyV1 {
            restart: 5,
            max_iterations: 5,
            relative_tolerance: 2e-14,
            absolute_tolerance: 0.,
            orthogonality_tolerance: 1e-10,
            breakdown_tolerance: 1e-14,
            pivot_tolerance: 1e-14,
        },
        NativeMnaNonlinearPolicyV1 {
            direction_profile: NativeMnaDirectionProfileV1::Unprojected,
            tolerance: NativeMnaCorrectionToleranceV1 {
                absolute_a: 0.,
                absolute_v: 0.,
            },
            scales: NativeMnaMeritScaleV1 {
                scale_a: 1.,
                scale_v: 1.,
            },
            initial_damping: 1.,
            minimum_damping: 0.5,
            max_accepted_iterations: 1,
            max_backtracks_per_direction: 0,
        },
    )
}
fn refusal(e: NativeMnaInitialAcceptanceErrorV1) {
    assert_eq!(e.stage, NativeMnaInitialAcceptanceStageV1::Bind);
    assert!(matches!(
        e.cause,
        NativeMnaInitialAcceptanceCauseV1::Input {
            operand: NativeMnaInitialAcceptanceOperandV1::Structure,
            code: NativeMnaInitialAcceptanceCodeV1::OpenAdmissionRequired,
            raw_bits: None
        }
    ));
    assert_eq!(
        e.completed,
        NativeMnaInitialAcceptanceCompletedV1::default()
    );
    assert_eq!(e.active_work, None);
}
#[test]
fn n5b1b1_r_actual_zero_old_acceptance_and_override_refusal() {
    let l = lim(4 << 20);
    let (c, mut permit) =
        create_native_mna_transient_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[-0.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let (gm, nl) = policy();
    let b = c.snapshot().unwrap();
    refusal(err(j.accept_native_mna_initial_v1(
        &mut permit,
        &st,
        &x,
        0.,
        gm,
        nl,
        &NO,
    )));
    assert_eq!(c.snapshot().unwrap(), b);
    let pp = j.import_f64(&[1.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v2(1, &t, &pp, &NO).unwrap();
    let positive = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let (tok, _) = j
        .accept_native_mna_initial_v1(
            &mut permit,
            &positive,
            &x,
            0.,
            GmresPolicyV1 { restart: 1, ..gm },
            nl,
            &NO,
        )
        .unwrap();
    assert_eq!(tok.descriptor().lineage_id, 1);
    let (c, mut permit) =
        create_native_mna_driven_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO)
            .unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[0.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(1, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    let x = j.import_f64(&[0.], &NO).unwrap().0;
    let ord = j.import_u64(&[0], &NO).unwrap().0;
    let times = j.import_f64(&[0.], &NO).unwrap().0;
    let vals = j.import_f64(&[1.], &NO).unwrap().0;
    let (program, _) = j
        .bind_native_mna_drive_program_v2(&st, &ord, &times, &vals, &NO)
        .unwrap();
    let b = c.snapshot().unwrap();
    let e =
        err(j.accept_native_mna_driven_initial_v1(&mut permit, &st, &x, &program, 0., gm, nl, &NO));
    let NativeMnaDrivenAcceptanceErrorV1::Acceptance {
        error,
        sample: None,
    } = e
    else {
        panic!("actual shared bind required")
    };
    refusal(error);
    assert_eq!(c.snapshot().unwrap(), b);
}
#[test]
fn n5b1b1_r_actual_zero_no_dv_raw_diagnostic_and_foreign_auth() {
    let l = lim(4 << 20);
    let mut global = l;
    global.workers = 2;
    let c =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(global), slots(), &NO).unwrap();
    let j = c.open_job(l, &NO).unwrap();
    let t = j.import_u64(&[10, 0, 1, X, X], &NO).unwrap().0;
    let p = j.import_f64(&[-0.], &NO).unwrap().0;
    let s = j.bind_native_mna_source_v3(2, &t, &p, &NO).unwrap();
    let st = j.compile_native_mna_structure_v1(&s, &NO).unwrap();
    assert_eq!(st.receipt().structural_nnz, 4);
    let x = j.import_f64(&[f64::MAX, -f64::MAX], &NO).unwrap().0;
    let e = j
        .evaluate_native_mna_mode_v1(&st, &x, NativeMnaEvaluationModeV1::Initial, &NO)
        .unwrap();
    assert_eq!(e.residual().as_slice(), &[0., 0.]);
    assert!(e.jacobian_values().as_slice().is_empty());
    let q = j.audit_native_mna_physical_v1(&e, &NO).unwrap();
    assert_eq!(
        (
            q.physical.max_kcl_a,
            q.physical.power_balance_w,
            q.physical.resistor_absorbed_w
        ),
        (0., 0., 0.)
    );
    assert_eq!(q.physical.energy, None);
    let foreign =
        create_resource_context_v1(ResourceRequestV1::ExplicitV1(l), slots(), &NO).unwrap();
    let k = foreign.open_job(l, &NO).unwrap();
    let b = foreign.snapshot().unwrap();
    let v = k.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap_err();
    assert!(matches!(
        v.cause,
        C::AuthenticationInput {
            code: NativeMnaCorrectionCodeV1::ForeignContext,
            ..
        }
    ));
    assert_eq!(v.work, WorkPrepayReceiptV1::default());
    assert_eq!(foreign.snapshot().unwrap(), b);
    let k = c.open_job(l, &NO).unwrap();
    let b = c.snapshot().unwrap();
    let v = k.diagnose_native_mna_voltage_gauge_v1(&e, &NO).unwrap_err();
    assert!(matches!(
        v.cause,
        C::AuthenticationInput {
            code: NativeMnaCorrectionCodeV1::WrongJob,
            ..
        }
    ));
    assert_eq!(v.work, WorkPrepayReceiptV1::default());
    assert_eq!(c.snapshot().unwrap(), b);
}
